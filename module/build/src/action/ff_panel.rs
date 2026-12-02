use super::*;
use crate::core::model::{ActionCall, Project, Variable};
use egui::{pos2, vec2, Rect, RichText, Sense, Stroke, Ui};

#[derive(Default)]
pub(crate) struct FormResult {
    pub change: bool,
    pub open_source: Option<usize>,
    pub create_source: Option<(String, Sel)>,
    pub open_block: Option<u64>,
    pub create_block: Option<(String, Sel)>,
    pub pick: Option<Rect>,
}

fn shell(ui: &mut Ui, height: f32, filled: bool) -> (Rect, egui::Response) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let fill = if filled { hue(ui, Role::BuildActionParam) } else { hue(ui, Role::BuildActionSurface) };
    ui.painter().rect(r, egui::CornerRadius::same(8), fill, Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    (r, resp)
}

fn select_field_styled(ui: &mut Ui, text: &str, filled: bool) -> egui::Response {
    let (r, resp) = shell(ui, 32.0, filled);
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), hue(ui, Role::Text));
    ui.painter().with_clip_rect(r.shrink2(vec2(10.0, 0.0))).galley(pos2(r.left() + 10.0, r.center().y - galley.size().y / 2.0), galley, hue(ui, Role::Text));
    ui.painter().text(pos2(r.right() - 14.0, r.center().y), egui::Align2::CENTER_CENTER, '\u{e06d}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    resp
}

fn select_field(ui: &mut Ui, text: &str) -> egui::Response {
    select_field_styled(ui, text, false)
}

fn static_select(ui: &mut Ui, text: &str) {
    let _ = select_field(ui, text);
}

fn info_icon(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
    let c = r.center();
    ui.painter().circle_stroke(c, 6.0, Stroke::new(1.0, hue(ui, Role::TextMuted)));
    ui.painter().text(c, egui::Align2::CENTER_CENTER, "i", egui::FontId::proportional(8.0), hue(ui, Role::TextMuted));
}

fn toggle_row(ui: &mut Ui, label: &str, help: bool, on: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(hue(ui, Role::Text)).size(13.0));
        if help { info_icon(ui); }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if flow_switch(ui, *on).clicked() {
                *on = !*on;
                changed = true;
            }
        });
    });
    changed
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(3.0);
    ui.label(RichText::new(title).color(hue(ui, Role::Text)).font(egui::FontId::new(14.0, crate::render::bold_family())));
    ui.add_space(2.0);
}

fn card(ui: &mut Ui, id_salt: impl std::hash::Hash, title: &str, required: bool, default_open: bool, muted: bool, body: impl FnOnce(&mut Ui)) {
    ui.push_id(id_salt, |ui| {
        let id = ui.id().with("open");
        let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
        egui::Frame::new().fill(hue(ui, Role::BuildActionParam)).stroke(Stroke::new(1.0, hue(ui, Role::BuildPanelEdge))).corner_radius(10).inner_margin(egui::Margin { left: 13, right: 13, top: 0, bottom: 12 }).show(ui, |ui| {
            let (hr, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 47.0), Sense::click());
            let title_color = if muted { hue(ui, Role::TextMuted) } else { hue(ui, Role::Text) };
            ui.painter().text(pos2(hr.left(), hr.center().y), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(13.0), title_color);
            if required {
                let w = ui.painter().layout_no_wrap(title.to_string(), egui::FontId::proportional(13.0), title_color).size().x;
                ui.painter().text(pos2(hr.left() + w + 4.0, hr.center().y - 4.0), egui::Align2::LEFT_CENTER, "*", egui::FontId::proportional(11.0), hue(ui, Role::BuildStudioRed));
            }
            ui.painter().text(pos2(hr.right() - 4.0, hr.center().y), egui::Align2::CENTER_CENTER, if open { '\u{e06d}' } else { '\u{e06f}' }.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
            ui.painter().hline(hr.x_range(), hr.bottom() - 0.5, Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)));
            if resp.clicked() { open = !open; }
            if open {
                ui.add_space(if muted { 12.0 } else { 9.0 });
                body(ui);
            }
        });
        ui.data_mut(|d| d.insert_temp(id, open));
        ui.add_space(if muted { 6.0 } else { 2.0 });
    });
}

fn display_type(ty: &str) -> &str {
    match ty {
        "int" => "Integer",
        "double" => "Double",
        "bool" => "Boolean",
        other => other,
    }
}

