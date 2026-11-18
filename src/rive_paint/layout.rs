//! Layout components as rive 0.13.20 places them (rive_core/layout_component.dart, the layout part of
//! `Artboard.advanceInternal`): each LayoutComponent (the artboard is one) a Yoga node whose style `_syncStyle` sets
//! from its LayoutComponentStyle, its LayoutComponent children its node's children, the artboard's node laid out in its
//! width and height (`calculateLayout`, left to right); then each layout's bounds (`updateLayoutBounds`), the size it
//! gives the texts, images and nested artboards inside it (`propagateSize` → `controlSize`), and its world transform
//! (its parent's × its position). Yoga is rive_common's own (third_party/rive_yoga, compiled by build.rs), called through
//! the bindings `layout_engine_ffi.dart` calls.
//!
//! The layout of a frame runs before its controllers apply: it reads the values of the frame before (the file's at the
//! first frame). A layout that animates (`animationStyle` custom or inherited, an interpolation other than hold, a
//! time) moves from its bounds before towards the laid out ones over that time (`_applyInterpolation`), frame by frame
//! from its start at 0 × 0 in the corner.

use super::*;
use std::os::raw::c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct YgLayout {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

extern "C" {
    fn makeYogaStyle() -> *mut c_void;
    fn disposeYogaStyle(style: *mut c_void);
    fn makeYogaNode() -> *mut c_void;
    fn disposeYogaNode(node: *mut c_void);
    fn yogaNodeSetStyle(node: *mut c_void, style: *mut c_void);
    fn yogaNodeInsertChild(node: *mut c_void, child: *mut c_void, index: i32);
    fn yogaNodeCalculateLayout(node: *mut c_void, width: f32, height: f32, direction: i32);
    fn yogaNodeGetLayout(node: *mut c_void) -> YgLayout;
    fn yogaStyleSetFlexDirection(style: *mut c_void, v: i32);
    fn yogaStyleSetJustifyContent(style: *mut c_void, v: i32);
    fn yogaStyleSetAlignItems(style: *mut c_void, v: i32);
    fn yogaStyleSetAlignSelf(style: *mut c_void, v: i32);
    fn yogaStyleSetPositionType(style: *mut c_void, v: i32);
    fn yogaStyleSetFlexWrap(style: *mut c_void, v: i32);
    fn yogaStyleSetDisplay(style: *mut c_void, v: i32);
    fn yogaStyleSetFlex(style: *mut c_void, v: f32);
    fn yogaStyleSetFlexGrow(style: *mut c_void, v: f32);
    fn yogaStyleSetMargin(style: *mut c_void, edge: i32, value: f32, unit: i32);
    fn yogaStyleSetPosition(style: *mut c_void, edge: i32, value: f32, unit: i32);
    fn yogaStyleSetPadding(style: *mut c_void, edge: i32, value: f32, unit: i32);
    fn yogaStyleSetBorder(style: *mut c_void, edge: i32, value: f32, unit: i32);
    fn yogaStyleSetGap(style: *mut c_void, gutter: i32, value: f32, unit: i32);
    fn yogaStyleSetDimension(style: *mut c_void, dimension: i32, value: f32, unit: i32);
    fn yogaStyleSetMinDimension(style: *mut c_void, dimension: i32, value: f32, unit: i32);
    fn yogaStyleSetMaxDimension(style: *mut c_void, dimension: i32, value: f32, unit: i32);
}

const LAYOUT_STYLE: u64 = 420;
// LayoutUnit.
const POINT: i64 = 1;
const AUTO: i64 = 3;
// LayoutAlign, LayoutJustify.
const ALIGN_AUTO: i32 = 0;
const FLEX_START: i32 = 1;
const CENTER: i32 = 2;
const FLEX_END: i32 = 3;
const STRETCH: i32 = 4;
const JUSTIFY_START: i32 = 0;
const JUSTIFY_CENTER: i32 = 1;
const JUSTIFY_END: i32 = 2;
const SPACE_BETWEEN: i32 = 3;

/// What a layout pass leaves: each layout's bounds in its parent (left, top, width, height), the size it gives each
/// text, and the values it sets (`controlSize`: the scale of images and nested artboards, the width and height of
/// parametric paths).
#[derive(Default)]
pub(super) struct Placed {
    pub(super) bounds: HashMap<usize, (f64, f64, f64, f64)>,
    pub(super) text_sizes: HashMap<usize, (f64, f64)>,
    pub(super) writes: Vec<(usize, u64, f64)>,
}

/// The Yoga nodes and styles of a pass, freed after it.
struct Nodes(Vec<(*mut c_void, *mut c_void)>);

impl Drop for Nodes {
    fn drop(&mut self) {
        for &(n, s) in &self.0 {
            unsafe {
                disposeYogaNode(n);
                disposeYogaStyle(s);
            }
        }
    }
}

/// Whether the artboard lays anything out (a layout component, or a style on the artboard).
pub(super) fn has_layout(pose: &Pose) -> bool {
    (0..pose.board.objects.len()).any(|i| pose.kind(i) == Some(LAYOUT_COMPONENT))
}

/// The layout pass of an artboard's scene (its values those the layout reads), with its mounted nested artboards'
/// sizes (`originalArtboardWidth` / `Height`).
/// `fonts_ready` false: `Text._defaultFont` (static) isn't set yet — the first layout pass of an app, before any text
/// updated — and a text measures 0 × 0; the shaping that sets it marks the layout dirty again for the next frame.
pub(super) fn place(scene: &Scene, nested_sizes: &HashMap<usize, (f64, f64)>, fonts_ready: bool) -> Placed {
    let p = &scene.pose;
    let n = p.board.objects.len();
    let layouts: Vec<usize> = (0..n).filter(|i| *i == 0 || p.kind(*i) == Some(LAYOUT_COMPONENT)).collect();
    let mut nodes = Nodes(vec![]);
    let mut node_of: HashMap<usize, *mut c_void> = HashMap::new();
    for &l in &layouts {
        let (node, style) = unsafe { (makeYogaNode(), makeYogaStyle()) };
        nodes.0.push((node, style));
        node_of.insert(l, node);
        // The artboard's own style is never resolved (`ArtboardImporter.resolve` calls `onAddedDirty` on every object
        // but the artboard): its node keeps Yoga's default style.
        if let Some(st) = layout_style(p, l) {
            scene.sync_style(l, st, style, nested_sizes, fonts_ready);
            unsafe { yogaNodeSetStyle(node, style) };
        }
    }
    // syncLayoutChildren: a layout's LayoutComponent children, in child order.
    for &l in &layouts {
        let mut i = 0;
        for &c in &scene.children[l] {
            if p.kind(c) == Some(LAYOUT_COMPONENT) {
                unsafe { yogaNodeInsertChild(node_of[&l], node_of[&c], i) };
                i += 1;
            }
        }
    }
    let (w, h) = (p.num(0, 7, 0.0), p.num(0, 8, 0.0));
    unsafe { yogaNodeCalculateLayout(node_of[&0], w as f32, h as f32, 1) };
    let mut placed = Placed::default();
    for &l in &layouts {
        let y = unsafe { yogaNodeGetLayout(node_of[&l]) };
        let b = (y.left as f64, y.top as f64, y.width as f64, y.height as f64);
        placed.bounds.insert(l, b);
        // updateLayoutBounds: nothing changes when the bounds are those it starts with (all 0: a node Yoga skips,
        // `display: none`), the size isn't given to its children then.
        if l != 0 && b != (0.0, 0.0, 0.0, 0.0) {
            scene.propagate_size(l, (b.2, b.3), nested_sizes, &mut placed);
        }
    }
    placed
}

/// A layout's LayoutComponentStyle (`styleId`).
fn layout_style(p: &Pose, l: usize) -> Option<usize> {
    if l == 0 {
        return None;
    }
    usize::try_from(p.uint(l, 494, -1)).ok().filter(|s| p.kind(*s) == Some(LAYOUT_STYLE))
}

/// A layout's animation (`animates`, `interpolation`, `interpolator`, `interpolationTime`, with `inherit` taking its
/// layout parent's).
#[derive(Clone, Copy)]
struct Animates {
    interpolation: i64,
    interpolator: Option<usize>,
    time: f64,
}

fn animation_of(p: &Pose, scene: &Scene, l: usize) -> Animates {
    let none = Animates { interpolation: 0, interpolator: None, time: 0.0 };
    let Some(st) = layout_style(p, l) else { return none };
    match p.uint(st, 589, 0) {
        2 => Animates { interpolation: p.uint(st, 590, 0), interpolator: usize::try_from(p.uint(st, 591, -1)).ok(), time: p.num(st, 592, 0.0) },
        1 => {
            let parent = scene.layout_parent(l);
            if parent == l || parent == 0 { none } else { animation_of(p, scene, parent) }
        }
        _ => none,
    }
}

/// A layout's state across frames: where it is and how big (`_layoutLocation`, `_layoutSize`), its animation's.
#[derive(Clone, Copy, Default)]
struct LayoutState {
    bounds: (f64, f64, f64, f64),
    from: (f64, f64, f64, f64),
    to: (f64, f64, f64, f64),
    elapsed: f64,
}

/// The layout passes of the frames played so far with the layouts' animations (`LayoutComponent` state across
/// frames): what `place` leaves after the last.
#[derive(Clone, Default)]
pub(super) struct LayoutSim {
    animated: bool,
    states: HashMap<usize, LayoutState>,
    writes: Vec<(usize, u64, f64)>,
    text_sizes: HashMap<usize, (f64, f64)>,
}

impl LayoutSim {
    /// `animated`: some layout of the artboard (whose file values `pose` has) animates; else only the last frame's
    /// pass counts.
    pub(super) fn new(pose: Pose) -> Self {
        let scene = Scene::build(pose);
        let animated = (0..scene.parent.len()).any(|l| scene.pose.kind(l) == Some(LAYOUT_COMPONENT) && animation_of(&scene.pose, &scene, l).interpolation != 0);
        LayoutSim { animated, ..Default::default() }
    }

    /// The values the layout set so far (`controlSize`).
    pub(super) fn writes(&self) -> &[(usize, u64, f64)] {
        &self.writes
    }

    /// The pass of frame `k` (of `frames`; `last` the index of the frame drawn), reading `pose`, then the animations
    /// advance by the frame's time.
    pub(super) fn step(&mut self, k: usize, frames: &[f64], last: usize, pose: Pose, nested_sizes: &HashMap<usize, (f64, f64)>) {
        if !self.animated && k != last {
            return;
        }
        let scene = Scene::build(pose);
        let pass = place(&scene, nested_sizes, k >= 1);
        let p = &scene.pose;
        for l in (1..scene.parent.len()).filter(|l| p.kind(*l) == Some(LAYOUT_COMPONENT)) {
            let new = pass.bounds.get(&l).copied().unwrap_or_default();
            let a = animation_of(p, &scene, l);
            let positioned_relative = layout_style(p, l).is_some_and(|st| p.uint(st, 597, 1) == 1);
            let animates = positioned_relative && a.interpolation != 0 && a.time > 0.0;
            let s = self.states.entry(l).or_default();
            // updateLayoutBounds.
            let mut propagate = None;
            if animates {
                if s.to != new {
                    s.from = s.bounds;
                    s.to = new;
                    propagate = Some(if s.bounds.2 == 0.0 && s.bounds.3 == 0.0 { (new.2, new.3) } else { (s.bounds.2, s.bounds.3) });
                }
            } else if s.bounds != new {
                s.bounds = new;
                propagate = Some((new.2, new.3));
            }
            if let Some(size) = propagate {
                let mut one = Placed::default();
                scene.propagate_size(l, size, nested_sizes, &mut one);
                for w in one.writes {
                    self.writes.retain(|x| !(x.0 == w.0 && x.1 == w.1));
                    self.writes.push(w);
                }
                self.text_sizes.extend(one.text_sizes);
            }
            // advance: `_applyInterpolation`.
            if animates && s.to != s.bounds {
                if s.elapsed >= a.time {
                    s.bounds = s.to;
                    s.elapsed = 0.0;
                } else {
                    let f = s.elapsed / a.time;
                    let eased = a.interpolation == 1 || a.interpolator.is_some();
                    let lerp = |from: f64, to: f64| -> f64 {
                        if a.interpolation == 1 {
                            from + f * (to - from)
                        } else {
                            match a.interpolator.and_then(|i| p.kind(i).map(|k| (k, i))) {
                                Some((k, i)) if k != CUBIC_VALUE => from + (to - from) * p.ease(k, i, f),
                                _ => from,
                            }
                        }
                    };
                    if eased && (s.to.0 != s.bounds.0 || s.to.1 != s.bounds.1) {
                        s.bounds.0 = lerp(s.from.0, s.to.0);
                        s.bounds.1 = lerp(s.from.1, s.to.1);
                    }
                    if eased && (s.to.2 != s.bounds.2 || s.to.3 != s.bounds.3) {
                        s.bounds.2 = lerp(s.from.2, s.to.2);
                        s.bounds.3 = lerp(s.from.3, s.to.3);
                    }
                    s.elapsed += frames[k];
                }
            }
        }
    }

    pub(super) fn placed(&self) -> Placed {
        Placed { bounds: self.states.iter().map(|(l, s)| (*l, s.bounds)).collect(), text_sizes: self.text_sizes.clone(), writes: self.writes.clone() }
    }
}

impl Scene<'_> {
    /// The LayoutComponent ancestor of a component, else the artboard (`layoutParent`).
    fn layout_parent(&self, id: usize) -> usize {
        let mut at = self.parent[id];
        while let Some(a) = at {
            if self.pose.kind(a) == Some(LAYOUT_COMPONENT) {
                return a;
            }
            at = self.parent[a];
        }
        0
    }

    /// Calls `f` on the components under `id` (`forEachChild`: depth first, not below a child `f` answers false for).
    fn for_each_child(&self, id: usize, f: &mut dyn FnMut(usize) -> bool) {
        for &c in &self.children[id] {
            if f(c) {
                self.for_each_child(c, f);
            }
        }
    }

    /// `computeIntrinsicSize` of a Sizable: a text measured (`_measure`), an image or nested artboard by its scale.
    fn intrinsic_size(&self, c: usize, min: (f64, f64), max: (f64, f64), nested_sizes: &HashMap<usize, (f64, f64)>, fonts_ready: bool) -> Option<(f64, f64)> {
        let p = &self.pose;
        match p.kind(c)? {
            TEXT => Some(if fonts_ready { self.text_measure(c, max).unwrap_or((0.0, 0.0)) } else { (0.0, 0.0) }),
            IMAGE => {
                let (w, h) = self.image_size(c)?;
                Some((w * p.num(c, 16, 1.0), h * p.num(c, 17, 1.0)))
            }
            // ParametricPath: its width and height.
            k if PATHS.contains(&k) && k != POINTS_PATH => Some((p.num(c, 20, 0.0), p.num(c, 21, 0.0))),
            NESTED_ARTBOARD => match nested_sizes.get(&c) {
                Some(&(w, h)) => Some((w * p.num(c, 16, 1.0), h * p.num(c, 17, 1.0))),
                None => Some(min),
            },
            _ => None,
        }
    }

    /// `_syncStyle`.
    fn sync_style(&self, l: usize, st: usize, style: *mut c_void, nested_sizes: &HashMap<usize, (f64, f64)>, fonts_ready: bool) {
        let p = &self.pose;
        let units = |key: u64| p.uint(st, key, 0);
        let v = |key: u64| p.num(st, key, 0.0) as f32;
        let (width_units, height_units) = (p.uint(st, 607, 1), p.uint(st, 608, 1));
        let (mut set_w, mut set_h) = (false, false);
        unsafe {
            if p.flag(st, 606, false) && (width_units == AUTO || height_units == AUTO) {
                let min = (if p.uint(st, 627, 0) == POINT { v(502) as f64 } else { 0.0 }, if p.uint(st, 628, 0) == POINT { v(503) as f64 } else { 0.0 });
                let max = (
                    if p.uint(st, 629, 0) == POINT { v(500) as f64 } else { f64::INFINITY },
                    if p.uint(st, 630, 0) == POINT { v(501) as f64 } else { f64::INFINITY },
                );
                let mut size: Option<(f64, f64)> = None;
                self.for_each_child(l, &mut |c| {
                    if p.kind(c) == Some(LAYOUT_COMPONENT) {
                        return false;
                    }
                    if let Some(s) = self.intrinsic_size(c, min, max, nested_sizes, fonts_ready) {
                        let cur = size.unwrap_or((0.0, 0.0));
                        size = Some((cur.0.max(s.0), cur.1.max(s.1)));
                    }
                    true
                });
                if let Some(s) = size {
                    if width_units == AUTO {
                        set_w = true;
                        yogaStyleSetDimension(style, 0, s.0 as f32, POINT as i32);
                    }
                    if height_units == AUTO {
                        set_h = true;
                        yogaStyleSetDimension(style, 1, s.1 as f32, POINT as i32);
                    }
                }
            }
            if !set_w {
                yogaStyleSetDimension(style, 0, p.num(l, 7, 0.0) as f32, width_units as i32);
            }
            if !set_h {
                yogaStyleSetDimension(style, 1, p.num(l, 8, 0.0) as f32, height_units as i32);
            }
            let parent_direction = layout_style(p, self.layout_parent(l)).map(|s| p.uint(s, 598, 2));
            let is_row = matches!(parent_direction, Some(2) | Some(3));
            let is_column = matches!(parent_direction, Some(0) | Some(1));
            let scale = p.uint(st, 546, 0);
            match scale & 0xF {
                0 if is_row => yogaStyleSetFlexGrow(style, 0.0),
                1 => {
                    if is_row {
                        yogaStyleSetFlexGrow(style, 1.0)
                    } else {
                        yogaStyleSetAlignSelf(style, STRETCH)
                    }
                }
                2 => {
                    if is_row {
                        yogaStyleSetFlexGrow(style, 0.0)
                    } else {
                        yogaStyleSetAlignSelf(style, ALIGN_AUTO)
                    }
                }
                _ => {}
            }
            match (scale >> 4) & 0xF {
                0 if is_column => yogaStyleSetFlexGrow(style, 0.0),
                1 => {
                    if is_column {
                        yogaStyleSetFlexGrow(style, 1.0)
                    } else {
                        yogaStyleSetAlignSelf(style, STRETCH)
                    }
                }
                2 => {
                    if is_column {
                        yogaStyleSetFlexGrow(style, 0.0)
                    } else {
                        yogaStyleSetAlignSelf(style, ALIGN_AUTO)
                    }
                }
                _ => {}
            }
            let direction = p.uint(st, 598, 2);
            let row = matches!(direction, 2 | 3);
            let alignment = p.uint(st, 632, 0);
            let (align_main, align_cross) = match alignment {
                0..=2 | 9 => (FLEX_START, JUSTIFY_START),
                3..=5 | 10 => (CENTER, JUSTIFY_CENTER),
                6..=8 | 11 => (FLEX_END, JUSTIFY_END),
                _ => (-1, -1),
            };
            if align_main >= 0 {
                if row {
                    yogaStyleSetAlignItems(style, align_main);
                } else {
                    yogaStyleSetJustifyContent(style, align_cross);
                }
            }
            match alignment {
                0 | 3 | 6 => {
                    if row {
                        yogaStyleSetJustifyContent(style, JUSTIFY_START)
                    } else {
                        yogaStyleSetAlignItems(style, FLEX_START)
                    }
                }
                1 | 4 | 7 => {
                    if row {
                        yogaStyleSetJustifyContent(style, JUSTIFY_CENTER)
                    } else {
                        yogaStyleSetAlignItems(style, CENTER)
                    }
                }
                2 | 5 | 8 => {
                    if row {
                        yogaStyleSetJustifyContent(style, JUSTIFY_END)
                    } else {
                        yogaStyleSetAlignItems(style, FLEX_END)
                    }
                }
                9..=11 => yogaStyleSetJustifyContent(style, SPACE_BETWEEN),
                _ => {}
            }
            yogaStyleSetMinDimension(style, 0, v(502), units(627) as i32);
            yogaStyleSetMinDimension(style, 1, v(503), units(628) as i32);
            yogaStyleSetMaxDimension(style, 0, v(500), units(629) as i32);
            yogaStyleSetMaxDimension(style, 1, v(501), units(630) as i32);
            // Gutter column: the horizontal gap; row: the vertical.
            yogaStyleSetGap(style, 0, v(498), units(625) as i32);
            yogaStyleSetGap(style, 1, v(499), units(626) as i32);
            // Edges left, top, right, bottom.
            for (edge, (value, unit)) in [(504, 609), (506, 611), (505, 610), (507, 612)].into_iter().enumerate() {
                yogaStyleSetBorder(style, edge as i32, v(value), units(unit) as i32);
            }
            for (edge, (value, unit)) in [(508, 613), (510, 615), (509, 614), (511, 616)].into_iter().enumerate() {
                yogaStyleSetMargin(style, edge as i32, v(value), units(unit) as i32);
            }
            for (edge, (value, unit)) in [(512, 617), (514, 619), (513, 618), (515, 620)].into_iter().enumerate() {
                yogaStyleSetPadding(style, edge as i32, v(value), units(unit) as i32);
            }
            for (edge, (value, unit)) in [(516, 621), (518, 623), (517, 622), (519, 624)].into_iter().enumerate() {
                yogaStyleSetPosition(style, edge as i32, v(value), units(unit) as i32);
            }
            yogaStyleSetDisplay(style, p.uint(st, 596, 0) as i32);
            yogaStyleSetPositionType(style, p.uint(st, 597, 1) as i32);
            yogaStyleSetFlex(style, v(520));
            yogaStyleSetFlexDirection(style, direction as i32);
            yogaStyleSetFlexWrap(style, p.uint(st, 604, 0) as i32);
        }
    }

    /// `propagateSize`: the size of a layout given to the Sizables under it (not under a layout or a plain Node).
    fn propagate_size(&self, l: usize, size: (f64, f64), nested_sizes: &HashMap<usize, (f64, f64)>, placed: &mut Placed) {
        let p = &self.pose;
        self.for_each_child(l, &mut |c| {
            match p.kind(c) {
                Some(LAYOUT_COMPONENT) | Some(NODE) => return false,
                Some(TEXT) => {
                    placed.text_sizes.insert(c, size);
                }
                Some(IMAGE) => {
                    if let Some((w, h)) = self.image_size(c) {
                        placed.writes.extend([(c, 16, size.0 / w), (c, 17, size.1 / h)]);
                    }
                }
                Some(NESTED_ARTBOARD) => {
                    if let Some(&(w, h)) = nested_sizes.get(&c) {
                        placed.writes.extend([(c, 16, size.0 / w), (c, 17, size.1 / h)]);
                    }
                }
                Some(k) if PATHS.contains(&k) && k != POINTS_PATH => placed.writes.extend([(c, 20, size.0), (c, 21, size.1)]),
                _ => {}
            }
            true
        });
    }
}
