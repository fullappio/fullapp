//! Draws a Rive file's artboard on the canvas the way the exported app's `RiveAnimation` (rive 0.13.20, a runtime in
//! pure Dart that paints with Flutter's Canvas) shows it, with Skia into a texture laid on the box (as
//! `layout::paint_skia` does for the layers: fill rules, joins, gradients and clip paths are Skia's own).
//!
//! What the app does, from the package's sources:
//! - `RiveAnimationState.build` (widgets/rive_animation.dart) shows `placeHolder ?? const SizedBox()` until the file is
//!   imported: nothing is drawn while it loads, nor when it can't be read (the error of `_configure` is only reported).
//! - `_init` takes `file.artboardByName(artboard)` (the export passes the trimmed name when there is one), else
//!   `file.mainArtboard` (the first); a missing artboard, or one without any animation or state machine, throws
//!   (`FormatException`): nothing is drawn either.
//! - The export passes its controllers (`OneShotAnimation` for Animation Type Once, `SimpleAnimation` for Loop, each
//!   `autoplay:` Auto Animate) and no `animations:`; without controllers, `_init` adds `SimpleAnimation` of
//!   `artboard.animations.first.name` (autoplay true). `SimpleAnimation.init` finds the *linear* animation of that name
//!   (`animationByName`), else the controller isn't added; an inactive one (autoplay false) is never applied.
//! - `RiveRenderBox.paint` advances before drawing: the first frame (one advance by 0) applies each active controller's
//!   animation at its start time (`LinearAnimationInstance` starts at `animation.startTime`), mix 1, over the setup pose
//!   (the values of the file), then `updateComponents` and `draw`; each later frame shows the time before it advances.
//! - `computeAlignment`: the artboard's (0, 0, width, height) fitted into the box by the BoxFit, `Alignment.center`;
//!   `RiveRenderObject.beforeDraw` clips to the box and `Artboard.draw` to the artboard when `clip` (default true);
//!   then the artboard's own fills, then its drawables from `firstDrawable` along `prev`.
//!
//! Ported: the hierarchy (`parentId`), Node / Shape / path transforms (x, y, rotation, scaleX, scaleY) and opacity
//! (matrices kept in f32 as `Mat2D`), bones (a bone's x is its parent bone's length) and skins, Solo, PointsPath with
//! StraightVertex (corner radius), CubicMirrored / CubicAsymmetric / CubicDetached vertices, Rectangle (linked or
//! separate radii), Ellipse, Triangle, Polygon, Star, Fill (fill rule) and Stroke (thickness, cap, join,
//! transformAffectsStroke, TrimPath) with SolidColor, LinearGradient, RadialGradient and their stops, the paints' blend
//! mode, the draw order with DrawRules / DrawTarget, ClippingShape, the artboard's clip and fills, the keyframes (hold,
//! linear, cubic ease, cubic value, elastic) of the animations played, at the start or at a time, mixed (`mix`), and
//! the joysticks' animations; the update in the order of the dependencies with the constraints (`constraints`: IK,
//! distance, transform, translation, scale, rotation, follow path); images and meshes (`images`); nested artboards
//! with their simple, remap animations and state machines (`nested`, `machine`); text, its styles and modifier groups
//! (`text`, HarfBuzz as rive_common shapes with it); layout components (`layout`, rive_common's Yoga).
//! Not run, having nothing to show on the canvas: the top artboard's state machines (the export only plays linear
//! animations), pointer listeners, events, audio, data binding. A blend mode other than srcOver blends with what is
//! inside the texture, not with the page under it.

mod constraints;
mod images;
mod layout;
mod machine;
mod nested;
mod text;

use crate::rive_file::Prop;
use constraints::{st, stm};
use skia_safe::{
    AlphaType, BlendMode, ClipOp, Color, ColorType, ContourMeasureIter, ImageInfo, Matrix, Paint, Path, PathBuilder, PathFillType, Point, Rect,
    Shader, TileMode,
};
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

// Type keys (generated/*_base.dart `typeKey`).
const ARTBOARD: u64 = 1;
const NODE: u64 = 2;
const SHAPE: u64 = 3;
const ELLIPSE: u64 = 4;
const STRAIGHT_VERTEX: u64 = 5;
const CUBIC_DETACHED: u64 = 6;
const RECTANGLE: u64 = 7;
const TRIANGLE: u64 = 8;
const POINTS_PATH: u64 = 16;
const RADIAL_GRADIENT: u64 = 17;
const SOLID_COLOR: u64 = 18;
const GRADIENT_STOP: u64 = 19;
const FILL: u64 = 20;
const LINEAR_GRADIENT: u64 = 22;
const STROKE: u64 = 24;
const KEYED_OBJECT: u64 = 25;
const KEYED_PROPERTY: u64 = 26;
const CUBIC_EASE: u64 = 28;
const KEYFRAME_DOUBLE: u64 = 30;
const LINEAR_ANIMATION: u64 = 31;
const CUBIC_ASYMMETRIC: u64 = 34;
const CUBIC_MIRRORED: u64 = 35;
const KEYFRAME_COLOR: u64 = 37;
const BONE: u64 = 40;
const ROOT_BONE: u64 = 41;
const CLIPPING_SHAPE: u64 = 42;
const SKIN: u64 = 43;
const TENDON: u64 = 44;
const WEIGHT: u64 = 45;
const CUBIC_WEIGHT: u64 = 46;
const JOYSTICK: u64 = 148;
const TRIM_PATH: u64 = 47;
const DRAW_TARGET: u64 = 48;
const DRAW_RULES: u64 = 49;
const KEYFRAME_ID: u64 = 50;
const POLYGON: u64 = 51;
const STAR: u64 = 52;
const STATE_MACHINE: u64 = 53;
const KEYFRAME_BOOL: u64 = 84;
const NESTED_ARTBOARD: u64 = 92;
const IMAGE: u64 = 100;
const TEXT: u64 = 134;
const CUBIC_VALUE: u64 = 138;
const KEYFRAME_STRING: u64 = 142;
const SOLO: u64 = 147;
const KEYFRAME_CALLBACK: u64 = 171;
const ELASTIC: u64 = 174;
const CUBIC_INTERPOLATOR_COMPONENT: u64 = 163;
const LAYOUT_COMPONENT: u64 = 409;
const MESH: u64 = 109;
const KEYFRAME_UINT: u64 = 450;

/// The types rive 0.13.20 makes (`RiveCoreContext.makeCoreInstance`, plus Artboard and NestedArtboard which
/// `_readRuntimeObject` makes itself); any other type is read as null, which still takes an id in its artboard.
const MADE: &[u64] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 16, 17, 18, 19, 20, 22, 23, 24, 25, 26, 27, 28, 30, 31, 34, 35, 37, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 56, 57, 58, 59, 61, 62, 63, 64, 65, 68, 70, 71, 73, 75, 76, 77, 78, 81, 82, 83, 84, 87, 88, 89, 92, 95, 96, 98, 100, 102,
    105, 106, 108, 109, 111, 114, 115, 117, 118, 122, 123, 124, 126, 127, 128, 129, 130, 131, 134, 135, 137, 138, 141, 142, 144, 147, 148,
    158, 159, 162, 163, 164, 165, 168, 169, 171, 174, 406, 407, 409, 420, 426, 427, 429, 430, 431, 432, 433, 434, 435, 436, 437, 438, 439,
    440, 441, 442, 443, 444, 445, 446, 447, 448, 449, 450, 471, 472, 473, 474, 475, 479, 481, 482, 483, 484, 485, 486, 487,
];
/// The made types an artboard gives an id to (`ArtboardImporter.addComponent` / `addAnimation`, and the importers'
/// `context.addObject`): components, interpolators, animations and state machines, keyed objects and properties,
/// keyframes, state machine inputs / layers / listeners, layer states, transitions and their conditions. The others
/// (listener actions, blend animations, comparators, data binds, view models, assets) take none.
const IDENTIFIED: &[u64] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 16, 17, 18, 19, 20, 22, 24, 25, 26, 28, 30, 31, 34, 35, 37, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52,
    53, 56, 57, 58, 59, 61, 62, 63, 64, 65, 68, 70, 71, 73, 76, 78, 81, 82, 83, 84, 87, 88, 89, 92, 95, 96, 98, 100, 108, 109, 111, 114,
    122, 123, 124, 127, 128, 129, 130, 131, 134, 135, 137, 138, 142, 144, 147, 148, 158, 159, 162, 163, 164, 165, 171, 174, 407, 409, 420,
    437, 450, 482,
];
/// Components that aren't `ContainerComponent`s (a child's `parent` must be one: `context.resolve<ContainerComponent>`).
const LEAF_COMPONENTS: &[u64] = &[
    18, 19, 42, 44, 45, 46, 47, 48, 81, 82, 83, 87, 88, 89, 122, 123, 124, 127, 129, 130, 135, 144, 148, 162, 163, 164, 165, 420, 437,
];
/// Components (descendants of `ComponentBase`).
const COMPONENTS: &[u64] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 16, 17, 18, 19, 20, 22, 24, 34, 35, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 81, 82, 83, 87, 88, 89, 92,
    95, 96, 98, 100, 108, 109, 111, 122, 123, 124, 127, 128, 129, 130, 131, 134, 135, 137, 144, 147, 148, 158, 159, 162, 163, 164, 165, 407,
    409, 420, 437,
];
/// `Node` and its descendants (x and y are keys 13 and 14).
const NODES: &[u64] = &[NODE, SHAPE, ELLIPSE, RECTANGLE, TRIANGLE, POINTS_PATH, POLYGON, STAR, NESTED_ARTBOARD, IMAGE, TEXT, SOLO];
/// `TransformComponent`s: the nodes and the bones.
const TRANSFORMS: &[u64] = &[NODE, SHAPE, ELLIPSE, RECTANGLE, TRIANGLE, POINTS_PATH, POLYGON, STAR, NESTED_ARTBOARD, IMAGE, TEXT, SOLO, BONE, ROOT_BONE];
const PATHS: &[u64] = &[ELLIPSE, RECTANGLE, TRIANGLE, POINTS_PATH, POLYGON, STAR];
const DRAWABLES: &[u64] = &[SHAPE, NESTED_ARTBOARD, IMAGE, TEXT];
const VERTICES: &[u64] = &[STRAIGHT_VERTEX, CUBIC_DETACHED, CUBIC_ASYMMETRIC, CUBIC_MIRRORED];
const KEYFRAMES: &[u64] = &[KEYFRAME_DOUBLE, KEYFRAME_COLOR, KEYFRAME_ID, KEYFRAME_BOOL, KEYFRAME_STRING, KEYFRAME_CALLBACK, KEYFRAME_UINT];

/// The colour fields (`RiveCoreContext.colorType`).
const COLOR_DEFAULT_KEYS: &[u64] = &[37, 38, 88, 555, 638, 651];

/// The initial value of a double field (`*InitialValue` of the generated bases; 0 for the others).
fn default_double(key: u64) -> f64 {
    match key {
        16 | 17 | 18 | 46 | 47 | 58 | 66 | 96 | 99 | 104 | 107 | 172 | 199 | 292 | 318 | 324 | 330 | 331 | 334 | 336 | 340 | 406 | 407 | 522
        | 523 | 530 => 1.0,
        63 | 337 => 0.42,
        65 | 339 => 0.58,
        123 | 124 | 127 | 307 | 308 | 380 | 381 => 0.5,
        177 | 297 | 305 | 306 => 100.0,
        274 => 12.0,
        370 => -1.0,
        _ => 0.0,
    }
}

/// `circleConstant` (rive_common math).
const CIRCLE_CONSTANT: f64 = 0.552284749831;

/// A file's artboards, as imported (rive_file.dart `RiveFile._`).
pub struct Riv {
    pub boards: Vec<Board>,
}

/// An artboard's objects by id (0 is the artboard; None for a type the runtime doesn't know) and its animations.
pub struct Board {
    pub name: String,
    objects: Vec<Option<Obj>>,
    /// `artboard.animations`: the linear animations and state machines in file order.
    animations: Vec<Animation>,
    /// The file's assets.
    assets: Arc<images::Assets>,
    /// Each animation's object id to its index in `animations`.
    anim_ids: HashMap<usize, usize>,
}

#[derive(Clone)]
struct Obj {
    kind: u64,
    props: HashMap<u64, Prop>,
}

enum Animation {
    Linear(Linear),
    Machine(Box<machine::Machine>),
}

struct Linear {
    name: String,
    fps: f64,
    duration: f64,
    speed: f64,
    /// `Loop`: oneShot, loop, pingPong.
    looping: u64,
    work_start: f64,
    work_end: f64,
    work_area: bool,
    quantize: bool,
    keyed: Vec<Keyed>,
}

struct Keyed {
    object: usize,
    props: Vec<KeyedProp>,
}

struct KeyedProp {
    key: u64,
    frames: Vec<KeyFrame>,
}

struct KeyFrame {
    kind: u64,
    frame: u64,
    seconds: f64,
    interpolation: u64,
    interpolator: Option<usize>,
    value: Prop,
}

impl Linear {
    fn start_seconds(&self) -> f64 {
        (if self.work_area { self.work_start } else { 0.0 }) / self.fps
    }
    fn end_seconds(&self) -> f64 {
        (if self.work_area { self.work_end } else { self.duration }) / self.fps
    }
    fn start_time(&self) -> f64 {
        if self.speed >= 0.0 { self.start_seconds() } else { self.end_seconds() }
    }
}

fn get<'a>(props: &'a HashMap<u64, Prop>, key: u64) -> Option<&'a Prop> {
    props.get(&key)
}

fn num_of(props: &HashMap<u64, Prop>, key: u64, default: f64) -> f64 {
    match get(props, key) {
        Some(Prop::Double(v)) => *v as f64,
        _ => default,
    }
}

fn uint_of(props: &HashMap<u64, Prop>, key: u64, default: i64) -> i64 {
    match get(props, key) {
        Some(Prop::Uint(v)) => *v as i64,
        _ => default,
    }
}

fn bool_of(props: &HashMap<u64, Prop>, key: u64, default: bool) -> bool {
    match get(props, key) {
        Some(Prop::Bool(v)) => *v,
        _ => default,
    }
}

