//! The properties panel of a widget in the registry: the widget lists its rows (`WidgetSpec::panel`) and the sections
//! after its own (`WidgetSpec::sections`), this draws them. The editors here are shared: the text-like ones by Text
//! (Button's number and colour cells, TextField's text block), the text block by Badge (and the dozen widgets of right::text_block), the icon
//! picker by the icon widgets, the width with its unit by IconButton and CircleImage, the number and colour boxes by
//! every widget; an editor only one widget has is a `Editor::Custom` in that widget's module.

use crate::app::{MUTED, PANEL2, TEXT};
use crate::bindings::{Bindings, Choice};
use crate::model::{ColorRef, Kind, WidgetProps, TextAlignment, TextOverflowMode, Theme, VarType};
use crate::right::{align_grid_keyed, color_chip, dropdown, font_weight_label, number_box, optional_box, radius_rows, size_pair, style_combo, switch_line, toggle, value_box};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Ui};

pub struct PanelCtx<'a> {
    pub kind: Kind,
    pub id: u64,
    pub props: &'a mut WidgetProps,
    pub theme: &'a Theme,
    pub bindings: &'a mut Bindings,
    pub choices: &'a [Choice],
    /// The project's image assets (a background image, an asset image).
    pub assets: &'a [String],
    /// The project's own icons, offered by the icon picker.
    pub custom_icons: &'a [String],
    /// The theme's spacing tokens (name, value), offered by the padding editor.
    pub spacing_tokens: &'a [(String, f32)],
    /// The widget's Additional Properties fields (`inspector.widget_fields`: Main Axis Size of Row / Column / Flex).
    pub fields: &'a mut std::collections::BTreeMap<String, crate::bindings::Input>,
    /// The widget's children (Scrollable refuses an Expanded / Flexible child or a Spacer).
    pub children: &'a [crate::model::Node],
    /// Where a picture chosen from the disk is copied (media::storage_dir of the project).
    pub media_directory: &'a std::path::Path,
    /// The picture the panel imported (added to the project's assets once drawn), or why it couldn't.
    pub imported: Option<Result<String, String>>,
    /// Set when the panel undid a change that would have crashed the layout (the panel then says so).
    pub undone: bool,
    /// The widget's Value Key (`inspector.testing_key`: a RichTextSpan's Testing section).
    pub testing_key: &'a mut String,
    /// The panel's search, which keeps a sub-section open (CountController's Style and Container Properties).
    pub query: &'a str,
    /// The project's components (id, name), offered where a widget places one (a ListView's separator).
    pub components: &'a [(u64, String)],
    /// The widget's backend query scrolls infinitely (a ListView can't be made reorderable then).
    pub paginated: bool,
    /// What holds a Scroll To Index action moving the widget (a ListView's Start at End is locked then).
    pub index_host: Option<&'a str>,
    /// The widget's name as the panel shows it.
    pub name: &'a str,
    /// The number of columns the panel asked for (a PaginatedDataTable's Number of Columns), which the caller gives
    /// the widget's children once the panel is drawn (data_table::resize_table_columns).
    pub columns: Option<usize>,
    /// Set when the panel asks to select the widget's parent (a Tab's "Edit Label Style"), which the caller does once
    /// the panel is drawn.
    pub select_parent: bool,
    /// The variables a condition can name (name, type: the app state, constants, the page's state and environment
    /// values that aren't lists), offered by a ConditionalBuilder's conditions.
    pub vars: &'a [(String, VarType)],
    /// The project's custom code (a Custom Widget's definition and parameters).
    pub custom_code: &'a [crate::sources::SourceFile],
    /// The project's components (a component instance's parameters).
    pub component_definitions: &'a [crate::model::Component],
    /// The values the panel gives a component instance's parameters (`inspector.component_arguments`).
    pub component_arguments: &'a mut std::collections::BTreeMap<String, crate::bindings::Input>,
    /// The custom code file the panel asks to open (a Custom Widget's code), which the caller does once the panel is
    /// drawn.
    pub open_custom: Option<usize>,
    /// The action flow the panel asks to edit (a Custom Widget's callback), which the caller opens once the panel is
    /// drawn.
    pub open_flow: Option<crate::model::Trigger>,
    /// The widget's action flows (a Custom Widget's callbacks: « 1 action configured »).
    pub flows: &'a [crate::model::ActionFlow],
}