fn type_glyph(ty: &str) -> &'static str {
    match ty {
        "String" => "T",
        "Integer" | "int" | "Double" | "double" | "Number" => "#",
        "Boolean" | "bool" => "◐",
        "AudioPath" | "Audio" => "♪",
        _ => "{}",
    }
}

fn value_chip(ui: &mut Ui, ty: &str, value: &mut String, info: &Info, required: bool, multiline: bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let empty = value.trim().is_empty();
    let edge = if required && empty { hue(ui, Role::BuildStudioRed) } else { hue(ui, Role::BuildPanelEdge) };
    ui.painter().rect(r, egui::CornerRadius::same(8), hue(ui, Role::BuildActionSurface), Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 14.0, r.center().y), egui::Align2::CENTER_CENTER, type_glyph(ty), egui::FontId::monospace(12.0), hue(ui, Role::TextMuted));
    let bound = crate::core::bindings::bound(value).is_some() || value.starts_with("{{");
    let shown = if bound { crate::core::bindings::shown_value(value) } else if empty { t!("build-action-value").to_string() } else { value.clone() };
    let color = if empty { hue(ui, Role::TextMuted) } else { hue(ui, Role::BuildActionValue) };
    let clip = egui::Rect::from_min_max(pos2(r.left() + 28.0, r.top() + 3.0), pos2(r.right() - 36.0, r.bottom() - 3.0));
    let galley = if multiline {
        ui.painter().layout(shown, egui::FontId::proportional(12.5), color, clip.width())
    } else {
        ui.painter().layout_no_wrap(shown, egui::FontId::proportional(12.5), color)
    };
    let y = r.top() + 3.0;
    ui.painter().with_clip_rect(clip).galley(pos2(r.left() + 28.0, y), galley, color);
    ui.painter().text(pos2(r.right() - 14.0, r.center().y), egui::Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    egui::Popup::menu(&resp).width(280.0).show(|ui| {
        ui.label(RichText::new(format!("{ty}")).color(hue(ui, Role::TextMuted)).size(12.0));
        ui.add_space(4.0);
        if !bound_value_ui(ui, value) {
            flow_text_with_vars(ui, value, "", true, |ui| var_menu(ui, info));
        }
        if ui.button(t!("build-action-clear")).clicked() {
            value.clear();
            ui.close();
        }
    });
}

fn value_card(ui: &mut Ui, id_salt: impl std::hash::Hash, title: &str, required: bool, ty: &str, value: &mut String, info: &Info, multiline: bool, show_type: bool, muted: bool) {
    card(ui, id_salt, title, required, true, muted, |ui| {
        if show_type {
            ui.label(RichText::new(format!("Type: {}", display_type(ty))).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.add_space(8.0);
        }
        flow_label(ui, &t!("build-action-value"));
        value_chip(ui, ty, value, info, required, multiline);
    });
}

fn output_field(ui: &mut Ui, value: &mut String) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(r, egui::CornerRadius::same(8), hue(ui, Role::BuildActionSurface), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let edit = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 4.0), pos2(r.right() - 36.0, r.bottom() - 4.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("ff_output", r.min.x.to_bits(), r.min.y.to_bits())).max_rect(edit).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add(egui::TextEdit::singleline(value).frame(false).margin(egui::Margin::ZERO).desired_width(edit.width()).text_color(hue(&child, Role::Text)));
    let clear = Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(24.0, 24.0));
    let resp = ui.interact(clear, ui.id().with(("ff_output_clear", r.min.x.to_bits(), r.min.y.to_bits())), Sense::click());
    ui.painter().text(clear.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(14.0), if resp.hovered() { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) });
    if resp.clicked() { value.clear(); }
}

fn outline_button(ui: &mut Ui, label: &str) -> egui::Response {
    outline_button_width(ui, label, ui.available_width())
}

fn outline_button_width(ui: &mut Ui, label: &str, width: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    ui.painter().rect(r, egui::CornerRadius::same(8), hue(ui, Role::BuildActionSurface), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(13.0), hue(ui, Role::Text));
    resp
}

fn menu_select(ui: &mut Ui, id: &str, text: &str, options: &[String], filled: bool) -> Option<String> {
    let resp = select_field_styled(ui, text, filled);
    let mut chosen = None;
    egui::Popup::menu(&resp).id(ui.id().with(("ff_menu", id))).width(313.0).show(|ui| {
        ui.set_min_width(287.0);
        for o in options {
            if ui.selectable_label(o == text, o).clicked() {
                chosen = Some(o.clone());
                ui.close();
            }
        }
    });
    chosen
}

