//! CheckboxGroup in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FFCheckboxGroup with its options
//! (crate::widgets::options), the options initially selected, Disable, the paddings, the checkbox's colours and
//! radius, the checked label's text block (props of crate::widgets::text, editor right::text_block) and the unchecked
//! label's style (spec rows, `ROWS`). The page keeps the options ticked; onChanged runs no action (the panel offers
//! none on this widget).

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{options, spec_lines, spec_prop, set_spec_lines, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{LUCIDE_X, MUTED, TEXT};
use crate::codegen::{dart_str, edge, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::right::{dropdown, lucide_text};
use crate::widget_specs::{h, head, r, F, R};
use egui::{vec2, Color32, FontId, RichText, Sense, Ui};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CheckboxGroup,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "A checkbox for each option («checkbox_group»); the page keeps the options ticked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The rows after the options (right/strips/checkboxgroup).
pub(crate) static ROWS: &[R] = &[
    r("Disable", "disabled", F::Switch(false)),
    r("Item Padding", "item_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    head("Checkbox Style"),
    h("Checked Color", "checked", F::Color("Primary")), h("Check Border Color", "border", F::Color("Secondary Text")),
    h("Check Color", "check", F::Color("Info")),
    r("Border Radius", "radius", F::Num(4.0)),
    head("Label Style"),
    r("Label Padding", "label_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Checked Label Text Style", "", F::TextBlock),
    head("Unchecked Label Text Style"),
    r("Theme Text Style", "unchecked.style", F::Style("Body Medium")),
    h("Font Size", "unchecked.size", F::Opt), h("Text Color", "unchecked.color", F::Color("")),
];

static PROPS: [PropSpec; 26] = [
    options::OPTIONS,
    PropSpec { name: "initiallySelected", label: "Initially Selected", ty: PropType::Object, optional: true, help: "the options ticked at the start, a list of texts (empty ones are left out); null: none",
        binding: None, fields: &["spec.initial"],
        get: |p| spec_lines(p, "initial"), set: |p, v| set_spec_lines(p, "initial", "initiallySelected", v) },
    spec_prop!("disabled", "Disable", PropType::Bool, SpecValue::Bool, "disabled", Some("disabled"), "null: off"),
    spec_prop!("itemPadding", "Item Padding", PropType::Object, SpecValue::Padding, "item_pad", None, "[start, top, end, bottom] around each option; null: none"),
    spec_prop!("activeColor", "Checked Color", PropType::Color, SpecValue::Color, "checked", Some("checked"), "the box's fill when checked; null: Primary; \"\": Flutter's own"),
    spec_prop!("checkboxBorderColor", "Check Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null: Secondary Text; \"\": Flutter's own"),
    spec_prop!("checkColor", "Check Color", PropType::Color, SpecValue::Color, "check", Some("check"), "the tick's colour; null: Info; \"\": Flutter's own"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the box's corners; null: 4"),
    spec_prop!("labelPadding", "Label Padding", PropType::Object, SpecValue::Padding, "label_pad", None, "[start, top, end, bottom] around each label; null: none"),
    PropSpec { help: "the checked label's theme text style (textStyle); empty for Body Medium", ..THEME_STYLE },
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    SHADOWS,
    PropSpec { help: "shown in the panel; not exported", ..TEXT_ALIGN },
    PropSpec { help: "shown in the panel; not exported", ..OVERFLOW },
    spec_prop!("uncheckedThemeStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "unchecked.style", None, "the unchecked labels' theme text style (uncheckedTextStyle); null: Body Medium"),
    spec_prop!("uncheckedFontSize", "Font Size", PropType::Number, SpecValue::Number, "unchecked.size", Some("unchecked.size"), "null or \"\": the style's"),
    spec_prop!("uncheckedTextColor", "Text Color", PropType::Color, SpecValue::Color, "unchecked.color", Some("unchecked.color"), "null or \"\": the style's"),
];

/// The Define Options section of a CheckboxGroup (right/checkboxgroup).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// "Define Options" as "Option N ⚙ 文A" (right/strips/checkboxgroup), or a list variable (⚙ on the title); then
/// "Initially Selected": a menu of the options for each one ticked, ×, "Add Selected"; then the rows.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id) = (Kind::CheckboxGroup, ctx.id);
    let accent = Color32::from_rgb(0xF0, 0x9A, 0x6A);
    options::define_options(ui, ctx);
    let p = &mut *ctx.props;
    ui.separator();
    ui.label(RichText::new("Initially Selected").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
    let mut picked: Vec<String> = p.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
    let before = picked.clone();
    let mut drop = None;
    for (i, value) in picked.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.allocate_ui(vec2(ui.available_width() - 30.0, 32.0), |ui| {
                let current = value.clone();
                dropdown(ui, &current, |ui| { for o in p.options() { if ui.selectable_label(current == *o, o).clicked() { *value = o.clone(); ui.close(); } } });
            });
            if ui.add(egui::Button::new(lucide_text(LUCIDE_X, 13.0).color(MUTED)).frame(false)).clicked() { drop = Some(i); }
        });
    }
    if let Some(i) = drop { picked.remove(i); }
    if ui.add(egui::Label::new(RichText::new("Add Selected").font(FontId::new(13.5, crate::render::bold_family())).color(accent)).sense(Sense::click())).clicked() {
        if let Some(first) = p.options().iter().find(|o| !picked.contains(o)) { picked.push(first.clone()); }
    }
    if picked != before { p.spec.insert("initial".into(), picked.join("\n")); }
    ui.separator();
    crate::right::spec_ui(ui, k, id, p, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}

/// FFCheckboxGroup on one line (right/checkboxgroup): the options, those initially selected, Disable, the paddings,
/// radius, both text styles, the colours set, onChanged keeping the ticked options.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let initial: Vec<String> = ws::text(p, k, "initial").split('\n').filter(|s| !s.is_empty()).map(|s| dart_str(g.names, s)).collect();
    let mut c = Call::new(g.names.checkbox_group).one_line()
        .arg("options", options::options_code(g, p, &options::written(g, p)))
        .arg("initiallySelected", format!("[{}]", initial.join(", ")))
        .arg("disabled", g.spec_on(p, k, "disabled"))
        .arg("itemPadding", edge(&ws::pad(p, k, "item_pad")))
        .arg("labelPadding", edge(&ws::pad(p, k, "label_pad")))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg("uncheckedTextStyle", g.spec_style(p, k, "unchecked"));
    for (key, arg) in [("checked", "activeColor"), ("border", "checkboxBorderColor"), ("check", "checkColor")] {
        if let Some(color) = g.spec_color(p, k, key) { c = c.arg(arg, color); }
    }
    c.arg("onChanged", format!("(vals) => safeSetState(() {{ _ffValues['{}'] = vals; }})", n.id))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::CheckboxGroup).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["options"]["default"], json!(["Option 1", "Option 2", "Option 3"]));
        assert_eq!(props["initiallySelected"]["default"], json!(null));
        assert_eq!(props["activeColor"]["bindable"], json!("checked"));
        assert_eq!(props["color"]["default"], json!("Primary"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("CheckboxGroup");
        let group = Node::new(Kind::CheckboxGroup);
        let id = group.id;
        p.pages[0].root.children.push(group);
        let set = json!({ "options": ["Tea", "Coffee", "It's"], "initiallySelected": ["Coffee", "It's"], "disabled": true, "itemPadding": [4, 0, 4, 0], "activeColor": "Secondary",
            "checkboxBorderColor": "#80112233", "checkColor": "", "borderRadius": 6.5, "labelPadding": [8, 2, 8, 2], "uncheckedThemeStyle": "Label Large", "uncheckedTextColor": "Error",
            "themeStyle": "Body Large" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("initial").map(String::as_str), n.props.spec.get("border").map(String::as_str)), (Some("Coffee\nIt's"), Some("#11223380")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            FFCheckboxGroup(options: ['Tea', 'Coffee', 'It\\'s'], initiallySelected: ['Coffee', 'It\\'s'], disabled: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0), borderRadius: 6.5, textStyle: FlutterFlowTheme.of(context).bodyLarge.override(color: FlutterFlowTheme.of(context).primary), uncheckedTextStyle: FlutterFlowTheme.of(context).labelLarge.override(color: FlutterFlowTheme.of(context).error), activeColor: FlutterFlowTheme.of(context).secondary, checkboxBorderColor: Color(0x80112233), onChanged: (vals) => safeSetState(() {{ _ffValues['{id}'] = vals; }})),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["checkboxBorderColor"], &view["props"]["borderRadius"], &view["props"]["checkColor"]), (&json!("#80112233"), &json!(6.5), &json!("")));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "itemPadding": "wide" }) }).is_err());
    }
}

