//! The page elements of the palette's PAGE ELEMENTS besides the AppBar (crate::app_bar): the FloatingActionButton, the
//! Drawer and the EndDrawer, as FlutterFlow Studio 7.2.44 adds, shows and edits them (evidence/parite/widgets/flutterflow
//! 66-fab, 67-drawer, 68-enddrawer): their settings kept with the page, their panel (a widget's head; Visibility, Padding,
//! Alignment, Value Key and FAB Properties for the button; Hide Drawer, Visibility and Drawer Properties for a drawer),
//! their look on the canvas and their code.

use crate::app::*;
use crate::bindings::Choice;
use crate::model::*;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use serde::{Deserialize, Serialize};

/// The FloatingActionButton's settings (66-fab: Extended off, Color Primary, Elevation 8.0, Autofocus off).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FabOptions {
    /// Its name in the head, empty for « FloatingActionButton ».
    pub name: String,
    pub conditional: bool,
    pub opacity: crate::opacity::Opacity,
    pub padding: [f32; 4],
    pub alignment: Option<(f32, f32)>,
    pub value_key: String,
    /// `FloatingActionButton.extended`: its child as the label, the Icon section's icon before it (None: no icon).
    pub extended: bool,
    pub extended_icon: String,
    pub color: ColorRef,
    pub elevation: f32,
    pub autofocus: bool,
    pub additional: String,
    /// Its child, an Icon (« add », white, 24) as the palette makes it: the tree's « Icon » under the button.
    pub child: Option<Node>,
}

impl Default for FabOptions {
    fn default() -> Self {
        Self { name: String::new(), conditional: false, opacity: Default::default(), padding: [0.0; 4], alignment: None, value_key: String::new(),
            extended: false, extended_icon: String::new(), color: ColorRef::theme("Primary"), elevation: 8.0, autofocus: false, additional: String::new(), child: None }
    }
}

impl FabOptions {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

/// A Drawer's (or EndDrawer's) settings (67-drawer: Width unset, Elevation 16.0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DrawerOptions {
    pub name: String,
    pub opacity: crate::opacity::Opacity,
    pub width: Option<f32>,
    pub width_percent: bool,
    pub width_infinite: bool,
    pub elevation: f32,
    pub additional: String,
    /// What the drawer holds (FlutterFlow's `childPropertyMap` of the Drawer: a Container, a Column…); None: the
    /// app's pages listed, as a new drawer shows them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child: Option<Node>,
}

impl Default for DrawerOptions {
    fn default() -> Self {
        Self { name: String::new(), opacity: Default::default(), width: None, width_percent: false, width_infinite: false, elevation: 16.0, additional: String::new(), child: None }
    }
}

impl DrawerOptions {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

/// The new FAB's Icon: « add », white (the theme's Info), 24.
pub fn new_fab_icon() -> Node {
    let mut icon = Node::new(Kind::Icon);
    *icon.props.icon_mut() = "add".into();
    *icon.props.color_mut() = ColorRef::theme("Info");
    *icon.props.icon_size_mut() = 24.0;
    icon
}

/// Turns the page element on, as a tile of PAGE ELEMENTS does; what the original says when the page has it already
/// (65-appbar/00-refus-appbar-existe: « AppBar already exists in the Scaffold. »).
pub fn add(app: &mut FlowApp, key: &str) -> Option<&'static str> {
    let page = app.page_mut()?;
    match key {
        "AppBar" => {
            if page.app_bar.is_some() { return Some("AppBar already exists in the Scaffold."); }
            page.app_bar = Some(AppBar { title: page.name.clone(), ..AppBar::default() });
        }
        "FloatingActionButton" => {
            if page.fab.is_some() { return Some("FloatingActionButton already exists in the Scaffold."); }
            page.fab = Some("add".into());
            page.fab_options = FabOptions { child: Some(new_fab_icon()), ..FabOptions::default() };
        }
        "Drawer" => {
            if page.drawer { return Some("Drawer already exists in the Scaffold."); }
            page.drawer = true;
            page.drawer_options = DrawerOptions::default();
        }
        _ => {
            if page.end_drawer { return Some("EndDrawer already exists in the Scaffold."); }
            page.end_drawer = true;
            page.end_drawer_options = DrawerOptions::default();
        }
    }
    None
}

/// Its row picked in the Widget Tree: the panel on it.
pub fn select(app: &mut FlowApp, ctx: &egui::Context, key: &str) {
    let Some(page) = app.page().map(|p| p.id) else { return };
    app.selected = None;
    app.right = RightTab::Properties;
    crate::right::select_page_element(ctx, page, Some(key));
}

