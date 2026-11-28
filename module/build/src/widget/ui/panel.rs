use crate::editor::tone::ff;
use fullapp_theme::{color, Role};
use crate::core::bindings::{Bindings, Choice};
use crate::core::model::{ColorRef, Kind, TextAlignment, TextOverflowMode, Theme, VarType, WidgetProps};
use crate::editor::property::{align_grid_keyed, color_chip, dropdown, font_weight_label, number_box, optional_box, radius_rows, size_pair, style_combo, switch_line, toggle, value_box};
use egui::{Align2, FontId, RichText, Sense, Ui, vec2};

pub struct PanelCtx<'a> {
    pub kind: Kind,
    pub id: u64,
    pub props: &'a mut WidgetProps,
    pub theme: &'a Theme,
    pub bindings: &'a mut Bindings,
    pub choices: &'a [Choice],
    pub assets: &'a [String],
    pub custom_icons: &'a [String],
    pub spacing_tokens: &'a [(String, f32)],
    pub children: &'a [crate::core::model::Node],
    pub media_directory: &'a std::path::Path,
    pub imported: Option<Result<String, String>>,
    pub undone: bool,
    pub testing_key: &'a mut String,
    pub query: &'a str,
    pub components: &'a [(u64, String)],
    pub paginated: bool,
    pub index_host: Option<&'a str>,
    pub name: &'a str,
    pub columns: Option<usize>,
    pub select_parent: bool,
    pub vars: &'a [(String, VarType)],
    pub custom_code: &'a [crate::editor::data::sources::SourceFile],
    pub component_definitions: &'a [crate::core::model::Component],
    pub component_arguments: &'a mut std::collections::BTreeMap<String, crate::core::bindings::Input>,
    pub open_custom: Option<usize>,
    pub open_flow: Option<crate::core::model::Trigger>,
    pub flows: &'a [crate::core::model::ActionFlow],
}

