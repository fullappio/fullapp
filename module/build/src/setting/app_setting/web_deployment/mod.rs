pub use fullapp_build_core::setting::app_setting::web_deployment::*;
use crate::studio::FlowApp;
use fullapp_ui::control::{self as kit, regular, bold, icon, lucide, row, space, text, Border, Edit, BODY, NOTE, TIP, WIDE};
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

const TEXT: Role = Role::FormText;
const MUTED: Role = Role::FormTextMuted;
const FIELD_BORDER: Role = Role::FormFieldEdge;
const INFO_FILL_ROLE: Role = Role::BuildSettingWebInfoFill;
const INFO_EDGE_ROLE: Role = Role::BuildSettingWebInfoEdge;
const LINK_ROLE: Role = Role::BuildSettingWebLink;
const PILL_FILL_ROLE: Role = Role::BuildSettingWebPillFill;
const PILL_EDGE_ROLE: Role = Role::BuildSettingWebPillEdge;
const PILL_TEXT_ROLE: Role = Role::BuildSettingWebPillText;
const RULE_ROLE: Role = Role::BuildSettingWebRule;
mod picker;

pub use export::{export_files, index_html, page_title, EXPORTED};
pub fn dns_records(p: &crate::core::model::Project, domain: &str) -> Vec<(String, String, &'static str, String)> {
    let sub = subdomain(p);
    let mut v = vec![(String::new(), domain.to_string(), "A", DNS_IP.to_string())];
    if flag(p, &setting::web::INCLUDE_WWW, true) {
        v.push(("www".into(), format!("www.{domain}"), "CNAME", format!("{sub}{PROXY_SUFFIX}")));
    } else {
        v.push(("_flutterflow".into(), format!("_flutterflow.{domain}"), "TXT", sub));
    }
    v
}

fn choice(s: &str) -> String {
    match s {
        "Any" => t!("build-setting-web-orientation-any"),
        "Natural" => t!("build-setting-web-orientation-natural"),
        "Portrait" => t!("build-setting-web-orientation-portrait"),
        "Portrait Primary" => t!("build-setting-web-orientation-portrait-primary"),
        "Portrait Secondary" => t!("build-setting-web-orientation-portrait-secondary"),
        "Landscape" => t!("build-setting-web-orientation-landscape"),
        "Landscape Primary" => t!("build-setting-web-orientation-landscape-primary"),
        "Landscape Secondary" => t!("build-setting-web-orientation-landscape-secondary"),
        "Path (default)" => t!("build-setting-web-url-path"),
        "Hash" => t!("build-setting-web-url-hash"),
        "Don't update URL" => t!("build-setting-web-url-none"),
        "None" => t!("build-setting-web-cors-none"),
        "Deploy with Firebase" => t!("build-setting-web-cors-firebase"),
        "Custom Proxy URL" => t!("build-setting-web-custom-proxy-url"),
        other => other.to_string(),
    }
}

fn choices(list: &[&str]) -> Vec<String> { list.iter().map(|s| choice(s)).collect() }

fn refs(list: &[String]) -> Vec<&str> { list.iter().map(String::as_str).collect() }

fn wrap(ui: &Ui, s: &str, font: &FontId, width: f32) -> Vec<String> {
    let w = |t: &str| ui.painter().layout_no_wrap(t.replace(['⟦', '⟧'], ""), font.clone(), color(ui, TEXT)).size().x;
    let mut lines = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if line.is_empty() || w(&candidate) <= width { line = candidate; } else { lines.push(std::mem::take(&mut line)); line = word.to_string(); }
        }
        lines.push(line);
    }
    lines
}

pub(crate) fn tip(ui: &Ui, id: Id, target: Rect, tip_text: &str, place: Place) -> bool {
    let style = match place { Place::Above => kit::TipStyle::ABOVE, Place::Below(dy) => kit::TipStyle::ABOVE.at(kit::TipPlace::Top(target.center().y + dy)) };
    kit::tip_job(ui, id, target, style, || {
        let font = regular(TIP);
        let lines = wrap(ui, tip_text, &font, 283.0);
        let mut job = egui::text::LayoutJob::default();
        let format = |c: Color32| egui::TextFormat { font_id: font.clone(), color: c, line_height: Some(16.0), ..Default::default() };
        for (i, line) in lines.iter().enumerate() {
            if i > 0 { job.append("\n", 0.0, format(color(ui, TEXT))); }
            let mut rest = line.as_str();
            while let Some(start) = rest.find('⟦') {
                job.append(&rest[..start], 0.0, format(color(ui, TEXT)));
                let after = &rest[start + '⟦'.len_utf8()..];
                let end = after.find('⟧').unwrap_or(after.len());
                job.append(&after[..end], 0.0, format(color(ui, LINK_ROLE)));
                rest = after.get(end + '⟧'.len_utf8()..).unwrap_or("");
            }
            job.append(rest, 0.0, format(color(ui, TEXT)));
        }
        job
    })
}

fn label(ui: &Ui, x: f32, cy: f32, s: &str, tooltip: Option<&str>) -> Rect {
    let r = kit::label(ui, x, cy, s, false);
    if let Some(t) = tooltip { tip(ui, Id::new(("web-tip", s)), r, t, Place::Above); }
    r
}