/// The FAB, the Drawer or the End Drawer when its row is the one picked (the AppBar has crate::app_bar).
pub fn selected(app: &FlowApp, ctx: &egui::Context) -> Option<&'static str> {
    if app.selected.is_some() { return None; }
    let page = app.page()?;
    match crate::right::page_element(ctx, page.id)?.as_str() {
        "FloatingActionButton" if page.fab.is_some() => Some("FloatingActionButton"),
        "Drawer" if page.drawer => Some("Drawer"),
        "End Drawer" if page.end_drawer => Some("End Drawer"),
        _ => None,
    }
}

/// The name the tree, the head and the canvas give it.
pub fn label(key: &str) -> &'static str {
    match key { "FloatingActionButton" => "FloatingActionButton", "Drawer" => "Drawer", "End Drawer" => "EndDrawer", _ => "AppBar" }
}

pub fn name(page: &Page, key: &str) -> String {
    let own = match key { "FloatingActionButton" => &page.fab_options.name, "Drawer" => &page.drawer_options.name, _ => &page.end_drawer_options.name };
    if own.is_empty() { label(key).to_string() } else { own.clone() }
}

pub fn rename(app: &mut FlowApp, key: &str, name: &str) {
    let Some(page) = app.page_mut() else { return };
    let own = if name == label(key) { String::new() } else { name.to_string() };
    match key { "FloatingActionButton" => page.fab_options.name = own, "Drawer" => page.drawer_options.name = own, _ => page.end_drawer_options.name = own }
}

/// The FAB's Icon, a widget of the page (selected by its row; its panel an Icon's).
pub fn find(page: &Page, id: u64) -> Option<&Node> {
    page.fab.as_ref()?;
    page.fab_options.child.as_ref()?.find(id)
}

pub fn find_mut(page: &mut Page, id: u64) -> Option<&mut Node> {
    page.fab.as_ref()?;
    page.fab_options.child.as_mut()?.find_mut(id)
}

/// The tabs of their panel (66-fab/01-ajout): Properties, Actions, Backend Query, Animations, Documentation &
/// Accessibility.
pub fn tabs() -> Vec<(RightTab, &'static str, &'static str)> {
    vec![(RightTab::Properties, "\u{e924}", "Properties"), (RightTab::Actions, "\u{e906}", "Actions"), (RightTab::BackendQuery, "\u{e902}", "Backend Query"),
        (RightTab::Animations, "\u{e13c}", "Animations"), (RightTab::Documentation, "\u{e99f}", "Documentation & Accessibility")]
}

// ---------------------------------------------------------------- panel

/// The binding keys kept with the page.
pub const FAB_VISIBLE: &str = "fab.visible";
pub const FAB_COLOR: &str = "fab.color";
pub const FAB_ELEVATION: &str = "fab.elevation";
pub const FAB_AUTOFOCUS: &str = "fab.autofocus";
pub const DRAWER_WIDTH: &str = "drawer.width";
pub const DRAWER_ELEVATION: &str = "drawer.elevation";
pub const END_DRAWER_WIDTH: &str = "end_drawer.width";
pub const END_DRAWER_ELEVATION: &str = "end_drawer.elevation";

const LABEL: f32 = 13.0;
/// The Hide Drawer / Edit Drawer button (67-drawer/01-ajout: 150 × 36 at the content's start, #4136E6).
const DRAWER_BUTTON: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);

/// The drawer shown on the canvas while it is selected, until Hide Drawer.
fn hidden_id(page: u64, key: &str) -> egui::Id { egui::Id::new(("drawer_hidden", page, key.to_string())) }
pub fn drawer_hidden(ctx: &egui::Context, page: u64, key: &str) -> bool { ctx.data(|d| d.get_temp::<bool>(hidden_id(page, key)).unwrap_or(false)) }

/// « Label [⚙] » above its control.
fn field_label(ui: &mut Ui, text: &str, var: Option<(u64, &'static str, VarType, &mut crate::bindings::Bindings, &[Choice])>) {
    crate::settings_ui::row(ui, 21.0, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.add(egui::Label::new(RichText::new(text).color(MUTED).font(FontId::proportional(LABEL))).selectable(false));
        if let Some((id, key, ty, bindings, choices)) = var {
            crate::bindings::variable_button(ui, text, id, key, ty, bindings, choices);
        }
    });
}

