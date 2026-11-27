//! CheckboxGroup in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FullCheckboxGroup with its options
//! (crate::widgets::options), the options initially selected, Disable, the paddings, the checkbox's colours and
//! radius, the checked label's text block (props of crate::widgets::text, editor right::text_block) and the unchecked
//! label's style (spec rows, `ROWS`). The page keeps the options ticked; onChanged runs the widget's On Selected / On
//! Changed actions when it has some (an imported template's: the panel offers none on this widget).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{options, spec_lines, spec_prop, set_spec_lines, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, edge, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use crate::widget_specs::{h, head, r, F, R};
use egui::Ui;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CheckboxGroup,
    label: "CheckboxGroup",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "A checkbox for each option («checkbox_group»); the page keeps the options ticked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e952}'),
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
    // 83-checkboxgroup/05: the Checked Label Text Style's colour unset (Primary Text).
    *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
}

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
        get: |p| spec_lines(p, "initial"), set: |p, v| set_spec_lines(p, "initial", "initiallySelected", v), ff: None, dart: None },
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

/// The Define Options section of a CheckboxGroup (83-checkboxgroup/02, 03).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// After it (83-checkboxgroup/03…08): Initially Selected ⚙, Disable, Item Padding (untitled), Checkbox Style, Label
/// Style, the Checked and Unchecked Label Text Styles.
static SECTIONS: [Section; 7] = [
    Section::Titled("Initially Selected", "initially selected add selected", &[Row::TitleBinding("Initially Selected", "initial", VarType::String), Row::Editor(Editor::Custom(initially_selected))]),
    Section::Untitled("Disable", &[Row::Editor(Editor::Custom(disable))]),
    Section::Untitled("item padding", &[Row::Editor(Editor::Custom(item_padding))]),
    Section::Titled("Checkbox Style", "checked color check border color check color border radius", &[Row::Editor(Editor::Custom(checkbox_style))]),
    Section::Titled("Label Style", "label padding", &[Row::Editor(Editor::Custom(label_style))]),
    Section::Titled("Checked Label Text Style", "checked text style font", &[Row::Editor(Editor::Custom(checked_style))]),
    Section::Titled("Unchecked Label Text Style", "unchecked text style font", &[Row::Editor(Editor::Custom(unchecked_style))]),
];

/// Each option as « Option N ⚙ » over its field with ×; Add Option.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    if options::options_from_variable(ui, ctx) { return; }
    let id = ctx.id;
    super::fine::body(ui, |ui, lay| {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if super::form_b::option_row(ui, lay, ctx, i) { remove = Some(i); }
            lay.y += 4.0;
        }
        if let Some(i) = remove { ctx.props.options_mut().remove(i); }
        if super::form_b::link(ui, lay.x + 8.0, lay.y + 1.0, egui::Id::new(("cbg-add-option", id)), "Add Option") { options::add_option(ctx.props); }
        lay.next(22.0);
    });
}

/// Initially Selected (83-checkboxgroup/03): a list of the options for each one ticked, its ×; Add Selected.
fn initially_selected(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::form_b as b;
    let id = ctx.id;
    super::fine::body(ui, |ui, lay| {
        lay.y += 4.0;
        let mut picked: Vec<String> = ctx.props.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
        let before = picked.clone();
        let options = ctx.props.options().clone();
        let labels: Vec<&str> = options.iter().map(String::as_str).collect();
        let mut drop = None;
        for (i, value) in picked.iter_mut().enumerate() {
            let r = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y), egui::vec2(lay.w - 30.0, 32.0));
            let at = labels.iter().position(|o| *o == value.as_str()).unwrap_or(0);
            if let Some(k) = b::list(ui, egui::Id::new(("cbg-initial", id, i)), r, &labels, at) { *value = labels[k].to_string(); }
            if b::x_button(ui, egui::pos2(lay.x + lay.w - 12.0, r.center().y), egui::Id::new(("cbg-initial-x", id, i))) { drop = Some(i); }
            lay.next(32.0);
        }
        if let Some(i) = drop { picked.remove(i); }
        if b::link(ui, lay.x + 8.0, lay.y, egui::Id::new(("cbg-add-selected", id)), "Add Selected") {
            if let Some(first) = options.iter().find(|o| !picked.contains(o)) { picked.push(first.clone()); }
        }
        if picked != before { ctx.props.spec.insert("initial".into(), picked.join("\n")); }
        lay.next(22.0);
    });
}