#[derive(Clone, Copy)]
pub(crate) struct Look {
    border: Border,
    ring: bool,
    cursor: Option<Role>,
    right: f32,
    mono: bool,
    multiline: bool,
    select_all: bool,
    left: f32,
    frame: bool,
}
impl Default for Look {
    fn default() -> Self { Look { border: Border::Normal, ring: true, cursor: None, right: 10.0, mono: false, multiline: false, select_all: false, left: 10.0, frame: true } }
}
impl Look {
    pub(crate) fn with_left(self, left: f32) -> Self { Look { left, ..self } }
    pub(crate) fn frameless(self) -> Self { Look { frame: false, left: 8.0, ..self } }
}

fn font(mono: bool) -> FontId { if mono { FontId::monospace(BODY) } else { regular(BODY) } }

fn rows_of(ui: &Ui, s: &str, mono: bool, width: f32) -> usize {
    if s.is_empty() { return 1; }
    let mut job = egui::text::LayoutJob::simple(s.to_string(), font(mono), color(ui, TEXT), width);
    for section in &mut job.sections { section.format.line_height = Some(LINE); }
    ui.fonts_mut(|f| f.layout_job(job)).rows.len().max(1)
}

pub(crate) fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, look: Look) -> Edit {
    let draft_id = id.with("draft");
    let mut value = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    if look.frame { kit::field_frame(ui, rect, focused_before && look.ring, look.border); }
    let rows = if look.multiline { rows_of(ui, &value, look.mono, rect.width() - 10.0 - look.right) } else { 1 };
    let top = if rows > 1 { 4 } else { ((FIELD - LINE) / 2.0) as i8 };
    let mono = look.mono;
    let mut layouter = move |ui: &Ui, buf: &dyn egui::TextBuffer, width: f32| {
        let mut job = egui::text::LayoutJob::simple(buf.as_str().to_string(), font(mono), color(ui, TEXT), width);
        for section in &mut job.sections { section.format.line_height = Some(LINE); }
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let hint = egui::RichText::new(hint).color(color(ui, MUTED)).font(regular(BODY));
    let margin = egui::Margin { left: look.left as i8, right: look.right as i8, top: if look.multiline { top } else { 0 }, bottom: 0 };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
    if let Some(c) = look.cursor { child.visuals_mut().text_cursor.stroke.color = color(ui, c); }
    let resp = if look.multiline {
        let te = egui::TextEdit::multiline(&mut value).id(id).frame(false).margin(margin).font(font(mono)).text_color(color(ui, TEXT))
            .hint_text(hint).desired_rows(1).desired_width(rect.width()).layouter(&mut layouter);
        child.add_sized(rect.size(), te)
    } else {
        let te = egui::TextEdit::singleline(&mut value).id(id).frame(false).margin(margin).vertical_align(egui::Align::Center)
            .font(font(mono)).text_color(color(ui, TEXT)).hint_text(hint).return_key(None);
        child.add_sized(rect.size(), te)
    };
    if look.select_all && resp.gained_focus() {
        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
            let n = value.chars().count();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n))));
            state.store(ui.ctx(), id);
        }
    }
    let mut changed = false;
    if resp.changed() {
        value = value.chars().filter(|c| allow(*c)).collect();
        changed = true;
    }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had_draft = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had_draft);
    if focused { ui.ctx().data_mut(|d| d.insert_temp(draft_id, value.clone())); } else { ui.ctx().data_mut(|d| d.remove::<String>(draft_id)); }
    Edit { text: value, changed, left, enter, focused }
}

fn text_setting(ui: &mut Ui, p: &mut crate::core::model::Project, rect: Rect, name: &setting::Key, hint: &str, look: Look) -> Edit {
    let saved = get(p, name, "");
    let e = field(ui, rect, Id::new(("web-field", name.name())), &saved, hint, kit::any, look);
    if e.changed { put(p, name, e.text.clone()); }
    e
}

fn multiline_setting(ui: &mut Ui, p: &mut crate::core::model::Project, x0: f32, x1: f32, name: &setting::Key, hint: &str, mono: bool, limit: usize) {
    let id = Id::new(("web-field", name.name()));
    let saved = get(p, name, "");
    let shown = kit::draft(ui, id, &saved);
    let h = multiline_height(rows_of(ui, &shown, mono, x1 - x0 - 15.0));
    let r = row(ui, h);
    let rect = Rect::from_min_max(pos2(x0, r.top()), pos2(x1, r.bottom()));
    let e = field(ui, rect, id, &saved, hint, kit::any, Look { multiline: true, mono, right: 5.0, ..Look::default() });
    if e.changed { put(p, name, e.text.chars().take(limit).collect::<String>()); }
}

fn switch_cell(ui: &mut Ui, x: f32, cy: f32, name: &str, label_text: &str, value: bool, tooltip: Option<&str>) -> Option<bool> {
    let id = Id::new(("web-switch", name));
    let (l, clicked) = kit::switch_label(ui, x, cy, id, label_text, value, 38.0);
    if let Some(t) = tooltip { tip(ui, id.with("tip"), l, t, Place::Above); }
    clicked
}
fn switch_setting(ui: &mut Ui, p: &mut crate::core::model::Project, x: f32, cy: f32, name: &setting::Key, label_text: &str, default: bool, tooltip: Option<&str>) {
    if let Some(v) = switch_cell(ui, x, cy, name.name(), label_text, flag(p, name, default), tooltip) { put(p, name, v.to_string()); }
}

fn icon_button(ui: &mut Ui, center: egui::Pos2, glyph: char, size: f32, id: Id, tooltip: &str, below: f32) -> bool {
    let rect = Rect::from_center_size(center, vec2(24.0, 24.0));
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(size), if resp.hovered() { color(ui, TEXT) } else { color(ui, MUTED) });
    tip(ui, id.with("tip"), rect, tooltip, Place::Below(below));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

