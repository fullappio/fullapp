pub use fullapp_build_core::editor::left::page_elements::*;
use crate::studio::*;
use crate::core::bindings::Choice;
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::Role;

pub use crate::core::model::page_options::{DrawerOptions, FabOptions};

pub fn new_fab_icon() -> Node {
    let mut icon = Node::new(Kind::Icon);
    *icon.props.icon_mut() = "add".into();
    *icon.props.color_mut() = ColorRef::theme("Info");
    *icon.props.icon_size_mut() = 24.0;
    icon
}

pub fn add(editor: &mut Editor, key: &str) -> Option<String> {
    let page = editor.page_mut()?;
    match key {
        "AppBar" => {
            if page.app_bar.is_some() { return Some(t!("build-left-app-bar-exists")); }
            page.app_bar = Some(AppBar { title: page.name.clone(), ..AppBar::default() });
        }
        "FloatingActionButton" => {
            if page.fab.is_some() { return Some(t!("build-left-fab-exists")); }
            page.fab = Some("add".into());
            page.fab_options = FabOptions { child: Some(new_fab_icon()), ..FabOptions::default() };
        }
        "Drawer" => {
            if page.drawer { return Some(t!("build-left-drawer-exists")); }
            page.drawer = true;
            page.drawer_options = DrawerOptions::default();
        }
        _ => {
            if page.end_drawer { return Some(t!("build-left-end-drawer-exists")); }
            page.end_drawer = true;
            page.end_drawer_options = DrawerOptions::default();
        }
    }
    None
}

pub fn select(editor: &mut Editor, ctx: &egui::Context, key: &str) {
    let Some(page) = editor.page().map(|p| p.id) else { return };
    editor.selected = None;
    editor.right = RightTab::Properties;
    crate::editor::property::select_page_element(ctx, page, Some(key));
}

pub fn selected(editor: &Editor, ctx: &egui::Context) -> Option<&'static str> {
    if editor.selected.is_some() { return None; }
    let page = editor.page()?;
    match crate::editor::property::page_element(ctx, page.id)?.as_str() {
        "FloatingActionButton" if page.fab.is_some() => Some("FloatingActionButton"),
        "Drawer" if page.drawer => Some("Drawer"),
        "End Drawer" if page.end_drawer => Some("End Drawer"),
        _ => None,
    }
}

pub fn label(key: &str) -> &'static str {
    match key { "FloatingActionButton" => "FloatingActionButton", "Drawer" => "Drawer", "End Drawer" => "EndDrawer", _ => "AppBar" }
}

pub fn name(page: &Page, key: &str) -> String {
    let own = match key { "FloatingActionButton" => &page.fab_options.name, "Drawer" => &page.drawer_options.name, _ => &page.end_drawer_options.name };
    if own.is_empty() { label(key).to_string() } else { own.clone() }
}

pub fn rename(editor: &mut Editor, key: &str, name: &str) {
    let Some(page) = editor.page_mut() else { return };
    let own = if name == label(key) { String::new() } else { name.to_string() };
    match key { "FloatingActionButton" => page.fab_options.name = own, "Drawer" => page.drawer_options.name = own, _ => page.end_drawer_options.name = own }
}

pub fn tabs() -> Vec<(RightTab, &'static str, &'static str)> {
    vec![(RightTab::Properties, "\u{e924}", "Properties"), (RightTab::Actions, "\u{e906}", "Actions"), (RightTab::BackendQuery, "\u{e902}", "Backend Query"),
        (RightTab::Animations, "\u{e13c}", "Animations"), (RightTab::Documentation, "\u{e99f}", "Documentation & Accessibility")]
}

pub const FAB_VISIBLE: &str = "fab.visible";
pub const FAB_COLOR: &str = "fab.color";
pub const FAB_ELEVATION: &str = "fab.elevation";
pub const FAB_AUTOFOCUS: &str = "fab.autofocus";
pub const DRAWER_WIDTH: &str = "drawer.width";
pub const DRAWER_ELEVATION: &str = "drawer.elevation";
pub const END_DRAWER_WIDTH: &str = "end_drawer.width";
pub const END_DRAWER_ELEVATION: &str = "end_drawer.elevation";

const LABEL: f32 = 13.0;

