//! LottieAnimation and RiveAnimation in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): an animation file
//! from the network or the app's assets, lottie's Lottie or rive's RiveAnimation (in a Container of its size). The
//! packages (lottie, rive, exported by flutter_flow_widgets.dart) stay in codegen::PACKAGES; the Lottie Animation and
//! Rive Animation actions are in actions.rs; a Rive file's artboards and animations are read by crate::rive_file, a
//! Lottie's frames for the canvas by crate::lottie. Their rows are spec rows (`LOTTIE_ROWS`, `RIVE_ROWS`); the stored
//! `label` (the path of old projects) stays a stored field, still read by the export while no Path is typed.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the ⚙ of Path, Width and Height are shown and saved, never exported; a
//! Rive's Animation Type and Auto Animate (and its ⚙) aren't exported; the Lottie and Rive actions are exported as
//! comments.

use super::panel::{spec_rows, Editor, Row};
use super::{from, spec_prop, spec_size_prop, spec_value, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Props};
use crate::widget_specs::{h, r, F, R, SOURCE};
use serde_json::{json, Value};

pub static LOTTIE: WidgetSpec = WidgetSpec {
    kind: Kind::LottieAnimation,
    description: "A Lottie animation (lottie's Lottie.network or Lottie.asset) from a .json file: played on start or not, looped or once, at a frame rate, its size and box fit.",
    props: &LOTTIE_PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

pub static RIVE: WidgetSpec = WidgetSpec {
    kind: Kind::RiveAnimation,
    description: "A Rive animation (rive's RiveAnimation.network or RiveAnimation.asset, in a Container of its size) from a .riv file: an artboard and the animations played, its box fit.",
    props: &RIVE_PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// Animation Source (label, the agent's name: Lottie.network / Lottie.asset).
const SOURCES: &[(&str, &str)] = &[("Network", "network"), ("Asset", "asset")];
/// Box Fit (label, BoxFit's name), in the panel's order (widget_specs::FIT_ICONS).
const FITS: &[(&str, &str)] = &[("Fill", "fill"), ("Contain", "contain"), ("Cover", "cover"), ("Fit Width", "fitWidth"), ("Fit Height", "fitHeight"), ("None", "none"),
    ("Scale Down", "scaleDown")];
const FIT_NAMES: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];
/// A Rive's Animation Type (label, the agent's name).
const RIVE_TYPES: &[(&str, &str)] = &[("Once", "once"), ("Loop", "loop")];

/// The Lottie's rows (right/strips/lottieanimation), drawn by right::spec_ui.
pub(crate) static LOTTIE_ROWS: &[R] = &[
    r("Animation Source", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json")),
    // right/lottieanimation: Auto Animate ticked for a new Lottie, as a checkbox under its label.
    r("Auto Animate", "auto", F::Check(true)),
    r("Animation Type", "type", F::Choice(&["Loop", "Once"], "Loop")),
    r("Frame Rate", "frame_rate", F::Opt),
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(200.0)),
    r("Box Fit", "fit", F::Fit("Contain")),
];

/// The Rive's rows (right/strips/riveanimation), drawn by right::spec_ui.
pub(crate) static RIVE_ROWS: &[R] = &[
    r("Animation Source", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv")),
    // right/strips/riveanimation: the artboards and animations read from the file, Main Loop ticked.
    r("Artboard", "artboard", F::RiveArtboard("New Artboard")),
    r("Animations", "animations", F::RiveAnimations("Main Loop")),
    r("Animation Type", "type", F::Choice(&["Once", "Loop"], "Once")),
    r("Auto Animate", "auto", F::Check(true)),
    h("Width", "w", F::Num(150.0)), h("Height", "h", F::Num(130.0)),
    // round19/code/RiveAnimation.dart: fit cover.
    r("Box Fit", "fit", F::Fit("Cover")),
];

const SOURCE_PROP: PropSpec = spec_prop!("source", "Animation Source", PropType::Choice(&["network", "asset"]), SpecValue::Choice(SOURCES), "source", None,
    "network (a web address) or asset (a file of the app's assets); null: network");

static LOTTIE_PROPS: [PropSpec; 8] = [
    SOURCE_PROP,
    spec_prop!("path", "Path", PropType::Text, SpecValue::Text, "path", Some("path"),
        "the .json file's address or asset path; null: the stored label of an old project when there is one, else a sample animation; its ⚙ isn't exported"),
    spec_prop!("animate", "Auto Animate", PropType::Bool, SpecValue::Bool, "auto", Some("auto"), "plays on start; null: true"),
    PropSpec { name: "repeat", label: "Animation Type", ty: PropType::Bool, optional: true, help: "loops (Animation Type Loop); false: once; null: true", binding: None,
        fields: &["spec.type"], get: repeat_value, set: set_repeat },
    spec_prop!("frameRate", "Frame Rate", PropType::Number, SpecValue::Number, "frame_rate", None, "FrameRate's frames per second; null or \"\": the file's"),
    // Not `width` / `height`: the stored ones are the widget's own (not exported).
    spec_size_prop!("animationWidth", "Width", "w", "Lottie's width: a number, \"<n>%\" of the screen width, or \"inf\"; null: 200; its ⚙ isn't exported"),
    spec_size_prop!("animationHeight", "Height", "h", "Lottie's height: a number, \"<n>%\" of the screen height, or \"inf\"; null: 200; its ⚙ isn't exported"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "BoxFit; null: contain"),
];

static RIVE_PROPS: [PropSpec; 10] = [
    SOURCE_PROP,
    spec_prop!("path", "Path", PropType::Text, SpecValue::Text, "path", Some("path"),
        "the .riv file's address or asset path; null: the stored label of an old project when there is one, else a sample animation; its ⚙ isn't exported"),
    spec_prop!("artboard", "Artboard", PropType::Text, SpecValue::Text, "artboard", None, "the artboard's name (trimmed; empty: the file's first); null: New Artboard"),
    PropSpec { name: "animations", label: "Animations", ty: PropType::Object, optional: true, help: "the names of the animations played, a list of texts; null: [\"Main Loop\"]",
        binding: None, fields: &["spec.animations"], get: animations_value, set: set_animations },
    spec_prop!("animationType", "Animation Type", PropType::Choice(&["once", "loop"]), SpecValue::Choice(RIVE_TYPES), "type", None, "once or loop; null: once; not exported"),
    spec_prop!("animate", "Auto Animate", PropType::Bool, SpecValue::Bool, "auto", Some("auto"), "plays on start; null: true; not exported (nor its ⚙)"),
    spec_prop!("previewAnimations", "Preview Animations", PropType::Bool, SpecValue::Bool, "preview", None, "the canvas plays the animations; null: false; not exported"),
    // Not `width` / `height`: the stored ones are the widget's own (not exported).
    spec_size_prop!("animationWidth", "Width", "w", "the Container's width: a number, \"<n>%\" of the screen width, or \"inf\"; null: 150; its ⚙ isn't exported"),
    spec_size_prop!("animationHeight", "Height", "h", "the Container's height: a number, \"<n>%\" of the screen height, or \"inf\"; null: 130; its ⚙ isn't exported"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "BoxFit; null: cover"),
];

/// The Lottie Animation and Rive Animation sections: their rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// A Lottie's Animation Type as the agent reads it: true for Loop, false for Once, null while unset, else the text.
fn repeat_value(p: &Props) -> Value {
    match p.spec.get("type").map(String::as_str) {
        None => Value::Null,
        Some("Loop") => json!(true),
        Some("Once") => json!(false),
        Some(other) => json!(other),
    }
}

fn set_repeat(p: &mut Props, v: Value) -> Result<(), String> {
    let text = match v {
        Value::Null => {
            p.spec.remove("type");
            return Ok(());
        }
        Value::Bool(true) => "Loop".to_string(),
        Value::Bool(false) => "Once".to_string(),
        Value::String(s) => s,
        v => return Err(format!("\"repeat\" can't be {v}")),
    };
    p.spec.insert("type".into(), text);
    Ok(())
}

/// A Rive's animations as the agent reads them: their names, or the text as stored when the list wouldn't give it
/// back ("A,B" without the space the panel writes), null while unset.
fn animations_value(p: &Props) -> Value {
    let Some(s) = p.spec.get("animations") else { return Value::Null };
    let names: Vec<&str> = s.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
    if names.join(", ") == *s { json!(names) } else { spec_value(p, "animations", SpecValue::Text) }
}

fn set_animations(p: &mut Props, v: Value) -> Result<(), String> {
    let text = match v {
        Value::Null => {
            p.spec.remove("animations");
            return Ok(());
        }
        Value::String(s) => s,
        v => from::<Vec<String>>("animations", v)?.join(", "),
    };
    p.spec.insert("animations".into(), text);
    Ok(())
}

/// The file's path: the Path row, or the stored label of an old project while no Path is typed.
fn path(p: &Props, kind: Kind) -> String {
    if !p.spec.contains_key("path") && !p.label.is_empty() { p.label.clone() } else { crate::widget_specs::text(p, kind, "path") }
}

/// `network` or `asset`, the constructor of the source.
fn constructor(p: &Props, kind: Kind) -> &'static str {
    if crate::widget_specs::text(p, kind, "source") == "Asset" { "asset" } else { "network" }
}

/// `Lottie.network('…', width: …, height: …, fit: …, animate: …)` on one line, then `repeat: false` when it plays once
/// (round19/code/LottieAnimation.dart: repeat left to the package while looping) and the frame rate when set.
pub fn lottie_code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let mut c = Call::new(&format!("Lottie.{}", constructor(p, k)))
        .one_line()
        .inline(dart_str(&path(p, k)))
        .arg("width", ws::dim(p, k, "w"))
        .arg("height", ws::dim(p, k, "h"))
        .arg("fit", format!("BoxFit.{}", crate::codegen::fit_dart(&ws::text(p, k, "fit"))))
        .arg("animate", g.spec_on(p, k, "auto"));
    if ws::text(p, k, "type") != "Loop" {
        c = c.arg("repeat", "false");
    }
    if let Some(f) = ws::opt(p, k, "frame_rate") {
        c = c.arg("frameRate", format!("FrameRate({f:.1})"));
    }
    c
}