fn combo_strings(ui: &mut Ui, id: &str, value: &mut String, options: &[String], _width: f32) -> bool {
    let before = value.clone();
    if let Some(chosen) = menu_select(ui, id, value.as_str(), options, false) {
        *value = chosen;
    }
    *value != before
}

fn boxed_text(ui: &mut Ui, width: f32, value: &mut String) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter().rect(r, egui::CornerRadius::same(8), hue(ui, Role::BuildActionSurface), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let edit = egui::Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 4.0), pos2(r.right() - 10.0, r.bottom() - 4.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("ff_boxed", r.min.x.to_bits(), r.min.y.to_bits())).max_rect(edit).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let inner = child.add(egui::TextEdit::singleline(value).frame(false).margin(egui::Margin::ZERO).desired_width(edit.width()).horizontal_align(egui::Align::Center).text_color(hue(&child, Role::Text)));
    let _ = resp;
    inner
}

fn page_name(project: &Project, id: &str) -> String {
    id.parse::<u64>().ok().and_then(|id| project.page(id)).map(|p| p.name.clone()).unwrap_or_default()
}

fn action_target(c: &ActionCall, project: &Project) -> String {
    match c.kind.as_str() {
        "navigate_to" => page_name(project, c.get("page")),
        "action_block" | "custom_action" => c.get("name").to_string(),
        _ => String::new(),
    }
}

pub(crate) fn top_select(ui: &mut Ui, c: &ActionCall, project: &Project) -> egui::Response {
    let title = match c.kind.as_str() {
        "informational_dialog" | "confirm_dialog" | "custom_dialog" | "bottom_sheet" => "Alert Dialog".to_string(),
        "play_sound" => "Play Sound".to_string(),
        _ => {
            let label = def(&c.kind).map(|d| d.label).unwrap_or(c.kind.as_str());
            let target = action_target(c, project);
            if target.is_empty() { label.to_string() } else { format!("{label} {target}") }
        }
    };
    select_field(ui, &title)
}

fn error_line(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(hue(ui, Role::BuildStudioRed)).size(12.0));
}

fn custom_action(ui: &mut Ui, c: &mut ActionCall, info: &Info, sel: &Sel, out: &mut FormResult) {
    let names: Vec<String> = info.sources.iter().filter(|f| f.category == "Actions").map(|f| f.name.clone()).collect();
    flow_label(ui, &t!("build-action-custom-action-name"));
    let mut name = c.get("name").to_string();
    if combo_strings(ui, "ff_custom_name", &mut name, &names, flow_width(ui)) {
        c.params.insert("name".into(), name);
    }
    let found = info.sources.iter().enumerate().find(|(_, f)| f.category == "Actions" && f.name == c.get("name")).map(|(i, f)| (i, f.clone()));
    if let Some((idx, file)) = found {
        ui.add_space(7.0);
        if outline_button(ui, &format!("</> {}", t!("build-action-edit-custom-action"))).clicked() {
            out.open_source = Some(idx);
        }
        ui.add_space(8.0);
        section(ui, &t!("build-action-set-action-arguments"));
        for p in &file.parameters {
            let key = format!("arg:{}", p.name);
            let value = c.params.entry(key).or_default();
            let ty = crate::editor::code::custom::ty(&p.ty, p.is_list, p.nullable);
            value_card(ui, ("ff_arg", p.name.as_str()), &p.name, !p.nullable, &ty, value, info, false, true, false);
        }
    } else {
        if names.is_empty() {
            ui.label(RichText::new(t!("build-action-no-custom-actions-yet")).color(hue(ui, Role::TextMuted)).size(12.0));
        }
        if outline_button(ui, &t!("build-action-create-new-definition")).clicked() {
            out.create_source = Some(("Actions".into(), sel.clone()));
        }
    }
}

