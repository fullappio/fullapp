//! GENERAL › Nav Bar & App Bar as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 01-general/03-nav-bar-app-bar): the Nav Bar section (Show Nav Bar, its responsive visibility; with two pages or
//! more the Layout card — Nav Bar Style and its preview — and the Styling card of that style; the Pages card with
//! each page's label and icons) and the App Bar section (Add App Bar on new pages, its responsive visibility, and
//! the Styling card: TYPE, STYLE, ICON, TEXT).
//!
//! Settings (`project.settings`): navbar.visibility, navbar.style, navbar.background / selected / unselected /
//! indicator / border, navbar.labels_selected / labels_unselected, navbar.border_width, navbar.radius,
//! navbar.button_radius, navbar.gap, navbar.animation_ms, navbar.alignment, navbar.unselected_border, navbar.haptic,
//! navbar.safe_area, navbar.width (+ navbar.width_unit), navbar.elevation, navbar.button_margin /
//! navbar.button_padding (« l,t,r,b »), navbar.component, navbar.order; each page's `nav_item` and `nav_style`;
//! appbar.show, appbar.visibility, appbar.type, appbar.height (+ appbar.height_unit), appbar.elevation,
//! appbar.background, appbar.back_icon, appbar.icon_size, appbar.icon_color, appbar.font_family, appbar.title_size,
//! appbar.title_color, appbar.text_style. Their effect on the exported code: codegen::main_file (the nav bar) and
//! codegen::page (each page's app bar, settings_visual::apply_app_bar_default for new pages).
use crate::app::{Editing, FlowApp, LeftTab};
use crate::general_controls::*;
use crate::model::{NavItem, Project};
use crate::settings::get;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/resources/ui/pages/nav-bar-and-app-bar/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=_kmrrYNvz9Y";

pub const STYLES: [&str; 4] = ["Flutter Default Nav Bar", "Google Nav Bar", "Floating Nav Bar", "Custom Nav Bar Component"];
pub const APP_BAR_TYPES: [&str; 4] = ["Large Header", "Large Header \u{2192} Back Button", "Back Button \u{2192} Center Title", "Back Button \u{2192} Left Title"];
pub const TIP_ADD_APP_BAR: &str = "When enabled, new pages automatically include an App Bar using these settings.";
pub const TIP_NAV_ICON: &str = "The Nav Bar icon for this page. If active icon is set, it will override this icon when the page is selected.";
pub const TIP_COMPONENT: &str = "A component is nav-bar compatible if it declares:\n• selectedIndex \u{2014} Integer parameter (non-nullable)\n• onItemTapped \u{2014} Action parameter taking one non-nullable Integer argument\n\nAnd has no other required parameters or required child slots.";
pub const TIP_PADDING: &str = "Sets the padding of this Widget. You can set the (Left, Top, Right, Bottom) values independently, or at the same time.";
pub const VISIBILITY_TIPS: [&str; 4] = [
    "Visibility on phone\n\n[screen width smaller than 479.0px]",
    "Visibility on tablet\n\n[screen width between 479.0 and 767.0px]",
    "Visible on tablet (landscape)\n\n[screen width between 767.0 and 991.0px]",
    "Visible on large screens (desktop/laptop)\n\n[screen width greater than 991.0px]",
];
pub const ALIGNMENTS: [(&str, &str); 6] = [
    ("Start", "Start. Place child elements as close to the beginning as possible."),
    ("Center", "Center. Place child elements as close to the middle as possible."),
    ("End", "End. Place child elements as close to the end as possible."),
    ("Space Evenly", "Space Evenly. Evenly space child elements."),
    ("Space Around", "Space Around. Place the free space evenly between the child elements with some extra space at the beginning and end."),
    ("Space Between", "Space Between. Place the free space evenly between the child elements."),
];
/// The device glyphs of the responsive buttons (Lucide: smartphone, tablet, tablet landscape, monitor).
const DEVICES: [char; 4] = ['\u{e163}', '\u{e17e}', '\u{e1cd}', '\u{e11d}'];

const COL: f32 = 280.0;
const FIELD_W: f32 = 264.0;

pub fn style(p: &Project) -> &'static str {
    let s = get(p, "navbar.style", "");
    match s.as_str() {
        "Google Nav Bar" => STYLES[1],
        "Floating Nav Bar" | "Floating" => STYLES[2],
        "Custom Nav Bar Component" => STYLES[3],
        _ => STYLES[0],
    }
}

pub fn nav_visibility(p: &Project) -> crate::responsive::Visibility {
    serde_json::from_str(&get(p, "navbar.visibility", "")).unwrap_or(crate::responsive::Visibility { mobile: true, tablet: true, tablet_landscape: true, desktop: true })
}

pub fn app_bar_visibility(p: &Project) -> crate::responsive::Visibility {
    serde_json::from_str(&get(p, "appbar.visibility", "")).unwrap_or(crate::responsive::Visibility { mobile: true, tablet: true, tablet_landscape: true, desktop: true })
}

pub fn app_bar_type(p: &Project) -> &'static str {
    let t = get(p, "appbar.type", "");
    APP_BAR_TYPES.iter().copied().find(|x| *x == t).unwrap_or(APP_BAR_TYPES[0])
}

/// The App Bar's back icon (an icon picker value): « arrow_back_rounded » unless chosen.
pub fn back_icon(p: &Project) -> String {
    let v = get(p, "appbar.back_icon", "");
    if !v.is_empty() { return v; }
    match get(p, "appbar.back", "").as_str() { "Chevron" => "chevron_left_rounded".into(), _ => "arrow_back_rounded".into() }
}

/// The App Bar's title style: the theme style chosen (Headline Medium), or « Custom ».
pub fn text_style(p: &Project) -> String { get(p, "appbar.text_style", "Headline Medium") }

/// The App Bar's title size, colour and family: the theme style's unless Custom; the fields override them.
pub fn title_size(p: &Project) -> Option<f32> {
    let v = get(p, "appbar.title_size", "");
    if text_style(p) == "Custom" { return v.trim().parse().ok(); }
    v.trim().parse().ok().or(Some(22.0))
}

/// A new nav bar item: « Home » and the outlined home icon (the original gives every page added the same).
pub fn new_item() -> NavItem { NavItem { label: "Home".into(), icon: "home_outlined".into() } }

/// Margin or padding of the nav buttons: left, top, right, bottom (« 4 » alone for all four).
pub fn sides(p: &Project, key: &str) -> Option<[f32; 4]> {
    let v = get(p, key, "");
    let parts: Vec<Option<f32>> = v.split(',').map(|s| s.trim().parse::<f32>().ok().filter(|v| v.is_finite())).collect();
    match parts.as_slice() {
        [Some(a)] => Some([*a; 4]),
        [l, t, r, b] if parts.iter().any(|x| x.is_some()) => Some([l.unwrap_or(0.0), t.unwrap_or(0.0), r.unwrap_or(0.0), b.unwrap_or(0.0)]),
        _ => None,
    }
}

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let card_rect = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card_rect.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt("nav-bar-scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + crate::app_details::INSET;
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(x, ui.cursor().top()), pos2(inner.right() - crate::app_details::INSET, f32::INFINITY)))
                .layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            content(app, &mut child, inner);
            let h = child.min_rect().height();
            ui.allocate_space(vec2(inner.width(), h));
        });
    });
}

/// The icons a Dart file generated with an icon font declares: `static const IconData name = IconData(0xe800, …)`.
pub fn dart_icons(dart: &str) -> Vec<(String, u32)> {
    let mut out = vec![];
    for line in dart.lines() {
        let Some(at) = line.find("IconData(") else { continue };
        let before = line[..at].trim_end().trim_end_matches('=').trim_end();
        let name = before.rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("").to_string();
        let args = &line[at + "IconData(".len()..];
        let code = args.split(|c: char| c == ',' || c == ')').next().unwrap_or("").trim();
        let code = if let Some(h) = code.strip_prefix("0x") { u32::from_str_radix(h, 16).ok() } else { code.parse().ok() };
        if let (false, Some(code)) = (name.is_empty(), code) { out.push((name, code)); }
    }
    out
}

/// Add Custom Icons (the icon picker's Custom tab): the icon font, then the Dart file generated with it; Add icons
/// keeps the font (« theme.icon_fonts ») and its icons (« theme.icons »).
fn custom_icons_dialog(app: &mut FlowApp, ui: &mut Ui) -> bool {
    let id = Id::new("add-custom-icons-dialog");
    let mut font: Option<String> = ui.data(|d| d.get_temp::<String>(id.with("font")));
    let mut dart: Option<String> = ui.data(|d| d.get_temp::<String>(id.with("dart")));
    let mut add = false;
    let keep = modal(ui, id, vec2(540.0, 230.0), "Add Custom Icons", |ui, r| {
        text(ui, pos2(r.left() + 24.0, r.top() + 58.0), Align2::LEFT_CENTER, "Upload an icon font (.ttf), then the Dart file generated with it.", regular(BODY), MUTED);
        text(ui, pos2(r.left() + 24.0, r.top() + 92.0), Align2::LEFT_CENTER, "Icon font file", semibold(BODY), BRIGHT);
        let b = Rect::from_min_size(pos2(r.left() + 24.0, r.top() + 106.0), vec2(r.width() - 48.0, 32.0));
        let br = ui.interact(b, id.with("upload"), Sense::click());
        ui.painter().rect(b, 6.0, if br.hovered() { HOVER } else { POPUP }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        let label = match (&font, &dart) {
            (None, _) => "Upload icon file".to_string(),
            (Some(_), None) => "Upload Dart file".to_string(),
            (Some(f), Some(d)) => format!("{}, {}", crate::media::name(f), crate::media::name(d)),
        };
        let t = text(ui, pos2(b.center().x + 9.0, b.center().y), Align2::CENTER_CENTER, &label, regular(BODY), BRIGHT);
        glyph(ui, pos2(t.left() - 12.0, b.center().y), UPLOAD, 13.0, BRIGHT);
        if br.clicked() {
            let (name, ext): (&str, &[&str]) = if font.is_none() { ("Icon font", &["ttf", "otf"]) } else { ("Dart", &["dart"]) };
            if let Some(path) = crate::file_dialog::FileDialog::new().add_filter(name, ext).pick_file() {
                if font.is_none() {
                    if let Ok(source) = crate::media::import_file(&path, &crate::media::storage_dir(app.path.as_deref())) { font = Some(source); }
                } else if let Ok(text) = std::fs::read_to_string(&path) { dart = Some(text); }
            }
        }
        let cancel = Rect::from_min_size(pos2(r.right() - 182.0, r.bottom() - 56.0), vec2(70.0, 32.0));
        let cr = ui.interact(cancel, id.with("cancel"), Sense::click());
        ui.painter().rect(cancel, 6.0, if cr.hovered() { HOVER } else { POPUP }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        text(ui, cancel.center(), Align2::CENTER_CENTER, "Cancel", regular(BODY), BRIGHT);
        let ok = font.is_some() && dart.as_deref().is_some_and(|d| !dart_icons(d).is_empty());
        let a = Rect::from_min_size(pos2(r.right() - 104.0, r.bottom() - 56.0), vec2(80.0, 32.0));
        let ar = ui.interact(a, id.with("add"), Sense::click());
        ui.painter().rect_filled(a, 6.0, if ok { ACCENT } else { Color32::from_rgb(0x2E, 0x28, 0x6E) });
        text(ui, a.center(), Align2::CENTER_CENTER, "Add icons", regular(BODY), if ok { Color32::WHITE } else { Color32::from_rgb(0x8E, 0x8A, 0xB8) });
        if ok && ar.clicked() { add = true; return false; }
        !cr.clicked()
    });
    if add {
        if let (Some(font), Some(dart)) = (&font, &dart) {
            let family = std::path::Path::new(font).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "CustomIcons".into());
            let mut fonts: std::collections::BTreeMap<String, String> = serde_json::from_str(&get(&app.project, "theme.icon_fonts", "{}")).unwrap_or_default();
            fonts.insert(family.clone(), font.clone());
            app.project.scope().settings.insert("theme.icon_fonts".into(), serde_json::to_string(&fonts).unwrap());
            let mut rows = crate::settings::rows(&app.project, "theme.icons");
            for (name, code) in dart_icons(dart) { rows.push(vec![name, family.clone(), format!("{code:x}")]); }
            crate::settings::set_rows(app.project.scope(), "theme.icons", &rows);
            if !app.project.assets.contains(font) { app.project.scope().assets.push(font.clone()); }
        }
    }
    if keep && !add {
        ui.data_mut(|d| { if let Some(f) = font { d.insert_temp(id.with("font"), f); } if let Some(t) = dart { d.insert_temp(id.with("dart"), t); } });
    } else {
        ui.data_mut(|d| { d.remove::<String>(id.with("font")); d.remove::<String>(id.with("dart")); });
    }
    keep && !add
}

fn content(app: &mut FlowApp, ui: &mut Ui, inner: Rect) {
    // The icon picker's « Add icons »: the dialog over this page.
    let dialog = Id::new("add-custom-icons-open");
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new(crate::icon_picker::OPEN_CUSTOM_ICONS))).unwrap_or(false) { ui.data_mut(|d| d.insert_temp(dialog, true)); }
    if ui.data(|d| d.get_temp::<bool>(dialog).unwrap_or(false)) && !custom_icons_dialog(app, ui) { ui.data_mut(|d| d.remove::<bool>(dialog)); }
    crate::app_assets::header(ui, "Nav Bar & App Bar", "Customize your app's Nav Bar and App Bar styling.",
        &[(crate::app_details::LUCIDE_PLAY, "Tutorial", TUTORIAL), (crate::app_details::LUCIDE_BOOK_OPEN, "Docs", DOCS)]);
    space(ui, ui.available_width(), 17.5);
    if section_title(ui, "nav-bar", "Nav Bar") { nav_bar(app, ui); } else { space(ui, ui.available_width(), 9.5); }
    // The rule between the two sections, across the page's card.
    let r = space(ui, ui.available_width(), 1.0);
    ui.painter().hline(inner.x_range(), r.top() + 0.5, Stroke::new(1.0, Color32::from_rgb(0x1B, 0x1D, 0x20)));
    space(ui, ui.available_width(), 13.0);
    if section_title(ui, "app-bar", "App Bar") { app_bar(app, ui); }
    space(ui, ui.available_width(), 38.0);
}

