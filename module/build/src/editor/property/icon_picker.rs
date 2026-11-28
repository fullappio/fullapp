pub use fullapp_build_core::editor::property::icon_picker::*;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::project_setting as setting;
use egui::{vec2, Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
const POPUP: egui::Vec2 = vec2(400.0, 440.0);
const LUCIDE: &str = "lucide-light";

pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    for (name, bytes) in [
        ("fa-solid", FA_SOLID),
        ("fa-regular", FA_REGULAR),
    ] {
        fonts.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
        fonts.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
}

pub fn register_project_fonts(ctx: &egui::Context, project: &crate::core::model::Project) {
    let ready_id = egui::Id::new("project-fonts-ready");
    let asked_id = egui::Id::new("project-fonts-asked");
    let mut ready: Vec<String> = ctx.data(|d| d.get_temp(ready_id)).unwrap_or_default();
    let mut asked: Vec<String> = ctx.data(|d| d.get_temp(asked_id)).unwrap_or_default();
    ready.append(&mut asked);
    let mut load = |ctx: &egui::Context, key: String, faces: Vec<(String, String)>| {
        if ready.contains(&key) || asked.contains(&key) { return; }
        let mut ok = false;
        for (name, file) in faces {
            let Ok(bytes) = std::fs::read(crate::render::media::local_path(&file)) else { continue };
            if name.starts_with("icons-") { keep_icon_font(&name, &bytes); }
            ctx.add_font(egui::epaint::text::FontInsert::new(&name, egui::FontData::from_owned(bytes),
                vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Highest }]));
            if name.starts_with("text-") {
                if let Some(symbols) = unicode_fallback() {
                    ctx.add_font(egui::epaint::text::FontInsert::new(&format!("{name}-fallback"), egui::FontData::from_static(symbols),
                        vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Lowest }]));
                }
            }
            ok = true;
        }
        if ok { asked.push(key); }
    };
    if let Some(map) = setting::theme::TEXT_FONTS.raw(project) {
        let fonts: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_str(map).unwrap_or_default();
        for (family, files) in fonts {
            let faces = files.iter().zip(["", "-bold"]).map(|(f, suffix)| (format!("text-{family}{suffix}"), f.clone())).collect();
            load(ctx, format!("text:{family}"), faces);
        }
    }
    if let Some(map) = setting::theme::ICON_FONTS.raw(project) {
        let fonts: std::collections::BTreeMap<String, String> = serde_json::from_str(map).unwrap_or_default();
        for (family, path) in fonts { load(ctx, family.clone(), vec![(format!("icons-{family}"), path)]); }
    }
    READY_FONTS.with(|r| *r.borrow_mut() = ready.clone());
    ctx.data_mut(|d| { d.insert_temp(ready_id, ready); d.insert_temp(asked_id, asked); });
}

pub fn glyph(value: &str) -> char {
    let value = &*canonical(value);
    if let Some((_, code)) = brand_parts(value) { return char::from_u32(code).unwrap_or('?'); }
    if let Some((family, code, _)) = custom_parts(value).filter(|(f, _, _)| font_loaded(f)) {
        let _ = family;
        return char::from_u32(code).unwrap_or('?');
    }
    if let Some(name) = value.strip_prefix("fa:") {
        return fa_lookup(name).and_then(|row| char::from_u32(row.2)).unwrap_or('?');
    }
    if let Some((_, _, name)) = custom_parts(value) {
        return name.chars().next().map(|c| c.to_ascii_uppercase()).unwrap_or('?');
    }
    crate::render::nav_icons::glyph(value)
}

