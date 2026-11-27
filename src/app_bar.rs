//! The page's AppBar as FlutterFlow 7.2.44 shows it once selected in the Widget Tree
//! (evidence/parite/proprietes/flutterflow/04-appbar): the panel of a widget (head « AppBar », its name, ◇ and the
//! layout button, the tabs Properties / Actions / Animations, the search), its settings (Visibility › Conditional,
//! Background Color, Elevation, Show Default Button, AppBar Behavior, Layout Properties, Title Properties, Background
//! Properties, Additional Flutter Properties), what they show on the canvas and the code they write.
//!
//! The bar's look stays in `model::AppBar` (fill, elevation, back button, heights, centre title); what this panel adds
//! is kept in `AppBar::options` (`Options`), absent from a project saved before and from a bar left as it was made.
//! The title is the bar's Text (crate::app_bar_title): it has its own panel.

use crate::app::*;
use crate::bindings::{Bindings, Choice};
use crate::model::*;
use crate::right::{color_chip, matches_query, section, toggle};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- model

/// What the AppBar's panel sets besides the look `model::AppBar` keeps. Every field is left out of the saved project
/// while it has its default, so a bar saved before reads the same and an unchanged bar is saved as before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    /// The bar's own name (the panel's name field, the Widget Tree's row); empty: « AppBar ».
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Visibility › Conditional: the bar is shown only while the page's binding `VISIBLE` is true.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
    /// AppBar Behavior › Collapsible (SliverAppBar), and its Pinned and Floating.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collapsible: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pinned: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub floating: bool,
    /// Floating's Snap: the bar snaps fully into view as soon as the scroll goes up (SliverAppBar.snap).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub snap: bool,
    /// A collapsible bar's Expanded Height and Collapsed Height (unset: Flutter's).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded_height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapsed_height: Option<f32>,
    /// Layout Properties › Add Bottom Section: its Bottom Height (70.0 when the section is added); None: no section.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom_height: Option<f32>,
    /// The heights given in % of the screen's height (`HEIGHTS` keys), and those set to ∞ (`double.infinity`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub percent: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub infinite: Vec<String>,
    /// Title Properties › Use Flexible Space: the title in a FlexibleSpaceBar, with its Title Padding (unset: Flutter's
    /// 72 at the start and 16 at the bottom, or 16 at the bottom when centred).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub flexible_space: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_padding: Option<[f32; 4]>,
    /// Background Properties › Add Background Widget: « AppBar Background » and its Image, behind the toolbar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Box<Node>>,
    /// Background Properties › Edit in UI Builder: the canvas shows the background alone, to edit it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub edit_background: bool,
    /// Additional Flutter Properties: arguments written into the AppBar's constructor.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub additional: String,
}

impl Options {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

/// The page bindings the bar's ⚙ set (`Page::bindings`).
pub const VISIBLE: &str = "app_bar.visible";
pub const FILL: &str = "app_bar.fill";
pub const ELEVATION: &str = "app_bar.elevation";
pub const BACK_BUTTON: &str = "app_bar.back_button";
pub const BUTTON_COLOR: &str = "app_bar.button_color";
pub const PINNED: &str = "app_bar.pinned";
pub const CENTER_TITLE: &str = "app_bar.center_title";

/// The bar's heights: AppBar Height, Toolbar Height, Expanded Height, Collapsed Height, Bottom Height.
pub const HEIGHTS: [&str; 5] = ["appbar", "toolbar", "expanded", "collapsed", "bottom"];

/// The Bottom Height a new bottom section has (27-bottom-section-on).
pub const BOTTOM_HEIGHT: f32 = 70.0;

/// A height as set: in points, in % of the screen's height, or ∞.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Height { Px(f32), Percent(f32), Infinite }

impl Height {
    /// In points on a screen `screen` high.
    pub fn points(self, screen: f32) -> f32 {
        match self { Height::Px(v) => v, Height::Percent(v) => screen * v / 100.0, Height::Infinite => screen }
    }
    /// As Dart.
    pub fn dart(self) -> String {
        match self {
            Height::Px(v) => crate::codegen::dart_f32(v),
            Height::Percent(v) => format!("MediaQuery.sizeOf(context).height * {}", crate::codegen::dart_f32(v / 100.0)),
            Height::Infinite => "double.infinity".into(),
        }
    }
}

fn slot<'a>(bar: &'a mut AppBar, key: &str) -> &'a mut Option<f32> {
    match key {
        "appbar" => &mut bar.appbar_height,
        "toolbar" => &mut bar.toolbar_height,
        "expanded" => &mut bar.options.expanded_height,
        "collapsed" => &mut bar.options.collapsed_height,
        _ => &mut bar.options.bottom_height,
    }
}

/// The height `key` of the bar, None while unset.
pub fn height(bar: &AppBar, key: &str) -> Option<Height> {
    if bar.options.infinite.iter().any(|k| k == key) { return Some(Height::Infinite); }
    let value = match key {
        "appbar" => bar.appbar_height,
        "toolbar" => bar.toolbar_height,
        "expanded" => bar.options.expanded_height,
        "collapsed" => bar.options.collapsed_height,
        _ => bar.options.bottom_height,
    }?;
    Some(if bar.options.percent.iter().any(|k| k == key) { Height::Percent(value) } else { Height::Px(value) })
}

/// Whether the height `key` is in % (its PX | % switch).
pub fn in_percent(bar: &AppBar, key: &str) -> bool { bar.options.percent.iter().any(|k| k == key) }

fn set_flag(list: &mut Vec<String>, key: &str, on: bool) {
    list.retain(|k| k != key);
    if on { list.push(key.to_string()); }
}

/// Sets the height `key`: a value (None: unset), ∞, and whether it is in %.
pub fn set_height(bar: &mut AppBar, key: &str, value: Option<f32>, infinite: bool, percent: bool) {
    *slot(bar, key) = value.filter(|v| v.is_finite());
    set_flag(&mut bar.options.infinite, key, infinite);
    set_flag(&mut bar.options.percent, key, percent);
}

