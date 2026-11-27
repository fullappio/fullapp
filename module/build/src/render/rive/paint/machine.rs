//! State machines as rive 0.13.20 runs them (rive_core/state_machine_controller.dart `StateMachineController` and
//! `LayerController`, the state instances, `StateTransition.allowed`, the blend states, `animation_reset_factory`) and
//! `LinearAnimationInstance`. The canvas runs them for the nested artboards' `NestedStateMachine`s (the exported widget
//! only plays linear animations at the top); pointer listeners and events have no input on the canvas and aren't run.

use super::*;

// Type keys.
pub(super) const STATE_MACHINE_NUMBER: u64 = 56;
pub(super) const STATE_MACHINE_LAYER: u64 = 57;
pub(super) const STATE_MACHINE_TRIGGER: u64 = 58;
pub(super) const STATE_MACHINE_BOOL: u64 = 59;
const ANIMATION_STATE: u64 = 61;
const ANY_STATE: u64 = 62;
const ENTRY_STATE: u64 = 63;
const EXIT_STATE: u64 = 64;
const STATE_TRANSITION: u64 = 65;
const TRIGGER_CONDITION: u64 = 68;
const NUMBER_CONDITION: u64 = 70;
const BOOL_CONDITION: u64 = 71;
const BLEND_STATE_DIRECT: u64 = 73;
const BLEND_ANIMATION_1D: u64 = 75;
const BLEND_STATE_1D: u64 = 76;
const BLEND_ANIMATION_DIRECT: u64 = 77;
const BLEND_STATE_TRANSITION: u64 = 78;

pub(super) const STATES: &[u64] = &[ANIMATION_STATE, ANY_STATE, ENTRY_STATE, EXIT_STATE, BLEND_STATE_DIRECT, BLEND_STATE_1D];

// StateTransitionFlags and LayerStateFlags.
const DISABLED: i64 = 1;
const DURATION_IS_PERCENTAGE: i64 = 2;
const ENABLE_EXIT_TIME: i64 = 4;
const EXIT_TIME_IS_PERCENTAGE: i64 = 8;
const PAUSE_ON_EXIT: i64 = 16;
const ENABLE_EARLY_EXIT: i64 = 32;
const RANDOM: i64 = 1;
const RESET: i64 = 2;

/// A state machine of an artboard.
pub struct Machine {
    pub(super) name: String,
    inputs: Vec<Input>,
    layers: Vec<Layer>,
}

struct Input {
    kind: u64,
    value: Prop,
}

#[derive(Default)]
struct Layer {
    states: Vec<State>,
    entry: Option<usize>,
    any: Option<usize>,
}

struct State {
    kind: u64,
    /// The linear animation (`animationId`, an index into the artboard's animations).
    animation: Option<usize>,
    speed: f64,
    flags: i64,
    transitions: Vec<Transition>,
    blends: Vec<Blend>,
    /// BlendState1D's input (index into the machine's inputs).
    input: Option<usize>,
}

struct Blend {
    animation: Option<usize>,
    /// The raw `animationId` (`animation_reset_factory` resolves it as an object id).
    animation_id: i64,
    value: f64,
    input: Option<usize>,
    mix_value: f64,
    source: i64,
}

struct Transition {
    kind: u64,
    state_to: i64,
    flags: i64,
    duration: f64,
    exit_time: f64,
    interpolator: Option<usize>,
    random_weight: f64,
    exit_blend: i64,
    conditions: Vec<Condition>,
}

struct Condition {
    kind: u64,
    input: Option<usize>,
    op: i64,
    value: f64,
}

impl Machine {
    pub(super) fn new(name: String) -> Self {
        Machine { name, inputs: vec![], layers: vec![] }
    }

