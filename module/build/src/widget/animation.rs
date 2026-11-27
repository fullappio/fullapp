use crate::export::codegen::{Gen, dart_str};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, r};
use serde_json::{Value, json};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, spec_prop, spec_size_prop, spec_value};

pub static LOTTIE: WidgetSpec = WidgetSpec {
    kind: Kind::LottieAnimation,
    label: "LottieAnimation",
    new: new_lottie_animation_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(lottie_code(g, n)),
    rows: LOTTIE_ROWS,
    title: Some("Lottie Animation"),
    packages: &["lottie"],
    stored: &["label"],
    description: "A Lottie animation (lottie's Lottie.network or Lottie.asset) from a .json file: played on start or not, looped or once, at a frame rate, its size and box fit.",
    props: &LOTTIE_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e925}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Auto Animate"],
    plain_half: &["frame_rate"],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_lottie_animation_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    *p.color_mut() = ColorRef::theme("Primary");
}

pub static RIVE: WidgetSpec = WidgetSpec {
    kind: Kind::RiveAnimation,
    label: "RiveAnimation",
    new: new_rive_animation_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(rive_code(g, n)),
    rows: RIVE_ROWS,
    title: Some("Rive Animation"),
    packages: &["rive"],
    stored: &["label"],
    description: "A Rive animation (rive's RiveAnimation.network or RiveAnimation.asset, in a Container of its size) from a .riv file: an artboard and the animations played, its box fit.",
    props: &RIVE_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e936}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Auto Animate"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_rive_animation_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 150.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 130.0;
    *p.color_mut() = ColorRef::theme("Tertiary");
}

const SOURCES: &[(&str, &str)] = &[("Network", "network"), ("Asset", "asset"), ("Uploaded file", "uploadedFile")];

pub(crate) const SOURCE3: &[&str] = &["Network", "Asset", "Uploaded file"];

const FITS: &[(&str, &str)] = &[("Fill", "fill"), ("Contain", "contain"), ("Cover", "cover"), ("Fit Width", "fitWidth"), ("Fit Height", "fitHeight"), ("None", "none"),
    ("Scale Down", "scaleDown")];

const FIT_NAMES: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];

const RIVE_TYPES: &[(&str, &str)] = &[("Once", "once"), ("Continuous", "loop")];

pub(crate) static LOTTIE_ROWS: &[R] = &[
    r("Animation Source", "source", F::Choice(SOURCE3, "Network")),
    r("Path", "path", F::Path("https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json")),
    r("Auto Animate", "auto", F::Check(true)),
    r("Animation Type", "type", F::Choice(&["Once", "Loop", "Boomerang"], "Loop")),
    r("Frame Rate", "frame_rate", F::Opt),
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(200.0)),
    r("Box Fit", "fit", F::Fit("Contain")),
];

pub(crate) static RIVE_ROWS: &[R] = &[
    r("Animation Source", "source", F::Choice(SOURCE3, "Network")),
    r("Path", "path", F::Path("https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv")),
    r("Artboard", "artboard", F::RiveArtboard("New Artboard")),
    r("Animations", "animations", F::RiveAnimations("Main Loop")),
    r("Animation Type", "type", F::Choice(&["Once", "Continuous"], "Once")),
    r("Auto Animate", "auto", F::Check(true)),
    h("Width", "w", F::Num(150.0)), h("Height", "h", F::Num(130.0)),
    r("Box Fit", "fit", F::Fit("Cover")),
];

const SOURCE_PROP: PropSpec = spec_prop!("source", "Animation Source", PropType::Choice(&["network", "asset", "uploadedFile"]), SpecValue::Choice(SOURCES), "source", None,
    "network (a web address), asset (a file of the app's assets) or uploadedFile (a file uploaded to the project, exported as an asset); null: network");