pub enum Row {
    /// The label (with ⚙ when it can take a variable), the editor under it (bindings::row).
    Property(&'static str, Editor),
    /// A plain label, with its hover help when there is one, then the editor.
    Labeled(&'static str, &'static str, Editor),
    /// Two cells side by side.
    Columns([Cell; 2]),
    /// A switch on a bool prop: the prop's name, the label, the hover help.
    Switch(&'static str, &'static str, &'static str),
    /// A switch with a bold label (a block's head: "Disable", "Button Hover Style"): the prop's name, the label.
    BoldSwitch(&'static str, &'static str),
    /// "Label ⚙ …… switch" on one line (bindings::row_inline): the label, the binding's key and type, the prop.
    BoundSwitch(&'static str, &'static str, VarType, &'static str),
    /// The ⚙ beside the title of the section being drawn ("Icon Properties ⚙"): its label, key and type.
    TitleBinding(&'static str, &'static str, VarType),
    /// Rows shown only while the test holds.
    When(fn(&WidgetProps) -> bool, &'static [Row]),
    /// An editor drawing its own rows (shadows, a gradient…).
    Editor(Editor),
    Note(&'static str),
    Separator,
    Space(f32),
}

/// A section after the widget's own, in the panel's order.
pub enum Section {
    /// A section with its title (right::section): the title, the words a search finds it by, its rows.
    Titled(&'static str, &'static str, &'static [Row]),
    /// Rows without a title, drawn while there is no search or it matches the words.
    Untitled(&'static str, &'static [Row]),
    /// Rows drawn whatever the search (Button's Disable Options and Hover Style rows, under their switches).
    Always(&'static [Row]),
    /// Sections drawn only while the test holds (a PaginatedDataTable's checkbox colours while rows are selectable).
    When(fn(&WidgetProps) -> bool, &'static [Section]),
}

pub struct Cell {
    pub label: &'static str,
    /// The ⚙ binding: its key and the variable type it takes.
    pub binding: Option<(&'static str, VarType)>,
    /// Drawn as a property row (bindings::row): the label above the editor, and the ⚙ its label names, if any.
    pub property: bool,
    /// The cell stays empty unless this holds.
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

    /// A property row in the cell (bindings::row), with the ⚙ of its label when there is one.
    pub const fn property(label: &'static str, editor: Editor) -> Cell {
        Cell { label, binding: None, property: true, when: None, editor }
    }

    /// An empty cell (the other half of the row stays empty).
    pub const fn none() -> Cell {
        Cell { label: "", binding: None, property: false, when: Some(|_| false), editor: Editor::Custom(|_, _| {}) }
    }

    pub const fn when(mut self, test: fn(&WidgetProps) -> bool) -> Cell {
        self.when = Some(test);
        self
    }
}

pub enum Editor {
    /// The theme text style (style_combo).
    ThemeStyle,
    /// "Primary Family" or one of the editor's fonts.
    FontFamily,
    /// 100–900; an unset weight (400) shows the theme style's.
    FontWeight,
    /// Italic, underline and strikethrough as one bar.
    Styling,
    /// The font size; unset (0) shows the theme style's size and stays unset until changed.
    FontSize,
    /// A number field on a prop of the widget's spec: its name and the field's id.
    Number(&'static str, &'static str),
    /// A whole-number field on a prop of the spec.
    Integer(&'static str, &'static str),
    /// A colour chip on a prop of the spec: its name, the chip's id, the theme colour it shows unset ("" for none).
    Color(&'static str, &'static str, &'static str),
    /// Start / center / end / justify as icons.
    TextAlign,
    /// The text shadows, x / y / blur each, and "Add Shadow".
    Shadows,
    /// A number that may stay unset ("Unset"): the prop's name and the field's id.
    OptionalNumber(&'static str, &'static str),
    /// Text Overflow Replacement: Unspecified, Clip, Ellipsis, Fade, Visible.
    Overflow,
    /// A number that may stay unset, in a box the cell's width, empty while unset (optional_box): the prop's name
    /// and the field's id.
    OptionalBox(&'static str, &'static str),
    /// A number that always shows its value, 0 included, as Dart prints it (value_box): the prop's name and the
    /// field's id.
    Value(&'static str, &'static str),
    /// A dropdown on a choice prop: its name and the choices, each shown as its label (label, value); a value not
    /// listed shows as it is.
    Choice(&'static str, &'static [(&'static str, &'static str)]),
    /// The widget's own Width | Height, each fixed, infinite, in % or unset, with their ⚙ (right::size_pair): a row
    /// of its own (`Row::Editor`), as it draws its labels.
    Size,
    /// X and Y fields, reset and the 3×3 grid on `align`, the children's alignment (right::align_grid).
    AlignGrid,
    /// "Border Radius": the corner editor on `radius` (each corner in spec "radii") with ⚙ in each corner
    /// (right::radius_rows; Container, Card, Button): a row of its own (`Row::Editor`), with the editor's id.
    Radius(&'static str),
    /// A one-line text field the row's width, 30 high, on a text prop: its name.
    TextLine(&'static str),
    /// The text block many widgets share (right::text_block: Theme Text Style, Font Family, Font Weight, Font Size |
    /// Text Color, Line Height | Letter Spacing, Text Align, Shadows, Text Overflow Replacement): a row of its own.
    TextBlock,
    /// The icon picker on a prop holding an icon's name: its name and the picker's id (not in a ⚙ cell).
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
                crate::bindings::row(ui, label, kind, id, bindings, choices, |ui| edit(ui, editor, kind, id, &mut rest));
            }
            Row::Labeled(label, help, editor) => {
                let response = ui.label(RichText::new(*label).color(MUTED).size(12.5));
                if !help.is_empty() {
                    response.on_hover_text(*help);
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
                            crate::bindings::row(col, cell.label, kind, id, bindings, choices, |ui| edit(ui, &cell.editor, kind, id, &mut rest));
                            continue;
                        }
                        match cell.binding {
                            Some((key, ty)) => {
                                let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
                                let bindings = &mut *ctx.bindings;
                                let mut rest = PanelRest { props: &mut *ctx.props, theme: ctx.theme };
                                crate::bindings::row_keyed(col, cell.label, id, key, ty, bindings, choices, |ui| edit(ui, &cell.editor, kind, id, &mut rest));
                            }
                            None => {
                                col.label(RichText::new(cell.label).color(MUTED).size(12.5));
                                edit_ctx(col, &cell.editor, ctx);
                            }
                        }
                    }
                });
            }
            Row::Switch(prop, label, help) => {
                let mut on = get(ctx.kind, ctx.props, prop).as_bool().unwrap_or(false);
                let response = switch_line(ui, label, false, &mut on);
                if !help.is_empty() {
                    response.on_hover_text(*help);
                }
                set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(on));
            }
            Row::BoldSwitch(prop, label) => {
                let mut on = get(ctx.kind, ctx.props, prop).as_bool().unwrap_or(false);
                switch_line(ui, label, true, &mut on);
                set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(on));
            }
            Row::BoundSwitch(label, key, ty, prop) => {
                let mut on = get(ctx.kind, ctx.props, prop).as_bool().unwrap_or(false);
                crate::bindings::row_inline(ui, label, ctx.id, key, *ty, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut on); });
                set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(on));
            }
            Row::TitleBinding(label, key, ty) => {
                if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("section_head"))) {
                    let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
                    crate::bindings::variable_button_at(ui, at, label, ctx.id, key, *ty, ctx.bindings, ctx.choices);
                }
            }
            Row::When(test, rows) => {
                if test(ctx.props) {
                    draw(ui, rows, ctx);
                }
            }
            Row::Editor(editor) => edit_ctx(ui, editor, ctx),
            Row::Note(text) => {
                ui.label(RichText::new(*text).color(MUTED).size(11.0));
            }
            Row::Separator => {
                ui.separator();
            }
            Row::Space(space) => ui.add_space(*space),
        }
    }
}