pub fn glyph_font(value: &str) -> Option<(String, &'static [u8])> {
    let value = &*canonical(value);
    let family: String = if brand_parts(value).is_some() { coded_family(value).into() }
        else if let Some((family, _, _)) = custom_parts(value) {
            if !font_loaded(family) { return None; }
            format!("icons-{family}")
        } else if let Some(name) = value.strip_prefix("fa:") {
            if fa_lookup(name).map(|row| row.1).unwrap_or(true) { "fa-solid" } else { "fa-regular" }.into()
        } else { "navigation-material".into() };
    let bytes = match family.as_str() {
        "fa-solid" => FA_SOLID,
        "fa-regular" => FA_REGULAR,
        "font-awesome-brands" => crate::render::widget_icons::BRANDS_FONT,
        "navigation-material" => crate::render::nav_icons::FONT_BYTES,
        name => ICON_FONT_BYTES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(n, _)| n == name)?.1,
    };
    Some((family, bytes))
}

pub fn font(value: &str, size: f32) -> FontId {
    let size = if size.is_finite() { size.max(0.1) } else { 0.1 };
    let value = &*canonical(value);
    if brand_parts(value).is_some() { return FontId::new(size, FontFamily::Name(coded_family(value).into())); }
    if let Some((family, _, _)) = custom_parts(value).filter(|(f, _, _)| font_loaded(f)) { return FontId::new(size, FontFamily::Name(format!("icons-{family}").into())); }
    if let Some(name) = value.strip_prefix("fa:") {
        let solid = fa_lookup(name).map(|row| row.1).unwrap_or(true);
        return FontId::new(size, FontFamily::Name(if solid { "fa-solid" } else { "fa-regular" }.into()));
    }
    if value.starts_with("custom:") { return FontId::new(size * 0.8, crate::render::bold_family()); }
    crate::render::nav_icons::font(size)
}

pub fn button_clearable(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, custom: &[String]) -> bool {
    let start = ui.cursor().min;
    let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_wide"))).unwrap_or(false);
    let width = if wide { ui.available_width() } else { 132.0_f32.min(ui.available_width()) };
    ui.data_mut(|d| d.insert_temp(egui::Id::new("icon_picker_none"), true));
    let mut changed = button(ui, id, value, custom);
    ui.data_mut(|d| d.remove::<bool>(egui::Id::new("icon_picker_none")));
    if !value.is_empty() {
        let x = Rect::from_center_size(egui::pos2(start.x + width - 14.0, start.y + 15.0), vec2(20.0, 20.0));
        ui.painter().text(x.center(), Align2::CENTER_CENTER, "\u{e1b2}", FontId::new(13.0, egui::FontFamily::Name(LUCIDE.into())), color(ui, Role::TextMuted));
        if ui.interact(x, ui.make_persistent_id(("icon-clear", start.x as i32, start.y as i32)), Sense::click()).on_hover_text(t!("build-props-remove-icon")).clicked() { value.clear(); changed = true; }
    }
    changed
}

pub fn button_clearable_wide(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, custom: &[String]) -> bool {
    ui.data_mut(|d| d.insert_temp(egui::Id::new("icon_picker_wide"), true));
    let changed = button_clearable(ui, id, value, custom);
    ui.data_mut(|d| d.remove::<bool>(egui::Id::new("icon_picker_wide")));
    changed
}