/// « Nav Bar ⌄ »: bold, foldable, 18 high.
fn section_title(ui: &mut Ui, id: &str, title: &str) -> bool {
    let key = Id::new(("nav-bar-section", id));
    let open = !ui.ctx().data_mut(|d| d.get_persisted::<bool>(key).unwrap_or(false));
    let r = space(ui, ui.available_width(), 18.0);
    let t = text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, title, bold(SECTION), BRIGHT);
    glyph(ui, pos2(t.right() + 14.0, r.center().y + 0.5), if open { CHEVRON_DOWN } else { CHEVRON_RIGHT }, 13.0, MUTED);
    let resp = ui.interact(Rect::from_min_max(t.min - vec2(2.0, 3.0), pos2(t.right() + 22.0, t.bottom() + 3.0)), key.with("h"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { ui.ctx().data_mut(|d| d.insert_persisted(key, open)); }
    open
}

/// The original's switch: a 30 × 17 pill, its knob 14 across. Returns whether it was clicked.
pub fn switch(ui: &mut Ui, id: Id, center: egui::Pos2, on: bool) -> bool {
    let rect = Rect::from_center_size(center, vec2(30.0, 17.0));
    let resp = ui.interact(rect.expand(3.0), id, Sense::click());
    ui.painter().rect_filled(rect, 8.5, if on { crate::app_details::SWITCH_ON } else { crate::app_details::SWITCH_OFF });
    ui.painter().circle_filled(pos2(if on { rect.right() - 8.5 } else { rect.left() + 8.5 }, rect.center().y), 7.0, Color32::WHITE);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// « Responsive Visibility » and its four device buttons from `x` (pitch 40, 30 × 32, the active ones filled).
fn visibility_row(ui: &mut Ui, id: &str, x: f32, cy: f32, value: &mut crate::responsive::Visibility) -> bool {
    let l = text(ui, pos2(x, cy), Align2::LEFT_CENTER, "Responsive Visibility", regular(BODY), MUTED);
    let mut changed = false;
    let flags = [&mut value.mobile, &mut value.tablet, &mut value.tablet_landscape, &mut value.desktop];
    for (i, flag) in flags.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(l.right() + 12.0 + 40.0 * i as f32, cy - 16.0), vec2(30.0, 32.0));
        let resp = ui.interact(r, Id::new(("visibility", id, i)), Sense::click());
        ui.painter().rect(r, 6.0, if *flag { HOVER } else { PAGE }, Stroke::new(1.0, if *flag { Color32::from_rgb(0x2A, 0x30, 0x37) } else { FIELD_BORDER }), StrokeKind::Inside);
        glyph(ui, r.center(), DEVICES[i], 13.0, if *flag { BRIGHT } else { MUTED });
        tip(ui, &resp, VISIBILITY_TIPS[i]);
        if resp.clicked() { *flag = !*flag; changed = true; }
    }
    changed
}

// ------------------------------------------------------------------------------------------------ Nav Bar

fn nav_bar(app: &mut FlowApp, ui: &mut Ui) {
    let left = ui.cursor().left();
    let show = app.project.show_nav_bar;
    if show {
        space(ui, ui.available_width(), 11.0);
        let r = space(ui, ui.available_width(), 32.0);
        let l = text(ui, pos2(left, r.center().y), Align2::LEFT_CENTER, "Show Nav Bar", regular(BODY), MUTED);
        if switch(ui, Id::new("show-nav-bar"), pos2(l.right() + 32.0, r.center().y), true) { app.project.scope().show_nav_bar = false; }
        let mut v = nav_visibility(&app.project);
        if visibility_row(ui, "nav", left + 179.0, r.center().y, &mut v) { app.project.scope().settings.insert("navbar.visibility".into(), serde_json::to_string(&v).unwrap()); }
        space(ui, ui.available_width(), 16.0);
        let enough = crate::settings_visual::nav_pages(&app.project).len() >= 2;
        let custom = style(&app.project) == STYLES[3];
        if enough {
            space(ui, ui.available_width(), 8.0);
            card(ui, "nav-layout", "Layout", "", |ui| layout(app, ui));
            space(ui, ui.available_width(), 16.5);
        }
        let about = if custom { "Add and reorder the pages the Nav Bar switches between. Tab icons and labels are defined in the Nav Bar component." }
            else { "Add, reorder, and customize the pages shown in the Nav Bar." };
        card(ui, "nav-pages", "Pages", about, |ui| pages(app, ui, custom));
        if enough && !custom {
            space(ui, ui.available_width(), 16.5);
            card(ui, "nav-styling", "Styling", "", |ui| styling(app, ui));
        }
        space(ui, ui.available_width(), 21.0);
    } else {
        space(ui, ui.available_width(), 11.0);
        let r = space(ui, ui.available_width(), 20.0);
        let l = text(ui, pos2(left, r.center().y), Align2::LEFT_CENTER, "Show Nav Bar", regular(BODY), MUTED);
        if switch(ui, Id::new("show-nav-bar"), pos2(l.right() + 32.0, r.center().y), false) { app.project.scope().show_nav_bar = true; }
        space(ui, ui.available_width(), 18.5);
    }
}

fn layout(app: &mut FlowApp, ui: &mut Ui) {
    let top = ui.cursor().top() + 1.5;
    let left = ui.cursor().left();
    text(ui, pos2(left, top + 7.0), Align2::LEFT_CENTER, "Nav Bar Style", regular(BODY), MUTED);
    let current = style(&app.project);
    let choices: Vec<String> = STYLES.iter().map(|s| s.to_string()).collect();
    if let Some(c) = dropdown(ui, Id::new("nav-bar-style"), Rect::from_min_size(pos2(left, top + 20.0), vec2(320.0, 32.0)), current, "", &choices, None) {
        app.project.scope().settings.insert("navbar.style".into(), c);
    }
    let custom = style(&app.project) == STYLES[3];
    let px = left + 353.0;
    text(ui, pos2(px, top + 7.0), Align2::LEFT_CENTER, "Preview", regular(BODY), MUTED);
    let mut bottom = top + 52.0;
    if custom {
        bottom = component_section(app, ui, left, top + 62.0);
        let r = Rect::from_min_size(pos2(px - 1.0, top + 20.0), vec2(360.0, 58.0));
        ui.painter().rect_filled(r, 6.0, Color32::from_rgb(0x23, 0x28, 0x2E));
        if let Some(c) = crate::general_settings::nav_bar_component(&app.project) {
            text(ui, r.center(), Align2::CENTER_CENTER, &c.name, regular(BODY), BRIGHT);
        } else {
            let mut job = egui::text::LayoutJob::simple("No nav bar component selected. Pick one in App Settings \u{2192} Nav Bar.".into(), regular(BODY), MUTED, 310.0);
            job.halign = egui::Align::Center;
            let g = ui.fonts_mut(|f| f.layout_job(job));
            ui.painter().galley(pos2(r.center().x, r.center().y - g.size().y / 2.0), g, MUTED);
        }
        bottom = bottom.max(r.bottom());
    } else {
        let google = style(&app.project) == STYLES[1];
        let r = Rect::from_min_size(pos2(px, top + 20.0), vec2(358.0, if google { 24.0 } else { 56.0 }));
        preview(ui, &app.project, r);
        bottom = bottom.max(r.bottom());
    }
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(left + 10.0, bottom)), Sense::hover());
}