/// A value bound by its ⚙: its chip in place of the control.
fn bound_chip(ui: &mut Ui, key: &'static str, ty: VarType, bindings: &mut crate::bindings::Bindings) -> bool {
    let Some(b) = bindings.get(key).cloned() else { return false };
    let chip = crate::bindings::chip(ui, key, crate::bindings::type_glyph(b.ty.unwrap_or(ty), false), &crate::bindings::describe(&b), false);
    if chip.removed { bindings.remove(key); }
    true
}

/// « Label [⚙] ……… (switch) » on a 34-high row; a click on the label flips the switch too.
fn switch_row(ui: &mut Ui, text: &str, var: Option<(u64, &'static str, &mut crate::bindings::Bindings, &[Choice])>, on: &mut bool) -> bool {
    let mut changed = false;
    crate::settings_ui::row(ui, 34.0, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let l = ui.add(egui::Label::new(RichText::new(text).color(MUTED).font(FontId::proportional(LABEL))).selectable(false).sense(Sense::click()));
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
                let r = crate::right::toggle(ui, on);
                r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, text));
                if r.changed() { changed = true; }
                if l.clicked() { *on = !*on; changed = true; }
            }
        });
    });
    changed
}

/// A number in a 30-high outlined box `width` wide, its text 10 in (Elevation « 8.0 »).
fn number_field(ui: &mut Ui, salt: impl std::hash::Hash, width: f32, value: &mut f32) {
    let key = ui.make_persistent_id(("page-element-number", salt));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| crate::shaders::dart_double(*value as f64));
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(6.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center).id(key.with("edit")));
    if response.changed() {
        text = crate::right::number_text(&text);
        if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v; } }
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

/// « Additional Flutter Properties »: the arguments typed between `Name(` and `)`.
fn additional_editor(ui: &mut Ui, dart: &str, text: &mut String) {
    let mono = FontId::monospace(12.0);
    egui::Frame::new().fill(Color32::from_rgb(0x14, 0x18, 0x1A)).stroke(Stroke::new(1.0, Color32::from_rgb(0x26, 0x2B, 0x32)))
        .corner_radius(8).inner_margin(egui::Margin { left: 10, right: 10, top: 5, bottom: 5 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(format!("{dart}(")).font(mono.clone()).color(Color32::from_rgb(0x2E, 0x81, 0x72)));
        ui.label(RichText::new("  ...").font(mono.clone()).color(Color32::from_rgb(0x8A, 0x8B, 0x8C)));
        ui.add(egui::TextEdit::multiline(text).frame(false).font(mono.clone()).desired_rows(1).desired_width(f32::INFINITY));
        ui.label(RichText::new(")").font(mono).color(Color32::from_rgb(0x2E, 0x81, 0x72)));
    });
}