fn hidden_id(page: u64, key: &str) -> egui::Id { egui::Id::new(("drawer_hidden", page, key.to_string())) }
pub fn drawer_hidden(ctx: &egui::Context, page: u64, key: &str) -> bool { ctx.data(|d| d.get_temp::<bool>(hidden_id(page, key)).unwrap_or(false)) }

fn field_label(ui: &mut Ui, text: &str, var: Option<(u64, &'static str, VarType, &mut crate::core::bindings::Bindings, &[Choice])>) {
    fullapp_ui::control::horizontal(ui, 21.0, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.add(egui::Label::new(RichText::new(text).color(fullapp_theme::color(ui, Role::TextMuted)).font(FontId::proportional(LABEL))).selectable(false));
        if let Some((id, key, ty, bindings, choices)) = var {
            crate::core::bindings::variable_button(ui, text, id, key, ty, bindings, choices);
        }
    });
}

fn bound_chip(ui: &mut Ui, key: &'static str, ty: VarType, bindings: &mut crate::core::bindings::Bindings) -> bool {
    let Some(b) = bindings.get(key).cloned() else { return false };
    let chip = crate::core::bindings::chip(ui, key, crate::core::bindings::type_glyph(b.ty.unwrap_or(ty), false), &crate::core::bindings::describe(&b), false);
    if chip.removed { bindings.remove(key); }
    true
}

fn switch_row(ui: &mut Ui, text: &str, var: Option<(u64, &'static str, &mut crate::core::bindings::Bindings, &[Choice])>, on: &mut bool) -> bool {
    let mut changed = false;
    fullapp_ui::control::horizontal(ui, 34.0, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let l = ui.add(egui::Label::new(RichText::new(text).color(fullapp_theme::color(ui, Role::TextMuted)).font(FontId::proportional(LABEL))).selectable(false).sense(Sense::click()));
        let bound = match var {
            Some((id, key, bindings, choices)) => {
                crate::core::bindings::variable_button(ui, text, id, key, VarType::Boolean, bindings, choices);
                bindings.get(key).cloned()
            }
            None => None,
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(b) = bound {
                ui.label(RichText::new(crate::core::bindings::describe(&b)).color(fullapp_theme::color(ui, Role::AccentHover)).size(12.0));
            } else {
                let r = crate::editor::property::toggle(ui, on);
                r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, text));
                if r.changed() { changed = true; }
                if l.clicked() { *on = !*on; changed = true; }
            }
        });
    });
    changed
}

fn number_field(ui: &mut Ui, salt: impl std::hash::Hash, width: f32, value: &mut f32) {
    let key = ui.make_persistent_id(("page-element-number", salt));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| crate::render::shaders::dart_double(*value as f64));
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(6.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center).id(key.with("edit")));
    if response.changed() {
        text = crate::editor::property::number_text(&text);
        if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v; } }
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

fn additional_editor(ui: &mut Ui, dart: &str, text: &mut String) {
    let mono = FontId::monospace(12.0);
    let [fill, edge, name, muted] = fullapp_theme::colors(ui, [Role::BuildLeftCodeFill, Role::BuildLeftCodeEdge, Role::BuildLeftCodeName, Role::BuildLeftCodeMuted]);
    egui::Frame::new().fill(fill).stroke(Stroke::new(1.0, edge))
        .corner_radius(8).inner_margin(egui::Margin { left: 10, right: 10, top: 5, bottom: 5 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(format!("{dart}(")).font(mono.clone()).color(name));
        ui.label(RichText::new("  ...").font(mono.clone()).color(muted));
        ui.add(egui::TextEdit::multiline(text).frame(false).font(mono.clone()).desired_rows(1).desired_width(f32::INFINITY));
        ui.label(RichText::new(")").font(mono).color(name));
    });
}