/// The nav bar as the app draws it, in `r`: one icon per page (the first selected), labels when shown.
fn preview(ui: &Ui, p: &Project, r: Rect) {
    let pages = crate::settings_visual::nav_pages(p);
    let s = style(p);
    let bg = color_of(p, &get(p, "navbar.background", "Primary Background")).unwrap_or(Color32::WHITE);
    let selected = color_of(p, &get(p, "navbar.selected", "Primary")).unwrap_or(ACCENT);
    let unselected = color_of(p, &get(p, "navbar.unselected", "Secondary Text")).unwrap_or(Color32::GRAY);
    let painter = ui.painter().with_clip_rect(r.expand(1.0));
    let edge = Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3F, 0x46));
    let icon_of = |page: &crate::model::Page, on: bool| {
        let item = page.nav_item.as_ref().unwrap();
        if on && page.nav_style.different_active_icon && !page.nav_style.active_icon.is_empty() { page.nav_style.active_icon.clone() } else { item.icon.clone() }
    };
    if s == STYLES[1] {
        // Google: the selected tab as its icon and label, the others as icons, spread to the end.
        painter.rect(r, 6.0, bg, edge, StrokeKind::Inside);
        let n = pages.len();
        for (i, page) in pages.iter().enumerate() {
            let on = i == 0;
            let c = if on { selected } else { unselected };
            let icon = icon_of(page, on);
            if on {
                let g = painter.text(pos2(r.left() + 12.0, r.center().y), Align2::CENTER_CENTER, crate::icon_picker::glyph(&icon).to_string(), crate::icon_picker::font(&icon, 18.0), c);
                painter.text(pos2(g.right() + 3.0, r.center().y), Align2::LEFT_CENTER, &page.nav_item.as_ref().unwrap().label, semibold(14.0), c);
            } else {
                let cx = r.right() - 12.0 - (r.width() - 24.0) * (n - 1 - i) as f32 / (n.max(2) - 1) as f32 * if n > 2 { 1.0 } else { 0.0 };
                painter.text(pos2(cx, r.center().y), Align2::CENTER_CENTER, crate::icon_picker::glyph(&icon).to_string(), crate::icon_picker::font(&icon, 18.0), c);
            }
        }
        return;
    }
    painter.rect(r, 8.0, bg, edge, StrokeKind::Inside);
    let floating = s == STYLES[2];
    let label_sel = floating || get(p, "navbar.labels_selected", "false") == "true";
    let label_unsel = floating || get(p, "navbar.labels_unselected", "false") == "true";
    let n = pages.len().max(1) as f32;
    // Floating spreads its tabs over the bar's width; the default bar centres each in its share.
    let (x0, w) = if floating { (r.left() + 8.0, r.width() - 16.0) } else { (r.left(), r.width()) };
    for (i, page) in pages.iter().enumerate() {
        let on = i == 0;
        let c = if on { selected } else { unselected };
        let cx = x0 + w * (i as f32 + 0.5) / n;
        let label = (on && label_sel) || (!on && label_unsel);
        let icon = icon_of(page, on);
        let cy = r.center().y - if label { 9.0 } else { 0.0 };
        painter.text(pos2(cx, cy), Align2::CENTER_CENTER, crate::icon_picker::glyph(&icon).to_string(), crate::icon_picker::font(&icon, 20.0), c);
        if label {
            let size = if !floating && on { 14.0 } else { 12.0 };
            painter.text(pos2(cx, cy + 20.0), Align2::CENTER_CENTER, &page.nav_item.as_ref().unwrap().label, regular(size), c);
        }
    }
}

/// Custom Nav Bar Component: the component field, the help, the create button (or the chosen one's contract).
fn component_section(app: &mut FlowApp, ui: &mut Ui, left: f32, top: f32) -> f32 {
    let l = text(ui, pos2(left, top + 7.0), Align2::LEFT_CENTER, "Nav Bar Component", regular(BODY), MUTED);
    let info = Rect::from_center_size(pos2(l.right() + 10.0, top + 7.0), vec2(14.0, 14.0));
    glyph(ui, info.center(), INFO, 12.0, MUTED);
    let ir = ui.interact(info, Id::new("nav-component-info"), Sense::hover());
    if ir.hovered() { let lr = ui.interact(l.union(info), Id::new("nav-component-label"), Sense::hover()); tip_at(ui, &lr, TIP_COMPONENT, true); }
    let chosen: Option<u64> = get(&app.project, "navbar.component", "").parse().ok();
    let current = chosen.and_then(|id| app.project.components.iter().find(|c| c.id == id)).map(|c| (c.id, c.name.clone(), crate::general_settings::nav_bar_contract(c)));
    let compatible: Vec<String> = app.project.components.iter().filter(|c| crate::general_settings::nav_bar_contract(c).is_empty()).map(|c| c.name.clone()).collect();
    let field = Rect::from_min_size(pos2(left, top + 21.0), vec2(320.0, 32.0));
    let shown = current.as_ref().map(|c| c.1.clone()).unwrap_or_default();
    if compatible.is_empty() {
        // The original's empty list.
        let resp = ui.interact(field, Id::new("nav-component-field"), Sense::click());
        frame(ui, field, false, resp.hovered());
        glyph(ui, pos2(field.left() + 17.0, field.center().y), SEARCH, 13.0, MUTED);
        text(ui, pos2(field.left() + 33.0, field.center().y), Align2::LEFT_CENTER, "Choose a component", regular(BODY), MUTED);
        glyph(ui, pos2(field.right() - 16.0, field.center().y), CHEVRON_DOWN, 13.0, MUTED);
        let open_id = Id::new("nav-component-open");
        let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
        if resp.clicked() { open = !open; }
        if open {
            let list = Rect::from_min_size(pos2(field.left(), field.bottom() + 4.0), vec2(field.width(), 40.0));
            egui::Area::new(Id::new("nav-component-list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
                let (r, _) = ui.allocate_exact_size(list.size(), Sense::hover());
                ui.painter().rect(r, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
                text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, "No components available", regular(BODY), MUTED);
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && !resp.hovered()) { open = false; }
        }
        ui.data_mut(|d| d.insert_temp(open_id, open));
    } else if let Some(name) = dropdown(ui, Id::new("nav-component-field"), field, &shown, "Choose a component", &compatible, Some((SEARCH, MUTED))) {
        if let Some(id) = app.project.components.iter().find(|c| c.name == name).map(|c| c.id) { app.project.scope().settings.insert("navbar.component".into(), id.to_string()); }
    }
    let mut y = field.bottom() + 12.0;
    match &current {
        Some((id, _, problems)) => {
            if !problems.is_empty() {
                let g = wrapped(ui, &format!("The selected component does not satisfy the nav bar contract: {}", problems.join(", ")), regular(BODY), RED, 320.0);
                let h = g.size().y;
                ui.painter().galley(pos2(left, y), g, RED);
                y += h + 10.0;
            }
            let b = Rect::from_min_size(pos2(left, y), vec2(150.0, 32.0));
            let resp = ui.interact(b, Id::new("nav-component-edit"), Sense::click());
            ui.painter().rect(b, 6.0, if resp.hovered() { HOVER } else { PAGE }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            text(ui, b.center(), Align2::CENTER_CENTER, "Edit Component", regular(BODY), BRIGHT);
            if resp.clicked() { app.editing = Editing::Component(*id); app.left = LeftTab::Pages; }
            y = b.bottom();
        }
        None => {
            let g = wrapped(ui, "Pick a compatible component, or create one pre-wired to your Nav Bar pages.", regular(12.0), MUTED, 320.0);
            let h = g.size().y;
            ui.painter().galley(pos2(left, y - 2.0), g, MUTED);
            y += h + 10.0;
            let b = Rect::from_min_size(pos2(left, y + 4.0), vec2(222.0, 32.0));
            let resp = ui.interact(b, Id::new("nav-component-create"), Sense::click());
            ui.painter().rect_filled(b, 6.0, if resp.hovered() { Color32::from_rgb(0x55, 0x45, 0xF0) } else { crate::app_details::SWITCH_ON });
            glyph(ui, pos2(b.left() + 23.0, b.center().y), PLUS, 13.0, Color32::WHITE);
            text(ui, pos2(b.left() + 37.0, b.center().y), Align2::LEFT_CENTER, "Create Nav Bar Component", regular(BODY), Color32::WHITE);
            tip(ui, &resp, "Creates a component with one tab per Nav Bar page, using each page's icon and label, with selectedIndex and onItemTapped already wired.");
            if resp.clicked() {
                match crate::general_settings::create_nav_bar_component(app.project.scope()) {
                    Ok(id) => { app.project.scope().settings.insert("navbar.component".into(), id.to_string()); }
                    Err(e) => app.toast(format!("Could not create a nav bar component: {e}")),
                }
            }
            y = b.bottom() + 30.0;
        }
    }
    y
}

fn pages(app: &mut FlowApp, ui: &mut Ui, custom: bool) {
    let left = ui.cursor().left();
    let mut y = ui.cursor().top() - 3.0;
    let nav = crate::settings_visual::nav_pages(&app.project);
    let rows: Vec<u64> = nav.iter().map(|p| p.id).collect();
    if rows.len() < 2 {
        let warn = Rect::from_min_size(pos2(left, y), vec2(text_width(ui, "Add at least two pages to display the Nav Bar.") + 54.0, 42.0));
        ui.painter().rect(warn, 6.0, WARN_FILL, Stroke::new(1.0, WARN_BORDER), StrokeKind::Inside);
        glyph(ui, pos2(warn.left() + 20.0, warn.center().y), WARNING, 14.0, WARN);
        text(ui, pos2(warn.left() + 39.0, warn.center().y), Align2::LEFT_CENTER, "Add at least two pages to display the Nav Bar.", regular(BODY), BRIGHT);
        y = warn.bottom() + 15.0;
    }
    // « Choose a page to add » (the pages not in the bar yet, with a search) and « + Add Page ».
    let field = Rect::from_min_size(pos2(left, y), vec2(420.0, 32.0));
    let choice_id = Id::new("nav-page-choice");
    let mut chosen: Option<u64> = ui.data(|d| d.get_temp::<u64>(choice_id));
    let candidates: Vec<(u64, String)> = app.project.pages.iter().filter(|p| p.nav_item.is_none()).map(|p| (p.id, p.name.clone())).collect();
    if chosen.is_some_and(|c| !candidates.iter().any(|(id, _)| *id == c)) { chosen = None; }
    page_choice(ui, field, &candidates, &mut chosen);
    let add = Rect::from_min_size(pos2(field.right() + 8.0, y), vec2(114.0, 32.0));
    let resp = ui.interact(add, Id::new("nav-add-page"), Sense::click());
    let enabled = chosen.is_some();
    ui.painter().rect(add, 6.0, if enabled && resp.hovered() { HOVER } else { PAGE }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let c = if enabled { BRIGHT } else { Color32::from_rgb(0x5C, 0x63, 0x6B) };
    glyph(ui, pos2(add.left() + 27.0, add.center().y), PLUS, 13.0, c);
    text(ui, pos2(add.left() + 42.0, add.center().y), Align2::LEFT_CENTER, "Add Page", regular(BODY), c);
    if enabled && resp.clicked() {
        if let Some(page) = chosen.and_then(|id| app.project.scope().pages.iter_mut().find(|p| p.id == id)) { page.nav_item = Some(new_item()); }
        let mut order: Vec<u64> = rows.clone();
        order.extend(chosen);
        app.project.scope().settings.insert("navbar.order".into(), serde_json::to_string(&order).unwrap());
        chosen = None;
    }
    match chosen { Some(c) => ui.data_mut(|d| d.insert_temp(choice_id, c)), None => ui.data_mut(|d| d.remove::<u64>(choice_id)) }
    y = field.bottom() + 16.0;
    // The pages, each a card that unfolds its editor.
    let width = 931.0f32.min(ui.available_width());
    let mut remove = None;
    let mut moved: Option<(usize, usize)> = None;
    for (i, id) in rows.iter().enumerate() {
        let open_id = Id::new(("nav-page-open", *id));
        let open = !custom && ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
        let top = y;
        let header = Rect::from_min_size(pos2(left, top), vec2(width, 44.0));
        let name = app.project.page(*id).map(|p| p.name.clone()).unwrap_or_default();
        // The grip (drag to reorder), the page glyph, the name.
        let grip = Rect::from_center_size(pos2(left + 23.0, header.center().y), vec2(14.0, 20.0));
        let gr = ui.interact(grip, Id::new(("nav-grip", *id)), Sense::drag());
        glyph(ui, grip.center(), GRIP, 12.0, MUTED);
        if gr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::Grab); }
        if gr.dragged() {
            if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                let to = ((p.y - (header.top() - 52.0 * i as f32)) / 52.0).floor().clamp(0.0, rows.len() as f32 - 1.0) as usize;
                if to != i { moved = Some((i, to)); }
            }
        }
        page_glyph(ui, pos2(left + 45.0, header.center().y), MUTED);
        text(ui, pos2(left + 58.0, header.center().y), Align2::LEFT_CENTER, &name, semibold(BODY), BRIGHT);
        let bin = icon_button(ui, pos2(header.right() - 43.0, header.center().y), TRASH, Id::new(("nav-remove", *id)), "Remove page from Nav Bar");
        if bin.clicked() { remove = Some(*id); }
        if !custom {
            let chev = Rect::from_center_size(pos2(header.right() - 19.0, header.center().y), vec2(20.0, 20.0));
            glyph(ui, chev.center(), if open { CHEVRON_DOWN } else { CHEVRON_RIGHT }, 13.0, MUTED);
            let hr = ui.interact(Rect::from_min_max(pos2(left + 60.0, header.top()), pos2(header.right() - 64.0, header.bottom())), Id::new(("nav-page-header", *id)), Sense::click());
            let cr = ui.interact(chev, Id::new(("nav-page-chevron", *id)), Sense::click());
            if hr.clicked() || cr.clicked() { ui.data_mut(|d| d.insert_temp(open_id, !open)); }
        }
        let mut bottom = header.bottom();
        if open {
            ui.painter().hline(header.x_range(), header.bottom(), Stroke::new(1.0, Color32::from_rgb(0x1A, 0x1D, 0x21)));
            bottom = item_editor(app, ui, *id, Rect::from_min_max(pos2(left + 16.0, header.bottom()), pos2(header.right() - 16.0, header.bottom())));
        }
        let card = Rect::from_min_max(header.min, pos2(header.right(), bottom));
        ui.painter().rect_stroke(card, 8.0, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        y = card.bottom() + 8.0;
    }
    if let Some((from, to)) = moved {
        let mut order = rows.clone();
        let v = order.remove(from);
        order.insert(to, v);
        app.project.scope().settings.insert("navbar.order".into(), serde_json::to_string(&order).unwrap());
    }
    if let Some(id) = remove {
        if let Some(page) = app.project.scope().pages.iter_mut().find(|p| p.id == id) { page.nav_item = None; }
        let order: Vec<u64> = rows.iter().copied().filter(|r| *r != id).collect();
        app.project.scope().settings.insert("navbar.order".into(), serde_json::to_string(&order).unwrap());
    }
    let end = if rows.is_empty() { field.bottom() } else { y - 1.0 };
    ui.allocate_rect(Rect::from_min_max(pos2(left, ui.cursor().top()), pos2(left + 10.0, end)), Sense::hover());
}

fn text_width(ui: &Ui, s: &str) -> f32 { ui.fonts_mut(|f| f.layout_no_wrap(s.to_string(), regular(BODY), BRIGHT)).size().x }

/// The page mark of the original's lists: a sheet with lines, a second sheet behind it.
pub fn page_glyph(ui: &Ui, c: egui::Pos2, color: Color32) {
    let p = ui.painter();
    let front = Rect::from_center_size(c + vec2(1.0, 1.0), vec2(10.0, 11.0));
    p.rect_stroke(front, 2.0, Stroke::new(1.2, color), StrokeKind::Inside);
    for i in 0..3 { let y = front.top() + 3.5 + 2.2 * i as f32; p.line_segment([pos2(front.left() + 2.5, y), pos2(front.right() - 2.5, y)], Stroke::new(1.0, color)); }
    p.line_segment([pos2(front.left() - 2.0, front.bottom() - 2.0), pos2(front.left() - 2.0, front.top() - 1.0)], Stroke::new(1.2, color));
    p.line_segment([pos2(front.left() - 2.0, front.top() - 2.0), pos2(front.right() - 2.0, front.top() - 2.0)], Stroke::new(1.2, color));
}

/// « Choose a page to add »: a search field; open, the pages that can be added (or « No matching pages » / « No
/// pages available »).
fn page_choice(ui: &mut Ui, field: Rect, candidates: &[(u64, String)], chosen: &mut Option<u64>) {
    let id = Id::new("nav-page-field");
    let open_id = id.with("open");
    let q_id = id.with("q");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let mut query = ui.data(|d| d.get_temp::<String>(q_id).unwrap_or_default());
    let edit_id = id.with("edit");
    let focused = ui.memory(|m| m.has_focus(edit_id));
    frame(ui, field, focused, false);
    if focused { ui.painter().rect_stroke(field.shrink(1.0), 5.0, Stroke::new(1.0, FOCUS.gamma_multiply(0.45)), StrokeKind::Inside); }
    let shown = chosen.and_then(|c| candidates.iter().find(|(id, _)| *id == c)).map(|(_, n)| n.clone());
    if shown.is_some() && !focused { page_glyph(ui, pos2(field.left() + 17.0, field.center().y), MUTED); } else { glyph(ui, pos2(field.left() + 17.0, field.center().y), SEARCH, 13.0, MUTED); }
    glyph(ui, pos2(field.right() - 16.0, field.center().y), CHEVRON_DOWN, 13.0, MUTED);
    let inner = Rect::from_min_max(field.min + vec2(33.0, 1.0), field.max - vec2(30.0, 1.0));
    if !focused && !open {
        if let Some(name) = &shown { text(ui, pos2(inner.left(), field.center().y), Align2::LEFT_CENTER, name, regular(BODY), BRIGHT); }
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let hint = if shown.is_some() && !focused { "" } else { "Choose a page to add" };
    let resp = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut query).id(edit_id).frame(false).font(regular(BODY)).text_color(BRIGHT)
        .hint_text(egui::RichText::new(hint).font(regular(BODY)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    if resp.gained_focus() || resp.clicked() { open = true; }
    if open {
        let shown: Vec<&(u64, String)> = candidates.iter().filter(|(_, n)| n.to_lowercase().contains(&query.to_lowercase())).collect();
        let rows = shown.len().max(1);
        let list = Rect::from_min_size(pos2(field.left(), field.bottom() + 4.0), vec2(field.width(), 8.0 + 32.0 * rows as f32));
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (r, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(r, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            if shown.is_empty() {
                let msg = if candidates.is_empty() { "No pages available" } else { "No matching pages" };
                text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, msg, regular(BODY), MUTED);
            }
            for (i, (pid, name)) in shown.iter().enumerate() {
                let row = Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 4.0 + 32.0 * i as f32), vec2(r.width() - 8.0, 32.0));
                let rr = ui.interact(row, id.with(("page", i)), Sense::click());
                if rr.hovered() || *chosen == Some(*pid) { ui.painter().rect_filled(row, 4.0, HOVER); }
                page_glyph(ui, pos2(row.left() + 14.0, row.center().y), MUTED);
                text(ui, pos2(row.left() + 29.0, row.center().y), Align2::LEFT_CENTER, name, regular(BODY), BRIGHT);
                if rr.clicked() { *chosen = Some(*pid); open = false; ui.memory_mut(|m| m.surrender_focus(edit_id)); query.clear(); }
            }
        });
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !field.contains(p) && !area.response.rect.contains(p))) {
            open = false;
            ui.memory_mut(|m| m.surrender_focus(edit_id));
            query.clear();
        }
    }
    ui.data_mut(|d| { d.insert_temp(open_id, open); d.insert_temp(q_id, query); });
}