/// The Properties tab of the FAB or a drawer.
pub fn properties(app: &mut FlowApp, ui: &mut Ui, key: &str) {
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let choices = crate::inspector::scoped_choices(app);
    let spacing_tokens: Vec<(String, f32)> = crate::theme::token_rows(&app.project, "theme.spacing").into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.parse::<f32>().ok()?))).collect();
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), label(key).to_string()));
    let ctx = ui.ctx().clone();
    let custom_icons = crate::icon_picker::custom_icons(&app.project);
    let Some(pg) = app.page_mut() else { return };
    let page = pg.id;
    if key == "FloatingActionButton" {
        let bindings = &mut pg.bindings;
        let o = &mut pg.fab_options;
        crate::right::section(ui, &q, "Visibility", "opacity animated hidden conditional", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if crate::right::toggle_row(ui, "Conditional", &mut o.conditional).changed() && !o.conditional { bindings.remove(FAB_VISIBLE); }
            if o.conditional {
                ui.add_space(8.0);
                crate::bindings::condition_box(ui, page, FAB_VISIBLE, bindings, &choices);
            }
            ui.add_space(8.0);
            crate::opacity::ui(ui, &mut o.opacity, &choices);
            ui.add_space(9.0);
        });
        crate::right::section(ui, &q, "Padding", "padding spacing", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::common_props::padding(ui, ("fab", page), &mut o.padding, &spacing_tokens);
        });
        crate::right::section(ui, &q, "Alignment", "alignment position", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::common_props::alignment(ui, ("fab", page), &mut o.alignment);
        });
        crate::right::section(ui, &q, "Value Key", "testing key identifier", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::common_props::value_key(ui, ("fab", page), &mut o.value_key);
        });
        crate::right::section(ui, &q, "FAB Properties", "extended color elevation autofocus", |ui| {
            ui.add_space(-1.0);
            switch_row(ui, "Extended", None, &mut o.extended);
            ui.add_space(2.0);
            field_label(ui, "Color", Some((page, FAB_COLOR, VarType::Color, bindings, &choices)));
            if !bound_chip(ui, FAB_COLOR, VarType::Color, bindings) {
                ui.add_space(-1.0);
                ui.allocate_ui(vec2(131.0, 30.0), |ui| crate::right::color_chip(ui, ("fab-color", page), &mut o.color, &theme, ColorRef::theme("Primary")));
            }
            field_label(ui, "Elevation", Some((page, FAB_ELEVATION, VarType::Double, bindings, &choices)));
            if !bound_chip(ui, FAB_ELEVATION, VarType::Double, bindings) {
                ui.add_space(-3.0);
                number_field(ui, ("fab-elevation", page), 131.0, &mut o.elevation);
            }
            ui.add_space(1.0);
            switch_row(ui, "Autofocus", Some((page, FAB_AUTOFOCUS, bindings, &choices)), &mut o.autofocus);
            ui.add_space(1.0);
        });
        if o.extended {
            // Extended: the label's icon, « None » until one is picked (04-extended-bascule).
            crate::right::section(ui, &q, "Icon", "icon", |ui| {
                ui.add_space(-1.0);
                crate::icon_picker::button_clearable(ui, ("fab-extended-icon", page), &mut o.extended_icon, &custom_icons);
            });
        }
        crate::right::section(ui, &q, "Additional Flutter Properties", "flutter", |ui| additional_editor(ui, "FloatingActionButton", &mut o.additional));
        return;
    }
    let end = key == "End Drawer";
    let (width_key, elevation_key) = if end { (END_DRAWER_WIDTH, END_DRAWER_ELEVATION) } else { (DRAWER_WIDTH, DRAWER_ELEVATION) };
    let bindings = &mut pg.bindings;
    let o = if end { &mut pg.end_drawer_options } else { &mut pg.drawer_options };
    // Hide Drawer / Edit Drawer: the drawer off the canvas, then back (67-drawer/03-hide-drawer).
    if q.is_empty() {
        ui.add_space(12.0);
        let hidden = drawer_hidden(&ctx, page, key);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        let button = Rect::from_min_size(row.min, vec2(150.0, 36.0));
        let response = ui.interact(button, ui.id().with(("drawer_hide", key)), Sense::click());
        ui.painter().rect_filled(button, 8, if response.hovered() { crate::setup_kit::ACCENT_HOVER } else { DRAWER_BUTTON });
        let text = if hidden { "Edit Drawer" } else { "Hide Drawer" };
        ui.painter().text(button.center(), Align2::CENTER_CENTER, text, crate::setup_kit::semibold(13.0), Color32::WHITE);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
        if response.clicked() { ctx.data_mut(|d| d.insert_temp(hidden_id(page, key), !hidden)); }
        ui.add_space(-3.0);
        crate::right::section_rule(ui);
    }
    crate::right::section(ui, &q, "Visibility", "opacity animated hidden", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(4.0);
        crate::opacity::ui(ui, &mut o.opacity, &choices);
        ui.add_space(10.0);
    });
    crate::right::section(ui, &q, "Drawer Properties", "width elevation", |ui| {
        ui.add_space(1.0);
        width_cell(ui, page, key, o, width_key, bindings, &choices);
        field_label(ui, "Elevation", Some((page, elevation_key, VarType::Double, bindings, &choices)));
        if !bound_chip(ui, elevation_key, VarType::Double, bindings) {
            number_field(ui, ("drawer-elevation", page, end), 82.0, &mut o.elevation);
        }
        ui.add_space(-3.0);
    });
    crate::right::section(ui, &q, "Additional Flutter Properties", "flutter", |ui| additional_editor(ui, "Drawer", &mut o.additional));
}