fn action_block(ui: &mut Ui, c: &mut ActionCall, info: &Info, project: &Project, out: &mut FormResult) {
    flow_label(ui, &t!("build-action-type"));
    static_select(ui, "App Action Blocks");
    ui.add_space(8.0);
    flow_label(ui, &t!("build-action-project-name"));
    static_select(ui, "Current Project");
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        flow_label(ui, &t!("build-action-action-block-name"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.link(RichText::new(t!("build-action-view")).color(hue(ui, Role::Accent)).size(12.0)).clicked() {
                if let Some(b) = project.action_blocks.iter().find(|b| b.name == c.get("name")) { out.open_block = Some(b.id); }
            }
        });
    });
    let names: Vec<String> = project.action_blocks.iter().map(|b| b.name.clone()).collect();
    let mut name = c.get("name").to_string();
    if combo_strings(ui, "ff_block_name", &mut name, &names, flow_width(ui)) {
        c.params.insert("name".into(), name);
    }
    ui.add_space(8.0);
    let mut up = c.params.get("update_page_after").map(|v| v != "false").unwrap_or(true);
    if toggle_row(ui, &t!("build-action-update-page-after"), false, &mut up) {
        c.params.insert("update_page_after".into(), up.to_string());
    }
    let mut nb = c.params.get("non_blocking").map(|v| v == "true").unwrap_or(false);
    if toggle_row(ui, &t!("build-action-non-blocking"), false, &mut nb) {
        c.params.insert("non_blocking".into(), nb.to_string());
    }
    if let Some(block) = project.action_blocks.iter().find(|b| b.name == c.get("name")) {
        if !block.params.is_empty() {
            section(ui, &t!("build-action-set-action-arguments"));
            for p in &block.params {
                let key = format!("arg:{}", p.name);
                let value = c.params.entry(key).or_default();
                let ty = p.ty.label().to_string();
                value_card(ui, ("ff_block_arg", p.name.as_str()), &p.name, p.required, &ty, value, info, false, true, false);
            }
        }
    } else if !names.is_empty() {
        error_line(ui, &t!("build-action-select-an-existing-definition-or"));
    }
    let _ = info;
}

fn navigate_to(ui: &mut Ui, c: &mut ActionCall, info: &Info, project: &Project) {
    flow_label(ui, &t!("build-action-select-page"));
    let pages: Vec<(String, String)> = project.pages.iter().map(|p| (p.id.to_string(), p.name.clone())).collect();
    let mut page = c.get("page").to_string();
    let shown = pages.iter().find(|(id, _)| *id == page).map(|(_, n)| n.clone()).unwrap_or_else(|| t!("build-action-choose").to_string());
    let names: Vec<String> = pages.iter().map(|(_, n)| n.clone()).collect();
    if let Some(chosen) = menu_select(ui, "ff_page", &shown, &names, false) {
        if let Some((id, _)) = pages.iter().find(|(_, n)| *n == chosen) { page = id.clone(); }
    }
    if page != c.get("page") { c.params.insert("page".into(), page.clone()); }
    ui.add_space(8.0);
    let mut allow = c.params.get("allow_back").map(|v| v != "false").unwrap_or(true);
    if toggle_row(ui, &t!("build-action-allow-back-navigation"), true, &mut allow) {
        c.params.insert("allow_back".into(), allow.to_string());
    }
    ui.add_space(8.0);
    flow_label(ui, &t!("build-action-transition-type"));
    let mut transition = c.params.get("transition").cloned().unwrap_or_else(|| "None".into());
    let shown = if transition == "None" { "Instant".to_string() } else { transition.clone() };
    let mut options = vec!["Instant".to_string()];
    options.extend(TRANSITIONS.iter().filter(|v| **v != "None").map(|v| v.to_string()));
    if let Some(chosen) = menu_select(ui, "ff_transition", &shown, &options, false) {
        transition = if chosen == "Instant" { "None".into() } else { chosen };
        c.params.insert("transition".into(), transition.clone());
    }
    if transition != "None" {
        ui.add_space(8.0);
        flow_label(ui, &t!("build-action-duration-ms"));
        let value = c.params.entry("duration".into()).or_insert_with(|| "300".into());
        flow_text(ui, value, "300");
    }
    ui.add_space(10.0);
    section(ui, &t!("build-action-parameters"));
    if let Some(page) = page.parse::<u64>().ok().and_then(|id| project.page(id)) {
        for p in &page.params {
            let key = format!("arg:{}", p.name);
            let value = c.params.entry(key).or_default();
            param_row(ui, ("ff_page_param", p.name.as_str()), &p.name, p.required, &p.ty.label().to_string(), value, info);
        }
    }
    if outline_button(ui, &t!("build-action-define")).clicked() {
        ui.ctx().copy_text(String::new());
    }
}