/// The name the bar goes by (the panel's name field, the Widget Tree's row).
pub fn name(bar: &AppBar) -> &str {
    if bar.options.name.is_empty() { "AppBar" } else { &bar.options.name }
}

/// Add Background Widget: « AppBar Background » holding an Image that fills it, a photo as a new Image has
/// (30-background-widget-on).
pub fn new_background() -> Node {
    let mut image = Node::new(Kind::Image);
    image.props.width_mode = SizeMode::Fill;
    image.props.height_mode = SizeMode::Fill;
    *image.props.radius_mut() = 0.0;
    let mut slot = Node::new(Kind::PlaceholderWidget);
    slot.name = BACKGROUND_NAME.into();
    slot.children.push(image);
    slot
}

/// The background's row in the Widget Tree.
pub const BACKGROUND_NAME: &str = "AppBar Background";

// ---------------------------------------------------------------- panel

/// Whether the panel on the right shows the page's AppBar (its row picked in the Widget Tree).
pub fn selected(app: &FlowApp, ctx: &egui::Context) -> bool {
    app.selected.is_none() && app.page().is_some_and(|pg| pg.app_bar.is_some()
        && crate::right::page_element(ctx, pg.id).as_deref() == Some("AppBar"))
}

/// The AppBar's tabs (07…09-hover-onglet-*): Properties, Actions, Animations.
pub fn tabs() -> Vec<(RightTab, &'static str, &'static str)> {
    vec![(RightTab::Properties, "\u{e924}", "Properties"), (RightTab::Actions, "\u{e906}", "Actions"), (RightTab::Animations, "\u{e13c}", "Animations")]
}

/// The head's name field: the bar's name, kept when it is not « AppBar ».
pub fn rename(app: &mut FlowApp, name: &str) {
    if let Some(bar) = app.page_mut().and_then(|pg| pg.app_bar.as_mut()) {
        bar.options.name = if name == "AppBar" { String::new() } else { name.to_string() };
    }
}

pub fn current_name(app: &FlowApp) -> String {
    app.page().and_then(|pg| pg.app_bar.as_ref()).map(|bar| name(bar).to_string()).unwrap_or_default()
}

const LABEL: f32 = 12.5;
/// What a section ending on a switch takes off before its line (the next title 52 under the switch's label).
const LAST_ROW: f32 = -2.0;
const TIP_WRAP: f32 = 280.0;

fn label_font() -> FontId { FontId::proportional(LABEL) }

/// A label that shows `tip` above it, centred, after the pointer rests on it (13-hover-show-default-button).
fn label(ui: &mut Ui, text: &str, tip: Option<&str>) -> egui::Response {
    let r = ui.add(egui::Label::new(RichText::new(text).color(MUTED).font(label_font())).selectable(false).sense(Sense::click()));
    if let Some(tip) = tip {
        let at = pos2(r.rect.center().x, r.rect.top() - 6.0);
        crate::left::tip_at(ui, &r, tip, at, Align2::CENTER_BOTTOM, TIP_WRAP);
    }
    r
}

/// « Label [⚙] ……… (switch) » on a 34-high row; a click on the label flips the switch too.
#[allow(clippy::too_many_arguments)]
fn switch_row(ui: &mut Ui, text: &str, tip: Option<&str>, var: Option<(u64, &'static str, &mut Bindings, &[Choice])>, on: &mut bool) -> bool {
    switch_row_locked(ui, text, tip, var, on, false)
}

/// switch_row with its switch greyed and fixed when `locked` (the label keeps its colour: 30-background-widget-on).
fn switch_row_locked(ui: &mut Ui, text: &str, tip: Option<&str>, var: Option<(u64, &'static str, &mut Bindings, &[Choice])>, on: &mut bool, locked: bool) -> bool {
    let mut changed = false;
    crate::control::horizontal(ui, 34.0, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let l = label(ui, text, tip);
        let bound = match var {
            Some((id, key, bindings, choices)) => {
                crate::bindings::variable_button(ui, text, id, key, VarType::Boolean, bindings, choices);
                bindings.get(key).cloned()
            }
            None => None,
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(b) = bound {
                ui.label(RichText::new(crate::bindings::describe(&b)).color(ACCENT_HI).size(12.0));
            } else {
                let r = ui.add_enabled_ui(!locked, |ui| toggle(ui, on)).inner;
                r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, !locked, *on, text));
                if r.changed() { changed = true; }
                if l.clicked() && !locked { *on = !*on; changed = true; }
            }
        });
    });
    changed
}

/// « Label [⚙] » above its control.
fn field_label(ui: &mut Ui, text: &str, var: Option<(u64, &'static str, VarType, &mut Bindings, &[Choice])>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        label(ui, text, None);
        if let Some((id, key, ty, bindings, choices)) = var {
            crate::bindings::variable_button(ui, text, id, key, ty, bindings, choices);
        }
    });
}

/// A value bound by its ⚙: FlutterFlow's chip in place of the control.
fn bound_chip(ui: &mut Ui, key: &'static str, ty: VarType, bindings: &mut Bindings) -> bool {
    let Some(b) = bindings.get(key).cloned() else { return false };
    let chip = crate::bindings::chip(ui, key, crate::bindings::type_glyph(b.ty.unwrap_or(ty), false), &crate::bindings::describe(&b), false);
    if chip.removed { bindings.remove(key); }
    true
}