/// Imports the objects of a file (rive_file.dart `RiveFile._` and the importers): the objects of each artboard by id,
/// its linear animations with their keyed objects, properties and keyframes (sorted by frame, `KeyedProperty.sort`).
pub fn import(objects: Vec<crate::rive_file::Object>) -> Riv {
    let mut boards: Vec<Board> = vec![];
    // The latest importers of their kinds (the import stack keeps one per type).
    let (mut linear, mut keyed, mut keyed_prop): (Option<usize>, bool, bool) = (None, false, false);
    // The state machine being imported (its index in the artboard's animations).
    let mut machine: Option<usize> = None;
    let mut assets = images::Assets::default();
    // The latest FileAssetImporter's asset (None for an asset already listed).
    let mut asset: Option<Option<usize>> = None;
    for o in objects {
        let kind = o.kind;
        let props: HashMap<u64, Prop> = o.props.into_iter().collect();
        match kind {
            images::IMAGE_ASSET | images::FONT_ASSET | images::AUDIO_ASSET => {
                asset = Some(assets.add(kind, props));
                continue;
            }
            images::FILE_ASSET_CONTENTS => {
                if let (Some(Some(i)), Some(Prop::Bytes(b))) = (asset, props.get(&212)) {
                    assets.list[i].bytes = Some(b.clone());
                }
                continue;
            }
            _ => {}
        }
        if kind == ARTBOARD {
            boards.push(Board { name: String::new(), objects: vec![], animations: vec![], assets: Arc::default(), anim_ids: HashMap::new() });
            (linear, keyed, keyed_prop, machine) = (None, false, false, None);
        }
        let Some(board) = boards.last_mut() else { continue };
        if !MADE.contains(&kind) {
            board.objects.push(None);
            continue;
        }
        if IDENTIFIED.contains(&kind) {
            board.objects.push(Some(Obj { kind, props: props.clone() }));
        }
        match kind {
            ARTBOARD => {
                if let Some(Prop::Str(n)) = props.get(&4) { board.name = n.clone(); }
            }
            LINEAR_ANIMATION => {
                let name = match props.get(&55) { Some(Prop::Str(s)) => s.clone(), _ => String::new() };
                board.anim_ids.insert(board.objects.len() - 1, board.animations.len());
                machine = None;
                board.animations.push(Animation::Linear(Linear {
                    name,
                    fps: uint_of(&props, 56, 60) as f64,
                    duration: uint_of(&props, 57, 60) as f64,
                    speed: num_of(&props, 58, 1.0),
                    looping: uint_of(&props, 59, 0) as u64,
                    work_start: uint_of(&props, 60, -1) as f64,
                    work_end: uint_of(&props, 61, -1) as f64,
                    work_area: bool_of(&props, 62, false),
                    quantize: bool_of(&props, 376, false),
                    keyed: vec![],
                }));
                linear = Some(board.animations.len() - 1);
                (keyed, keyed_prop) = (false, false);
            }
            STATE_MACHINE => {
                let name = match props.get(&55) { Some(Prop::Str(s)) => s.clone(), _ => String::new() };
                board.anim_ids.insert(board.objects.len() - 1, board.animations.len());
                machine = Some(board.animations.len());
                (linear, keyed, keyed_prop) = (None, false, false);
                board.animations.push(Animation::Machine(Box::new(machine::Machine::new(name))));
            }
            KEYED_OBJECT => {
                if let Some(Animation::Linear(l)) = linear.and_then(|i| board.animations.get_mut(i)) {
                    l.keyed.push(Keyed { object: uint_of(&props, 51, 0) as usize, props: vec![] });
                    (keyed, keyed_prop) = (true, false);
                }
            }
            KEYED_PROPERTY => {
                if let (true, Some(Animation::Linear(l))) = (keyed, linear.and_then(|i| board.animations.get_mut(i))) {
                    if let Some(k) = l.keyed.last_mut() {
                        k.props.push(KeyedProp { key: uint_of(&props, 53, 0) as u64, frames: vec![] });
                        keyed_prop = true;
                    }
                }
            }
            k if KEYFRAMES.contains(&k) => {
                if let (true, Some(Animation::Linear(l))) = (keyed_prop, linear.and_then(|i| board.animations.get_mut(i))) {
                    let fps = l.fps;
                    if let Some(p) = l.keyed.last_mut().and_then(|k| k.props.last_mut()) {
                        let value_key = match k { KEYFRAME_DOUBLE => 70, KEYFRAME_COLOR => 88, KEYFRAME_ID => 122, KEYFRAME_BOOL => 181, KEYFRAME_STRING => 280, KEYFRAME_UINT => 631, _ => 0 };
                        let value = props.get(&value_key).cloned().unwrap_or(match k {
                            KEYFRAME_DOUBLE => Prop::Double(0.0),
                            KEYFRAME_COLOR => Prop::Color(0),
                            KEYFRAME_ID => Prop::Uint(u64::MAX),
                            KEYFRAME_BOOL => Prop::Bool(false),
                            KEYFRAME_UINT => Prop::Uint(0),
                            KEYFRAME_STRING => Prop::Str(String::new()),
                            _ => Prop::Callback,
                        });
                        let frame = uint_of(&props, 67, 0) as u64;
                        let interpolator = uint_of(&props, 69, -1);
                        p.frames.push(KeyFrame {
                            kind: k,
                            frame,
                            seconds: frame as f64 / fps,
                            interpolation: uint_of(&props, 68, 0) as u64,
                            interpolator: usize::try_from(interpolator).ok(),
                            value,
                        });
                    }
                }
            }
            k => {
                if let Some(Animation::Machine(m)) = machine.and_then(|i| board.animations.get_mut(i)) {
                    m.add(k, &props);
                }
            }
        }
    }
    let assets = Arc::new(assets);
    for b in &mut boards {
        b.assets = assets.clone();
        // A state or a blend animation names a linear animation.
        let linear: Vec<bool> = b.animations.iter().map(|a| matches!(a, Animation::Linear(_))).collect();
        for a in &mut b.animations {
            if let Animation::Machine(m) = a {
                m.resolve(&linear);
            }
        }
        for a in &mut b.animations {
            if let Animation::Linear(l) = a {
                for k in &mut l.keyed {
                    for p in &mut k.props {
                        p.frames.sort_by_key(|f| f.frame);
                    }
                }
            }
        }
    }
    Riv { boards }
}

/// The controllers the exported widget gives its artboard (`RiveAnimationState._init` and the export's
/// `controllers:`), by index into `artboard.animations`, the ones `init` accepts (a linear animation of that name).
struct Controller {
    animation: usize,
    /// `OneShotAnimation` (Animation Type Once): back to the start once a one-shot animation has ended.
    one_shot: bool,
}

/// What the widget asks for (its export: artboard, animations, Animation Type, Auto Animate, Box Fit).
pub struct Spec<'a> {
    /// The artboard's name (trimmed; empty: the file's first).
    pub artboard: &'a str,
    /// The animations named (Animations, comma separated); empty: the artboard's first animation.
    pub animations: &'a str,
    /// Animation Type Once (`OneShotAnimation`), else Loop (`SimpleAnimation`).
    pub once: bool,
    /// The controllers' `autoplay` (Auto Animate).
    pub autoplay: bool,
    /// BoxFit's Dart name (`contain`, `cover`, …).
    pub fit: &'a str,
}

/// The artboard and the active controllers `_init` sets up, or None when it throws (no such artboard, or an artboard
/// without animations).
fn setup<'a>(riv: &'a Riv, spec: &Spec) -> Option<(&'a Board, Vec<Controller>)> {
    let name = spec.artboard.trim();
    let board = if name.is_empty() { riv.boards.first()? } else { riv.boards.iter().find(|b| b.name == name)? };
    if board.animations.is_empty() {
        return None;
    }
    let names: Vec<&str> = spec.animations.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    let (names, one_shot, autoplay) = if names.is_empty() {
        let first = match &board.animations[0] { Animation::Linear(l) => l.name.as_str(), Animation::Machine(m) => m.name.as_str() };
        (vec![first], false, true)
    } else {
        (names, spec.once, spec.autoplay)
    };
    if !autoplay {
        return Some((board, vec![]));
    }
    let controllers = names
        .iter()
        .filter_map(|n| board.animations.iter().position(|a| matches!(a, Animation::Linear(l) if l.name == *n)))
        .map(|animation| Controller { animation, one_shot })
        .collect();
    Some((board, controllers))
}

/// The animation's local time after `elapsed` seconds of play from its start (`LinearAnimationInstance.advance`), and
/// whether it is still playing (`keepGoing`).
fn local_time(l: &Linear, elapsed: f64, one_shot_controller: bool) -> (f64, bool) {
    let start = l.start_time();
    let (s0, s1) = (l.start_seconds(), l.end_seconds());
    let delta = elapsed * l.speed;
    if delta == 0.0 {
        return (start, l.looping != 0 || l.speed != 0.0 && s1 > s0);
    }
    let t = start + delta;
    let range = s1 - s0;
    match l.looping {
        1 if range > 0.0 => (s0 + (t - s0).rem_euclid(range), true),
        2 if range > 0.0 => {
            let phase = (t - s0).rem_euclid(2.0 * range);
            (if phase <= range { s0 + phase } else { s1 - (phase - range) }, true)
        }
        _ => {
            let ended = (delta > 0.0 && t >= s1) || (delta < 0.0 && t <= s0);
            if !ended {
                (t, true)
            } else if one_shot_controller {
                // OneShotAnimation.onActiveChanged: `reset()` once it stops, then the last apply is at the start.
                (start, false)
            } else {
                (if delta > 0.0 { s1 } else { s0 }, false)
            }
        }
    }
}

/// gre/bezier-easing as `InterpolatorCubicFactor` computes it (cubic_interpolator.dart).
struct CubicFactor {
    values: [f64; 11],
    x1: f64,
    x2: f64,
}

fn calc_bezier(t: f64, a1: f64, a2: f64) -> f64 {
    (((1.0 - 3.0 * a2 + 3.0 * a1) * t + (3.0 * a2 - 6.0 * a1)) * t + (3.0 * a1)) * t
}

fn get_slope(t: f64, a1: f64, a2: f64) -> f64 {
    3.0 * (1.0 - 3.0 * a2 + 3.0 * a1) * t * t + 2.0 * (3.0 * a2 - 6.0 * a1) * t + (3.0 * a1)
}

impl CubicFactor {
    const STEP: f64 = 1.0 / 10.0;
    fn new(x1: f64, x2: f64) -> Self {
        let mut values = [0.0; 11];
        for (i, v) in values.iter_mut().enumerate() {
            *v = calc_bezier(i as f64 * Self::STEP, x1, x2);
        }
        CubicFactor { values, x1, x2 }
    }
    fn get_t(&self, x: f64) -> f64 {
        let (x1, x2) = (self.x1, self.x2);
        let mut interval_start = 0.0;
        let mut current = 1;
        let last = 10;
        while current != last && self.values[current] <= x {
            interval_start += Self::STEP;
            current += 1;
        }
        current -= 1;
        let dist = (x - self.values[current]) / (self.values[current + 1] - self.values[current]);
        let mut guess = interval_start + dist * Self::STEP;
        let initial_slope = get_slope(guess, x1, x2);
        if initial_slope >= 0.001 {
            for _ in 0..4 {
                let slope = get_slope(guess, x1, x2);
                if slope == 0.0 {
                    return guess;
                }
                guess -= (calc_bezier(guess, x1, x2) - x) / slope;
            }
            guess
        } else if initial_slope == 0.0 {
            guess
        } else {
            let (mut a, mut b) = (interval_start, interval_start + Self::STEP);
            let mut t;
            let mut i = 0;
            loop {
                t = a + (b - a) / 2.0;
                let cx = calc_bezier(t, x1, x2) - x;
                if cx > 0.0 { b = t; } else { a = t; }
                i += 1;
                if cx.abs() <= 0.0000001 || i >= 10 {
                    break;
                }
            }
            t
        }
    }
}

/// `ElasticEase` (elastic_interpolator.dart).
fn elastic(easing: i64, amplitude: f64, period: f64, value: f64) -> f64 {
    use std::f64::consts::PI;
    let s = if amplitude < 1.0 { period / 4.0 } else { period / (2.0 * PI) * (1.0 / amplitude).asin() };
    let actual = |time: f64| {
        if amplitude < 1.0 {
            let t = s.abs();
            if time.abs() < t {
                let l = time.abs() / t;
                return amplitude * l + (1.0 - l);
            }
        }
        amplitude
    };
    match easing {
        0 => {
            let time = value - 1.0;
            -(actual(time) * 2f64.powf(10.0 * time) * ((-time - s) * (2.0 * PI) / period).sin())
        }
        2 => {
            let time = value * 2.0 - 1.0;
            if time < 0.0 {
                -0.5 * actual(time) * 2f64.powf(10.0 * time) * ((-time - s) * (2.0 * PI) / period).sin()
            } else {
                0.5 * (actual(time) * 2f64.powf(10.0 * -time) * ((time - s) * (2.0 * PI) / period).sin()) + 1.0
            }
        }
        _ => actual(value) * 2f64.powf(10.0 * -value) * ((value - s) * (2.0 * PI) / period).sin() + 1.0,
    }
}

/// The pose being computed: every object's properties, the file's values with the animations applied over them.
#[derive(Clone)]
struct Pose<'a> {
    board: &'a Board,
    vals: Vec<HashMap<u64, Prop>>,
}

impl<'a> Pose<'a> {
    fn new(board: &'a Board) -> Self {
        Pose { board, vals: board.objects.iter().map(|o| o.as_ref().map(|o| o.props.clone()).unwrap_or_default()).collect() }
    }
    fn kind(&self, id: usize) -> Option<u64> {
        self.board.objects.get(id)?.as_ref().map(|o| o.kind)
    }
    fn num(&self, id: usize, key: u64, default: f64) -> f64 {
        self.vals.get(id).map_or(default, |p| num_of(p, key, default))
    }
    fn uint(&self, id: usize, key: u64, default: i64) -> i64 {
        self.vals.get(id).map_or(default, |p| uint_of(p, key, default))
    }
    fn flag(&self, id: usize, key: u64, default: bool) -> bool {
        self.vals.get(id).map_or(default, |p| bool_of(p, key, default))
    }
    fn color(&self, id: usize, key: u64, default: u32) -> u32 {
        match self.vals.get(id).and_then(|p| p.get(&key)) {
            Some(Prop::Color(c)) => *c,
            _ => default,
        }
    }
    /// The interpolator `interpolatorId` resolves to (`context.resolve` of an `Interpolator`).
    fn interpolator(&self, id: Option<usize>) -> Option<(u64, usize)> {
        let id = id?;
        let kind = self.kind(id)?;
        matches!(kind, CUBIC_EASE | CUBIC_VALUE | ELASTIC).then_some((kind, id))
    }

    /// `LinearAnimation.apply(time, mix: 1)`: each keyed property of each keyed object that resolves.
    fn apply(&mut self, l: &Linear, time: f64) {
        self.apply_mix(l, time, 1.0);
    }