fn param_row(ui: &mut Ui, id_salt: impl std::hash::Hash, name: &str, required: bool, ty: &str, value: &mut String, info: &Info) {
    ui.push_id(id_salt, |ui| {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
        ui.painter().rect(r, egui::CornerRadius::same(10), hue(ui, Role::BuildActionSurface), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
        let required = if required { format!("{name} *") } else { name.to_string() };
        ui.painter().text(pos2(r.left() + 10.0, r.center().y), egui::Align2::LEFT_CENTER, required, egui::FontId::proportional(13.0), hue(ui, Role::Text));
        ui.painter().text(pos2(r.right() - 12.0, r.center().y), egui::Align2::CENTER_CENTER, '\u{e06f}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
        egui::Popup::menu(&resp).width(280.0).show(|ui| {
            ui.label(RichText::new(format!("{name} · {ty}")).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.add_space(4.0);
            if !bound_value_ui(ui, value) {
                flow_text_with_vars(ui, value, "", false, |ui| var_menu(ui, info));
            }
        });
    });
    ui.add_space(6.0);
}

fn volume_slider(ui: &mut Ui, value: &mut f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(197.0, 24.0), Sense::click_and_drag());
    let rail = egui::Rect::from_center_size(r.center(), vec2(r.width(), 4.0));
    ui.painter().rect_filled(rail, 2, hue(ui, Role::BuildPanelEdge));
    let t = value.clamp(0.0, 1.0);
    let x = rail.left() + 7.0 + t * (rail.width() - 14.0);
    ui.painter().rect_filled(egui::Rect::from_min_max(rail.min, pos2(x, rail.max.y)), 2, hue(ui, Role::BuildActionLine));
    ui.painter().circle_filled(pos2(x, r.center().y), 7.0, Color32::WHITE);
    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let v = ((p.x - rail.left() - 7.0) / (rail.width() - 14.0)).clamp(0.0, 1.0);
            if (*value - v).abs() > 1e-4 { *value = v; changed = true; }
        }
    }
    changed
}

fn play_sound(ui: &mut Ui, c: &mut ActionCall, info: &Info) {
    flow_label(ui, &t!("build-action-name"));
    let name = c.params.entry("name".into()).or_default();
    flow_text(ui, name, "");
    ui.add_space(5.0);
    flow_label(ui, &t!("build-action-audio-type"));
    let mut kind = c.params.get("audio_type").cloned().unwrap_or_else(|| "Network".into());
    let before = kind.clone();
    if let Some(chosen) = menu_select(ui, "ff_audio_type", &kind, &["Network".to_string(), "Asset".to_string()], true) {
        kind = chosen;
    }
    if kind != before { c.params.insert("audio_type".into(), kind.clone()); }
    ui.add_space(12.0);
    let title = if kind == "Asset" { t!("build-action-asset-path") } else { t!("build-action-network-path") };
    let value = c.params.entry("audio".into()).or_default();
    card(ui, "ff_audio_path", &title, false, true, true, |ui| {
        flow_label(ui, &t!("build-action-value"));
        value_chip(ui, "AudioPath", value, info, false, false);
    });
    ui.add_space(25.0);
    flow_label(ui, &t!("build-action-volume"));
    let mut volume = c.params.get("volume").and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(9.0);
        if volume_slider(ui, &mut volume) { changed = true; }
        ui.add_space(12.0);
        let mut text = format!("{volume:.1}");
        if boxed_text(ui, 95.0, &mut text).changed() {
            if let Ok(v) = text.parse::<f32>() { volume = v.clamp(0.0, 1.0); changed = true; }
        }
    });
    if changed { c.params.insert("volume".into(), format!("{volume}")); }
    ui.add_space(4.0);
    let mut await_play = c.params.get("await").map(|v| v == "true").unwrap_or(false);
    if toggle_row(ui, &t!("build-action-await-playback"), true, &mut await_play) {
        c.params.insert("await".into(), await_play.to_string());
    }
}