/// Width ⚙ with PX | % on its row, then a box with ∞ (67-drawer/01-ajout).
fn width_cell(ui: &mut Ui, page: u64, key: &str, o: &mut DrawerOptions, binding: &'static str, bindings: &mut crate::bindings::Bindings, choices: &[Choice]) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    field_label(ui, "Width", Some((page, binding, VarType::Double, bindings, choices)));
    let seg = Rect::from_min_size(pos2(top.x + width - 49.0, top.y), vec2(49.0, 21.0));
    ui.painter().rect_filled(seg, 6, PANEL2);
    for (i, (unit, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(seg.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 17.0));
        let on = o.width_percent == pct;
        if on { ui.painter().rect_filled(r, 4, Color32::from_rgb(0x11, 0x12, 0x15)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, unit, FontId::new(10.5, crate::render::bold_family()), if on { TEXT } else { MUTED });
        let resp = ui.interact(r, ui.make_persistent_id(("drawer-unit", page, key.to_string(), i)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, format!("Width {unit}")));
        if resp.clicked() { o.width_percent = pct; }
    }
    if bound_chip(ui, binding, VarType::Double, bindings) { return; }
    let edit_key = ui.make_persistent_id(("drawer-width-text", page, key.to_string()));
    let shown = o.width.map(|v| crate::shaders::dart_double(v as f64)).unwrap_or_default();
    let mut text: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(30.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center).id(edit_key.with("edit")));
    if response.changed() {
        text = crate::right::number_text(&text);
        o.width = text.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        o.width_infinite = false;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(edit_key, text)); } else { ui.data_mut(|d| d.remove::<String>(edit_key)); }
    let r = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(22.0, 22.0));
    let resp = ui.interact(r, ui.make_persistent_id(("drawer-infinity", page, key.to_string())), Sense::click());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if o.width_infinite { TEXT } else { MUTED });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, o.width_infinite, "Width ∞"));
    if resp.clicked() { o.width_infinite = !o.width_infinite; if o.width_infinite { o.width = None; } }
}

/// Their other tabs: the Actions tab's Action Blocks (as the AppBar's); the others hold nothing for them.
pub fn other_tab(app: &mut FlowApp, ui: &mut Ui, tab: RightTab) {
    if tab == RightTab::Actions { crate::app_bar::actions(app, ui); }
}

// ---------------------------------------------------------------- canvas

/// The FAB on the page: 56 round (stadium-shaped and 48 high extended), 16 from the body's corner, in its colour with
/// its elevation's shadow, its Icon centred (66-fab/01-ajout).
pub fn paint_fab(painter: &egui::Painter, body: Rect, s: f32, page: &Page, project: &Project, dark: bool) -> Option<Rect> {
    page.fab.as_ref()?;
    let o = &page.fab_options;
    let color = |c: &ColorRef| match c {
        ColorRef::Theme(n) => crate::render::c32(project.theme.color(n, dark)),
        ColorRef::Custom(v) => crate::render::c32(*v),
        ColorRef::None => crate::render::c32(project.theme.color("Primary", dark)),
    };
    let (icon, icon_color, icon_size) = match o.child.as_ref().filter(|c| c.kind == Kind::Icon) {
        Some(c) => (c.props.icon().clone(), if *c.props.color() == ColorRef::None { Color32::WHITE } else { color(c.props.color()) }, c.props.icon_size()),
        None => (page.fab.clone().unwrap_or_default(), Color32::WHITE, 24.0),
    };
    // Extended: 48 high, its label (the Icon) and an optional icon between 20-point margins (66-fab/04).
    let extra = if o.extended_icon.is_empty() { 0.0 } else { 24.0 + 8.0 };
    let size = if o.extended { vec2(icon_size.max(0.0) + 40.0 + extra, 48.0) } else { vec2(56.0, 56.0) } * s;
    let f = Rect::from_min_size(pos2(body.right() - 16.0 * s - size.x - o.padding[2] * s, body.bottom() - 16.0 * s - size.y - o.padding[3] * s), size);
    let radius = CornerRadius::same((size.y / 2.0).min(255.0) as u8);
    let alpha = o.opacity.value.value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0);
    let elevation = o.elevation.max(0.0);
    if elevation > 0.0 {
        let shadow = egui::epaint::Shadow { offset: [0, (elevation * 0.5 * s).round() as i8], blur: (elevation * 1.4 * s).min(255.0) as u8, spread: 0, color: Color32::from_black_alpha((70.0 * alpha) as u8) };
        painter.add(shadow.as_shape(f, radius));
    }
    painter.rect_filled(f, radius, color(&o.color).gamma_multiply(alpha));
    painter.text(f.center(), Align2::CENTER_CENTER, crate::render::icon_glyph(&icon).to_string(), crate::icon_picker::font(&icon, icon_size * s), icon_color.gamma_multiply(alpha));
    Some(f)
}