    /// `LinearAnimation.apply(time, mix)`: a double or a colour moves from its current value towards the keyed one by
    /// `mix` (`value × (1 - mix) + keyed × mix`, `Color.lerp`), anything else takes the keyed value.
    fn apply_mix(&mut self, l: &Linear, time: f64, mix: f64) {
        let time = if l.quantize { (time * l.fps).floor() / l.fps } else { time };
        for k in &l.keyed {
            if self.board.objects.get(k.object).is_none_or(|o| o.is_none()) {
                continue;
            }
            for p in &k.props {
                let Some(v) = self.keyed_value(p, time) else { continue };
                let v = if mix == 1.0 {
                    v
                } else {
                    match (v, self.current(k.object, p.key)) {
                        (Prop::Double(to), Prop::Double(from)) => Prop::Double((from as f64 * (1.0 - mix) + to as f64 * mix) as f32),
                        (Prop::Color(to), Prop::Color(from)) => Prop::Color(lerp_color(from, to, mix)),
                        (v, _) => v,
                    }
                };
                self.vals[k.object].insert(p.key, v);
            }
        }
    }

    /// A property's current value: the value set, else the default of its field (`*InitialValue`).
    fn current(&self, id: usize, key: u64) -> Prop {
        if let Some(v) = self.vals.get(id).and_then(|p| p.get(&key)) {
            return v.clone();
        }
        match key {
            37 => Prop::Color(0xFF747474),
            38 => Prop::Color(0xFFFFFFFF),
            555 | 638 => Prop::Color(0xFF1D1D1D),
            k if COLOR_DEFAULT_KEYS.contains(&k) => Prop::Color(0),
            _ => Prop::Double(default_double(key) as f32),
        }
    }

    /// `KeyedProperty.apply`: the value at `seconds` (the first keyframe before it, the last after it, else the one
    /// at it, the previous one held, or interpolated towards the next).
    fn keyed_value(&self, p: &KeyedProp, seconds: f64) -> Option<Prop> {
        let frames = &p.frames;
        if frames.is_empty() || frames.iter().any(|f| f.kind == KEYFRAME_CALLBACK) {
            return None;
        }
        let end = frames.len() - 1;
        let idx = if seconds > frames[end].seconds {
            end + 1
        } else {
            let (mut start, mut end) = (0i64, end as i64);
            let mut found = None;
            while start <= end {
                let mid = ((start + end) >> 1) as usize;
                let s = frames[mid].seconds;
                if s < seconds {
                    start = mid as i64 + 1;
                } else if s > seconds {
                    end = mid as i64 - 1;
                } else {
                    found = Some(mid);
                    break;
                }
            }
            found.unwrap_or(start as usize)
        };
        if idx == 0 {
            return Some(frames[0].value.clone());
        }
        if idx >= frames.len() {
            return Some(frames[idx - 1].value.clone());
        }
        let (from, to) = (&frames[idx - 1], &frames[idx]);
        if seconds == to.seconds {
            return Some(to.value.clone());
        }
        if from.interpolation == 0 {
            return Some(from.value.clone());
        }
        let f = (seconds - from.seconds) / (to.seconds - from.seconds);
        match (&from.value, &to.value) {
            (Prop::Double(a), Prop::Double(b)) => {
                let (a, b) = (*a as f64, *b as f64);
                let v = match self.interpolator(from.interpolator) {
                    Some((CUBIC_VALUE, id)) => {
                        // `_CubicValue(x1, x2, from, y1, y2, to)`.
                        let (y1, y2, y3, y4) = (a, self.num(id, 64, 0.0), self.num(id, 66, 1.0), b);
                        let (ca, cb, cc, cd) = (y4 + 3.0 * (y2 - y3) - y1, 3.0 * (y3 - y2 * 2.0 + y1), 3.0 * (y2 - y1), y1);
                        let t = CubicFactor::new(self.num(id, 63, 0.42), self.num(id, 65, 0.58)).get_t(f);
                        ((ca * t + cb) * t + cc) * t + cd
                    }
                    Some((kind, id)) => a + (b - a) * self.ease(kind, id, f),
                    None => a + (b - a) * f,
                };
                Some(Prop::Double(v as f32))
            }
            (Prop::Color(a), Prop::Color(b)) => {
                let f = match self.interpolator(from.interpolator) {
                    Some((kind, id)) if kind != CUBIC_VALUE => self.ease(kind, id, f),
                    _ => f,
                };
                Some(Prop::Color(lerp_color(*a, *b, f)))
            }
            _ => Some(from.value.clone()),
        }
    }

    /// `transform(f)` of a cubic ease or elastic interpolator.
    fn ease(&self, kind: u64, id: usize, f: f64) -> f64 {
        if kind == ELASTIC {
            let period = self.num(id, 407, 1.0);
            return elastic(self.uint(id, 405, 1), self.num(id, 406, 1.0), if period == 0.0 { 0.5 } else { period }, f);
        }
        // CubicEaseInterpolator's keys, or CubicInterpolatorComponent's.
        let k = if kind == CUBIC_INTERPOLATOR_COMPONENT { 337 } else { 63 };
        let (x1, y1, x2, y2) = (self.num(id, k, 0.42), self.num(id, k + 1, 0.0), self.num(id, k + 2, 0.58), self.num(id, k + 3, 1.0));
        // `CubicEase.make`: linear when the handles lie on the diagonal.
        if x1 == y1 && x2 == y2 {
            return f;
        }
        calc_bezier(CubicFactor::new(x1, x2).get_t(f), y1, y2)
    }
}

/// `Color.lerp` of Flutter 3.38 (float channels, then `.value`: each channel × 255 rounded).
fn lerp_color(a: u32, b: u32, t: f64) -> u32 {
    let ch = |c: u32, shift: u32| ((c >> shift) & 0xff) as f64 / 255.0;
    let mut out = 0u32;
    for shift in [24, 16, 8, 0] {
        let (x, y) = (ch(a, shift), ch(b, shift));
        let v = (x + (y - x) * t).clamp(0.0, 1.0);
        out |= (((v * 255.0).round() as u32) & 0xff) << shift;
    }
    out
}

/// A 2D affine transform as rive's `Mat2D` [a, b, c, d, tx, ty]: x' = a x + c y + tx, y' = b x + d y + ty.
type Mat = [f64; 6];
const IDENTITY: Mat = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn mul(m: Mat, n: Mat) -> Mat {
    [
        m[0] * n[0] + m[2] * n[1],
        m[1] * n[0] + m[3] * n[1],
        m[0] * n[2] + m[2] * n[3],
        m[1] * n[2] + m[3] * n[3],
        m[0] * n[4] + m[2] * n[5] + m[4],
        m[1] * n[4] + m[3] * n[5] + m[5],
    ]
}

fn invert(m: Mat) -> Option<Mat> {
    let det = m[0] * m[3] - m[1] * m[2];
    if det == 0.0 {
        return None;
    }
    let d = 1.0 / det;
    Some([m[3] * d, -m[1] * d, -m[2] * d, m[0] * d, (m[2] * m[5] - m[3] * m[4]) * d, (m[1] * m[4] - m[0] * m[5]) * d])
}

fn apply(m: Mat, p: (f64, f64)) -> (f64, f64) {
    (m[0] * p.0 + m[2] * p.1 + m[4], m[1] * p.0 + m[3] * p.1 + m[5])
}

fn sk_matrix(m: Mat) -> Matrix {
    Matrix::new_all(m[0] as f32, m[2] as f32, m[4] as f32, m[1] as f32, m[3] as f32, m[5] as f32, 0.0, 0.0, 1.0)
}

/// A path vertex in its path's space: its position, and for a cubic one its in and out handles.
#[derive(Clone, Copy)]
struct Vertex {
    pos: (f64, f64),
    radius: f64,
    cubic: Option<((f64, f64), (f64, f64))>,
}

fn straight(x: f64, y: f64, radius: f64) -> Vertex {
    Vertex { pos: (x, y), radius, cubic: None }
}

fn sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}

fn scale_add(a: (f64, f64), b: (f64, f64), s: f64) -> (f64, f64) {
    (a.0 + b.0 * s, a.1 + b.1 * s)
}

/// `_computeIdealControlPointDistance` (path.dart).
fn ideal_distance(to_prev: (f64, f64), to_next: (f64, f64), radius: f64) -> f64 {
    use std::f64::consts::PI;
    let angle = (to_prev.0 * to_next.1 - to_prev.1 * to_next.0).atan2(to_prev.0 * to_next.0 + to_prev.1 * to_next.1).abs();
    radius.min((4.0 / 3.0) * (PI / (2.0 * ((2.0 * PI) / angle))).tan() * radius * (if angle < PI / 2.0 { 1.0 + angle.cos() } else { 2.0 - angle.sin() }))
}

/// `Path.buildPath` (path.dart): straight vertices with a radius get a rounded corner.
fn build_path(vertices: &[Vertex], closed: bool) -> Option<Path> {
    let n = vertices.len();
    if n < 2 {
        return None;
    }
    let mut b = PathBuilder::new();
    let pt = |p: (f64, f64)| Point::new(p.0 as f32, p.1 as f32);
    let out_of = |v: &Vertex| v.cubic.map_or(v.pos, |c| c.1);
    let in_of = |v: &Vertex| v.cubic.map_or(v.pos, |c| c.0);
    let normalized = |v: (f64, f64)| {
        let l = (v.0 * v.0 + v.1 * v.1).sqrt();
        ((v.0 / l, v.1 / l), l)
    };
    let first = &vertices[0];
    let (mut out, mut prev_cubic);
    let (start, start_in, start_cubic);
    if let Some((i, o)) = first.cubic {
        start_cubic = true;
        prev_cubic = true;
        start_in = i;
        out = o;
        start = first.pos;
        b.move_to(pt(start));
    } else if first.radius > 0.0 {
        start_cubic = false;
        let pos = first.pos;
        let (to_prev, prev_len) = normalized(sub(out_of(&vertices[n - 1]), pos));
        let (to_next, next_len) = normalized(sub(in_of(&vertices[1]), pos));
        let r = (prev_len / 2.0).min((next_len / 2.0).min(first.radius));
        let ideal = ideal_distance(to_prev, to_next, r);
        let t = scale_add(pos, to_prev, r);
        start = t;
        start_in = t;
        b.move_to(pt(t));
        let o = scale_add(pos, to_prev, r - ideal);
        let i = scale_add(pos, to_next, r - ideal);
        let next = scale_add(pos, to_next, r);
        b.cubic_to(pt(o), pt(i), pt(next));
        out = next;
        prev_cubic = false;
    } else {
        start_cubic = false;
        prev_cubic = false;
        out = first.pos;
        start = out;
        start_in = out;
        b.move_to(pt(out));
    }
    for i in 1..n {
        let v = &vertices[i];
        if let Some((vin, vout)) = v.cubic {
            b.cubic_to(pt(out), pt(vin), pt(v.pos));
            prev_cubic = true;
            out = vout;
        } else if v.radius > 0.0 {
            let pos = v.pos;
            let (to_prev, prev_len) = normalized(sub(out_of(&vertices[i - 1]), pos));
            let (to_next, next_len) = normalized(sub(in_of(&vertices[(i + 1) % n]), pos));
            let r = (prev_len / 2.0).min((next_len / 2.0).min(v.radius));
            let ideal = ideal_distance(to_prev, to_next, r);
            let t = scale_add(pos, to_prev, r);
            if prev_cubic {
                b.cubic_to(pt(out), pt(t), pt(t));
            } else {
                b.line_to(pt(t));
            }
            let o = scale_add(pos, to_prev, r - ideal);
            let ii = scale_add(pos, to_next, r - ideal);
            let next = scale_add(pos, to_next, r);
            b.cubic_to(pt(o), pt(ii), pt(next));
            out = next;
            prev_cubic = false;
        } else if prev_cubic {
            b.cubic_to(pt(out), pt(v.pos), pt(v.pos));
            prev_cubic = false;
            out = v.pos;
        } else {
            out = v.pos;
            b.line_to(pt(out));
        }
    }
    if closed {
        if prev_cubic || start_cubic {
            b.cubic_to(pt(out), pt(start_in), pt(start));
        }
        b.close();
    }
    Some(b.detach())
}

/// A shape paint (Fill or Stroke) with its mutator.
struct ShapePaint {
    id: usize,
    stroke: bool,
    mutator: Option<usize>,
    trim: Option<usize>,
}

/// What `updateComponents` leaves for drawing: the tree, transforms, opacities, shapes' paths and the draw order.
struct Scene<'a> {
    pose: Pose<'a>,
    parent: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    collapsed: Vec<bool>,
    /// Each transform component's local transform (`transform`; an IK constraint rewrites its chain's).
    transform: Vec<Mat>,
    world: Vec<Mat>,
    /// Each follow path constraint's target path in world space (`_worldPath`).
    follow_paths: HashMap<usize, Path>,
    /// Each layout component's bounds placed by Yoga (left, top, width, height in its parent's space).
    layout: HashMap<usize, (f64, f64, f64, f64)>,
    /// The opacity of the artboard's own fills and strokes (`Artboard.update` sets it at the artboard's first update
    /// only: a later change of its opacity, a nested artboard's render opacity, doesn't reach them; measured against
    /// the Dart runtime).
    fill_opacity: Option<f64>,
    /// The size a layout gives each text it places (`controlSize`).
    layout_sizes: HashMap<usize, (f64, f64)>,
    /// Each nested artboard's mounted artboard, as it is drawn.
    nested: HashMap<usize, Box<Scene<'a>>>,
    opacity: Vec<f64>,
    /// Each path's own geometry (in its space) when it builds.
    path_geometry: HashMap<usize, Path>,
    /// Each shape's paths, in order.
    shape_paths: HashMap<usize, Vec<usize>>,
    /// The drawables from first to last drawn.
    order: Vec<usize>,
}

impl<'a> Scene<'a> {
    fn build(pose: Pose<'a>) -> Self {
        Self::build_placed(pose, None)
    }