static LOTTIE_PROPS: [PropSpec; 8] = [
    SOURCE_PROP,
    spec_prop!("path", "Path", PropType::Text, SpecValue::Text, "path", Some("path"),
        "the .json file's address or asset path; null: the stored label of an old project when there is one, else a sample animation"),
    spec_prop!("animate", "Auto Animate", PropType::Bool, SpecValue::Bool, "auto", Some("auto"), "plays on start; null: true"),
    PropSpec { name: "repeat", label: "Animation Type", ty: PropType::Bool, optional: true, help: "loops (Animation Type Loop); false: once; null: true", binding: None,
        fields: &["spec.type"], get: repeat_value, set: set_repeat, ff: None, dart: None },
    spec_prop!("frameRate", "Frame Rate", PropType::Number, SpecValue::Number, "frame_rate", None, "FrameRate's frames per second; null or \"\": the file's"),
    spec_size_prop!("animationWidth", "Width", "w", "Lottie's width: a number, \"<n>%\" of the screen width, or \"inf\"; null: 200"),
    spec_size_prop!("animationHeight", "Height", "h", "Lottie's height: a number, \"<n>%\" of the screen height, or \"inf\"; null: 200"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "BoxFit; null: contain"),
];

static RIVE_PROPS: [PropSpec; 10] = [
    SOURCE_PROP,
    spec_prop!("path", "Path", PropType::Text, SpecValue::Text, "path", Some("path"),
        "the .riv file's address or asset path; null: the stored label of an old project when there is one, else a sample animation"),
    spec_prop!("artboard", "Artboard", PropType::Text, SpecValue::Text, "artboard", None, "the artboard's name (trimmed; empty: the file's first); null: New Artboard"),
    PropSpec { name: "animations", label: "Animations", ty: PropType::Object, optional: true, help: "the names of the animations played, a list of texts; null: [\"Main Loop\"]",
        binding: None, fields: &["spec.animations"], get: animations_value, set: set_animations, ff: None, dart: None },
    spec_prop!("animationType", "Animation Type", PropType::Choice(&["once", "loop"]), SpecValue::Choice(RIVE_TYPES), "type", None,
        "once (OneShotAnimation) or loop (SimpleAnimation); null: once"),
    spec_prop!("animate", "Auto Animate", PropType::Bool, SpecValue::Bool, "auto", Some("auto"), "plays on start (the controllers' autoplay); null: true"),
    spec_prop!("previewAnimations", "Preview Animations", PropType::Bool, SpecValue::Bool, "preview", None, "the canvas plays the animations; null: false; not exported"),
    spec_size_prop!("animationWidth", "Width", "w", "the Container's width: a number, \"<n>%\" of the screen width, or \"inf\"; null: 150"),
    spec_size_prop!("animationHeight", "Height", "h", "the Container's height: a number, \"<n>%\" of the screen height, or \"inf\"; null: 130"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "BoxFit; null: cover"),
];

fn repeat_value(p: &WidgetProps) -> Value {
    match p.spec.get("type").map(String::as_str) {
        None => Value::Null,
        Some("Loop") => json!(true),
        Some("Once") => json!(false),
        Some("Boomerang") => json!("Boomerang"),
        Some(other) => json!(other),
    }
}