/// A drawer's width on a screen `screen_w` wide: its Width (px or %), ∞, else Flutter's 304.
pub fn drawer_width(o: &DrawerOptions, screen_w: f32, s: f32) -> f32 {
    if o.width_infinite { return screen_w; }
    match o.width { Some(v) if o.width_percent => screen_w * (v / 100.0).clamp(0.0, 1.0), Some(v) => (v * s).min(screen_w), None => (304.0 * s).min(screen_w) }
}

const SCRIM: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 149);

/// A drawer picked in the tree, open on the canvas (67-drawer/01-ajout): the page under a scrim, the drawer 304 wide
/// (its Width) from its side, white, outlined and tagged as a selected widget. `end`: the EndDrawer, on the right.
pub fn paint_drawer(painter: &egui::Painter, screen: Rect, s: f32, page: &Page, project: &Project, dark: bool, end: bool) -> Rect {
    let o = if end { &page.end_drawer_options } else { &page.drawer_options };
    let w = drawer_width(o, screen.width(), s);
    painter.rect_filled(screen, 0, SCRIM);
    let rect = if end { Rect::from_min_max(pos2(screen.right() - w, screen.top()), screen.max) } else { Rect::from_min_size(screen.min, vec2(w, screen.height())) };
    let shadow = egui::epaint::Shadow { offset: [0, 0], blur: (o.elevation.max(0.0) * s).min(255.0) as u8, spread: 0, color: Color32::from_black_alpha(60) };
    painter.add(shadow.as_shape(rect, 0));
    let alpha = o.opacity.value.value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0);
    painter.rect_filled(rect, 0, crate::render::c32(project.theme.color("Secondary Background", dark)).gamma_multiply(alpha));
    rect
}

/// The FAB selected: its outline and its tag above it, at its right (66-fab/01-ajout: « FloatingActionButton » 17 high).
pub fn paint_fab_selection(painter: &egui::Painter, rect: Rect, name: &str) {
    let teal = crate::canvas::SELECTION_TEAL;
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, teal), StrokeKind::Inside);
    let g = painter.layout_no_wrap(name.to_string(), FontId::new(11.5, crate::render::bold_family()), Color32::WHITE);
    let tag = Rect::from_min_max(pos2(rect.right() + 1.0 - g.size().x - 12.0, rect.top() - 18.0), pos2(rect.right() + 1.0, rect.top() - 1.0));
    painter.rect_filled(tag, CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, teal);
    painter.galley(pos2(tag.left() + 6.0, tag.center().y - g.size().y / 2.0), g, Color32::WHITE);
}

/// The drawer open on the editor's canvas: the one picked in the tree, or the one holding the widget selected
/// (`DrawerOptions::child`), until Hide Drawer.
pub fn open_drawer(app: &FlowApp, ctx: &egui::Context) -> Option<&'static str> {
    let page = app.page()?;
    let key = match selected(app, ctx) {
        Some(k) if k != "FloatingActionButton" => k,
        Some(_) => return None,
        None => match page.find_in_slots(app.selected?)?.0 {
            Slot::Drawer => "Drawer",
            Slot::EndDrawer => "End Drawer",
            _ => return None,
        },
    };
    (!drawer_hidden(ctx, page.id, key)).then_some(key)
}

/// The page elements on the editor's canvas: a click on the FAB picks it; the picked FAB outlined and tagged; an open
/// drawer (`open_drawer`) over the page: its panel, for its content to be drawn in (None: no drawer open).
pub fn canvas(app: &mut FlowApp, ui: &Ui, painter: &egui::Painter, screen: Rect, fab: Option<Rect>, s: f32) -> Option<(Rect, &'static str)> {
    let page = app.page().cloned()?;
    if let Some(f) = fab {
        if ui.interact(f, ui.id().with("page_fab"), Sense::click()).clicked() { select(app, ui.ctx(), "FloatingActionButton"); }
        if selected(app, ui.ctx()) == Some("FloatingActionButton") { paint_fab_selection(painter, f, &name(&page, "FloatingActionButton")); }
    }
    let key = open_drawer(app, ui.ctx())?;
    let clip = painter.with_clip_rect(screen);
    let rect = paint_drawer(&clip, screen, s, &page, &app.project, app.canvas_dark, key == "End Drawer");
    // Its outline and tag once its content is drawn (`paint_drawer_selection`).
    // The drawer takes the clicks on it (its content's widgets above it); the scrim gives the page back.
    let _ = ui.interact(rect, ui.id().with("page_drawer"), Sense::click());
    Some((rect, key))
}