/// The widget's width as a size with ⚙ (on `width`), PX | % (spec "width_unit") and ∞, which isn't kept: IconButton's
/// Button Size, CircleImage's Diameter. `salt` is the cell's id.
pub fn width_cell(ui: &mut Ui, ctx: &mut PanelCtx, salt: &'static str, label: &'static str) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let mut size = Some(p.width);
    let mut percent = p.spec.get("width_unit").is_some_and(|u| u == "%");
    if crate::right::size_cell(ui, (salt, id), label, &mut size, &mut percent, |ui| crate::bindings::variable_button(ui, label, id, "width", VarType::Double, b, ch)) {
        if let Some(v) = size.filter(|v| v.is_finite()) { p.width = v; }
        if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
    }
}

/// The sections after the widget's own, `q` the panel's search.
pub fn draw_sections(ui: &mut Ui, q: &str, sections: &[Section], ctx: &mut PanelCtx) {
    for section in sections {
        match section {
            Section::Titled(title, words, rows) => crate::right::section(ui, q, title, words, |ui| draw(ui, rows, ctx)),
            Section::Untitled(words, rows) => {
                if crate::right::matches_query(q, words) {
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

/// What an editor inside a binding row may touch (the bindings are the row's).
struct PanelRest<'a> {
    props: &'a mut WidgetProps,
    theme: &'a Theme,
}

fn edit_ctx(ui: &mut Ui, editor: &Editor, ctx: &mut PanelCtx) {
    match editor {
        Editor::Custom(f) => return f(ui, ctx),
        Editor::Size => return size_pair(ui, ctx.kind, ctx.id, ctx.props, ctx.bindings, ctx.choices),
        Editor::Radius(salt) => return radius_rows(ui, (salt, ctx.id), ctx.id, ctx.props, ctx.bindings, ctx.choices),
        Editor::TextBlock => return crate::right::text_block(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, None),
        Editor::Icon(prop, salt) => {
            let before = get(ctx.kind, ctx.props, prop).as_str().unwrap_or_default().to_string();
            let mut icon = before.clone();
            crate::icon_picker::button(ui, (*salt, ctx.id), &mut icon, ctx.custom_icons);
            if icon != before { set_if_changed(ctx.kind, ctx.props, prop, serde_json::json!(icon)); }
            return;
        }
        _ => {}
    }
    let (kind, id) = (ctx.kind, ctx.id);
    edit(ui, editor, kind, id, &mut PanelRest { props: &mut *ctx.props, theme: ctx.theme });
}

/// A prop's value through the widget's spec (crate::widgets).
pub(crate) fn get(kind: Kind, p: &WidgetProps, prop: &str) -> serde_json::Value {
    super::spec(kind).and_then(|s| s.props.iter().find(|x| x.name == prop)).map(|x| (x.get)(p)).unwrap_or_default()
}

/// Set a prop through the spec, only when the value changed (setters may do more than store it).
pub(crate) fn set_if_changed(kind: Kind, p: &mut WidgetProps, prop: &str, value: serde_json::Value) {
    if get(kind, p, prop) == value {
        return;
    }
    if let Some(spec) = super::spec(kind).and_then(|s| s.props.iter().find(|x| x.name == prop)) {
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
            let family = if b.font_family.is_empty() { "Primary Family".to_string() } else { b.font_family.clone() };
            dropdown(ui, &family, |ui| {
                if ui.selectable_label(b.font_family.is_empty(), "Primary Family").clicked() { b.font_family.clear(); ui.close(); }
                for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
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
            egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.horizontal(|ui| {
                    // Edited as copies (three of the kind's values at once), written back when changed.
                    let (mut italic, mut underline, mut strikethrough) = (p.italic(), p.underline(), p.button().strikethrough);
                    for (glyph, tip, value) in [('\u{e0fb}', "Italic", &mut italic), ('\u{e19a}', "Underline", &mut underline), ('\u{e177}', "Strikethrough", &mut strikethrough)] {
                        let on = *value;
                        let (r, resp) = ui.allocate_exact_size(vec2(32.0, 26.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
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
            let before = super::color_from(prop, get(kind, p, prop)).unwrap_or(ColorRef::None);
            let mut color = before.clone();
            color_chip(ui, (*salt, id), &mut color, theme, if default.is_empty() { ColorRef::None } else { ColorRef::theme(default) });
            if color != before { set_if_changed(kind, p, prop, super::color_value(&color)); }
        }
        Editor::TextAlign => {
            egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (a, glyph, tip) in [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")] {
                        let on = p.text_align() == a;
                        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x2C, 0x2E, 0x34)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                        if resp.on_hover_text(tip).clicked() { *p.text_align_mut() = a; }
                    }
                });
            });
        }
        Editor::Shadows => {
            let b = p.button_mut();
            ui.label(RichText::new("Shadows").strong().size(13.0));
            let mut remove = None;
            for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    for (k, label) in ["x", "y", "blur"].iter().enumerate() {
                        ui.label(RichText::new(*label).color(MUTED).size(11.0));
                        ui.add(egui::DragValue::new(&mut shadow[k]).range(if k == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
                    }
                    if ui.small_button("×").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { b.text_shadows.remove(i); }
            if crate::control::outlined_button(ui, Some('\u{e13d}'), "Add Shadow", 30.0).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
        }
        Editor::OptionalNumber(prop, salt) => {
            // DoubleValueProperty with no starting value (0x24bbdb0): empty until typed.
            let key = egui::Id::new((*salt, id));
            let current = get(kind, p, prop).as_f64();
            let mut text = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| current.map(crate::shaders::dart_double).unwrap_or_default());
            if ui.add(egui::TextEdit::singleline(&mut text).hint_text("Unset").desired_width(80.0)).changed() {
                let value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
                set_if_changed(kind, p, prop, serde_json::json!(value));
            }
            ui.data_mut(|d| d.insert_temp(key, text));
        }
        Editor::Overflow => {
            let shown = p.text_overflow().map(|m| m.label()).unwrap_or("Unspecified");
            dropdown(ui, shown, |ui| {
                if ui.selectable_label(p.text_overflow().is_none(), "Unspecified").clicked() { *p.text_overflow_mut() = None; ui.close(); }
                for mode in TextOverflowMode::ALL {
                    if ui.selectable_label(p.text_overflow() == Some(mode), mode.label()).clicked() { *p.text_overflow_mut() = Some(mode); ui.close(); }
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
            let shown = choices.iter().find(|(_, value)| *value == current).map_or(current.as_str(), |(label, _)| *label);
            let mut picked = None;
            dropdown(ui, shown, |ui| {
                for (label, value) in choices.iter() { if ui.selectable_label(current == *value, *label).clicked() { picked = Some(*value); ui.close(); } }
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

/// A widget's spec rows (widget_specs.rs, `WidgetProps::spec`), all of them, as right::spec_ui draws them: the section of
/// the widgets whose settings are only rows (MouseRegion, Draggable, SwipeableStack, FlippableCard).
pub fn spec_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::spec_ui(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}