/// One of the bar's heights as the original draws it (01-panneau-haut: « AppBar Height » with PX | % on its row, then
/// a 30-high box with ∞ for those that take it); `tip` on the label (24-hover-expanded-height).
fn height_cell(ui: &mut Ui, bar: &mut AppBar, page: u64, key: &str, text: &str, tip: Option<&str>, infinity: bool) {
    ui.add_space(1.0);
    let top = ui.cursor().min;
    let width = ui.available_width();
    crate::control::horizontal(ui, 21.0, |ui| { label(ui, text, tip); });
    let mut percent = in_percent(bar, key);
    let seg = Rect::from_min_size(pos2(top.x + width - 49.0, top.y + 2.0), vec2(49.0, 21.0));
    ui.painter().rect_filled(seg, 6, PANEL2);
    for (i, (unit, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(seg.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 17.0));
        let on = percent == pct;
        if on { ui.painter().rect_filled(r, 4, Color32::from_rgb(0x11, 0x12, 0x15)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, unit, FontId::new(10.5, crate::render::bold_family()), if on { TEXT } else { MUTED });
        let resp = ui.interact(r, ui.make_persistent_id(("app-bar-unit", page, key, i)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, format!("{text} {unit}")));
        if resp.clicked() && !on { percent = pct; }
    }
    let current = height(bar, key);
    let infinite = current == Some(Height::Infinite);
    let mut value = match current { Some(Height::Px(v) | Height::Percent(v)) => Some(v), _ => None };
    let edit_key = ui.make_persistent_id(("app-bar-height-text", page, key));
    let shown = value.map(|v| crate::shaders::dart_double(v as f64)).unwrap_or_default();
    let mut text_value: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::control::EDITOR_FIELD_BORDER), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(if infinity { 30.0 } else { 6.0 }, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text_value).frame(false).vertical_align(egui::Align::Center).id(edit_key.with("edit")));
    let mut infinite_now = infinite;
    if response.changed() {
        text_value = crate::right::number_text(&text_value);
        value = text_value.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        infinite_now = false;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(edit_key, text_value.clone())); } else { ui.data_mut(|d| d.remove::<String>(edit_key)); }
    if infinity {
        let r = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(r, ui.make_persistent_id(("app-bar-infinity", page, key)), Sense::click());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if infinite_now { TEXT } else { MUTED });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, infinite_now, format!("{text} ∞")));
        if resp.clicked() { infinite_now = !infinite_now; if infinite_now { value = None; } }
    }
    if percent != in_percent(bar, key) || infinite_now != infinite || value != match current { Some(Height::Px(v) | Height::Percent(v)) => Some(v), _ => None } {
        set_height(bar, key, value, infinite_now, percent);
    }
}

/// A number in a 30-high outlined box `width` wide, its text 10 in (01-panneau-haut: Elevation « 2.0 »).
fn number_field(ui: &mut Ui, salt: impl std::hash::Hash, width: f32, value: &mut f32) {
    let key = ui.make_persistent_id(("app-bar-number", salt));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| crate::shaders::dart_double(*value as f64));
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::control::EDITOR_FIELD_BORDER), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(6.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center).id(key.with("edit")));
    if response.changed() {
        text = crate::right::number_text(&text);
        if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v; } }
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

