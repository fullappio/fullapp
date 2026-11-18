//! The update order and the constraints of rive 0.13.20: `Artboard.sortDependencies` (each component's
//! `buildDependencies`, then `DependencyGraphNodeSorter` from the artboard, `TarjansDependencyGraphNodeSorter` when
//! there is a cycle) and the `constrain` of IKConstraint, DistanceConstraint, TransformConstraint,
//! TranslationConstraint, ScaleConstraint, RotationConstraint and FollowPathConstraint (rive_core/constraints/), run by
//! `TransformComponent.updateWorldTransform` after the world transform from the parent.
//!
//! Matrices and decomposed transforms are kept in `Float32List`s by rive_common (`Mat2D`, `TransformComponents`): every
//! value stored is rounded to f32 (`st`), the arithmetic is in doubles.

use super::*;
use std::f64::consts::PI;

// Constraint type keys.
pub(super) const IK_CONSTRAINT: u64 = 81;
pub(super) const DISTANCE_CONSTRAINT: u64 = 82;
pub(super) const TRANSFORM_CONSTRAINT: u64 = 83;
pub(super) const TRANSLATION_CONSTRAINT: u64 = 87;
pub(super) const SCALE_CONSTRAINT: u64 = 88;
pub(super) const ROTATION_CONSTRAINT: u64 = 89;
pub(super) const FOLLOW_PATH_CONSTRAINT: u64 = 165;
pub(super) const CONSTRAINTS: &[u64] =
    &[IK_CONSTRAINT, DISTANCE_CONSTRAINT, TRANSFORM_CONSTRAINT, TRANSLATION_CONSTRAINT, SCALE_CONSTRAINT, ROTATION_CONSTRAINT, FOLLOW_PATH_CONSTRAINT];

/// A value stored in a `Float32List`.
pub(super) fn st(v: f64) -> f64 {
    v as f32 as f64
}

/// A matrix stored in a `Mat2D`.
pub(super) fn stm(m: Mat) -> Mat {
    m.map(st)
}

/// `Mat2D.decompose` into [x, y, scaleX, scaleY, rotation, skew] (a `TransformComponents`).
pub(super) fn decompose(m: Mat) -> [f64; 6] {
    let (m0, m1, m2, m3) = (m[0], m[1], m[2], m[3]);
    let rotation = m1.atan2(m0);
    let denom = m0 * m0 + m1 * m1;
    let scale_x = denom.sqrt();
    let scale_y = if scale_x == 0.0 { 0.0 } else { (m0 * m3 - m2 * m1) / scale_x };
    let skew = (m0 * m2 + m1 * m3).atan2(denom);
    [m[4], m[5], scale_x, scale_y, rotation, skew].map(st)
}

/// `Mat2D.compose`.
pub(super) fn compose(c: [f64; 6]) -> Mat {
    let r = c[4];
    let mut m = if r != 0.0 { stm([r.cos(), r.sin(), -r.sin(), r.cos(), 0.0, 0.0]) } else { IDENTITY };
    m[4] = c[0];
    m[5] = c[1];
    m[0] *= c[2];
    m[1] *= c[2];
    m[2] *= c[3];
    m[3] *= c[3];
    let sk = c[5];
    if sk != 0.0 {
        m[2] = m[0] * sk + m[2];
        m[3] = m[1] * sk + m[3];
    }
    stm(m)
}

/// Dart's `%` with a positive divisor (never negative).
fn modulo(a: f64, b: f64) -> f64 {
    a.rem_euclid(b)
}

/// The shortest way from angle a to angle b (both taken modulo 2π), as the constraints mix them.
fn angle_diff(a: f64, b: f64) -> f64 {
    let mut diff = modulo(b, PI * 2.0) - modulo(a, PI * 2.0);
    if diff > PI {
        diff -= PI * 2.0;
    } else if diff < -PI {
        diff += PI * 2.0;
    }
    diff
}

/// A link of an IK chain (`_BoneChainLink`).
struct Link {
    bone: usize,
    angle: f64,
    components: [f64; 6],
    parent_world_inverse: Mat,
}

