//! Tooltip in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): aligned_tooltip's AlignedTooltip around its
//! one child, its message styled by the text block (the props shared with Text, crate::widgets::text, and the editor
//! right::text_block). Show Tooltip on Focus puts it in FullTooltipOnFocus (widgets/dart_helpers.rs), whose controller follows
//! the child's focus. The package (aligned_tooltip) and the helper class come from the registry entry (`packages`) and crate::widgets::support (`helpers`).
//! Its bubble's settings are spec rows (`ROWS`).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): Text Align and Text Overflow Replacement are the message's (they were shown, never
//! exported); the ⚙ of Wait / Show Duration are exported (`Duration(milliseconds: (…).toInt())`; they were shown and
//! saved only).

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{choice_from, choice_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{h, r, F, R};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Tooltip,
    label: "Tooltip",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: None,
    packages: &["aligned_tooltip"],
    stored: &[],
    description: "A message in a bubble pointing at its one child (aligned_tooltip's AlignedTooltip), shown on tap, long press or by an action; with showOnFocus, while the child has the focus.",
    props: &PROPS,
    rules: |_, n| if n.children.len() == 1 { vec![] } else { vec![(2, "Widget Configuration: Tooltip must have a single child.".into())] },
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e155}'),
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
    // round19/code/Tooltip.dart: "Message..." in Body Large.
    *p.text_mut() = "Message...".into();
    *p.style_mut() = "Body Large".into();
}

/// Its bubble's rows (right/tooltip), drawn by right::spec_ui after the message and the trigger.
/// The bubble's rows (58-tooltip/04…06): Tail Width | Tail Length, Background Color | Offset, Border Radius | Elevation
/// (a whole number), Padding (4.0 all round, Uniform), Wait | Show Duration (100 / 1500 ms).
pub(crate) static ROWS: &[R] = &[
    r("Show Tooltip on Focus", "focus", F::Switch(false)),
    h("Tail Width", "tail_w", F::Num(24.0)), h("Tail Length", "tail_l", F::Num(12.0)),
    h("Background Color", "background", F::Color("Secondary Background")), h("Offset", "offset", F::Num(4.0)),
    h("Border Radius", "radius", F::Num(8.0)), h("Elevation", "elevation", F::Int(4)),
    r("Padding", "padding", F::Pad(4.0, 4.0, 4.0, 4.0)),
    h("Wait Duration (ms)", "wait", F::Int(100)), h("Show Duration (ms)", "show", F::Int(1500)),
    r("Preferred Direction", "direction", F::Choice(&["Below", "Above", "Left", "Right"], "Below")),
    r("Tooltip Type", "type", F::Choice(&["Text", "Component"], "Text")),
];

/// Trigger Mode (label, TooltipTriggerMode).
const TRIGGERS: &[(&str, &str)] = &[("Tap", "tap"), ("Long Press", "longPress"), ("Manual", "manual")];
const DIRECTIONS: &[&str] = &["down", "up"];