    /// The scene of a pose, its layouts at the bounds a layout pass gave them.
    fn build_placed(pose: Pose<'a>, placed: Option<&layout::Placed>) -> Self {
        let n = pose.board.objects.len();
        let is_component = |k: Option<u64>| k.is_some_and(|k| COMPONENTS.contains(&k));
        // `onAddedDirty`: `parent = context.resolve(parentId)`, a ContainerComponent; children in id order.
        let mut parent = vec![None; n];
        let mut children = vec![vec![]; n];
        for id in 1..n {
            if !is_component(pose.kind(id)) {
                continue;
            }
            let p = pose.uint(id, 5, 0);
            let Ok(p) = usize::try_from(p) else { continue };
            if p < n && p != id && is_component(pose.kind(p)) && !pose.kind(p).is_some_and(|k| LEAF_COMPONENTS.contains(&k)) {
                parent[id] = Some(p);
                children[p].push(id);
            }
        }
        let mut scene = Scene {
            pose,
            parent,
            children,
            collapsed: vec![false; n],
            transform: vec![IDENTITY; n],
            world: vec![IDENTITY; n],
            follow_paths: HashMap::new(),
            layout: HashMap::new(),
            nested: HashMap::new(),
            fill_opacity: None,
            layout_sizes: HashMap::new(),
            opacity: vec![1.0; n],
            path_geometry: HashMap::new(),
            shape_paths: HashMap::new(),
            order: vec![],
        };
        if n == 0 {
            return scene;
        }
        // Depth first from the artboard: Solo's collapse, transforms and opacities (parents before children).
        let mut stack = vec![(0usize, false, 0usize)];
        let mut tree = vec![];
        while let Some((id, collapsed, depth)) = stack.pop() {
            if depth > 1000 {
                continue;
            }
            scene.collapsed[id] = collapsed;
            tree.push(id);
            let solo = scene.pose.kind(id) == Some(SOLO);
            let active = usize::try_from(scene.pose.uint(id, 296, 0)).ok();
            for &c in scene.children[id].iter().rev() {
                let kind = scene.pose.kind(c);
                let keep = kind == Some(CLIPPING_SHAPE) || kind.is_some_and(|k| matches!(k, 81 | 82 | 83 | 87 | 88 | 89 | 165));
                let c_collapsed = if solo && !keep { collapsed || Some(c) != active } else { collapsed };
                stack.push((c, c_collapsed, depth + 1));
            }
        }
        // Paths of each shape: the first Shape among the path's ancestors (`Path.visitAncestor`), in id order.
        for &id in &tree {
            let Some(kind) = scene.pose.kind(id) else { continue };
            if !PATHS.contains(&kind) {
                continue;
            }
            let mut p = scene.parent[id];
            while let Some(a) = p {
                if scene.pose.kind(a) == Some(SHAPE) {
                    break;
                }
                p = scene.parent[a];
            }
            if let Some(shape) = p {
                scene.shape_paths.entry(shape).or_default().push(id);
            }
        }
        for v in scene.shape_paths.values_mut() {
            v.sort_unstable();
        }
        if let Some(placed) = placed {
            scene.layout = placed.bounds.clone();
            scene.layout_sizes = placed.text_sizes.clone();
        }
        // updateComponents: the transforms (with their constraints) and the follow paths' world paths in the order of
        // the dependencies; a collapsed component isn't updated.
        for node in scene.dependency_order() {
            if node >= n || scene.collapsed[node] {
                continue;
            }
            match scene.pose.kind(node) {
                Some(constraints::FOLLOW_PATH_CONSTRAINT) => scene.update_follow_path(node),
                _ => scene.update_transform(node),
            }
        }
        for &id in &tree {
            if let Some(kind) = scene.pose.kind(id).filter(|k| PATHS.contains(k)) {
                if scene.shape_paths.values().any(|v| v.contains(&id)) {
                    if let Some(path) = scene.path_of(id, kind) {
                        scene.path_geometry.insert(id, path);
                    }
                }
            }
        }
        scene.order = scene.draw_order();
        scene
    }

    fn is_transform(&self, id: usize) -> bool {
        self.pose.kind(id).is_some_and(|k| TRANSFORMS.contains(&k))
    }

    /// The opacity a child multiplies by (`childOpacity`): a TransformComponent's render opacity, another
    /// WorldTransformComponent's (the artboard's, a layout's) own opacity.
    fn child_opacity(&self, id: usize) -> f64 {
        if self.is_transform(id) { self.opacity[id] } else { self.pose.num(id, 18, 1.0) }
    }

    fn is_world_transform(&self, id: usize) -> bool {
        self.is_transform(id) || matches!(self.pose.kind(id), Some(ARTBOARD) | Some(LAYOUT_COMPONENT))
    }

    /// `TransformComponent.updateTransform` and `updateWorldTransform` (constraints aren't applied).
    fn update_transform(&mut self, id: usize) {
        let Some(kind) = self.pose.kind(id) else { return };
        if kind == ARTBOARD {
            self.world[id] = IDENTITY;
            self.opacity[id] = self.pose.num(id, 18, 1.0);
            return;
        }
        let parent = self.parent[id];
        if kind == LAYOUT_COMPONENT {
            // LayoutComponent.update: its parent's world × its position from the layout pass.
            let (left, top) = self.layout.get(&id).map_or((0.0, 0.0), |b| (b.0, b.1));
            self.world[id] = stm(mul(self.parent_world(id), [1.0, 0.0, 0.0, 1.0, st(left), st(top)]));
            self.opacity[id] = self.pose.num(id, 18, 1.0);
            return;
        }
        if !TRANSFORMS.contains(&kind) {
            return;
        }
        let (x, y) = self.local_xy(id);
        let r = self.pose.num(id, 15, 0.0);
        let (sx, sy) = (self.pose.num(id, 16, 1.0), self.pose.num(id, 17, 1.0));
        // updateTransform (each value stored in the Mat2D's Float32List).
        let mut local = if r != 0.0 { stm([r.cos(), r.sin(), -r.sin(), r.cos(), 0.0, 0.0]) } else { IDENTITY };
        local[4] = st(x);
        local[5] = st(y);
        local = stm([local[0] * sx, local[1] * sx, local[2] * sy, local[3] * sy, local[4], local[5]]);
        self.transform[id] = local;
        let mut opacity = self.pose.num(id, 18, 1.0);
        match parent.filter(|p| self.is_world_transform(*p)) {
            Some(p) => {
                opacity *= self.child_opacity(p);
                self.world[id] = stm(mul(self.world[p], local));
            }
            None => self.world[id] = local,
        }
        self.opacity[id] = opacity;
        for c in self.constraints_of(id) {
            self.constrain(c, id);
        }
    }

    /// A path's vertices (`vertices` of each path type) built into its geometry.
    fn path_of(&self, id: usize, kind: u64) -> Option<Path> {
        let p = &self.pose;
        let (w, h) = (p.num(id, 20, 0.0), p.num(id, 21, 0.0));
        let (ox, oy) = (-p.num(id, 123, 0.5) * w, -p.num(id, 124, 0.5) * h);
        let verts: Vec<Vertex> = match kind {
            POINTS_PATH => self.children[id]
                .iter()
                .filter(|c| p.kind(**c).is_some_and(|k| VERTICES.contains(&k)))
                .map(|&c| {
                    let pos = (p.num(c, 24, 0.0), p.num(c, 25, 0.0));
                    match p.kind(c) {
                        Some(STRAIGHT_VERTEX) => straight(pos.0, pos.1, p.num(c, 26, 0.0)),
                        Some(CUBIC_MIRRORED) => {
                            let (r, d) = (p.num(c, 82, 0.0), p.num(c, 83, 0.0));
                            let dir = (r.cos(), r.sin());
                            Vertex { pos, radius: 0.0, cubic: Some((scale_add(pos, dir, -d), scale_add(pos, dir, d))) }
                        }
                        Some(CUBIC_ASYMMETRIC) => {
                            let r = p.num(c, 79, 0.0);
                            let dir = (r.cos(), r.sin());
                            Vertex { pos, radius: 0.0, cubic: Some((scale_add(pos, dir, -p.num(c, 80, 0.0)), scale_add(pos, dir, p.num(c, 81, 0.0)))) }
                        }
                        _ => {
                            let (ir, id_, or, od) = (p.num(c, 84, 0.0), p.num(c, 85, 0.0), p.num(c, 86, 0.0), p.num(c, 87, 0.0));
                            Vertex { pos, radius: 0.0, cubic: Some((scale_add(pos, (ir.cos(), ir.sin()), id_), scale_add(pos, (or.cos(), or.sin()), od))) }
                        }
                    }
                })
                .collect::<Vec<Vertex>>()
                .into_iter()
                .zip(self.children[id].iter().copied().filter(|c| p.kind(*c).is_some_and(|k| VERTICES.contains(&k))))
                .map(|(v, c)| match self.skin(id) {
                    Some(skin) => self.deformed(v, c, skin),
                    None => v,
                })
                .collect(),
            RECTANGLE => {
                let linked = p.flag(id, 164, true);
                let tl = p.num(id, 31, 0.0);
                let r = |key| if linked { tl } else { p.num(id, key, 0.0) };
                vec![straight(ox, oy, tl), straight(ox + w, oy, r(161)), straight(ox + w, oy + h, r(163)), straight(ox, oy + h, r(162))]
            }
            ELLIPSE => {
                let (rx, ry) = (w / 2.0, h / 2.0);
                let (cx, cy) = (ox + rx, oy + ry);
                let c = CIRCLE_CONSTANT;
                let v = |x: f64, y: f64, i: (f64, f64), o: (f64, f64)| Vertex { pos: (x, y), radius: 0.0, cubic: Some((i, o)) };
                vec![
                    v(cx, cy - ry, (cx - rx * c, cy - ry), (cx + rx * c, cy - ry)),
                    v(cx + rx, cy, (cx + rx, cy + c * -ry), (cx + rx, cy + c * ry)),
                    v(cx, cy + ry, (cx + rx * c, cy + ry), (cx - rx * c, cy + ry)),
                    v(cx - rx, cy, (cx - rx, cy + ry * c), (cx - rx, cy - ry * c)),
                ]
            }
            TRIANGLE => vec![straight(ox + w / 2.0, oy, 0.0), straight(ox + w, oy + h, 0.0), straight(ox, oy + h, 0.0)],
            POLYGON | STAR => {
                let (cx, cy) = (ox + w / 2.0, oy + h / 2.0);
                let radius = p.num(id, 126, 0.0);
                let points = p.uint(id, 125, 5).max(0) as usize;
                let mut out = vec![];
                let mut angle = -std::f64::consts::FRAC_PI_2;
                if kind == POLYGON {
                    let inc = 2.0 * std::f64::consts::PI / points as f64;
                    for _ in 0..points {
                        out.push(straight(cx + angle.cos() * w / 2.0, cy + angle.sin() * h / 2.0, radius));
                        angle += inc;
                    }
                } else {
                    let inner = p.num(id, 127, 0.5);
                    let actual = points * 2;
                    let inc = 2.0 * std::f64::consts::PI / actual as f64;
                    while out.len() < actual {
                        out.push(straight(cx + angle.cos() * w / 2.0, cy + angle.sin() * h / 2.0, radius));
                        angle += inc;
                        out.push(straight(cx + angle.cos() * w * inner / 2.0, cy + angle.sin() * h * inner / 2.0, radius));
                        angle += inc;
                    }
                }
                out
            }
            _ => return None,
        };
        let closed = if kind == POINTS_PATH { p.flag(id, 32, false) } else { true };
        build_path(&verts, closed)
    }

    /// Where a joystick's handle sits in its bounds, -1 to 1 on each axis (`Joystick.update` with a handle source:
    /// `localBounds.factorFrom(inverse world × handle's world translation)`).
    fn joystick_position(&self, j: usize, handle: usize) -> (f64, f64) {
        let p = &self.pose;
        let local = [1.0, 0.0, 0.0, 1.0, p.num(j, 303, 0.0), p.num(j, 304, 0.0)];
        let world = match self.parent[j].filter(|q| self.is_world_transform(*q)) {
            Some(q) => mul(self.world[q], local),
            None => local,
        };
        let pos = apply(invert(world).unwrap_or(IDENTITY), (self.world[handle][4], self.world[handle][5]));
        let (xa, ya) = joystick_animations(p, j);
        let w = if xa.is_none() && ya.is_some() { 0.0 } else { p.num(j, 305, 100.0) };
        let h = if ya.is_none() && xa.is_some() { 0.0 } else { p.num(j, 306, 100.0) };
        let (left, top) = (-w * p.num(j, 307, 0.5), -h * p.num(j, 308, 0.5));
        (if w == 0.0 { 0.0 } else { (pos.0 - left) * 2.0 / w - 1.0 }, if h == 0.0 { 0.0 } else { (pos.1 - top) * 2.0 / h - 1.0 })
    }

    /// A PointsPath's Skin (`Skinnable.addSkin`: the last one added).
    fn skin(&self, path: usize) -> Option<usize> {
        if self.pose.kind(path) != Some(POINTS_PATH) {
            return None;
        }
        self.children[path].iter().rev().copied().find(|c| self.pose.kind(*c) == Some(SKIN))
    }

    /// A skinned vertex moved by its bones (`Skin.update`, `Skin.deform`, `Weight.deform`): the skin's bind world
    /// transform, then the weighted sum of each tendon's bone world × inverse bind (index 0 is the identity).
    fn deformed(&self, v: Vertex, vertex: usize, skin: usize) -> Vertex {
        let p = &self.pose;
        let Some(weight) = self.children[vertex].iter().rev().copied().find(|c| matches!(p.kind(*c), Some(WEIGHT) | Some(CUBIC_WEIGHT))) else {
            return v;
        };
        let mut bones = vec![IDENTITY];
        for &t in &self.children[skin] {
            if p.kind(t) != Some(TENDON) {
                continue;
            }
            let Some(bone) = usize::try_from(p.uint(t, 95, -1)).ok().filter(|b| matches!(p.kind(*b), Some(BONE) | Some(ROOT_BONE))) else { continue };
            let bind = [p.num(t, 96, 1.0), p.num(t, 98, 0.0), p.num(t, 97, 0.0), p.num(t, 99, 1.0), p.num(t, 100, 0.0), p.num(t, 101, 0.0)];
            bones.push(mul(self.world[bone], invert(bind).unwrap_or(IDENTITY)));
        }
        let world = [p.num(skin, 104, 1.0), p.num(skin, 106, 0.0), p.num(skin, 105, 0.0), p.num(skin, 107, 1.0), p.num(skin, 108, 0.0), p.num(skin, 109, 0.0)];
        let deform = |pt: (f64, f64), indices: i64, values: i64| {
            let r = apply(world, pt);
            let mut m = [0.0; 6];
            for i in 0..4 {
                let w = (values >> (i * 8)) & 0xff;
                if w == 0 {
                    continue;
                }
                // Past the tendons that resolved: zeros, as the runtime's buffer.
                let b = bones.get(((indices >> (i * 8)) & 0xff) as usize).copied().unwrap_or([0.0; 6]);
                for (k, v) in m.iter_mut().enumerate() {
                    *v += b[k] * w as f64 / 255.0;
                }
            }
            apply(m, r)
        };
        let pos = deform(v.pos, p.uint(weight, 103, 1), p.uint(weight, 102, 255));
        let cubic = match (v.cubic, p.kind(weight)) {
            (Some((i, o)), Some(CUBIC_WEIGHT)) => {
                Some((deform(i, p.uint(weight, 111, 1), p.uint(weight, 110, 255)), deform(o, p.uint(weight, 113, 1), p.uint(weight, 112, 255))))
            }
            (c, _) => c,
        };
        Vertex { pos, radius: v.radius, cubic }
    }

