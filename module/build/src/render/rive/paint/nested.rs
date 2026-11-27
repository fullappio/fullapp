use super::machine::{Instance, MachineInst};
use super::*;

const NESTED_SIMPLE_ANIMATION: u64 = 96;
const NESTED_REMAP_ANIMATION: u64 = 98;
const NESTED_STATE_MACHINE: u64 = 95;
const NESTED_BOOL: u64 = 123;
const NESTED_NUMBER: u64 = 124;

#[derive(Clone)]
enum NestedAnim {
    Simple(usize, Option<Instance>),
    Remap(usize, Option<Instance>),
    Machine(Option<MachineInst>, Vec<(usize, Option<Prop>)>),
}

#[derive(Clone)]
pub(super) struct Mounted<'a> {
    pub(super) pose: Pose<'a>,
    anims: Vec<NestedAnim>,
    children: Vec<(usize, Mounted<'a>)>,
}

fn children_of(pose: &Pose, id: usize) -> Vec<usize> {
    (0..pose.board.objects.len()).filter(|c| *c != id && pose.kind(*c).is_some() && pose.uint(*c, 5, 0) == id as i64).collect()
}

fn collapsed(pose: &Pose, id: usize) -> bool {
    let mut at = id;
    for _ in 0..1000 {
        let Ok(p) = usize::try_from(pose.uint(at, 5, -1)) else { return false };
        if p == at || p >= pose.vals.len() {
            return false;
        }
        if pose.kind(p) == Some(SOLO) && Some(at) != usize::try_from(pose.uint(p, 296, 0)).ok() {
            return true;
        }
        if p == 0 {
            return false;
        }
        at = p;
    }
    false
}

pub(super) fn nested_artboards(pose: &Pose) -> Vec<usize> {
    (0..pose.board.objects.len()).filter(|i| pose.kind(*i) == Some(NESTED_ARTBOARD)).collect()
}

impl<'a> Mounted<'a> {
    pub(super) fn mount(riv: &'a Riv, parent: &Pose, id: usize, depth: usize) -> Option<Self> {
        if depth > 8 {
            return None;
        }
        let board = riv.boards.get(usize::try_from(parent.uint(id, 197, -1)).ok()?)?;
        let pose = Pose::new(board);
        let children: Vec<(usize, Mounted<'a>)> =
            nested_artboards(&pose).into_iter().filter_map(|c| Mounted::mount(riv, &pose, c, depth + 1).map(|m| (c, m))).collect();
        let mut m = Mounted { pose, anims: vec![], children };
        m.advance_instance(0.0);
        m.advance_instance(0.0);
        let linear: Vec<usize> = (0..board.animations.len()).filter(|i| matches!(board.animations[*i], Animation::Linear(_))).collect();
        let machines: Vec<usize> = (0..board.animations.len()).filter(|i| matches!(board.animations[*i], Animation::Machine(_))).collect();
        for a in children_of(parent, id) {
            let index = usize::try_from(parent.uint(a, 198, -1)).ok();
            match parent.kind(a) {
                Some(NESTED_SIMPLE_ANIMATION) | Some(NESTED_REMAP_ANIMATION) => {
                    let inst = index.and_then(|i| linear.get(i)).map(|&l| Instance::new(board, l, 1.0));
                    m.anims.push(if parent.kind(a) == Some(NESTED_SIMPLE_ANIMATION) { NestedAnim::Simple(a, inst) } else { NestedAnim::Remap(a, inst) });
                }
                Some(NESTED_STATE_MACHINE) => {
                    let mut inst = index.and_then(|i| machines.get(i)).map(|&s| MachineInst::new(&m.pose, s));
                    let inputs: Vec<usize> = children_of(parent, a).into_iter().filter(|i| matches!(parent.kind(*i), Some(NESTED_BOOL) | Some(NESTED_NUMBER))).collect();
                    let mut seen = vec![];
                    for i in inputs {
                        let v = nested_input(parent, i);
                        if let Some(inst) = inst.as_mut() {
                            set_input(inst, board, parent, i, v.clone());
                        }
                        seen.push((i, Some(v)));
                    }
                    m.anims.push(NestedAnim::Machine(inst, seen));
                }
                _ => {}
            }
        }
        Some(m)
    }

    pub(super) fn advance(&mut self, parent: &Pose, id: usize, elapsed: f64) {
        if collapsed(parent, id) {
            return;
        }
        let board = self.pose.board;
        for anim in &mut self.anims {
            match anim {
                NestedAnim::Simple(a, inst) => {
                    let Some(inst) = inst else { continue };
                    if parent.flag(*a, 201, false) {
                        inst.advance(board, elapsed * parent.num(*a, 199, 1.0));
                    }
                    let mix = parent.num(*a, 200, 1.0);
                    if mix != 0.0 {
                        inst.apply(&mut self.pose, mix);
                    }
                }
                NestedAnim::Remap(a, inst) => {
                    let Some(inst) = inst else { continue };
                    let l = match &board.animations[inst.animation] {
                        Animation::Linear(l) => l,
                        Animation::Machine(_) => continue,
                    };
                    inst.goto(board, (l.end_seconds() - l.start_seconds()) * parent.num(*a, 202, 0.0));
                    let mix = parent.num(*a, 200, 1.0);
                    if mix != 0.0 {
                        inst.apply(&mut self.pose, mix);
                    }
                }
                NestedAnim::Machine(inst, seen) => {
                    let Some(inst) = inst else { continue };
                    for (i, last) in seen.iter_mut() {
                        let v = nested_input(parent, *i);
                        if last.as_ref() != Some(&v) {
                            set_input(inst, board, parent, *i, v.clone());
                            *last = Some(v);
                        }
                    }
                    if inst.active {
                        inst.apply(&mut self.pose, elapsed);
                    }
                }
            }
        }
        self.advance_instance(elapsed);
    }

    fn advance_instance(&mut self, elapsed: f64) {
        let board = self.pose.board;
        let pose = std::mem::replace(&mut self.pose, Pose { board, vals: vec![] });
        self.pose = apply_joysticks(pose);
        let pose = &self.pose;
        for (c, m) in &mut self.children {
            m.advance(pose, *c, elapsed);
        }
    }

    pub(super) fn scene(&self, outer: &Scene, id: usize) -> Scene<'a> {
        let fill_opacity = self.pose.board.objects.first().and_then(|o| o.as_ref()).map_or(1.0, |o| num_of(&o.props, 18, 1.0));
        let mut pose = Pose { board: self.pose.board, vals: self.pose.vals.clone() };
        if let Some(root) = pose.vals.get_mut(0) {
            root.insert(18, Prop::Double(outer.opacity[id] as f32));
            if outer.pose.uint(id, 538, 0) == 5 {
                let (w, h) = (self.pose.num(0, 7, 0.0), self.pose.num(0, 8, 0.0));
                root.insert(7, Prop::Double((outer.pose.num(id, 16, 1.0) * w) as f32));
                root.insert(8, Prop::Double((outer.pose.num(id, 17, 1.0) * h) as f32));
            }
        }
        let mut scene = Scene::build(pose);
        scene.fill_opacity = Some(fill_opacity);
        for (c, m) in &self.children {
            let inner = m.scene(&scene, *c);
            scene.nested.insert(*c, Box::new(inner));
        }
        scene
    }
}