/// The AppBar's Properties tab (01…03-panneau-*).
pub fn properties(app: &mut FlowApp, ui: &mut Ui) {
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let choices = crate::inspector::scoped_choices(app);
    let spacing_tokens: Vec<(String, f32)> = crate::theme::token_rows(&app.project, &crate::project_setting::theme::SPACING).into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.parse::<f32>().ok()?))).collect();
    // Sections read the kind for their ⓘ descriptions (crate::right::section_info).
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), "AppBar".to_string()));
    let Some(pg) = app.page_mut() else { return };
    let page = pg.id;
    let bindings = &mut pg.bindings;
    let Some(bar) = pg.app_bar.as_mut() else { return };
    let mut background_added = false;

    // Visibility: Conditional only (no Responsive, no Opacity for the AppBar).
    section(ui, &q, "Visibility", "conditional", |ui| {
        // Conditional sits 30 under the title (01-panneau-haut: 219 → 249), 7 closer than the other sections' rows.
        ui.add_space(-6.0);
        let mut on = bar.options.conditional;
        if switch_row(ui, "Conditional", None, None, &mut on) {
            bar.options.conditional = on;
            if !on { bindings.remove(VISIBLE); }
        }
        if bar.options.conditional {
            crate::bindings::condition_box(ui, page, VISIBLE, bindings, &choices);
        }
    });

    // Background Color, Elevation, Show Default Button (Default Button Color): a block without a title.
    section(ui, &q, "\0AppBar", "background color elevation show default button color", |ui| {
        // Background Color 48 under Conditional (01-panneau-haut: 249 → 297).
        ui.add_space(1.0);
        if matches_query(&q, "Background Color") || matches_query(&q, "AppBar") {
            field_label(ui, "Background Color", Some((page, FILL, VarType::Color, bindings, &choices)));
            if !bound_chip(ui, FILL, VarType::Color, bindings) {
                ui.add_space(-3.0);
                ui.allocate_ui(vec2(131.0, 30.0), |ui| color_chip(ui, ("app-bar-fill", page), &mut bar.fill, &theme, ColorRef::theme("Primary")));
            }
            ui.add_space(2.0);
        }
        if matches_query(&q, "Elevation") || matches_query(&q, "AppBar") {
            field_label(ui, "Elevation", Some((page, ELEVATION, VarType::Double, bindings, &choices)));
            if !bound_chip(ui, ELEVATION, VarType::Double, bindings) {
                ui.add_space(-2.0);
                number_field(ui, ("app-bar-elevation", page), 131.0, &mut bar.elevation);
            }
            ui.add_space(4.0);
        }
        if matches_query(&q, "Show Default Button") || matches_query(&q, "AppBar") {
            switch_row(ui, "Show Default Button", Some(SHOW_DEFAULT_BUTTON_TIP), Some((page, BACK_BUTTON, bindings, &choices)), &mut bar.back_button);
            if bar.back_button || bindings.contains_key(BACK_BUTTON) {
                field_label(ui, "Default Button Color", Some((page, BUTTON_COLOR, VarType::Color, bindings, &choices)));
                if !bound_chip(ui, BUTTON_COLOR, VarType::Color, bindings) {
                    ui.add_space(-5.0);
                    ui.allocate_ui(vec2(131.0, 30.0), |ui| color_chip(ui, ("app-bar-button", page), &mut bar.button_color, &theme, ColorRef::None));
                }
            }
        }
        // The next title 52 under the last switch's label (01-panneau-haut: 434 → 486), the block's line 2 higher;
        // 54 under Default Button Color's box (20-show-default-button-on).
        ui.add_space(if bar.back_button || bindings.contains_key(BACK_BUTTON) { -7.0 } else { LAST_ROW - 9.0 });
    });

    section(ui, &q, "AppBar Behavior", "collapsible sliverappbar pinned floating", |ui| {
        switch_row(ui, "Collapsible (SliverAppBar)", Some(COLLAPSIBLE_TIP), None, &mut bar.options.collapsible);
        if bar.options.collapsible {
            switch_row(ui, "Pinned", Some(PINNED_TIP), Some((page, PINNED, bindings, &choices)), &mut bar.options.pinned);
            switch_row(ui, "Floating", Some(FLOATING_TIP), None, &mut bar.options.floating);
            if bar.options.floating { switch_row(ui, "Snap", Some(SNAP_TIP), None, &mut bar.options.snap); }
        }
        ui.add_space(LAST_ROW);
    });

    section(ui, &q, "Layout Properties", "appbar height toolbar expanded collapsed bottom section", |ui| {
        if bar.options.collapsible {
            height_cell(ui, bar, page, "expanded", "Expanded Height", Some(EXPANDED_HEIGHT_TIP), true);
            height_cell(ui, bar, page, "collapsed", "Collapsed Height", Some(COLLAPSED_HEIGHT_TIP), true);
        } else {
            height_cell(ui, bar, page, "appbar", "AppBar Height", None, false);
        }
        height_cell(ui, bar, page, "toolbar", "Toolbar Height", None, true);
        let mut bottom = bar.options.bottom_height.is_some() || bar.options.infinite.iter().any(|k| k == "bottom");
        ui.add_space(1.0);
        if switch_row(ui, "Add Bottom Section", None, None, &mut bottom) {
            if bottom { set_height(bar, "bottom", Some(BOTTOM_HEIGHT), false, false); } else { set_height(bar, "bottom", None, false, false); }
        }
        if bottom { height_cell(ui, bar, page, "bottom", "Bottom Height", None, false); }
    });

    section(ui, &q, "Title Properties", "center title use flexible space title padding", |ui| {
        switch_row(ui, "Center Title", None, Some((page, CENTER_TITLE, bindings, &choices)), &mut bar.center_title);
        if switch_row(ui, "Use Flexible Space", None, None, &mut bar.options.flexible_space) && !bar.options.flexible_space {
            bar.options.title_padding = None;
        }
        if bar.options.flexible_space {
            let mut padding = bar.options.title_padding.unwrap_or_else(|| default_title_padding(bar.center_title));
            let before = padding;
            crate::right::padding_editor_labeled(ui, Some("Title\nPadding"), &mut padding, &spacing_tokens);
            if padding != before { bar.options.title_padding = Some(padding); }
        } else {
            ui.add_space(LAST_ROW);
        }
    });

    section(ui, &q, "Background Properties", "add background widget edit in ui builder", |ui| {
        // Once added, the switch stays on and greyed: the background goes by deleting its widget (or undoing).
        let mut on = bar.options.background.is_some();
        if on {
            switch_row_locked(ui, "Add Background Widget", Some(BACKGROUND_TIP), None, &mut on, true);
            switch_row(ui, "Edit in UI Builder", None, None, &mut bar.options.edit_background);
        } else if switch_row(ui, "Add Background Widget", Some(BACKGROUND_TIP), None, &mut on) && on {
            bar.options.background = Some(Box::new(new_background()));
            background_added = true;
        }
        ui.add_space(LAST_ROW);
    });

    section(ui, &q, "Additional Flutter Properties", "flutter", |ui| {
        additional_editor(ui, &mut bar.options.additional);
    });
    let _ = background_added;
}

/// FlexibleSpaceBar's own title padding (left, top, right, bottom): 72 at the start and 16 below, 16 below when centred.
pub fn default_title_padding(centred: bool) -> [f32; 4] {
    if centred { [0.0, 0.0, 0.0, 16.0] } else { [72.0, 0.0, 0.0, 16.0] }
}

/// « AppBar( … ) » with the arguments typed between, as a widget's Additional Flutter Properties.
fn additional_editor(ui: &mut Ui, text: &mut String) {
    let mono = FontId::monospace(12.0);
    egui::Frame::new().fill(Color32::from_rgb(0x14, 0x18, 0x1A)).stroke(Stroke::new(1.0, Color32::from_rgb(0x26, 0x2B, 0x32)))
        .corner_radius(8).inner_margin(egui::Margin { left: 10, right: 10, top: 5, bottom: 5 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("AppBar(").font(mono.clone()).color(Color32::from_rgb(0x2E, 0x81, 0x72)));
        ui.label(RichText::new("  ...").font(mono.clone()).color(Color32::from_rgb(0x8A, 0x8B, 0x8C)));
        ui.add(egui::TextEdit::multiline(text).frame(false).font(mono.clone()).desired_rows(1).desired_width(f32::INFINITY));
        ui.label(RichText::new(")").font(mono).color(Color32::from_rgb(0x2E, 0x81, 0x72)));
    });
}

pub const SHOW_DEFAULT_BUTTON_TIP: &str = "Whether to show the default button (usually a back arrow) if the user can navigate back, or could also be a \"Show Drawer\"/menu icon if you have a Drawer on your page.";
pub const COLLAPSIBLE_TIP: &str = "Whether the AppBar is a SliverAppBar that can collapse/expand as the user scrolls through the page. A SliverAppBar can also have different scroll behaviors than a traditional AppBar.";
pub const PINNED_TIP: &str = "Whether to pin the AppBar to the top of the page, or allow it to disappear as the user scrolls.";
pub const SNAP_TIP: &str = "With Floating: the AppBar snaps fully into view as soon as you start scrolling up, instead of following the scroll.";
pub const FLOATING_TIP: &str = "Whether to make the AppBar \"floating\" so that it reappears as soon as you start scrolling up.";
pub const EXPANDED_HEIGHT_TIP: &str = "The overall expanded height of the SliverAppBar (typically unset). By default this will be the Toolbar height plus the Bottom section height. See those properties for their respective defaults.";
pub const COLLAPSED_HEIGHT_TIP: &str = "The collapsed height of the SliverAppBar toolbar (typically unset). This does not include the Bottom section height. By default this will be just the Toolbar height.";
pub const BACKGROUND_TIP: &str = "Add a background widget to the AppBar that will be stacked behind the Toolbar (leading, title, actions) and the Bottom section. If the AppBar is collapsible (SliverAppBar), it will only show while the AppBar is expanded.";