/// A page's editor in the Pages card: Label, Nav Bar Icon (folding), Icon Size; Different Active Icon and, on, the
/// Active Icon and its size. Returns the editor's bottom.
fn item_editor(app: &mut FlowApp, ui: &mut Ui, id: u64, area: Rect) -> f32 {
    let left = area.left();
    let w = 441.0;
    let rx = left + w + 17.0;
    let top = area.top();
    let custom_icons = crate::icon_picker::custom_icons(&app.project);
    let Some(page) = app.project.scope().pages.iter_mut().find(|p| p.id == id) else { return top };
    let item = page.nav_item.get_or_insert_with(new_item);
    // Label: a text that grows with its lines.
    text(ui, pos2(left, top + 28.0), Align2::LEFT_CENTER, "Label", regular(BODY), MUTED);
    let label_id = Id::new(("nav-label", id));
    let g = wrapped(ui, if item.label.is_empty() { " " } else { &item.label }, regular(BODY), BRIGHT, w - 20.0);
    let lh = (g.size().y + 16.0).max(32.0);
    let lr = Rect::from_min_size(pos2(left, top + 40.0), vec2(w, lh));
    let focused = ui.memory(|m| m.has_focus(label_id));
    frame(ui, lr, focused, false);
    if focused { ui.painter().rect_stroke(lr.shrink(1.0), 5.0, Stroke::new(1.0, FOCUS.gamma_multiply(0.45)), StrokeKind::Inside); }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(lr.shrink2(vec2(10.0, 8.0))).layout(egui::Layout::top_down(egui::Align::Min)));
    child.add_sized(lr.shrink2(vec2(10.0, 8.0)).size(), egui::TextEdit::multiline(&mut item.label).id(label_id).frame(false).font(regular(BODY)).text_color(BRIGHT)
        .margin(egui::Margin::ZERO).desired_rows(1));
    // Nav Bar Icon: a folding title (ⓘ on hover), the picker.
    let fold_id = Id::new(("nav-icon-open", id));
    let icon_open = ui.data(|d| d.get_temp::<bool>(fold_id).unwrap_or(true));
    let ty = lr.bottom() + 28.0;
    let t = text(ui, pos2(left, ty), Align2::LEFT_CENTER, "Nav Bar Icon", semibold(BODY), MUTED);
    let title_r = Rect::from_min_max(pos2(left, ty - 10.0), pos2(left + w, ty + 10.0));
    let tr = ui.interact(title_r, Id::new(("nav-icon-title", id)), Sense::click());
    if tr.hovered() || !icon_open {
        // The ⓘ beside the title and, the pointer on the title, its tooltip under it.
        let i = Rect::from_center_size(pos2(t.right() + 10.0, ty), vec2(14.0, 14.0));
        glyph(ui, i.center(), INFO, 12.0, MUTED);
        let lr = ui.interact(t.union(i), Id::new(("nav-icon-info", id)), Sense::hover());
        if tr.hovered() { tip_at(ui, &lr, TIP_NAV_ICON, true); }
    }
    glyph(ui, pos2(left + w - 6.0, ty), if icon_open { CHEVRON_DOWN } else { CHEVRON_RIGHT }, 13.0, MUTED);
    if tr.clicked() { ui.data_mut(|d| d.insert_temp(fold_id, !icon_open)); }
    let mut y = ty + 12.0;
    if icon_open {
        let r = Rect::from_min_size(pos2(left, y + 8.0), vec2(w, 32.0));
        icon_field(ui, Id::new(("nav-icon", id)), r, &mut item.icon, &custom_icons);
        y = r.bottom() + 12.0;
        text(ui, pos2(left, y + 6.0), Align2::LEFT_CENTER, "Icon Size", regular(BODY), MUTED);
        let sr = Rect::from_min_size(pos2(left, y + 20.0), vec2(60.0, 32.0));
        size_field(ui, Id::new(("nav-icon-size", id)), sr, &mut page.nav_style.icon_size);
        y = sr.bottom();
    }
    // Different Active Icon.
    let style = &mut page.nav_style;
    text(ui, pos2(rx, top + 32.0), Align2::LEFT_CENTER, "Different Active Icon", regular(BODY), MUTED);
    if switch(ui, Id::new(("nav-active-switch", id)), pos2(area.right() - 15.0, top + 32.0), style.different_active_icon) {
        style.different_active_icon = !style.different_active_icon;
        if style.active_icon.is_empty() { style.active_icon = "home".into(); }
    }
    let mut ry = top + 32.0;
    if style.different_active_icon {
        text(ui, pos2(rx, top + 75.0), Align2::LEFT_CENTER, "Active Icon", semibold(BODY), MUTED);
        glyph(ui, pos2(area.right() - 6.0, top + 75.0), CHEVRON_DOWN, 13.0, MUTED);
        let r = Rect::from_min_size(pos2(rx, top + 95.0), vec2(area.right() - rx, 32.0));
        icon_field(ui, Id::new(("nav-active-icon", id)), r, &mut style.active_icon, &custom_icons);
        text(ui, pos2(rx, r.bottom() + 18.0), Align2::LEFT_CENTER, "Icon Size", regular(BODY), MUTED);
        let sr = Rect::from_min_size(pos2(rx, r.bottom() + 32.0), vec2(60.0, 32.0));
        size_field(ui, Id::new(("nav-active-size", id)), sr, &mut style.active_icon_size);
        ry = sr.bottom();
    }
    y.max(ry) + 15.0
}