/// Disable (83-checkboxgroup/09): the switch; on, its condition.
fn disable(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = Kind::CheckboxGroup;
    let mut on = crate::widget_specs::on(ctx.props, k, "disabled");
    let before = on;
    super::form_b::switch_section(ui, ctx, "Disable", "disabled", &mut on, |_, _, _| 0.0);
    if on != before { ctx.props.spec.insert("disabled".into(), on.to_string()); }
}

/// Item Padding, between two rules (83-checkboxgroup/03).
fn item_padding(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut pad = crate::widget_specs::pad(ctx.props, Kind::CheckboxGroup, "item_pad");
    super::form_b::untitled(ui, |ui, lay| {
        // 83-checkboxgroup/03: « Item » 46 under Disable, Checkbox Style 168 under it.
        lay.y -= 12.0;
        if super::form_b::padding(ui, lay, ctx, &["Item", "Padding"], "cbg-item-padding", &mut pad) {
            ctx.props.spec.insert("item_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
        lay.space(-9.0);
    });
}

/// Checkbox Style (04): Checked Color ⚙ | Check Border Color ⚙, Check Color ⚙, Border Radius.
fn checkbox_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::form_b as b;
    use crate::widget_specs as ws;
    let k = Kind::CheckboxGroup;
    super::fine::body(ui, |ui, lay| {
        // 83-checkboxgroup/04: the second chip right after the first one.
        let r = lay.x + super::fine::HALF;
        for (x, label, key) in [(lay.x, "Checked Color", "checked"), (r, "Check Border Color", "border")] {
            let mut c = ws::color(ctx.props, k, key);
            if b::color(ui, lay, ctx, x, label, Some((key, VarType::Color)), &mut c) { ctx.props.spec.insert(key.into(), ws::encode_color(&c)); }
        }
        lay.next(super::fine::ROW);
        let mut c = ws::color(ctx.props, k, "check");
        if b::color(ui, lay, ctx, lay.x, "Check Color", Some(("check", VarType::Color)), &mut c) { ctx.props.spec.insert("check".into(), ws::encode_color(&c)); }
        lay.next(super::fine::ROW);
        b::radius_spec(ui, lay, ctx, "radius");
        lay.space(-3.0);
    });
}

/// Label Style (04): Label Padding.
fn label_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut pad = crate::widget_specs::pad(ctx.props, Kind::CheckboxGroup, "label_pad");
    super::fine::body(ui, |ui, lay| {
        if super::form_b::padding(ui, lay, ctx, &["Label", "Padding"], "cbg-label-padding", &mut pad) {
            ctx.props.spec.insert("label_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
        lay.space(-14.0);
    });
}

/// Checked Label Text Style (05, 06): the text block without Styling.
fn checked_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    // 83-checkboxgroup/06: the next title 40 under Unspecified.
    ui.push_id("checked", |ui| super::fine::body(ui, |ui, lay| { super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }); lay.space(-14.0); }));
}

/// Unchecked Label Text Style (06…08): the same block on the style kept under « unchecked » in the spec.
fn unchecked_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let before = crate::widget_specs::spec_style(ctx.props, Kind::CheckboxGroup, "unchecked");
    let mut tmp = before.clone();
    // Its variables under the plain names while it is drawn, back under « unchecked.… » after.
    let mut bindings = tmp.bindings.clone();
    super::form_b::apart(ui, ctx, 2, &mut tmp, &mut bindings, |ui, ctx| {
        super::fine::body(ui, |ui, lay| { super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }); lay.space(-14.0); });
    });
    let keys = crate::widget_specs::prefixed("unchecked");
    for (plain, prefixed) in [("font_size", keys.size), ("color", keys.color), ("line_height", keys.line_height), ("letter_spacing", keys.letter_spacing)] {
        match bindings.get(plain) { Some(b) => { ctx.bindings.insert(prefixed.into(), b.clone()); } None => { ctx.bindings.remove(prefixed); } }
    }
    crate::form_kit::store_spec_style(ctx.props, "unchecked", &before, &tmp);
}