fn informational_dialog(ui: &mut Ui, c: &mut ActionCall, info: &Info, out: &mut FormResult) {
    flow_label(ui, &t!("build-action-alert-dialog-type"));
    if select_field_styled(ui, &t!("build-action-informational-dialog"), true).clicked() { out.change = true; }
    ui.add_space(10.0);
    for (key, label, ty) in [("title", t!("build-action-title"), "String"), ("message", t!("build-action-message"), "String"), ("button", t!("build-action-dismiss-text"), "String")] {
        let value = c.params.entry(key.into()).or_default();
        value_card(ui, ("ff_dialog", key), &label, false, ty, value, info, key == "message", false, true);
    }
    ui.add_space(8.0);
    let mut nb = c.params.get("non_blocking").map(|v| v == "true").unwrap_or(false);
    if toggle_row(ui, &t!("build-action-non-blocking"), false, &mut nb) {
        c.params.insert("non_blocking".into(), nb.to_string());
    }
}

fn generic(ui: &mut Ui, c: &mut ActionCall, info: &Info, project: &Project, callbacks: &[Variable], sel: &Sel, out: &mut FormResult) {
    let pick = top_select(ui, c, project);
    if pick.clicked() {
        out.change = true;
        out.pick = Some(pick.rect);
    }
    ui.add_space(7.0);
    if let Some(d) = def(&c.kind) {
        for pd in d.params {
            if !crate::setting::app_setting::push::param_shown(project, d.id, pd.key) { continue; }
            if !crate::action::event_param_shown(project, c, pd.key) { continue; }
            let v = c.params.entry(pd.key.to_string()).or_insert_with(|| pd.default.to_string());
            let _ = param_ui(ui, pd, v, info, (sel.idx, pd.key));
        }
        if c.kind == "action_block" {
            if let Some(block) = project.action_blocks.iter().find(|b| b.name == c.get("name")) {
                if outline_button(ui, &t!("build-action-open-action-block")).clicked() { out.open_block = Some(block.id); }
            }
        }
        if c.kind == "add_local_app_event_handler" {
            if let Some(block) = project.action_blocks.iter().find(|b| b.name == c.get("block")) {
                if outline_button(ui, &t!("build-action-open-action-block")).clicked() { out.open_block = Some(block.id); }
            }
        }
        let _ = callbacks;
    }
}

pub(crate) fn action_form(ui: &mut Ui, c: &mut ActionCall, info: &Info, project: &Project, callbacks: &[Variable], sel: &Sel) -> FormResult {
    let mut out = FormResult::default();
    let captured = matches!(c.kind.as_str(), "custom_action" | "action_block" | "navigate_to" | "play_sound" | "informational_dialog");
    if captured {
        let pick = top_select(ui, c, project);
        if pick.clicked() {
            out.change = true;
            out.pick = Some(pick.rect);
        }
        ui.add_space(7.0);
    }
    match c.kind.as_str() {
        "custom_action" => custom_action(ui, c, info, sel, &mut out),
        "action_block" => action_block(ui, c, info, project, &mut out),
        "navigate_to" => navigate_to(ui, c, info, project),
        "play_sound" => play_sound(ui, c, info),
        "informational_dialog" => informational_dialog(ui, c, info, &mut out),
        _ => generic(ui, c, info, project, callbacks, sel, &mut out),
    }
    if let Some(d) = def(&c.kind) {
        let returns = if crate::editor::data::custom_classes::is_class_action(&c.kind) {
            crate::editor::data::custom_classes::returns_value(c, &info.sources)
        } else if c.kind == "custom_action" || c.kind == "custom_function" {
            info.sources.iter().find(|f| f.name == c.get("name") && ((c.kind == "custom_action" && f.category == "Actions") || (c.kind == "custom_function" && f.category == "Functions"))).map(|f| f.return_type != "void").unwrap_or(true)
        } else {
            true
        };
        if d.output.is_some() && returns {
            ui.add_space(4.0);
            flow_label(ui, &t!("build-action-action-output-variable-name"));
            output_field(ui, &mut c.output);
            ui.add_space(4.0);
        }
    }
    let dedicated_nb = matches!(c.kind.as_str(), "action_block" | "informational_dialog");
    if !dedicated_nb && def(&c.kind).map(|d| d.params.iter().any(|p| p.key == "non_blocking")).unwrap_or(false) {
        ui.add_space(8.0);
        let mut nb = c.params.get("non_blocking").map(|v| v == "true").unwrap_or(false);
        if toggle_row(ui, &t!("build-action-non-blocking"), false, &mut nb) {
            c.params.insert("non_blocking".into(), nb.to_string());
        }
    }
    out
}
fn small_button(ui: &mut Ui, label: &str, accent: bool) -> bool {
    let w = if accent { 92.0 } else { 76.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let fill = if accent { hue(ui, Role::BuildActionConfirm) } else { hue(ui, Role::BuildActionSurface) };
    let edge = if accent { hue(ui, Role::BuildActionConfirm) } else { hue(ui, Role::BuildPanelEdge) };
    let fg = if accent { hue(ui, Role::AccentText) } else { hue(ui, Role::Text) };
    ui.painter().rect(r, egui::CornerRadius::same(6), fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(12.5), fg);
    resp.clicked()
}

fn segment(ui: &mut Ui, label: &str, on: bool, width: f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    let fill = if on { hue(ui, Role::SurfaceRaised) } else { hue(ui, Role::SurfacePanel) };
    ui.painter().rect(r, egui::CornerRadius::same(6), fill, Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(12.5), if on { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) });
    resp.clicked()
}