    /// Adds an object of the machine; false when it isn't one.
    /// The importers' stack inside a machine: its latest layer, layer state and transition.
    pub(super) fn add(&mut self, kind: u64, props: &HashMap<u64, Prop>) -> bool {
        let m = self;
        let input_index = |key: u64, m: &Machine| usize::try_from(uint_of(props, key, -1)).ok().filter(|i| *i < m.inputs.len());
        match kind {
            STATE_MACHINE_NUMBER => m.inputs.push(Input { kind, value: Prop::Double(num_of(props, 140, 0.0) as f32) }),
            STATE_MACHINE_BOOL => m.inputs.push(Input { kind, value: Prop::Bool(bool_of(props, 141, false)) }),
            STATE_MACHINE_TRIGGER => m.inputs.push(Input { kind, value: Prop::Bool(false) }),
            STATE_MACHINE_LAYER => m.layers.push(Layer::default()),
            k if STATES.contains(&k) => {
                let input = input_index(167, m);
                let Some(layer) = m.layers.last_mut() else { return true };
                match k {
                    ENTRY_STATE => layer.entry = Some(layer.states.len()),
                    ANY_STATE => layer.any = Some(layer.states.len()),
                    _ => {}
                }
                layer.states.push(State {
                    kind: k,
                    animation: (k == ANIMATION_STATE).then(|| usize::try_from(uint_of(props, 149, -1)).ok()).flatten(),
                    speed: num_of(props, 292, 1.0),
                    flags: uint_of(props, 536, 0),
                    transitions: vec![],
                    blends: vec![],
                    input: if k == BLEND_STATE_1D { input } else { None },
                });
            }
            STATE_TRANSITION | BLEND_STATE_TRANSITION => {
                let Some(state) = m.layers.last_mut().and_then(|l| l.states.last_mut()) else { return true };
                state.transitions.push(Transition {
                    kind,
                    state_to: uint_of(props, 151, -1),
                    flags: uint_of(props, 152, 0),
                    duration: uint_of(props, 158, 0) as f64,
                    exit_time: uint_of(props, 160, 0) as f64,
                    interpolator: usize::try_from(uint_of(props, 350, -1)).ok(),
                    random_weight: uint_of(props, 537, 1) as f64,
                    exit_blend: uint_of(props, 171, -1),
                    conditions: vec![],
                });
            }
            TRIGGER_CONDITION | NUMBER_CONDITION | BOOL_CONDITION => {
                let input = input_index(155, m);
                let Some(t) = m.layers.last_mut().and_then(|l| l.states.last_mut()).and_then(|s| s.transitions.last_mut()) else { return true };
                t.conditions.push(Condition { kind, input, op: uint_of(props, 156, 0), value: num_of(props, 157, 0.0) });
            }
            BLEND_ANIMATION_1D | BLEND_ANIMATION_DIRECT => {
                let input = input_index(168, m).filter(|i| m.inputs[*i].kind == STATE_MACHINE_NUMBER);
                let Some(state) = m.layers.last_mut().and_then(|l| l.states.last_mut()) else { return true };
                let blend_kind = if kind == BLEND_ANIMATION_1D { BLEND_STATE_1D } else { BLEND_STATE_DIRECT };
                if state.kind == blend_kind {
                    state.blends.push(Blend {
                        animation: usize::try_from(uint_of(props, 165, -1)).ok(),
                        animation_id: uint_of(props, 165, -1),
                        value: num_of(props, 166, 0.0),
                        input,
                        mix_value: num_of(props, 297, 100.0),
                        source: uint_of(props, 298, 0),
                    });
                }
            }
            // Listeners, their actions, fire events: no pointer on the canvas.
            114..=118 | 125..=126 | 168..=169 | 487 => {}
            _ => return false,
        }
        true
    }

    /// Drops the animations that aren't linear ones (`found is LinearAnimation`).
    pub(super) fn resolve(&mut self, linear_animations: &[bool]) {
        let linear = |i: Option<usize>| i.filter(|i| linear_animations.get(*i).copied().unwrap_or(false));
        for layer in &mut self.layers {
            for s in &mut layer.states {
                s.animation = linear(s.animation);
                for b in &mut s.blends {
                    b.animation = linear(b.animation);
                }
            }
        }
    }
}

fn linear_of<'a>(board: &'a Board, i: usize) -> &'a Linear {
    match &board.animations[i] {
        Animation::Linear(l) => l,
        Animation::Machine(_) => unreachable!("resolved to linear animations"),
    }
}

impl Linear {
    fn duration_seconds(&self) -> f64 {
        self.end_seconds() - self.start_seconds()
    }
    fn end_time(&self) -> f64 {
        if self.speed >= 0.0 { self.end_seconds() } else { self.start_seconds() }
    }
    /// `globalToLocalTime`.
    pub(super) fn global_to_local(&self, seconds: f64) -> f64 {
        let (start, end) = (self.start_time(), self.end_time());
        match self.looping {
            1 => (seconds).rem_euclid(end - start) + start,
            2 => {
                let local = seconds.rem_euclid(end - start);
                let direction = ((seconds / (end - start)).trunc() as i64).rem_euclid(2);
                if direction == 0 { local + start } else { end - local }
            }
            _ => seconds + start,
        }
    }
}