impl Scene<'_> {
    /// A constraint's target (`context.resolve(targetId)` as a `WorldTransformComponent`).
    fn target(&self, c: usize) -> Option<usize> {
        let t = usize::try_from(self.pose.uint(c, 173, -1)).ok()?;
        self.is_world_transform(t).then_some(t)
    }

    /// Whether a constraint is kept by the importer (`validate`): parented to a transform component (a bone for IK),
    /// a follow path's target a shape, a path or nothing.
    pub(super) fn valid_constraint(&self, c: usize) -> bool {
        let Some(kind) = self.pose.kind(c) else { return false };
        let Some(p) = self.parent[c] else { return false };
        if !self.is_transform(p) {
            return false;
        }
        match kind {
            IK_CONSTRAINT => matches!(self.pose.kind(p), Some(BONE) | Some(ROOT_BONE)),
            FOLLOW_PATH_CONSTRAINT => {
                let t = usize::try_from(self.pose.uint(c, 173, -1)).ok().and_then(|t| self.pose.kind(t));
                t.is_none_or(|k| k == SHAPE || PATHS.contains(&k))
            }
            _ => true,
        }
    }

    /// The constraints of a transform component, in child order (`_constraints`).
    pub(super) fn constraints_of(&self, id: usize) -> Vec<usize> {
        self.children[id].iter().copied().filter(|c| self.pose.kind(*c).is_some_and(|k| CONSTRAINTS.contains(&k)) && self.valid_constraint(*c)).collect()
    }

    fn is_bone(&self, id: usize) -> bool {
        matches!(self.pose.kind(id), Some(BONE) | Some(ROOT_BONE))
    }

    /// `IKConstraint._buildFKChain`: the constrained bone and up to `parentBoneCount` bones above it, top first.
    fn fk_chain(&self, ik: usize) -> Vec<usize> {
        let Some(mut bone) = self.parent[ik].filter(|b| self.is_bone(*b)) else { return vec![] };
        let mut count = self.pose.uint(ik, 175, 0);
        let mut bones = vec![bone];
        let mut hit_root = self.pose.kind(bone) == Some(ROOT_BONE);
        while !hit_root && count > 0 {
            let Some(p) = self.parent[bone].filter(|p| self.is_bone(*p)) else { break };
            count -= 1;
            bone = p;
            bones.push(bone);
            hit_root = self.pose.kind(bone) == Some(ROOT_BONE);
        }
        bones.reverse();
        bones
    }

    /// The IK constraints whose chain holds a bone (`Bone.peerConstraints`).
    fn peer_constraints(&self, bone: usize) -> Vec<usize> {
        (0..self.parent.len())
            .filter(|c| self.pose.kind(*c) == Some(IK_CONSTRAINT) && self.valid_constraint(*c) && self.fk_chain(*c).contains(&bone))
            .collect()
    }

    /// `Artboard.sortDependencies`: the components (and each shape's path composer, node `n + shape`) in the order
    /// `updateComponents` updates them.
    pub(super) fn dependency_order(&self) -> Vec<usize> {
        let n = self.parent.len();
        let mut dependents: Vec<Vec<usize>> = vec![vec![]; 2 * n];
        let mut add = |from: usize, to: usize| {
            if !dependents[from].contains(&to) {
                dependents[from].push(to);
            }
        };
        let skin_of = |id: usize| self.children[id].iter().rev().copied().find(|c| self.pose.kind(*c) == Some(SKIN));
        for id in 0..n {
            let Some(kind) = self.pose.kind(id) else { continue };
            let parent = self.parent[id];
            if self.is_transform(id) || kind == LAYOUT_COMPONENT {
                if let Some(p) = parent {
                    add(p, id);
                }
            }
            if kind == SHAPE {
                add(id, n + id);
                for &path in self.shape_paths.get(&id).map(Vec::as_slice).unwrap_or(&[]) {
                    add(path, n + id);
                }
            }
            if kind == POINTS_PATH {
                if let Some(s) = skin_of(id) {
                    add(s, id);
                }
            }
            if kind == MESH {
                if let Some(p) = parent {
                    add(p, id);
                }
                if let Some(s) = skin_of(id) {
                    add(s, id);
                }
            }
            if kind == SKIN {
                for &t in &self.children[id] {
                    if self.pose.kind(t) != Some(TENDON) {
                        continue;
                    }
                    let Some(bone) = usize::try_from(self.pose.uint(t, 95, -1)).ok().filter(|b| self.is_bone(*b)) else { continue };
                    add(bone, id);
                    for ik in self.peer_constraints(bone) {
                        if let Some(tip) = self.parent[ik] {
                            add(tip, id);
                        }
                    }
                }
            }
            if CONSTRAINTS.contains(&kind) && self.valid_constraint(id) {
                let constrained = parent.expect("valid");
                if kind == FOLLOW_PATH_CONSTRAINT {
                    if let Some(t) = usize::try_from(self.pose.uint(id, 173, -1)).ok() {
                        match self.pose.kind(t) {
                            Some(SHAPE) => add(n + t, id),
                            Some(k) if PATHS.contains(&k) => add(t, id),
                            _ => {}
                        }
                    }
                    add(id, constrained);
                } else {
                    add(constrained, id);
                    if let Some(t) = self.target(id) {
                        add(t, constrained);
                    }
                }
                if kind == IK_CONSTRAINT {
                    let chain = self.fk_chain(id);
                    for &bone in chain.iter().rev().skip(1) {
                        for &child in &self.children[bone] {
                            if self.is_transform(child) && !chain.contains(&child) {
                                add(constrained, child);
                            }
                        }
                    }
                }
            }
        }
        // DependencySorter: depth first from the artboard, each node after its dependents, reversed.
        fn visit(v: usize, deps: &[Vec<usize>], perm: &mut [bool], temp: &mut [bool], skip: &[bool], order: &mut Vec<usize>) -> bool {
            if skip[v] || perm[v] {
                return true;
            }
            if temp[v] {
                return false;
            }
            temp[v] = true;
            for &d in &deps[v] {
                if !visit(d, deps, perm, temp, skip, order) {
                    return false;
                }
            }
            perm[v] = true;
            order.push(v);
            true
        }
        let size = 2 * n;
        if size == 0 {
            return vec![];
        }
        let mut order = vec![];
        let (mut perm, mut temp) = (vec![false; size], vec![false; size]);
        if visit(0, &dependents, &mut perm, &mut temp, &vec![false; size], &mut order) {
            order.reverse();
            return order;
        }
        // TarjansDependencySorter: the nodes on cycles (strongly connected components of more than one node) skipped.
        let skip = cycle_nodes(&dependents);
        let mut order = vec![];
        let (mut perm, mut temp) = (vec![false; size], vec![false; size]);
        visit(0, &dependents, &mut perm, &mut temp, &skip, &mut order);
        order.reverse();
        order
    }

    /// `parentWorld`: the parent's world transform, identity when the parent isn't a world transform component.
    pub(super) fn parent_world(&self, id: usize) -> Mat {
        self.parent[id].filter(|p| self.is_world_transform(*p)).map_or(IDENTITY, |p| self.world[p])
    }

    /// The local x and y a transform component reads (`Node.x`, a bone's parent bone's length, a root bone's x).
    pub(super) fn local_xy(&self, id: usize) -> (f64, f64) {
        match self.pose.kind(id) {
            Some(BONE) => (self.parent[id].filter(|p| self.is_bone(*p)).map_or(0.0, |p| self.pose.num(p, 89, 0.0)), 0.0),
            Some(ROOT_BONE) => (self.pose.num(id, 90, 0.0), self.pose.num(id, 91, 0.0)),
            _ => (self.pose.num(id, 13, 0.0), self.pose.num(id, 14, 0.0)),
        }
    }

    /// `constraint.constrain(component)`.
    pub(super) fn constrain(&mut self, c: usize, component: usize) {
        let kind = self.pose.kind(c);
        let strength = self.pose.num(c, 172, 1.0);
        let target = self.target(c);
        let target_collapsed = target.is_some_and(|t| self.collapsed[t]);
        match kind {
            Some(IK_CONSTRAINT) => {
                if let Some(t) = target.filter(|_| !target_collapsed) {
                    self.ik(c, t, strength);
                }
            }
            Some(DISTANCE_CONSTRAINT) => {
                let Some(t) = target.filter(|_| !target_collapsed) else { return };
                let (tx, ty) = (self.world[t][4], self.world[t][5]);
                let (ox, oy) = (self.world[component][4], self.world[component][5]);
                let (mut dx, mut dy) = (ox - tx, oy - ty);
                let current = (dx * dx + dy * dy).sqrt();
                let distance = self.pose.num(c, 177, 100.0);
                match self.pose.uint(c, 178, 0) {
                    0 if current < distance => return,
                    1 if current > distance => return,
                    _ => {}
                }
                if current < 0.001 {
                    return;
                }
                dx = dx * (1.0 / current) * distance;
                dy = dy * (1.0 / current) * distance;
                let (px, py) = (tx + dx, ty + dy);
                // Vec2D.lerp(position, ourTranslation, position, strength).
                let (px, py) = (ox + (px - ox) * strength, oy + (py - oy) * strength);
                self.world[component][4] = st(px);
                self.world[component][5] = st(py);
            }
            Some(TRANSFORM_CONSTRAINT) | Some(FOLLOW_PATH_CONSTRAINT) => {
                let follow = kind == Some(FOLLOW_PATH_CONSTRAINT);
                let target_raw = usize::try_from(self.pose.uint(c, 173, -1)).ok().filter(|t| self.is_world_transform(*t));
                let Some(t) = target_raw.filter(|t| !self.collapsed[*t]) else { return };
                let transform_a = self.world[component];
                let mut transform_b = if follow {
                    self.follow_path_transform(c, t, component)
                } else {
                    // targetTransform: the target's world × its constraint bounds' origin (empty bounds at 0, 0).
                    let (ox, oy) = (self.pose.num(c, 372, 0.0), self.pose.num(c, 373, 0.0));
                    let b = self.constraint_bounds(t);
                    stm(mul(self.world[t], [1.0, 0.0, 0.0, 1.0, st(b.0 + b.2 * ox), st(b.1 + b.3 * oy)]))
                };
                if self.pose.uint(c, 179, 0) == 1 {
                    let Some(inverse) = invert(self.parent_world(t)) else { return };
                    transform_b = stm(mul(stm(inverse), transform_b));
                }
                if self.pose.uint(c, 180, 0) == 1 && self.parent[component].is_some() {
                    transform_b = stm(mul(self.parent_world(component), transform_b));
                }
                let a = decompose(transform_a);
                let mut b = decompose(transform_b);
                let ti = 1.0 - strength;
                if follow {
                    if !self.pose.flag(c, 364, true) {
                        b[4] = st(modulo(a[4], PI * 2.0));
                    }
                    b[0] = st(a[0] * ti + b[0] * strength);
                    b[1] = st(a[1] * ti + b[1] * strength);
                    b[2] = a[2];
                    b[3] = a[3];
                    b[5] = a[5];
                } else {
                    let diff = angle_diff(a[4], b[4]);
                    b[4] = st(modulo(a[4], PI * 2.0) + diff * strength);
                    for i in [0, 1, 2, 3, 5] {
                        b[i] = st(a[i] * ti + b[i] * strength);
                    }
                }
                self.world[component] = compose(b);
            }
            Some(TRANSLATION_CONSTRAINT) => {
                if target_collapsed {
                    return;
                }
                let transform_a = self.world[component];
                let (ax, ay) = (transform_a[4], transform_a[5]);
                let (mut bx, mut by);
                let local_dest = self.pose.uint(c, 180, 0) == 1;
                match target {
                    None => {
                        bx = ax;
                        by = ay;
                    }
                    Some(t) => {
                        let mut transform_b = self.world[t];
                        if self.pose.uint(c, 179, 0) == 1 {
                            let Some(inverse) = invert(self.parent_world(t)) else { return };
                            transform_b = stm(mul(stm(inverse), transform_b));
                        }
                        bx = transform_b[4];
                        by = transform_b[5];
                        let (x, y) = self.local_xy(component);
                        let offset = self.pose.flag(c, 188, false);
                        if !self.pose.flag(c, 189, true) {
                            bx = if local_dest { 0.0 } else { ax };
                        } else {
                            bx *= self.pose.num(c, 182, 1.0);
                            if offset {
                                bx += x;
                            }
                        }
                        if !self.pose.flag(c, 192, true) {
                            by = if local_dest { 0.0 } else { ay };
                        } else {
                            by *= self.pose.num(c, 185, 1.0);
                            if offset {
                                by += y;
                            }
                        }
                        if local_dest {
                            (bx, by) = apply(self.parent_world(component), (bx, by));
                        }
                    }
                }
                let clamp_local = self.pose.uint(c, 195, 0) == 1;
                if clamp_local {
                    let Some(inverse) = invert(self.parent_world(component)) else { return };
                    (bx, by) = apply(stm(inverse), (bx, by));
                }
                let (min, max, min_y, max_y) = (self.pose.flag(c, 190, false), self.pose.flag(c, 191, false), self.pose.flag(c, 193, false), self.pose.flag(c, 194, false));
                if max && bx > self.pose.num(c, 184, 0.0) {
                    bx = self.pose.num(c, 184, 0.0);
                }
                if min && bx < self.pose.num(c, 183, 0.0) {
                    bx = self.pose.num(c, 183, 0.0);
                }
                if max_y && by > self.pose.num(c, 187, 0.0) {
                    by = self.pose.num(c, 187, 0.0);
                }
                if min_y && by < self.pose.num(c, 186, 0.0) {
                    by = self.pose.num(c, 186, 0.0);
                }
                if clamp_local {
                    (bx, by) = apply(self.parent_world(component), (bx, by));
                }
                let ti = 1.0 - strength;
                self.world[component][4] = st(ax * ti + bx * strength);
                self.world[component][5] = st(ay * ti + by * strength);
            }
            Some(SCALE_CONSTRAINT) | Some(ROTATION_CONSTRAINT) => {
                if target_collapsed {
                    return;
                }
                let scale = kind == Some(SCALE_CONSTRAINT);
                let transform_a = self.world[component];
                let a = decompose(transform_a);
                let local_dest = self.pose.uint(c, 180, 0) == 1;
                let mut b;
                match target {
                    None => b = a,
                    Some(t) => {
                        let mut transform_b = self.world[t];
                        if self.pose.uint(c, 179, 0) == 1 {
                            let Some(inverse) = invert(self.parent_world(t)) else { return };
                            transform_b = stm(mul(stm(inverse), transform_b));
                        }
                        b = decompose(transform_b);
                        let offset = self.pose.flag(c, 188, false);
                        if scale {
                            if !self.pose.flag(c, 189, true) {
                                b[2] = if local_dest { 1.0 } else { a[2] };
                            } else {
                                b[2] = st(b[2] * self.pose.num(c, 182, 1.0));
                                if offset {
                                    b[2] = st(b[2] * self.pose.num(component, 16, 1.0));
                                }
                            }
                            if !self.pose.flag(c, 192, true) {
                                b[3] = if local_dest { 1.0 } else { a[3] };
                            } else {
                                b[3] = st(b[3] * self.pose.num(c, 185, 1.0));
                                if offset {
                                    b[3] = st(b[3] * self.pose.num(component, 17, 1.0));
                                }
                            }
                        } else if !self.pose.flag(c, 189, true) {
                            b[4] = if local_dest { 0.0 } else { a[4] };
                        } else {
                            b[4] = st(b[4] * self.pose.num(c, 182, 1.0));
                            if offset {
                                b[4] = st(b[4] + self.pose.num(component, 15, 0.0));
                            }
                        }
                        if local_dest {
                            b = decompose(stm(mul(self.parent_world(component), compose(b))));
                        }
                    }
                }
                let clamp_local = self.pose.uint(c, 195, 0) == 1;
                if clamp_local {
                    let Some(inverse) = invert(self.parent_world(component)) else { return };
                    b = decompose(stm(mul(stm(inverse), compose(b))));
                }
                let (min, max) = (self.pose.flag(c, 190, false), self.pose.flag(c, 191, false));
                let (lo, hi) = (self.pose.num(c, 183, 0.0), self.pose.num(c, 184, 0.0));
                if scale {
                    if max && b[2] > hi {
                        b[2] = st(hi);
                    }
                    if min && b[2] < lo {
                        b[2] = st(lo);
                    }
                    let (min_y, max_y) = (self.pose.flag(c, 193, false), self.pose.flag(c, 194, false));
                    let (lo_y, hi_y) = (self.pose.num(c, 186, 0.0), self.pose.num(c, 187, 0.0));
                    if max_y && b[3] > hi_y {
                        b[3] = st(hi_y);
                    }
                    if min_y && b[3] < lo_y {
                        b[3] = st(lo_y);
                    }
                } else {
                    if max && b[4] > hi {
                        b[4] = st(hi);
                    }
                    if min && b[4] < lo {
                        b[4] = st(lo);
                    }
                }
                if clamp_local {
                    b = decompose(stm(mul(self.parent_world(component), compose(b))));
                }
                let ti = 1.0 - strength;
                let mut out = a;
                if scale {
                    out[2] = st(a[2] * ti + b[2] * strength);
                    out[3] = st(a[3] * ti + b[3] * strength);
                } else {
                    out[4] = st(a[4] + angle_diff(a[4], b[4]) * strength);
                }
                self.world[component] = compose(out);
            }
            _ => {}
        }
    }

    /// The bounds a transform constraint places its origin in (`constraintBounds`: empty at the origin, a layout's or a
    /// text's local bounds), as (left, top, width, height).
    fn constraint_bounds(&self, t: usize) -> (f64, f64, f64, f64) {
        match self.pose.kind(t) {
            Some(LAYOUT_COMPONENT) => self.layout.get(&t).map_or((0.0, 0.0, 0.0, 0.0), |b| (0.0, 0.0, b.2, b.3)),
            // Text.constraintBounds: its local bounds.
            Some(TEXT) => self.text_render(t).map_or((0.0, 0.0, 0.0, 0.0), |r| r.local_bounds),
            _ => (0.0, 0.0, 0.0, 0.0),
        }
    }

    /// `FollowPathConstraint.targetTransform`: the point at `distance` along the target's world path (its paths'
    /// geometry by their path transforms), turned along the path when `orient`.
    fn follow_path_transform(&self, c: usize, t: usize, component: usize) -> Mat {
        let path = match self.follow_paths.get(&c) {
            Some(p) => p,
            None => return self.world[t],
        };
        let metrics: Vec<skia_safe::ContourMeasure> = ContourMeasureIter::new(path, false, None).collect();
        if metrics.is_empty() {
            return IDENTITY;
        }
        let total: f64 = metrics.iter().map(|m| m.length() as f64).sum();
        let distance = self.pose.num(c, 363, 0.0);
        let mut actual = modulo(distance, 1.0);
        if distance != 0.0 && actual == 0.0 {
            actual = 1.0;
        }
        let mut units = total * actual.clamp(0.0, 1.0);
        let mut metric = &metrics[0];
        for m in &metrics {
            metric = m;
            if units <= m.length() as f64 {
                break;
            }
            units -= m.length() as f64;
        }
        // Flutter's `getTangentForOffset` clamps the distance to the contour.
        let Some((pos, tan)) = metric.pos_tan(units.clamp(0.0, metric.length() as f64) as f32) else { return IDENTITY };
        let mut b = self.world[t];
        if self.pose.flag(c, 364, true) {
            let r = (tan.y as f64).atan2(tan.x as f64);
            b = stm([r.cos(), r.sin(), -r.sin(), r.cos(), 0.0, 0.0]);
        }
        let offset = if self.pose.flag(c, 365, false) { (self.transform[component][4], self.transform[component][5]) } else { (0.0, 0.0) };
        b[4] = st(pos.x as f64 + offset.0);
        b[5] = st(pos.y as f64 + offset.1);
        b
    }

    /// `FollowPathConstraint.update`: its target's paths in world space (a shape's paths, or the path itself).
    pub(super) fn update_follow_path(&mut self, c: usize) {
        let Some(t) = usize::try_from(self.pose.uint(c, 173, -1)).ok() else { return };
        let paths: Vec<usize> = match self.pose.kind(t) {
            Some(SHAPE) => self.shape_paths.get(&t).cloned().unwrap_or_default(),
            Some(k) if PATHS.contains(&k) => vec![t],
            _ => return,
        };
        let mut b = PathBuilder::new();
        for p in paths {
            let Some(kind) = self.pose.kind(p) else { continue };
            let Some(geometry) = self.path_of(p, kind) else { continue };
            let transform = if self.skin(p).is_some() { IDENTITY } else { self.world[p] };
            b.add_path_with_transform(&geometry, &sk_matrix(transform), None);
        }
        self.follow_paths.insert(c, b.detach());
    }

    /// `IKConstraint.constrain`.
    fn ik(&mut self, c: usize, target: usize, strength: f64) {
        let chain = self.fk_chain(c);
        if chain.is_empty() {
            return;
        }
        let world_target = (self.world[target][4], self.world[target][5]);
        let mut links: Vec<Link> = vec![];
        for &bone in &chain {
            let inverse = stm(invert(self.parent_world(bone)).unwrap_or(IDENTITY));
            self.transform[bone] = stm(mul(inverse, self.world[bone]));
            links.push(Link { bone, angle: 0.0, components: decompose(self.transform[bone]), parent_world_inverse: inverse });
        }
        match links.len() {
            1 => self.solve1(&mut links, world_target),
            2 => self.solve2(&mut links, 0, 1, world_target, self.pose.flag(c, 174, false)),
            len => {
                let last = len - 1;
                for i in 0..last {
                    self.solve2(&mut links, i, last, world_target, self.pose.flag(c, 174, false));
                    for j in i + 1..last {
                        if let Some(inv) = invert(self.parent_world(links[j].bone)) {
                            links[j].parent_world_inverse = stm(inv);
                        }
                    }
                }
            }
        }
        if strength != 1.0 {
            for i in 0..links.len() {
                let from = modulo(links[i].components[4], PI * 2.0);
                let to = modulo(links[i].angle, PI * 2.0);
                let mut diff = to - from;
                if diff > PI {
                    diff -= PI * 2.0;
                } else if diff < -PI {
                    diff += PI * 2.0;
                }
                let angle = from + diff * strength;
                self.constrain_rotation(&links[i], angle);
            }
        }
    }

    fn tip_world(&self, bone: usize) -> (f64, f64) {
        apply(self.world[bone], (self.pose.num(bone, 89, 0.0), 0.0))
    }

    fn solve1(&mut self, links: &mut [Link], target: (f64, f64)) {
        let iworld = links[0].parent_world_inverse;
        let a = (self.world[links[0].bone][4], self.world[links[0].bone][5]);
        let to = (target.0 - a.0, target.1 - a.1);
        let local = (iworld[0] * to.0 + iworld[2] * to.1, iworld[1] * to.0 + iworld[3] * to.1);
        let r = local.1.atan2(local.0);
        self.constrain_rotation(&links[0], r);
        links[0].angle = r;
    }

    fn solve2(&mut self, links: &mut [Link], i1: usize, i2: usize, target: (f64, f64), invert_direction: bool) {
        let (b1, b2) = (links[i1].bone, links[i2].bone);
        let first_child = i1 + 1;
        let iworld = links[i1].parent_world_inverse;
        let pa = apply(iworld, (self.world[b1][4], self.world[b1][5]));
        let pc = apply(iworld, (self.world[links[first_child].bone][4], self.world[links[first_child].bone][5]));
        let pb = apply(iworld, self.tip_world(b2));
        let pbt = apply(iworld, target);
        let len = |v: (f64, f64)| (v.0 * v.0 + v.1 * v.1).sqrt();
        let av = (pb.0 - pc.0, pb.1 - pc.1);
        let a = len(av);
        let bv = (pc.0 - pa.0, pc.1 - pa.1);
        let b = len(bv);
        let cv = (pbt.0 - pa.0, pbt.1 - pa.1);
        let c = len(cv);
        if b == 0.0 || c == 0.0 {
            return;
        }
        let aa = ((-a * a + b * b + c * c) / (2.0 * b * c)).clamp(-1.0, 1.0).acos();
        let cc = ((a * a + b * b - c * c) / (2.0 * a * b)).clamp(-1.0, 1.0).acos();
        let cv_angle = cv.1.atan2(cv.0);
        let (r1, r2);
        if self.parent[b2] != Some(b1) {
            let second_inverse = links[i1 + 2].parent_world_inverse;
            let pc = (self.world[links[first_child].bone][4], self.world[links[first_child].bone][5]);
            let pb = self.tip_world(b2);
            let avec = (pb.0 - pc.0, pb.1 - pc.1);
            let av_local = (second_inverse[0] * avec.0 + second_inverse[2] * avec.1, second_inverse[1] * avec.0 + second_inverse[3] * avec.1);
            let correction = -av_local.1.atan2(av_local.0);
            if invert_direction {
                r1 = cv_angle - aa;
                r2 = -cc + PI + correction;
            } else {
                r1 = aa + cv_angle;
                r2 = cc - PI + correction;
            }
        } else if invert_direction {
            r1 = cv_angle - aa;
            r2 = -cc + PI;
        } else {
            r1 = aa + cv_angle;
            r2 = cc - PI;
        }
        self.constrain_rotation(&links[i1], r1);
        self.constrain_rotation(&links[first_child], r2);
        if first_child != i2 {
            self.world[b2] = stm(mul(self.parent_world(b2), self.transform[b2]));
        }
        links[i1].angle = r1;
        links[first_child].angle = r2;
    }

    /// `_constrainRotation`: the bone's transform rebuilt with that rotation from its decomposed parts, and its world.
    fn constrain_rotation(&mut self, link: &Link, rotation: f64) {
        let bone = link.bone;
        let mut t = if rotation == 0.0 { IDENTITY } else { stm([rotation.cos(), rotation.sin(), -rotation.sin(), rotation.cos(), 0.0, 0.0]) };
        let c = link.components;
        t[4] = c[0];
        t[5] = c[1];
        t[0] *= c[2];
        t[1] *= c[2];
        t[2] *= c[3];
        t[3] *= c[3];
        if c[5] != 0.0 {
            t[2] = t[0] * c[5] + t[2];
            t[3] = t[1] * c[5] + t[3];
        }
        self.transform[bone] = stm(t);
        self.world[bone] = stm(mul(self.parent_world(bone), self.transform[bone]));
    }
}