impl PanelCtx<'_> {
    pub fn field(&self, key: &str) -> Option<crate::core::bindings::Input> {
        crate::widget::field::read_in(&self.props.spec, self.bindings, key, crate::widget::field::ty(self.kind, key))
    }

    pub fn set_field(&mut self, key: &str, input: crate::core::bindings::Input) {
        crate::widget::field::write_in(&mut self.props.spec, self.bindings, key, input)
    }

    pub fn remove_field(&mut self, key: &str) {
        crate::widget::field::remove_in(&mut self.props.spec, self.bindings, key)
    }

    pub fn fields(&mut self) -> crate::widget::field::FieldsMut<'_> {
        crate::widget::field::FieldsMut { kind: self.kind, spec: &mut self.props.spec, bindings: &mut *self.bindings }
    }
}
pub enum Row {
    Property(&'static str, Editor),
    Labeled(&'static str, &'static str, Editor),
    Columns([Cell; 2]),
    Switch(&'static str, &'static str, &'static str),
    BoldSwitch(&'static str, &'static str),
    BoundSwitch(&'static str, &'static str, VarType, &'static str),
    TitleBinding(&'static str, &'static str, VarType),
    When(fn(&WidgetProps) -> bool, &'static [Row]),
    Editor(Editor),
    Note(&'static str),
    Separator,
    Space(f32),
}
pub enum Section {
    Titled(&'static str, &'static str, &'static [Row]),
    Untitled(&'static str, &'static [Row]),
    Always(&'static [Row]),
    When(fn(&WidgetProps) -> bool, &'static [Section]),
}
pub struct Cell {
    pub label: &'static str,
    pub binding: Option<(&'static str, VarType)>,
    pub property: bool,
    pub when: Option<fn(&WidgetProps) -> bool>,
    pub editor: Editor,
}
impl Cell {
    pub const fn new(label: &'static str, editor: Editor) -> Cell {
        Cell { label, binding: None, property: false, when: None, editor }
    }

    pub const fn bound(label: &'static str, key: &'static str, ty: VarType, editor: Editor) -> Cell {
        Cell { label, binding: Some((key, ty)), property: false, when: None, editor }
    }

    pub const fn property(label: &'static str, editor: Editor) -> Cell {
        Cell { label, binding: None, property: true, when: None, editor }
    }

    pub const fn none() -> Cell {
        Cell { label: "", binding: None, property: false, when: Some(|_| false), editor: Editor::Custom(|_, _| {}) }
    }

    pub const fn when(mut self, test: fn(&WidgetProps) -> bool) -> Cell {
        self.when = Some(test);
        self
    }
}
pub enum Editor {
    ThemeStyle,
    FontFamily,
    FontWeight,
    Styling,
    FontSize,
    Number(&'static str, &'static str),
    Integer(&'static str, &'static str),
    Color(&'static str, &'static str, &'static str),
    TextAlign,
    Shadows,
    OptionalNumber(&'static str, &'static str),
    Overflow,
    OptionalBox(&'static str, &'static str),
    Value(&'static str, &'static str),
    Choice(&'static str, &'static [(&'static str, &'static str)]),
    Size,
    AlignGrid,
    Radius(&'static str),
    TextLine(&'static str),
    TextBlock,
    Icon(&'static str, &'static str),
    Custom(fn(&mut Ui, &mut PanelCtx)),
}
pub fn draw(ui: &mut Ui, rows: &[Row], ctx: &mut PanelCtx) {
    for row in rows {
        match row {
            Row::Property(label, editor) => {
                let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
                let bindings = &mut *ctx.bindings;
                let mut rest = PanelRest { props: &mut *ctx.props, theme: ctx.theme };
                crate::core::bindings::row(ui, label, kind, id, bindings, choices, |ui| edit(ui, editor, kind, id, &mut rest));
            }
            Row::Labeled(label, help, editor) => {
                let response = ui.label(RichText::new(ff(label)).color(color(ui, Role::TextMuted)).size(12.5));
                if !help.is_empty() {
                    response.on_hover_text(ff(help));
                }
                edit_ctx(ui, editor, ctx);
            }
            Row::Columns(cells) => {
                ui.columns(2, |cols| {
                    for (col, cell) in cols.iter_mut().zip(cells) {
                        if cell.when.is_some_and(|test| !test(ctx.props)) {
                            continue;
                        }
                        if cell.property {
                            let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
                            let bindings = &mut *ctx.bindings;
                            let mut rest = PanelRest { props: &mut *ctx.props, theme: ctx.theme };
                            crate::core::bindings::row(col, cell.label, kind, id, bindings, choices, |ui| edit(ui, &cell.editor, kind, id, &mut rest));
                            continue;
                        }
                        match cell.binding {
                            Some((key, ty)) => {
                                let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
                                let bindings = &mut *ctx.bindings;
                                let mut rest = PanelRest { props: &mut *ctx.props, theme: ctx.theme };
                                crate::core::bindings::row_keyed(col, &ff(cell.label), id, key, ty, bindings, choices, |ui| edit(ui, &cell.editor, kind, id, &mut rest));
                            }
                            None => {
                                let tint = color(col, Role::TextMuted);
                                col.label(RichText::new(ff(cell.label)).color(tint).size(12.5));
                                edit_ctx(col, &cell.editor, ctx);
                            }
                        }
                    }
                });
            }
            Row::Switch(prop, label, help) => {
                let mut on = get(ctx.kind, ctx.props, prop).as_bool().unwrap_or(false);
                let response = switch_line(ui, &ff(label), false, &mut on);
                if !help.is_empty() {
                    response.on_hover_text(ff(help));
                }
                set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(on));
            }
            Row::BoldSwitch(prop, label) => {
                let mut on = get(ctx.kind, ctx.props, prop).as_bool().unwrap_or(false);
                switch_line(ui, &ff(label), true, &mut on);
                set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(on));
            }
            Row::BoundSwitch(label, key, ty, prop) => {
                let mut on = get(ctx.kind, ctx.props, prop).as_bool().unwrap_or(false);
                crate::core::bindings::row_inline(ui, &ff(label), ctx.id, key, *ty, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut on); });
                set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(on));
            }
            Row::TitleBinding(label, key, ty) => {
                if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("section_head"))) {
                    let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
                    crate::core::bindings::variable_button_at(ui, at, &ff(label), ctx.id, key, *ty, ctx.bindings, ctx.choices);
                }
            }
            Row::When(test, rows) => {
                if test(ctx.props) {
                    draw(ui, rows, ctx);
                }
            }
            Row::Editor(editor) => edit_ctx(ui, editor, ctx),
            Row::Note(text) => {
                ui.label(RichText::new(ff(text)).color(color(ui, Role::TextMuted)).size(11.0));
            }
            Row::Separator => {
                ui.separator();
            }
            Row::Space(space) => ui.add_space(*space),
        }
    }
}
pub fn width_cell(ui: &mut Ui, ctx: &mut PanelCtx, salt: &'static str, label: &'static str) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let mut size = Some(p.width);
    let mut percent = p.spec.get("width_unit").is_some_and(|u| u == "%");
    if crate::editor::property::size_cell(ui, (salt, id), label, &mut size, &mut percent, |ui| crate::core::bindings::variable_button(ui, label, id, "width", VarType::Double, b, ch)) {
        if let Some(v) = size.filter(|v| v.is_finite()) { p.width = v; }
        if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
    }
}
pub fn draw_sections(ui: &mut Ui, q: &str, sections: &[Section], ctx: &mut PanelCtx) {
    for section in sections {
        match section {
            Section::Titled(title, words, rows) => crate::editor::property::section(ui, q, title, words, |ui| draw(ui, rows, ctx)),
            Section::Untitled(words, rows) => {
                if crate::editor::property::matches_query(q, words) {
                    draw(ui, rows, ctx);
                }
            }
            Section::Always(rows) => draw(ui, rows, ctx),
            Section::When(test, sections) => {
                if test(ctx.props) {
                    draw_sections(ui, q, sections, ctx);
                }
            }
        }
    }
}
struct PanelRest<'a> {
    props: &'a mut WidgetProps,
    theme: &'a Theme,
}
fn edit_ctx(ui: &mut Ui, editor: &Editor, ctx: &mut PanelCtx) {
    match editor {
        Editor::Custom(f) => return f(ui, ctx),
        Editor::Size => return size_pair(ui, ctx.kind, ctx.id, ctx.props, ctx.bindings, ctx.choices),
        Editor::Radius(salt) => return radius_rows(ui, (salt, ctx.id), ctx.id, ctx.props, ctx.bindings, ctx.choices),
        Editor::TextBlock => return crate::editor::property::text_block(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, None),
        Editor::Icon(prop, salt) => {
            let before = get(ctx.kind, ctx.props, prop).as_str().unwrap_or_default().to_string();
            let mut icon = before.clone();
            crate::editor::property::icon_picker::button(ui, (*salt, ctx.id), &mut icon, ctx.custom_icons);
            if icon != before { set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(icon)); }
            return;
        }
        _ => {}
    }
    let (kind, id) = (ctx.kind, ctx.id);
    edit(ui, editor, kind, id, &mut PanelRest { props: &mut *ctx.props, theme: ctx.theme });
}
pub(crate) fn get(kind: Kind, p: &WidgetProps, prop: &str) -> serde_json::Value {
    crate::widget::spec(kind).and_then(|s| s.props.iter().find(|x| x.name == prop)).map(|x| (x.get)(p)).unwrap_or_default()
}
pub(crate) fn set_if_changed(kind: Kind, p: &mut WidgetProps, prop: &str, value: serde_json::Value) {
    if get(kind, p, prop) == value {
        return;
    }
    if let Some(spec) = crate::widget::spec(kind).and_then(|s| s.props.iter().find(|x| x.name == prop)) {
        let _ = (spec.set)(p, value);
    }
}
fn edit(ui: &mut Ui, editor: &Editor, kind: Kind, id: u64, rest: &mut PanelRest) {
    let p = &mut *rest.props;
    let theme = rest.theme;
    match editor {
        Editor::ThemeStyle => style_combo(ui, ("st", id), p.style_mut(), theme),
        Editor::FontFamily => {
            let b = p.button_mut();
            let primary = ff("Primary Family");
            let family = if b.font_family.is_empty() { primary.clone() } else { b.font_family.clone() };
            dropdown(ui, &family, |ui| {
                if ui.selectable_label(b.font_family.is_empty(), primary.as_str()).clicked() { b.font_family.clear(); ui.close(); }
                for name in crate::editor::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
            });
        }
        Editor::FontWeight => {
            let style_def = theme.styles.iter().find(|s| s.name == *p.style());
            let theme_weight = if style_def.is_some_and(|s| s.bold) { 600 } else { 400 };
            let font_weight = p.button().font_weight;
            let shown = if p.bold() { 600 } else if matches!(font_weight, 0 | 400) { theme_weight } else { font_weight };
            let mut weight = shown;
            dropdown(ui, &font_weight_label(shown), |ui| {
                for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(&mut weight, w, font_weight_label(w)).clicked() { ui.close(); } }
            });
            if weight != shown {
                if p.bold() { *p.bold_mut() = false; }
                p.button_mut().font_weight = weight;
            }
        }
        Editor::Styling => {
            egui::Frame::new().fill(color(ui, Role::SurfaceRaised)).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.horizontal(|ui| {
                    let (mut italic, mut underline, mut strikethrough) = (p.italic(), p.underline(), p.button().strikethrough);
                    for (glyph, tip, value) in [('\u{e0fb}', ff("Italic"), &mut italic), ('\u{e19a}', ff("Underline"), &mut underline), ('\u{e177}', ff("Strikethrough"), &mut strikethrough)] {
                        let on = *value;
                        let (r, resp) = ui.allocate_exact_size(vec2(32.0, 26.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, color(ui, Role::SegmentChipPlain)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
                        if resp.on_hover_text(tip).clicked() { *value = !on; }
                    }
                    if italic != p.italic() { *p.italic_mut() = italic; }
                    if underline != p.underline() { *p.underline_mut() = underline; }
                    if strikethrough != p.button().strikethrough { p.button_mut().strikethrough = strikethrough; }
                });
            });
        }
        Editor::FontSize => {
            let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
            let mut shown = if p.font_size() > 0.0 { p.font_size() } else { style_size };
            if number_box(ui, ("font-size", id), &mut shown) && shown != style_size { *p.font_size_mut() = shown; }
        }
        Editor::Number(prop, salt) => {
            let mut value = get(kind, p, prop).as_f64().unwrap_or_default() as f32;
            if number_box(ui, (*salt, id), &mut value) { set_if_changed(kind, p, prop, serde_json::json!(value)); }
        }
        Editor::Integer(prop, salt) => {
            let mut value = get(kind, p, prop).as_u64().unwrap_or_default() as u32;
            if number_box(ui, (*salt, id), &mut value) { set_if_changed(kind, p, prop, serde_json::json!(value)); }
        }
        Editor::Color(prop, salt, default) => {
            let before = crate::widget::color_from(prop, get(kind, p, prop)).unwrap_or(ColorRef::None);
            let mut color = before.clone();
            color_chip(ui, (*salt, id), &mut color, theme, if default.is_empty() { ColorRef::None } else { ColorRef::theme(default) });
            if color != before { set_if_changed(kind, p, prop, crate::widget::color_value(&color)); }
        }
        Editor::TextAlign => {
            egui::Frame::new().fill(color(ui, Role::SurfaceRaised)).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (a, glyph, tip) in [(TextAlignment::Start, '\u{e185}', ff("Left")), (TextAlignment::Center, '\u{e182}', ff("Center")), (TextAlignment::End, '\u{e183}', ff("Right")), (TextAlignment::Justify, '\u{e184}', ff("Justify"))] {
                        let on = p.text_align() == a;
                        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, color(ui, Role::BuildPanelAlignOn)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
                        if resp.on_hover_text(tip).clicked() { *p.text_align_mut() = a; }
                    }
                });
            });
        }
        Editor::Shadows => {
            let b = p.button_mut();
            ui.label(RichText::new(ff("Shadows")).strong().size(13.0));
            let mut remove = None;
            for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    for (k, label) in ["x", "y", "blur"].iter().enumerate() {
                        ui.label(RichText::new(ff(label)).color(color(ui, Role::TextMuted)).size(11.0));
                        ui.add(egui::DragValue::new(&mut shadow[k]).range(if k == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
                    }
                    if ui.small_button("×").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { b.text_shadows.remove(i); }
            if fullapp_ui::control::outlined_button(ui, Some('\u{e13d}'), &ff("Add Shadow"), 30.0).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
        }
        Editor::OptionalNumber(prop, salt) => {
            let key = egui::Id::new((*salt, id));
            let current = get(kind, p, prop).as_f64();
            let mut text = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| current.map(crate::render::shaders::dart_double).unwrap_or_default());
            if ui.add(egui::TextEdit::singleline(&mut text).hint_text(ff("Unset")).desired_width(80.0)).changed() {
                let value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
                set_if_changed(kind, p, prop, serde_json::json!(value));
            }
            ui.data_mut(|d| d.insert_temp(key, text));
        }
        Editor::Overflow => {
            let unspecified = ff("Unspecified");
            let shown = p.text_overflow().map(|m| ff(m.label())).unwrap_or_else(|| unspecified.clone());
            dropdown(ui, &shown, |ui| {
                if ui.selectable_label(p.text_overflow().is_none(), unspecified.as_str()).clicked() { *p.text_overflow_mut() = None; ui.close(); }
                for mode in TextOverflowMode::ALL {
                    if ui.selectable_label(p.text_overflow() == Some(mode), ff(mode.label())).clicked() { *p.text_overflow_mut() = Some(mode); ui.close(); }
                }
            });
        }
        Editor::OptionalBox(prop, salt) => {
            let mut value = get(kind, p, prop).as_f64().map(|v| v as f32);
            optional_box(ui, (*salt, id), &mut value);
            set_if_changed(kind, p, prop, serde_json::json!(value));
        }
        Editor::Value(prop, salt) => {
            let mut value = get(kind, p, prop).as_f64().unwrap_or_default() as f32;
            if value_box(ui, (*salt, id), &mut value) { set_if_changed(kind, p, prop, serde_json::json!(value)); }
        }
        Editor::Choice(prop, choices) => {
            let current = get(kind, p, prop).as_str().unwrap_or_default().to_string();
            let shown = choices.iter().find(|(_, value)| *value == current).map_or(current.clone(), |(label, _)| ff(label));
            let mut picked = None;
            dropdown(ui, &shown, |ui| {
                for (label, value) in choices.iter() { if ui.selectable_label(current == *value, ff(label)).clicked() { picked = Some(*value); ui.close(); } }
            });
            if let Some(value) = picked { set_if_changed(kind, p, prop, serde_json::json!(value)); }
        }
        Editor::AlignGrid => align_grid_keyed(ui, "child-align-dot", p.align_mut()),
        Editor::TextLine(prop) => {
            let mut text = get(kind, p, prop).as_str().unwrap_or_default().to_string();
            if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center)).changed() {
                set_if_changed(kind, p, prop, serde_json::json!(text));
            }
        }
        Editor::Size | Editor::Radius(_) | Editor::TextBlock | Editor::Icon(..) | Editor::Custom(_) => {}
    }
}
pub fn spec_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::editor::property::spec_ui(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}
