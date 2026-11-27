pub(crate) use crate::widget::tab_bar::*;
use crate::studio::{LUCIDE_ROTATE_CW, LUCIDE_SCAN, LUCIDE_SQUARE, MUTED, PANEL2, TEXT};
use crate::core::model::{ColorRef, Kind, Node, TabBarStyle, TextAlignment, TextOverflowMode, Theme, VarType};
use crate::editor::property::{color_chip, color_field, dropdown, font_weight_label, lucide_text, number_box, optional_box, padding_editor, padding_editor_labeled, row, seg_bar, style_combo, sub_section, switch_line, toggle, value_box};
use egui::{Align2, Color32, FontId, RichText, Sense, Ui, vec2};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::TabBar, panel: &[], sections: &SECTIONS, build: Some(build) };
pub(crate) static TAB: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Tab, panel: &[], sections: &TAB_SECTIONS, build: None };

static SECTIONS: [Section; 3] = [
    Section::Titled("Label Properties", "label padding selected unselected color style", &[Row::Editor(Editor::Custom(crate::editor::property::layout_props::tab_label_properties))]),
    Section::Titled("Tab Properties", "tab bar style indicator button toggle fill border radius elevation margin", &[Row::Editor(Editor::Custom(crate::editor::property::layout_props::tab_properties))]),
    Section::Titled("General Properties", "initial index position scrollable alignment margin swiping keep alive", &[Row::Editor(Editor::Custom(crate::editor::property::layout_props::tab_general_properties))]),
];
static TAB_SECTIONS: [Section; 2] = [
    Section::Titled("Label", "label text style", &[Row::Editor(Editor::Custom(tab_label))]),
    Section::Titled("Icon", "icon size color align horizontally margin", &[Row::Editor(Editor::Custom(tab_icon))]),
];
pub fn active_tab(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    let Some(n) = editor.selected_node() else { return };
    let labels: Vec<String> = crate::core::model::tab_bar_parts(n).0.iter().map(|t| t.props.text().clone()).collect();
    let mut active = n.props.tab_bar().active.min(labels.len().saturating_sub(1));
    let mut add = false;
    if let Some(i) = crate::editor::property::layout_props::active_tab(ui, &labels, active) {
        if i == labels.len() { add = true; } else { active = i; }
    }
    if let Some(n) = editor.selected_node_mut().as_deref_mut() {
        if add {
            let count = crate::core::model::tab_bar_parts(n).0.len();
            n.children.push(default_tab(count));
            n.children.push(default_tab_page());
            active = count;
        }
        n.props.tab_bar_mut().active = active;
    }
}
fn label_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let mut pad = p.tab_bar().label_padding.unwrap_or([0.0; 4]);
    padding_editor_labeled(ui, Some("Label\nPadding"), &mut pad, &[]);
    if pad != p.tab_bar().label_padding.unwrap_or([0.0; 4]) { p.tab_bar_mut().label_padding = Some(pad); }
    let (mut selected, mut unselected) = (p.color().clone(), p.tab_bar().unselected_label_color.clone());
    ui.columns(2, |cols| {
        crate::core::bindings::row_keyed(&mut cols[0], "Selected Color", id, "color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-sel", id), &mut selected, theme, ColorRef::None));
        crate::core::bindings::row_keyed(&mut cols[1], "Unselected Color", id, "unselected_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-unsel", id), &mut unselected, theme, ColorRef::None));
    });
    if selected != *p.color() { *p.color_mut() = selected; }
    if unselected != p.tab_bar().unselected_label_color { p.tab_bar_mut().unselected_label_color = unselected; }
    if sub_section(ui, "", "Label Style") {
        let (mut style, mut font_size, mut align, mut overflow, mut b) = (p.style().clone(), p.font_size(), p.text_align(), p.text_overflow(), p.button().clone());
        let mut weight = if p.bold() { 600 } else if b.font_weight == 400 { theme_weight(theme, &style) } else { b.font_weight };
        let before = weight;
        label_style(ui, ("tb-label", id), theme, &mut style, &mut b.font_family, &mut weight, &mut font_size,
            &mut b.line_height, &mut b.letter_spacing, &mut align, &mut b.text_shadows, &mut overflow,
            Some((id, &mut *bindings, choices, ["font_size", "line_height", "letter_spacing"])));
        if weight != before { *p.bold_mut() = false; b.font_weight = weight; }
        if style != *p.style() { *p.style_mut() = style; }
        if font_size != p.font_size() { *p.font_size_mut() = font_size; }
        if align != p.text_align() { *p.text_align_mut() = align; }
        if overflow != p.text_overflow() { *p.text_overflow_mut() = overflow; }
        if b != *p.button() { *p.button_mut() = b; }
    }
    switch_line(ui, "Custom Unselected Label Style", false, &mut p.tab_bar_mut().custom_unselected_style);
    if p.tab_bar().custom_unselected_style && sub_section(ui, "", "Unselected Label Style") {
        let t = p.tab_bar_mut();
        let mut weight = if t.unselected_weight == 0 { theme_weight(theme, &t.unselected_style) } else { t.unselected_weight };
        let before = weight;
        label_style(ui, ("tb-unlabel", id), theme, &mut t.unselected_style, &mut t.unselected_family, &mut weight, &mut t.unselected_size,
            &mut t.unselected_line_height, &mut t.unselected_letter_spacing, &mut t.unselected_align, &mut t.unselected_shadows, &mut t.unselected_overflow,
            Some((id, &mut *bindings, choices, ["unselected_size", "unselected_line_height", "unselected_letter_spacing"])));
        if weight != before { t.unselected_weight = weight; }
    }
}
fn tab_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let t = ctx.props.tab_bar_mut();
    ui.label(RichText::new("Tab Bar Style").color(MUTED).size(12.5))
        .on_hover_text("Appearance properties for the tabs that tells the user which tab is selected/unselected.");
    dropdown(ui, t.style.label(), |ui| {
        for style in TabBarStyle::ALL {
            if ui.selectable_label(t.style == style, style.label()).clicked() { t.style = style; ui.close(); }
        }
    });
    if t.style == TabBarStyle::Indicator {
        ui.columns(2, |cols| {
            crate::core::bindings::row_keyed(&mut cols[0], "Color", id, "indicator_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-ind", id), &mut t.indicator_color, theme, ColorRef::None));
            crate::core::bindings::row_keyed(&mut cols[1], "Weight", id, "indicator_weight", VarType::Double, bindings, choices, |ui| {
                let mut weight = (t.indicator_weight > 0.0).then_some(t.indicator_weight);
                optional_box(ui, ("tb-weight", id), &mut weight);
                t.indicator_weight = weight.unwrap_or(0.0);
            });
        });
    } else {
        let toggle_style = t.style == TabBarStyle::ToggleButton;
        row(ui, "Fill Color", |ui| color_field(ui, ("tb-fill", id), &mut t.fill_color, theme, false));
        row(ui, "Idle Fill Color", |ui| color_field(ui, ("tb-ifill", id), &mut t.idle_fill_color, theme, false));
        row(ui, "Border Color", |ui| color_field(ui, ("tb-border", id), &mut t.border_color, theme, false));
        row(ui, if toggle_style { "Div Border Color" } else { "Idle Border Color" }, |ui| color_field(ui, ("tb-iborder", id), &mut t.idle_border_color, theme, false));
        row(ui, "Border Width", |ui| { ui.add(egui::DragValue::new(&mut t.border_width).range(0.0..=20.0)); });
        row(ui, "Border Radius", |ui| { ui.add(egui::DragValue::new(&mut t.border_radius).range(0.0..=100.0)); });
        if !toggle_style {
            row(ui, "Elevation", |ui| { ui.add(egui::DragValue::new(&mut t.elevation).range(0.0..=24.0)); });
            ui.label(RichText::new("Button Margin").color(MUTED).size(12.0));
            padding_editor(ui, &mut t.button_margin, &[]);
        }
    }
}
fn general_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let t = ctx.props.tab_bar_mut();
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::core::bindings::row_keyed(ui, "Initial Tab Index", id, "initial_tab_index", VarType::Integer, bindings, choices, |ui| {
            let mut index = (t.initial_index > 0).then_some(t.initial_index as f32);
            optional_box(ui, ("tb-index", id), &mut index);
            t.initial_index = index.map(|v| v.round().max(0.0) as u32).unwrap_or(0);
        });
    });
    ui.label(RichText::new("Tab Bar Position").color(MUTED).size(12.5));
    dropdown(ui, if t.at_bottom { "Bottom" } else { "Top" }, |ui| {
        for (bottom, label) in [(false, "Top"), (true, "Bottom")] {
            if ui.selectable_label(t.at_bottom == bottom, label).clicked() { t.at_bottom = bottom; ui.close(); }
        }
    });
    switch_line(ui, "Tab Bar Scrollable", false, &mut t.scrollable);
    if t.scrollable {
        row(ui, "Tab Bar Horizontal Alignment", |ui| {
            for (x, label) in [(-1.0, "⇤"), (0.0, "↔"), (1.0, "⇥")] {
                ui.selectable_value(&mut t.alignment, x, label);
            }
        });
    }
    uniform_margin(ui, ("tb-margin", id), "Tab Bar\nMargin", &mut t.padding);
    crate::core::bindings::row_inline(ui, "Prevent Swiping To Switch Tabs", id, "prevent_swipe", VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut t.prevent_swipe).on_hover_text("Whether to prevent switching tabs by swiping left or right on the content in the tab view."); });
    switch_line(ui, "Keep Tab State Alive", false, &mut t.keep_alive).on_hover_text("Whether to keep each tab's state alive when switching tabs instead of (possibly) re-generating the widget every time. This can be useful, for example, if there is an API call or Firestore Query in any of the tabs.");
}
type Bound<'a> = Option<(u64, &'a mut crate::core::bindings::Bindings, &'a [crate::core::bindings::Choice], [&'static str; 3])>;
#[allow(clippy::too_many_arguments)]
fn label_style(ui: &mut Ui, salt: (&str, u64), theme: &Theme, style: &mut String, family: &mut String, weight: &mut u16, size: &mut f32,
    line: &mut f32, spacing: &mut f32, align: &mut TextAlignment, shadows: &mut Vec<[f32; 3]>, overflow: &mut Option<TextOverflowMode>,
    mut bound: Bound) {
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, (salt, "style"), style, theme);
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let shown = if family.is_empty() { "Primary Family".to_string() } else { family.clone() };
    dropdown(ui, &shown, |ui| {
        if ui.selectable_label(family.is_empty(), "Primary Family").clicked() { family.clear(); ui.close(); }
        for name in crate::editor::left::FONTS { if ui.selectable_label(family == name, *name).clicked() { *family = name.to_string(); ui.close(); } }
    });
    ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
    dropdown(ui, &font_weight_label(*weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(weight, w, font_weight_label(w)).clicked() { ui.close(); } }
    });
    let theme_size = theme.styles.iter().find(|s| s.name == *style).map(|s| s.size).unwrap_or(14.0);
    let row = |ui: &mut Ui, label: &str, i: usize, bound: &mut Bound, add: &mut dyn FnMut(&mut Ui)| {
        match bound.as_mut() {
            Some((id, bindings, choices, keys)) => crate::core::bindings::row_keyed(ui, label, *id, keys[i], VarType::Double, bindings, choices, |ui| add(ui)),
            None => { ui.label(RichText::new(label).color(MUTED).size(12.5)); add(ui); }
        }
    };
    ui.columns(2, |cols| {
        let mut shown = if *size > 0.0 { *size } else { theme_size };
        row(&mut cols[0], "Font Size", 0, &mut bound, &mut |ui| { if value_box(ui, (salt, "size"), &mut shown) { *size = shown; } });
    });
    ui.columns(2, |cols| {
        row(&mut cols[0], "Line Height", 1, &mut bound, &mut |ui| { number_box(ui, (salt, "line"), line); });
        row(&mut cols[1], "Letter Spacing", 2, &mut bound, &mut |ui| { number_box(ui, (salt, "spacing"), spacing); });
    });
    ui.label(RichText::new("Text Align").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(132.0, 32.0), |ui| {
        let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
        let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
        let at = aligns.iter().position(|(a, _, _)| *a == *align).unwrap_or(0);
        if let Some(i) = seg_bar(ui, (salt, "align"), &options, at) { *align = aligns[i].0; }
    });
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let mut remove = None;
    for (i, shadow) in shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(MUTED).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { shadows.remove(i); }
    if fullapp_ui::control::add_animated(ui, "Add Shadow", true).clicked() { shadows.push([2.0, 2.0, 4.0]); }
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = overflow.map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(overflow.is_none(), "Unspecified").clicked() { *overflow = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(*overflow == Some(mode), mode.label()).clicked() { *overflow = Some(mode); ui.close(); } }
    });
}
fn uniform_margin(ui: &mut Ui, salt: (&str, u64), label: &str, p: &mut [f32; 4]) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id((salt, "mode"));
    let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(p.iter().any(|v| *v != p[0]));
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(56.0, 34.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(56.0);
            ui.add(egui::Label::new(RichText::new(label).color(MUTED).size(12.5)).wrap());
        });
        egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, value) in [(LUCIDE_SCAN, "Independent Padding", true), (LUCIDE_SQUARE, "Uniform Padding", false)] {
                let on = each == value;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on { TEXT } else { MUTED });
                if resp.on_hover_text(tip).clicked() { each = value; }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text(LUCIDE_ROTATE_CW, 13.0).color(MUTED)).frame(false)).on_hover_text("Reset").clicked() { *p = [0.0; 4]; }
            ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(MUTED)).frame(false)).on_hover_text("Spacing tokens");
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, each));
    if each {
        padding_editor(ui, p, &[]);
    } else {
        ui.horizontal(|ui| {
            let mut all = p[0];
            ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(60.0);
            if ui.add(egui::Slider::new(&mut all, 0.0..=100.0).show_value(false)).changed() { *p = [all.round(); 4]; }
            let mut v = p[0];
            if value_box(ui, (salt, "all"), &mut v) { *p = [v; 4]; }
        });
    }
}
fn tab_label(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    crate::core::bindings::row_keyed(ui, "Text", ctx.id, "text", VarType::String, ctx.bindings, ctx.choices, |ui| { ui.text_edit_singleline(p.text_mut()); });
    if ui.button("Edit Label Style").on_hover_text("You can edit the label style from the TabBar properties. Click here to do so.").clicked() {
        ctx.select_parent = true;
    }
}
fn tab_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    ui.label(RichText::new("Tab icon type, size, and color.").color(MUTED).size(12.0));
    row(ui, "Icon", |ui| {
        let mut has = !p.icon().is_empty();
        if ui.checkbox(&mut has, "").changed() {
            *p.icon_mut() = if has { "add".into() } else { String::new() };
        }
        if has {
            crate::editor::left::icon_combo(ui, &format!("tab-icon{id}"), p.icon_mut());
        }
    });
    if !p.icon().is_empty() {
        row(ui, "Icon Size", |ui| { ui.add(egui::DragValue::new(p.icon_size_mut()).range(4.0..=96.0)); });
        row(ui, "Icon Color", |ui| color_field(ui, ("tab-icon-color", id), p.color_mut(), theme, true));
        row(ui, "Align Horizontally", |ui| { toggle(ui, p.icon_inline_mut()).on_hover_text("By default the icon is rendered above the label. Check this button to align it to the left instead."); });
        ui.label(RichText::new("Icon Margin").color(MUTED).size(12.0));
        padding_editor(ui, &mut p.padding, &[]);
    }
}
pub fn tab_panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    let parent = editor.selected.and_then(|id| editor.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let mut choices = crate::editor::property::inspector::scoped_choices(editor);
    if editor.page().is_none() {
        crate::editor::data::variable_sources::extend_widget_choices(editor.root(), &mut choices);
    }
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::Tab, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &choices, assets: &[], custom_icons: &[],
        spacing_tokens: &[], children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
    super::panel::draw(ui, TAB.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, TAB.sections, &mut ctx);
    let select_parent = ctx.select_parent;
    if n.props.bindings != bindings {
        n.props.bindings = bindings;
    }
    drop(n_part);
    if select_parent {
        editor.selected = parent;
    }
}
fn tab_box(cx: &mut crate::render::layout::BuildCx, bar: &Node, tab: &Node, selected: bool, weight: f64, text_and_icon: bool) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::{Alignment, Axis, Edges, Size};
    use crate::render::layout::prim::{FlexSpec, LeafRule, MainAxisAlignment, MainAxisSize, ParagraphBox, StackSpec, TextOverflow, TextWidthBasis};
    use crate::render::layout::text::ParagraphSpec;
    use crate::render::layout::tree::{Decoration, Paint, Positioned};
    let p = &bar.props;
    let t = p.tab_bar();
    let mut style = p.clone();
    if !selected && t.custom_unselected_style {
        *style.style_mut() = t.unselected_style.clone();
    }
    *style.color_mut() = if selected {
        if *p.color() == ColorRef::None { ColorRef::theme("Primary") } else { p.color().clone() }
    } else {
        t.unselected_label_color.clone()
    };
    let text = crate::render::resolve_text(cx.project, cx.rt, tab.props.text());
    let mut span = crate::render::layout::style::span(cx, &style, text);
    span.letter_spacing = None;
    span.height = None;
    span.leading_distribution = None;
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.text_scale = cx.media.text_scale;
    let label_width = cx.text.shape(&spec).max_intrinsic_width();
    let paragraph = ParagraphBox::new(cx.text, spec, false, TextOverflow::Fade, TextWidthBasis::Parent);
    let text_box = compose::paragraph(&mut cx.tree, paragraph);
    cx.tree.node_mut(text_box).origin.flutter = "Text";
    let tp = &tab.props;
    let icon = (!tp.icon().is_empty()).then(|| compose::leaf(&mut cx.tree, LeafRule::Fixed(Size::square(tp.icon_size() as f64))));
    let margin = Edges::ltrb(tp.padding[0] as f64, tp.padding[1] as f64, tp.padding[2] as f64, tp.padding[3] as f64);
    let (own, own_height) = match icon {
        Some(icon) if tp.icon_inline() => {
            let icon = compose::padding(&mut cx.tree, margin, Some(icon));
            let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), None, Some(text_box));
            let tab = compose::sized_box(&mut cx.tree, None, Some(46.0), Some(centered));
            let spec = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Max, main_axis_alignment: MainAxisAlignment::Center, ..FlexSpec::default() };
            (compose::flex(&mut cx.tree, spec, &[icon, tab]), 46.0)
        }
        Some(icon) => {
            let m = if tp.padding == [0.0; 4] { Edges::ltrb(0.0, 0.0, 0.0, 2.0) } else { margin };
            let icon = compose::padding(&mut cx.tree, m, Some(icon));
            let spec = FlexSpec { direction: Axis::Vertical, main_axis_alignment: MainAxisAlignment::Center, ..FlexSpec::default() };
            let column = compose::flex(&mut cx.tree, spec, &[icon, text_box]);
            let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), None, Some(column));
            (compose::sized_box(&mut cx.tree, None, Some(72.0), Some(centered)), 72.0)
        }
        None => {
            let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), None, Some(text_box));
            (compose::sized_box(&mut cx.tree, None, Some(46.0), Some(centered)), 46.0)
        }
    };
    cx.tree.node_mut(own).origin.flutter = "Tab";
    let mut padding = match &t.label_padding {
        Some(e) => Edges::ltrb(e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64),
        None => Edges::symmetric(16.0, 0.0),
    };
    if text_and_icon && own_height == 46.0 {
        padding = padding.add(Edges::symmetric(0.0, 13.0));
    }
    let padded = compose::padding(&mut cx.tree, padding, Some(own));
    let center = compose::align_factors(&mut cx.tree, Alignment::CENTER, None, Some(1.0), Some(padded));
    let semantics = compose::leaf(&mut cx.tree, LeafRule::Smallest);
    let mut stack_children = vec![center, semantics];
    if selected && t.style == TabBarStyle::Indicator && !material3(cx.project) {
        let d = Decoration { color: Some(cx.color(&t.indicator_color)), ..Default::default() };
        let line = compose::proxy(&mut cx.tree, Paint::Decoration(d, Default::default()), None, "UnderlineTabIndicator");
        let pos = Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(0.0), height: Some(weight), ..Default::default() };
        stack_children.push(compose::positioned(&mut cx.tree, pos, line));
    } else if selected && t.style == TabBarStyle::Indicator {
        let thickness = weight.max(M3_INDICATOR_THICKNESS);
        let d = Decoration { color: Some(cx.color(&t.indicator_color)), border_radius: Some([3.0, 3.0, 0.0, 0.0]), ..Default::default() };
        let line = compose::proxy(&mut cx.tree, Paint::Decoration(d, Default::default()), None, "UnderlineTabIndicator");
        let line = compose::sized_box(&mut cx.tree, Some(label_width), None, Some(line));
        let line = compose::align(&mut cx.tree, Alignment::CENTER, Some(line));
        let pos = Positioned { left: Some(padding.left), right: Some(padding.right), bottom: Some(weight - thickness), height: Some(thickness), ..Default::default() };
        stack_children.push(compose::positioned(&mut cx.tree, pos, line));
    }
    let stack = compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &stack_children);
    let b = if material3(cx.project) || t.style != TabBarStyle::Indicator { compose::padding(&mut cx.tree, Edges::ltrb(0.0, 0.0, 0.0, weight), Some(stack)) } else { stack };
    let b = compose::proxy(&mut cx.tree, Paint::None, Some(b), "InkWell");
    cx.nodes.push(crate::render::layout::build::NodeBoxes {
        id: tab.id, kind: tab.kind, outer: center, placed: center, own, depth: cx.depth, in_component: cx.in_component, parts: Vec::new(),
    });
    b
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::{Alignment, Axis, Edges};
    use crate::render::layout::prim::{FlexSpec, MainAxisSize, ScrollOffset, SliverLayout, StackSpec, ViewportSpec};
    use crate::render::layout::tree::{Decoration, Paint, Positioned};
    let p = &n.props;
    let t = p.tab_bar();
    let (tabs, pages) = crate::core::model::tab_bar_parts(n);
    let count = tabs.len().max(1);
    let shown = if cx.preview() { cx.rt.vals.get(&n.id).and_then(|v| v.sel).unwrap_or(t.initial_index as usize) } else { t.active }.min(count - 1);
    let weight = if t.indicator_weight > 0.0 { t.indicator_weight as f64 } else { 2.0 };
    let text_and_icon = tabs.iter().any(|tab| !tab.props.icon().is_empty() && !tab.props.icon_inline());
    cx.depth += 1;
    let mut tab_boxes = Vec::with_capacity(tabs.len());
    for (i, tab) in tabs.iter().enumerate() {
        let b = tab_box(cx, n, tab, i == shown, weight, text_and_icon);
        tab_boxes.push(if t.scrollable { b } else { compose::expanded(&mut cx.tree, 1, b) });
    }
    cx.depth -= 1;
    let label_bar = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Horizontal, main_axis_size: if t.scrollable { MainAxisSize::Min } else { MainAxisSize::Max }, ..FlexSpec::default() }, &tab_boxes);
    let divider_color = if material3(cx.project) { M3_OUTLINE_VARIANT } else { 0 };
    let divider = compose::proxy(&mut cx.tree, Paint::Decoration(Decoration { color: Some(divider_color), ..Default::default() }, Default::default()), None, "Divider");
    let divider = compose::positioned(&mut cx.tree, Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(0.0), height: Some(1.0), ..Default::default() }, divider);
    let edges = |e: [f32; 4]| Edges::ltrb(e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64);
    let free = StackSpec { clip: false, ..StackSpec::default() };
    let mut bar = if t.scrollable {
        let inner = if t.padding != [0.0; 4] { compose::padding(&mut cx.tree, edges(t.padding), Some(label_bar)) } else { label_bar };
        let scroll = compose::scroll_view(&mut cx.tree, Axis::Horizontal, 0.0, Some(inner));
        let alignment = if t.style != TabBarStyle::Indicator || t.alignment <= -1.0 { Alignment::CENTER_LEFT } else { Alignment::CENTER };
        let align = compose::align_factors(&mut cx.tree, alignment, None, Some(1.0), Some(scroll));
        compose::stack(&mut cx.tree, free, &[divider, align])
    } else {
        let b = compose::stack(&mut cx.tree, free, &[divider, label_bar]);
        if t.padding != [0.0; 4] { compose::padding(&mut cx.tree, edges(t.padding), Some(b)) } else { b }
    };
    cx.tree.node_mut(bar).origin.flutter = "TabBar";
    bar = compose::align(&mut cx.tree, Alignment::new(t.alignment as f64, 0.0), Some(bar));
    let mut page_boxes = Vec::with_capacity(tabs.len());
    for i in 0..tabs.len() {
        page_boxes.push(match pages.get(i) {
            Some(page) => cx.child(page),
            None => compose::container(&mut cx.tree, Default::default()),
        });
    }
    let spec = ViewportSpec { axis: Axis::Horizontal, shrink_wrap: false, padding: Edges::ZERO, sliver: SliverLayout::Fill { fraction: 1.0, pad_ends: true }, offset: ScrollOffset::Page(shown as f64) };
    let view = compose::viewport(&mut cx.tree, spec, &page_boxes, "TabBarView");
    let view = compose::expanded(&mut cx.tree, 1, view);
    let children = if t.at_bottom { [view, bar] } else { [bar, view] };
    compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, ..FlexSpec::default() }, &children)
}
#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project, TabBarStyle, TextAlignment, TextOverflowMode};
    use serde_json::{json, Value};

    #[test]
    fn label_align_and_overflow_say_they_are_not_exported_as_in_the_original() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::TabBar).unwrap();
        for name in ["labelTextAlign", "labelOverflow", "unselectedLabelTextAlign", "unselectedLabelOverflow"] {
            let help = schema["props"][name]["help"].as_str().unwrap();
            assert!(help.contains("as in the original") && help.contains("no effect on the tabs"), "{name}: {help}");
        }
    }

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::TabBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::tab_bar::SPEC.props.len());
        assert_eq!(props["tabBarStyle"]["default"], json!("indicator"));
        assert_eq!(props["tabBarStyle"]["choices"], json!(["indicator", "button", "toggleButton"]));
        assert_eq!(props["labelColor"]["default"], json!("Primary Text"));
        assert_eq!(props["labelColor"]["bindable"], json!("color"));
        assert_eq!(props["unselectedLabelColor"]["default"], json!("Secondary Text"));
        assert_eq!(props["labelPadding"]["default"], Value::Null);
        assert_eq!(props["labelThemeStyle"]["default"], json!("Title Medium"));
        assert_eq!(props["customUnselectedLabelStyle"]["default"], json!(true));
        assert_eq!(props["unselectedLabelThemeStyle"]["default"], json!("Title Medium"));
        assert_eq!(props["unselectedLabelOverflow"]["default"], Value::Null);
        assert_eq!(props["indicatorColor"]["default"], json!("Primary"));
        assert_eq!(props["backgroundColor"]["default"], json!("Accent 1"));
        assert_eq!(props["unselectedBorderColor"]["default"], json!("Alternate"));
        assert_eq!((&props["borderWidth"]["default"], &props["borderRadius"]["default"]), (&json!(2.0), &json!(8.0)));
        assert_eq!(props["buttonMargin"]["default"], json!([8.0, 0.0, 8.0, 0.0]));
        assert_eq!(props["tabBarMargin"]["default"], json!([0.0, 0.0, 0.0, 0.0]));
        assert_eq!(props["tabBarPosition"]["default"], json!("top"));
        assert_eq!(props["initialIndex"]["bindable"], json!("initial_tab_index"));
        assert_eq!(props["preventSwipe"]["bindable"], json!("prevent_swipe"));
        assert_eq!(props["keepAlive"]["default"], json!(false));
        let description = schema["description"].as_str().unwrap();
        for word in ["Tab", "PlaceholderWidget", "TabBar Page", "FullButtonTabBar", "On Tap"] {
            assert!(description.contains(word), "{word}");
        }
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Tab).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::tab_bar::TAB.props.len());
        assert_eq!((&props["text"]["default"], &props["icon"]["default"], &props["iconColor"]["default"]), (&json!("Example Tab"), &json!(""), &Value::Null));
        assert_eq!((&props["alignHorizontally"]["default"], &props["iconMargin"]["default"]), (&json!(false), &json!([0.0, 0.0, 0.0, 0.0])));
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Tabs");
        let bar = Node::new(Kind::TabBar);
        let id = bar.id;
        p.pages[0].root.children.push(bar);
        set(&mut p, id, json!({ "tabBarStyle": "toggleButton", "labelColor": "#123456", "unselectedLabelColor": null, "labelPadding": [4, 2, 4, 2],
            "labelThemeStyle": "Body Large", "labelFontFamily": "Inter", "labelFontWeight": 700, "labelFontSize": 18, "labelLineHeight": 1.5, "labelLetterSpacing": 0.5,
            "labelTextAlign": "center", "labelShadows": [[1, 2, 3]], "labelOverflow": "ellipsis", "labelItalic": true,
            "unselectedLabelThemeStyle": "Label Medium", "unselectedLabelFontFamily": "Roboto", "unselectedLabelFontWeight": 300, "unselectedLabelFontSize": 12,
            "unselectedLabelLineHeight": 1.25, "unselectedLabelLetterSpacing": 1, "unselectedLabelTextAlign": "end", "unselectedLabelShadows": [[0, 1, 2]],
            "unselectedLabelOverflow": "fade", "backgroundColor": "Primary", "unselectedBackgroundColor": "#FF0000", "borderColor": null, "unselectedBorderColor": "Tertiary",
            "borderWidth": 3, "borderRadius": 12, "buttonElevation": 2, "buttonMargin": [1, 2, 3, 4], "tabBarMargin": [8, 0, 8, 4], "initialIndex": 2,
            "tabBarPosition": "bottom", "isScrollable": true, "tabBarAlignment": 1, "preventSwipe": true, "keepAlive": true })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        let t = n.props.tab_bar();
        assert_eq!((t.style, t.at_bottom, t.scrollable, t.alignment, t.initial_index), (TabBarStyle::ToggleButton, true, true, 1.0, 2));
        assert_eq!((t.unselected_label_color.clone(), t.border_color.clone()), (ColorRef::None, ColorRef::None));
        assert_eq!((n.props.text_align(), n.props.text_overflow(), t.unselected_align, t.unselected_overflow),
            (TextAlignment::Center, Some(TextOverflowMode::Ellipsis), TextAlignment::End, Some(TextOverflowMode::Fade)));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["initialIndex: 2,", "child: FullButtonTabBar(", "useToggleButtonStyle: true,", "isScrollable: true,", "labelColor: Color(0xFF123456),",
            "unselectedLabelColor: Colors.transparent,", "labelPadding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),",
            "labelStyle: context.appTextStyles.bodyLarge.override(fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.50, shadows: [Shadow(color: Color(0x40000000), offset: Offset(1.0, 2.0), blurRadius: 3.0)]),",
            "unselectedLabelStyle: context.appTextStyles.labelMedium.override(fontFamily: 'Roboto', fontWeight: FontWeight.w300, fontSize: 12.0, letterSpacing: 1.0, lineHeight: 1.25, shadows: [Shadow(color: Color(0x40000000), offset: Offset(0.0, 1.0), blurRadius: 2.0)]),",
            "backgroundColor: context.appColors.primary,", "unselectedBackgroundColor: Color(0xFFFF0000),", "unselectedBorderColor: context.appColors.tertiary,",
            "borderWidth: 3.0,", "borderRadius: 12.0,", "elevation: 2.0,", "buttonMargin: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0),",
            "padding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 4.0),", "physics: const NeverScrollableScrollPhysics(),", "KeepAliveWidgetWrapper(", "alignment: Alignment(1.0, 0),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(code.find("child: TabBarView(").unwrap() < code.find("child: FullButtonTabBar(").unwrap());
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["tabBarStyle"], &view["props"]["labelPadding"], &view["props"]["tabBarPosition"]), (&json!("toggleButton"), &json!([4.0, 2.0, 4.0, 2.0]), &json!("bottom")));
        assert_eq!((&view["props"]["unselectedLabelColor"], &view["props"]["labelOverflow"]), (&Value::Null, &json!("ellipsis")));
        for stored in ["tab_bar", "button", "color", "style", "font_size", "text_align", "text_overflow", "italic"] {
            assert!(!view["props"].as_object().unwrap().contains_key(stored), "{stored}: {view}");
        }
        set(&mut p, id, json!({ "labelPadding": null, "tabBarStyle": "indicator", "indicatorWeight": 3, "indicatorColor": "Alternate", "isScrollable": true, "tabBarAlignment": -1 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["child: TabBar(", "tabAlignment: TabAlignment.start,", "indicatorColor: context.appColors.alternate,", "indicatorWeight: 3.0,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(!code.contains("labelPadding:"), "{code}");
        for (prop, wrong, message) in [("tabBarStyle", json!("pill"), "\"tabBarStyle\" is one of indicator, button, toggleButton"), ("tabBarPosition", json!("left"), "\"tabBarPosition\" is one of top, bottom"),
            ("labelTextAlign", json!("middle"), "\"labelTextAlign\" is one of start, center, end, justify"), ("initialIndex", json!(-1), "\"initialIndex\" can't be -1"),
            ("unselectedLabelOverflow", json!("cut"), "\"unselectedLabelOverflow\" is one of clip, ellipsis, fade, visible or null")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }

    #[test]
    fn set_props_takes_flutter_names_on_a_tab() {
        let mut p = Project::blank("Tabs");
        let bar = Node::new(Kind::TabBar);
        let tab = bar.children[2].id;
        p.pages[0].root.children.push(bar);
        set(&mut p, tab, json!({ "text": "Inbox", "icon": "inbox", "iconSize": 20, "iconColor": "#123456", "iconMargin": [0, 4, 0, 0] })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("text: 'Inbox',\n") && code.contains("icon: Icon(Icons.inbox, color: Color(0xFF123456), size: 20.0),\n") && code.contains("iconMargin: EdgeInsetsDirectional.fromSTEB(0.0, 4.0, 0.0, 0.0),\n"), "{code}");
        set(&mut p, tab, json!({ "alignHorizontally": true, "iconColor": null })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 4.0, 0.0, 0.0), child: Icon(Icons.inbox, size: 20.0)),\n") && code.contains("Tab(text: 'Inbox',),\n"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(tab).unwrap());
        assert_eq!((&view["props"]["text"], &view["props"]["icon"], &view["props"]["alignHorizontally"], &view["props"]["iconMargin"]),
            (&json!("Inbox"), &json!("inbox"), &json!(true), &json!([0.0, 4.0, 0.0, 0.0])));
        assert!(!view["props"].as_object().unwrap().contains_key("padding") && !view["props"].as_object().unwrap().contains_key("icon_inline"), "{view}");
        let e = set(&mut p, tab, json!({ "iconMargin": 4 })).unwrap_err();
        assert!(e.contains("\"iconMargin\" can't be 4"), "{e}");
    }

    #[test]
    fn letter_spacing_and_bound_initial_index_are_exact() {
        let mut p = Project::blank("Tabs");
        p.app_state.push(crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "9"));
        let mut bar = Node::new(Kind::TabBar);
        bar.props.button_mut().letter_spacing = 0.25;
        bar.props.tab_bar_mut().custom_unselected_style = true;
        bar.props.tab_bar_mut().unselected_letter_spacing = 0.75;
        bar.props.bindings.insert("initial_tab_index".into(), serde_json::from_value(json!({ "source": "AppState", "name": "count", "ty": "Integer" })).unwrap());
        let tabs = crate::core::model::tab_bar_parts(&bar).0.len();
        p.pages[0].root.children.push(bar);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["letterSpacing: 0.25)".to_string(), "letterSpacing: 0.75)".to_string(), format!("initialIndex: (count).toInt().clamp(0, {}),", tabs - 1)] {
            assert!(code.contains(&line), "{line}\n{code}");
        }
    }

    #[test]
    fn the_tab_panel_shows_the_text_variable() {
        use crate::studio::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Panels");
        let bar = Node::new(Kind::TabBar);
        let tab = crate::core::model::tab_bar_parts(&bar).0[0].id;
        project.pages[0].root.children.push(bar);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(tab);
        app.right = RightTab::Properties;
        for _ in 0..3 { crate::gate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]); }
        assert!(ctx.read_response(crate::core::bindings::button_id(tab, "text")).is_some());
    }
}