/// An icon field: the glyph and the icon's name; a click opens the icon picker (Material, Font Awesome, Custom).
fn icon_field(ui: &mut Ui, id: Id, r: Rect, value: &mut String, custom: &[String]) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.data_mut(|d| d.insert_temp(Id::new("icon_picker_wide"), true));
    let before = child.cursor().min;
    crate::icon_picker::button(&mut child, id, value, custom);
    child.data_mut(|d| d.remove::<bool>(Id::new("icon_picker_wide")));
    let _ = before;
}

/// A size field (« 24.0 »): digits and a point; empty is the default (24).
fn size_field(ui: &mut Ui, id: Id, r: Rect, value: &mut Option<f32>) {
    let buf_id = id.with("buf");
    let edit_id = id.with("edit");
    let was = ui.data(|d| d.get_temp::<bool>(id.with("was")).unwrap_or(false));
    let shown = match value { Some(v) => crate::codegen::dart_f32(*v), None => String::new() };
    let mut buf = if was { ui.data(|d| d.get_temp::<String>(buf_id)).unwrap_or_else(|| shown.clone()) } else if value.is_none() && !ui.data(|d| d.get_temp::<bool>(id.with("emptied")).unwrap_or(false)) { "24.0".into() } else { shown.clone() };
    let focused = ui.memory(|m| m.has_focus(edit_id));
    frame(ui, r, focused, false);
    let inner = r.shrink2(vec2(10.0, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut buf).id(edit_id).frame(false).font(regular(BODY)).text_color(BRIGHT)
        .margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    if resp.changed() { buf = filter_number(&buf, Digits { decimal: true, max_digits: 18 }); }
    if resp.has_focus() {
        ui.data_mut(|d| { d.insert_temp(buf_id, buf.clone()); d.insert_temp(id.with("was"), true); });
    } else if was {
        let v = buf.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        *value = v;
        ui.data_mut(|d| { d.remove::<String>(buf_id); d.remove::<bool>(id.with("was")); d.insert_temp(id.with("emptied"), v.is_none()); });
    }
}

/// The Styling card of the chosen style (Flutter Default, Google, Floating).
fn styling(app: &mut FlowApp, ui: &mut Ui) {
    let left = ui.cursor().left();
    let top = ui.cursor().top() - 1.5;
    let s = style(&app.project);
    let standard = s == STYLES[0];
    let col = |i: usize| left + COL * i as f32;
    let color = |app: &mut FlowApp, ui: &mut Ui, i: usize, y: f32, key: &str, name: &str, default: &str| {
        text(ui, pos2(col(i), y), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
        color_field_at(app, ui, key, Rect::from_min_size(pos2(col(i), y + 13.0), vec2(FIELD_W, 32.0)), default, "Unset", false, col(i) - 7.0);
    };
    color(app, ui, 0, top + 7.0, "navbar.background", "Nav Bar Color", "Primary Background");
    color(app, ui, 1, top + 7.0, "navbar.selected", if standard { "Selected Icon Color" } else { "Selected Icon & Text Color" }, "Primary");
    color(app, ui, 2, top + 7.0, "navbar.unselected", if standard { "Unselected Icon Color" } else { "Unselected Icon & Text Color" }, "Secondary Text");
    let mut bottom;
    if standard {
        let y = top + 93.0;
        for (i, (key, name)) in [("navbar.labels_selected", "Show Labels (Selected)"), ("navbar.labels_unselected", "Show Labels (Unselected)")].into_iter().enumerate() {
            let l = text(ui, pos2(col(i), y), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
            let _ = l;
            let on = get(&app.project, key, "false") == "true";
            if switch(ui, Id::new(("nav-switch", key)), pos2(col(i) + FIELD_W - 15.0, y), on) { app.project.scope().settings.insert(key.into(), (!on).to_string()); }
        }
        bottom = y + 10.0;
    } else {
        color(app, ui, 3, top + 7.0, "navbar.indicator", "Selected Background Color", "");
        let num = |app: &mut FlowApp, ui: &mut Ui, i: usize, y: f32, key: &str, name: &str| {
            text(ui, pos2(col(i), y), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
            number_field(ui, app.project.scope(), key, Rect::from_min_size(pos2(col(i), y + 13.0), vec2(FIELD_W, 32.0)), Digits { decimal: true, max_digits: 18 }, "", None);
        };
        let y2 = top + 79.0;
        if s == STYLES[1] {
            num(app, ui, 0, y2, "navbar.border_width", "Border Width");
            num(app, ui, 1, y2, "navbar.button_radius", "Border Radius");
            color(app, ui, 2, y2, "navbar.border", "Border Color", "");
            num(app, ui, 3, y2, "navbar.gap", "Gap Between Icon and Text");
            let y3 = y2 + 72.0;
            text(ui, pos2(col(0), y3), Align2::LEFT_CENTER, "Animation Duration (ms)", regular(BODY), MUTED);
            number_field(ui, app.project.scope(), "navbar.animation_ms", Rect::from_min_size(pos2(col(0), y3 + 13.0), vec2(FIELD_W, 32.0)), Digits { decimal: false, max_digits: 18 }, "", None);
            let y4 = y3 + 83.0;
            edges(app, ui, col(0), y4, "navbar.button_margin", "Nav Button Margin", false);
            edges(app, ui, col(1), y4, "navbar.button_padding", "Nav Button Padding", true);
            alignment(app, ui, col(2), y4);
            let y5 = y4 + 189.0;
            for (i, (key, name, default)) in [("navbar.unselected_border", "Show Unselected Border", false), ("navbar.haptic", "Haptic Feedback", false), ("navbar.safe_area", "Safe Area", false)].into_iter().enumerate() {
                text(ui, pos2(col(i), y5), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
                let on = get(&app.project, key, if default { "true" } else { "false" }) == "true";
                if switch(ui, Id::new(("nav-switch", key)), pos2(col(i) + FIELD_W - 15.0, y5), on) { app.project.scope().settings.insert(key.into(), (!on).to_string()); }
            }
            bottom = y5 + 10.0;
        } else {
            // Floating: Width (PX / % and ∞), Border Radius, Elevation, Button Border Radius.
            text(ui, pos2(col(0), y2), Align2::LEFT_CENTER, "Width", regular(BODY), MUTED);
            let unit = get(&app.project, "navbar.width_unit", "PX");
            let toggle = Rect::from_min_size(pos2(col(0) + FIELD_W - 47.0, y2 - 9.0), vec2(47.0, 18.0));
            if let Some(u) = segmented(ui, Id::new("navbar-width-unit"), toggle, &["PX", "%"], if unit == "%" { 1 } else { 0 }, bold(10.0)) {
                app.project.scope().settings.insert("navbar.width_unit".into(), if u == 1 { "%".into() } else { "PX".into() });
            }
            let unit = get(&app.project, "navbar.width_unit", "PX");
            let key = if unit == "%" { "navbar.width_pct" } else { "navbar.width" };
            let out = number_field(ui, app.project.scope(), key, Rect::from_min_size(pos2(col(0), y2 + 13.0), vec2(FIELD_W, 32.0)), Digits { decimal: true, max_digits: 18 }, "",
                if unit == "%" { None } else { Some((INFINITY, "Set to infinity")) });
            if out.suffix_clicked { app.project.scope().settings.insert("navbar.width".into(), "inf".into()); }
            num(app, ui, 1, y2, "navbar.radius", "Border Radius");
            num(app, ui, 2, y2, "navbar.elevation", "Elevation");
            num(app, ui, 3, y2, "navbar.button_radius", "Button Border Radius");
            let y4 = y2 + 88.0;
            edges(app, ui, col(0), y4, "navbar.button_margin", "Nav Button Margin", false);
            edges(app, ui, col(1), y4, "navbar.button_padding", "Nav Button Padding", true);
            bottom = y4 + 150.0;
        }
    }
    bottom += 0.0;
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(left + 10.0, bottom)), Sense::hover());
}

/// A « Nav Button … » block: the truncated name on two lines, Independent Padding, the spacing token and Reset, and
/// the T / L / R / B box whose sides are typed in place.
fn edges(app: &mut FlowApp, ui: &mut Ui, x: f32, y: f32, key: &str, name: &str, with_tip: bool) {
    let l1 = text(ui, pos2(x, y - 6.0), Align2::LEFT_CENTER, "Nav", regular(BODY), MUTED);
    let l2 = text(ui, pos2(x, y + 11.0), Align2::LEFT_CENTER, "Button ...", regular(BODY), MUTED);
    let lr = ui.interact(l1.union(l2), Id::new(("edges-label", key)), Sense::hover());
    if with_tip { tip(ui, &lr, TIP_PADDING); } else { let _ = name; }
    let independent_id = Id::new(("edges-independent", key));
    let independent = ui.data(|d| d.get_temp::<bool>(independent_id).unwrap_or(true));
    // Independent / uniform sides: a two-cell toggle of glyphs.
    let track = Rect::from_min_size(pos2(x + 65.0, y - 10.0), vec2(79.0, 24.0));
    ui.painter().rect_filled(track, 5.0, TRACK);
    for (i, (ch, name)) in [(crate::app::LUCIDE_SCAN, "Independent Padding"), (crate::app::LUCIDE_SQUARE, "Uniform Padding")].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(track.left() + 2.0 + 37.5 * i as f32, track.top() + 2.0), vec2(37.5, 20.0));
        let r = ui.interact(cell, Id::new(("edges-mode", key, i)), Sense::click());
        let on = (i == 0) == independent;
        if on { ui.painter().rect(cell, 4.0, PAGE, Stroke::new(1.0, Color32::from_rgb(0x1C, 0x1F, 0x24)), StrokeKind::Inside); }
        glyph(ui, cell.center(), ch, 12.0, if on { BRIGHT } else { MUTED });
        tip(ui, &r, name);
        if r.clicked() { ui.data_mut(|d| d.insert_temp(independent_id, i == 0)); }
    }
    icon_button(ui, pos2(x + 220.0, y + 2.0), '\u{e0f3}', Id::new(("edges-token", key)), "Set from spacing design token");
    let reset = icon_button(ui, pos2(x + 248.0, y + 2.0), '\u{e148}', Id::new(("edges-reset", key)), "Reset Padding");
    if reset.clicked() { app.project.scope().settings.remove(key); }
    let bx = Rect::from_min_size(pos2(x, y + 26.0), vec2(FIELD_W, 129.0));
    ui.painter().rect(bx, 6.0, PAGE, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let mut v: [String; 4] = match sides(&app.project, key) { Some(s) => s.map(|x| if x == 0.0 { String::new() } else { crate::codegen::dart_f32(x) }), None => Default::default() };
    let before = v.clone();
    // Left, top, right, bottom: where the original puts its letters.
    let spots = [(bx.left() + 40.0, bx.center().y, "L"), (bx.center().x, bx.top() + 33.0, "T"), (bx.right() - 40.0, bx.center().y, "R"), (bx.center().x, bx.bottom() - 32.0, "B")];
    for (i, (cx, cy, letter)) in spots.into_iter().enumerate() {
        let r = Rect::from_center_size(pos2(cx, cy), vec2(34.0, 18.0));
        let eid = Id::new(("edges-edit", key, i));
        let focused = ui.memory(|m| m.has_focus(eid));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let resp = child.add_sized(r.size(), egui::TextEdit::singleline(&mut v[i]).id(eid).frame(false).font(regular(12.0)).text_color(BRIGHT)
            .horizontal_align(egui::Align::Center).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center)
            .hint_text(egui::RichText::new(letter).font(semibold(12.0)).color(Color32::from_rgb(0xC8, 0xCC, 0xD1))));
        if resp.changed() {
            v[i] = filter_number(&v[i], Digits { decimal: true, max_digits: 6 });
            if !independent { let s = v[i].clone(); v = [s.clone(), s.clone(), s.clone(), s]; }
        }
        let _ = focused;
        // The handles on the box's edges.
        let (hx, hy) = match i { 0 => (bx.left() + 5.0, bx.center().y), 1 => (bx.center().x, bx.top() + 5.0), 2 => (bx.right() - 5.0, bx.center().y), _ => (bx.center().x, bx.bottom() - 5.0) };
        let handle = if i % 2 == 0 { Rect::from_center_size(pos2(hx, hy), vec2(3.0, 12.0)) } else { Rect::from_center_size(pos2(hx, hy), vec2(12.0, 3.0)) };
        ui.painter().rect_filled(handle, 1.5, Color32::from_rgb(0x4A, 0x50, 0x57));
    }
    if v != before {
        let all_empty = v.iter().all(|s| s.trim().is_empty());
        if all_empty { app.project.scope().settings.remove(key); }
        else { app.project.scope().settings.insert(key.into(), [&v[0], &v[1], &v[2], &v[3]].iter().map(|s| if s.trim().is_empty() { "0".to_string() } else { s.to_string() }).collect::<Vec<_>>().join(",")); }
    }
}

/// Nav Button Alignment: six buttons in a track (Start by default).
fn alignment(app: &mut FlowApp, ui: &mut Ui, x: f32, y: f32) {
    text(ui, pos2(x, y - 6.0), Align2::LEFT_CENTER, "Nav Button Alignment", regular(BODY), MUTED);
    let current = get(&app.project, "navbar.alignment", "Start");
    let track = Rect::from_min_size(pos2(x, y + 7.0), vec2(360.0, 30.0));
    ui.painter().rect_filled(track, 6.0, TRACK);
    const GLYPHS: [char; 6] = ['\u{e276}', '\u{e270}', '\u{e272}', '\u{e27a}', '\u{e278}', '\u{e27c}'];
    for (i, (name, tooltip)) in ALIGNMENTS.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(track.left() + 2.0 + 59.33 * i as f32, track.top() + 2.0), vec2(58.0, 26.0));
        let r = ui.interact(cell, Id::new(("nav-alignment", i)), Sense::click());
        let on = *name == current;
        if on { ui.painter().rect(cell, 5.0, PAGE, Stroke::new(1.0, Color32::from_rgb(0x1C, 0x1F, 0x24)), StrokeKind::Inside); }
        glyph(ui, cell.center(), GLYPHS[i], 13.0, if on { BRIGHT } else { MUTED });
        tip(ui, &r, tooltip);
        if r.clicked() { app.project.scope().settings.insert("navbar.alignment".into(), name.to_string()); }
    }
}