/// `LinearAnimationInstance`.
#[derive(Clone)]
pub(super) struct Instance {
    pub(super) animation: usize,
    pub(super) time: f64,
    total: f64,
    last_total: f64,
    direction: f64,
    spilled: f64,
}

impl Instance {
    pub(super) fn new(board: &Board, animation: usize, speed_multiplier: f64) -> Self {
        let l = linear_of(board, animation);
        let time = if speed_multiplier >= 0.0 { l.start_time() } else { l.end_time() };
        Instance { animation, time, total: 0.0, last_total: 0.0, direction: 1.0, spilled: 0.0 }
    }

    /// The `time` setter.
    fn set_time(&mut self, value: f64) {
        if self.time == value {
            return;
        }
        let diff = self.total - self.last_total;
        self.time = value;
        self.total = value;
        self.last_total = self.total - diff;
        self.direction = 1.0;
    }

    pub(super) fn goto(&mut self, board: &Board, value: f64) {
        let local = linear_of(board, self.animation).global_to_local(value);
        if local != self.time {
            self.set_time(local);
        }
    }

    pub(super) fn keep_going(&self, board: &Board) -> bool {
        self.should_keep_going(board, 1.0)
    }

    fn should_keep_going(&self, board: &Board, multiplier: f64) -> bool {
        let l = linear_of(board, self.animation);
        let directed = l.speed * self.direction;
        l.looping != 0 || (multiplier * directed > 0.0 && self.time < l.end_seconds()) || (multiplier * directed < 0.0 && self.time > l.start_seconds())
    }

    /// `advance`.
    pub(super) fn advance(&mut self, board: &Board, elapsed: f64) -> bool {
        let l = linear_of(board, self.animation);
        let delta = elapsed * l.speed * self.direction;
        self.spilled = 0.0;
        if delta == 0.0 {
            return true;
        }
        self.last_total = self.total;
        self.total += delta.abs();
        let kill_spilled = !self.keep_going(board);
        self.time += delta;
        let fps = l.fps;
        let mut frames = self.time * fps;
        let (start, end) = if l.work_area { (l.work_start, l.work_end) } else { (0.0, l.duration) };
        let range = end - start;
        let mut direction = if delta < 0.0 { -1.0 } else { 1.0 };
        match l.looping {
            0 => {
                if direction == 1.0 && frames > end {
                    let delta_frames = delta * fps;
                    self.spilled = (frames - end) / delta_frames * elapsed;
                    frames = end;
                    self.time = frames / fps;
                } else if direction == -1.0 && frames < start {
                    let delta_frames = (delta * fps).abs();
                    self.spilled = (start - frames) / delta_frames * elapsed;
                    frames = start;
                    self.time = frames / fps;
                }
            }
            1 => {
                if direction == 1.0 && frames >= end {
                    let delta_frames = delta * fps;
                    let remainder = (frames - start).rem_euclid(range);
                    self.spilled = remainder / delta_frames * elapsed;
                    frames = start + remainder;
                    self.time = frames / fps;
                } else if direction == -1.0 && frames <= start {
                    let delta_frames = delta * fps;
                    let remainder = (start - frames).rem_euclid(range);
                    self.spilled = (remainder / delta_frames).abs() * elapsed;
                    frames = end - remainder;
                    self.time = frames / fps;
                }
            }
            2 => loop {
                if direction == 1.0 && frames >= end {
                    self.spilled = (frames - end) / fps;
                    frames = end + (end - frames);
                } else if direction == -1.0 && frames < start {
                    self.spilled = (start - frames) / fps;
                    frames = start + (start - frames);
                } else {
                    break;
                }
                self.time = frames / fps;
                self.direction *= -1.0;
                direction *= -1.0;
            },
            _ => {}
        }
        if kill_spilled {
            self.spilled = 0.0;
        }
        self.keep_going(board)
    }

    pub(super) fn apply(&self, pose: &mut Pose, mix: f64) {
        let board = pose.board;
        pose.apply_mix(linear_of(board, self.animation), self.time, mix);
    }
}

/// A state's instance (`makeInstance`).
#[derive(Clone)]
enum StateInst {
    System(usize),
    Anim(usize, Instance),
    /// A blend state: each blend animation's instance and mix (`BlendStateAnimationInstance`), and its reset.
    Blend(usize, Vec<(usize, Instance, f64)>, Option<Reset>),
}