fn nested_input(parent: &Pose, i: usize) -> Prop {
    match parent.kind(i) {
        Some(NESTED_BOOL) => Prop::Bool(parent.flag(i, 238, false)),
        _ => Prop::Double(parent.num(i, 239, 0.0) as f32),
    }
}

fn set_input(inst: &mut MachineInst, board: &Board, parent: &Pose, i: usize, v: Prop) {
    let Ok(index) = usize::try_from(parent.uint(i, 237, -1)) else { return };
    if inst.input_kind(board, index).is_some() {
        inst.set_input(index, v);
    }
}

impl Scene<'_> {
    fn mounted_transform(&self, id: usize, inner: &Scene) -> Mat {
        let mut t = self.world[id];
        let (sx, sy) = (self.pose.num(id, 16, 1.0), self.pose.num(id, 17, 1.0));
        let fit = self.pose.uint(id, 538, 0);
        let (w, h) = (inner.pose.board.objects.first().and_then(|o| o.as_ref()).map_or(0.0, |o| num_of(&o.props, 7, 0.0)), inner.pose.board.objects.first().and_then(|o| o.as_ref()).map_or(0.0, |o| num_of(&o.props, 8, 0.0)));
        let scale = |t: &mut Mat, x: f64, y: f64| {
            t[0] = st(t[0] * x);
            t[1] = st(t[1] * x);
            t[2] = st(t[2] * y);
            t[3] = st(t[3] * y);
        };
        if fit == 5 {
            scale(&mut t, if sx == 0.0 { 0.0 } else { 1.0 / sx }, if sy == 0.0 { 0.0 } else { 1.0 / sy });
            return t;
        }
        let multiplier = match fit {
            2 => Some(sx.max(sy)),
            1 => Some(sx.min(sy)),
            3 => Some(sx),
            4 => Some(sy),
            6 => Some(1.0),
            _ => None,
        };
        let Some(m) = multiplier else { return t };
        scale(&mut t, if sx == 0.0 { 0.0 } else { 1.0 / sx * m }, if sy == 0.0 { 0.0 } else { 1.0 / sy * m });
        let alignment = self.pose.uint(id, 539, 0);
        let tx = match alignment {
            2 | 0 | 7 => (w * sx - w * m) / 2.0,
            3 | 5 | 8 => w * sx - w * m,
            _ => 0.0,
        };
        let ty = match alignment {
            4 | 0 | 5 => (h * sy - h * m) / 2.0,
            6 | 7 | 8 => h * sy - h * m,
            _ => 0.0,
        };
        if tx != 0.0 {
            t[4] = st(t[4] + tx);
        }
        if ty != 0.0 {
            t[5] = st(t[5] + ty);
        }
        t
    }

    pub(super) fn draw_nested(&self, canvas: &skia_safe::Canvas, id: usize) {
        let Some(inner) = self.nested.get(&id) else { return };
        let clips = self.clips(id);
        if !clips.is_empty() {
            canvas.save();
            for c in &clips {
                canvas.clip_path(c, ClipOp::Intersect, true);
            }
        }
        canvas.save();
        canvas.concat(&sk_matrix(self.mounted_transform(id, inner)));
        let (w, h) = (inner.pose.num(0, 7, 0.0), inner.pose.num(0, 8, 0.0));
        canvas.save();
        if inner.pose.flag(0, 196, true) {
            let (ox, oy) = (inner.pose.num(0, 11, 0.0), inner.pose.num(0, 12, 0.0));
            canvas.clip_rect(Rect::from_xywh((-w * ox) as f32, (-h * oy) as f32, w as f32, h as f32), ClipOp::Intersect, true);
        }
        inner.draw(canvas);
        canvas.restore();
        canvas.restore();
        if !clips.is_empty() {
            canvas.restore();
        }
    }
}