pub fn properties(editor: &mut Editor, ui: &mut Ui, key: &str) {
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let choices = crate::editor::property::inspector::scoped_choices(editor);
    let spacing_tokens: Vec<(String, f32)> = crate::editor::theme::token_rows(&editor.project, &crate::core::project_setting::theme::SPACING).into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.parse::<f32>().ok()?))).collect();
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), label(key).to_string()));
    let ctx = ui.ctx().clone();
    let custom_icons = crate::editor::property::icon_picker::custom_icons(&editor.project);
    let Some(pg) = editor.page_mut() else { return };
    let page = pg.id;
    if key == "FloatingActionButton" {
        let bindings = &mut pg.bindings;
        let o = &mut pg.fab_options;
        crate::editor::property::section(ui, &q, &ff("Visibility"), "opacity animated hidden conditional", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if crate::editor::property::toggle_row(ui, &ff("Conditional"), &mut o.conditional).changed() && !o.conditional { bindings.remove(FAB_VISIBLE); }
            if o.conditional {
                ui.add_space(8.0);
                crate::core::bindings::condition_box(ui, page, FAB_VISIBLE, bindings, &choices);
            }
            ui.add_space(8.0);
            crate::editor::property::opacity::ui(ui, &mut o.opacity, &choices);
            ui.add_space(9.0);
        });
        crate::editor::property::section(ui, &q, &ff("Padding"), "padding spacing", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::editor::property::common_props::padding(ui, ("fab", page), &mut o.padding, &spacing_tokens);
        });
        crate::editor::property::section(ui, &q, &ff("Alignment"), "alignment position", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::editor::property::common_props::alignment(ui, ("fab", page), &mut o.alignment);
        });
        crate::editor::property::section(ui, &q, &ff("Value Key"), "testing key identifier", |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::editor::property::common_props::value_key(ui, ("fab", page), &mut o.value_key);
        });
        crate::editor::property::section(ui, &q, &ff("FAB Properties"), "extended color elevation autofocus", |ui| {
            ui.add_space(-1.0);
            switch_row(ui, &ff("Extended"), None, &mut o.extended);
            ui.add_space(2.0);
            field_label(ui, &ff("Color"), Some((page, FAB_COLOR, VarType::Color, bindings, &choices)));
            if !bound_chip(ui, FAB_COLOR, VarType::Color, bindings) {
                ui.add_space(-1.0);
                ui.allocate_ui(vec2(131.0, 30.0), |ui| crate::editor::property::color_chip(ui, ("fab-color", page), &mut o.color, &theme, ColorRef::theme("Primary")));
            }
            field_label(ui, &ff("Elevation"), Some((page, FAB_ELEVATION, VarType::Double, bindings, &choices)));
            if !bound_chip(ui, FAB_ELEVATION, VarType::Double, bindings) {
                ui.add_space(-3.0);
                number_field(ui, ("fab-elevation", page), 131.0, &mut o.elevation);
            }
            ui.add_space(1.0);
            switch_row(ui, &ff("Autofocus"), Some((page, FAB_AUTOFOCUS, bindings, &choices)), &mut o.autofocus);
            ui.add_space(1.0);
        });
        if o.extended {
            crate::editor::property::section(ui, &q, &ff("Icon"), "icon", |ui| {
                ui.add_space(-1.0);
                crate::editor::property::icon_picker::button_clearable(ui, ("fab-extended-icon", page), &mut o.extended_icon, &custom_icons);
            });
        }
        crate::editor::property::section(ui, &q, &ff("Additional Flutter Properties"), "flutter", |ui| additional_editor(ui, "FloatingActionButton", &mut o.additional));
        return;
    }
    let end = key == "End Drawer";
    let (width_key, elevation_key) = if end { (END_DRAWER_WIDTH, END_DRAWER_ELEVATION) } else { (DRAWER_WIDTH, DRAWER_ELEVATION) };
    let bindings = &mut pg.bindings;
    let o = if end { &mut pg.end_drawer_options } else { &mut pg.drawer_options };
    if q.is_empty() {
        ui.add_space(12.0);
        let hidden = drawer_hidden(&ctx, page, key);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        let button = Rect::from_min_size(row.min, vec2(150.0, 36.0));
        let response = ui.interact(button, ui.id().with(("drawer_hide", key)), Sense::click());
        ui.painter().rect_filled(button, 8, fullapp_theme::color(ui, if response.hovered() { Role::FormAccentHover } else { Role::FormAccent }));
        let text = if hidden { t!("build-left-edit-drawer") } else { t!("build-left-hide-drawer") };
        ui.painter().text(button.center(), Align2::CENTER_CENTER, &text, fullapp_ui::control::semibold(13.0), fullapp_theme::color(ui, Role::AccentText));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &text));
        if response.clicked() { ctx.data_mut(|d| d.insert_temp(hidden_id(page, key), !hidden)); }
        ui.add_space(-3.0);
        crate::editor::property::section_rule(ui);
    }
    crate::editor::property::section(ui, &q, &ff("Visibility"), "opacity animated hidden", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(4.0);
        crate::editor::property::opacity::ui(ui, &mut o.opacity, &choices);
        ui.add_space(10.0);
    });
    crate::editor::property::section(ui, &q, &ff("Drawer Properties"), "width elevation", |ui| {
        ui.add_space(1.0);
        width_cell(ui, page, key, o, width_key, bindings, &choices);
        field_label(ui, &ff("Elevation"), Some((page, elevation_key, VarType::Double, bindings, &choices)));
        if !bound_chip(ui, elevation_key, VarType::Double, bindings) {
            number_field(ui, ("drawer-elevation", page, end), 82.0, &mut o.elevation);
        }
        ui.add_space(-3.0);
    });
    crate::editor::property::section(ui, &q, &ff("Additional Flutter Properties"), "flutter", |ui| additional_editor(ui, "Drawer", &mut o.additional));
}