/// `Container(width: …, height: …, child: RiveAnimation.network('…', artboard: …, fit: …, animations: […]))` on one
/// line (round19/code/RiveAnimation.dart), without the artboard or the animations when there are none.
pub fn rive_code(n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let animations: Vec<String> = ws::text(p, k, "animations").split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(dart_str).collect();
    let artboard = ws::text(p, k, "artboard");
    let mut rive = Call::new(&format!("RiveAnimation.{}", constructor(p, k))).inline(dart_str(&path(p, k)));
    if !artboard.trim().is_empty() {
        rive = rive.arg("artboard", dart_str(artboard.trim()));
    }
    rive = rive.arg("fit", format!("BoxFit.{}", crate::codegen::fit_dart(&ws::text(p, k, "fit"))));
    if !animations.is_empty() {
        rive = rive.arg("animations", format!("[{}]", animations.join(", ")));
    }
    Call::new("Container").one_line().arg("width", ws::dim(p, k, "w")).arg("height", ws::dim(p, k, "h")).arg_call("child", rive)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::LottieAnimation).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::LOTTIE.props.len());
        assert_eq!(props["fit"]["choices"].as_array().unwrap().len(), 7);
        assert_eq!((&props["animate"]["default"], &props["animate"]["bindable"]), (&Value::Null, &json!("auto")));
        let schema = crate::widgets::schema(Kind::RiveAnimation).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::RIVE.props.len());
        assert_eq!((&props["animations"]["type"], &props["animationType"]["choices"]), (&json!("object"), &json!(["once", "loop"])));
    }

    /// The agent's source, path, playing and size reach the Lottie; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names_on_a_lottie() {
        let mut p = Project::blank("Lottie");
        let lottie = Node::new(Kind::LottieAnimation);
        let id = lottie.id;
        p.pages[0].root.children.push(lottie);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "source": "asset", "path": "assets/hi.json", "animate": false, "repeat": false, "frameRate": 30, "animationWidth": 120,
            "animationHeight": "25%", "fit": "scaleDown" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Lottie.asset('assets/hi.json', width: 120.0, height: MediaQuery.sizeOf(context).height * 0.25, fit: BoxFit.scaleDown, animate: false, \
            repeat: false, frameRate: FrameRate(30.0)),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("type").map(String::as_str), stored.spec.get("fit").map(String::as_str)), (Some("Once"), Some("Scale Down")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["repeat"], &view["props"]["animationHeight"], &view["props"]["source"]), (&json!(false), &json!("25%"), &json!("asset")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "source": null, "path": null, "animate": null, "repeat": true, "frameRate": null, "animationWidth": null, "animationHeight": null, "fit": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', \
            width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),"));
        let e = set(&mut p, json!({ "repeat": 2 })).unwrap_err();
        assert!(e.contains("\"repeat\" can't be 2"), "{e}");
    }

    /// The agent's artboard, animations and fit reach the RiveAnimation; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names_on_a_rive() {
        let mut p = Project::blank("Rive");
        let rive = Node::new(Kind::RiveAnimation);
        let id = rive.id;
        p.pages[0].root.children.push(rive);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "source": "asset", "path": "assets/hero.riv", "artboard": "Hero", "animations": ["Intro", "Idle"], "animationType": "loop",
            "animationWidth": "inf", "animationHeight": 90, "fit": "fitWidth", "previewAnimations": true })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: double.infinity, height: 90.0, child: RiveAnimation.asset('assets/hero.riv', artboard: 'Hero', fit: BoxFit.fitWidth, \
            animations: ['Intro', 'Idle'])),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("animations").map(String::as_str), stored.spec.get("type").map(String::as_str)), (Some("Intro, Idle"), Some("Loop")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["animations"], &view["props"]["animationWidth"], &view["props"]["previewAnimations"]), (&json!(["Intro", "Idle"]), &json!("inf"), &json!(true)));
        set(&mut p, json!({ "source": null, "path": null, "artboard": "", "animations": [], "animationWidth": null, "animationHeight": null, "fit": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("Container(width: 150.0, height: 130.0, child: RiveAnimation.network(\
            'https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', fit: BoxFit.cover)),"));
        let e = set(&mut p, json!({ "animations": [1] })).unwrap_err();
        assert!(e.contains("\"animations\" can't be"), "{e}");
    }
}