/// FullCheckboxGroup on one line (right/checkboxgroup): the options, those initially selected, Disable, the paddings,
/// radius, both text styles, the colours set, onChanged keeping the ticked options.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let initial: Vec<String> = ws::text(p, k, "initial").split('\n').filter(|s| !s.is_empty()).map(|s| dart_str(s)).collect();
    let mut c = Call::new(g.names.checkbox_group).one_line()
        .arg("options", options::options_code(g, p, &options::written(g, p)))
        // Initially Selected ⚙: a list variable as it is, a single text as a list of one.
        .arg("initiallySelected", match crate::bindings::dart_value(g.project, p, "initial") {
            Some(v) if p.bindings.get("initial").and_then(|b| crate::bindings::declared(g.project, b)).is_some_and(|d| d.is_list) => format!("{v}.toList()"),
            Some(v) => format!("[{v}]"),
            None => format!("[{}]", initial.join(", ")),
        })
        // Disable: its condition (a Boolean variable), else on or off.
        .arg("disabled", if ws::on(p, k, "disabled") { crate::bindings::dart_value(g.project, p, "disabled").unwrap_or_else(|| "true".into()) } else { "false".into() })
        .arg("itemPadding", edge(&ws::pad(p, k, "item_pad")))
        .arg("labelPadding", edge(&ws::pad(p, k, "label_pad")))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius"))))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() }))
        .arg("uncheckedTextStyle", { let u = crate::widget_specs::spec_style(p, k, "unchecked"); g.text_style_code(&u, if u.style().is_empty() { "Body Medium" } else { u.style() }) });
    for (key, arg) in [("checked", "activeColor"), ("border", "checkboxBorderColor"), ("check", "checkColor")] {
        if let Some(color) = g.spec_color(p, k, key) { c = c.arg(arg, color); }
    }
    // Its On Selected / On Changed actions after the options are kept (Pizzas' haptic feedback and click sound were
    // left out), as FlutterFlow's `onChanged: (val) async { … }`.
    use crate::model::Trigger;
    if n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnChanged | Trigger::OnSelected) && !f.actions.is_empty()) {
        let (head, body) = super::value::on_changed(g, n, "vals");
        return c.arg_callback("onChanged", head, body);
    }
    c.arg("onChanged", format!("(vals) => safeSetState(() {{ _values['{}'] = vals; }})", n.id))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CheckboxGroup).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["options"]["default"], json!(["Option 1", "Option 2", "Option 3"]));
        assert_eq!(props["initiallySelected"]["default"], json!(null));
        assert_eq!(props["activeColor"]["bindable"], json!("checked"));
        assert_eq!(props["color"]["default"], json!(null));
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullCheckboxGroup(options: ['Tea', 'Coffee', 'It\\'s'], initiallySelected: ['Coffee', 'It\\'s'], disabled: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0), borderRadius: 6.5, textStyle: context.appTextStyles.bodyLarge, uncheckedTextStyle: context.appTextStyles.labelLarge.override(color: context.appColors.error), activeColor: context.appColors.secondary, checkboxBorderColor: Color(0x80112233), onChanged: (vals) => safeSetState(() {{ _values['{id}'] = vals; }})),\n");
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