// ------------------------------------------------------------------------------------------------ App Bar

fn app_bar(app: &mut FlowApp, ui: &mut Ui) {
    let left = ui.cursor().left();
    space(ui, ui.available_width(), 10.5);
    let r = space(ui, ui.available_width(), 32.0);
    let l = text(ui, pos2(left, r.center().y), Align2::LEFT_CENTER, "Add App Bar on new pages", regular(BODY), MUTED);
    let i = Rect::from_center_size(pos2(l.right() + 15.0, r.center().y), vec2(14.0, 14.0));
    glyph(ui, i.center(), INFO, 12.0, MUTED);
    let ir = ui.interact(i, Id::new("add-app-bar-info"), Sense::hover());
    tip(ui, &ir, TIP_ADD_APP_BAR);
    let on = get(&app.project, "appbar.show", "true") == "true";
    if switch(ui, Id::new("add-app-bar"), pos2(l.right() + 55.0, r.center().y), on) { app.project.scope().settings.insert("appbar.show".into(), (!on).to_string()); }
    let mut v = app_bar_visibility(&app.project);
    if visibility_row(ui, "app", left + 284.0, r.center().y, &mut v) { app.project.scope().settings.insert("appbar.visibility".into(), serde_json::to_string(&v).unwrap()); }
    space(ui, ui.available_width(), 24.0);
    card(ui, "appbar-styling", "Styling", "The default type and styling for your App Bar. You can override it on any page in the UI builder.", |ui| app_bar_styling(app, ui));
}

fn caps(ui: &Ui, x: f32, cy: f32, s: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: semibold(10.5), color: MUTED, extra_letter_spacing: 0.9, ..Default::default() });
    let g = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, cy - g.size().y / 2.0), g, MUTED);
}

fn app_bar_styling(app: &mut FlowApp, ui: &mut Ui) {
    let left = ui.cursor().left();
    let top = ui.cursor().top() + 4.0;
    let col = |i: usize| left + COL * i as f32;
    caps(ui, left, top + 2.0, "TYPE");
    let current = app_bar_type(&app.project);
    for (i, name) in APP_BAR_TYPES.iter().enumerate() {
        let tall = i == 1;
        let r = Rect::from_min_size(pos2(col(i), top + 22.0), vec2(FIELD_W, if tall { 107.0 } else { 80.0 }));
        if type_card(ui, &app.project, r, name, *name == current) {
            app.project.scope().settings.insert("appbar.type".into(), name.to_string());
            app.project.scope().settings.insert("appbar.center_title".into(), (i == 2).to_string());
        }
    }
    let y = top + 170.0;
    caps(ui, left, y, "STYLE");
    // Height (PX / %), Elevation, Background Color.
    text(ui, pos2(col(0), y + 32.0), Align2::LEFT_CENTER, "Height", regular(BODY), MUTED);
    let unit = get(&app.project, "appbar.height_unit", "PX");
    let toggle = Rect::from_min_size(pos2(col(0) + FIELD_W - 47.0, y + 23.0), vec2(47.0, 18.0));
    if let Some(u) = segmented(ui, Id::new("appbar-height-unit"), toggle, &["PX", "%"], if unit == "%" { 1 } else { 0 }, bold(10.0)) {
        app.project.scope().settings.insert("appbar.height_unit".into(), if u == 1 { "%".into() } else { "PX".into() });
    }
    let unit = get(&app.project, "appbar.height_unit", "PX");
    let key = if unit == "%" { "appbar.height_pct" } else { "appbar.height" };
    let dec = Digits { decimal: true, max_digits: 18 };
    number_field(ui, app.project.scope(), key, Rect::from_min_size(pos2(col(0), y + 42.0), vec2(FIELD_W, 32.0)), dec, "", None);
    text(ui, pos2(col(1), y + 32.0), Align2::LEFT_CENTER, "Elevation", regular(BODY), MUTED);
    default_number(app, ui, "appbar.elevation", "2.0", Rect::from_min_size(pos2(col(1), y + 42.0), vec2(FIELD_W, 32.0)));
    text(ui, pos2(col(2), y + 32.0), Align2::LEFT_CENTER, "Background Color", regular(BODY), MUTED);
    color_field_at(app, ui, "appbar.background", Rect::from_min_size(pos2(col(2), y + 42.0), vec2(FIELD_W, 32.0)), "Primary", "Unset", false, col(2) - 7.0);
    let y = y + 117.0;
    caps(ui, left, y, "ICON");
    text(ui, pos2(col(0), y + 30.0), Align2::LEFT_CENTER, "Default Icon", regular(BODY), MUTED);
    let mut icon = back_icon(&app.project);
    let before = icon.clone();
    let custom = crate::icon_picker::custom_icons(&app.project);
    icon_field(ui, Id::new("appbar-back-icon"), Rect::from_min_size(pos2(col(0), y + 43.0), vec2(FIELD_W, 32.0)), &mut icon, &custom);
    if icon != before { app.project.scope().settings.insert("appbar.back_icon".into(), icon); }
    text(ui, pos2(col(1), y + 30.0), Align2::LEFT_CENTER, "Icon Size", regular(BODY), MUTED);
    default_number(app, ui, "appbar.icon_size", "30.0", Rect::from_min_size(pos2(col(1), y + 43.0), vec2(FIELD_W, 32.0)));
    text(ui, pos2(col(2), y + 30.0), Align2::LEFT_CENTER, "Icon Color", regular(BODY), MUTED);
    color_field_at(app, ui, "appbar.icon_color", Rect::from_min_size(pos2(col(2), y + 43.0), vec2(FIELD_W, 32.0)), "#FFFFFFFF", "Unset", false, col(2) - 7.0);
    let y = y + 117.0;
    caps(ui, left, y, "TEXT");
    let custom_style = text_style(&app.project) == "Custom";
    text(ui, pos2(col(0), y + 30.0), Align2::LEFT_CENTER, "Font Family", regular(BODY), MUTED);
    font_field(app, ui, Rect::from_min_size(pos2(col(0), y + 43.0), vec2(FIELD_W, 32.0)), if custom_style { "" } else { "Primary Family" });
    text(ui, pos2(col(1), y + 30.0), Align2::LEFT_CENTER, "Font Size", regular(BODY), MUTED);
    default_number(app, ui, "appbar.title_size", if custom_style { "" } else { "22.0" }, Rect::from_min_size(pos2(col(1), y + 43.0), vec2(FIELD_W, 32.0)));
    text(ui, pos2(col(2), y + 30.0), Align2::LEFT_CENTER, "Text Color", regular(BODY), MUTED);
    color_field_at(app, ui, "appbar.title_color", Rect::from_min_size(pos2(col(2), y + 43.0), vec2(FIELD_W, 32.0)), if custom_style { "" } else { "#FFFFFFFF" }, "Unset", false, col(2) - 7.0);
    text(ui, pos2(col(3), y + 30.0), Align2::LEFT_CENTER, "Theme Text Style", regular(BODY), MUTED);
    style_field(app, ui, Rect::from_min_size(pos2(col(3), y + 43.0), vec2(FIELD_W, 32.0)));
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(left + 10.0, y + 75.0)), Sense::hover());
}

/// The Google fonts listed first, as the original's list (most used first); the others follow by name.
const POPULAR_FONTS: [&str; 24] = ["Roboto", "Open Sans", "Noto Sans JP", "Lato", "Montserrat", "Roboto Condensed", "Oswald", "Source Sans 3", "Poppins",
    "Raleway", "Roboto Mono", "Noto Sans", "Roboto Slab", "Ubuntu", "Nunito", "Playfair Display", "Merriweather", "PT Sans", "Rubik", "Work Sans",
    "Lora", "Mukta", "Nunito Sans", "Kanit"];

/// The project's custom fonts (Theme › Custom fonts): family names.
pub fn custom_fonts(p: &Project) -> Vec<String> {
    let map: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_str(&get(p, "theme.text_fonts", "{}")).unwrap_or_default();
    let mut out: Vec<String> = map.into_keys().collect();
    for row in crate::settings::rows(p, "theme.custom_fonts") { if let Some(f) = row.first().filter(|f| !f.trim().is_empty() && !out.contains(f)) { out.push(f.clone()); } }
    out
}