static PROPS: [PropSpec; 26] = [
    // Not `text` alone: the message (Flutter's Tooltip `message`), kept in the stored `text`.
    PropSpec { name: "message", label: "Text", ty: PropType::Text, optional: false, help: "the text in the bubble", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("message", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "a theme text style; empty for Body Large", ..THEME_STYLE },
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
    PropSpec { help: "the message's textAlign", ..TEXT_ALIGN },
    PropSpec { help: "the message's overflow", ..OVERFLOW },
    SHADOWS,
    PropSpec { name: "triggerMode", label: "Trigger Mode", ty: PropType::Choice(&["tap", "longPress", "manual"]), optional: false, help: "what shows the bubble (TooltipTriggerMode); manual: an action", binding: None,
        fields: &["form.tooltip_trigger"], get: |p| choice_value(TRIGGERS, &p.form().tooltip_trigger), set: |p, v| { p.form_mut().tooltip_trigger = choice_from("triggerMode", TRIGGERS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "preferredDirection", label: "Preferred Direction", ty: PropType::Choice(DIRECTIONS), optional: false, help: "the side the bubble opens on (AxisDirection): down (Below) or up (Above)", binding: None,
        fields: &["form.prefer_above"], get: |p| json!(DIRECTIONS[usize::from(p.form().prefer_above)]),
        set: |p, v| {
            let s: String = from("preferredDirection", v)?;
            p.form_mut().prefer_above = match s.as_str() { "down" => false, "up" => true, _ => return Err(format!("\"preferredDirection\" is one of {}", DIRECTIONS.join(", "))) };
            Ok(())
        }, ff: None, dart: None },
    spec_prop!("showOnFocus", "Show Tooltip on Focus", PropType::Bool, SpecValue::Bool, "focus", None, "the bubble shows while the child has the focus («tooltip_on_focus»); null: false"),
    spec_prop!("tailBaseWidth", "Tail Width", PropType::Number, SpecValue::Number, "tail_w", Some("tail_w"), "null: 24").with_ff("tooltip.tailBaseWidthValue"),
    spec_prop!("tailLength", "Tail Length", PropType::Number, SpecValue::Number, "tail_l", Some("tail_l"), "null: 12").with_ff("tooltip.tailLengthValue"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"), "the bubble's colour; null: Secondary Background; \"\": Unset (Colors.black87)").with_ff("tooltip.backgroundColorValue"),
    spec_prop!("offset", "Offset", PropType::Number, SpecValue::Number, "offset", Some("offset"), "the gap between the child and the tail; null: 4").with_ff("tooltip.offsetValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the bubble's corners; null: 8").with_ff("tooltip.borderRadiusValue"),
    // Not `elevation`: the stored `elevation` (a Card's) is another field.
    spec_prop!("tooltipElevation", "Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "the bubble's elevation (AlignedTooltip's elevation); null: 4").with_ff("tooltip.elevationValue"),
    spec_prop!("waitDuration", "Wait Duration (ms)", PropType::Number, SpecValue::Number, "wait", Some("wait"), "ms before the bubble shows; null: 100").with_ff("tooltip.waitDurationValue"),
    spec_prop!("showDuration", "Show Duration (ms)", PropType::Number, SpecValue::Number, "show", Some("show"), "ms the bubble stays; null: 1500").with_ff("tooltip.showDurationValue"),
];

/// The Tooltip's rows after Value Key, without a title (58-tooltip/02…10): Tooltip Type, Message folding its Text ⚙
/// and the text block (Body Large, with Styling), Trigger Mode, Show Tooltip on Focus, Preferred Direction, then the
/// bubble's rows; at the original's measures (crate::widgets::fine).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The side the bubble opens on: Direction's value, else Above / Below as stored before (`prefer_above`).
pub fn direction(p: &crate::model::WidgetProps) -> &'static str {
    match p.spec.get("direction").map(String::as_str) {
        Some("Left") => "Left",
        Some("Right") => "Right",
        Some("Above") => "Above",
        Some("Below") => "Below",
        _ => if p.form().prefer_above { "Above" } else { "Below" },
    }
}

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, ROW, UNDER, FIELD};
    use crate::model::VarType;
    use egui::{pos2, vec2, Id, Rect};
    let id = ctx.id;
    fine::body(ui, |ui, lay| {
        crate::text_panel::label(ui, lay.x, lay.y, "Tooltip Type");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let ty = crate::widget_specs::text(ctx.props, Kind::Tooltip, "type");
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-type", id)), &ty, &["Text", "Component"]) { ctx.props.spec.insert("type".into(), ["Text", "Component"][i].into()); }
        lay.next(ROW);
        // Message 42 under Tooltip Type's box text (58-tooltip/03).
        lay.y += 2.0;
        if fine::sub_head(ui, lay, Id::new(("tooltip-message", id)), "Message", fine::TEXT, true) {
            fine::label(ui, ctx, lay.x, lay.y, "Text", Some(("text", VarType::String)));
            let field = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
            if !crate::text_panel::bound_chip(ui, field, (id, "text"), ctx.bindings, "text") {
                if let Some(t) = fine::text_field(ui, field, Id::new(("tooltip-text", id)), ctx.props.text(), "Message...") { *ctx.props.text_mut() = t; }
            }
            lay.next(ROW);
            fine::text_block(ui, lay, ctx, fine::TextBlock { styling: true, color: "Primary Text" });
            // Message closes with a rule across the card, Trigger Mode 20 under it (58-tooltip/09).
            // The rule 32 under Text Overflow Replacement's text, Trigger Mode's capitals 15 under it (58-tooltip/07).
            ui.painter().hline(lay.x - 12.0..=lay.x + lay.w + 12.0, lay.y + 2.5, egui::Stroke::new(1.0, crate::right::SECTION_RULE));
            lay.y += 14.0;
        }
        crate::text_panel::label(ui, lay.x, lay.y, "Trigger Mode");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let trigger = if ctx.props.form().tooltip_trigger == "Long Press" { "Long Press" } else { "Tap" };
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-trigger", id)), trigger, &["Tap", "Long Press"]) { ctx.props.form_mut().tooltip_trigger = ["Tap", "Long Press"][i].into(); }
        lay.next(ROW);
        // Show Tooltip on Focus 72 under Trigger Mode's label, Preferred Direction 35 under it (58-tooltip/05, 07).
        lay.y += 1.0;
        fine::spec_rows(ui, lay, ctx, &ROWS[..1]);
        lay.y += 3.0;
        crate::text_panel::label(ui, lay.x, lay.y, "Preferred Direction");
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
        let directions = ["Below", "Above", "Left", "Right"];
        if let Some(i) = fine::select(ui, r, Id::new(("tooltip-direction", id)), direction(ctx.props), &directions) {
            ctx.props.spec.insert("direction".into(), directions[i].into());
            ctx.props.form_mut().prefer_above = i == 1;
        }
        lay.next(ROW);
        // The bubble's rows 65 apart, Padding 67 under Border Radius (58-tooltip/05, 06).
        lay.y += 2.0;
        for pair in [1..3, 3..5, 5..7] { fine::spec_rows(ui, lay, ctx, &ROWS[pair]); lay.y += 2.0; }
        lay.y -= 3.0;
        let mut padding = crate::widget_specs::pad(ctx.props, Kind::Tooltip, "padding");
        let before = padding;
        fine::padding_row(ui, lay, ctx, "Padding", "tooltip", &mut padding, true);
        if padding != before { ctx.props.spec.insert("padding".into(), padding.map(|v| v.to_string()).join(",")); }
        // Wait | Show Duration 68 under Padding (58-tooltip/06).
        lay.y += 2.0;
        fine::spec_rows(ui, lay, ctx, &ROWS[8..10]);
    });
}

/// `AlignedTooltip(` (in `FullTooltipOnFocus(builder: (tooltipController) =>` on focus) for a call written at `ind`: the
/// message as content, the trigger, the direction, the bubble (colour, elevation, radius, offset, tail), the
/// durations (round19/code/Tooltip.dart: 100 ms and 1500 ms when unset), then `child:` and the child, or `child: const
/// SizedBox()` (AlignedTooltip needs something to point at).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let on_focus = ws::on(p, k, "focus");
    let trigger = match p.form().tooltip_trigger.as_str() { "Long Press" => "longPress", "Manual" => "manual", _ => "tap" };
    // Padding: the same on every side as « const EdgeInsets.all(v) » (4 unless set).
    let pad = ws::pad(p, k, "padding");
    let pad = if pad.iter().all(|v| *v == pad[0]) { format!("const EdgeInsets.all({:.1})", pad[0]) } else { crate::codegen::edge(&pad) };
    let content = format!("Padding(padding: {pad}, child: Text({}, style: {}{}))", g.bound_text(p, "text", p.text()),
        g.text_style_code(p, if p.style().is_empty() { "Body Large" } else { p.style() }), super::text::align_overflow_tail(p));
    let c = Call::new("AlignedTooltip")
        .arg_if(on_focus, "controller", || "tooltipController".into())
        .arg("content", content)
        .arg("triggerMode", format!("TooltipTriggerMode.{trigger}"))
        .arg("preferredDirection", format!("AxisDirection.{}", match direction(p) { "Above" => "up", "Left" => "left", "Right" => "right", _ => "down" }))
        .arg("backgroundColor", g.spec_color(p, k, "background").unwrap_or_else(|| "Colors.black87".into()))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderRadius", format!("BorderRadius.circular({:.1})", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg("offset", format!("{:.1}", g.number(p, "offset", ws::num(p, k, "offset"))))
        .arg("tailBaseWidth", format!("{:.1}", g.number(p, "tail_w", ws::num(p, k, "tail_w"))))
        .arg("tailLength", format!("{:.1}", g.number(p, "tail_l", ws::num(p, k, "tail_l"))))
        .arg("waitDuration", duration(g, p, k, "wait", 100.0))
        .arg("showDuration", duration(g, p, k, "show", 1500.0));
    let c = match g.child_block(n, ind) {
        Some(child) => c.children(child),
        None => c.arg("child", "const SizedBox()"),
    };
    if on_focus { Call::new(g.names.tooltip_on_focus).inline("builder: (tooltipController) =>").open().child_same(c) } else { c }
}