/// The drawer `key` picked in the tree: its outline and its tag, over its content.
pub fn paint_drawer_selection(app: &FlowApp, ctx: &egui::Context, painter: &egui::Painter, rect: Rect, key: &str) {
    let Some(page) = app.page() else { return };
    if selected(app, ctx) == Some(key) { crate::app_bar::paint_selection(painter, rect, &name(page, key)); }
}

/// The drawer's content (`DrawerOptions::child`) of the drawer `key`.
pub fn drawer_child<'a>(page: &'a Page, key: &str) -> Option<&'a Node> {
    if key == "End Drawer" { page.end_drawer_options.child.as_ref() } else { page.drawer_options.child.as_ref() }
}

// ---------------------------------------------------------------- code

/// `floatingActionButton: FloatingActionButton(…)` as FlutterFlow writes it: its colour, elevation, autofocus and
/// child Icon (`.extended` with the child as its label and the Icon section's icon), wrapped as its Visibility,
/// Opacity, Padding and Alignment ask.
pub fn fab_code(page: &Page, icon_code: &dyn Fn(&Node) -> String, color: &dyn Fn(&ColorRef) -> String, on_pressed: Option<&str>) -> Option<String> {
    page.fab.as_ref()?;
    let o = &page.fab_options;
    let child = match o.child.as_ref() {
        Some(c) => icon_code(c),
        None => format!("Icon(Icons.{}, color: {}, size: 24.0)", page.fab.as_deref().unwrap_or("add"), color(&ColorRef::theme("Info"))),
    };
    // Its actions (On Tap), else FlutterFlow's placeholder.
    let mut args = vec![match on_pressed {
        Some(code) => format!("onPressed: () async {{\n{code}          }}"),
        None => "onPressed: () {\n            print('FloatingActionButton pressed ...');\n          }".to_string(),
    }];
    args.push(format!("backgroundColor: {}", color(&o.color)));
    args.push(format!("elevation: {}", crate::shaders::dart_double(o.elevation as f64)));
    if o.autofocus { args.push("autofocus: true".into()); }
    // The original's canvas draws it round (Material 2's FAB); Material 3 squares it unless told.
    if !o.extended { args.push("shape: const CircleBorder()".into()); }
    for line in o.additional.lines().map(str::trim).filter(|l| !l.is_empty()) { args.push(line.trim_end_matches(',').to_string()); }
    let mut code = if o.extended {
        let icon = if o.extended_icon.is_empty() { String::new() } else { format!("icon: Icon({}),\n          ", crate::icon_picker::dart(&o.extended_icon)) };
        format!("FloatingActionButton.extended(\n          {}\n          {icon}label: {child},\n        )", args.iter().map(|a| format!("{a},")).collect::<Vec<_>>().join("\n          "))
    } else {
        format!("FloatingActionButton(\n          {}\n          child: {child},\n        )", args.iter().map(|a| format!("{a},")).collect::<Vec<_>>().join("\n          "))
    };
    if o.padding != [0.0; 4] {
        let [l, t, r, b] = o.padding.map(|v| crate::shaders::dart_double(v as f64));
        code = format!("Padding(\n          padding: EdgeInsetsDirectional.fromSTEB({l}, {t}, {r}, {b}),\n          child: {code},\n        )");
    }
    if let Some((x, y)) = o.alignment {
        code = format!("Align(\n          alignment: AlignmentDirectional({}, {}),\n          child: {code},\n        )", crate::shaders::dart_double(x as f64), crate::shaders::dart_double(y as f64));
    }
    let opacity = o.opacity.value.value.parse::<f64>().unwrap_or(1.0);
    if (opacity - 1.0).abs() > f64::EPSILON && o.opacity.value.variable.is_none() {
        code = format!("Opacity(\n          opacity: {},\n          child: {code},\n        )", crate::shaders::dart_double(opacity));
    }
    if !o.value_key.is_empty() { code = format!("KeyedSubtree(\n          key: const ValueKey('{}'),\n          child: {code},\n        )", o.value_key.replace('\'', "\\'")); }
    Some(code)
}