fn set_repeat(p: &mut WidgetProps, v: Value) -> Result<(), String> {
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

fn animations_value(p: &WidgetProps) -> Value {
    let Some(s) = p.spec.get("animations") else { return Value::Null };
    let names: Vec<&str> = s.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
    if names.join(", ") == *s { json!(names) } else { spec_value(p, "animations", SpecValue::Text) }
}

fn set_animations(p: &mut WidgetProps, v: Value) -> Result<(), String> {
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

pub(crate) fn path(p: &WidgetProps, kind: Kind) -> String {
    if !p.spec.contains_key("path") && !p.label().is_empty() { p.label().clone() } else { crate::editor::property::widget_specs::text(p, kind, "path") }
}

fn path_code(g: &Gen, p: &WidgetProps, kind: Kind) -> String {
    crate::core::bindings::dart_value(g.project, p, "path").unwrap_or_else(|| match asset_path(p, kind) {
        Some(file) => dart_str(&crate::render::media::export_path(&file)),
        None => dart_str(&path(p, kind)),
    })
}

pub(crate) fn asset_path(p: &WidgetProps, kind: Kind) -> Option<String> {
    let file = path(p, kind).trim().to_string();
    (constructor(p, kind) == "asset" && !file.is_empty() && !crate::render::media::is_remote(&file) && !file.starts_with("assets/")).then_some(file)
}

fn constructor(p: &WidgetProps, kind: Kind) -> &'static str {
    if matches!(crate::editor::property::widget_specs::text(p, kind, "source").as_str(), "Asset" | "Uploaded file") { "asset" } else { "network" }
}

pub(crate) fn lottie_code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let mut c = Call::new(&format!("Lottie.{}", constructor(p, k)))
        .one_line()
        .inline(path_code(g, p, k));
    for (key, name) in [("w", "width"), ("h", "height")] {
        if let Some(v) = ws::bound_dim(g.project, p, k, key) { c = c.arg(name, v); }
    }
    let mut c = c
        .arg("fit", format!("BoxFit.{}", crate::export::codegen::fit_dart(&ws::text(p, k, "fit"))))
        .arg("animate", g.spec_on(p, k, "auto"));
    match ws::text(p, k, "type").as_str() {
        "Loop" => {}
        "Boomerang" => c = c.arg("reverse", "true"),
        _ => c = c.arg("repeat", "false"),
    }
    if let Some(f) = ws::opt(p, k, "frame_rate") {
        c = c.arg("frameRate", format!("FrameRate({f:.1})"));
    }
    if !crate::action::lottie_is_controlled(g.project, n.id) {
        return c;
    }
    let c = c.arg("controller", "animation").arg("onLoaded", "onLoaded");
    Call::new(g.names.lottie_animation)
        .one_line()
        .arg("controller", format!("_lottieControllers['{}'] ??= {lottie_controller}()", n.id, lottie_controller = g.names.lottie_controller))
        .arg("animate", g.spec_on(p, k, "auto"))
        .arg("repeat", matches!(ws::text(p, k, "type").as_str(), "Loop" | "Boomerang").to_string())
        .arg("builder", format!("(animation, onLoaded) => {}", c.flat()))
}

pub(crate) fn rive_code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let animations: Vec<String> = ws::text(p, k, "animations").split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| dart_str(s)).collect();
    let artboard = ws::text(p, k, "artboard");
    let mut rive = Call::new(&format!("RiveAnimation.{}", constructor(p, k))).inline(path_code(g, p, k));
    if !artboard.trim().is_empty() {
        rive = rive.arg("artboard", dart_str(artboard.trim()));
    }
    rive = rive.arg("fit", format!("BoxFit.{}", crate::export::codegen::fit_dart(&ws::text(p, k, "fit"))));
    if !animations.is_empty() {
        let controller = if matches!(ws::text(p, k, "type").as_str(), "Loop" | "Continuous") { "SimpleAnimation" } else { "OneShotAnimation" };
        let autoplay = g.spec_on(p, k, "auto");
        let controllers: Vec<String> = animations.iter().map(|a| format!("{controller}({a}, autoplay: {autoplay})")).collect();
        rive = rive.arg("controllers", format!("_riveControllers['{}'] ??= [{}]", n.id, controllers.join(", ")));
    }
    let mut c = Call::new("Container").one_line();
    for (key, name) in [("w", "width"), ("h", "height")] {
        if let Some(v) = ws::bound_dim(g.project, p, k, key) { c = c.arg(name, v); }
    }
    c.arg_call("child", rive)
}

pub(crate) struct LottieBox {
    pub(crate) w: Option<f64>,
    pub(crate) h: Option<f64>,
}