fn filled(ui: &mut Ui, rect: Rect, glyph: char, label_text: &str, id: Id) -> bool {
    kit::button_look(ui, rect, glyph, label_text, id, true, regular(BODY), kit::ButtonLook::web_deployment_filled()).clicked()
}

fn labelled(ui: &mut Ui, labels: &[(f32, &str, Option<&str>)]) -> Rect {
    let r = row(ui, LABEL_ROW);
    for (x, s, t) in labels { label(ui, *x, r.center().y, s, *t); }
    space(ui, LABEL_GAP);
    row(ui, FIELD)
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "web-deployment-scroll", |ui, _card, x| content(app, ui, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let (tutorial_label, docs_label) = (t!("build-setting-web-tutorial"), t!("build-setting-web-docs"));
    kit::app_header(ui, x, &t!("build-setting-web-title"), &[(icon::PLAY, &tutorial_label, TUTORIAL), (icon::BOOK_OPEN, &docs_label, DOCS)], &t!("build-setting-web-subtitle"));
    if web_enabled(&app.project) {
        publish_card(app, ui, x);
        space(ui, 17.0);
    } else {
        space(ui, 17.5);
        kit::notice(ui, x, kit::NoticeStyle::WARNING, &t!("build-setting-web-enable-banner"), "", Id::new("web-enable-banner"));
        space(ui, 13.0);
        let r = row(ui, FIELD);
        if kit::button_response(ui, Rect::from_min_size(pos2(x, r.top()), vec2(175.0, FIELD)), '\0', &t!("build-setting-web-open-platforms"), Id::new("web-open-platforms")).clicked() {
            crate::setting::control::open_section(app, "Platforms");
        }
        space(ui, 24.5);
    }
    kit::folding_card(ui, x, WIDE, Id::new("web-card-site"), &t!("build-setting-web-site"), &t!("build-setting-web-site-help"), true, 24.5, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| site(app, ui, ix));
    space(ui, 15.5);
    kit::folding_card(ui, x, WIDE, Id::new("web-card-branding"), &t!("build-setting-web-branding"), &t!("build-setting-web-branding-help"), true, 24.0, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| branding(app, ui, ix));
    space(ui, 16.5);
    kit::folding_card(ui, x, WIDE, Id::new("web-card-options"), &t!("build-setting-web-options"), "", true, 22.5, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| options(app, ui, ix));
    space(ui, 16.5);
    kit::folding_card(ui, x, WIDE, Id::new("web-card-build"), &t!("build-setting-web-build"), "", true, 24.0, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| build(app, ui, ix));
    space(ui, 16.5);
    kit::folding_card(ui, x, WIDE, Id::new("web-card-headers"), &t!("build-setting-web-headers"), &t!("build-setting-web-headers-help"), false, 22.5, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| headers(app, ui, ix));
    space(ui, 16.5);
    kit::folding_card(ui, x, WIDE, Id::new("web-card-domain"), &t!("build-setting-web-domain"), &t!("build-setting-web-domain-help"), true, 25.0, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| domain(app, ui, ix));
    space(ui, 16.5);
    kit::folding_card(ui, x, WIDE, Id::new("web-card-history"), &t!("build-setting-web-history"), "", false, 23.5, kit::FoldingCard::WEB_DEPLOYMENT, |ui, ix| {
        space(ui, 19.5);
        let r = row(ui, 17.0);
        text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-no-deployments"), regular(BODY), color(ui, MUTED));
    });
    space(ui, 129.5);
}

fn publish_card(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 17.5);
    let top = ui.cursor().top();
    space(ui, 18.0);
    let r = row(ui, 20.0);
    let ix = x + 24.0;
    text(ui, pos2(ix + 1.0, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-publish"), kit::semibold(kit::SECTION), color(ui, TEXT));
    let button = Rect::from_min_size(pos2(x + WIDE - 17.0 - 76.5, top + 22.0), vec2(76.5, FIELD));
    if filled(ui, button, '\0', &t!("build-setting-web-publish"), Id::new("web-publish")) {
        app.toast(t!("build-setting-web-publish-toast"));
    }
    space(ui, 4.0);
    let r = row(ui, 17.0);
    let sub = subdomain(&app.project);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-publish-help", url = format!("{sub}{HOST_SUFFIX}")), regular(BODY), color(ui, MUTED));
    space(ui, 14.0);
    let r = row(ui, 17.0);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-not-published"), regular(BODY), color(ui, MUTED));
    space(ui, 17.5);
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + WIDE, ui.cursor().top()));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, color(ui, Role::FormCardLine)), StrokeKind::Inside);
}