pub fn button(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, custom: &[String]) -> bool {
    let key = ui.make_persistent_id(("icon-picker", id));
    let mut state: State = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_wide"))).unwrap_or(false);
    let (rect, response) = ui.allocate_exact_size(vec2(if wide { ui.available_width() } else { 132.0_f32.min(ui.available_width()) }, 30.0), Sense::click());
    let painter = ui.painter();
    painter.rect(rect, 8, if response.hovered() && !state.open { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    if value.is_empty() {
        let none = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_none"))).unwrap_or(false);
        painter.text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, if none { t!("build-props-none") } else { t!("build-props-select-icon") }, FontId::proportional(13.0), color(ui, Role::TextMuted));
    } else {
        painter.text(rect.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, glyph(value), font(value, 16.0), color(ui, Role::Text));
        let none = ui.data(|d| d.get_temp::<bool>(egui::Id::new("icon_picker_none"))).unwrap_or(false);
        let clip = Rect::from_min_max(rect.min, rect.max - vec2(if none { 28.0 } else { 8.0 }, 0.0));
        let mut name = label(value);
        let room = clip.right() - rect.left() - 35.0 - if none { 2.4 } else { 0.0 };
        if painter.layout_no_wrap(name.clone(), FontId::proportional(13.0), color(ui, Role::Text)).size().x > room {
            while name.chars().count() > 1 && painter.layout_no_wrap(format!("{name}..."), FontId::proportional(13.0), color(ui, Role::Text)).size().x > room { name.pop(); }
            name = format!("{}...", name.trim_end());
        }
        let galley = painter.layout_no_wrap(name, FontId::proportional(13.0), color(ui, Role::Text));
        ui.painter().with_clip_rect(clip).galley(egui::pos2(rect.left() + 35.0, rect.center().y - galley.size().y / 2.0), galley, color(ui, Role::Text));
    }
    let response = response.on_hover_text(t!("build-props-choose-an-icon"));
    if let Some(tab) = ui.ctx().data_mut(|d| d.remove_temp::<String>(egui::Id::new(REVIEW_OPEN))) {
        state.open = true;
        state.tab = match tab.as_str() { "Font Awesome" => Tab::FontAwesome, "Custom" => Tab::Custom, _ => Tab::Material };
    }
    if response.clicked() {
        state.open = !state.open;
        state.just_opened = state.open;
        state.query.clear();
    }
    let mut changed = false;
    if state.open {
        let at = egui::pos2(rect.left() - 19.0 - POPUP.x, rect.top() - 12.0);
        let screen = ui.ctx().content_rect();
        let at = egui::pos2(at.x.max(screen.left() + 8.0), at.y.min(screen.bottom() - POPUP.y - 8.0).max(screen.top() + 8.0));
        let area = egui::Area::new(key.with("popup")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
            egui::Frame::new().fill(color(ui, Role::BuildPropsIconPopup)).stroke(Stroke::new(1.0, color(ui, Role::BuildPropsIconEdge))).corner_radius(12).inner_margin(12).show(ui, |ui| {
                ui.set_width(POPUP.x - 24.0);
                ui.set_height(POPUP.y - 24.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 8.0);
                let (search, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(search.shrink2(vec2(34.0, 1.0))));
                let edit = child.add_sized(vec2(search.width() - 44.0, 30.0), egui::TextEdit::singleline(&mut state.query)
                    .hint_text(t!("build-props-search-icons")).frame(false).vertical_align(egui::Align::Center).id_salt(key.with("search")));
                if state.just_opened { edit.request_focus(); state.just_opened = false; }
                let p = ui.painter();
                p.rect_stroke(search, 8, Stroke::new(if edit.has_focus() { 1.5 } else { 1.0 }, if edit.has_focus() { color(ui, Role::Accent) } else { color(ui, Role::BuildPropsIconEdge) }), StrokeKind::Inside);
                p.text(search.left_center() + vec2(17.0, 0.0), Align2::CENTER_CENTER, '\u{e151}', FontId::new(15.0, FontFamily::Name(LUCIDE.into())), color(ui, Role::TextMuted));
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
                ui.painter().rect(bar, 8, color(ui, Role::BuildPropsIconTabs), Stroke::new(1.0, color(ui, Role::BuildPropsIconEdge)), StrokeKind::Inside);
                let tab_w = (bar.width() - 6.0) / 3.0;
                for (i, (tab, name)) in [(Tab::Material, "Material"), (Tab::FontAwesome, "Font Awesome"), (Tab::Custom, "Custom")].into_iter().enumerate() {
                    let r = Rect::from_min_size(bar.min + vec2(3.0 + i as f32 * tab_w, 3.0), vec2(tab_w, 26.0));
                    let resp = ui.interact(r, key.with(("tab", i)), Sense::click());
                    if resp.clicked() { state.tab = tab; state.just_opened = true; }
                    let on = state.tab == tab;
                    if on { ui.painter().rect(r, 6, color(ui, Role::BuildPanelChosen), Stroke::new(1.0, color(ui, Role::BuildPropsIconEdge)), StrokeKind::Inside); }
                    let font = if on { FontId::new(13.0, crate::render::bold_family()) } else { FontId::proportional(13.0) };
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, ff(name), font, if on || resp.hovered() { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
                }
                let query = state.query.trim().to_lowercase().replace(' ', "_");
                let cells: Vec<String> = match state.tab {
                    Tab::Material if query.is_empty() => material_names().to_vec(),
                    Tab::Material => {
                        let mut seen = std::collections::HashSet::new();
                        let mut found: Vec<String> = material_names().iter().filter(|n| n.contains(&query) && seen.insert(n.as_str())).cloned().collect();
                        found.sort_by_key(|n| if *n == query { 0 } else if n.starts_with(&query) { 1 } else { 2 });
                        found
                    }
                    Tab::FontAwesome => fa_sorted().iter()
                        .filter(|v| query.is_empty() || label(v).to_lowercase().replace(' ', "_").contains(&query)).cloned().collect(),
                    Tab::Custom => custom.iter().filter(|v| query.is_empty() || label(v).to_lowercase().replace(' ', "_").contains(&query)).cloned().collect(),
                };
                if cells.is_empty() {
                    if state.tab == Tab::Custom && query.is_empty() {
                        if empty_custom(ui) { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(OPEN_CUSTOM_ICONS), true)); }
                    } else {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| ui.label(egui::RichText::new(t!("build-props-no-icons-found")).size(13.0).color(color(ui, Role::TextMuted))));
                    }
                    return;
                }
                let rows = cells.len().div_ceil(8);
                egui::ScrollArea::vertical().id_salt(key.with(("grid", state.tab as u8))).auto_shrink([false, false])
                    .show_rows(ui, CELL, rows, |ui, range| {
                        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                        for row in range {
                            ui.horizontal(|ui| {
                                for cell in cells.iter().skip(row * 8).take(8) {
                                    let (r, resp) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::click());
                                    let on = cell == value;
                                    let fill = if resp.hovered() { color(ui, Role::SurfaceRaised) } else { color(ui, Role::BuildPropsIconPopup) };
                                    let edge = if on { Stroke::new(1.5, color(ui, Role::BuildPropsIconSelected)) } else { Stroke::new(1.0, color(ui, Role::BuildPropsIconEdge)) };
                                    ui.painter().rect(r, 8, fill, edge, StrokeKind::Inside);
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph(cell), font(cell, 20.0), if on || resp.hovered() { color(ui, Role::Text) } else { color(ui, Role::BuildPropsIconGlyph) });
                                    if resp.on_hover_text(label(cell)).clicked() { *value = cell.clone(); changed = true; state.open = false; }
                                }
                            });
                        }
                    });
            });
        });
        let outside = ui.input(|i| i.pointer.any_click()) && !response.clicked()
            && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p));
        if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { state.open = false; }
    }
    ui.data_mut(|d| d.insert_temp(key, state));
    changed
}