fn width_cell(ui: &mut Ui, page: u64, key: &str, o: &mut DrawerOptions, binding: &'static str, bindings: &mut crate::core::bindings::Bindings, choices: &[Choice]) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    field_label(ui, &ff("Width"), Some((page, binding, VarType::Double, bindings, choices)));
    let seg = Rect::from_min_size(pos2(top.x + width - 49.0, top.y), vec2(49.0, 21.0));
    ui.painter().rect_filled(seg, 6, fullapp_theme::color(ui, Role::SurfaceRaised));
    for (i, (unit, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(seg.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 17.0));
        let on = o.width_percent == pct;
        if on { ui.painter().rect_filled(r, 4, fullapp_theme::color(ui, Role::BuildPanelChosen)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, unit, FontId::new(10.5, crate::render::bold_family()), if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
        let resp = ui.interact(r, ui.make_persistent_id(("drawer-unit", page, key.to_string(), i)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, t!("build-left-width-unit", unit = unit)));
        if resp.clicked() { o.width_percent = pct; }
    }
    if bound_chip(ui, binding, VarType::Double, bindings) { return; }
    let edit_key = ui.make_persistent_id(("drawer-width-text", page, key.to_string()));
    let shown = o.width.map(|v| crate::render::shaders::dart_double(v as f64)).unwrap_or_default();
    let mut text: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(30.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center).id(edit_key.with("edit")));
    if response.changed() {
        text = crate::editor::property::number_text(&text);
        o.width = text.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        o.width_infinite = false;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(edit_key, text)); } else { ui.data_mut(|d| d.remove::<String>(edit_key)); }
    let r = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(22.0, 22.0));
    let resp = ui.interact(r, ui.make_persistent_id(("drawer-infinity", page, key.to_string())), Sense::click());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), if o.width_infinite { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, o.width_infinite, t!("build-left-width-unit", unit = "∞")));
    if resp.clicked() { o.width_infinite = !o.width_infinite; if o.width_infinite { o.width = None; } }
}

pub fn other_tab(editor: &mut Editor, ui: &mut Ui, tab: RightTab) {
    if tab == RightTab::Actions { crate::editor::property::app_bar::actions(editor, ui); }
}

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
    painter.text(f.center(), Align2::CENTER_CENTER, crate::render::icon_glyph(&icon).to_string(), crate::editor::property::icon_picker::font(&icon, icon_size * s), icon_color.gamma_multiply(alpha));
    Some(f)
}

pub fn drawer_width(o: &DrawerOptions, screen_w: f32, s: f32) -> f32 {
    if o.width_infinite { return screen_w; }
    match o.width { Some(v) if o.width_percent => screen_w * (v / 100.0).clamp(0.0, 1.0), Some(v) => (v * s).min(screen_w), None => (304.0 * s).min(screen_w) }
}