fn site(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    let p = app.project.scope();
    space(ui, 22.0);
    let (site_url, seo_title) = (t!("build-setting-web-site-url"), t!("build-setting-web-seo-title"));
    let (tip_site_url, tip_seo_title) = (t!("build-setting-web-tip-site-url"), [t!("build-setting-web-tip-seo-title-1"), String::new(), t!("build-setting-web-tip-seo-title-2")].join("\n"));
    let r = labelled(ui, &[(ix, site_url.as_str(), Some(tip_site_url.as_str())), (ix + HALF + 16.0, seo_title.as_str(), Some(tip_seo_title.as_str()))]);
    let id = Id::new(setting::web::SUBDOMAIN.name());
    let saved = subdomain(p);
    let shown = kit::draft(ui, id, &saved);
    let valid = subdomain_valid(&shown);
    let rect = Rect::from_min_size(pos2(ix, r.top()), vec2(HALF, FIELD));
    let suffix = ui.painter().layout_no_wrap(HOST_SUFFIX.to_string(), regular(BODY), color(ui, TEXT));
    let look = Look { ring: valid, cursor: (!valid).then_some(Role::ErrorText), right: 10.0 + 22.0 + suffix.size().x + 4.0, ..Look::default() };
    let e = field(ui, rect, id, &saved, "", subdomain_char, look);
    if (e.left || e.enter) && subdomain_valid(&e.text) && e.text != saved { put(p, &setting::web::SUBDOMAIN, e.text.clone()); }
    ui.painter().galley(pos2(rect.right() - 29.0 - suffix.size().x, rect.center().y - suffix.size().y / 2.0), suffix, color(ui, TEXT));
    if icon_button(ui, pos2(rect.right() - 14.5, rect.center().y), icon::COPY, 14.0, Id::new("web-copy-url"), &t!("build-setting-web-copy-url"), 26.0) {
        ui.ctx().copy_text(format!("{}{HOST_SUFFIX}", subdomain(p)));
    }
    text_setting(ui, p, Rect::from_min_size(pos2(ix + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::web::SEO_TITLE, "", Look::default());
    space(ui, 17.5);
    let (page_title, tip_page_title) = (t!("build-setting-web-page-title"), t!("build-setting-web-tip-page-title"));
    let r = labelled(ui, &[(ix, page_title.as_str(), Some(tip_page_title.as_str()))]);
    text_setting(ui, p, Rect::from_min_size(pos2(ix, r.top()), vec2(HALF, FIELD)), &setting::web::TITLE, "", Look::default());
    space(ui, 17.5);
    let r = row(ui, LABEL_ROW);
    label(ui, ix, r.center().y, &t!("build-setting-web-site-description"), Some([t!("build-setting-web-tip-description-1"), String::new(), t!("build-setting-web-tip-description-2")].join("\n").as_str()));
    space(ui, LABEL_GAP);
    multiline_setting(ui, p, ix, ix + 2.0 * HALF + 16.0, &setting::web::DESCRIPTION, "", false, 5000);
}

fn branding(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    space(ui, 23.0);
    let names = [t!("build-setting-web-favicon"), t!("build-setting-web-status-bar"), t!("build-setting-web-social-image")];
    let tips = [[t!("build-setting-web-tip-favicon-1"), String::new(), t!("build-setting-web-tip-favicon-2")].join("\n"), [t!("build-setting-web-tip-status-bar-1"), String::new(), t!("build-setting-web-tip-status-bar-2"), String::new(), t!("build-setting-web-tip-status-bar-3")].join("\n"), [t!("build-setting-web-tip-social-image-1"), String::new(), t!("build-setting-web-tip-social-image-2")].join("\n")];
    let r = labelled(ui, &[(ix, names[0].as_str(), Some(tips[0].as_str())), (ix + STEP3, names[1].as_str(), Some(tips[1].as_str())), (ix + 2.0 * STEP3, names[2].as_str(), Some(tips[2].as_str()))]);
    picker::asset_field(app, ui, Rect::from_min_size(pos2(ix, r.top()), vec2(284.0, FIELD)), &setting::assets::FAVICON, false, &["png", "ico", "svg"]);
    picker::color_field(app, ui, Rect::from_min_size(pos2(ix + STEP3, r.top()), vec2(THIRD, FIELD)));
    picker::asset_field(app, ui, Rect::from_min_size(pos2(ix + 2.0 * STEP3, r.top()), vec2(284.0, FIELD)), &setting::web::SOCIAL_IMAGE, true, &["png", "jpg", "jpeg", "webp"]);
}

fn options(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    let p = app.project.scope();
    space(ui, 21.0);
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::INDIVIDUAL_TITLES, &t!("build-setting-web-individual-titles"), false, Some([t!("build-setting-web-tip-page-titles-1"), String::new(), t!("build-setting-web-tip-page-titles-2")].join("\n").as_str()));
    switch_setting(ui, p, ix + STEP3, r.center().y, &setting::web::WATERMARK, &t!("build-setting-web-watermark"), true, Some(t!("build-setting-web-tip-watermark").as_str()));
    switch_setting(ui, p, ix + 2.0 * STEP3, r.center().y, &setting::web::SHOWCASING, &t!("build-setting-web-showcasing"), false, Some(t!("build-setting-web-tip-showcasing").as_str()));
    space(ui, 18.0);
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::INDEXING, &t!("build-setting-web-indexing"), false, Some(t!("build-setting-web-tip-indexing").as_str()));
    switch_setting(ui, p, ix + STEP3, r.center().y, &setting::web::PWA, &t!("build-setting-web-pwa"), false, Some(t!("build-setting-web-tip-pwa").as_str()));
    space(ui, 26.0);
    if flag(p, &setting::web::PWA, false) {
        let r = row(ui, LABEL_ROW);
        label(ui, ix, r.center().y, &t!("build-setting-web-orientation"), Some([t!("build-setting-web-tip-orientation-1"), String::new(), t!("build-setting-web-tip-orientation-2")].join("\n").as_str()));
        space(ui, LABEL_GAP);
        let r = row(ui, FIELD);
        let current = ORIENTATIONS.iter().position(|o| *o == orientation(p));
        if let Some(i) = kit::select_hint(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(240.0, FIELD)), Id::new(setting::web::ORIENTATION.name()), current, &refs(&choices(ORIENTATIONS)), "") {
            put(p, &setting::web::ORIENTATION, ORIENTATIONS[i]);
        }
        space(ui, 26.0);
    }
    let (url_strategy, tip_url_strategy) = (t!("build-setting-web-url-strategy"), [t!("build-setting-web-tip-url-strategy-1"), String::new(), t!("build-setting-web-tip-url-strategy-2"), String::new(), t!("build-setting-web-tip-url-strategy-3"), String::new(), t!("build-setting-web-tip-url-strategy-4"), String::new(), t!("build-setting-web-tip-url-strategy-5")].join("\n"));
    let r = labelled(ui, &[(ix, url_strategy.as_str(), Some(tip_url_strategy.as_str()))]);
    let current = URL_STRATEGIES.iter().position(|o| *o == url_strategy_choice(p));
    if let Some(i) = kit::select_hint(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(240.0, FIELD)), Id::new(setting::web::URL_STRATEGY.name()), current, &refs(&choices(URL_STRATEGIES)), "") {
        put(p, &setting::web::URL_STRATEGY, url_strategy_value(URL_STRATEGIES[i]));
    }
}