    /// A shape's paths composed (`PathComposer`): in world space, or in the shape's space (`localPath`).
    fn composed(&self, shape: usize, local: bool) -> Path {
        let mut b = PathBuilder::new();
        let inverse = if local {
            match invert(self.world[shape]) {
                Some(m) => Some(m),
                None => return b.detach(),
            }
        } else {
            None
        };
        for &path in self.shape_paths.get(&shape).map(Vec::as_slice).unwrap_or(&[]) {
            if self.collapsed[path] || self.pose.uint(path, 128, 0) & 1 != 0 {
                continue;
            }
            let Some(geometry) = self.path_geometry.get(&path) else { continue };
            // `pathTransform`: a skinned path's vertices are already in world space.
            let transform = if self.skin(path).is_some() { IDENTITY } else { self.world[path] };
            let m = match inverse { Some(inv) => mul(inv, transform), None => transform };
            b.add_path_with_transform(geometry, &sk_matrix(m), None);
        }
        b.detach()
    }

    /// The fills and strokes of a shape paint container, in order, with their mutators (the last one added).
    fn paints(&self, container: usize) -> Vec<ShapePaint> {
        self.children[container]
            .iter()
            .filter_map(|&c| {
                let stroke = match self.pose.kind(c)? { FILL => false, STROKE => true, _ => return None };
                let mutator = self.children[c].iter().rev().copied().find(|m| matches!(self.pose.kind(*m), Some(SOLID_COLOR) | Some(LINEAR_GRADIENT) | Some(RADIAL_GRADIENT)));
                let trim = stroke.then(|| self.children[c].iter().rev().copied().find(|m| self.pose.kind(*m) == Some(TRIM_PATH))).flatten();
                Some(ShapePaint { id: c, stroke, mutator, trim })
            })
            .collect()
    }

    /// `Artboard.computeDrawOrder` and `sortDrawOrder`: the drawables in tree order with their draw rules, the rules'
    /// targets sorted by their dependencies, each target's drawables moved before or after its drawable; drawn from
    /// the last to the first.
    fn draw_order(&self) -> Vec<usize> {
        // buildDrawOrder.
        let mut drawables: Vec<usize> = vec![];
        let mut flattened: HashMap<usize, usize> = HashMap::new();
        let mut rules: Vec<usize> = vec![];
        let own_rules = |id: usize| -> Option<usize> {
            if !self.is_transform(id) {
                return None;
            }
            self.children[id].iter().rev().copied().find(|c| self.pose.kind(*c) == Some(DRAW_RULES))
        };
        fn walk(s: &Scene, id: usize, inherited: Option<usize>, drawables: &mut Vec<usize>, flattened: &mut HashMap<usize, usize>, rules: &mut Vec<usize>, own: &dyn Fn(usize) -> Option<usize>, depth: usize) {
            if depth > 1000 {
                return;
            }
            let mut current = inherited;
            let kind = s.pose.kind(id);
            if kind.is_some_and(|k| DRAWABLES.contains(&k)) {
                if let Some(r) = own(id).or(inherited) {
                    flattened.insert(id, r);
                }
                drawables.push(id);
            }
            if let Some(r) = own(id) {
                current = Some(r);
                rules.push(r);
            }
            for &c in &s.children[id] {
                if s.pose.kind(c).is_some_and(|k| !LEAF_COMPONENTS.contains(&k)) {
                    walk(s, c, current, drawables, flattened, rules, own, depth + 1);
                }
            }
        }
        for &c in &self.children[0] {
            if self.pose.kind(c).is_some_and(|k| !LEAF_COMPONENTS.contains(&k)) {
                walk(self, c, None, &mut drawables, &mut flattened, &mut rules, &own_rules, 1);
            }
        }
        let targets_of = |r: usize| -> Vec<usize> { self.children[r].iter().copied().filter(|c| self.pose.kind(*c) == Some(DRAW_TARGET)).collect() };
        let target_drawable = |t: usize| -> Option<usize> {
            let d = usize::try_from(self.pose.uint(t, 119, -1)).ok()?;
            self.pose.kind(d).is_some_and(|k| DRAWABLES.contains(&k)).then_some(d)
        };
        let active_target = |r: usize| -> Option<usize> {
            let t = usize::try_from(self.pose.uint(r, 121, -1)).ok()?;
            (self.pose.kind(t) == Some(DRAW_TARGET)).then_some(t)
        };
        // The rules' dependencies: the root before every target, a rule's target before the targets of the drawables
        // it orders (DependencySorter: depth first, reversed).
        const ROOT: usize = usize::MAX;
        let mut dependents: HashMap<usize, Vec<usize>> = HashMap::new();
        let push = |d: &mut HashMap<usize, Vec<usize>>, from: usize, to: usize| {
            let v = d.entry(from).or_default();
            if !v.contains(&to) {
                v.push(to);
            }
        };
        for &r in &rules {
            for t in targets_of(r) {
                push(&mut dependents, ROOT, t);
                if let Some(rr) = target_drawable(t).and_then(|d| flattened.get(&d).copied()) {
                    for dt in targets_of(rr) {
                        push(&mut dependents, dt, t);
                    }
                }
            }
        }
        let mut order = vec![];
        let (mut perm, mut temp) = (std::collections::HashSet::new(), std::collections::HashSet::new());
        fn visit(n: usize, deps: &HashMap<usize, Vec<usize>>, perm: &mut std::collections::HashSet<usize>, temp: &mut std::collections::HashSet<usize>, order: &mut Vec<usize>) -> bool {
            if perm.contains(&n) {
                return true;
            }
            if !temp.insert(n) {
                return false;
            }
            for &d in deps.get(&n).map(Vec::as_slice).unwrap_or(&[]) {
                if !visit(d, deps, perm, temp, order) {
                    return false;
                }
            }
            perm.insert(n);
            order.push(n);
            true
        }
        let sorted: Vec<usize> = if visit(ROOT, &dependents, &mut perm, &mut temp, &mut order) { order.into_iter().rev().skip(1).collect() } else { vec![] };
        // sortDrawOrder, on a linked list by index into `drawables`.
        let m = drawables.len();
        let index: HashMap<usize, usize> = drawables.iter().enumerate().map(|(i, d)| (*d, i)).collect();
        let (mut prev, mut next) = (vec![None::<usize>; m], vec![None::<usize>; m]);
        let mut first_last: HashMap<usize, (Option<usize>, Option<usize>)> = HashMap::new();
        let (mut first, mut last): (Option<usize>, Option<usize>) = (None, None);
        for (i, d) in drawables.iter().enumerate() {
            let target = flattened.get(d).and_then(|r| active_target(*r));
            if let Some(t) = target {
                let e = first_last.entry(t).or_insert((None, None));
                if e.0.is_none() {
                    *e = (Some(i), Some(i));
                    prev[i] = None;
                    next[i] = None;
                } else {
                    if let Some(l) = e.1 {
                        next[l] = Some(i);
                    }
                    prev[i] = e.1;
                    e.1 = Some(i);
                    next[i] = None;
                }
            } else {
                prev[i] = last;
                next[i] = None;
                match last {
                    None => {
                        first = Some(i);
                        last = Some(i);
                    }
                    Some(l) => {
                        next[l] = Some(i);
                        last = Some(i);
                    }
                }
            }
        }
        for t in sorted {
            let Some(&(Some(rf), Some(rl))) = first_last.get(&t) else { continue };
            let Some(td) = target_drawable(t).and_then(|d| index.get(&d).copied()) else { continue };
            if self.pose.uint(t, 120, 0) == 0 {
                // before
                if let Some(p) = prev[td] {
                    next[p] = Some(rf);
                    prev[rf] = Some(p);
                }
                if Some(td) == first {
                    first = Some(rf);
                }
                prev[td] = Some(rl);
                next[rl] = Some(td);
            } else {
                if let Some(nx) = next[td] {
                    prev[nx] = Some(rl);
                    next[rl] = Some(nx);
                }
                if Some(td) == last {
                    last = Some(rl);
                }
                next[td] = Some(rf);
                prev[rf] = Some(td);
            }
        }
        let _ = first;
        // `firstDrawable = lastDrawable`, then drawn along `prev`.
        let mut out = vec![];
        let mut at = last;
        while let Some(i) = at {
            if out.len() > m {
                break;
            }
            out.push(drawables[i]);
            at = prev[i];
        }
        out
    }

    /// A drawable's clipping paths: its own ClippingShapes and its ancestors' (`Drawable.update` with
    /// `ComponentDirt.clip`), each the union of the fill paths of the shapes under its source, in world space.
    fn clips(&self, id: usize) -> Vec<Path> {
        let mut out = vec![];
        let mut p = Some(id);
        while let Some(a) = p {
            if self.is_transform(a) {
                for &c in &self.children[a] {
                    if self.pose.kind(c) != Some(CLIPPING_SHAPE) || !self.pose.flag(c, 94, true) {
                        continue;
                    }
                    let mut b = PathBuilder::new_with_fill_type(if self.pose.uint(c, 93, 0) == 1 { PathFillType::EvenOdd } else { PathFillType::Winding });
                    let source = usize::try_from(self.pose.uint(c, 92, -1)).ok().filter(|s| self.pose.kind(*s).is_some_and(|k| NODES.contains(&k)));
                    if let Some(source) = source {
                        let mut stack = vec![source];
                        while let Some(s) = stack.pop() {
                            if self.pose.kind(s) == Some(SHAPE) {
                                b.add_path(&self.composed(s, false));
                            }
                            stack.extend(self.children[s].iter().rev());
                        }
                    }
                    out.push(b.detach());
                }
            }
            p = self.parent[a];
        }
        out
    }

    /// A paint's Skia paint: its color or gradient at the container's render opacity, its blend mode.
    fn sk_paint(&self, sp: &ShapePaint, render_opacity: f64, world_gradient: Option<Mat>, blend: i64) -> Option<Paint> {
        let m = sp.mutator?;
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        if let Some(mode) = blend_mode(blend) {
            paint.set_blend_mode(mode);
        }
        match self.pose.kind(m)? {
            SOLID_COLOR => {
                let c = self.pose.color(m, 37, 0xFF747474);
                let a = ((c >> 24) & 0xff) as f64 / 255.0;
                paint.set_color(Color::new((c & 0x00ff_ffff) | (alpha(a * render_opacity) << 24)));
            }
            kind => {
                let mut stops: Vec<(f64, u32)> = self.children[m]
                    .iter()
                    .filter(|s| self.pose.kind(**s) == Some(GRADIENT_STOP))
                    .map(|&s| (self.pose.num(s, 39, 0.0), self.pose.color(s, 38, 0xFFFFFFFF)))
                    .collect();
                stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                let colors: Vec<Color> = stops.iter().map(|s| Color::new(s.1)).collect();
                let positions: Vec<f32> = stops.iter().map(|s| s.0.clamp(0.0, 1.0) as f32).collect();
                let (mut start, mut end) = ((self.pose.num(m, 42, 0.0), self.pose.num(m, 33, 0.0)), (self.pose.num(m, 34, 0.0), self.pose.num(m, 35, 0.0)));
                if let Some(w) = world_gradient {
                    start = apply(w, start);
                    end = apply(w, end);
                }
                let (s, e) = (Point::new(start.0 as f32, start.1 as f32), Point::new(end.0 as f32, end.1 as f32));
                let shader = if kind == RADIAL_GRADIENT {
                    let r = ((end.0 - start.0).powi(2) + (end.1 - start.1).powi(2)).sqrt();
                    Shader::radial_gradient(s, r as f32, colors.as_slice(), positions.as_slice(), TileMode::Clamp, None, None)
                } else {
                    Shader::linear_gradient((s, e), colors.as_slice(), positions.as_slice(), TileMode::Clamp, None, None)
                };
                paint.set_shader(shader);
                paint.set_color(Color::from_argb(alpha(self.pose.num(m, 46, 1.0) * render_opacity) as u8, 255, 255, 255));
            }
        }
        if sp.stroke {
            paint.set_style(skia_safe::paint::Style::Stroke);
            paint.set_stroke_width(self.pose.num(sp.id, 47, 1.0) as f32);
            paint.set_stroke_cap(match self.pose.uint(sp.id, 48, 0) {
                1 => skia_safe::paint::Cap::Round,
                2 => skia_safe::paint::Cap::Square,
                _ => skia_safe::paint::Cap::Butt,
            });
            paint.set_stroke_join(match self.pose.uint(sp.id, 49, 0) {
                1 => skia_safe::paint::Join::Round,
                2 => skia_safe::paint::Join::Bevel,
                _ => skia_safe::paint::Join::Miter,
            });
        }
        Some(paint)
    }

    /// `Artboard.draw` from the artboard's space (after `translate(width × originX, height × originY)`).
    fn draw(&self, canvas: &skia_safe::Canvas) {
        let (w, h) = (self.pose.num(0, 7, 0.0), self.pose.num(0, 8, 0.0));
        let (ox, oy) = (self.pose.num(0, 11, 0.0), self.pose.num(0, 12, 0.0));
        let artboard_opacity = self.fill_opacity.unwrap_or_else(|| self.pose.num(0, 18, 1.0));
        let rect = {
            let mut b = PathBuilder::new();
            b.add_rect(Rect::from_xywh((-w * ox) as f32, (-h * oy) as f32, w as f32, h as f32), None, None);
            b.detach()
        };
        for sp in self.paints(0).iter().filter(|p| !p.stroke) {
            if !self.pose.flag(sp.id, 41, true) || artboard_opacity == 0.0 {
                continue;
            }
            if let Some(paint) = self.sk_paint(sp, artboard_opacity, None, 3) {
                canvas.draw_path(&rect.with_fill_type(fill_type(self.pose.uint(sp.id, 40, 0))), &paint);
            }
        }
        for &d in &self.order {
            if self.collapsed[d] || self.pose.uint(d, 129, 0) & 1 != 0 || self.opacity[d] == 0.0 {
                continue;
            }
            match self.pose.kind(d) {
                Some(SHAPE) => self.draw_shape(canvas, d),
                Some(IMAGE) => self.draw_image(canvas, d),
                Some(NESTED_ARTBOARD) => self.draw_nested(canvas, d),
                Some(TEXT) => self.draw_text(canvas, d),
                _ => {}
            }
        }
    }