/// Font Family: « Primary Family », « Secondary Family » or a font; a click opens the Google / Custom pop-up.
fn font_field(app: &mut FlowApp, ui: &mut Ui, r: Rect, default: &str) {
    let id = Id::new("appbar-font-family");
    let value = get(&app.project, "appbar.font_family", default);
    let resp = ui.interact(r, id, Sense::click());
    let open = ui.data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
    frame(ui, r, false, resp.hovered() || open);
    text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, if value.is_empty() { "Unset" } else { &value }, regular(BODY), if value.is_empty() { MUTED } else { BRIGHT });
    glyph(ui, pos2(r.right() - 16.0, r.center().y), CHEVRON_DOWN, 13.0, MUTED);
    let custom = custom_fonts(&app.project);
    if let Some(f) = font_popup_with(ui, id, r, resp.clicked(), &value, &app.project.theme, &custom, false) { app.project.scope().settings.insert("appbar.font_family".into(), f); }
    let dialog_id = Id::new("add-custom-font");
    if ui.data(|d| d.get_temp::<bool>(dialog_id).unwrap_or(false)) && !custom_font_dialog(app, ui) { ui.data_mut(|d| d.remove::<bool>(dialog_id)); }
}

/// The Google | Custom fonts pop-up of a Font Family box `r` (the App Bar's, a Text's: 05-text/20), opened and closed
/// by a click on the box (`clicked`): beside the box, to its right, or to the panel's left (`left`); the font picked
/// (« Primary Family », « Secondary Family » or a family). Add custom font opens Add Custom Font (`custom_font_dialog`).
pub fn font_popup(ui: &mut Ui, id: Id, r: Rect, clicked: bool, value: &str, theme: &crate::model::Theme, left: bool) -> Option<String> {
    font_popup_with(ui, id, r, clicked, value, theme, &[], left)
}

#[allow(clippy::too_many_arguments)]
fn font_popup_with(ui: &mut Ui, id: Id, r: Rect, clicked: bool, value: &str, theme: &crate::model::Theme, custom: &[String], left: bool) -> Option<String> {
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if clicked { open = !open; ui.data_mut(|d| { d.remove::<String>(id.with("q")); d.remove::<bool>(id.with("focused")); }); }
    let mut picked: Option<String> = None;
    let dialog_id = Id::new("add-custom-font");
    if open {
        let tab_id = id.with("tab");
        let mut tab = ui.data(|d| d.get_temp::<usize>(tab_id).unwrap_or(0));
        let mut query = ui.data(|d| d.get_temp::<String>(id.with("q")).unwrap_or_default());
        let (primary, secondary) = (theme.heading_font.clone(), theme.body_font.clone());
        let mut fonts: Vec<String> = vec![];
        if tab == 0 {
            fonts.extend(POPULAR_FONTS.iter().map(|s| s.to_string()));
            for f in crate::text_engine::fonts::families() { if !POPULAR_FONTS.contains(&f.family) && f.family != primary && f.family != secondary { fonts.push(f.family.to_string()); } }
        } else {
            fonts.extend(custom.iter().cloned());
        }
        let q = query.to_lowercase();
        let mut shown: Vec<String> = fonts.iter().filter(|f| f.to_lowercase().contains(&q)).cloned().collect();
        // The original's search is approximate: with no name containing the query, the fonts starting with its first
        // letter (« zzzq » lists the Z fonts).
        if shown.is_empty() && tab == 0 {
            if let Some(first) = q.chars().next() { let mut z: Vec<String> = fonts.into_iter().filter(|f| f.to_lowercase().starts_with(first)).collect(); z.sort(); shown = z; }
        }
        let theme_rows: Vec<(String, &str, &str)> = [(primary, "Primary family", "Primary Family"), (secondary, "Secondary family", "Secondary Family")]
            .into_iter().filter(|(f, _, _)| f.to_lowercase().contains(&q)).collect();
        let screen = ui.ctx().content_rect();
        let h = if tab == 0 { 421.0 } else { 214.0 };
        // To the panel's left the pop-up runs 5 lower, past the window's foot (05-text/20: top at 564).
        let pos = pos2(if left { r.left() - 20.0 - 300.0 } else { r.right() + 7.0 }, (screen.bottom() - 10.0 - h + if left { 5.0 } else { 0.0 }).min(r.top()));
        let mut close = false;
        let area = egui::Area::new(id.with("pop")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
            let (pr, _) = ui.allocate_exact_size(vec2(300.0, h), Sense::hover());
            ui.painter().rect(pr, 8.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            if let Some(t) = segmented(ui, id.with("tabs"), Rect::from_min_size(pr.min + vec2(12.0, 7.0), vec2(150.0, 30.0)), &["Google", "Custom"], tab, semibold(13.0)) {
                tab = t;
                query.clear();
            }
            if icon_button(ui, pos2(pr.right() - 22.0, pr.top() + 22.0), CLOSE, id.with("close"), "").clicked() { close = true; }
            let sr = Rect::from_min_size(pr.min + vec2(12.0, 45.0), vec2(276.0, 32.0));
            frame(ui, sr, tab == 0, false);
            glyph(ui, pos2(sr.left() + 17.0, sr.center().y), SEARCH, 13.0, MUTED);
            let inner = Rect::from_min_max(sr.min + vec2(35.0, 1.0), sr.max - vec2(8.0, 1.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let hint = if tab == 0 { "Search Google Fonts" } else { "Search custom fonts" };
            let edit = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut query).id(id.with("search")).frame(false).font(regular(BODY)).text_color(BRIGHT)
                .hint_text(egui::RichText::new(hint).font(regular(14.0)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
            if tab == 0 && !ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) { edit.request_focus(); ui.data_mut(|d| d.insert_temp(id.with("focused"), true)); }
            let list = Rect::from_min_max(pr.min + vec2(6.0, 85.0), pr.max - vec2(6.0, if tab == 0 { 4.0 } else { 52.0 }));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(list);
            egui::ScrollArea::vertical().id_salt(id.with(("list", tab))).max_height(list.height()).auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let row = |ui: &mut Ui, name: &str, note: &str, value_of: &str, picked: &mut Option<String>| {
                    let (rr, resp) = ui.allocate_exact_size(vec2(list.width(), 36.0), Sense::click());
                    let on = value == value_of;
                    if on || resp.hovered() { ui.painter().rect_filled(rr, 5.0, HOVER); }
                    text(ui, pos2(rr.left() + 8.0, rr.center().y), Align2::LEFT_CENTER, name, regular(14.0), BRIGHT);
                    if !note.is_empty() { text(ui, pos2(rr.right() - if on { 28.0 } else { 8.0 }, rr.center().y), Align2::RIGHT_CENTER, note, regular(12.0), MUTED); }
                    if on { glyph(ui, pos2(rr.right() - 14.0, rr.center().y), CHECK, 13.0, ACCENT); }
                    if resp.clicked() { *picked = Some(value_of.to_string()); }
                };
                for (font, note, v) in &theme_rows { row(ui, font, note, v, &mut picked); }
                if tab == 0 && !shown.is_empty() {
                    let (line, _) = ui.allocate_exact_size(vec2(list.width(), 9.0), Sense::hover());
                    ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, POPUP_BORDER));
                }
                for f in &shown { row(ui, f, "", f, &mut picked); }
            });
            if tab == 1 {
                let b = Rect::from_min_size(pos2(pr.left() + 12.0, pr.bottom() - 44.0), vec2(276.0, 32.0));
                let br = ui.interact(b, id.with("add-custom"), Sense::click());
                ui.painter().rect(b, 6.0, if br.hovered() { HOVER } else { POPUP }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
                let t = text(ui, pos2(b.center().x + 8.0, b.center().y), Align2::CENTER_CENTER, "Add custom font", regular(BODY), BRIGHT);
                glyph(ui, pos2(t.left() - 12.0, b.center().y), PLUS, 13.0, BRIGHT);
                if br.clicked() { ui.data_mut(|d| d.insert_temp(dialog_id, true)); }
            }
        });
        ui.data_mut(|d| { d.insert_temp(tab_id, tab); d.insert_temp(id.with("q"), query); });
        let pointer = ui.input(|i| i.pointer.interact_pos());
        // Behind the Add Custom Font dialog the pop-up stays (the original's).
        let dialog = ui.data(|data| data.get_temp::<bool>(dialog_id).unwrap_or(false));
        if picked.is_some() || close || (!dialog && (ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !r.contains(p) && !area.response.rect.contains(p))))) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    picked
}

/// A dimmed modal of the original's (Add Custom Font, Add Custom Icons): `w` × `h` centred, its title, its close
/// button. Returns whether it stays open, and draws `body` at its inside.
pub fn modal(ui: &mut Ui, id: Id, size: egui::Vec2, title: &str, body: impl FnOnce(&mut Ui, Rect) -> bool) -> bool {
    let screen = ui.ctx().content_rect();
    let mut keep = true;
    egui::Area::new(id.with("dim")).order(egui::Order::Tooltip).fixed_pos(screen.min).show(ui.ctx(), |ui| {
        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(150));
        if resp.clicked() { keep = false; }
    });
    egui::Area::new(id.with("modal")).order(egui::Order::Debug).fixed_pos(pos2(screen.center().x - size.x / 2.0 + 10.0, screen.center().y - size.y / 2.0)).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(size, Sense::click());
        ui.painter().add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) }.as_shape(r, 12));
        ui.painter().rect(r, 12.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
        text(ui, pos2(r.left() + 24.0, r.top() + 34.0), Align2::LEFT_CENTER, title, semibold(14.0), BRIGHT);
        if icon_button(ui, pos2(r.right() - 27.0, r.top() + 27.0), CLOSE, id.with("x"), "").clicked() { keep = false; }
        if !body(ui, r) { keep = false; }
    });
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) { keep = false; }
    keep
}

