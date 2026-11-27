//! Timer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FlutterFlowTimer (the helper class always
//! written in widgets.dart), counting down or up from a time in ms, its text styled by the text block (the
//! props shared with Text, crate::widgets::text, and the editor right::text_block). The "Timer" actions that start or
//! stop it stay in actions.rs; its value in the Widget State, in variable_sources.rs.
//!
//! Kept as it was: the update interval is written as 16 ms at least. Text Align and Text Overflow Replacement are
//! FlutterFlowTimer's textAlign and overflow (they were shown, never exported).

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use egui::{vec2, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Timer,
    label: "Timer",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A countdown or a count up shown as text («timer»), started, paused, reset or stopped by the Timer actions, styled from a theme text style (Headline Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[super::panel::Section::Titled("Timer Text Style", "text style font", &[Row::Editor(Editor::Custom(text_style))])],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e988}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.value_mut() = 60.0;
    *p.style_mut() = "Headline Small".into();
    *p.color_mut() = ColorRef::theme("Primary Text");
}

static PROPS: [PropSpec; 18] = [
    // The stored `value` is in seconds; the panel and Flutter count in ms.
    PropSpec { name: "initialTime", label: "Countdown Time (ms)", ty: PropType::Number, optional: false, help: "the time it starts from, in ms (Start Time while counting up)", binding: None, fields: &["value"],
        get: |p| initial_time(p.value()), set: |p, v| { *p.value_mut() = seconds(from("initialTime", v)?); Ok(()) }, ff: None, dart: None },
    PropSpec { name: "countUp", label: "Type", ty: PropType::Bool, optional: false, help: "count up (Count Up) instead of down (Count Down)", binding: None, fields: &["form.count_up"],
        get: |p| json!(p.form().count_up), set: |p, v| { p.form_mut().count_up = from("countUp", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "format", label: "Format", ty: PropType::Text, optional: false, help: "how the time is shown: mm:ss, HH:mm:ss or ss, with .SS for hundredths (HH:mm:ss.SS, mm:ss.SS, ss.SS)", binding: None, fields: &["form.timer_format"],
        get: |p| json!(p.form().timer_format), set: |p, v| { p.form_mut().timer_format = from("format", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "updateInterval", label: "Update Page Interval (ms)", ty: PropType::Number, optional: false, help: "how often the text changes, in ms (16 at least)", binding: None, fields: &["form.update_interval_ms"],
        get: |p| json!(p.form().update_interval_ms), set: |p, v| { p.form_mut().update_interval_ms = from("updateInterval", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "a theme text style; empty for Headline Small", ..THEME_STYLE },
    COLOR,
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "«timer»'s textAlign", ..TEXT_ALIGN },
    PropSpec { help: "«timer»'s overflow", ..OVERFLOW },
    SHADOWS,
];

/// The stored seconds as ms: the panel's own product when it gives the seconds back, else the exact product.
fn initial_time(seconds: f32) -> Value {
    let ms = seconds * 1000.0;
    if ms / 1000.0 == seconds { json!(ms) } else { json!(seconds as f64 * 1000.0) }
}

/// The seconds `initial_time` read as `ms`, so that a time reads back exactly.
fn seconds(ms: f64) -> f32 {
    let candidates = [(ms as f32) / 1000.0, (ms / 1000.0) as f32];
    candidates.into_iter().find(|s| initial_time(*s).as_f64() == Some(ms)).unwrap_or(candidates[1])
}

/// The Timer section (right/timer): Type, Format, Countdown Time (ms), Update Page Interval (ms), then Timer Text Style.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// Format's list (label, the value FlutterFlowTimer takes).
pub const FORMATS: [(&str, &str); 6] = [("hh:mm:ss", "HH:mm:ss"), ("mm:ss", "mm:ss"), ("ss", "ss"), ("hh:mm:ss.ms", "HH:mm:ss.SS"), ("mm:ss.ms", "mm:ss.SS"), ("ss.ms", "ss.SS")];

/// Timer (55-timer/02…07): Type, Format, Countdown Time (ms) ⚙ and Update Page Interval (ms) ⚙ half wide, whole
/// numbers; at the original's measures (crate::widgets::fine).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW, UNDER, FIELD};
    use crate::model::VarType;
    use egui::{pos2, Id, Rect};
    fine::body(ui, |ui, lay| {
        let id = ctx.id;
        crate::text_panel::label(ui, lay.x, lay.y, "Type");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let up = ctx.props.form().count_up;
        if let Some(i) = fine::select(ui, r, Id::new(("timer-type", id)), if up { "Count Up" } else { "Count Down" }, &["Count Down", "Count Up"]) { ctx.props.form_mut().count_up = i == 1; }
        lay.next(ROW);
        crate::text_panel::label(ui, lay.x, lay.y, "Format");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        // 55-timer/07: the formats as the list writes them, kept as the export's (« hh:mm:ss.ms »: « HH:mm:ss.SS »).
        let format = ctx.props.form().timer_format.clone();
        let shown = FORMATS.iter().find(|(_, v)| *v == format).map_or(format.as_str(), |(l, _)| *l);
        let labels: Vec<&str> = FORMATS.iter().map(|(l, _)| *l).collect();
        if let Some(i) = fine::select(ui, r, Id::new(("timer-format", id)), shown, &labels) { ctx.props.form_mut().timer_format = FORMATS[i].1.into(); }
        lay.next(ROW);
        let name = if up { "Start Time (ms)" } else { "Countdown Time (ms)" };
        fine::label(ui, ctx, lay.x, lay.y, name, Some(("initial_time", VarType::Integer)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::text_panel::bound_chip(ui, r, (id, "initial_time"), ctx.bindings, "initial_time") {
            let ms = (ctx.props.value() * 1000.0).round() as i64;
            if let Some(v) = fine::number_field(ui, r, Id::new(("timer-ms", id)), &ms.to_string()) { *ctx.props.value_mut() = v.unwrap_or(0.0).max(0.0).round() / 1000.0; }
        }
        lay.next(ROW);
        fine::label(ui, ctx, lay.x, lay.y, "Update Page Interval (ms)", Some(("update_interval", VarType::Integer)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::text_panel::bound_chip(ui, r, (id, "update_interval"), ctx.bindings, "update_interval") {
            let ms = ctx.props.form().update_interval_ms.round() as i64;
            if let Some(v) = fine::number_field(ui, r, Id::new(("timer-interval", id)), &ms.to_string()) { ctx.props.form_mut().update_interval_ms = v.unwrap_or(0.0).max(0.0).round(); }
        }
        // Timer Text Style's title 52 under the field's text (55-timer/03).
        lay.next(ROW - 2.0);
    });
}

/// Timer Text Style (55-timer/03…05): the text block with Styling, Headline Small.
fn text_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: true, color: "Primary Text" }));
}

/// `FlutterFlowTimer(…)` on one line: the time in ms, the style, the direction, the format, the interval, the text's
/// alignment and overflow when set, and the controller of the Timer actions.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    // On Timer End (FlutterFlow's ON_TIMER_END): its flow when the countdown reaches zero, written after the values.
    let ends = n.flows.iter().any(|f| f.trigger == crate::model::Trigger::OnCompleted);
    let c = Call::new(g.names.timer);
    let mut c = (if ends { c } else { c.one_line() })
        .arg("initialTime", crate::bindings::dart_value(g.project, p, "initial_time").map(|v| format!("({v}).toInt()")).unwrap_or_else(|| ((p.value() * 1000.0).round() as i64).to_string()))
        .arg("style", g.text_style_code(p, if p.style().is_empty() { "Headline Small" } else { p.style() }))
        .arg("countUp", f.count_up.to_string())
        .arg("format", dart_str(&f.timer_format))
        .arg("updateInterval", crate::bindings::dart_value(g.project, p, "update_interval").map(|v| format!("({v}).toInt()")).unwrap_or_else(|| (f.update_interval_ms.max(16.0) as i64).to_string()))
        // The Timer actions' controller (actions::controller_fields).
        .arg("controller", format!("_timerControllers['{}'] ??= {timer_controller}()", n.id, timer_controller = g.names.timer_controller));
    for (name, value) in super::text::align_overflow(p) { c = c.arg(name, value); }
    if ends {
        let body = g.callback_body(n, &[crate::model::Trigger::OnCompleted], "");
        c = c.arg_callback("onEnded", "() async {".into(), body.lines().map(String::from).collect());
    }
    c
}

/// The text a FlutterFlowTimer shows (`_FlutterFlowTimerState._text`, widgets/support.rs): its initial time (or the time the
/// preview runs at), whole seconds, in its Format.
pub fn timer_text(seconds: f64, format: &str) -> String {
    let ms = (seconds.max(0.0) * 1000.0) as i64;
    let s = ms / 1000;
    let (base, hundredths) = match format.strip_suffix(".SS") { Some(b) => (b, Some((ms % 1000) / 10)), None => (format, None) };
    let text = match base {
        "HH:mm:ss" => format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60),
        "ss" => format!("{s}"),
        _ => format!("{:02}:{:02}", s / 60, s % 60),
    };
    match hundredths { Some(h) => format!("{text}.{h:02}"), None => text }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): FlutterFlowTimer's `GestureDetector ›
/// Text(_text(), style:, textAlign:, overflow:)` (widgets/support.rs), the style Headline Small unless set.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, reserved, tree::Paint};
    let mut p = n.props.clone();
    if p.style().is_empty() {
        *p.style_mut() = "Headline Small".into();
    }
    let seconds = cx.rt.vals.get(&n.id).and_then(|v| v.num).unwrap_or(p.value()) as f64;
    let text = reserved::text(cx, &p, timer_text(seconds, &p.form().timer_format));
    compose::proxy(&mut cx.tree, Paint::None, Some(text), "GestureDetector")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Timer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialTime"]["default"], json!(60000.0));
        assert_eq!((&props["countUp"]["default"], &props["format"]["default"], &props["updateInterval"]["default"]), (&json!(false), &json!("mm:ss"), &json!(1000.0)));
        assert_eq!(props["themeStyle"]["default"], json!("Headline Small"));
    }

    /// A time in ms reads back as the same stored seconds, whatever they are.
    #[test]
    fn the_initial_time_reads_back_exactly() {
        for seconds in [60.0f32, 90.5, 0.1, 1.2345, 33.333, 7.0e-4, 123456.79, 0.0] {
            let ms = super::initial_time(seconds);
            assert_eq!(super::seconds(ms.as_f64().unwrap()), seconds, "{seconds} {ms}");
        }
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Timer");
        let timer = Node::new(Kind::Timer);
        let id = timer.id;
        p.pages[0].root.children.push(timer);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "initialTime": 90500, "countUp": true, "format": "HH:mm:ss", "updateInterval": 250, "color": "Primary", "fontSize": 20 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullTimer(initialTime: 90500, style: context.appTextStyles.headlineSmall.override(color: context.appColors.primary, fontSize: 20.0), countUp: true, format: 'HH:mm:ss', updateInterval: 250, \
            controller: _timerControllers['{id}'] ??= FullTimerController()),\n")), "{code}");
        assert_eq!(p.pages[0].root.find(id).unwrap().props.value(), 90.5);
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["initialTime"], &view["props"]["countUp"], &view["props"]["format"]), (&json!(90500.0), &json!(true), &json!("HH:mm:ss")));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("value"), "{view}");
        let e = set(&mut p, json!({ "initialTime": "soon" })).unwrap_err();
        assert!(e.contains("\"initialTime\" can't be \"soon\""), "{e}");
    }

    /// Text Align and Text Overflow Replacement are FullTimer's; the Timer actions reach its controller.
    #[test]
    fn the_timer_takes_its_alignment_and_its_actions() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Timer");
        let mut timer = Node::new(Kind::Timer);
        timer.id = 7721;
        *timer.props.text_align_mut() = crate::model::TextAlignment::End;
        *timer.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Fade);
        let mut button = Node::new(Kind::Button);
        let action = |a: &str| { let mut c = crate::actions::new_call(crate::actions::def("timer").unwrap()); c.params.insert("widget".into(), "7721".into()); c.params.insert("action".into(), a.into()); Action::Do(c) };
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action("Start"), action("Pause"), action("Reset"), action("Stop")] });
        p.pages[0].root.children = vec![timer, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("updateInterval: 1000, controller: _timerControllers['7721'] ??= FullTimerController(), textAlign: TextAlign.end, overflow: TextOverflow.fade),"), "{code}");
        for method in ["start", "pause", "reset", "stop"] { assert!(code.contains(&format!("_timerControllers['7721']?.{method}();")), "{code}"); }
        assert!(code.contains("final Map<String, FullTimerController> _timerControllers = {};") && !code.contains("needs its online service"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullTimerController {") && widgets.contains("textAlign: widget.textAlign, overflow: widget.overflow"), "{widgets}");
    }

    /// T2 of the specialised widgets' fixes (batch 4): `FULLAPP_T2_OUT=<file.json> cargo test specialised_fixes_t2_project
    /// -- --ignored` writes a project with every export change (variables on the ⚙, the widget actions on their
    /// controllers, the helpers' new settings), to export and analyze with Flutter.
    #[test]
    #[ignore = "writes a project for flutter analyze (FULLAPP_T2_OUT)"]
    fn specialised_fixes_t2_project() {
        use crate::model::{Action, ActionFlow, Component, SizeMode, Trigger, VarType, Variable};
        let out = std::env::var("FULLAPP_T2_OUT").expect("FULLAPP_T2_OUT=<file.json>");
        let mut p = Project::blank("Specialised Fixes");
        for (name, ty, value) in [("value", VarType::Double, "4"), ("count", VarType::Integer, "3"), ("flag", VarType::Boolean, "true"), ("name", VarType::String, "https://example.com/a.json"),
            ("tint", VarType::Color, "#FF5722"), ("photo", VarType::ImagePath, "https://example.com/v.png")] {
            p.app_state.push(Variable::new(name, ty, value));
        }
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        fn spec(n: &mut Node, pairs: &[(&str, &str)]) { for (k, v) in pairs { n.props.spec.insert(k.to_string(), v.to_string()); } }
        let text = |t: &str| { let mut n = Node::new(Kind::Text); *n.props.text_mut() = t.into(); n };
        let with = |kind: Kind, id: u64, f: &dyn Fn(&mut Node)| { let mut n = Node::new(kind); n.id = id; f(&mut n); n };
        let action = |kind: &str, widget: u64, a: &str| {
            let mut c = crate::actions::new_call(crate::actions::def(kind).unwrap());
            c.params.insert("widget".into(), widget.to_string());
            if !a.is_empty() { c.params.insert("action".into(), a.into()); }
            Action::Do(c)
        };
        let mut kids = vec![
            with(Kind::Tooltip, 8001, &|n| { bind(n, "wait", "value", "Double"); bind(n, "show", "count", "Integer"); *n.props.text_align_mut() = crate::model::TextAlignment::Center; n.children.push(text("Hover")); }),
            with(Kind::Transform, 8002, &|n| { bind(n, "rotate", "value", "Double"); n.children.push(text("Rotated")); }),
            with(Kind::Transform, 8003, &|n| { spec(n, &[("type", "Scale"), ("animate", "true")]); bind(n, "scale", "value", "Double"); n.children.push(text("Scaled")); }),
            with(Kind::MouseRegion, 8004, &|n| { bind(n, "opaque", "flag", "Boolean"); n.children.push(text("Mouse")); }),
            with(Kind::Draggable, 8005, &|n| { spec(n, &[("type", "Integer"), ("child_when_dragging", "true")]); bind(n, "value", "count", "Integer"); n.children.push(text("Drag")); n.children.push(text("Ghost")); }),
            with(Kind::Draggable, 8006, &|n| { bind(n, "value", "name", "String"); n.children.push(text("Drag text")); }),
            with(Kind::DragTarget, 8007, &|n| {
                let mut snack = crate::actions::new_call(crate::actions::def("show_snack_bar").unwrap());
                snack.params.insert("message".into(), "Dropped".into());
                n.flows.push(ActionFlow { trigger: Trigger::OnAccept, actions: vec![Action::Do(snack)] });
            }),
            with(Kind::Markdown, 8008, &|n| bind(n, "selectable", "flag", "Boolean")),
            with(Kind::HtmlView, 8009, &|n| bind(n, "text", "name", "String")),
            with(Kind::Barcode, 8010, &|n| { bind(n, "w", "value", "Double"); spec(n, &[("h", "")]); bind(n, "show_text", "flag", "Boolean"); }),
            with(Kind::LottieAnimation, 8011, &|n| { bind(n, "path", "name", "String"); bind(n, "h", "value", "Double"); spec(n, &[("type", "Once")]); }),
            with(Kind::RiveAnimation, 8012, &|n| { spec(n, &[("type", "Continuous"), ("animations", "Idle, Run")]); bind(n, "auto", "flag", "Boolean"); bind(n, "path", "name", "String"); }),
            with(Kind::ProgressBar, 8013, &|n| { spec(n, &[("text_color", "Tertiary")]); *n.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis); }),
            with(Kind::ProgressBar, 8014, &|n| { *n.props.circular_mut() = false; bind(n, "text_color", "tint", "Color"); bind(n, "height", "value", "Double"); }),
            with(Kind::Timer, 8015, &|n| { *n.props.text_align_mut() = crate::model::TextAlignment::End; *n.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Fade); }),
            with(Kind::AspectRatio, 8016, &|n| { bind(n, "aspect", "value", "Double"); n.children.push(text("Ratio")); }),
            with(Kind::Blur, 8017, &|n| { bind(n, "value", "value", "Double"); bind(n, "apply_blur", "flag", "Boolean"); n.children.push(text("Blurred")); }),
            with(Kind::Blur, 8018, &|n| { n.props.form_mut().backdrop = true; bind(n, "sigma_y", "count", "Integer"); bind(n, "apply_blur", "flag", "Boolean"); n.children.push(text("Backdrop")); }),
            with(Kind::SwipeableStack, 8019, &|n| { spec(n, &[("card_pad", "4,8,4,8")]); for k in ["count", "threshold", "max_angle", "offset_x"] { bind(n, k, "value", "Double"); } n.children = vec![text("One"), text("Two")]; }),
            with(Kind::FlippableCard, 8020, &|n| { n.props.width_mode = SizeMode::Fixed; n.props.width = 100.0; n.props.height_mode = SizeMode::Fixed; n.props.height = 100.0;
                bind(n, "flip_tap", "flag", "Boolean"); bind(n, "duration", "count", "Integer"); n.children = vec![text("Front"), text("Back")]; }),
            with(Kind::Form, 8021, &|n| n.children.push(Node::new(Kind::TextField))),
            with(Kind::VideoPlayer, 8022, &|n| spec(n, &[("preload", "false"), ("pause_nav", "false")])),
            with(Kind::YoutubePlayer, 8023, &|n| bind(n, "pause_nav", "flag", "Boolean")),
            with(Kind::AudioPlayer, 8024, &|n| { spec(n, &[("background", "Enabled"), ("pause_nav", "false")]); *n.props.text_align_mut() = crate::model::TextAlignment::Center; }),
            with(Kind::MediaDisplay, 8025, &|n| { spec(n, &[("path", "https://example.com/a.jpg"), ("cached", "true")]); n.props.width_mode = SizeMode::Fill; }),
            with(Kind::MediaDisplay, 8026, &|n| spec(n, &[("path", "assets/images/photo.png")])),
            with(Kind::MediaDisplay, 8027, &|n| bind(n, "path", "photo", "ImagePath")),
            with(Kind::MediaDisplay, 8028, &|n| spec(n, &[("path", "assets/videos/loop.mp4")])),
            with(Kind::WebView, 8029, &|n| bind(n, "bypass", "flag", "Boolean")),
            with(Kind::PdfViewer, 8030, &|n| spec(n, &[("proxy", "false")])),
            with(Kind::PdfViewer, 8031, &|n| { spec(n, &[("custom_proxy", "true")]); bind(n, "proxy_url", "name", "String"); }),
        ];
        let mut button = Node::new(Kind::Button);
        *button.props.text_mut() = "Act".into();
        let mut validate = crate::actions::new_call(crate::actions::def("validate_form").unwrap());
        validate.params.insert("widget".into(), "8021".into());
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![
            action("timer", 8015, "Start"), action("timer", 8015, "Pause"), action("timer", 8015, "Reset"), action("timer", 8015, "Stop"), Action::Do(validate),
            action("swipeable_stack", 8019, "Swipe Left"), action("swipeable_stack", 8019, "Undo"), action("clear_swipeable_stack", 8019, ""), action("flippable_card", 8020, ""),
            action("lottie_animation", 8011, "Play"), action("lottie_animation", 8011, "Pause"), action("lottie_animation", 8011, "Stop"),
            action("rive_animation", 8012, "Play"), action("rive_animation", 8012, "Pause"),
        ] });
        kids.push(button);
        let mut column = Node::new(Kind::Column);
        column.children = kids;
        let mut scroll = Node::new(Kind::ListView);
        scroll.children.push(column);
        p.pages[0].root.children = vec![scroll];
        // A component with its own Timer, Form and Swipeable Stack driven by its actions.
        let mut root = Node::new(Kind::Column);
        root.id = 8100;
        let mut go = Node::new(Kind::Button);
        let mut check = crate::actions::new_call(crate::actions::def("validate_form").unwrap());
        check.params.insert("widget".into(), "8102".into());
        go.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action("timer", 8101, "Start"), Action::Do(check), action("swipeable_stack", 8103, "Swipe Right")] });
        root.children = vec![with(Kind::Timer, 8101, &|_| {}), with(Kind::Form, 8102, &|n| n.children.push(Node::new(Kind::TextField))),
            with(Kind::SwipeableStack, 8103, &|n| n.children = vec![text("A"), text("B")]), go];
        p.components.push(Component { id: 8099, name: "Controls".into(), root });
        std::fs::write(out, serde_json::to_string_pretty(&p).unwrap()).unwrap();
    }
}