fn build(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    let p = app.project.scope();
    space(ui, 21.0);
    let (cors_label, tip_cors) = (t!("build-setting-web-cors"), [t!("build-setting-web-tip-cors-1"), String::new(), t!("build-setting-web-tip-cors-2"), String::new(), String::new(), "https://docs.flutterflow.io/concepts/file-handling/upload-data#web-access-for-pdfs-and-other-files".to_string(), t!("build-setting-web-tip-cors-3"), String::new(), String::new(), "https://docs.flutter.dev/platform-integration/web/".to_string(), "web-images#lack-control-over-the-image-server-use-a-cors-proxy".to_string(), String::new(), t!("build-setting-web-tip-cors-4"), String::new(), t!("build-setting-web-tip-cors-5"), String::new(), t!("build-setting-web-tip-cors-6")].join("\n"));
    let r = labelled(ui, &[(ix, cors_label.as_str(), Some(tip_cors.as_str()))]);
    let current = CORS.iter().position(|o| *o == cors(p));
    if let Some(i) = kit::select_hint(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(330.0, FIELD)), Id::new(setting::web::CORS_PROXY.name()), current, &refs(&choices(CORS)), "") {
        put(p, &setting::web::CORS_PROXY, CORS[i]);
    }
    match cors(p) {
        "Deploy with Firebase" => {
            space(ui, 12.5);
            let r = row(ui, FIELD);
            let pill = Rect::from_min_size(pos2(ix, r.center().y - 9.5), vec2(107.0, 19.0));
            ui.painter().rect(pill, 9.5, color(ui, PILL_FILL_ROLE), Stroke::new(1.0, color(ui, PILL_EDGE_ROLE)), StrokeKind::Inside);
            ui.painter().circle_filled(pos2(pill.left() + 11.5, pill.center().y), 2.5, color(ui, PILL_TEXT_ROLE));
            text(ui, pos2(pill.left() + 20.0, pill.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-not-deployed"), regular(NOTE), color(ui, PILL_TEXT_ROLE));
            if filled(ui, Rect::from_min_size(pos2(ix + 118.5, r.top()), vec2(96.0, FIELD)), icon::ROCKET, &t!("build-setting-web-deploy"), Id::new("web-deploy-proxy")) {
                app.toast(t!("build-setting-web-deploy-proxy-toast"));
            }
            space(ui, 26.5);
        }
        "Custom Proxy URL" => {
            space(ui, 17.5);
            let proxy = t!("build-setting-web-custom-proxy-url");
            let r = labelled(ui, &[(ix, proxy.as_str(), None)]);
            text_setting(ui, p, Rect::from_min_size(pos2(ix, r.top()), vec2(330.0, FIELD)), &setting::web::CORS_PROXY_URL, "", Look::default());
            space(ui, 26.5);
        }
        _ => space(ui, 26.5),
    }
    let p = app.project.scope();
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::EMOJI, &t!("build-setting-web-emoji"), true, Some(t!("build-setting-web-tip-emoji").as_str()));
    space(ui, 10.0);
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::BUNDLE_CANVASKIT, &t!("build-setting-web-canvaskit"), false, Some(t!("build-setting-web-tip-canvaskit").as_str()));
    if flag(p, &setting::web::BUNDLE_CANVASKIT, false) {
        space(ui, 9.0);
        let base = t!("build-setting-web-canvaskit-base-url");
        let r = labelled(ui, &[(ix, base.as_str(), None)]);
        let saved = canvaskit_url(p);
        let e = field(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(330.0, FIELD)), Id::new(setting::web::CANVASKIT_BASE_URL.name()), &saved, "", kit::any, Look::default());
        if e.changed { put(p, &setting::web::CANVASKIT_BASE_URL, e.text); }
        space(ui, 15.0);
    } else {
        space(ui, 10.0);
    }
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::WASM, &t!("build-setting-web-wasm"), false, Some([t!("build-setting-web-tip-wasm-1"), String::new(), t!("build-setting-web-tip-wasm-2")].join("\n").as_str()));
}

fn headers(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    space(ui, 21.0);
    kit::notice(ui, ix, kit::NoticeStyle::WARNING, &t!("build-setting-web-headers-banner"), "", Id::new("web-headers-banner"));
    space(ui, 14.0);
    multiline_setting(ui, app.project.scope(), ix, ix + WIDE - 48.0, &setting::web::CUSTOM_HEADERS, &t!("build-setting-web-headers-hint"), true, 100_000);
}

fn domain_touched(ui: &Ui) -> bool { ui.ctx().data(|d| d.get_temp::<bool>(Id::new("web-domain-touched")).unwrap_or(false)) }