/// Wait / Show Duration as a `Duration`: the ms written (`default` while empty), or the variable on its ⚙ (not const).
fn duration(g: &Gen, p: &crate::model::WidgetProps, k: Kind, key: &str, default: f32) -> String {
    use crate::widget_specs as ws;
    match crate::bindings::dart_value(g.project, p, key) {
        Some(v) => format!("Duration(milliseconds: ({v}).toInt())"),
        None => format!("const Duration(milliseconds: {})", ws::opt(p, k, key).unwrap_or(default) as i64),
    }
}

/// `AlignedTooltip(…, child)` (aligned_tooltip 0.0.1 `build`: `CompositedTransformTarget` › [`MouseRegion`] ›
/// `GestureDetector` › child), in `FullTooltipOnFocus` with On Focus: proxies; the bubble is an overlay, not laid
/// out at rest.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let child = super::aspect_ratio::one_child(cx, n);
    crate::layout::compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(child), "AlignedTooltip")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Tooltip).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["message"]["default"], &props["message"]["bindable"]), (&json!("Message..."), &json!("text")));
        assert_eq!(props["themeStyle"]["default"], json!("Body Large"));
        assert_eq!((&props["triggerMode"]["default"], &props["preferredDirection"]["default"]), (&json!("tap"), &json!("down")));
        assert_eq!((&props["tooltipElevation"]["default"], &props["tooltipElevation"]["bindable"]), (&Value::Null, &json!("elevation")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Tooltip");
        let mut tooltip = Node::new(Kind::Tooltip);
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Hover".into();
        tooltip.children.push(text);
        let id = tooltip.id;
        p.pages[0].root.children.push(tooltip);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "message": "Help", "fontSize": 12, "triggerMode": "longPress", "preferredDirection": "up", "showOnFocus": true, "tailBaseWidth": 30,
            "backgroundColor": "#123456", "tooltipElevation": 2, "waitDuration": 200, "showDuration": 3000 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            FullTooltipOnFocus(builder: (tooltipController) =>
            AlignedTooltip(
              controller: tooltipController,
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Help', style: context.appTextStyles.bodyLarge.override(fontSize: 12.0))),
              triggerMode: TooltipTriggerMode.longPress,
              preferredDirection: AxisDirection.up,
              backgroundColor: Color(0xFF123456),
              elevation: 2.0,
              borderRadius: BorderRadius.circular(8.0),
              offset: 4.0,
              tailBaseWidth: 30.0,
              tailLength: 12.0,
              waitDuration: const Duration(milliseconds: 200),
              showDuration: const Duration(milliseconds: 3000),
              child:
                Text('Hover',
";
        assert!(code.contains(expected), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.form().tooltip_trigger.as_str(), stored.form().prefer_above, stored.spec.get("background").map(String::as_str)), ("Long Press", true, Some("#123456ff")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["message"], &view["props"]["triggerMode"], &view["props"]["backgroundColor"]), (&json!("Help"), &json!("longPress"), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("form"), "{view}");
        set(&mut p, json!({ "showOnFocus": null, "triggerMode": "Manual" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("FullTooltipOnFocus(") && code.contains("triggerMode: TooltipTriggerMode.manual,\n"), "{code}");
        let e = set(&mut p, json!({ "preferredDirection": "left" })).unwrap_err();
        assert!(e.contains("\"preferredDirection\" is one of down, up"), "{e}");
    }

    /// The ⚙ of Wait Duration and Show Duration are exported, as whole ms (not const).
    #[test]
    fn the_durations_from_variables_are_exported() {
        let mut p = Project::blank("Tooltip");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "250"));
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "2000"));
        let mut tooltip = Node::new(Kind::Tooltip);
        tooltip.props.spec.insert("wait".into(), "300".into());
        for (key, name, ty) in [("wait", "value", "Double"), ("show", "count", "Integer")] {
            tooltip.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(tooltip);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("  waitDuration: Duration(milliseconds: (value).toInt()),\n"), "{code}");
        assert!(code.contains("  showDuration: Duration(milliseconds: (count).toInt()),\n"), "{code}");
    }
}
