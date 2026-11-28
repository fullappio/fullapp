pub(crate) use crate::widget::choice_chips::*;
use crate::export::codegen::Gen;
use crate::core::model::{ColorRef, Node, VarType};
use egui::Ui;
use super::options;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ChoiceChips, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 7] = [
    Section::Untitled("initial option multiselect require selection", &[Row::Editor(Editor::Custom(selection))]),
    Section::Titled("Layout", "layout type chip spacing row spacing alignment", &[Row::Editor(Editor::Custom(layout))]),
    Section::Untitled("Disable", &[Row::Editor(Editor::Custom(disable))]),
    Section::Titled("Selected Chip Style", "color icon size elevation border radius label padding", &[Row::Editor(Editor::Custom(|ui, ctx| chip_style(ui, ctx, true)))]),
    Section::Titled("Selected Text Style", "folded selected text style font", &[Row::Editor(Editor::Custom(|ui, ctx| chip_text(ui, ctx, true)))]),
    Section::Titled("Unselected Chip Style", "color icon size elevation border radius label padding", &[Row::Editor(Editor::Custom(|ui, ctx| chip_style(ui, ctx, false)))]),
    Section::Titled("Unselected Text Style", "folded unselected text style font", &[Row::Editor(Editor::Custom(|ui, ctx| chip_text(ui, ctx, false)))]),
];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    if options::options_from_variable(ui, ctx) { return; }
    let id = ctx.id;
    let mut icons: Vec<String> = ctx.props.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    let before = icons.clone();
    super::fine::body(ui, |ui, lay| {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if super::form_b::option_row(ui, lay, ctx, i) { remove = Some(i); }
            while icons.len() <= i { icons.push(String::new()); }
            let r = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y - 9.0), egui::vec2(lay.w, 32.0));
            super::form_b::icon(ui, r, ("chip-option-icon", id, i), &mut icons[i], ctx.custom_icons, true);
            lay.next(29.0);
        }
        if let Some(i) = remove { ctx.props.options_mut().remove(i); if i < icons.len() { icons.remove(i); } }
        if super::form_b::link(ui, lay.x + 8.0, lay.y + 2.0, egui::Id::new(("chip-add-option", id)), &ff("Add Option")) { options::add_option(ctx.props); }
        lay.next(16.0);
    });
    let p = &mut *ctx.props;
    icons.truncate(p.options().len());
    let set = |v: &[String]| v[..v.iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1)].to_vec();
    if set(&icons) != set(&before) { p.spec.insert("option_icons".into(), icons.join("\n")); }
}
fn selection(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::ROW;
    use super::form_b as b;
    let id = ctx.id;
    b::untitled(ui, |ui, lay| {
        let multiselect = ctx.props.chips().multiselect;
        if multiselect {
            lay.y += 6.0;
            b::bold_head(ui, lay, ctx, &ff("Initially Selected"), Some(("initial_option", VarType::String)));
            lay.next(25.0);
            let mut picked: Vec<String> = ctx.props.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
            let before = picked.clone();
            let options = ctx.props.options().clone();
            let mut drop = None;
            for (i, value) in picked.iter_mut().enumerate() {
                let r = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y), egui::vec2(lay.w - 30.0, 32.0));
                let labels: Vec<&str> = options.iter().map(String::as_str).collect();
                let at = labels.iter().position(|o| *o == value.as_str()).unwrap_or(0);
                if let Some(k) = b::list(ui, egui::Id::new(("chip-initial", id, i)), r, &labels, at) { *value = labels[k].to_string(); }
                if b::x_button(ui, egui::pos2(lay.x + lay.w - 12.0, r.center().y), egui::Id::new(("chip-initial-x", id, i))) { drop = Some(i); }
                lay.next(32.0);
            }
            if let Some(i) = drop { picked.remove(i); }
            if b::link(ui, lay.x + 8.0, lay.y, egui::Id::new(("chip-add-selected", id)), &ff("Add Selected")) {
                if let Some(first) = options.iter().find(|o| !picked.contains(o)) { picked.push(first.clone()); }
            }
            if picked != before { ctx.props.spec.insert("initial".into(), picked.join("\n")); }
            lay.next(24.0);
        } else {
            super::fine::label(ui, ctx, lay.x, lay.y, &ff("Initial Option"), Some(("initial_option", VarType::String)));
            let r = b::field(lay, lay.x, lay.w);
            if !crate::editor::property::text_panel::bound_chip(ui, r, (id, "initial_option"), ctx.bindings, "initial_option") {
                let current = ctx.props.chips().initial_option.clone();
                if let Some(t) = super::fine::text_field(ui, r, egui::Id::new(("chip-initial-option", id)), &current, "") { ctx.props.chips_mut().initial_option = t; }
            }
            lay.next(ROW);
        }
        let mut on = ctx.props.chips().multiselect;
        if b::switch(ui, lay, ctx, &ff("Allow Multiselect"), None, &mut on) { ctx.props.chips_mut().multiselect = on; }
        lay.space(2.0);
        if !multiselect {
            let mut on = ctx.props.chips().require_selection;
            if b::switch(ui, lay, ctx, &ff("Require Selection"), Some(("require_selection", VarType::Boolean)), &mut on) { ctx.props.chips_mut().require_selection = on; }
        } else {
            lay.space(10.0);
        }
    });
}
fn layout(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{HALF, ROW};
    use super::form_b as b;
    super::fine::body(ui, |ui, lay| {
        let row = ctx.props.spec.get("layout_type").is_some_and(|t| t == "Row");
        if let Some(i) = b::list_row(ui, lay, ctx, &ff("Layout Type"), None, &[ff("Wrap").as_str(), ff("Row").as_str()], usize::from(row)) {
            if i == 1 { ctx.props.spec.insert("layout_type".into(), "Row".into()); } else { ctx.props.spec.remove("layout_type"); }
        }
        let r = b::right(lay);
        let spacing = ctx.props.spacing();
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Chip Spacing"), Some(("spacing", VarType::Double)), Some(spacing), false) { *ctx.props.spacing_mut() = v; }
        let rs = ctx.props.chips().row_spacing;
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, &ff("Row Spacing"), Some(("row_spacing", VarType::Double)), rs, false) { ctx.props.chips_mut().row_spacing = v; }
        lay.next(ROW);
        let current = ctx.props.chips().alignment.clone();
        let labels: Vec<&str> = ALIGNMENTS.iter().map(|(l, _)| *l).collect();
        let at = labels.iter().position(|l| *l == current).unwrap_or(0);
        let names: Vec<String> = labels.iter().map(|l| ff(l)).collect();
        let shown: Vec<&str> = names.iter().map(String::as_str).collect();
        if let Some(i) = b::list_row(ui, lay, ctx, &ff("Alignment"), None, &shown, at) { ctx.props.chips_mut().alignment = labels[i].into(); }
    });
}
fn disable(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut on = ctx.props.chips().disabled;
    super::form_b::switch_section(ui, ctx, &ff("Disable"), "disabled", &mut on, |ui, ctx, top| {
        let mut lay = super::fine::Lay::new(ui);
        lay.y = top + 2.0;
        let mut c = crate::editor::property::widget_specs::spec_color(ctx.props, "disabled_color", ColorRef::None);
        if super::form_b::color(ui, &lay, ctx, lay.x, &ff("Disabled Color"), Some(("disabled_color", VarType::Color)), &mut c) { crate::editor::property::widget_specs::set_spec_color(ctx.props, "disabled_color", &c); }
        lay.next(super::fine::ROW);
        lay.y - top + 1.0
    });
    if on != ctx.props.chips().disabled { ctx.props.chips_mut().disabled = on; }
}
fn chip_style(ui: &mut Ui, ctx: &mut PanelCtx, selected: bool) {
    use super::fine::{HALF, ROW};
    use super::form_b as b;
    let [kc, ki, ks, ke, kb, kw] = chip_keys(selected);
    ui.push_id(("chip-style", selected), |ui| super::fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        let mut chips = ctx.props.chips().clone();
        let mut fill = ctx.props.fill().clone();
        let look = if selected { &mut chips.selected } else { &mut chips.unselected };
        if selected { b::color(ui, lay, ctx, lay.x, &ff("Color"), Some((kc, VarType::Color)), &mut fill); }
        else { b::color(ui, lay, ctx, lay.x, &ff("Color"), Some((kc, VarType::Color)), &mut look.color); }
        b::color(ui, lay, ctx, r, &ff("Icon Color"), Some((ki, VarType::Color)), &mut look.icon_color);
        lay.next(ROW);
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Icon Size"), Some((ks, VarType::Double)), look.icon_size, false) { look.icon_size = v; }
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, &ff("Elevation"), Some((ke, VarType::Double)), Some(look.elevation), false) { look.elevation = v.unwrap_or(0.0); }
        lay.next(ROW);
        b::color(ui, lay, ctx, lay.x, &ff("Border Color"), Some((kb, VarType::Color)), &mut look.border_color);
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, &ff("Border Width"), Some((kw, VarType::Double)), look.border_width, false) { look.border_width = v; }
        lay.next(ROW);
        let mut tmp = crate::core::model::WidgetProps::default();
        *tmp.radius_mut() = look.radius;
        let mut none = Default::default();
        b::apart(ui, ctx, if selected { 5 } else { 6 }, &mut tmp, &mut none, |ui, ctx| b::radius(ui, lay, ctx));
        look.radius = tmp.radius();
        let mut pad = look.padding;
        if b::padding(ui, lay, ctx, &[ff("Label").as_str(), ff("Padding").as_str()], if selected { "chip-pad-sel" } else { "chip-pad-unsel" }, &mut pad) { look.padding = pad; }
        lay.space(-10.0);
        if selected && fill != *ctx.props.fill() { *ctx.props.fill_mut() = fill; }
        if chips != *ctx.props.chips() { *ctx.props.chips_mut() = chips; }
    }));
}
fn chip_text(ui: &mut Ui, ctx: &mut PanelCtx, selected: bool) {
    let mut chips = ctx.props.chips().clone();
    let look = if selected { &mut chips.selected.text } else { &mut chips.unselected.text };
    let mut tmp = super::text_rows::look_props(look);
    let default = if selected { "Info" } else { "Secondary Text" };
    let mut bindings = Default::default();
    super::form_b::apart(ui, ctx, if selected { 3 } else { 4 }, &mut tmp, &mut bindings, |ui, ctx| {
        super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: true, color: default }));
    });
    super::text_rows::set_look(look, &tmp);
    if chips != *ctx.props.chips() { *ctx.props.chips_mut() = chips; }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::geom::{Alignment, Constraints, Edges};
    use crate::render::layout::prim::{forms::ChipSpec, Prim, TextOverflow};
    use crate::render::layout::tree::{Border, BorderSide, Decoration, DecorationPosition, Paint};
    let whole = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let d = whole.find(Gen::new(cx.project).names.choice_chips).unwrap_or(whole);
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    let rt = f::rt_val(cx, n);
    let picked: Vec<usize> = match rt {
        Some(v) if v.sel.is_some() => v.sel.into_iter().collect(),
        Some(v) if !v.multi.is_empty() => v.multi.clone(),
        _ => {
            let initial = d.get("initiallySelected").and_then(|v| f::dart_texts(cx, v)).unwrap_or_default();
            if initial.is_empty() && !cx.preview() { vec![0] } else { options.iter().enumerate().filter(|(_, o)| initial.contains(o)).map(|(i, _)| i).collect() }
        }
    };
    let selected_style = d.call("selectedChipStyle").unwrap_or_default();
    let unselected_style = d.call("unselectedChipStyle").unwrap_or_default();
    let min = if f::tap_target_padded(cx) { 48.0 } else { 0.0 };
    let mut chips = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let on = picked.contains(&i);
        let style = if on { &selected_style } else { &unselected_style };
        let span = crate::render::layout::style::dart_span(cx, style.get("textStyle").unwrap_or(""), o.clone(), crate::render::layout::style::LABEL_LARGE);
        let label = f::text(cx, span, crate::render::layout::text::TextAlign::Start, Some(1), false, TextOverflow::Fade);
        let label_padding = style.get("labelPadding").and_then(f::dart_edges).unwrap_or(Edges::ltrb(8.0, 0.0, 8.0, 0.0));
        let chip = compose::single(&mut cx.tree, Prim::Chip(ChipSpec { padding: Edges::all(8.0), label_padding, density_dy: 0.0 }), Some(label), "ChoiceChip");
        let side = style.get("borderColor").and_then(|c| crate::render::layout::style::dart_color(cx, c)).map(|c| BorderSide::solid(style.num("borderWidth").unwrap_or(1.0), c));
        let fill = if on { selected_style.get("backgroundColor") } else { unselected_style.get("backgroundColor") };
        let decoration = Decoration {
            color: fill.and_then(|c| crate::render::layout::style::dart_color(cx, c)),
            border: side.map(|s| Border { left: s, top: s, right: s, bottom: s }),
            border_radius: Some(style.get("borderRadius").and_then(f::dart_radius).unwrap_or([8.0; 4])),
            ..Decoration::default()
        };
        let inset = compose::padding(&mut cx.tree, Edges::all(side.map_or(1.0, |s| s.width)), Some(chip));
        let ink = compose::proxy(&mut cx.tree, Paint::Decoration(decoration, DecorationPosition::Background), Some(inset), "Ink");
        let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(ink));
        let chip = compose::constrained_box(&mut cx.tree, Constraints::new(min, f64::INFINITY, min, f64::INFINITY), Some(centered));
        cx.part(n.id, chip);
        chips.push(chip);
    }
    f::wrap(cx, false, d.get("alignment").unwrap_or(""), d.num("chipSpacing").unwrap_or(8.0), d.num("rowSpacing").unwrap_or(8.0), &chips)
}