/// `AnimationReset`: values written when made, set back each time it is applied.
#[derive(Clone, Default)]
struct Reset(Vec<(usize, u64, Prop)>);

impl Reset {
    fn apply(&self, pose: &mut Pose) {
        for (id, key, v) in &self.0 {
            if let Some(p) = pose.vals.get_mut(*id) {
                p.insert(*key, v.clone());
            }
        }
    }
}

/// `animation_reset_factory.fromAnimations`: each double or colour property the animations key (an object's property
/// once, in the order met), with the first keyframe's value of the first animation when `baseline`, else its current
/// value.
fn reset_from(pose: &Pose, animations: &[usize], baseline: bool) -> Reset {
    let board = pose.board;
    // (object, property key, the baseline's keyframe value when it is one).
    let mut objects: Vec<(usize, Vec<(u64, Option<Prop>)>)> = vec![];
    for (n, &a) in animations.iter().enumerate() {
        let first = baseline && n == 0;
        for k in &linear_of(board, a).keyed {
            if pose.kind(k.object).is_none() {
                continue;
            }
            let entry = match objects.iter().position(|o| o.0 == k.object) {
                Some(i) => i,
                None => {
                    objects.push((k.object, vec![]));
                    objects.len() - 1
                }
            };
            for p in &k.props {
                if objects[entry].1.iter().any(|q| q.0 == p.key) || !crate::render::rive::file::is_double_or_color(p.key) {
                    continue;
                }
                objects[entry].1.push((p.key, first.then(|| p.frames.first().map(|f| f.value.clone())).flatten()));
            }
        }
    }
    let mut out = vec![];
    for (object, props) in objects {
        for (key, baseline) in props {
            out.push((object, key, baseline.unwrap_or_else(|| pose.current(object, key))));
        }
    }
    Reset(out)
}

impl StateInst {
    fn new(pose: &Pose, layer: &Layer, s: usize) -> Self {
        let state = &layer.states[s];
        match state.kind {
            ANIMATION_STATE => match state.animation {
                Some(a) => StateInst::Anim(s, Instance::new(pose.board, a, state.speed)),
                None => StateInst::System(s),
            },
            BLEND_STATE_1D | BLEND_STATE_DIRECT => {
                let mut insts: Vec<(usize, Instance, f64)> =
                    state.blends.iter().enumerate().filter_map(|(i, b)| b.animation.map(|a| (i, Instance::new(pose.board, a, 1.0), 0.0))).collect();
                let mut reset = None;
                if state.kind == BLEND_STATE_1D {
                    // Sorted by value (a stable sort, as List.sort of these few).
                    insts.sort_by(|a, b| state.blends[a.0].value.partial_cmp(&state.blends[b.0].value).unwrap_or(std::cmp::Ordering::Equal));
                    if state.flags & RESET == RESET {
                        let anims: Vec<usize> = insts.iter().map(|i| i.1.animation).collect();
                        reset = Some(reset_from(pose, &anims, true));
                    }
                }
                StateInst::Blend(s, insts, reset)
            }
            _ => StateInst::System(s),
        }
    }

    fn state(&self) -> usize {
        match self {
            StateInst::System(s) | StateInst::Anim(s, _) | StateInst::Blend(s, _, _) => *s,
        }
    }