/// `code()` lowered (conception § 3.5, step 6): FullCheckboxGroup as widgets.dart builds it,
/// `Column(min)` › for each option `Padding(itemPadding)` › `Row(min, [Checkbox, Padding(labelPadding, Text)])`;
/// the Checkbox takes the theme's tap target and density (48 × 48 on a phone), drawn by `paint`, the label the text
/// style (ticked, or without an unchecked style) or the unchecked style.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::geom::Edges;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    let initial = d.get("initiallySelected").and_then(|v| f::dart_texts(cx, v)).unwrap_or_default();
    let item_padding = d.get("itemPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let label_padding = d.get("labelPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    // 83-checkboxgroup/01: rows of 32 (a compact, shrink-wrapped Checkbox), the group as wide as its parent, the first
    // option ticked in the editor while none is initially selected.
    let size = f::toggle_size(false, true);
    let editor_first = !cx.preview() && initial.is_empty();
    let mut items = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let on = ticked(f::rt_val(cx, n), &initial, &options, i) || (editor_first && i == 0);
        let style = if on || d.get("uncheckedTextStyle").is_none() { d.get("textStyle") } else { d.get("uncheckedTextStyle") };
        let check = f::painted_leaf(cx, n, size, i.min(254) as u8, "Checkbox");
        let label = f::dart_text(cx, style.unwrap_or(""), o, crate::layout::style::BODY_MEDIUM);
        let label = compose::padding(&mut cx.tree, label_padding, Some(label));
        let row = f::row_min(cx, &[check, label]);
        // The option a tap ticks in the preview (the Checkbox and its label).
        cx.part(n.id, row);
        items.push(compose::padding(&mut cx.tree, item_padding, Some(row)));
    }
    let column = f::column_min(cx, &items);
    let start = compose::align_factors(&mut cx.tree, crate::layout::geom::Alignment::CENTER_LEFT, None, Some(1.0), Some(column));
    compose::sized_box(&mut cx.tree, Some(f64::INFINITY), None, Some(start))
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
    let on = ticked(r.rt(n.id), &initial, p.options(), part as usize) || (!r.preview && initial.is_empty() && part == 0);
    let dim = if ws::on(p, k, "disabled") { 0.45 } else { 1.0 };
    let cr = CornerRadius::same((ws::num(p, k, "radius") * s).clamp(0.0, 255.0) as u8);
    let b = egui::Rect::from_center_size(rect.center(), Vec2::splat(18.0 * s));
    if on {
        r.painter.rect_filled(b, cr, r.sc(p, k, "checked").gamma_multiply(dim));
        r.painter.text(b.center(), Align2::CENTER_CENTER, "✔", FontId::proportional(13.0 * s), r.sc(p, k, "check").gamma_multiply(dim));
    } else {
        r.painter.rect_stroke(b, cr, Stroke::new(2.0 * s, r.sc(p, k, "border").gamma_multiply(dim)), StrokeKind::Inside);
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::model::{Kind, Node, Project};

    /// 83-checkboxgroup/06…08: the Unchecked Label Text Style is a whole style (family, weight, colour…), written as
    /// uncheckedTextStyle; 09: Disable takes its condition.
    #[test]
    fn the_unchecked_style_is_a_whole_style() {
        let mut p = Project::blank("Group");
        p.app_state.push(crate::model::Variable::new("locked", crate::model::VarType::Boolean, "false"));
        let mut n = Node::new(Kind::CheckboxGroup);
        let before = crate::widget_specs::spec_style(&n.props, Kind::CheckboxGroup, "unchecked");
        let mut after = before.clone();
        after.button_mut().font_weight = 700;
        *after.italic_mut() = true;
        *after.color_mut() = crate::model::ColorRef::theme("Secondary Text");
        crate::form_kit::store_spec_style(&mut n.props, "unchecked", &before, &after);
        n.props.spec.insert("disabled".into(), "true".into());
        n.props.bindings.insert("disabled".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "locked", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children = vec![n];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("uncheckedTextStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontWeight: FontWeight.w700, fontStyle: FontStyle.italic)"), "{code}");
        assert!(!code.contains("disabled: true") && code.contains("disabled: "), "{code}");
    }
}