    /// `Shape.draw`.
    fn draw_shape(&self, canvas: &skia_safe::Canvas, shape: usize) {
        let paints = self.paints(shape);
        let (fills, strokes): (Vec<&ShapePaint>, Vec<&ShapePaint>) = paints.iter().partition(|p| !p.stroke);
        let tas = |sp: &ShapePaint| self.pose.flag(sp.id, 50, true);
        // Shape.update (ComponentDirt.path).
        let want_local = strokes.iter().any(|s| tas(s));
        let want_world = strokes.iter().any(|s| !tas(s));
        let mut fill_in_world = want_world || !want_local;
        if fills.iter().any(|f| f.mutator.is_some_and(|m| matches!(self.pose.kind(m), Some(LINEAR_GRADIENT) | Some(RADIAL_GRADIENT)))) {
            fill_in_world = false;
        }
        let world = self.world[shape];
        let opacity = self.opacity[shape];
        let blend = self.pose.uint(shape, 23, 3);
        let clips = self.clips(shape);
        if !clips.is_empty() {
            canvas.save();
            for c in &clips {
                canvas.clip_path(c, ClipOp::Intersect, true);
            }
        }
        let local_path = (want_local || !fill_in_world).then(|| self.composed(shape, true));
        let world_path = (want_world || fill_in_world).then(|| self.composed(shape, false));
        let fill_path = if fill_in_world { world_path.as_ref() } else { local_path.as_ref() };
        if !fill_in_world {
            canvas.save();
            canvas.concat(&sk_matrix(world));
        }
        for f in &fills {
            if !self.pose.flag(f.id, 41, true) || opacity == 0.0 {
                continue;
            }
            let (Some(path), Some(paint)) = (fill_path, self.sk_paint(f, opacity, None, blend)) else { continue };
            canvas.draw_path(&path.with_fill_type(fill_type(self.pose.uint(f.id, 40, 0))), &paint);
        }
        if !fill_in_world {
            canvas.restore();
        }
        for s in &strokes {
            if !self.pose.flag(s.id, 41, true) || opacity == 0.0 || self.pose.num(s.id, 47, 1.0) <= 0.0 {
                continue;
            }
            let local = tas(s);
            let Some(path) = (if local { local_path.as_ref() } else { world_path.as_ref() }) else { continue };
            let Some(paint) = self.sk_paint(s, opacity, (!local).then_some(world), blend) else { continue };
            let path = match s.trim { Some(t) => self.trimmed(path, t), None => path.clone() };
            if local {
                canvas.save();
                canvas.concat(&sk_matrix(world));
                canvas.draw_path(&path, &paint);
                canvas.restore();
            } else {
                canvas.draw_path(&path, &paint);
            }
        }
        if !clips.is_empty() {
            canvas.restore();
        }
    }

    /// `TrimPath.effectPath` (trim_path.dart, trim_path_drawing.dart).
    fn trimmed(&self, source: &Path, trim: usize) -> Path {
        let p = &self.pose;
        let sequential = p.uint(trim, 117, 0) == 1;
        let mut start = p.num(trim, 114, 0.0).clamp(0.0, 1.0);
        let mut end = p.num(trim, 115, 0.0).clamp(0.0, 1.0);
        let offset = p.num(trim, 116, 0.0);
        let inverted = start > end;
        if (start - end).abs() == 1.0 {
            return source.clone();
        }
        start = (start + offset) % 1.0;
        end = (end + offset) % 1.0;
        if start < 0.0 {
            start += 1.0;
        }
        if end < 0.0 {
            end += 1.0;
        }
        if inverted {
            std::mem::swap(&mut start, &mut end);
        }
        let (a, b, complement) = if end >= start { (start, end, false) } else { (end, start, true) };
        trim_path(source, a, b, complement, sequential)
    }

    #[cfg(test)]
    fn shapes(&self) -> Vec<usize> {
        self.order.iter().copied().filter(|d| self.pose.kind(*d) == Some(SHAPE)).collect()
    }
}

fn fill_type(rule: i64) -> PathFillType {
    if rule == 1 { PathFillType::EvenOdd } else { PathFillType::Winding }
}

/// `withOpacity`: the alpha byte of an opacity (× 255 rounded).
fn alpha(opacity: f64) -> u32 {
    (opacity.clamp(0.0, 1.0) * 255.0).round() as u32
}

/// Flutter's `BlendMode.values[i]`, which Skia's SkBlendMode lists in the same order.
fn blend_mode(i: i64) -> Option<BlendMode> {
    use BlendMode::*;
    [Clear, Src, Dst, SrcOver, DstOver, SrcIn, DstIn, SrcOut, DstOut, SrcATop, DstATop, Xor, Plus, Modulate, Screen, Overlay, Darken, Lighten,
        ColorDodge, ColorBurn, HardLight, SoftLight, Difference, Exclusion, Multiply, Hue, Saturation, Color, Luminosity]
    .get(usize::try_from(i).ok()?)
    .copied()
}

/// `updateTrimPath`: the parts of the contours between `start` and `stop` (fractions of the whole length when
/// sequential, of each contour's otherwise), or outside them when `complement`.
fn trim_path(path: &Path, start_t: f64, stop_t: f64, complement: bool, sequential: bool) -> Path {
    let metrics: Vec<skia_safe::ContourMeasure> = ContourMeasureIter::new(path, false, None).collect();
    let mut result = PathBuilder::new();
    let extract = |m: &skia_safe::ContourMeasure, a: f64, b: f64| -> Path {
        let mut pb = PathBuilder::new();
        let _ = m.segment(a as f32, b as f32, &mut pb, true);
        pb.detach()
    };
    if sequential {
        let total: f64 = metrics.iter().map(|m| m.length() as f64).sum();
        let (trim_start, trim_stop) = (total * start_t, total * stop_t);
        // `_appendPathSegmentSequential`, with the first extracted contour kept apart.
        struct First {
            path: PathBuilder,
            metric: usize,
            length: f64,
        }
        let append = |result: &mut PathBuilder, start: f64, stop: f64, mut first: Option<First>| -> Option<First> {
            let (mut next_offset, mut offset) = (0.0, 0.0);
            for (i, m) in metrics.iter().enumerate() {
                let len = m.length() as f64;
                next_offset += len;
                if start < next_offset {
                    let st = (start - offset).max(0.0);
                    let et = len.min(stop - offset);
                    let extract_length = et - st;
                    let extracted = extract(m, st, et);
                    match &mut first {
                        None => first = Some(First { path: PathBuilder::new_path(&extracted), metric: i, length: extract_length }),
                        Some(f) if f.metric == i => {
                            f.length += extract_length;
                            if m.is_closed() {
                                f.path.add_path_with_transform(&extracted, &Matrix::new_identity(), skia_safe::path::AddPathMode::Extend);
                            } else {
                                result.add_path(&extracted);
                            }
                        }
                        Some(_) => {
                            if m.is_closed() && extract_length == len {
                                let mut pb = PathBuilder::new_path(&extracted);
                                pb.close();
                                result.add_path(&pb.detach());
                            } else {
                                result.add_path(&extracted);
                            }
                        }
                    }
                    if stop < next_offset {
                        break;
                    }
                }
                offset = next_offset;
            }
            first
        };
        let mut first = None;
        if complement {
            if trim_stop < total {
                first = append(&mut result, trim_stop, total, None);
            }
            if trim_start > 0.0 {
                first = append(&mut result, 0.0, trim_start, first);
            }
        } else if trim_start < trim_stop {
            first = append(&mut result, trim_start, trim_stop, None);
        }
        if let Some(mut f) = first {
            if f.length == metrics[f.metric].length() as f64 {
                f.path.close();
            }
            result.add_path(&f.path.detach());
        }
    } else {
        for m in &metrics {
            let len = m.length() as f64;
            let (trim_start, trim_stop) = (len * start_t, len * stop_t);
            let segment = |result: &mut PathBuilder, a: f64, b: f64, move_to: bool| {
                if a < len {
                    let extracted = extract(m, a, b);
                    if move_to {
                        result.add_path(&extracted);
                    } else {
                        result.add_path_with_transform(&extracted, &Matrix::new_identity(), skia_safe::path::AddPathMode::Extend);
                    }
                }
            };
            if complement {
                let extract_start = trim_stop < len;
                if extract_start {
                    segment(&mut result, trim_stop, len, true);
                }
                if trim_start > 0.0 {
                    segment(&mut result, 0.0, trim_start, !extract_start || !m.is_closed());
                }
            } else if trim_start < trim_stop {
                segment(&mut result, trim_start, trim_stop, true);
            }
        }
    }
    result.detach()
}

/// `RiveRenderBox.computeAlignment` for a `frame` (w, h) and the artboard's size: `Alignment.center`.
fn alignment(fit: &str, frame: (f64, f64), content: (f64, f64)) -> Mat {
    let (cw, ch) = content;
    if cw == 0.0 || ch == 0.0 {
        return IDENTITY;
    }
    let (fw, fh) = frame;
    let (sx, sy) = match fit {
        "fill" => (fw / cw, fh / ch),
        "cover" => {
            let s = (fw / cw).max(fh / ch);
            (s, s)
        }
        "fitHeight" => (fh / ch, fh / ch),
        "fitWidth" => (fw / cw, fw / cw),
        "none" => (1.0, 1.0),
        "scaleDown" => {
            let s = (fw / cw).min(fh / ch).min(1.0);
            (s, s)
        }
        _ => {
            let s = (fw / cw).min(fh / ch);
            (s, s)
        }
    };
    [sx, 0.0, 0.0, sy, fw / 2.0 - cw / 2.0 * sx, fh / 2.0 - ch / 2.0 * sy]
}

/// The frames the app draws until `elapsed` seconds of play: the first advances by 0 (a nested state machine has only
/// left its entry state when it shows: measured against `flutter test`), then a frame each 1/60 s; the last one shows
/// the time `elapsed` (the controllers apply before they advance) and advances its nested artboards one frame
/// further.
pub fn frames(elapsed: Option<f64>) -> Vec<f64> {
    let mut out = vec![0.0];
    let Some(e) = elapsed.filter(|e| *e > 0.0) else { return out };
    const STEP: f64 = 1.0 / 60.0;
    let n = (e / STEP).floor() as usize;
    out.extend(std::iter::repeat_n(STEP, n));
    let rest = e - n as f64 * STEP;
    if rest > 1e-9 {
        out.push(rest);
    }
    out.push(STEP);
    out
}

/// The controllers' animations at `shown` seconds over the file's values, then the joysticks: the values the update
/// of that frame starts from, and whether an animation is still playing.
fn pose_at<'a>(board: &'a Board, controllers: &[Controller], shown: f64) -> (Pose<'a>, bool) {
    let mut pose = Pose::new(board);
    let mut playing = false;
    for c in controllers {
        let Animation::Linear(l) = &board.animations[c.animation] else { continue };
        let (time, going) = local_time(l, shown, c.one_shot);
        playing |= going;
        pose.apply(l, time);
    }
    (apply_joysticks(pose), playing)
}

/// `pose_at` with the values a layout sets first (`controlSize`, before the controllers apply).
fn pose_at_scaled<'a>(board: &'a Board, controllers: &[Controller], shown: f64, writes: &[(usize, u64, f64)]) -> (Pose<'a>, bool) {
    let mut pose = Pose::new(board);
    for &(id, key, v) in writes {
        if let Some(vals) = pose.vals.get_mut(id) {
            vals.insert(key, Prop::Double(v as f32));
        }
    }
    let mut playing = false;
    for c in controllers {
        let Animation::Linear(l) = &board.animations[c.animation] else { continue };
        let (time, going) = local_time(l, shown, c.one_shot);
        playing |= going;
        pose.apply(l, time);
    }
    (apply_joysticks(pose), playing)
}

/// Each nested artboard's mounted artboard's size (`originalArtboardWidth` / `Height`).
fn nested_sizes(riv: &Riv, pose: &Pose) -> HashMap<usize, (f64, f64)> {
    nested::nested_artboards(pose)
        .into_iter()
        .filter_map(|id| {
            let b = riv.boards.get(usize::try_from(pose.uint(id, 197, -1)).ok()?)?;
            let o = b.objects.first()?.as_ref()?;
            Some((id, (num_of(&o.props, 7, 0.0), num_of(&o.props, 8, 0.0))))
        })
        .collect()
}

/// Artboard.advanceInternal: the joysticks after the controllers, before the update when none has a handle
/// (`canPreApplyJoysticks`), else after it, each one with a handle after another update.
fn apply_joysticks(mut pose: Pose) -> Pose {
    let board = pose.board;
    let joysticks: Vec<usize> = (0..board.objects.len()).filter(|j| pose.kind(*j) == Some(JOYSTICK)).collect();
    if joysticks.is_empty() {
        return pose;
    }
    let handle = |pose: &Pose, j: usize| usize::try_from(pose.uint(j, 313, -1)).ok().filter(|h| pose.kind(*h).is_some_and(|k| TRANSFORMS.contains(&k)));
    if joysticks.iter().all(|j| handle(&pose, *j).is_none()) {
        for &j in &joysticks {
            joystick(&mut pose, j);
        }
        return pose;
    }
    let mut scene = Scene::build(pose);
    for &j in &joysticks {
        if let Some(h) = handle(&scene.pose, j) {
            scene = Scene::build(scene.pose);
            let (x, y) = scene.joystick_position(j, h);
            scene.pose.vals[j].insert(299, Prop::Double(x as f32));
            scene.pose.vals[j].insert(300, Prop::Double(y as f32));
        }
        joystick(&mut scene.pose, j);
    }
    scene.pose
}

/// The scene the last of `frames` draws (see `frames`), with its nested artboards played frame by frame, and
/// whether an animation is still playing.
/// What playing frame by frame leaves (the nested artboards' instances, the layouts) after `n` frames.
#[derive(Clone)]
struct Sim<'a> {
    n: usize,
    t: f64,
    nested: Vec<(usize, nested::Mounted<'a>)>,
    layout: Option<layout::LayoutSim>,
}

impl<'a> Sim<'a> {
    /// The artboard's instance as it is made (its nested artboards mounted from the file's values).
    fn new(riv: &'a Riv, board: &'a Board) -> Self {
        let pose = Pose::new(board);
        let nested = nested::nested_artboards(&pose).into_iter().filter_map(|id| nested::Mounted::mount(riv, &pose, id, 0).map(|m| (id, m))).collect();
        let layout = layout::has_layout(&pose).then(|| layout::LayoutSim::new(Pose::new(board)));
        Sim { n: 0, t: 0.0, nested, layout }
    }