/// The nodes on a cycle of the graph (Tarjan's strongly connected components of more than one node).
fn cycle_nodes(deps: &[Vec<usize>]) -> Vec<bool> {
    let n = deps.len();
    let mut index = vec![usize::MAX; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack = vec![];
    let mut next = 0;
    let mut out = vec![false; n];
    fn strong(v: usize, deps: &[Vec<usize>], index: &mut [usize], low: &mut [usize], on_stack: &mut [bool], stack: &mut Vec<usize>, next: &mut usize, out: &mut [bool]) {
        index[v] = *next;
        low[v] = *next;
        *next += 1;
        stack.push(v);
        on_stack[v] = true;
        for &w in &deps[v] {
            if index[w] == usize::MAX {
                strong(w, deps, index, low, on_stack, stack, next, out);
                low[v] = low[v].min(low[w]);
            } else if on_stack[w] {
                low[v] = low[v].min(index[w]);
            }
        }
        if low[v] == index[v] {
            let mut component = vec![];
            while let Some(w) = stack.pop() {
                on_stack[w] = false;
                component.push(w);
                if w == v {
                    break;
                }
            }
            if component.len() > 1 {
                for w in component {
                    out[w] = true;
                }
            }
        }
    }
    strong(0, deps, &mut index, &mut low, &mut on_stack, &mut stack, &mut next, &mut out);
    out
}