/// The ⓘ of the AppBar's section titles (16-hover-info-layout, 26-hover-info-behavior).
pub fn section_info(title: &str) -> Option<&'static str> {
    match title {
        "AppBar Behavior" => Some("Configure properties related to how this AppBar should behave."),
        "Layout Properties" => Some("Configure the layout properties of the AppBar."),
        _ => None,
    }
}

/// The Actions tab: the AppBar has no trigger of its own, only Action Blocks (32-onglet-actions).
pub fn actions(app: &mut FlowApp, ui: &mut Ui) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x2E, 0x34, 0x3B)), StrokeKind::Inside);
    let font = FontId::new(13.0, crate::render::bold_family());
    let w = ui.painter().layout_no_wrap("Action Blocks".into(), font.clone(), TEXT).size().x;
    let start = rect.center().x - (w + 22.0) / 2.0;
    ui.painter().text(pos2(start + 7.0, rect.center().y), Align2::CENTER_CENTER, "\u{e914}", FontId::new(14.0, egui::FontFamily::Name("flutterflow-icons".into())), TEXT);
    ui.painter().text(pos2(start + 22.0, rect.center().y), Align2::LEFT_CENTER, "Action Blocks", font, TEXT);
    ui.add_space(12.0);
    crate::right::action_blocks_view(app, ui);
}

/// The Animations tab: « Animations not allowed for AppBar » (33-onglet-animations).
pub fn animations(ui: &mut Ui) {
    ui.add_space(3.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let amber = Color32::from_rgb(0xF5, 0x9E, 0x0B);
    ui.painter().rect(rect, CornerRadius::same(8), Color32::from_rgb(0x26, 0x21, 0x18), Stroke::new(1.0, Color32::from_rgb(0x4A, 0x3A, 0x1C)), StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(20.0, 0.0), Align2::CENTER_CENTER, "\u{e193}", FontId::new(16.0, egui::FontFamily::Name("lucide-light".into())), amber);
    ui.painter().text(rect.left_center() + vec2(38.0, 0.0), Align2::LEFT_CENTER, "Animations not allowed for AppBar", FontId::proportional(13.0), TEXT);
}

/// ◇ « Convert to reusable custom component. »: a component made from the bar (a Container of its colour and height
/// holding its title), its name « AppBarComponent » (then 2, 3…); the page keeps its bar.
pub fn convert_to_component(app: &mut FlowApp) {
    let Some(page) = app.page() else { return };
    let Some(bar) = page.app_bar.as_ref() else { return };
    let mut root = Node::new(Kind::Container);
    root.props.width_mode = SizeMode::Fill;
    root.props.height = height(bar, "toolbar").map(|h| h.points(56.0)).filter(|h| h.is_finite()).unwrap_or(56.0);
    *root.props.fill_mut() = bar.fill.clone();
    root.props.padding = [16.0, 0.0, 16.0, 0.0];
    *root.props.align_mut() = Align9 { x: -1, y: 0 };
    let title = crate::app_bar_title::node(&app.project, bar).map(|t| t.into_owned().cloned_fresh());
    if bar.leading.is_none() && bar.actions.is_empty() {
        root.children.extend(title);
    } else {
        // Its Leading, its title taking the room left, its Actions, in a Row as the toolbar places them.
        let mut row = Node::new(Kind::Row);
        row.props.width_mode = SizeMode::Fill;
        row.children.extend(bar.leading.as_deref().map(Node::cloned_fresh));
        row.children.extend(title.map(|mut t| { t.props.flex = 1; t }));
        row.children.extend(bar.actions.iter().map(Node::cloned_fresh));
        root.children.push(row);
    }
    let name = crate::document_names::unique(&app.project, "AppBarComponent", "Component", false);
    app.project.scope().components.push(Component { id: new_id(), name: name.clone(), root });
    app.toast(format!("Converted the AppBar to {name}"));
}

/// « Save this widget block as a template »: a page template holding the bar alone.
pub fn save_as_template(app: &mut FlowApp) {
    let Some(page) = app.page() else { return };
    let mut template = page.clone();
    template.name = name(page.app_bar.as_ref().expect("selected")).to_string();
    template.root = Node::new(Kind::Column);
    match crate::marketplace::save(&app.project, crate::marketplace::ItemKind::Page, &template.name.clone(), "", crate::marketplace::Content::Page(template)) {
        Ok(name) => app.toast(format!("Saved template {name}")),
        Err(error) => app.toast(error),
    }
}

// ---------------------------------------------------------------- canvas

/// The toolbar's and the bottom section's heights on the canvas, in points: the Toolbar Height (else the AppBar
/// Height, else `default`), a collapsible bar's Expanded Height in place of both, on a screen `screen` high.
pub fn canvas_heights(bar: &AppBar, default: f32, screen: f32) -> (f32, f32) {
    let get = |key: &str| height(bar, key).map(|h| h.points(screen).clamp(0.0, screen.max(0.0)));
    let toolbar = get("toolbar").or_else(|| (!bar.options.collapsible).then(|| get("appbar")).flatten()).unwrap_or(default);
    let bottom = get("bottom").unwrap_or(0.0);
    match get("expanded").filter(|_| bar.options.collapsible) {
        Some(expanded) => (toolbar.min(expanded), (expanded - toolbar).max(0.0)),
        None => (toolbar, bottom),
    }
}

/// Where the title is drawn and how it is aligned: in the toolbar `row` (centred, or at `x` after the leading
/// button), or with Use Flexible Space at the bottom of the bar, inside its Title Padding (29-flexible-space-on).
pub fn title_anchor(bar: &AppBar, row: Rect, whole: Rect, x: f32, s: f32) -> (egui::Pos2, Align2) {
    if bar.options.flexible_space {
        let [left, _, right, bottom] = bar.options.title_padding.unwrap_or_else(|| default_title_padding(bar.center_title));
        let y = whole.bottom() - bottom * s;
        return if bar.center_title { (pos2(whole.center().x + (left - right) * s / 2.0, y), Align2::CENTER_BOTTOM) }
            else { (pos2(whole.left() + left * s, y), Align2::LEFT_BOTTOM) };
    }
    if bar.center_title { (row.center(), Align2::CENTER_CENTER) } else { (pos2(x, row.center().y), Align2::LEFT_CENTER) }
}

/// The background's Image filling the bar (its photo, cover), behind the toolbar.
pub fn paint_background(painter: &egui::Painter, bar: &AppBar, rect: Rect, corners: CornerRadius) {
    let Some(image) = bar.options.background.as_ref().and_then(|b| b.children.first()).filter(|n| n.kind == Kind::Image) else { return };
    let source = if image.props.image_path().is_empty() { crate::widgets::image::sample_photo(&image.props) } else { image.props.image_path().clone() };
    let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    crate::media::paint(&clip, &source, rect, ImageFit::Cover, 0.0);
    let _ = corners;
}

/// The selected bar on the canvas: a 1-point SELECTION_TEAL outline and its name on a tag in its top left corner.
pub fn paint_selection(painter: &egui::Painter, rect: Rect, name: &str) {
    let teal = crate::canvas::SELECTION_TEAL;
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, teal), StrokeKind::Inside);
    let g = painter.layout_no_wrap(name.to_string(), FontId::new(11.5, crate::render::bold_family()), Color32::WHITE);
    let tag = Rect::from_min_size(rect.min, g.size() + vec2(12.0, 2.0));
    painter.rect_filled(tag, CornerRadius { nw: 2, ne: 0, sw: 0, se: 4 }, teal);
    painter.galley(tag.min + vec2(6.0, 1.0), g, Color32::WHITE);
}