pub fn paint_drawer(painter: &egui::Painter, screen: Rect, s: f32, page: &Page, project: &Project, dark: bool, end: bool) -> Rect {
    let o = if end { &page.end_drawer_options } else { &page.drawer_options };
    let w = drawer_width(o, screen.width(), s);
    painter.rect_filled(screen, 0, crate::editor::left::content::DRAWER_SCRIM);
    let rect = if end { Rect::from_min_max(pos2(screen.right() - w, screen.top()), screen.max) } else { Rect::from_min_size(screen.min, vec2(w, screen.height())) };
    let shadow = egui::epaint::Shadow { offset: [0, 0], blur: (o.elevation.max(0.0) * s).min(255.0) as u8, spread: 0, color: crate::editor::left::content::DRAWER_SHADOW };
    painter.add(shadow.as_shape(rect, 0));
    let alpha = o.opacity.value.value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0);
    painter.rect_filled(rect, 0, crate::render::c32(project.theme.color("Secondary Background", dark)).gamma_multiply(alpha));
    rect
}

pub fn paint_fab_selection(painter: &egui::Painter, rect: Rect, name: &str) {
    let [teal, label] = fullapp_theme::colors(painter.ctx(), [Role::BuildCanvasSelectionTeal, Role::BuildEditorSelectionLabel]);
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, teal), StrokeKind::Inside);
    let g = painter.layout_no_wrap(name.to_string(), FontId::new(11.5, crate::render::bold_family()), label);
    let tag = Rect::from_min_max(pos2(rect.right() + 1.0 - g.size().x - 12.0, rect.top() - 18.0), pos2(rect.right() + 1.0, rect.top() - 1.0));
    painter.rect_filled(tag, CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, teal);
    painter.galley(pos2(tag.left() + 6.0, tag.center().y - g.size().y / 2.0), g, label);
}

pub fn open_drawer(editor: &Editor, ctx: &egui::Context) -> Option<&'static str> {
    let page = editor.page()?;
    let key = match selected(editor, ctx) {
        Some(k) if k != "FloatingActionButton" => k,
        Some(_) => return None,
        None => match page.find_in_slots(editor.selected?)?.0 {
            Slot::Drawer => "Drawer",
            Slot::EndDrawer => "End Drawer",
            _ => return None,
        },
    };
    (!drawer_hidden(ctx, page.id, key)).then_some(key)
}

pub fn canvas(canvas: &mut CanvasView, editor: &mut Editor, ui: &Ui, painter: &egui::Painter, screen: Rect, fab: Option<Rect>, s: f32) -> Option<(Rect, &'static str)> {
    let page = editor.page().cloned()?;
    if let Some(f) = fab {
        if ui.interact(f, ui.id().with("page_fab"), Sense::click()).clicked() { select(editor, ui.ctx(), "FloatingActionButton"); }
        if selected(editor, ui.ctx()) == Some("FloatingActionButton") { paint_fab_selection(painter, f, &name(&page, "FloatingActionButton")); }
    }
    let key = open_drawer(editor, ui.ctx())?;
    let clip = painter.with_clip_rect(screen);
    let rect = paint_drawer(&clip, screen, s, &page, &editor.project, canvas.dark, key == "End Drawer");
    let _ = ui.interact(rect, ui.id().with("page_drawer"), Sense::click());
    Some((rect, key))
}

pub fn paint_drawer_selection(editor: &Editor, ctx: &egui::Context, painter: &egui::Painter, rect: Rect, key: &str) {
    let Some(page) = editor.page() else { return };
    if selected(editor, ctx) == Some(key) { crate::editor::property::app_bar::paint_selection(painter, rect, &name(page, key)); }
}

pub fn drawer_child<'a>(page: &'a Page, key: &str) -> Option<&'a Node> {
    if key == "End Drawer" { page.end_drawer_options.child.as_ref() } else { page.drawer_options.child.as_ref() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> (egui::Context, FlowApp) {
        let ctx = egui::Context::default();
        let app = FlowApp::for_test_sample(&ctx);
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
        assert_eq!(add(&mut app, "FloatingActionButton").as_deref(), Some("FloatingActionButton already exists in the Scaffold."));
        assert!(app.find_widget(id).is_some(), "the FAB's Icon is a widget of the page");
    }

    #[test]
    fn a_second_app_bar_is_refused_as_the_original_does() {
        let (_, mut app) = app();
        if app.page().unwrap().app_bar.is_none() { assert_eq!(add(&mut app, "AppBar"), None); }
        assert_eq!(add(&mut app, "AppBar").as_deref(), Some("AppBar already exists in the Scaffold."));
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