    /// Plays `frames` from the `n` already played up to `upto` (excluded); `last` is the frame drawn.
    fn play(&mut self, riv: &'a Riv, board: &'a Board, controllers: &[Controller], frames: &[f64], upto: usize, last: usize) {
        while self.n < upto {
            let k = self.n;
            let dt = frames[k];
            // advanceInternal: the layout pass first (the values of the frame before: the file's at the first frame),
            // then the controllers, the update, the nested artboards.
            if let Some(l) = self.layout.as_mut() {
                let before = if k == 0 {
                    let mut p = Pose::new(board);
                    for &(id, key, v) in l.writes() {
                        if let Some(vals) = p.vals.get_mut(id) {
                            vals.insert(key, Prop::Double(v as f32));
                        }
                    }
                    p
                } else {
                    pose_at_scaled(board, controllers, self.t - frames[k - 1], l.writes()).0
                };
                let sizes = nested_sizes(riv, &before);
                l.step(k, frames, last, before, &sizes);
            }
            if !self.nested.is_empty() {
                let (frame, _) = pose_at(board, controllers, self.t);
                for (id, m) in &mut self.nested {
                    m.advance(&frame, *id, dt);
                }
            }
            self.t += dt;
            self.n += 1;
        }
    }
}

thread_local! {
    /// The play state of the artboards the canvas animates, kept at the frame before the last two (the next frame
    /// played starts from there): its file, the frames played, the state.
    static SIMS: RefCell<HashMap<u64, (Arc<Riv>, Vec<f64>, Sim<'static>)>> = RefCell::new(HashMap::new());
}

/// The scene the last of `frames` draws (see `frames`), with its nested artboards and layouts played frame by frame,
/// and whether an animation is still playing. With the file's `Arc` (the canvas), the play state is kept between
/// calls: a later time continues from it.
fn posed<'a>(riv: &'a Riv, shared: Option<&Arc<Riv>>, board: &'a Board, controllers: &[Controller], frames: &[f64]) -> (Scene<'a>, bool) {
    let shown: f64 = frames[..frames.len().saturating_sub(1)].iter().sum();
    let last = frames.len().saturating_sub(1);
    let fresh = Pose::new(board);
    let stateful = layout::has_layout(&fresh) || !nested::nested_artboards(&fresh).is_empty();
    let sim = if !stateful {
        None
    } else {
        let key = {
            let mut h = DefaultHasher::new();
            (riv as *const Riv as usize, board as *const Board as usize).hash(&mut h);
            for c in controllers {
                (c.animation, c.one_shot).hash(&mut h);
            }
            h.finish()
        };
        let keep = frames.len().saturating_sub(2);
        let cached: Option<Sim<'a>> = shared.and_then(|arc| {
            SIMS.with(|s| {
                let s = s.borrow();
                let (owner, played, sim) = s.get(&key)?;
                (Arc::ptr_eq(owner, arc) && played.len() <= keep && frames.starts_with(played)).then(|| {
                    // The state borrows the file the entry holds (`owner`, the same as `riv`).
                    let sim: Sim<'static> = sim.clone();
                    unsafe { std::mem::transmute::<Sim<'static>, Sim<'a>>(sim) }
                })
            })
        });
        let mut sim = cached.unwrap_or_else(|| Sim::new(riv, board));
        sim.play(riv, board, controllers, frames, keep, last);
        if let Some(arc) = shared {
            let kept: Sim<'static> = unsafe { std::mem::transmute::<Sim<'a>, Sim<'static>>(sim.clone()) };
            SIMS.with(|s| {
                let mut s = s.borrow_mut();
                if s.len() > 16 {
                    s.clear();
                }
                s.insert(key, (arc.clone(), frames[..keep].to_vec(), kept));
            });
        }
        sim.play(riv, board, controllers, frames, frames.len(), last);
        Some(sim)
    };
    let placed = sim.as_ref().and_then(|s| s.layout.as_ref()).map(|l| l.placed());
    let (pose, playing) = match &placed {
        Some(placed) if !placed.writes.is_empty() => pose_at_scaled(board, controllers, shown, &placed.writes),
        _ => pose_at(board, controllers, shown),
    };
    let first_opacity = if shown == 0.0 { pose.num(0, 18, 1.0) } else { pose_at(board, controllers, 0.0).0.num(0, 18, 1.0) };
    let mut scene = Scene::build_placed(pose, placed.as_ref());
    scene.fill_opacity = Some(first_opacity);
    let mut nested_playing = false;
    if let Some(sim) = &sim {
        for (id, m) in &sim.nested {
            let inner = m.scene(&scene, *id);
            scene.nested.insert(*id, Box::new(inner));
            nested_playing = true;
        }
    }
    (scene, playing || nested_playing)
}

/// A joystick's animations (`Joystick.onAdded`: indices into `artboard.animations`, linear ones).
fn joystick_animations<'a>(pose: &Pose<'a>, j: usize) -> (Option<&'a Linear>, Option<&'a Linear>) {
    let board = pose.board;
    let get = |key: u64| match usize::try_from(pose.uint(j, key, -1)).ok().and_then(|i| board.animations.get(i)) {
        Some(Animation::Linear(l)) => Some(l),
        _ => None,
    };
    (get(301), get(302))
}

/// `Joystick.apply`: its x animation at (x + 1) / 2 of its duration, its y animation likewise (inverted by its flags).
fn joystick(pose: &mut Pose, j: usize) {
    let (xa, ya) = joystick_animations(pose, j);
    let flags = pose.uint(j, 312, 0);
    for (animation, key, invert) in [(xa, 299, flags & 1 != 0), (ya, 300, flags & 2 != 0)] {
        let Some(l) = animation else { continue };
        let v = pose.num(j, key, 0.0);
        let v = if invert { -v } else { v };
        pose.apply(l, (v + 1.0) / 2.0 * (l.end_seconds() - l.start_seconds()));
    }
}

/// Draws the artboard into `canvas`, whose unit is the widget's logical pixel with the box at (0, 0) and `size` big:
/// `RiveRenderObject.paint` (beforeDraw's clip, the fit's transform, `Artboard.draw`).
fn render(canvas: &skia_safe::Canvas, scene: &Scene, size: (f64, f64), fit: &str) {
    let (w, h) = (scene.pose.num(0, 7, 0.0), scene.pose.num(0, 8, 0.0));
    let clip = scene.pose.flag(0, 196, true);
    canvas.save();
    if clip {
        canvas.clip_rect(Rect::from_xywh(0.0, 0.0, size.0 as f32, size.1 as f32), ClipOp::Intersect, true);
    }
    canvas.concat(&sk_matrix(alignment(fit, size, (w, h))));
    canvas.save();
    if clip {
        canvas.clip_rect(Rect::from_xywh(0.0, 0.0, w as f32, h as f32), ClipOp::Intersect, true);
    }
    canvas.translate(((w * scene.pose.num(0, 11, 0.0)) as f32, (h * scene.pose.num(0, 12, 0.0)) as f32));
    scene.draw(canvas);
    canvas.restore();
    canvas.restore();
}

/// The artboard drawn into `px` × `py` pixels (premultiplied RGBA), the box of logical `size` at pixel `off` scaled
/// by `k`; None when the app shows nothing (see `setup`). Also whether an animation is still playing.
#[cfg(test)]
pub fn raster(riv: &Riv, spec: &Spec, elapsed: Option<f64>, size: (f64, f64), k: f64, off: (f64, f64), px: (usize, usize)) -> Option<(Vec<u8>, bool)> {
    raster_frames(riv, spec, &frames(elapsed), size, k, off, px)
}

/// `raster` after the frames given (each one's time advanced).
#[cfg(test)]
pub fn raster_frames(riv: &Riv, spec: &Spec, frames: &[f64], size: (f64, f64), k: f64, off: (f64, f64), px: (usize, usize)) -> Option<(Vec<u8>, bool)> {
    let (board, controllers) = setup(riv, spec)?;
    raster_board(riv, None, board, &controllers, spec.fit, frames, size, k, off, px)
}

/// `raster` of the canvas's file (its play state kept between frames).
#[allow(clippy::too_many_arguments)]
fn raster_shared(riv: &Arc<Riv>, spec: &Spec, elapsed: Option<f64>, size: (f64, f64), k: f64, off: (f64, f64), px: (usize, usize)) -> Option<(Vec<u8>, bool)> {
    let (board, controllers) = setup(riv, spec)?;
    raster_board(riv, Some(riv), board, &controllers, spec.fit, &frames(elapsed), size, k, off, px)
}

/// `raster_frames` of an artboard with these controllers.
#[allow(clippy::too_many_arguments)]
fn raster_board(riv: &Riv, shared: Option<&Arc<Riv>>, board: &Board, controllers: &[Controller], fit: &str, frames: &[f64], size: (f64, f64), k: f64, off: (f64, f64), px: (usize, usize)) -> Option<(Vec<u8>, bool)> {
    let (scene, playing) = posed(riv, shared, board, controllers, frames);
    // An sRGB surface, as the engine's: an image with another colour profile is converted as it is sampled.
    let info = ImageInfo::new((px.0 as i32, px.1 as i32), ColorType::RGBA8888, AlphaType::Premul, Some(skia_safe::ColorSpace::new_srgb()));
    let mut surface = skia_safe::surfaces::raster(&info, None, None)?;
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.translate((off.0 as f32, off.1 as f32));
    canvas.scale((k as f32, k as f32));
    render(canvas, &scene, size, fit);
    let mut rgba = vec![0u8; px.0 * px.1 * 4];
    surface.read_pixels(&info, &mut rgba, px.0 * 4, (0, 0)).then_some((rgba, playing))
}

/// The files parsed, by the bytes `rive_file` read.
fn parsed(source: &str) -> Option<Arc<Riv>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (usize, Arc<Riv>)>>> = OnceLock::new();
    let bytes = crate::rive_file::bytes(source)?;
    let key = Arc::as_ptr(&bytes) as usize;
    let mut cache = CACHE.get_or_init(Default::default).lock().ok()?;
    if let Some((k, riv)) = cache.get(source) {
        if *k == key {
            return Some(riv.clone());
        }
    }
    let riv = Arc::new(import(crate::rive_file::objects(&bytes).ok()?));
    cache.insert(source.to_string(), (key, riv.clone()));
    Some(riv)
}

struct Cached {
    texture: egui::TextureHandle,
    /// Its pixels, registered with the texture (`media::register_pixels`): a layer's Skia draws it too.
    _pixels: Arc<crate::media::TexPixels>,
    used: u64,
    /// A frame of an animation playing (kept two passes only: the next frame draws another).
    frame: bool,
    playing: bool,
}

thread_local! {
    static TEXTURES: RefCell<HashMap<u64, Cached>> = RefCell::new(HashMap::new());
}