/// `Drawer(elevation: …, width: …, child: …)`: its elevation, its Width (a share of the screen for %), its opacity.
pub fn drawer_args(o: &DrawerOptions) -> Vec<String> {
    let mut args = vec![format!("elevation: {}", crate::shaders::dart_double(o.elevation as f64))];
    if o.width_infinite { args.push("width: double.infinity".into()); }
    else if let Some(w) = o.width {
        args.push(if o.width_percent { format!("width: MediaQuery.sizeOf(context).width * {}", crate::shaders::dart_double((w / 100.0) as f64)) }
            else { format!("width: {}", crate::shaders::dart_double(w as f64)) });
    }
    for line in o.additional.lines().map(str::trim).filter(|l| !l.is_empty()) { args.push(line.trim_end_matches(',').to_string()); }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> (egui::Context, FlowApp) {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        (ctx, app)
    }

    #[test]
    fn a_new_fab_has_the_originals_defaults_and_its_icon() {
        let (_, mut app) = app();
        assert_eq!(add(&mut app, "FloatingActionButton"), None);
        let page = app.page().unwrap();
        assert_eq!(page.fab.as_deref(), Some("add"));
        let o = &page.fab_options;
        assert!(!o.extended && !o.autofocus);
        assert_eq!(o.color, ColorRef::theme("Primary"));
        assert_eq!(o.elevation, 8.0);
        let icon = o.child.as_ref().unwrap();
        assert_eq!(icon.kind, Kind::Icon);
        assert_eq!(icon.props.icon(), "add");
        let id = icon.id;
        assert_eq!(add(&mut app, "FloatingActionButton"), Some("FloatingActionButton already exists in the Scaffold."));
        assert!(app.find_widget(id).is_some(), "the FAB's Icon is a widget of the page");
    }

    #[test]
    fn a_second_app_bar_is_refused_as_the_original_does() {
        let (_, mut app) = app();
        if app.page().unwrap().app_bar.is_none() { assert_eq!(add(&mut app, "AppBar"), None); }
        assert_eq!(add(&mut app, "AppBar"), Some("AppBar already exists in the Scaffold."));
    }

    #[test]
    fn drawers_start_at_elevation_16_without_a_width() {
        let (_, mut app) = app();
        assert_eq!(add(&mut app, "Drawer"), None);
        assert_eq!(add(&mut app, "End Drawer"), None);
        let page = app.page().unwrap();
        assert!(page.drawer && page.end_drawer);
        assert_eq!(page.drawer_options.elevation, 16.0);
        assert_eq!(page.drawer_options.width, None);
        assert_eq!(drawer_args(&page.drawer_options), vec!["elevation: 16.0".to_string()]);
    }

    #[test]
    fn settings_are_saved_and_read_back() {
        let (_, mut app) = app();
        add(&mut app, "FloatingActionButton");
        add(&mut app, "Drawer");
        let page = app.page_mut().unwrap();
        page.fab_options.extended = true;
        page.fab_options.elevation = 3.0;
        page.fab_options.autofocus = true;
        page.drawer_options.width = Some(250.0);
        page.drawer_options.elevation = 4.0;
        let json = serde_json::to_string(&*page).unwrap();
        let back: Page = serde_json::from_str(&json).unwrap();
        assert_eq!(back.fab_options, page.fab_options);
        assert_eq!(back.drawer_options, page.drawer_options);
        // A page saved before them reads with their defaults.
        let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
        old.as_object_mut().unwrap().remove("fab_options");
        old.as_object_mut().unwrap().remove("drawer_options");
        let back: Page = serde_json::from_value(old).unwrap();
        assert_eq!(back.drawer_options, DrawerOptions::default());
        assert_eq!(back.fab_options.elevation, 8.0);
    }

    #[test]
    fn the_fab_code_follows_its_settings() {
        let (_, mut app) = app();
        add(&mut app, "FloatingActionButton");
        let icon = |n: &Node| format!("Icon(Icons.{})", n.props.icon());
        let color = |c: &ColorRef| format!("{c:?}");
        let code = fab_code(app.page().unwrap(), &icon, &color, None).unwrap();
        assert!(code.starts_with("FloatingActionButton("), "{code}");
        assert!(code.contains("elevation: 8.0") && code.contains("child: Icon(Icons.add)") && code.contains("CircleBorder"), "{code}");
        let page = app.page_mut().unwrap();
        page.fab_options.extended = true;
        page.fab_options.autofocus = true;
        page.fab_options.elevation = 2.0;
        let code = fab_code(app.page().unwrap(), &icon, &color, None).unwrap();
        assert!(code.starts_with("FloatingActionButton.extended(") && code.contains("label: Icon(Icons.add)") && code.contains("autofocus: true") && code.contains("elevation: 2.0"), "{code}");
        let page = app.page_mut().unwrap();
        page.drawer_options.width = Some(50.0);
        page.drawer_options.width_percent = true;
        assert!(drawer_args(&page.drawer_options).iter().any(|a| a == "width: MediaQuery.sizeOf(context).width * 0.5"));
    }
}