/// Whether option `i` is ticked in the canvas: ticked in the preview, else Initially Selected (one per line).
fn ticked(rt: Option<&crate::render::RtVal>, initial: &[String], options: &[String], i: usize) -> bool {
    match rt {
        Some(v) if !v.multi.is_empty() => v.multi.contains(&i),
        _ => options.get(i).is_some_and(|o| initial.iter().any(|s| s.trim() == o.trim())),
    }
}

/// `code()` lowered (conception § 3.5, step 6): FFCheckboxGroup as flutter_flow_widgets.dart builds it,
/// `Column(min)` › for each option `Padding(itemPadding)` › `Row(min, [Checkbox, Padding(labelPadding, Text)])`;
/// the Checkbox takes the theme's tap target and density (48 × 48 on a phone), drawn by `paint`, the label the text
/// style (ticked, or without an unchecked style) or the unchecked style.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::geom::Edges;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx.project, v)).unwrap_or_else(|| n.props.options().clone());
    let initial = d.get("initiallySelected").and_then(|v| f::dart_texts(cx.project, v)).unwrap_or_default();
    let item_padding = d.get("itemPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let label_padding = d.get("labelPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let size = f::toggle_size(f::tap_target_padded(cx), false);
    let mut items = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let on = ticked(f::rt_val(cx, n), &initial, &options, i);
        let style = if on || d.get("uncheckedTextStyle").is_none() { d.get("textStyle") } else { d.get("uncheckedTextStyle") };
        let check = f::painted_leaf(cx, n, size, i.min(254) as u8, "Checkbox");
        let label = f::dart_text(cx, style.unwrap_or(""), o, crate::layout::style::BODY_MEDIUM);
        let label = compose::padding(&mut cx.tree, label_padding, Some(label));
        let row = f::row_min(cx, &[check, label]);
        // The option a tap ticks in the preview (the Checkbox and its label).
        cx.part(n.id, row);
        items.push(compose::padding(&mut cx.tree, item_padding, Some(row)));
    }
    f::column_min(cx, &items)
}