    fn advance(&mut self, pose: &Pose, layer: &Layer, inputs: &[Prop], machine: &Machine, seconds: f64) {
        match self {
            StateInst::System(_) => {}
            StateInst::Anim(s, inst) => {
                inst.advance(pose.board, seconds * layer.states[*s].speed);
            }
            StateInst::Blend(s, insts, _) => {
                let state = &layer.states[*s];
                for (_, inst, _) in insts.iter_mut() {
                    if inst.keep_going(pose.board) {
                        inst.advance(pose.board, seconds);
                    }
                }
                let number = |i: Option<usize>| -> Option<f64> {
                    let i = i?;
                    match inputs.get(i) {
                        Some(Prop::Double(v)) => Some(*v as f64),
                        _ => match machine.inputs.get(i).map(|x| &x.value) {
                            Some(Prop::Double(v)) => Some(*v as f64),
                            _ => None,
                        },
                    }
                };
                if state.kind == BLEND_STATE_DIRECT {
                    for (b, _, mix) in insts.iter_mut() {
                        let blend = &state.blends[*b];
                        let value = if blend.source == 0 { number(blend.input).unwrap_or(0.0) } else { blend.mix_value };
                        *mix = (value / 100.0).clamp(0.0, 1.0);
                    }
                } else {
                    let value = number(state.input).unwrap_or(0.0);
                    // animationIndex: a binary search of the sorted values.
                    let (mut idx, mut start, mut end) = (0i64, 0i64, insts.len() as i64 - 1);
                    while start <= end {
                        let mid = (start + end) >> 1;
                        let closest = state.blends[insts[mid as usize].0].value;
                        if closest < value {
                            start = mid + 1;
                        } else if closest > value {
                            end = mid - 1;
                        } else {
                            start = mid;
                            idx = start;
                            break;
                        }
                        idx = start;
                    }
                    let at = |i: i64| (i >= 0 && (i as usize) < insts.len()).then(|| state.blends[insts[i as usize].0].value);
                    let (to, from) = (at(idx), at(idx - 1));
                    let (mix, mix_from) = match (to, from) {
                        (Some(t), Some(f)) if t != f => {
                            let m = (value - f) / (t - f);
                            (m, 1.0 - m)
                        }
                        _ => (1.0, 1.0),
                    };
                    for (b, _, m) in insts.iter_mut() {
                        let v = state.blends[*b].value;
                        *m = if Some(v) == to { mix } else if Some(v) == from { mix_from } else { 0.0 };
                    }
                }
            }
        }
    }

    fn apply(&self, pose: &mut Pose, mix: f64) {
        match self {
            StateInst::System(_) => {}
            StateInst::Anim(_, inst) => inst.apply(pose, mix),
            StateInst::Blend(_, insts, reset) => {
                if let Some(r) = reset {
                    r.apply(pose);
                }
                for (_, inst, m) in insts {
                    let m = mix * m;
                    if m != 0.0 {
                        inst.apply(pose, m);
                    }
                }
            }
        }
    }

    fn keep_going(&self, pose: &Pose, layer: &Layer) -> bool {
        match self {
            StateInst::System(_) => false,
            StateInst::Anim(s, inst) => inst.should_keep_going(pose.board, layer.states[*s].speed),
            StateInst::Blend(..) => true,
        }
    }

    fn animations(&self, layer: &Layer, board: &Board) -> Vec<usize> {
        match self {
            StateInst::Anim(_, inst) => vec![inst.animation],
            // `core.resolve<LinearAnimation>(animationId)`: the animation whose object id is that number.
            StateInst::Blend(s, _, _) => layer.states[*s]
                .blends
                .iter()
                .filter_map(|b| usize::try_from(b.animation_id).ok().and_then(|id| board.anim_ids.get(&id).copied()))
                .filter(|a| matches!(board.animations.get(*a), Some(Animation::Linear(_))))
                .collect(),
            StateInst::System(_) => vec![],
        }
    }
}

/// `LayerController`.
#[derive(Clone)]
struct LayerCtl {
    layer: usize,
    any: StateInst,
    current: Option<StateInst>,
    from: Option<StateInst>,
    hold_from: bool,
    transition: Option<(usize, usize)>,
    completed: bool,
    mix: f64,
    mix_from: f64,
    reset: Option<Reset>,
    waiting: bool,
    hold: Option<(usize, f64)>,
}

/// `StateMachineController` of a machine on an artboard instance.
#[derive(Clone)]
pub(super) struct MachineInst {
    machine: usize,
    layers: Vec<LayerCtl>,
    /// `_inputValues`, by input index.
    inputs: Vec<Prop>,
    pub(super) active: bool,
}

fn machine_of<'a>(board: &'a Board, i: usize) -> &'a Machine {
    match &board.animations[i] {
        Animation::Machine(m) => m,
        Animation::Linear(_) => unreachable!("a state machine"),
    }
}

/// An input value nobody set (`HashMap` without the key).
const UNSET: Prop = Prop::Callback;

impl MachineInst {
    /// `StateMachineController(machine)` then `init`: each layer at its entry state, the triggers reset.
    pub(super) fn new(pose: &Pose, machine: usize) -> Self {
        let m = machine_of(pose.board, machine);
        let layers = m
            .layers
            .iter()
            .enumerate()
            .filter(|(_, l)| l.any.is_some())
            .map(|(i, l)| LayerCtl {
                layer: i,
                any: StateInst::new(pose, l, l.any.unwrap_or(0)),
                current: l.entry.map(|e| StateInst::new(pose, l, e)),
                from: None,
                hold_from: false,
                transition: None,
                completed: false,
                mix: 1.0,
                mix_from: 1.0,
                reset: None,
                waiting: false,
                hold: None,
            })
            .collect();
        let mut inputs = vec![UNSET; m.inputs.len()];
        for (i, input) in m.inputs.iter().enumerate() {
            if input.kind == STATE_MACHINE_TRIGGER {
                inputs[i] = Prop::Bool(false);
            }
        }
        MachineInst { machine, layers, inputs, active: false }
    }