// ---------------------------------------------------------------- export

/// What the page's file says of its bar, made in crate::codegen::page: the title's code, the leading button's lines
/// (`leading:` and `iconTheme:`, empty without), and the App Bar settings' toolbar height when they set one.
pub struct Parts<'a> {
    pub title: &'a str,
    pub leading_lines: &'a str,
    pub has_back: bool,
    pub settings_toolbar: Option<f32>,
    /// The Leading widget's code (`AppBar::leading`), the Actions' (`AppBar::actions`) and the Bottom's
    /// (`AppBar::bottom`).
    pub leading: Option<&'a str>,
    pub actions: &'a [String],
    pub bottom: Option<&'a str>,
}

/// The bar as the Scaffold's `appBar:` lines, or, collapsible, as the SliverAppBar of the body's NestedScrollView
/// (the second value: the sliver's lines, and the first empty).
pub fn scaffold_code(project: &Project, page: &Page, ab: &AppBar, parts: &Parts) -> (String, Option<String>) {
    use crate::codegen::{color, dart_f32};
    let o = &ab.options;
    let bound = |key: &str| page.bindings.get(key).map(|b| b.dart(project));
    let mut args: Vec<String> = vec![];
    if o.collapsible {
        args.push(format!("pinned: {}", bound(PINNED).unwrap_or_else(|| o.pinned.to_string())));
        args.push(format!("floating: {}", o.floating));
        // Snap needs Floating (SliverAppBar's assertion).
        if o.snap && o.floating { args.push("snap: true".into()); }
        if let Some(h) = height(ab, "expanded") { args.push(format!("expandedHeight: {}", h.dart())); }
        if let Some(h) = height(ab, "collapsed") { args.push(format!("collapsedHeight: {}", h.dart())); }
    }
    args.push(format!("backgroundColor: {}", bound(FILL).unwrap_or_else(|| color(&ab.fill))));
    args.push(format!("automaticallyImplyLeading: {}", bound(BACK_BUTTON).unwrap_or_else(|| parts.has_back.to_string())));
    let mut lines: Vec<String> = args.iter().map(|a| format!("{a},\n")).collect();
    if let Some(code) = parts.leading { lines.push(format!("leading: {code},\n")); }
    for line in parts.leading_lines.lines() { lines.push(format!("{},\n", line.trim_start().trim_end_matches(','))); }
    let mut rest = vec![];
    if !o.flexible_space { rest.push(format!("title: {}", parts.title)); }
    rest.push(format!("actions: [{}]", parts.actions.iter().map(|a| format!("\n  {},", a.replace('\n', "\n  "))).collect::<String>() + if parts.actions.is_empty() { "" } else { "\n" }));
    let centred = bound(CENTER_TITLE).unwrap_or_else(|| ab.center_title.to_string());
    if o.flexible_space || o.background.is_some() {
        let mut space = vec![];
        if o.flexible_space {
            space.push(format!("title: {}", parts.title));
            space.push(format!("centerTitle: {centred}"));
            if let Some([l, t, r, b]) = o.title_padding {
                space.push(format!("titlePadding: EdgeInsetsDirectional.fromSTEB({}, {}, {}, {})", dart_f32(l), dart_f32(t), dart_f32(r), dart_f32(b)));
            }
        }
        if let Some(image) = o.background.as_ref().and_then(|b| b.children.first()) {
            let mut g = crate::codegen::Gen { page: Some(page.id), ..crate::codegen::Gen::new(project) };
            g.node(image, 0);
            space.push(format!("background: {}", g.out.trim().trim_end_matches(',')));
        }
        if o.flexible_space { space.push("expandedTitleScale: 1.0".into()); }
        rest.push(format!("flexibleSpace: FlexibleSpaceBar(\n{}\n)", space.iter().map(|s| format!("  {},", s.replace('\n', "\n  "))).collect::<Vec<_>>().join("\n")));
    }
    rest.push(format!("centerTitle: {centred}"));
    rest.push(format!("elevation: {}", bound(ELEVATION).unwrap_or_else(|| format!("{:.1}", ab.elevation))));
    let toolbar = height(ab, "toolbar").map(|h| match h { Height::Px(v) => format!("{v:.1}"), h => h.dart() })
        .or_else(|| parts.settings_toolbar.map(|h| format!("{h:.1}")));
    if let Some(h) = toolbar { rest.push(format!("toolbarHeight: {h}")); }
    if let (Some(h), Some(child)) = (height(ab, "bottom").or(Some(Height::Px(BOTTOM_HEIGHT))), parts.bottom) {
        rest.push(format!("bottom: PreferredSize(\n  preferredSize: Size.fromHeight({}),\n  child: {},\n)", h.dart(), child.replace('\n', "\n  ")));
    } else if let Some(h) = height(ab, "bottom") {
        let constant = matches!(h, Height::Px(_));
        rest.push(format!("bottom: {}PreferredSize(\n  preferredSize: Size.fromHeight({}),\n  child: {}SizedBox(),\n)",
            if constant { "const " } else { "" }, h.dart(), if constant { "" } else { "const " }));
    }
    for a in o.additional.lines().map(str::trim).filter(|l| !l.is_empty()) { rest.push(a.trim_end_matches(',').to_string()); }
    lines.extend(rest.iter().map(|a| format!("{a},\n")));
    let indent = |depth: usize| -> String {
        lines.iter().map(|l| l.lines().map(|x| format!("{}{x}\n", " ".repeat(depth))).collect::<String>()).collect::<String>()
    };
    let condition = bound(VISIBLE).filter(|_| o.conditional);
    if o.collapsible {
        let sliver = format!("{}SliverAppBar(\n{}            ),\n", if let Some(c) = &condition { format!("            if ({c})\n            ") } else { "            ".into() }, indent(14));
        return (String::new(), Some(sliver));
    }
    let bar = format!("AppBar(\n{}        )", indent(10));
    let bar = match height(ab, "appbar") {
        Some(h) => {
            let h = match h { Height::Px(v) => format!("{v:.1}"), h => h.dart() };
            format!("PreferredSize(preferredSize: Size.fromHeight({h}), child: {bar})")
        }
        None => bar,
    };
    let bar = match condition {
        Some(c) => format!("{c}\n          ? {bar}\n          : null"),
        None => bar,
    };
    (format!("        appBar: {bar},\n"), None)
}