/// The box of option `part` (moved from render.rs): Checked / Check Border / Check colours, Border Radius and
/// Disable from the property sheet (right/strips/checkboxgroup), a 20 dp box centred in the Checkbox.
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    use crate::widget_specs as ws;
    use egui::{Align2, CornerRadius, FontId, Stroke, StrokeKind, Vec2};
    let p = &n.props;
    let k = Kind::CheckboxGroup;
    let s = r.s;
    let initial: Vec<String> = ws::text(p, k, "initial").lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let on = ticked(r.rt(n.id), &initial, p.options(), part as usize);
    let dim = if ws::on(p, k, "disabled") { 0.45 } else { 1.0 };
    let cr = CornerRadius::same((ws::num(p, k, "radius") * s).clamp(0.0, 255.0) as u8);
    let b = egui::Rect::from_center_size(rect.center(), Vec2::splat(20.0 * s));
    if on {
        r.painter.rect_filled(b, cr, r.sc(p, k, "checked").gamma_multiply(dim));
        r.painter.text(b.center(), Align2::CENTER_CENTER, "✔", FontId::proportional(13.0 * s), r.sc(p, k, "check").gamma_multiply(dim));
    } else {
        r.painter.rect_stroke(b, cr, Stroke::new(2.0 * s, r.sc(p, k, "border").gamma_multiply(dim)), StrokeKind::Inside);
    }
}