    /// `setInputValue` by input index (the nested inputs' `inputId`).
    pub(super) fn set_input(&mut self, index: usize, value: Prop) {
        if let Some(v) = self.inputs.get_mut(index) {
            *v = value;
            self.active = true;
        }
    }

    pub(super) fn input_kind(&self, board: &Board, index: usize) -> Option<u64> {
        machine_of(board, self.machine).inputs.get(index).map(|i| i.kind)
    }

    /// `apply(core, elapsedSeconds)`.
    pub(super) fn apply(&mut self, pose: &mut Pose, elapsed: f64) {
        let board = pose.board;
        let machine = machine_of(board, self.machine);
        let mut keep_going = false;
        let mut inputs = self.inputs.clone();
        for ctl in &mut self.layers {
            if ctl.apply(pose, machine, &inputs, elapsed) {
                keep_going = true;
            }
        }
        // advanceInputs: the triggers reset.
        for (i, input) in machine.inputs.iter().enumerate() {
            if input.kind == STATE_MACHINE_TRIGGER {
                inputs[i] = Prop::Bool(false);
            }
        }
        self.inputs = inputs;
        self.active = keep_going;
    }
}

impl LayerCtl {
    fn is_transitioning(&self, layer: &Layer) -> bool {
        match self.transition {
            Some((s, t)) => self.from.is_some() && layer.states[s].transitions[t].duration != 0.0 && self.mix != 1.0,
            None => false,
        }
    }

    fn mix_time(board: &Board, layer: &Layer, t: &Transition, from: &StateInst) -> f64 {
        if t.duration == 0.0 {
            return 0.0;
        }
        if t.flags & DURATION_IS_PERCENTAGE != 0 {
            let d = match &layer.states[from.state()] {
                s if s.kind == ANIMATION_STATE => s.animation.map_or(0.0, |a| linear_of(board, a).duration_seconds()),
                _ => 0.0,
            };
            t.duration / 100.0 * d
        } else {
            t.duration / 1000.0
        }
    }

    fn update_mix(&mut self, board: &Board, layer: &Layer, elapsed: f64) {
        match (self.transition, &self.from) {
            (Some((s, t)), Some(from)) if layer.states[s].transitions[t].duration != 0.0 => {
                let tr = &layer.states[s].transitions[t];
                let v = self.mix + elapsed / Self::mix_time(board, layer, tr, from);
                self.mix = if v.is_nan() { v } else { v.clamp(0.0, 1.0) };
                if self.mix == 1.0 && !self.completed {
                    self.completed = true;
                    self.reset = None;
                }
            }
            _ => self.mix = 1.0,
        }
    }

    fn transform(pose: &Pose, layer: &Layer, transition: Option<(usize, usize)>, v: f64) -> f64 {
        let Some((s, t)) = transition else { return v };
        let tr = &layer.states[s].transitions[t];
        // `interpolator` resolves only when the transition can interpolate (its target isn't the entry state).
        let can = layer.states.get(tr.state_to as usize).is_some_and(|st| st.kind != ENTRY_STATE);
        match pose.interpolator(tr.interpolator.filter(|_| can)) {
            Some((kind, id)) if kind != CUBIC_VALUE => pose.ease(kind, id, v),
            _ => v,
        }
    }

    fn apply_states(&mut self, pose: &mut Pose, layer: &Layer) {
        if let Some(r) = &self.reset {
            r.apply(pose);
        }
        if let Some((a, t)) = self.hold.take() {
            let l = linear_of(pose.board, a);
            pose.apply_mix(l, t, self.mix_from);
        }
        if let Some(from) = &self.from {
            if self.mix < 1.0 {
                let m = Self::transform(pose, layer, self.transition, self.mix_from);
                from.apply(pose, m);
            }
        }
        if let Some(cur) = &self.current {
            let m = Self::transform(pose, layer, self.transition, self.mix);
            cur.apply(pose, m);
        }
    }