fn condition_chip(ui: &mut Ui, text: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    ui.painter().rect(r, egui::CornerRadius::same(6), hue(ui, Role::SurfaceRaised), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 10.0, r.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(12.5), hue(ui, Role::BuildActionDetail));
    ui.painter().text(pos2(r.right() - 14.0, r.center().y), egui::Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    resp
}

fn ff_check_ui(ui: &mut Ui, c: &mut Condition, info: &Info, salt: &str) {
    flow_label(ui, "First Value");
    egui::ComboBox::from_id_salt((salt, "left")).selected_text(if c.left.is_empty() { t!("build-action-choose-a-value") } else { short_value(&c.left) }).width(flow_width(ui)).show_ui(ui, |ui| {
        for (group, items) in [("build-action-app-state", &info.app_vars), ("build-action-constants", &info.constants), ("build-action-page-state", &info.page_vars), ("build-action-action-outputs", &info.outputs)] {
            if !items.is_empty() { ui.label(RichText::new(fullapp_i18n::tr(&crate::LOCALE, group)).color(hue(ui, Role::TextMuted)).size(11.0)); }
            for v in items.iter() { ui.selectable_value(&mut c.left, v.clone(), v); }
        }
        let mut group = "";
        for (g, label, name) in &info.inputs {
            if g.as_str() != group { ui.label(RichText::new(g).color(hue(ui, Role::TextMuted)).size(11.0)); group = g; }
            ui.selectable_value(&mut c.left, name.clone(), label);
        }
        let valued: Vec<_> = info.widgets.iter().filter(|w| crate::editor::data::variable_sources::value_type(w.1).is_some()).collect();
        if !valued.is_empty() { ui.label(RichText::new(t!("build-action-widget-state")).color(hue(ui, Role::TextMuted)).size(11.0)); }
        for (wid, _, name) in valued { ui.selectable_value(&mut c.left, format!("{}{wid}", crate::editor::data::variable_sources::WIDGET_REF), name); }
    });
    ui.add_space(8.0);
    egui::ComboBox::from_id_salt((salt, "op")).selected_text(c.op.label()).width(flow_width(ui)).show_ui(ui, |ui| {
        for o in CondOp::ALL { ui.selectable_value(&mut c.op, o, o.label()); }
    });
    if !c.op.unary() {
        ui.add_space(8.0);
        flow_label(ui, "Second Value");
        flow_text(ui, &mut c.right, "");
    }
}

fn condition_row(ui: &mut Ui, index: usize, condition: &Condition, edit: &mut Option<usize>) {
    let text = if index == 0 {
        let mut primary = condition.clone();
        primary.extra.clear();
        cond_short(&primary)
    } else {
        cond_short(condition)
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-action-condition")).color(hue(ui, Role::Text)).size(13.5));
        info_icon(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_rich('\u{e0b7}', 13.0, hue(ui, Role::TextMuted))).frame(false)).clicked() {
                *edit = Some(index);
            }
        });
    });
    ui.label(RichText::new(&text).color(hue(ui, Role::BuildActionDetail)).size(12.0));
    if condition_chip(ui, &text).clicked() { *edit = Some(index); }
    ui.add_space(8.0);
}

