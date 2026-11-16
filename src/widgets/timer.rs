//! Timer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FlutterFlowTimer (the helper class always
//! written in flutter_flow_widgets.dart), counting down or up from a time in ms, its text styled by the text block (the
//! props shared with Text, crate::widgets::text, and the editor right::text_block). The "Timer" actions that start or
//! stop it stay in actions.rs; its value in the Widget State, in variable_sources.rs.
//!
//! Kept as they were: Text Align and Text Overflow Replacement are shown, never exported; the update interval is
//! written as 16 ms at least.

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Props};
use crate::right::{dropdown, text_block, value_box};
use egui::{vec2, RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Timer,
    description: "A countdown or a count up shown as text (FlutterFlowTimer), started, paused, reset or stopped by the Timer actions, styled from a theme text style (Headline Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

static PROPS: [PropSpec; 18] = [
    // The stored `value` is in seconds; the panel and Flutter count in ms.
    PropSpec { name: "initialTime", label: "Countdown Time (ms)", ty: PropType::Number, optional: false, help: "the time it starts from, in ms (Start Time while counting up)", binding: None, fields: &["value"],
        get: |p| initial_time(p.value), set: |p, v| { p.value = seconds(from("initialTime", v)?); Ok(()) } },
    PropSpec { name: "countUp", label: "Type", ty: PropType::Bool, optional: false, help: "count up (Count Up) instead of down (Count Down)", binding: None, fields: &["form.count_up"],
        get: |p| json!(p.form.count_up), set: |p, v| { p.form.count_up = from("countUp", v)?; Ok(()) } },
    PropSpec { name: "format", label: "Format", ty: PropType::Text, optional: false, help: "how the time is shown: mm:ss, HH:mm:ss or ss", binding: None, fields: &["form.timer_format"],
        get: |p| json!(p.form.timer_format), set: |p, v| { p.form.timer_format = from("format", v)?; Ok(()) } },
    PropSpec { name: "updateInterval", label: "Update Page Interval (ms)", ty: PropType::Number, optional: false, help: "how often the text changes, in ms (16 at least)", binding: None, fields: &["form.update_interval_ms"],
        get: |p| json!(p.form.update_interval_ms), set: |p, v| { p.form.update_interval_ms = from("updateInterval", v)?; Ok(()) } },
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
    PropSpec { help: "shown in the panel; FlutterFlowTimer doesn't take it", ..TEXT_ALIGN },
    PropSpec { help: "shown in the panel; FlutterFlowTimer doesn't take it", ..OVERFLOW },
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

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme, choices) = (ctx.kind, ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p: &mut Props = &mut *ctx.props;
    let f = &mut p.form;
    ui.label(RichText::new("Type").color(MUTED).size(12.5));
    dropdown(ui, if f.count_up { "Count Up" } else { "Count Down" }, |ui| {
        if ui.selectable_label(!f.count_up, "Count Down").clicked() { f.count_up = false; ui.close(); }
        if ui.selectable_label(f.count_up, "Count Up").clicked() { f.count_up = true; ui.close(); }
    });
    ui.label(RichText::new("Format").color(MUTED).size(12.5));
    let format = f.timer_format.clone();
    dropdown(ui, &format, |ui| {
        for fmt in ["mm:ss", "HH:mm:ss", "ss"] { if ui.selectable_label(format == fmt, fmt).clicked() { f.timer_format = fmt.into(); ui.close(); } }
    });
    let mut ms = p.value * 1000.0;
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row(ui, if f.count_up { "Start Time (ms)" } else { "Countdown Time (ms)" }, k, id, bindings, choices, |ui| { if value_box(ui, ("timer-ms", id), &mut ms) { p.value = ms / 1000.0; } });
    });
    ui.label(RichText::new("Update Page Interval (ms)").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 30.0), |ui| { value_box(ui, ("timer-interval", id), &mut f.update_interval_ms); });
    text_block(ui, k, id, p, theme, bindings, choices, Some("Timer Text Style"));
}

/// `FlutterFlowTimer(…)` on one line: the time in ms, the style, the direction, the format and the interval.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = &p.form;
    Call::new("FlutterFlowTimer").one_line()
        .arg("initialTime", ((p.value * 1000.0) as i64).to_string())
        .arg("style", g.text_style_code(p, if p.style.is_empty() { "Headline Small" } else { &p.style }))
        .arg("countUp", f.count_up.to_string())
        .arg("format", dart_str(&f.timer_format))
        .arg("updateInterval", (f.update_interval_ms.max(16.0) as i64).to_string())
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Timer).unwrap();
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FlutterFlowTimer(initialTime: 90500, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primary, fontSize: 20.0), countUp: true, format: 'HH:mm:ss', updateInterval: 250),\n"), "{code}");
        assert_eq!(p.pages[0].root.find(id).unwrap().props.value, 90.5);
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["initialTime"], &view["props"]["countUp"], &view["props"]["format"]), (&json!(90500.0), &json!(true), &json!("HH:mm:ss")));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("value"), "{view}");
        let e = set(&mut p, json!({ "initialTime": "soon" })).unwrap_err();
        assert!(e.contains("\"initialTime\" can't be \"soon\""), "{e}");
    }
}