    fn apply(&mut self, pose: &mut Pose, machine: &Machine, inputs: &[Prop], elapsed: f64) -> bool {
        let layer = &machine.layers[self.layer];
        if let Some(cur) = &mut self.current {
            cur.advance(pose, layer, inputs, machine, elapsed);
        }
        self.update_mix(pose.board, layer, elapsed);
        if self.mix < 1.0 && !self.hold_from {
            if let Some(from) = &mut self.from {
                from.advance(pose, layer, inputs, machine, elapsed);
            }
        }
        self.apply_states(pose, layer);
        let mut i = 0;
        while self.update_state(pose, machine, inputs, i != 0) {
            self.apply_states(pose, layer);
            if i == 100 {
                return false;
            }
            i += 1;
        }
        if let Some(StateInst::Anim(_, inst)) = &mut self.current {
            inst.spilled = 0.0;
        }
        self.mix != 1.0 || self.waiting || self.current.as_ref().is_some_and(|c| c.keep_going(pose, layer))
    }

    fn update_state(&mut self, pose: &mut Pose, machine: &Machine, inputs: &[Prop], ignore_triggers: bool) -> bool {
        let layer = &machine.layers[self.layer];
        if self.is_transitioning(layer) {
            if let Some((s, t)) = self.transition {
                if layer.states[s].transitions[t].flags & ENABLE_EARLY_EXIT == 0 {
                    return false;
                }
            }
        }
        self.waiting = false;
        let any = self.any.clone();
        if self.try_change_state(pose, machine, inputs, &any, ignore_triggers) {
            return true;
        }
        match self.current.clone() {
            Some(cur) => self.try_change_state(pose, machine, inputs, &cur, ignore_triggers),
            None => false,
        }
    }

    /// `StateTransition.allowed`: 0 no, 1 waiting for exit, 2 yes.
    fn allowed(pose: &Pose, machine: &Machine, layer: &Layer, t: &Transition, from: &StateInst, inputs: &[Prop], ignore_triggers: bool) -> u8 {
        if t.flags & DISABLED != 0 {
            return 0;
        }
        for c in &t.conditions {
            let input = c.input.and_then(|i| machine.inputs.get(i).map(|x| (i, x)));
            let ok = match c.kind {
                TRIGGER_CONDITION => {
                    if ignore_triggers {
                        false
                    } else {
                        match input {
                            Some((i, x)) if x.kind == STATE_MACHINE_TRIGGER => matches!(inputs.get(i), Some(Prop::Bool(true))),
                            _ => true,
                        }
                    }
                }
                BOOL_CONDITION => match input {
                    Some((i, x)) if x.kind == STATE_MACHINE_BOOL => {
                        let v = match inputs.get(i) {
                            Some(Prop::Bool(b)) => *b,
                            _ => matches!(x.value, Prop::Bool(true)),
                        };
                        (v && c.op == 0) || (!v && c.op == 1)
                    }
                    _ => true,
                },
                _ => match input {
                    Some((i, x)) if x.kind == STATE_MACHINE_NUMBER => {
                        let v = match inputs.get(i) {
                            Some(Prop::Double(d)) => *d as f64,
                            _ => match x.value {
                                Prop::Double(d) => d as f64,
                                _ => 0.0,
                            },
                        };
                        // The condition's value is a double field read from a float32.
                        match c.op {
                            0 => v == c.value,
                            1 => v != c.value,
                            2 => v <= c.value,
                            3 => v >= c.value,
                            4 => v < c.value,
                            _ => v > c.value,
                        }
                    }
                    _ => true,
                },
            };
            if !ok {
                return 0;
            }
        }
        if t.flags & ENABLE_EXIT_TIME != 0 {
            if let Some(inst) = Self::exit_instance(layer, t, from) {
                let l = linear_of(pose.board, inst.animation);
                let mut exit_time = Self::exit_seconds(pose.board, layer, t, from.state(), false);
                if exit_time <= l.duration_seconds() && l.looping != 0 {
                    exit_time += (inst.last_total / l.duration_seconds()).floor() * l.duration_seconds();
                }
                if inst.total < exit_time {
                    return 1;
                }
            }
        }
        2
    }