pub(crate) fn condition_dialog(ctx: &egui::Context, right_rect: Rect, summary: &str, condition: &mut Condition, info: &Info, open: &mut bool, edit: &mut Option<usize>) -> Option<bool> {
    if !*open {
        *edit = None;
        return None;
    }
    let pos = pos2(right_rect.left() - 312.0, right_rect.top() + 92.0);
    let mut close = None;
    egui::Window::new("ff_condition_dialog").title_bar(false).resizable(false).order(egui::Order::Foreground).fixed_pos(pos).min_width(300.0).max_width(300.0)
        .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ctx, Role::BuildPanelEdge))).corner_radius(8).inner_margin(12))
        .show(ctx, |ui| {
            ui.set_width(276.0);
            ui.label(RichText::new(t!("build-action-set-variable")).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.label(RichText::new(t!("build-action-type-boolean")).color(hue(ui, Role::Text)).font(egui::FontId::new(14.0, crate::render::bold_family())));
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new(t!("build-action-variable")).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-action-multiple-conditions")).color(hue(ui, Role::Text)).size(14.0));
                info_icon(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let _ = ui.add(egui::Button::new(lucide_rich('\u{e0b7}', 13.0, hue(ui, Role::TextMuted))).frame(false));
                    let _ = ui.add(egui::Button::new(lucide_rich('\u{e1f9}', 13.0, hue(ui, Role::TextMuted))).frame(false));
                });
            });
            ui.label(RichText::new(summary).color(hue(ui, Role::BuildActionDetail)).size(12.0));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 117.0) / 2.0);
                let mut any = condition.any;
                if segment(ui, &t!("build-action-and"), !any, 58.0) { any = false; }
                if segment(ui, &t!("build-action-or"), any, 58.0) { any = true; }
                condition.any = any;
            });
            ui.add_space(12.0);
            ui.label(RichText::new(t!("build-action-first-condition")).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.add_space(6.0);
            condition_row(ui, 0, condition, edit);
            for k in 0..condition.extra.len() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("OR").color(hue(ui, Role::TextMuted)).size(12.0));
                    let _ = ui.add(egui::Button::new(lucide_rich('\u{e0b7}', 13.0, hue(ui, Role::TextMuted))).frame(false));
                });
                ui.add_space(6.0);
                condition_row(ui, k + 1, &condition.extra[k], edit);
            }
            if outline_button_width(ui, &t!("build-action-add-condition-button"), 150.0).clicked() {
                condition.extra.push(Condition::default());
            }
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if small_button(ui, &t!("build-action-confirm"), true) { close = Some(true); }
                ui.add_space(8.0);
                if small_button(ui, &t!("build-action-cancel"), false) { close = Some(false); }
            });
        });
    if close.is_some() {
        *open = false;
        *edit = None;
    }
    if let Some(which) = *edit {
        let nested_pos = pos2(right_rect.left() - 312.0 - 305.0, right_rect.top() + 220.0);
        let mut close_nested = false;
        let (cond, title) = if which == 0 {
            (&mut *condition, "Condition")
        } else if let Some(c) = condition.extra.get_mut(which - 1) {
            (c, "Condition")
        } else {
            *edit = None;
            return close;
        };
        let short = if which == 0 {
            let mut primary = cond.clone();
            primary.extra.clear();
            cond_short(&primary)
        } else {
            cond_short(cond)
        };
        egui::Window::new("ff_condition_nested").title_bar(false).resizable(false).order(egui::Order::Tooltip).fixed_pos(nested_pos).min_width(300.0).max_width(300.0)
            .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ctx, Role::BuildPanelEdge))).corner_radius(8).inner_margin(12))
            .show(ctx, |ui| {
                ui.set_width(276.0);
                ui.label(RichText::new(t!("build-action-set-variable")).color(hue(ui, Role::TextMuted)).size(12.0));
                ui.label(RichText::new(t!("build-action-type-boolean")).color(hue(ui, Role::Text)).font(egui::FontId::new(14.0, crate::render::bold_family())));
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(RichText::new(t!("build-action-variable")).color(hue(ui, Role::TextMuted)).size(12.0));
                ui.label(RichText::new(title).color(hue(ui, Role::Text)).size(14.0));
                ui.label(RichText::new(&short).color(hue(ui, Role::BuildActionDetail)).size(12.0));
                ui.add_space(10.0);
                egui::ScrollArea::vertical().max_height(430.0).show(ui, |ui| {
                    ff_check_ui(ui, cond, info, &format!("ff_nested_{which}"));
                });
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if small_button(ui, &t!("build-action-confirm"), true) { close_nested = true; }
                    ui.add_space(8.0);
                    if small_button(ui, &t!("build-action-cancel"), false) { close_nested = true; }
                });
            });
        if close_nested {
            *edit = None;
        }
    }
    close
}