/// A collapsible bar: whether its header floats (`NestedScrollView.floatHeaderSlivers`).
pub fn floats(ab: &AppBar) -> bool { ab.options.floating }

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        p.pages.push(crate::model::page_from_template("Blank", "SecondPage"));
        p
    }

    fn page_code(p: &Project) -> String { crate::codegen::page_file(p, &p.pages[1]).text }

    /// A bar left as it was made saves as before: no `options` in the project, and an older project reads the same.
    #[test]
    fn an_unchanged_bar_saves_as_before_and_an_older_one_reads_the_same() {
        let p = project();
        let json = crate::model::project_to_json(&p);
        assert!(!json.contains("\"options\""), "{json}");
        let back = crate::model::project_from_json(&json).unwrap();
        assert_eq!(back.pages[1].app_bar, p.pages[1].app_bar);
    }

    /// Every setting of the panel is saved with the project and read back.
    #[test]
    fn the_panels_settings_are_saved_and_read_back() {
        let mut p = project();
        let bar = p.pages[1].app_bar.as_mut().unwrap();
        bar.options.name = "TopBar".into();
        bar.options.conditional = true;
        bar.options.collapsible = true;
        bar.options.pinned = true;
        bar.options.floating = true;
        set_height(bar, "expanded", Some(200.0), false, false);
        set_height(bar, "collapsed", None, true, false);
        set_height(bar, "toolbar", Some(10.0), false, true);
        set_height(bar, "bottom", Some(BOTTOM_HEIGHT), false, false);
        bar.options.flexible_space = true;
        bar.options.title_padding = Some([24.0, 0.0, 0.0, 12.0]);
        bar.options.background = Some(Box::new(new_background()));
        bar.options.edit_background = true;
        bar.options.additional = "scrolledUnderElevation: 0.0,".into();
        let saved = bar.clone();
        let dir = std::env::temp_dir().join(format!("fullapp-app-bar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("mytesta.json");
        crate::app::save_project(&file, &p).unwrap();
        let back = crate::model::project_from_json(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let read = back.pages[1].app_bar.as_ref().unwrap();
        assert_eq!(read.options, saved.options);
        assert_eq!(height(read, "collapsed"), Some(Height::Infinite));
        assert_eq!(height(read, "toolbar"), Some(Height::Percent(10.0)));
        assert_eq!(name(read), "TopBar");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The canvas: the bottom section adds its height (27-bottom-section-on: 70 more), % is of the screen, ∞ fills it.
    #[test]
    fn heights_on_the_canvas() {
        let mut bar = AppBar::default();
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (56.0, 0.0));
        set_height(&mut bar, "bottom", Some(BOTTOM_HEIGHT), false, false);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (56.0, 70.0));
        set_height(&mut bar, "toolbar", Some(10.0), false, true);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (80.0, 70.0));
        set_height(&mut bar, "toolbar", None, true, false);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0).0, 800.0);
        // A collapsible bar shows its Expanded Height.
        let mut bar = AppBar::default();
        bar.options.collapsible = true;
        set_height(&mut bar, "expanded", Some(150.0), false, false);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (56.0, 94.0));
        // The title: centred, after the leading button, or in the flexible space's padding (72 in, 16 up).
        let row = Rect::from_min_size(pos2(0.0, 0.0), vec2(390.0, 56.0));
        assert_eq!(title_anchor(&bar, row, row, 16.0, 1.0), (pos2(16.0, 28.0), Align2::LEFT_CENTER));
        bar.options.flexible_space = true;
        assert_eq!(title_anchor(&bar, row, row, 16.0, 1.0), (pos2(72.0, 40.0), Align2::LEFT_BOTTOM));
        bar.center_title = true;
        assert_eq!(title_anchor(&bar, row, row, 16.0, 1.0), (pos2(195.0, 40.0), Align2::CENTER_BOTTOM));
    }

    /// An unchanged bar's code is the one written before; each setting changes it as FlutterFlow writes it.
    #[test]
    fn each_setting_changes_the_exported_bar() {
        let mut p = project();
        let plain = page_code(&p);
        assert!(plain.contains("        appBar: AppBar(\n          backgroundColor: "), "{plain}");
        assert!(plain.contains("          centerTitle: false,\n          elevation: 2.0,\n        ),\n"), "{plain}");
        let edit = |p: &mut Project, f: &dyn Fn(&mut AppBar)| f(p.pages[1].app_bar.as_mut().unwrap());
        edit(&mut p, &|b| set_height(b, "bottom", Some(BOTTOM_HEIGHT), false, false));
        let code = page_code(&p);
        assert!(code.contains("bottom: const PreferredSize(\n            preferredSize: Size.fromHeight(70.0),\n            child: SizedBox(),\n          ),"), "{code}");
        edit(&mut p, &|b| set_height(b, "toolbar", Some(10.0), false, true));
        assert!(page_code(&p).contains("toolbarHeight: MediaQuery.sizeOf(context).height * 0.1,"));
        edit(&mut p, &|b| set_height(b, "appbar", Some(90.0), false, false));
        assert!(page_code(&p).contains("appBar: PreferredSize(preferredSize: Size.fromHeight(90.0), child: AppBar("));
        edit(&mut p, &|b| { b.center_title = true; b.options.flexible_space = true; });
        let code = page_code(&p);
        assert!(code.contains("flexibleSpace: FlexibleSpaceBar(\n            title: Text("), "{code}");
        assert!(code.contains("centerTitle: true,\n            expandedTitleScale: 1.0,\n          ),"), "{code}");
        assert!(!code.contains("\n          title: Text("), "the title moves into the flexible space: {code}");
        edit(&mut p, &|b| b.options.background = Some(Box::new(new_background())));
        assert!(page_code(&p).contains("background: "), "{}", page_code(&p));
        edit(&mut p, &|b| b.options.additional = "scrolledUnderElevation: 0.0,".into());
        assert!(page_code(&p).contains("          scrolledUnderElevation: 0.0,\n"));
        // Collapsible: a SliverAppBar over the body in a NestedScrollView, Pinned and Floating as set.
        edit(&mut p, &|b| { b.options.collapsible = true; b.options.pinned = true; set_height(b, "expanded", Some(200.0), false, false); });
        let code = page_code(&p);
        assert!(!code.contains("appBar:"), "{code}");
        assert!(code.contains("body: NestedScrollView(\n          floatHeaderSlivers: false,\n          headerSliverBuilder: (context, _) => [\n            SliverAppBar(\n              pinned: true,\n              floating: false,\n              expandedHeight: 200.0,"), "{code}");
        assert!(code.contains("          body: Builder(\n            builder: (context) {\n              return "), "{code}");
    }

    /// Visibility › Conditional: the bar only while its condition holds.
    #[test]
    fn a_conditional_bar_is_written_with_its_condition() {
        let mut p = project();
        p.app_state.push(Variable::new("showBar", VarType::Boolean, "true"));
        let page = &mut p.pages[1];
        page.app_bar.as_mut().unwrap().options.conditional = true;
        page.bindings.insert(VISIBLE.into(), crate::bindings::Binding::new(crate::bindings::Source::AppState, "showBar"));
        let code = page_code(&p);
        assert!(code.contains("appBar: ") && code.contains("\n          ? AppBar(") && code.contains("          : null,\n"), "{code}");
    }

    /// `FULLAPP_APP_BAR_SAMPLE=<file> cargo test write_sample -- --ignored`: a project using every setting (one page
    /// with a bar of each kind), for `fullapp --export <dir> --project <file>` and `flutter analyze`.
    #[test]
    #[ignore]
    fn write_sample() {
        let Some(file) = std::env::var_os("FULLAPP_APP_BAR_SAMPLE") else { return };
        let mut p = project();
        p.app_state.push(Variable::new("showBar", VarType::Boolean, "true"));
        let second = crate::model::page_from_template("Blank", "ThirdPage");
        p.pages.push(second);
        {
            let page = &mut p.pages[1];
            page.bindings.insert(VISIBLE.into(), crate::bindings::Binding::new(crate::bindings::Source::AppState, "showBar"));
            let b = page.app_bar.as_mut().unwrap();
            b.options.conditional = true;
            b.back_button = true;
            set_height(b, "bottom", Some(BOTTOM_HEIGHT), false, false);
            set_height(b, "toolbar", Some(10.0), false, true);
            set_height(b, "appbar", Some(120.0), false, false);
            b.options.flexible_space = true;
            b.options.title_padding = Some([24.0, 0.0, 0.0, 12.0]);
            b.options.background = Some(Box::new(new_background()));
            b.options.additional = "scrolledUnderElevation: 0.0,".into();
        }
        {
            let page = &mut p.pages[2];
            page.bindings.insert(VISIBLE.into(), crate::bindings::Binding::new(crate::bindings::Source::AppState, "showBar"));
            let b = page.app_bar.as_mut().unwrap();
            b.options.conditional = true;
            b.options.collapsible = true;
            b.options.pinned = true;
            b.options.floating = true;
            b.center_title = true;
            set_height(b, "expanded", Some(200.0), false, false);
            set_height(b, "collapsed", Some(60.0), false, false);
            set_height(b, "bottom", Some(30.0), false, true);
            b.options.background = Some(Box::new(new_background()));
        }
        std::fs::write(file, crate::model::project_to_json(&p)).unwrap();
    }
}

/// The bar's ID in the head's tooltip (04-hover-titre-type: « ID: AppBar_owy8itgw »): stable for its page.
pub fn id_text(page: &Page) -> String {
    format!("AppBar_{}", crate::project_yaml::key(page.id.rotate_left(17) ^ 0xA99B_A12B))
}