    fn exit_instance<'b>(layer: &Layer, t: &Transition, from: &'b StateInst) -> Option<&'b Instance> {
        match from {
            StateInst::Anim(_, inst) if t.kind == STATE_TRANSITION => Some(inst),
            StateInst::Blend(s, insts, _) if t.kind == BLEND_STATE_TRANSITION => {
                // exitBlendAnimation: the blend animation at that index of the state.
                let b = usize::try_from(t.exit_blend).ok().filter(|b| *b < layer.states[*s].blends.len())?;
                insts.iter().find(|i| i.0 == b).map(|i| &i.1)
            }
            _ => None,
        }
    }

    fn exit_seconds(board: &Board, layer: &Layer, t: &Transition, from_state: usize, absolute: bool) -> f64 {
        if t.flags & EXIT_TIME_IS_PERCENTAGE != 0 {
            let state = &layer.states[from_state];
            let animation = if t.kind == BLEND_STATE_TRANSITION {
                usize::try_from(t.exit_blend).ok().and_then(|b| state.blends.get(b)).and_then(|b| b.animation)
            } else if state.kind == ANIMATION_STATE {
                state.animation
            } else {
                None
            };
            let (start, duration) = animation.map_or((0.0, 0.0), |a| {
                let l = linear_of(board, a);
                (if absolute { l.start_seconds() } else { 0.0 }, l.duration_seconds())
            });
            start + t.exit_time / 100.0 * duration
        } else {
            t.exit_time / 1000.0
        }
    }

    fn try_change_state(&mut self, pose: &mut Pose, machine: &Machine, inputs: &[Prop], from: &StateInst, ignore_triggers: bool) -> bool {
        let layer = &machine.layers[self.layer];
        let current_state = self.current.as_ref().map(|c| c.state());
        let from_state = &layer.states[from.state()];
        let can_change = |t: &Transition| usize::try_from(t.state_to).ok() != current_state;
        let valid = |t: &Transition| usize::try_from(t.state_to).ok().filter(|s| *s < layer.states.len()).is_some();
        let mut found = None;
        if from_state.flags & RANDOM == RANDOM {
            // A random transition among the allowed ones (Random().nextDouble()); the first is taken here.
            let mut total = 0.0;
            for (i, t) in from_state.transitions.iter().enumerate() {
                if !valid(t) {
                    continue;
                }
                match Self::allowed(pose, machine, layer, t, from, inputs, ignore_triggers) {
                    2 if can_change(t) => {
                        if found.is_none() && t.random_weight > 0.0 {
                            found = Some(i);
                        }
                        total += t.random_weight;
                    }
                    1 => self.waiting = true,
                    _ => {}
                }
            }
            if total <= 0.0 {
                found = None;
            }
        } else {
            for (i, t) in from_state.transitions.iter().enumerate() {
                if !valid(t) {
                    continue;
                }
                match Self::allowed(pose, machine, layer, t, from, inputs, ignore_triggers) {
                    2 if can_change(t) => {
                        found = Some(i);
                        break;
                    }
                    1 => self.waiting = true,
                    _ => {}
                }
            }
        }
        let Some(ti) = found else { return false };
        let t = &from_state.transitions[ti];
        let out = self.current.take();
        self.reset = None;
        self.current = Some(StateInst::new(pose, layer, t.state_to as usize));
        self.transition = Some((from.state(), ti));
        self.completed = t.duration == 0.0;
        self.from = out.clone();
        if !self.completed {
            let mut anims = self.current.as_ref().map(|c| c.animations(layer, pose.board)).unwrap_or_default();
            if let Some(f) = &self.from {
                anims.extend(f.animations(layer, pose.board));
            }
            self.reset = Some(reset_from(pose, &anims, false));
        }
        if let Some(mut o) = out {
            // applyExitCondition.
            let use_exit = t.flags & ENABLE_EXIT_TIME != 0 && matches!(o, StateInst::Anim(..));
            if use_exit {
                if t.flags & PAUSE_ON_EXIT != 0 {
                    let exit = Self::exit_seconds(pose.board, layer, t, o.state(), true);
                    if let StateInst::Anim(_, inst) = &mut o {
                        inst.set_time(exit);
                    }
                    self.from = Some(o.clone());
                }
                if let StateInst::Anim(_, inst) = &o {
                    self.hold = Some((inst.animation, inst.time));
                }
            }
        }
        self.mix_from = self.mix;
        if self.mix != 0.0 {
            self.hold_from = t.flags & PAUSE_ON_EXIT != 0;
        }
        if let Some(StateInst::Anim(_, inst)) = &self.from {
            let spilled = inst.spilled;
            if let Some(cur) = &mut self.current {
                cur.advance(pose, layer, inputs, machine, spilled);
            }
        }
        self.mix = 0.0;
        self.update_mix(pose.board, layer, 0.0);
        self.waiting = false;
        true
    }
}