fn empty_custom(ui: &mut Ui) -> bool {
    ui.add_space(110.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e4b3}', FontId::new(20.0, FontFamily::Name(LUCIDE.into())), color(ui, Role::TextMuted));
    ui.add_space(6.0);
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(egui::RichText::new(t!("build-props-no-custom-icons-yet")).font(FontId::new(13.0, crate::render::bold_family())).color(color(ui, Role::Text)));
        ui.label(egui::RichText::new(t!("build-props-upload-an-icon-font")).size(12.0).color(color(ui, Role::TextMuted)));
        ui.add_space(14.0);
        clicked = fullapp_ui::control::add_animated(ui, &t!("build-props-add-icons"), true).clicked();
    });
    clicked
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_icon_is_null_in_dart() {
        assert_eq!(super::dart(""), "null");
        assert_eq!(super::dart("home"), "Icons.home");
    }

    use super::*;

    #[test]
    fn font_awesome_has_its_brands() {
        assert_eq!(fa_brands().len(), 550);
        let google = fa_brands().iter().find(|(n, _)| n == "google").map(|(n, c)| format!("fab:{n}:{c:x}")).unwrap();
        assert_eq!(google, "fab:google:f1a0");
        assert_eq!((dart(&google), glyph(&google), label(&google)), ("FontAwesomeIcons.google.data".to_string(), '\u{f1a0}', "Google".to_string()));
        assert!(known(&google) && is_font_awesome(&google));
        assert_eq!(dart("redoAlt"), "FontAwesomeIcons.rotateRight.data");
        assert_eq!(dart("google"), "FontAwesomeIcons.google.data");
        assert!(!known("crownn") && known("home") && known(""));
    }

    #[test]
    fn brand_and_project_icons_draw_their_own_glyphs() {
        assert_eq!(glyph("fab:apple:f179"), '\u{f179}');
        assert_eq!(dart("fab:google:f1a0"), "FontAwesomeIcons.google.data");
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let has = |value: &str| ctx.fonts_mut(|f| f.has_glyph(&font(value, 20.0), glyph(value)));
        assert!(has("fab:apple:f179"), "Font Awesome Brands draws the Apple logo");
        let file = std::path::Path::new(env!("HOME")).join("Downloads/flutter-icons-0b4b34bb/fonts/MyFlutterApp.ttf");
        if file.exists() {
            let mut project = crate::core::model::Project::blank("Icons");
            setting::theme::ICON_FONTS.set(&mut project, serde_json::json!({"MyFlutterApp": file.to_string_lossy()}).to_string());
            for _ in 0..2 { let _ = ctx.run(egui::RawInput::default(), |ctx| register_project_fonts(ctx, &project)); }
            assert!(has("custom:MyFlutterApp:e801:crownn"), "the crown of the project's own font");
            assert!(has("fab:apple:f179"), "still the brand icons after loading it");
        }
    }

    #[test]
    fn material_tab_starts_with_the_common_icons_then_material_name_order() {
        let names = material_names();
        assert_eq!(&names[..8], ["home", "search", "menu", "close", "add", "arrow_back", "arrow_forward", "arrow_upward"]);
        assert_eq!(names[39], "event");
        assert_eq!(&names[100..104], ["ten_k", "ten_k_sharp", "ten_k_rounded", "ten_k_outlined"]);
        assert_eq!(names[104], "ten_mp");
        assert_eq!(names[108], "eleven_mp");
        assert_eq!(names[112], "onetwothree");
        assert_eq!(names[116], "twelve_mp");
        assert!(POPULAR.iter().all(|n| material_map().contains_key(*n)));
        assert_eq!(material_source_name("two_wheeler"), "two_wheeler");
        assert_eq!(material_source_name("six_ft_apart"), "6_ft_apart");
        assert_eq!(material_source_name("threed_rotation"), "3d_rotation");
    }

    #[test]
    fn values_draw_and_export_by_source() {
        assert_eq!(label("calendar_today"), "Calendar Today");
        assert_eq!(label("event"), "Event");
        assert_eq!(dart("event"), "Icons.event");
        assert!(fa_lookup("house").is_some_and(|r| r.1));
        assert!(fa_lookup("addressBook").is_some_and(|r| !r.1));
        assert_eq!(dart("fa:house"), "FontAwesomeIcons.house.data");
        assert_eq!(label("fa:solidAddressBook"), "Address Book");
        assert_eq!(glyph("fa:house"), '\u{f015}');
        assert_eq!(dart("custom:MyIcons:e800:rocket"), "const IconData(0xe800, fontFamily: 'MyIcons')");
        assert!(fa_icons().iter().all(|r| !r.0.is_empty()));
    }
}