pub(crate) fn lottie_error(p: &WidgetProps, kind: Kind, path: &str) -> String {
    if path.starts_with("http") {
        format!("ClientException: Request to {path} failed with status 404: Not Found., uri={path}")
    } else if constructor(p, kind) == "network" {
        let uri = if path.starts_with('/') { format!("file://{path}") } else { format!("file:///{path}") };
        format!("Invalid argument(s): No host specified in URI {uri}")
    } else {
        format!("Unable to load asset: \"{path}\".\nThe asset does not exist or has empty data.")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_lottie_error_is_the_apps() {
        let mut n = crate::core::model::Node::new(crate::core::model::Kind::LottieAnimation);
        let path = "projects/p/assets/k/process.json";
        assert_eq!(super::lottie_error(&n.props, n.kind, path), format!("Invalid argument(s): No host specified in URI file:///{path}"));
        n.props.spec.insert("source".into(), "Asset".into());
        assert!(super::lottie_error(&n.props, n.kind, "assets/a.json").starts_with("Unable to load asset: \"assets/a.json\".\n"));
        assert!(super::lottie_error(&n.props, n.kind, "https://x.test/a.json").starts_with("ClientException: Request to https://x.test/a.json failed"));
    }

    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::LottieAnimation).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::LOTTIE.props.len());
        assert_eq!(props["fit"]["choices"].as_array().unwrap().len(), 7);
        assert_eq!((&props["animate"]["default"], &props["animate"]["bindable"]), (&Value::Null, &json!("auto")));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::RiveAnimation).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::RIVE.props.len());
        assert_eq!((&props["animations"]["type"], &props["animationType"]["choices"]), (&json!("object"), &json!(["once", "loop"])));
    }

    #[test]
    fn set_props_takes_flutter_names_on_a_lottie() {
        let mut p = Project::blank("Lottie");
        let lottie = Node::new(Kind::LottieAnimation);
        let id = lottie.id;
        p.pages[0].root.children.push(lottie);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "source": "asset", "path": "assets/hi.json", "animate": false, "repeat": false, "frameRate": 30, "animationWidth": 120,
            "animationHeight": "25%", "fit": "scaleDown" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Lottie.asset('assets/hi.json', width: 120.0, height: MediaQuery.sizeOf(context).height * 0.25, fit: BoxFit.scaleDown, animate: false, \
            repeat: false, frameRate: FrameRate(30.0)),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("type").map(String::as_str), stored.spec.get("fit").map(String::as_str)), (Some("Once"), Some("Scale Down")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["repeat"], &view["props"]["animationHeight"], &view["props"]["source"]), (&json!(false), &json!("25%"), &json!("asset")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "source": null, "path": null, "animate": null, "repeat": true, "frameRate": null, "animationWidth": null, "animationHeight": null, "fit": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', \
            width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),"));
        let e = set(&mut p, json!({ "repeat": 2 })).unwrap_err();
        assert!(e.contains("\"repeat\" can't be 2"), "{e}");
    }

    #[test]
    fn set_props_takes_flutter_names_on_a_rive() {
        let mut p = Project::blank("Rive");
        let rive = Node::new(Kind::RiveAnimation);
        let id = rive.id;
        p.pages[0].root.children.push(rive);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "source": "asset", "path": "assets/hero.riv", "artboard": "Hero", "animations": ["Intro", "Idle"], "animationType": "loop",
            "animationWidth": "inf", "animationHeight": 90, "fit": "fitWidth", "previewAnimations": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("Container(width: double.infinity, height: 90.0, child: RiveAnimation.asset('assets/hero.riv', artboard: 'Hero', fit: BoxFit.fitWidth, \
            controllers: _riveControllers['{id}'] ??= [SimpleAnimation('Intro', autoplay: true), SimpleAnimation('Idle', autoplay: true)])),")), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("animations").map(String::as_str), stored.spec.get("type").map(String::as_str)), (Some("Intro, Idle"), Some("Continuous")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["animations"], &view["props"]["animationWidth"], &view["props"]["previewAnimations"]), (&json!(["Intro", "Idle"]), &json!("inf"), &json!(true)));
        set(&mut p, json!({ "source": null, "path": null, "artboard": "", "animations": [], "animationWidth": null, "animationHeight": null, "fit": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("Container(width: 150.0, height: 130.0, child: RiveAnimation.network(\
            'https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', fit: BoxFit.cover)),"));
        let e = set(&mut p, json!({ "animations": [1] })).unwrap_err();
        assert!(e.contains("\"animations\" can't be"), "{e}");
    }

    #[test]
    fn path_and_size_from_variables_are_exported() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("flag", crate::core::model::VarType::Boolean, "true"), ("name", crate::core::model::VarType::String, "Ada"),
            ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut lottie = Node::new(Kind::LottieAnimation);
        bind(&mut lottie, "path", "name", "String");
        bind(&mut lottie, "w", "value", "Double");
        lottie.props.spec.insert("h".into(), "".into());
        let mut rive = Node::new(Kind::RiveAnimation);
        bind(&mut rive, "path", "name", "String");
        bind(&mut rive, "h", "value", "Double");
        rive.props.spec.insert("w".into(), " ".into());
        p.pages[0].root.children = vec![lottie, rive];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Lottie.network(name, width: (value).toDouble(), fit: BoxFit.contain,"), "{code}");
        assert!(code.contains("Container(height: (value).toDouble(), child: RiveAnimation.network(name,"), "{code}");
    }

    #[test]
    fn a_rive_plays_its_animations_as_set_and_by_its_action() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("flag", crate::core::model::VarType::Boolean, "true"), ("name", crate::core::model::VarType::String, "Ada"),
            ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut once = Node::new(Kind::RiveAnimation);
        once.id = 7701;
        once.props.spec.insert("auto".into(), "false".into());
        let mut looping = Node::new(Kind::RiveAnimation);
        looping.id = 7702;
        looping.props.spec.insert("type".into(), "Continuous".into());
        looping.props.spec.insert("animations".into(), "Idle, Run".into());
        bind(&mut looping, "auto", "flag", "Boolean");
        let mut button = Node::new(Kind::Button);
        let action = |a: &str| { let mut c = crate::action::new_call(crate::action::def("rive_animation").unwrap()); c.params.insert("widget".into(), "7702".into()); c.params.insert("action".into(), a.into()); Action::Do(c) };
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action("Play"), action("Pause")] });
        p.pages[0].root.children = vec![once, looping, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("controllers: _riveControllers['7701'] ??= [OneShotAnimation('Main Loop', autoplay: false)])"), "{code}");
        assert!(code.contains("controllers: _riveControllers['7702'] ??= [SimpleAnimation('Idle', autoplay: flag), SimpleAnimation('Run', autoplay: flag)])"), "{code}");
        assert!(code.contains("final Map<String, List<RiveAnimationController>> _riveControllers = {};"), "{code}");
        assert!(code.contains("for (final controller in _riveControllers['7702'] ?? <RiveAnimationController>[]) { controller.isActive = true; }"), "{code}");
        assert!(code.contains("for (final controller in _riveControllers['7702'] ?? <RiveAnimationController>[]) { controller.isActive = false; }"), "{code}");
        assert!(!code.contains("needs its online service"), "{code}");
    }

    #[test]
    fn the_lottie_actions_drive_its_controller() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("flag", crate::core::model::VarType::Boolean, "true"), ("name", crate::core::model::VarType::String, "Ada"),
            ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut lottie = Node::new(Kind::LottieAnimation);
        lottie.id = 7711;
        let mut button = Node::new(Kind::Button);
        let action = |a: &str| { let mut c = crate::action::new_call(crate::action::def("lottie_animation").unwrap()); c.params.insert("widget".into(), "7711".into()); c.params.insert("action".into(), a.into()); Action::Do(c) };
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action("Play"), action("Pause"), action("Stop")] });
        p.pages[0].root.children = vec![lottie, Node::new(Kind::LottieAnimation), button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullLottieAnimation(controller: _lottieControllers['7711'] ??= FullLottieController(), animate: true, repeat: true, builder: (animation, onLoaded) => \
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true, controller: animation, onLoaded: onLoaded)),"), "{code}");
        assert!(code.contains("            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),"), "{code}");
        for method in ["play", "pause", "stop"] { assert!(code.contains(&format!("_lottieControllers['7711']?.{method}();")), "{code}"); }
        assert!(code.contains("final Map<String, FullLottieController> _lottieControllers = {};"), "{code}");
        assert!(crate::export::codegen::widgets_file(&p).text.contains("class FullLottieController {"));
    }
}