/// Draws the file at `source` in `rect` (the RiveAnimation's box on the screen, `zoom` points per logical pixel) as the
/// app shows it: nothing while the file loads or when it can't be shown, else the artboard at its first frame
/// (`elapsed` None) or after `elapsed` seconds of play. Returns whether an animation is still playing.
pub fn paint(painter: &egui::Painter, rect: egui::Rect, zoom: f32, source: &str, spec: &Spec, elapsed: Option<f64>) -> bool {
    let ctx = painter.ctx();
    if !matches!(crate::rive_file::contents(ctx, source), crate::rive_file::State::Ready(_)) {
        return false;
    }
    let Some(riv) = parsed(source) else { return false };
    let Some((board, _)) = setup(&riv, spec) else { return false };
    images::set_repaint(ctx);
    let clip = board.objects.first().and_then(|o| o.as_ref()).is_none_or(|o| bool_of(&o.props, 196, true));
    let ppp = ctx.pixels_per_point() as f64;
    let k = zoom as f64 * ppp;
    // The pixels drawn: the box (clipped to it) or, unclipped, what of the screen is visible.
    let area = if clip { rect.intersect(painter.clip_rect()) } else { painter.clip_rect() };
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return false;
    }
    let px = [(area.min.x as f64 * ppp).floor(), (area.min.y as f64 * ppp).floor(), (area.max.x as f64 * ppp).ceil(), (area.max.y as f64 * ppp).ceil()];
    let max_side = ctx.input(|i| i.max_texture_side).max(1) as f64;
    let (w, h) = ((px[2] - px[0]).min(max_side), (px[3] - px[1]).min(max_side));
    if w < 1.0 || h < 1.0 || w * h > (16u64 << 20) as f64 {
        return false;
    }
    let off = (rect.min.x as f64 * ppp - px[0], rect.min.y as f64 * ppp - px[1]);
    let size = ((rect.width() / zoom) as f64, (rect.height() / zoom) as f64);
    let mut hasher = DefaultHasher::new();
    (Arc::as_ptr(&riv) as usize, spec.artboard, spec.animations, spec.once, spec.autoplay, spec.fit, elapsed.map(f64::to_bits)).hash(&mut hasher);
    (k.to_bits(), off.0.to_bits(), off.1.to_bits(), size.0.to_bits(), size.1.to_bits(), w as usize, h as usize).hash(&mut hasher);
    // The context's own number (a context made after another one was dropped may sit at its address, its textures
    // gone: one render per state of the settings-parity tool).
    static CONTEXTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let context = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::new("rive-paint-context"), || CONTEXTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1));
    (context, images::generation()).hash(&mut hasher);
    let key = hasher.finish();
    let pass = ctx.cumulative_pass_nr();
    let mut playing = false;
    let texture = TEXTURES.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(c) = t.get_mut(&key) {
            c.used = pass;
            playing = c.playing;
            return Some(c.texture.clone());
        }
        t.retain(|_, c| c.used + if c.frame { 2 } else { 120 } >= pass);
        let (rgba, going) = raster_shared(&riv, spec, elapsed, size, k, off, (w as usize, h as usize))?;
        playing = going && elapsed.is_some();
        let image = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], &rgba);
        let texture = ctx.load_texture(format!("rive-{key}"), image, egui::TextureOptions::LINEAR);
        let pixels = Arc::new(crate::media::TexPixels { size: [w as usize, h as usize], premultiplied: true, rgba });
        crate::media::register_pixels(texture.id(), &pixels);
        t.insert(key, Cached { texture: texture.clone(), _pixels: pixels, used: pass, frame: elapsed.is_some(), playing });
        Some(texture)
    });
    let Some(texture) = texture else { return false };
    let screen = egui::Rect::from_min_max(egui::pos2((px[0] / ppp) as f32, (px[1] / ppp) as f32), egui::pos2(((px[0] + w) / ppp) as f32, ((px[1] + h) / ppp) as f32));
    painter.image(texture.id(), screen, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    playing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> Riv {
        file_at(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/rive").join(name))
    }

    fn file_at(path: &std::path::Path) -> Riv {
        import(crate::rive_file::objects(&std::fs::read(path).unwrap()).unwrap())
    }

    fn spec<'a>(fit: &'a str) -> Spec<'a> {
        Spec { artboard: "", animations: "", once: false, autoplay: true, fit }
    }

    #[test]
    fn rive_rocket_shapes_and_colors() {
        let riv = file("rocket.riv");
        assert_eq!(riv.boards.len(), 1);
        let (board, controllers) = setup(&riv, &spec("contain")).unwrap();
        assert_eq!(board.name, "New Artboard");
        // No animation named: the artboard's first ("idle"), a SimpleAnimation.
        assert_eq!(controllers.len(), 1);
        let (scene, _) = posed(&riv, None, board, &controllers, &frames(None));
        // The 12 shapes of the file, drawn (the DrawRules moves one before its target).
        assert_eq!(scene.shapes().len(), 12);
        // The artboard's white fill, the first shape's SolidColor.
        let fills = scene.paints(0);
        assert_eq!(fills.len(), 1);
        assert_eq!(scene.pose.color(fills[0].mutator.unwrap(), 37, 0), 0xffffffff);
        // Id 2 (the file's third object: the backboard takes none) is a Shape whose Ellipse (233.58 wide) is stroked
        // 47.13 thick in 0xffff1b70.
        let paints = scene.paints(2);
        assert!(paints[0].stroke);
        assert_eq!(scene.pose.color(paints[0].mutator.unwrap(), 37, 0), 0xffff1b70);
        // Its circle in world space: centred on node 1 (300, 306.65) moved by the shape's y (-10.73) × 0.5768.
        let world = scene.composed(2, false);
        let b = world.compute_tight_bounds();
        let r = 233.58438 / 2.0 * 0.5767869;
        assert!((b.center_x() - 300.0).abs() < 0.01, "{b:?}");
        assert!((b.center_y() - (306.65103 - 10.730743 * 0.5767869)).abs() < 0.01, "{b:?}");
        assert!((b.width() / 2.0 - r).abs() < 0.01, "{b:?}");
    }

    #[test]
    fn rive_rectangle_corners_and_keyframes() {
        // A rectangle with a rounded top-left corner: the corner cut, the rest square.
        let path = build_path(&[straight(0.0, 0.0, 10.0), straight(100.0, 0.0, 0.0), straight(100.0, 50.0, 0.0), straight(0.0, 50.0, 0.0)], true).unwrap();
        let b = path.compute_tight_bounds();
        assert_eq!((b.left, b.top, b.right, b.bottom), (0.0, 0.0, 100.0, 50.0));
        assert!(!path.contains(Point::new(1.0, 1.0)));
        assert!(path.contains(Point::new(4.0, 4.0)) && path.contains(Point::new(99.0, 1.0)) && path.contains(Point::new(1.0, 49.0)));
        // Cubic ease (0.42, 0, 0.58, 1) is symmetric; the elastic ease out ends at 1.
        let f = CubicFactor::new(0.42, 0.58);
        assert!((calc_bezier(f.get_t(0.5), 0.0, 1.0) - 0.5).abs() < 1e-6);
        assert!((elastic(1, 1.0, 1.0, 1.0) - 1.0).abs() < 1e-3);
        assert_eq!(lerp_color(0xff000000, 0xffffffff, 0.5), 0xff808080);
        // Loop and ping-pong times.
        let l = Linear { name: String::new(), fps: 60.0, duration: 60.0, speed: 1.0, looping: 1, work_start: -1.0, work_end: -1.0, work_area: false, quantize: false, keyed: vec![] };
        assert!((local_time(&l, 1.25, false).0 - 0.25).abs() < 1e-9);
        let p = Linear { looping: 2, ..l };
        assert!((local_time(&p, 1.25, false).0 - 0.75).abs() < 1e-9);
        let o = Linear { looping: 0, ..p };
        assert_eq!(local_time(&o, 2.0, false), (1.0, false));
        assert_eq!(local_time(&o, 2.0, true), (0.0, false));
    }

    #[test]
    fn rive_what_the_app_refuses_draws_nothing() {
        let riv = file("rocket.riv");
        assert!(setup(&riv, &Spec { artboard: "New Artboard ", ..spec("contain") }).is_some());
        assert!(setup(&riv, &Spec { artboard: "Missing", ..spec("contain") }).is_none());
        // Named animations that don't exist: no controller (the setup pose); Auto Animate off: none either.
        let (_, c) = setup(&riv, &Spec { animations: "Nope", ..spec("contain") }).unwrap();
        assert!(c.is_empty());
        let (_, c) = setup(&riv, &Spec { animations: "idle", autoplay: false, ..spec("contain") }).unwrap();
        assert!(c.is_empty());
    }

    /// On the canvas: nothing until the file is read, then one texture over the box (at the zoom's pixels).
    #[test]
    fn rive_paints_a_texture_once_the_file_is_read() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/rive/rocket.riv").to_string_lossy().into_owned();
        let ctx = egui::Context::default();
        let mut shapes = vec![];
        for loaded in [false, true] {
            if loaded {
                crate::rive_file::load_now(&path);
            } else {
                crate::rive_file::preset(&path, crate::rive_file::State::Loading);
            }
            let out = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(150.0, 130.0) * 2.0);
                    paint(ui.painter(), rect, 2.0, &path, &spec("cover"), None);
                });
            });
            shapes.push(out.shapes.iter().filter(|s| matches!(&s.shape, egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default())).count());
        }
        assert_eq!(shapes, vec![0, 1]);
    }

    fn compare(riv: &Riv, spec: &Spec, frames: &[f64], reference: &image::RgbaImage) -> (Vec<u8>, f64, f64) {
        let (w, h) = (reference.width() as usize, reference.height() as usize);
        // `!`: the artboard as is, without controllers (a Rive widget in the bench).
        let (ours, _) = if spec.animations == "!" {
            let name = spec.artboard.trim();
            let board = if name.is_empty() { riv.boards.first() } else { riv.boards.iter().find(|b| b.name == name) }.unwrap();
            raster_board(riv, None, board, &[], spec.fit, frames, (w as f64, h as f64), 1.0, (0.0, 0.0), (w, h)).unwrap()
        } else {
            raster_frames(riv, spec, frames, (w as f64, h as f64), 1.0, (0.0, 0.0), (w, h)).unwrap()
        };
        let mut diff = 0u64;
        let mut off = 0usize;
        for (a, b) in ours.chunks(4).zip(reference.as_raw().chunks(4)) {
            let d: Vec<u8> = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).collect();
            diff += d.iter().map(|v| *v as u64).sum::<u64>();
            if d.iter().any(|v| *v > 16) {
                if off < 3 && std::env::var_os("RIVE_DEBUG").is_some() {
                    let i = (a.as_ptr() as usize - ours.as_ptr() as usize) / 4;
                    eprintln!("  off at ({}, {}): ours {:?} ref {:?}", i % w, i / w, a, b);
                }
                off += 1;
            }
        }
        (ours, diff as f64 / (w * h * 4) as f64, off as f64 / (w * h) as f64)
    }

    /// The images the Dart runtime drew of rocket.riv (`flutter test` with rive 0.13.20: `RiveAnimation.direct` in a
    /// Container, the first frame, `RenderRepaintBoundary.toImage`; premultiplied RGBA kept as is in the PNG).
    #[test]
    fn rive_rocket_matches_the_dart_runtime() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/rive");
        let riv = file("rocket.riv");
        for (name, fit) in [("rocket_contain.png", "contain"), ("rocket_cover_wide.png", "cover")] {
            let reference = image::open(dir.join(name)).unwrap().to_rgba8();
            let (_, mean, off) = compare(&riv, &spec(fit), &frames(None), &reference);
            // Anti-aliased edges differ a little (Skia here, the engine of flutter_tester there).
            assert!(mean < 0.5 && off < 0.01, "{name}: mean channel difference {mean:.3}, {:.2} % of pixels off by more than 16", off * 100.0);
        }
    }

    /// The frames the bench pumped: the first, then `step` ms frames until `total` seconds.
    fn bench_frames(total: Option<f64>, step: f64) -> Vec<f64> {
        let mut frames = vec![0.0];
        if let Some(total) = total {
            let mut done = 0.0;
            while total - done > 1e-9 {
                let d = step.min(total - done);
                frames.push(d);
                done += d;
            }
        }
        frames
    }

    /// Every part of the port against the images the Dart runtime drew of golden/rive's files (`flutter test` with rive
    /// 0.13.20, frames of 16 ms): IK and the other constraints (skins_demo), follow path, a nested artboard with its
    /// state machine and nested inputs, a skinned image mesh, layouts (Yoga) with a layout animation, text with a
    /// modifier group.
    #[test]
    fn rive_features_match_the_dart_runtime() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/rive");
        let cases: [(&str, &str, &str, Option<f64>, &str); 7] = [
            ("ik.riv", "Run", "contain", Some(0.32), "ik_run"),
            ("follow_path.riv", "", "contain", Some(0.4), "follow_path"),
            ("nested.riv", "", "contain", Some(0.5), "nested"),
            ("mesh.riv", "A", "contain", Some(0.5), "mesh"),
            ("layout.riv", "", "contain", None, "layout"),
            ("layout.riv", "", "contain", Some(0.15), "layout_anim"),
            ("text.riv", "", "contain", None, "text"),
        ];
        for (file, animations, fit, total, name) in cases {
            let riv = file_at(&dir.join(file));
            let reference = image::open(dir.join(format!("{name}.png"))).unwrap().to_rgba8();
            let spec = Spec { artboard: "", animations, once: false, autoplay: true, fit };
            let (_, mean, off) = compare(&riv, &spec, &bench_frames(total, 0.016), &reference);
            assert!(mean < 0.1 && off < 0.001, "{name}: mean channel difference {mean:.3}, {:.2} % of pixels off by more than 16", off * 100.0);
        }
    }

    /// The canvas keeps the play state of nested artboards and layouts between frames: a later time continues from it
    /// and draws what playing from the start draws.
    #[test]
    fn rive_play_state_continues_between_frames() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/rive/nested.riv");
        let riv = Arc::new(file_at(&path));
        let spec = Spec { artboard: "", animations: "", once: false, autoplay: true, fit: "contain" };
        let draw = |elapsed: f64, shared: bool| {
            if shared {
                raster_shared(&riv, &spec, Some(elapsed), (100.0, 100.0), 1.0, (0.0, 0.0), (100, 100)).unwrap().0
            } else {
                raster(&riv, &spec, Some(elapsed), (100.0, 100.0), 1.0, (0.0, 0.0), (100, 100)).unwrap().0
            }
        };
        for t in [0.2, 0.45, 0.9, 1.3] {
            assert!(draw(t, true) == draw(t, false), "at {t} s");
        }
    }

    /// Measures the gap with references drawn by the Dart runtime: `RIVE_DART_REFERENCES` is a directory with a
    /// `cases.txt` (lines `file|artboard|animations or -|once or loop|autoplay|fit|width|height|name`, then optionally
    /// `|seconds` played after the first frame) and the reference `<name>.png` of each; writes ours to
    /// `<dir>/ours/<name>.png`.
    #[test]
    #[ignore]
    fn rive_measure_against_dart_references() {
        let Some(dir) = std::env::var_os("RIVE_DART_REFERENCES").map(std::path::PathBuf::from) else { return };
        std::fs::create_dir_all(dir.join("ours")).unwrap();
        for line in std::fs::read_to_string(dir.join("cases.txt")).unwrap().lines().filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = line.split('|').collect();
            let Ok(reference) = image::open(dir.join(format!("{}.png", f[8]))) else {
                println!("{:<24} no reference (the Dart runtime drew nothing)", f[8]);
                continue;
            };
            let reference = reference.to_rgba8();
            let riv = match crate::rive_file::objects(&std::fs::read(f[0]).unwrap()) {
                Ok(o) => import(o),
                Err(e) => {
                    println!("{:<24} not read: {e}", f[8]);
                    continue;
                }
            };
            let animations = if f[2] == "-" { "" } else { f[2] };
            let spec = Spec { artboard: f[1], animations, once: f[3] == "once", autoplay: f[4] == "true", fit: f[5] };
            if spec.animations != "!" && setup(&riv, &spec).is_none() {
                println!("{:<24} nothing drawn here, the Dart runtime drew", f[8]);
                continue;
            }
            // `|shown|total|step`: the bench pumped frames of `step` ms until `total` seconds after the first.
            let total = f.get(10).and_then(|t| t.parse::<f64>().ok());
            let step = f.get(11).and_then(|t| t.parse::<f64>().ok()).unwrap_or(16.0) / 1000.0;
            let frames = bench_frames(total, step);
            let started = std::time::Instant::now();
            let (ours, mean, off) = compare(&riv, &spec, &frames, &reference);
            if std::env::var_os("RIVE_TIMING").is_some() {
                println!("{:<24} {} frames, {:.1} ms", f[8], frames.len(), started.elapsed().as_secs_f64() * 1000.0);
            }
            // Side by side on grey: the reference, ours, their difference × 4.
            let (w, h) = (reference.width(), reference.height());
            let mut sbs = image::RgbaImage::new(w * 3, h);
            for (x, y, px) in reference.enumerate_pixels() {
                let i = ((y * w + x) * 4) as usize;
                let o = &ours[i..i + 4];
                let over = |c: &[u8]| -> [u8; 4] { let a = c[3] as u32; [0, 1, 2].map(|k| (c[k] as u32 + 200 * (255 - a) / 255).min(255) as u8).iter().chain([255u8].iter()).copied().collect::<Vec<u8>>().try_into().unwrap() };
                sbs.put_pixel(x, y, image::Rgba(over(&px.0)));
                sbs.put_pixel(x + w, y, image::Rgba(over(o)));
                let d = [0, 1, 2].map(|k| (px.0[k].abs_diff(o[k]).max(px.0[3].abs_diff(o[3])) as u32 * 4).min(255) as u8);
                sbs.put_pixel(x + 2 * w, y, image::Rgba([d[0], d[1], d[2], 255]));
            }
            sbs.save(dir.join("ours").join(format!("sbs_{}.png", f[8]))).unwrap();
            image::RgbaImage::from_raw(reference.width(), reference.height(), ours).unwrap().save(dir.join("ours").join(format!("{}.png", f[8]))).unwrap();
            println!("{:<24} mean {:>6.3}  off {:>6.2} %", f[8], mean, off * 100.0);
        }
    }
}