fn domain(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    space(ui, 20.5);
    let r = row(ui, 40.0);
    let msg = ui.painter().layout_no_wrap(t!("build-setting-web-domain-banner"), regular(BODY), color(ui, TEXT));
    let more = ui.painter().layout_no_wrap(t!("build-setting-web-learn-more"), regular(BODY), color(ui, LINK_ROLE));
    let w = 39.0 + msg.size().x + 9.0 + more.size().x + 11.0;
    let banner = Rect::from_min_size(pos2(ix, r.top()), vec2(w, 40.0));
    ui.painter().rect(banner, 6, color(ui, INFO_FILL_ROLE), Stroke::new(1.0, color(ui, INFO_EDGE_ROLE)), StrokeKind::Inside);
    ui.painter().text(pos2(ix + 20.5, banner.center().y), Align2::CENTER_CENTER, '\u{e0e1}'.to_string(), lucide(14.0), color(ui, LINK_ROLE));
    let mx = ix + 39.0;
    ui.painter().galley(pos2(mx, banner.center().y - msg.size().y / 2.0), msg.clone(), color(ui, TEXT));
    let lr = Rect::from_min_size(pos2(mx + msg.size().x + 9.0, banner.center().y - more.size().y / 2.0), more.size());
    let resp = ui.interact(lr.expand(2.0), Id::new("web-domain-learn-more"), Sense::click());
    ui.painter().galley(lr.min, more, color(ui, LINK_ROLE));
    if resp.hovered() {
        ui.painter().hline(lr.x_range(), lr.bottom() - 1.5, Stroke::new(1.0, color(ui, LINK_ROLE)));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(DOMAIN_DOCS)); }
    space(ui, 18.5);
    let p = app.project.scope();
    let domain_label = t!("build-setting-web-custom-domain-url");
    let r = labelled(ui, &[(ix, domain_label.as_str(), None)]);
    let id = Id::new(setting::web::DOMAIN.name());
    let saved = get(p, &setting::web::DOMAIN, "");
    let rect = Rect::from_min_size(pos2(ix, r.top()), vec2(467.0, FIELD));
    let e = field(ui, rect, id, &saved, "example.com", kit::any, Look::default());
    if e.changed {
        let v = e.text.trim().to_string();
        if v.is_empty() { ui.ctx().data_mut(|d| d.insert_temp(Id::new("web-domain-touched"), true)); }
        put(p, &setting::web::DOMAIN, v);
    }
    let connect = filled(ui, Rect::from_min_size(pos2(ix + 476.0, r.top()), vec2(84.0, FIELD)), '\0', &t!("build-setting-web-connect"), Id::new("web-domain-connect"));
    let domain = get(p, &setting::web::DOMAIN, "");
    if connect {
        if domain.is_empty() { ui.ctx().data_mut(|d| d.insert_temp(Id::new("web-domain-touched"), true)); }
        else if domain_valid(&domain) {
            app.toast(t!("build-setting-web-connect-toast", domain = domain.as_str()));
        }
    }
    let p = app.project.scope();
    let message = if domain.is_empty() { domain_touched(ui).then(|| t!("build-setting-web-empty-domain")) } else if !domain_valid(&domain) { Some(t!("build-setting-web-invalid-domain")) } else { None };
    if let Some(m) = &message {
        let r = row(ui, 21.5);
        text(ui, pos2(ix, r.top() + 13.5), Align2::LEFT_CENTER, m, regular(NOTE), color(ui, Role::ErrorText));
    }
    if !domain.is_empty() {
        space(ui, if message.is_some() { 13.5 } else { 14.5 });
        let r = row(ui, 30.0);
        let www = flag(p, &setting::web::INCLUDE_WWW, true);
        if let Some(v) = switch_cell(ui, ix, r.center().y, setting::web::INCLUDE_WWW.name(), &t!("build-setting-web-also-www", domain = domain.as_str()), www, None) { put(p, &setting::web::INCLUDE_WWW, v.to_string()); }
        dns(ui, p, ix, &domain);
        space(ui, 25.0);
    } else {
        space(ui, 23.5);
    }
    let r = row(ui, 1.0);
    ui.painter().hline(ix..=ix + WIDE - 48.0, r.center().y, Stroke::new(1.0, color(ui, RULE_ROLE)));
    space(ui, 16.5);
    let r = row(ui, FIELD);
    let a = text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "0/1", bold(BODY), color(ui, TEXT));
    let b = text(ui, pos2(a.right() + 4.0, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-team-domains-used"), regular(BODY), color(ui, MUTED));
    kit::button_response(ui, Rect::from_min_size(pos2(b.right() + 11.0, r.top()), vec2(152.0, FIELD)), '\0', &t!("build-setting-web-add-team-domains"), Id::new("web-team-domains"));
    space(ui, 9.0);
    let r = row(ui, 17.0);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-add-domains-help"), regular(BODY), color(ui, MUTED));
}

fn dns(ui: &mut Ui, p: &crate::core::model::Project, ix: f32, domain: &str) {
    space(ui, 25.0);
    let r = row(ui, 18.0);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-web-set-up-dns"), bold(BODY), color(ui, TEXT));
    space(ui, 4.0);
    let para = t!("build-setting-web-dns-help");
    let lines = wrap(ui, &para, &regular(BODY), WIDE - 48.0);
    let r = row(ui, lines.len() as f32 * 19.0);
    for (i, l) in lines.iter().enumerate() {
        text(ui, pos2(ix, r.top() + 9.5 + i as f32 * 19.0), Align2::LEFT_CENTER, l, regular(BODY), color(ui, MUTED));
    }
    space(ui, 13.0);
    let records = dns_records(p, domain);
    let (cname, ctype, cvalue, ccopy) = (ix + 12.0, ix + 239.0, ix + 359.0, ix + 616.5);
    let value_width = ccopy - 16.0 - cvalue;
    let laid: Vec<Vec<String>> = records.iter().map(|(_, _, _, v)| wrap_at(ui, v, value_width)).collect();
    let heights: Vec<f32> = records.iter().zip(&laid).map(|((n, _, _, _), v)| if !n.is_empty() || v.len() > 1 { 53.0 } else { 40.0 }).collect();
    let total = 33.0 + heights.iter().sum::<f32>();
    let r = row(ui, total);
    let table = Rect::from_min_size(pos2(ix, r.top()), vec2(640.0, total));
    let painter = ui.painter().clone();
    painter.rect_stroke(table, 6, Stroke::new(1.0, color(ui, FIELD_BORDER)), StrokeKind::Inside);
    let hy = table.top() + 16.5;
    for (x, h) in [(cname, t!("build-setting-web-name")), (ctype, t!("build-setting-web-type")), (cvalue, t!("build-setting-web-value"))] {
        painter.text(pos2(x, hy), Align2::LEFT_CENTER, h, kit::semibold(NOTE), color(ui, MUTED));
    }
    let mut y = table.top() + 33.0;
    for (i, ((name, full, kind, value), lines)) in records.iter().zip(&laid).enumerate() {
        painter.hline(table.left() + 1.0..=table.right() - 1.0, y, Stroke::new(1.0, color(ui, FIELD_BORDER)));
        let h = heights[i];
        let cy = y + h / 2.0;
        if name.is_empty() {
            painter.text(pos2(cname, cy), Align2::LEFT_CENTER, full, regular(NOTE), color(ui, MUTED));
        } else {
            painter.text(pos2(cname, cy - 9.0), Align2::LEFT_CENTER, name, regular(BODY), color(ui, TEXT));
            painter.text(pos2(cname, cy + 9.5), Align2::LEFT_CENTER, full, regular(NOTE), color(ui, MUTED));
        }
        painter.text(pos2(ctype, cy), Align2::LEFT_CENTER, *kind, regular(BODY), color(ui, TEXT));
        let top = cy - (lines.len() as f32 - 1.0) * 9.5;
        for (k, l) in lines.iter().enumerate() {
            painter.text(pos2(cvalue, top + k as f32 * 19.0), Align2::LEFT_CENTER, l, regular(BODY), color(ui, TEXT));
        }
        if icon_button(ui, pos2(ccopy, cy), icon::COPY, 14.0, Id::new(("web-dns-copy", i)), &t!("build-setting-web-copy-value"), 29.0) {
            ui.ctx().copy_text(value.clone());
        }
        y += h;
    }
}

fn wrap_at(ui: &Ui, s: &str, width: f32) -> Vec<String> {
    let w = |t: &str| ui.painter().layout_no_wrap(t.to_string(), regular(BODY), color(ui, TEXT)).size().x;
    let mut out = vec![];
    let mut rest = s.to_string();
    while w(&rest) > width {
        let cut = rest.char_indices().filter(|(i, c)| *c == '-' && w(&rest[..i + 1]) <= width).map(|(i, _)| i + 1).last()
            .or_else(|| rest.char_indices().map(|(i, _)| i).filter(|i| *i > 0 && w(&rest[..*i]) <= width).last());
        let Some(cut) = cut else { break };
        out.push(rest[..cut].to_string());
        rest = rest[cut..].to_string();
    }
    out.push(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_is_on_by_default_like_the_platforms_page() {
        let p = crate::core::model::Project::blank("Blank");
        assert!(web_enabled(&p));
        assert_eq!(setting::platform::WEB.get(&p), "true");
        assert!(crate::setting::platform_settings::enabled(&p).contains(&"web"));
    }

    #[test]
    fn validations() {
        for ok in ["mytesta-nucgzd", "abc", "a1-b2"] { assert!(subdomain_valid(ok), "{ok}"); }
        for bad in ["", "A b", "-abc", "abc-", "a_b", "Mytesta"] { assert!(!subdomain_valid(bad), "{bad}"); }
        for ok in ["test.example", "www.my-site.com", "a.b.co"] { assert!(domain_valid(ok), "{ok}"); }
        for bad in ["abc", "", "a..com", "-a.com", "a.c", "a.123", "a b.com"] { assert!(!domain_valid(bad), "{bad}"); }
        for ok in ["#f1f4f8", "F1F4F8", "#abc", "#11223344"] { assert!(hex_valid(ok), "{ok}"); }
        for bad in ["", "#", "zzz", "#12345", "#f1f4fg"] { assert!(!hex_valid(bad), "{bad}"); }
        assert_eq!(normalize_hex("F1F4F8"), "#f1f4f8");
        assert_eq!(normalize_hex("#AbC"), "#aabbcc");
        assert_eq!(site_hint("My Shop 2!"), "my-shop-2");
        assert!("A b!".chars().filter(|c| subdomain_char(*c)).eq("A b".chars()));
    }

    #[test]
    fn defaults_are_the_originals() {
        let p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(subdomain(&p), "mytesta");
        assert_eq!((status_bar_color(&p).as_str(), orientation(&p), url_strategy_choice(&p), cors(&p)), (STATUS_BAR_DEFAULT, "Portrait Primary", "Path (default)", "None"));
        assert!(flag(&p, &setting::web::WATERMARK, true) && flag(&p, &setting::web::EMOJI, true) && flag(&p, &setting::web::INCLUDE_WWW, true));
        assert!(!flag(&p, &setting::web::PWA, false) && !flag(&p, &setting::web::INDEXING, false) && !flag(&p, &setting::web::WASM, false));
        assert_eq!(canvaskit_url(&p), "/canvaskit/");
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn dns_records_follow_also_www() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        setting::web::SUBDOMAIN.set(&mut p, "mytesta-nucgzd");
        let r = dns_records(&p, "abc");
        assert_eq!(r[0], (String::new(), "abc".to_string(), "A", DNS_IP.to_string()));
        assert_eq!(r[1], ("www".to_string(), "www.abc".to_string(), "CNAME", "mytesta-nucgzd.custom-domain-proxy.flutterflow.app".to_string()));
        setting::web::INCLUDE_WWW.set(&mut p, false);
        assert_eq!(dns_records(&p, "abc")[1], ("_flutterflow".to_string(), "_flutterflow.abc".to_string(), "TXT", "mytesta-nucgzd".to_string()));
    }

    #[test]
    fn settings_are_kept_per_environment() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        put(&mut p, &setting::web::DOMAIN, "prod.example.com");
        crate::setting::project_setup::environment::model::add_environment(&mut p, "Staging");
        p.current_env = "Staging".into();
        assert_eq!(get(&p, &setting::web::DOMAIN, ""), "");
        put(&mut p, &setting::web::DOMAIN, "staging.example.com");
        p.current_env = "Production".into();
        assert_eq!(get(&p, &setting::web::DOMAIN, ""), "prod.example.com");
    }
}

#[cfg(test)]
mod ui_tests {
    use crate::gate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch/web-deployment");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn state(capture: &str, settings: serde_json::Value, steps: serde_json::Value) -> serde_json::Value {
        let mut s = serde_json::json!({"platform.web": "false", "web.subdomain": "mytesta-nucgzd"});
        for (k, v) in settings.as_object().unwrap() { s[k] = v.clone(); }
        serde_json::json!({"capture": capture, "section": "Web Deployment", "settings": s, "steps": steps})
    }

    #[test]
    fn web_off_shows_the_banner_and_every_card() {
        let t = texts(state("top", serde_json::json!({}), serde_json::json!([])));
        for s in ["\tEnable web support before publishing.", "\tOpen platform settings", "\tSite", "\tmytesta-nucgzd", "\t.flutterflow.app", "\tBranding", "\t#f1f4f8", "\tOptions", "\tURL Strategy", "\tPath (default)"] {
            assert!(t.contains(s), "{s}\n{t}");
        }
        let t = texts(state("on", serde_json::json!({"platform.web": "true"}), serde_json::json!([])));
        assert!(!t.contains("Enable web support") && t.contains("\tNot published yet.") && t.contains("\tPublish to make your web app live at mytesta-nucgzd.flutterflow.app."), "{t}");
    }

    #[test]
    fn the_domain_says_what_is_wrong_and_shows_its_records() {
        let t = texts(state("abc", serde_json::json!({}), serde_json::json!([{"scroll": -2000}, {"click": "example.com"}, {"type": "abc"}, {"scroll": -2000}])));
        assert!(t.contains(super::INVALID_DOMAIN) && t.contains("\tAlso www.abc") && t.contains("\tCNAME") && t.contains("\t34.136.28.237"), "{t}");
        let t = texts(state("empty", serde_json::json!({}), serde_json::json!([{"scroll": -2000}, {"click": "example.com"}, {"type": "a"}, {"key": "Backspace"}, {"blur": true}])));
        assert!(t.contains(super::EMPTY_DOMAIN) && !t.contains("Set up DNS"), "{t}");
        let t = texts(state("txt", serde_json::json!({"web.domain": "test.example", "web.include_www": "false"}), serde_json::json!([{"scroll": -2000}])));
        assert!(t.contains("\tTXT") && t.contains("\t_flutterflow.test.example") && !t.contains(super::INVALID_DOMAIN), "{t}");
    }

    #[test]
    fn revealed_fields_follow_their_switches() {
        let t = texts(state("pwa", serde_json::json!({"web.pwa": "true"}), serde_json::json!([{"scroll": -400}])));
        assert!(t.contains("\tWeb Orientation") && t.contains("\tPortrait Primary"), "{t}");
        let t = texts(state("ck", serde_json::json!({"web.bundle_canvaskit": "true", "web.cors_proxy": "Custom Proxy URL"}), serde_json::json!([{"scroll": -900}])));
        assert!(t.contains("\tCanvasKit Base URL") && t.contains("\t/canvaskit/") && t.contains("\tCustom Proxy URL"), "{t}");
        let t = texts(state("fb", serde_json::json!({"web.cors_proxy": "Deploy with Firebase"}), serde_json::json!([{"scroll": -900}])));
        assert!(t.contains("\tNot deployed") && t.contains("\tDeploy"), "{t}");
    }

    #[test]
    fn an_invalid_site_url_is_dropped_when_left() {
        let t = texts(state("site", serde_json::json!({}), serde_json::json!([{"click": "mytesta-nucgzd", "dx": 120}, {"key": "End"}, {"key": "Backspace", "times": 14}, {"type": "A b!"}, {"blur": true}])));
        assert!(t.contains("\tmytesta-nucgzd") && !t.contains("\tA b"), "{t}");
        let t = texts(state("site2", serde_json::json!({}), serde_json::json!([{"click": "mytesta-nucgzd", "dx": 120}, {"key": "End"}, {"key": "Backspace", "times": 14}, {"type": "shop-2"}, {"blur": true}])));
        assert!(t.contains("\tshop-2"), "{t}");
    }
}