/// Add Custom Font: the family's name and its files; Add Font keeps them as the project's custom font.
fn custom_font_dialog(app: &mut FlowApp, ui: &mut Ui) -> bool {
    let id = Id::new("add-custom-font-dialog");
    let mut name = ui.data(|d| d.get_temp::<String>(id.with("name")).unwrap_or_default());
    let mut files: Vec<String> = ui.data(|d| d.get_temp::<Vec<String>>(id.with("files")).unwrap_or_default());
    let mut add = false;
    let keep = modal(ui, id, vec2(560.0, 310.0), "Add Custom Font", |ui, r| {
        let g = wrapped(ui, "You can add or remove font files in this family, and change their weights and styles below.", regular(BODY), MUTED, 510.0);
        ui.painter().galley(pos2(r.left() + 24.0, r.top() + 58.0), g, MUTED);
        text(ui, pos2(r.left() + 24.0, r.top() + 128.0), Align2::LEFT_CENTER, "Font Family Name", regular(BODY), MUTED);
        let f = Rect::from_min_size(pos2(r.left() + 24.0, r.top() + 141.0), vec2(r.width() - 48.0, 32.0));
        frame(ui, f, false, false);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(f.shrink2(vec2(10.0, 1.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.add_sized(f.shrink2(vec2(10.0, 1.0)).size(), egui::TextEdit::singleline(&mut name).frame(false).font(regular(BODY)).text_color(BRIGHT).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
        text(ui, pos2(r.left() + 24.0, r.top() + 213.0), Align2::LEFT_CENTER, "Font Files", semibold(BODY), BRIGHT);
        for (i, file) in files.iter().enumerate() { text(ui, pos2(r.left() + 120.0, r.top() + 213.0 + 18.0 * i as f32), Align2::LEFT_CENTER, &crate::media::name(file), regular(12.0), MUTED); }
        let up = Rect::from_min_size(pos2(r.right() - 155.0, r.top() + 197.0), vec2(131.0, 32.0));
        let ur = ui.interact(up, id.with("upload"), Sense::click());
        ui.painter().rect(up, 6.0, if ur.hovered() { HOVER } else { POPUP }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        glyph(ui, pos2(up.left() + 22.0, up.center().y), UPLOAD, 13.0, BRIGHT);
        text(ui, pos2(up.left() + 38.0, up.center().y), Align2::LEFT_CENTER, "Upload Files", regular(BODY), BRIGHT);
        if ur.clicked() {
            if let Some(paths) = crate::file_dialog::FileDialog::new().add_filter("Fonts", &["ttf", "otf"]).pick_files() {
                for path in paths {
                    if let Ok(source) = crate::media::import_file(&path, &crate::media::storage_dir(app.path.as_deref())) { files.push(source); }
                }
            }
        }
        let ok = !name.trim().is_empty() && !files.is_empty();
        let b = Rect::from_min_size(pos2(r.right() - 112.0, r.bottom() - 56.0), vec2(88.0, 32.0));
        let br = ui.interact(b, id.with("add"), Sense::click());
        ui.painter().rect_filled(b, 6.0, if ok { ACCENT } else { Color32::from_rgb(0x2E, 0x28, 0x6E) });
        text(ui, b.center(), Align2::CENTER_CENTER, "Add Font", regular(BODY), if ok { Color32::WHITE } else { Color32::from_rgb(0x8E, 0x8A, 0xB8) });
        if ok && br.clicked() { add = true; return false; }
        true
    });
    if add {
        // The theme's custom fonts (the canvas writes with « theme.text_fonts »: regular, then bold).
        let mut map: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_str(&get(&app.project, "theme.text_fonts", "{}")).unwrap_or_default();
        map.insert(name.trim().to_string(), files.clone());
        app.project.scope().settings.insert("theme.text_fonts".into(), serde_json::to_string(&map).unwrap());
        let mut rows = crate::settings::rows(&app.project, "theme.custom_fonts");
        for f in &files { rows.push(vec![name.trim().to_string(), f.clone()]); }
        crate::settings::set_rows(app.project.scope(), "theme.custom_fonts", &rows);
        for f in &files { if !app.project.assets.contains(f) { app.project.scope().assets.push(f.clone()); } }
    }
    if keep && !add { ui.data_mut(|d| { d.insert_temp(id.with("name"), name); d.insert_temp(id.with("files"), files); }); }
    else { ui.data_mut(|d| { d.remove::<String>(id.with("name")); d.remove::<Vec<String>>(id.with("files")); }); }
    keep && !add
}

/// A number setting whose empty value shows its default (« 2.0 »): typing replaces it, emptying keeps it empty.
fn default_number(app: &mut FlowApp, ui: &mut Ui, key: &str, default: &str, r: Rect) {
    // The default shows in the field without being written to the project until it is changed.
    let had = app.project.settings.contains_key(key);
    if !had && !default.is_empty() { app.project.scope().settings.insert(key.into(), default.into()); }
    let out = number_field(ui, app.project.scope(), key, r, Digits { decimal: true, max_digits: 18 }, "", None);
    if !had && !out.changed && !out.response.has_focus() && ui.data(|d| d.get_temp::<bool>(Id::new(("ff_number", key)).with("was")).is_none()) {
        app.project.scope().settings.remove(key);
    }
}

/// The Theme Text Style list: a swatch of the style's colour, its name, its weight and size.
fn style_field(app: &mut FlowApp, ui: &mut Ui, r: Rect) {
    let id = Id::new("appbar-text-style");
    let current = text_style(&app.project);
    let resp = ui.interact(r, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, r, false, resp.hovered() || open);
    let summary = |name: &str| app.project.theme.styles.iter().find(|s| s.name == name).map(|s| format!("{}, {:.1}px", if s.bold { "Semi Bold" } else { "Normal" }, s.size));
    swatch(ui, Rect::from_center_size(pos2(r.left() + 17.0, r.center().y), vec2(12.0, 12.0)), Some(Color32::from_rgb(0x14, 0x18, 0x1B)), 2.0);
    let detail = summary(&current).unwrap_or_default();
    let d = text(ui, pos2(r.right() - 32.0, r.center().y), Align2::RIGHT_CENTER, &detail, regular(11.5), MUTED);
    let name_clip = ui.painter().with_clip_rect(Rect::from_min_max(r.min, pos2(d.left() - 6.0, r.bottom())));
    let full = ui.fonts_mut(|f| f.layout_no_wrap(current.clone(), semibold(12.0), BRIGHT)).size().x;
    let room = d.left() - 6.0 - (r.left() + 31.0);
    let shown = if full > room { let mut s = current.clone(); while !s.is_empty() && ui.fonts_mut(|f| f.layout_no_wrap(format!("{s}..."), semibold(12.0), BRIGHT)).size().x > room { s.pop(); } format!("{s}...") } else { current.clone() };
    name_clip.text(pos2(r.left() + 31.0, r.center().y), Align2::LEFT_CENTER, &shown, semibold(12.0), BRIGHT);
    glyph(ui, pos2(r.right() - 16.0, r.center().y), CHEVRON_DOWN, 13.0, MUTED);
    if resp.clicked() { open = !open; }
    let mut picked = None;
    if open {
        let mut names: Vec<String> = app.project.theme.styles.iter().map(|s| s.name.clone()).collect();
        names.push("Custom".into());
        let list = Rect::from_min_size(pos2(r.right() - 300.0, r.top() - 375.0), vec2(300.0, 368.0));
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (lr, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(lr, 6.0, POPUP, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(lr.shrink(4.0)).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(lr.shrink(4.0));
            egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(lr.height() - 8.0).auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for name in &names {
                    let (row, rr) = ui.allocate_exact_size(vec2(lr.width() - 8.0, 32.0), Sense::click());
                    if rr.hovered() || *name == current { ui.painter().rect_filled(row, 4.0, HOVER); }
                    swatch(ui, Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(10.0, 10.0)), Some(if name == "Custom" { Color32::TRANSPARENT } else if name.starts_with("Label") { Color32::from_rgb(0x57, 0x63, 0x6C) } else { Color32::from_rgb(0x14, 0x18, 0x1B) }), 2.0);
                    text(ui, pos2(row.left() + 38.0, row.center().y), Align2::LEFT_CENTER, name, regular(BODY), BRIGHT);
                    if let Some(s) = summary(name) { text(ui, pos2(row.right() - if *name == current { 30.0 } else { 8.0 }, row.center().y), Align2::RIGHT_CENTER, &s, regular(12.0), MUTED); }
                    if *name == current { glyph(ui, pos2(row.right() - 12.0, row.center().y), CHECK, 12.0, BRIGHT); }
                    if rr.clicked() { picked = Some(name.clone()); }
                }
            });
        });
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if picked.is_some() || ui.input(|i| i.key_pressed(egui::Key::Escape)) || (ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !r.contains(p) && !area.response.rect.contains(p))) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if let Some(name) = picked {
        let p = app.project.scope();
        if name == "Custom" {
            // Custom: the style's family, size and colour are unset.
            for k in ["appbar.font_family", "appbar.title_size", "appbar.title_color"] { p.settings.insert(k.into(), String::new()); }
        } else {
            let size = p.theme.styles.iter().find(|s| s.name == name).map(|s| s.size).unwrap_or(22.0);
            let family = if p.theme.styles.iter().find(|s| s.name == name).is_some_and(|s| s.heading_font) { "Primary Family" } else { "Secondary Family" };
            p.settings.insert("appbar.font_family".into(), family.into());
            p.settings.insert("appbar.title_size".into(), crate::codegen::dart_f32(size));
            p.settings.insert("appbar.title_color".into(), "Primary Text".into());
        }
        p.settings.insert("appbar.text_style".into(), name);
    }
}

/// One App Bar type with its preview (the App Bar's colours and sizes), outlined and ticked when chosen.
fn type_card(ui: &mut Ui, p: &Project, r: Rect, name: &str, selected: bool) -> bool {
    let resp = ui.interact(r, Id::new(("appbar-type", name)), Sense::click());
    let painter = ui.painter();
    painter.rect(r, 8.0, PAGE, Stroke::new(1.0, if selected { Color32::from_rgb(0xAD, 0xA5, 0xFB) } else if resp.hovered() { FIELD_BORDER } else { CARD_BORDER }), StrokeKind::Inside);
    text(ui, pos2(r.left() + 11.0, r.top() + 20.0), Align2::LEFT_CENTER, name, regular(12.5), if selected { BRIGHT } else { MUTED });
    if selected { glyph(ui, pos2(r.right() - 17.0, r.top() + 19.0), CHECK, 14.0, MUTED); }
    let fill = color_of(p, &get(p, "appbar.background", "Primary")).unwrap_or(ACCENT);
    let fg = color_of(p, &get(p, "appbar.title_color", "#FFFFFFFF")).unwrap_or(Color32::WHITE);
    let icon_c = color_of(p, &get(p, "appbar.icon_color", "#FFFFFFFF")).unwrap_or(Color32::WHITE);
    let tall = name == APP_BAR_TYPES[1];
    let bar = Rect::from_min_max(pos2(r.left() + 12.0, r.top() + 33.0), pos2(r.right() - 11.0, r.bottom() - 11.0));
    painter.rect_filled(bar, 3.0, fill);
    let title = semibold(14.0);
    let back = back_icon(p);
    let icon = |at: egui::Pos2| { painter.text(at, Align2::CENTER_CENTER, crate::icon_picker::glyph(&back).to_string(), crate::icon_picker::font(&back, 17.0), icon_c); };
    if name == APP_BAR_TYPES[0] {
        painter.text(pos2(bar.left() + 10.0, bar.center().y), Align2::LEFT_CENTER, "Page Title", title, fg);
    } else if tall {
        icon(pos2(bar.left() + 22.0, bar.top() + 16.0));
        painter.text(pos2(bar.left() + 41.0, bar.top() + 16.0), Align2::LEFT_CENTER, "Back", semibold(10.0), icon_c);
        painter.text(pos2(bar.left() + 13.0, bar.bottom() - 21.0), Align2::LEFT_CENTER, "Page Title", title, fg);
    } else {
        icon(pos2(bar.left() + 18.0, bar.center().y));
        if name == APP_BAR_TYPES[2] { painter.text(bar.center(), Align2::CENTER_CENTER, "Page Title", title, fg); }
        else { painter.text(pos2(bar.left() + 46.0, bar.center().y), Align2::LEFT_CENTER, "Page Title", title, fg); }
    }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_originals() {
        let p = crate::model::project_from_template("Blank", "mytesta");
        assert_eq!(style(&p), "Flutter Default Nav Bar");
        assert!(nav_visibility(&p).all() && app_bar_visibility(&p).all());
        assert_eq!(app_bar_type(&p), "Large Header");
        assert_eq!(back_icon(&p), "arrow_back_rounded");
        assert_eq!(text_style(&p), "Headline Medium");
        let item = new_item();
        assert_eq!((item.label.as_str(), item.icon.as_str()), ("Home", "home_outlined"));
    }

    #[test]
    fn a_dart_icon_file_gives_its_icons() {
        let dart = "class MyFlutterApp {\n  static const _kFontFam = 'MyFlutterApp';\n  static const IconData crown = IconData(0xe800, fontFamily: _kFontFam);\n  static const IconData star_1 = IconData(59393, fontFamily: _kFontFam);\n}";
        assert_eq!(dart_icons(dart), vec![("crown".to_string(), 0xe800), ("star_1".to_string(), 59393)]);
    }

    #[test]
    fn button_sides_read_one_value_or_four() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        assert_eq!(sides(&p, "navbar.button_margin"), None);
        p.settings.insert("navbar.button_margin".into(), "4".into());
        assert_eq!(sides(&p, "navbar.button_margin"), Some([4.0; 4]));
        p.settings.insert("navbar.button_margin".into(), "1,2,3,4".into());
        assert_eq!(sides(&p, "navbar.button_margin"), Some([1.0, 2.0, 3.0, 4.0]));
    }
}
