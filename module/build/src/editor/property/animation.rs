//! The widget's Animations tab, as the original draws it (evidence/rubriques20261114/orig/06-animations):
//! the trigger switch, Preview / Preview All, the trigger's options with their tooltips, one card per
//! effect (curve, duration, delay and the effect's values, each a slider with a number box and a
//! "Set from variable" button, folding to a summary), the card's ⋮ menu (copy, copy all, delete,
//! delete all), Paste Animation / Paste All Animations, and "+ Add Animation" with its effect menu.

pub use fullapp_build_core::editor::property::animation::*;
use crate::studio::{ACCENT, MUTED, TEXT};
use crate::core::bindings::{Choice, Input};
use crate::core::model::{AnimTrigger, Animation, Effect, VarType};
use egui::{vec2, Align2, Color32, FontId, Rect, Sense, Ui};
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::preview::PreviewState;
const FIELD_BORDER: Color32 = fullapp_ui::control::EDITOR_FIELD_BORDER;

fn lucide(ui: &Ui, pos: egui::Pos2, glyph: char, size: f32, color: Color32) {
    ui.painter().text(pos, Align2::CENTER_CENTER, glyph.to_string(), FontId::new(size, egui::FontFamily::Name(LUCIDE.into())), color);
}

/// An ⓘ that shows `text` when hovered; returns its width.
fn info(ui: &mut Ui, pos: egui::Pos2, text: &str, id: impl std::hash::Hash) -> f32 {
    let rect = Rect::from_center_size(pos + vec2(6.5, 0.0), vec2(14.0, 14.0));
    lucide(ui, rect.center(), '\u{e0f9}', 13.0, MUTED);
    ui.interact(rect, ui.id().with(("anim-info", id)), Sense::hover()).on_hover_text(text);
    14.0
}

/// An outlined button filling `rect`, its glyph and label centred (Preview, Paste Animation).
fn outline_button(ui: &mut Ui, rect: Rect, glyph: char, label: &str, id: impl std::hash::Hash) -> egui::Response {
    let response = ui.interact(rect, ui.id().with(("anim-outline", id)), Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 6, Color32::from_rgb(0x22, 0x25, 0x2B)); }
    ui.painter().rect_stroke(rect, 6, egui::Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    let font = FontId::proportional(13.0);
    let w = ui.painter().layout_no_wrap(label.into(), font.clone(), TEXT).size().x + 22.0;
    let left = rect.center().x - w / 2.0;
    lucide(ui, egui::pos2(left + 7.0, rect.center().y), glyph, 14.0, TEXT);
    ui.painter().text(egui::pos2(left + 22.0, rect.center().y), Align2::LEFT_CENTER, label, font, TEXT);
    response
}

/// A label and a switch on a 40-high row; the label's tooltip explains the option.
fn option_row(ui: &mut Ui, label: &str, tip: &str, on: &mut bool) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let text = ui.painter().text(row.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(13.0), Color32::from_rgb(0xC4, 0xC6, 0xCB));
    ui.interact(text, ui.id().with(("anim-option", label)), Sense::hover()).on_hover_text(tip);
    let switch = Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), vec2(34.0, 20.0));
    // A child that doesn't move the panel's cursor back up to the switch.
    crate::editor::property::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), on);
}

/// The capture's slider over `min..=max`: a 4-high rail, accent up to the value, a white knob.
fn slider(ui: &mut Ui, rect: Rect, value: &mut f64, min: f64, max: f64, id: impl std::hash::Hash) -> bool {
    let response = ui.interact(rect, ui.id().with(("anim-slider", id)), Sense::click_and_drag());
    let (left, right) = (rect.left() + 8.0, rect.right() - 8.0);
    let mut changed = false;
    if let Some(pos) = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked()) {
        let share = (((pos.x - left) / (right - left)) as f64).clamp(0.0, 1.0);
        let step = if max - min <= 2.0 { 0.01 } else { 1.0 };
        let v = ((min + share * (max - min)) / step).round() * step;
        if v != *value { *value = v; changed = true; }
    }
    let share = ((*value - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let x = left + (right - left) * share;
    let y = rect.center().y;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(egui::pos2(left, y - 2.0), egui::pos2(right, y + 2.0)), 2, fullapp_ui::control::EDITOR_SWITCH_OFF);
    p.rect_filled(Rect::from_min_max(egui::pos2(left, y - 2.0), egui::pos2(x, y + 2.0)), 2, ACCENT);
    p.circle_filled(egui::pos2(x, y), 7.0, Color32::WHITE);
    changed
}

/// A 96-wide number box (600.0); typing replaces the value when it parses.
fn number(ui: &mut Ui, rect: Rect, value: &mut f64, id: impl std::hash::Hash) -> bool {
    let key = ui.id().with(("anim-number", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| boxed(*value));
    let response = ui.put(rect, egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 0)));
    let mut changed = false;
    if response.changed() { if let Ok(v) = text.trim().parse::<f64>() { if v.is_finite() { *value = v; changed = true; } } }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

/// "Duration (ms) ⚙" over a slider and its box; bound to a variable it shows the binding instead.
#[allow(clippy::too_many_arguments)]
fn value_line(ui: &mut Ui, label: &str, info_text: Option<&str>, key: &'static str, input: &mut Input, default: f64, min: f64, max: f64,
    owner: u64, choices: &[Choice]) -> bool {
    let mut changed = false;
    ui.push_id(("anim-line", owner, key), |ui| {
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        let text = ui.painter().text(head.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(12.5), MUTED);
        let mut x = text.right() + 6.0;
        if let Some(tip) = info_text { x += info(ui, egui::pos2(x, head.center().y), tip, key) + 6.0; }
        // The orange "Set from variable" (Type: Double), with the shared picker.
        let mut bindings = crate::core::bindings::Bindings::new();
        if let Some(b) = input.variable.as_ref() { bindings.insert(key.to_string(), (**b).clone()); }
        let had = input.variable.is_some();
        crate::core::bindings::variable_button_at(ui, Rect::from_min_size(egui::pos2(x - 2.0, head.top()), vec2(20.0, 22.0)), label, owner, key, VarType::Double, &mut bindings, choices);
        match bindings.remove(key) {
            Some(b) => { if input.variable.as_deref() != Some(&b) { input.variable = Some(Box::new(b)); changed = true; } }
            None if had => { input.variable = None; changed = true; }
            None => {}
        }
        if input.variable.is_some() {
            crate::editor::property::inspector::input_ui(ui, "", input, choices);
            return;
        }
        ui.add_space(6.0);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
        let boxed_rect = Rect::from_min_size(egui::pos2(row.right() - 96.0, row.top()), vec2(96.0, 31.0));
        let rail = Rect::from_min_max(egui::pos2(row.left() + 1.0, row.top()), egui::pos2(boxed_rect.left() - 11.0, row.bottom()));
        let mut v = input.value.parse::<f64>().unwrap_or(default);
        let moved = slider(ui, rail, &mut v, min, max, key);
        let typed = number(ui, boxed_rect, &mut v, key);
        if moved || typed { input.value = v.to_string(); changed = true; }
    });
    ui.add_space(8.0);
    changed
}

/// The effect menu under "+ Add Animation": a search field and the effects, each with a square that
/// plays the effect while its row is hovered (orig/06-animations/06-10, 26).
fn effect_menu(ui: &mut Ui, id: egui::Id) -> Option<Effect> {
    let query_id = id.with("query");
    let mut query: String = ui.data(|d| d.get_temp(query_id)).unwrap_or_default();
    let mut picked = None;
    egui::Frame::new().stroke(egui::Stroke::new(1.0, CARD_BORDER)).corner_radius(10).inner_margin(egui::Margin::same(4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        let (field, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
        ui.painter().rect_stroke(field, 6, egui::Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
        lucide(ui, egui::pos2(field.left() + 16.0, field.center().y), '\u{e151}', 13.0, MUTED);
        let edit = Rect::from_min_max(egui::pos2(field.left() + 28.0, field.top() + 1.0), egui::pos2(field.right() - 28.0, field.bottom() - 1.0));
        let response = ui.put(edit, egui::TextEdit::singleline(&mut query).hint_text("Search for animation effect...").frame(false).vertical_align(egui::Align::Center));
        if ui.data(|d| d.get_temp::<bool>(id.with("focus"))).unwrap_or(true) { response.request_focus(); ui.data_mut(|d| d.insert_temp(id.with("focus"), false)); }
        if !query.is_empty() {
            let x = Rect::from_center_size(egui::pos2(field.right() - 16.0, field.center().y), vec2(16.0, 16.0));
            lucide(ui, x.center(), crate::studio::LUCIDE_X, 13.0, MUTED);
            if ui.interact(x, id.with("clear"), Sense::click()).clicked() { query.clear(); }
        }
        ui.add_space(8.0);
        for effect in search(&query) {
            let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
            if hit.hovered() { ui.painter().rect_filled(row.shrink2(vec2(0.0, 1.0)), 6, Color32::from_rgb(0x26, 0x29, 0x30)); }
            lucide(ui, egui::pos2(row.left() + 14.0, row.center().y), effect_icon(effect), 13.0, MUTED);
            ui.painter().text(egui::pos2(row.left() + 30.0, row.center().y), Align2::LEFT_CENTER, effect_name(effect), FontId::proportional(13.0), TEXT);
            preview_square(ui, egui::pos2(row.right() - 17.0, row.center().y), effect, hit.hovered());
            if hit.clicked() { picked = Some(effect); }
        }
        ui.add_space(8.0);
    });
    if picked.is_some() { query.clear(); }
    ui.data_mut(|d| d.insert_temp(query_id, query));
    picked
}

/// The menu row's square: grey, and purple playing its effect while the row is hovered.
fn preview_square(ui: &Ui, center: egui::Pos2, effect: Effect, playing: bool) {
    let p = ui.painter();
    if !playing { p.rect_filled(Rect::from_center_size(center, vec2(10.0, 10.0)), 2, Color32::from_rgb(0x3A, 0x3D, 0x44)); return; }
    ui.ctx().request_repaint();
    let t = (ui.input(|i| i.time) % 1.2 / 1.2) as f32;
    let mut rect = Rect::from_center_size(center, vec2(10.0, 10.0));
    let mut color = ACCENT;
    let mut angle = 0.0;
    match effect {
        Effect::Fade => color = ACCENT.gamma_multiply(t),
        Effect::Slide => rect = rect.translate(vec2((t - 0.5) * 8.0, 0.0)),
        Effect::Scale => rect = Rect::from_center_size(center, vec2(4.0 + 10.0 * t, 4.0 + 10.0 * t)),
        Effect::Rotate | Effect::Tilt | Effect::Flip => angle = t * std::f32::consts::TAU,
        Effect::Shake => rect = rect.translate(vec2((t * 40.0).sin() * 2.0, 0.0)),
        Effect::Blur | Effect::Saturate => color = crate::render::lerp_color(Color32::from_rgb(0x3A, 0x3D, 0x44), ACCENT, t),
        Effect::Shimmer | Effect::Tint => color = crate::render::lerp_color(ACCENT, Color32::WHITE, (t * std::f32::consts::PI).sin() * 0.6),
    }
    if angle == 0.0 { p.rect_filled(rect, 2, color); return; }
    let (s, c) = angle.sin_cos();
    let pts = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)].map(|(x, y): (f32, f32)| center + vec2(x * c - y * s, x * s + y * c));
    p.add(egui::Shape::convex_polygon(pts.to_vec(), color, egui::Stroke::NONE));
}

/// The widget's Animations tab.
pub fn panel(canvas: &mut CanvasView, preview: &mut PreviewState, editor: &mut Editor, ui: &mut Ui) {
    let choices = crate::editor::property::inspector::scoped_choices(editor);
    let node_id = editor.selected.unwrap_or(0);
    let Some(mut node_part) = editor.selected_node_mut() else { return };
    let node = &mut *node_part;
    let tab_id = egui::Id::new(("animation_trigger", node_id));
    let tab = ui.ctx().data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0).min(1);
    // The triggers 3 under the tabs, the rest 13 under them (03-column/92).
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(3.0);
    let tab = crate::editor::property::column_tabs::trigger_bar(ui, tab_id.with("bar"), ["On Page Load", "On Action Trigger"], tab);
    ui.ctx().data_mut(|d| d.insert_temp(tab_id, tab));
    let trigger = if tab == 0 { AnimTrigger::OnPageLoad } else { AnimTrigger::OnActionTrigger };
    let clip_id = egui::Id::new("animation_clipboard");
    let mut clipboard: Clipboard = ui.data(|d| d.get_temp(clip_id)).unwrap_or_default();
    let menu_id = egui::Id::new(("animation_menu", node_id, tab));
    let mut menu_open = ui.data(|d| d.get_temp::<bool>(menu_id)).unwrap_or(false);
    let mut request = None;
    let mut run_preview = false;
    let indices: Vec<usize> = node.animations.iter().enumerate().filter(|(_, a)| a.trigger == trigger).map(|(i, _)| i).collect();
    ui.add_space(12.0);
    if indices.is_empty() {
        // The empty trigger: the paste buttons after a copy, "+ Add Animation", then the effect menu
        // or the empty card (orig/06-animations/03, 278, 298).
        paste_buttons(ui, &clipboard, false, &mut request, node_id);
        if crate::editor::property::column_tabs::accent_button(ui, menu_id.with("add"), '\u{e13d}', "Add Animation", menu_open).clicked() { menu_open = !menu_open; ui.data_mut(|d| d.insert_temp(menu_id.with("focus"), true)); }
        ui.add_space(12.0);
        if menu_open {
            if let Some(effect) = effect_menu(ui, menu_id) { request = Some(Request::Add(effect)); }
        } else {
            crate::editor::property::column_tabs::no_animations(ui);
        }
    } else {
        // Preview and Preview All side by side (orig/06-animations/12).
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let half = (row.width() - 9.0) / 2.0;
        let left = Rect::from_min_size(row.min, vec2(half, 32.0));
        let right = Rect::from_min_size(egui::pos2(row.right() - half, row.top()), vec2(half, 32.0));
        if outline_button(ui, left, '\u{e13c}', "Preview", "preview").clicked() { run_preview = true; }
        if outline_button(ui, right, '\u{e2e2}', "Preview All", "preview-all").clicked() { run_preview = true; }
        ui.add_space(9.0);
        let options = &mut node.inspector.animation_options[tab];
        if trigger == AnimTrigger::OnActionTrigger {
            option_row(ui, "Apply Initial State", "Applies the initial states of the animation effects before it is triggered.\n\nIt's recommended to keep this enabled to prevent the widget from jumping to the initial state as it is triggered.", &mut options.apply_initial);
        } else {
            option_row(ui, "Loop Animation", "Repeats the animation from the start.", &mut options.looping);
            option_row(ui, "Reverse Animation", "Reverses the animation once it completes playing.\n\nIf you have \"loop\" enabled, it will reverse the animation before looping, creating a boomerang like effect.", &mut options.reverse);
        }
        option_row(ui, "Hide Before Animating", "Typically used when a delay is set.\n\nThe widget will not be visible until the animation begins.\n\nIt takes the minimum delay among all the animations, if any of the animations start,the widget would become visible.", &mut options.hide_before);
        option_row(ui, "Apply same duration & delay", "Allows you to apply all the animation effects at the same time.\n\nWhen this toggle is disabled, adding new animations should make them staggered by default, i.e., the delay of the newly added animation is calculated based on the duration and delay of all the previous animations", &mut options.apply_same);
        let apply_same = options.apply_same;
        ui.add_space(17.0);
        // With the same duration and delay, both sit above the cards and the cards lose theirs
        // (orig/06-animations/259).
        if apply_same {
            let owner = egui::Id::new(("anim-shared", node_id, tab)).value();
            let first = &node.animations[indices[0]];
            let mut duration = first.settings.values.get("duration").cloned().unwrap_or_else(|| Input::literal(VarType::Double, boxed(first.duration_ms as f64)));
            let mut delay = first.settings.values.get("delay").cloned().unwrap_or_else(|| Input::literal(VarType::Double, boxed(first.delay_ms as f64)));
            value_line(ui, "Duration (ms)", None, "duration", &mut duration, 600.0, 0.0, 2000.0, owner, &choices);
            value_line(ui, "Delay ( ms )", None, "delay", &mut delay, 0.0, 0.0, 2000.0, owner, &choices);
            for &i in &indices {
                let a = &mut node.animations[i];
                a.settings.values.insert("duration".into(), duration.clone());
                a.settings.values.insert("delay".into(), delay.clone());
                if duration.variable.is_none() { a.duration_ms = duration.value.parse::<f64>().unwrap_or(600.0).clamp(1.0, 600000.0) as u32; }
                if delay.variable.is_none() { a.delay_ms = delay.value.parse::<f64>().unwrap_or(0.0).clamp(0.0, 600000.0) as u32; }
            }
            ui.add_space(6.0);
        }
        let several = indices.len() > 1;
        for (position, &i) in indices.iter().enumerate() {
            let owner = egui::Id::new(("anim", node_id, i)).value();
            let folded_id = egui::Id::new(("anim-folded", node_id, tab, position));
            let mut folded = ui.data(|d| d.get_temp::<bool>(folded_id)).unwrap_or(false);
            card(ui, &mut node.animations[i], &mut folded, apply_same, several, i, owner, &choices, &mut request);
            ui.data_mut(|d| d.insert_temp(folded_id, folded));
            ui.add_space(13.0);
        }
        paste_buttons(ui, &clipboard, true, &mut request, node_id);
        if crate::editor::property::accent_wide(ui, Some(('\u{e13d}', LUCIDE)), "Add Animation").clicked() { menu_open = !menu_open; ui.data_mut(|d| d.insert_temp(menu_id.with("focus"), true)); }
        if menu_open {
            ui.add_space(13.0);
            if let Some(effect) = effect_menu(ui, menu_id) { request = Some(Request::Add(effect)); }
        }
    }
    let mut toast = None;
    match request {
        Some(Request::Add(effect)) => {
            let options = &node.inspector.animation_options[tab];
            let earlier: Vec<&Animation> = node.animations.iter().filter(|a| a.trigger == trigger).collect();
            let mut a = added(effect, trigger, &earlier, !options.apply_same);
            // With the same duration and delay, the new effect takes the shared ones.
            if options.apply_same {
                if let Some(first) = earlier.first() {
                    a.duration_ms = first.duration_ms; a.delay_ms = first.delay_ms;
                    for key in ["duration", "delay"] { if let Some(v) = first.settings.values.get(key) { a.settings.values.insert(key.into(), v.clone()); } }
                }
            }
            node.animations.push(a);
            menu_open = false;
        }
        Some(Request::CopyOne(i)) => { clipboard.one = Some(node.animations[i].clone()); toast = Some("Copied animation!"); }
        Some(Request::CopyAll) => { clipboard.all = Some(indices.iter().map(|&i| node.animations[i].clone()).collect()); toast = Some("Copied all animations!"); }
        Some(Request::Delete(i)) => { node.animations.remove(i); }
        Some(Request::DeleteAll) => node.animations.retain(|a| a.trigger != trigger),
        Some(Request::PasteOne) => if let Some(mut a) = clipboard.one.clone() { a.trigger = trigger; node.animations.push(a); },
        Some(Request::PasteAll { replace }) => if let Some(all) = clipboard.all.clone() {
            if replace { node.animations.retain(|a| a.trigger != trigger); }
            // Pasted all at once, the cards arrive folded (orig/06-animations/314, orig/11-add-existing/06).
            let start = node.animations.iter().filter(|a| a.trigger == trigger).count();
            let count = all.len();
            for position in 0..start + count {
                let folded = position >= start;
                let id = egui::Id::new(("anim-folded", node_id, tab, position));
                ui.data_mut(|d| if folded { d.insert_temp(id, true) } else if replace { d.remove::<bool>(id) });
            }
            node.animations.extend(all.into_iter().map(|mut a| { a.trigger = trigger; a }));
        },
        None => {}
    }
    ui.data_mut(|d| { d.insert_temp(clip_id, clipboard); d.insert_temp(menu_id, menu_open); });
    drop(node_part);
    if let Some(text) = toast { editor.toast(text); }
    if run_preview {
        preview.start(editor, canvas.dark);
        if tab == 1 { if let Some(p) = preview.running.as_mut() { p.rt.animation_starts.insert(node_id, editor.time); } }
    }
}

/// "Paste Animation" and "Paste All Animations" (a fold with Add to Existing | Replace All once the
/// trigger has animations), shown only after a copy (orig/06-animations/278, 298, 311-312).
fn paste_buttons(ui: &mut Ui, clipboard: &Clipboard, existing: bool, request: &mut Option<Request>, node_id: u64) {
    if clipboard.one.is_some() {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        if outline_button(ui, rect, '\u{e3e8}', "Paste Animation", "paste-one").clicked() { *request = Some(Request::PasteOne); }
        ui.add_space(13.0);
    }
    let Some(all) = &clipboard.all else { return };
    if all.is_empty() { return; }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    if !existing {
        if outline_button(ui, rect, '\u{e3e8}', "Paste All Animations", "paste-all").clicked() { *request = Some(Request::PasteAll { replace: false }); }
    } else {
        let open_id = egui::Id::new(("anim-paste-all", node_id));
        let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        let response = ui.interact(rect, open_id.with("hit"), Sense::click());
        if open || response.hovered() { ui.painter().rect_filled(rect, 6, Color32::from_rgb(0x22, 0x25, 0x2B)); }
        ui.painter().rect_stroke(rect, 6, egui::Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
        lucide(ui, egui::pos2(rect.left() + 18.0, rect.center().y), '\u{e3e8}', 14.0, TEXT);
        ui.painter().text(egui::pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, "Paste All Animations", FontId::proportional(13.0), TEXT);
        lucide(ui, egui::pos2(rect.right() - 22.0, rect.center().y), if open { '\u{e070}' } else { crate::studio::LUCIDE_CHEVRON_DOWN }, 14.0, TEXT);
        if response.clicked() { open = !open; }
        if open {
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
            let half = row.width() / 2.0;
            for (k, label) in ["Add to Existing", "Replace All"].iter().enumerate() {
                let r = Rect::from_min_size(egui::pos2(row.left() + half * k as f32, row.top()), vec2(half, row.height()));
                let hit = ui.interact(r, open_id.with(k), Sense::click());
                ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, FontId::proportional(13.0), if hit.hovered() { Color32::WHITE } else { TEXT });
                if hit.clicked() { *request = Some(Request::PasteAll { replace: k == 1 }); open = false; }
            }
        }
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    ui.add_space(13.0);
}

/// One effect's card: its header (icon, name, ⓘ, ⋮, fold chevron), then its values or, folded, the
/// summary (orig/06-animations/12, 13, 21, 326-328).
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, a: &mut Animation, folded: &mut bool, apply_same: bool, several: bool, index: usize, owner: u64, choices: &[Choice],
    request: &mut Option<Request>) {
    ui.push_id(("anim-card", owner), |ui| {
        egui::Frame::new().stroke(egui::Stroke::new(1.0, CARD_BORDER)).corner_radius(10).inner_margin(egui::Margin { left: 12, right: 12, top: 0, bottom: 3 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
            lucide(ui, egui::pos2(head.left() + 6.0, head.center().y), effect_icon(a.effect), 13.0, TEXT);
            let name = ui.painter().text(egui::pos2(head.left() + 22.0, head.center().y), Align2::LEFT_CENTER, effect_name(a.effect), FontId::new(13.5, crate::render::bold_family()), TEXT);
            info(ui, egui::pos2(name.right() + 5.0, head.center().y), effect_info(a.effect), "effect");
            // The fold chevron and the ⋮ menu at the right.
            let chevron = Rect::from_center_size(egui::pos2(head.right() - 4.0, head.center().y), vec2(20.0, 20.0));
            lucide(ui, chevron.center(), if *folded { crate::studio::LUCIDE_CHEVRON_RIGHT } else { crate::studio::LUCIDE_CHEVRON_DOWN }, 14.0, TEXT);
            if ui.interact(chevron, ui.id().with("fold"), Sense::click()).clicked() { *folded = !*folded; }
            let kebab = Rect::from_center_size(egui::pos2(head.right() - 35.0, head.center().y), vec2(20.0, 20.0));
            lucide(ui, kebab.center(), '\u{e0b7}', 14.0, TEXT);
            let menu = ui.interact(kebab, ui.id().with("kebab"), Sense::click());
            if audit_open(ui, &format!("kebab:{index}")) { egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&menu)); }
            // Opened as a click opens it: the search field takes the focus (orig 18-duration-variable).
            if audit_open(ui, &format!("variable:{index}")) {
                egui::Popup::open_id(ui.ctx(), crate::core::bindings::button_id(owner, "duration").with("popup"));
                ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("variable_search_autofocus"), true));
            }
            egui::Popup::menu(&menu).width(200.0).show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let item = |ui: &mut Ui, glyph: char, label: &str, color: Color32| -> bool {
                    let (row, hit) = ui.allocate_exact_size(vec2(200.0, 33.0), Sense::click());
                    if hit.hovered() { ui.painter().rect_filled(row, 6, Color32::from_rgb(0x26, 0x29, 0x30)); }
                    lucide(ui, egui::pos2(row.left() + 16.0, row.center().y), glyph, 14.0, color);
                    ui.painter().text(egui::pos2(row.left() + 36.0, row.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), color);
                    hit.clicked()
                };
                if item(ui, crate::studio::LUCIDE_COPY, "Copy Animation", TEXT) { *request = Some(Request::CopyOne(index)); ui.close(); }
                if several && item(ui, crate::studio::LUCIDE_COPY, "Copy All Animations", TEXT) { *request = Some(Request::CopyAll); ui.close(); }
                if item(ui, crate::studio::LUCIDE_TRASH, "Delete Animation", RED) { *request = Some(Request::Delete(index)); ui.close(); }
                if several && item(ui, crate::studio::LUCIDE_TRASH, "Delete All Animations", RED) { *request = Some(Request::DeleteAll); ui.close(); }
            });
            if *folded { folded_body(ui, a); return; }
            ui.add_space(5.0);
            // Animation Curve: a field that turns into a search over the curves, the chosen one ticked.
            let (label, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
            let text = ui.painter().text(label.left_center(), Align2::LEFT_CENTER, "Animation Curve", FontId::proportional(12.5), MUTED);
            ui.interact(text, ui.id().with("curve-tip"), Sense::hover()).on_hover_text(CURVE_INFO);
            ui.add_space(3.0);
            if audit_open(ui, &format!("curve:{index}")) { ui.data_mut(|d| d.insert_temp(egui::Id::new("anim_audit_curve"), true)); }
            curve_field(ui, &mut a.settings.curve);
            ui.add_space(10.0);
            if !apply_same {
                for (key, label) in [("duration", "Duration (ms)"), ("delay", "Delay ( ms )")] {
                    let default = if key == "duration" { a.duration_ms } else { a.delay_ms } as f64;
                    let input = a.settings.values.entry(key.into()).or_insert_with(|| Input::literal(VarType::Double, boxed(default)));
                    if value_line(ui, label, None, key, input, default, 0.0, 2000.0, owner, choices) && input.variable.is_none() {
                        let v = input.value.parse::<f64>().unwrap_or(default);
                        if key == "duration" { a.duration_ms = v.clamp(1.0, 600000.0) as u32; } else { a.delay_ms = v.clamp(0.0, 600000.0) as u32; }
                    }
                }
            }
            for line in lines(a.effect) {
                match line {
                    Line::Heading(title) => {
                        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
                        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, FontId::proportional(13.0), TEXT);
                        ui.add_space(4.0);
                    }
                    Line::Value { key, label, info, default, min, max } => {
                        let input = a.settings.values.entry(key.into()).or_insert_with(|| Input::literal(VarType::Double, boxed(default)));
                        value_line(ui, label, info, key, input, default, min, max, owner, choices);
                    }
                    Line::Color => {
                        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
                        let t = ui.painter().text(head.left_center(), Align2::LEFT_CENTER, "Color", FontId::proportional(12.5), MUTED);
                        let mut bindings = crate::core::bindings::Bindings::new();
                        crate::core::bindings::variable_button_at(ui, Rect::from_min_size(egui::pos2(t.right() + 4.0, head.top()), vec2(20.0, 22.0)), "Color", owner, "color", VarType::Color, &mut bindings, choices);
                        ui.add_space(4.0);
                        let value = a.settings.values.entry("color".into()).or_insert_with(|| Input::literal(VarType::Color, default_color(a.effect)));
                        color_chip(ui, &mut value.value, owner);
                        ui.add_space(9.0);
                    }
                }
            }
        });
    });
}

/// A folded card: the curve (Shake adds its frequency, Tint its colour), a line, then the duration
/// and delay on the left and the effect's values on the right.
fn folded_body(ui: &mut Ui, a: &Animation) {
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let curve = ui.painter().text(line.left_center(), Align2::LEFT_CENTER, &a.settings.curve, FontId::proportional(12.0), MUTED);
    if a.effect == Effect::Shake {
        ui.painter().text(egui::pos2(curve.right() + 10.0, line.center().y), Align2::LEFT_CENTER, format!("{} hz", short(value_of(a, "hz", 10.0))), FontId::proportional(12.0), TEXT);
    }
    if a.effect == Effect::Tint { swatch(ui, egui::pos2(curve.right() + 13.0, line.center().y), color_of(a)); }
    ui.add_space(9.0);
    let (sep, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline((sep.left() - 12.0)..=(sep.right() + 12.0), sep.center().y, egui::Stroke::new(1.0, CARD_BORDER));
    ui.add_space(4.0);
    let ms = |v: f64| if v == 0.0 { "0 ms".to_string() } else { format!("{} ms", boxed(v)) };
    let right = summary(a);
    for (k, (glyph, left)) in [('\u{e087}', ms(value_of(a, "duration", 0.0))), ('\u{e296}', ms(value_of(a, "delay", 0.0)))].into_iter().enumerate() {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::hover());
        lucide(ui, egui::pos2(row.left() + 6.0, row.center().y), glyph, 13.0, TEXT);
        ui.painter().text(egui::pos2(row.left() + 24.0, row.center().y), Align2::LEFT_CENTER, left, FontId::proportional(12.0), TEXT);
        let (label, value) = &right[k];
        let l = ui.painter().text(egui::pos2(row.left() + 122.0, row.center().y), Align2::LEFT_CENTER, *label, FontId::proportional(12.5), MUTED);
        if a.effect == Effect::Shimmer && k == 0 { swatch(ui, egui::pos2(l.right() + 12.0, row.center().y - 2.0), color_of(a)); }
        else { ui.painter().text(egui::pos2(l.right() + 6.0, row.center().y), Align2::LEFT_CENTER, value, FontId::proportional(12.0), TEXT); }
    }
}

/// The colour of Tint and Shimmer: a 148-wide box with its swatch and name ("Black", "#80ffffff");
/// clicked, a colour picker (orig/06-animations/93, 96).
fn color_chip(ui: &mut Ui, hex: &mut String, owner: u64) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
    let rect = Rect::from_min_size(row.min, vec2(148.0, 31.0));
    let hit = ui.interact(rect, ui.id().with(("anim-color", owner)), Sense::click());
    ui.painter().rect_stroke(rect, 6, egui::Stroke::new(1.0, FIELD_BORDER), egui::StrokeKind::Inside);
    let color = crate::setting::visual::hex_color(hex, Color32::WHITE);
    swatch(ui, egui::pos2(rect.left() + 16.0, rect.center().y), color);
    let name = if hex.eq_ignore_ascii_case("#FF000000") { "Black".to_string() } else if hex.eq_ignore_ascii_case("#FFFFFFFF") { "White".to_string() } else { hex.to_lowercase() };
    ui.painter().text(egui::pos2(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, name, FontId::proportional(13.0), TEXT);
    egui::Popup::menu(&hit).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let mut c = color;
        if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) {
            let [r, g, b, a] = c.to_srgba_unmultiplied();
            *hex = format!("#{a:02X}{r:02X}{g:02X}{b:02X}");
        }
    });
}

fn swatch(ui: &Ui, center: egui::Pos2, color: Color32) {
    let r = Rect::from_center_size(center, vec2(12.0, 12.0));
    ui.painter().rect(r, 2, color, egui::Stroke::new(1.0, Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
}

/// The curve field: the curve and a chevron; open, a search field with × over the seven curves, the
/// chosen one ticked (orig/06-animations/16).
fn curve_field(ui: &mut Ui, curve: &mut String) {
    let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
    let id = ui.id().with("curve-menu");
    if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("anim_audit_curve"))).unwrap_or(false) { egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&hit)); }
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&hit));
    ui.painter().rect_filled(row, 6, Color32::from_rgb(0x11, 0x14, 0x15));
    ui.painter().rect_stroke(row, 6, egui::Stroke::new(1.0, if open { ACCENT } else { FIELD_BORDER }), egui::StrokeKind::Inside);
    if open {
        let mut query: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| curve.clone());
        let edit = Rect::from_min_max(row.min + vec2(9.0, 1.0), row.max - vec2(30.0, 1.0));
        let response = ui.put(edit, egui::TextEdit::singleline(&mut query).frame(false).vertical_align(egui::Align::Center));
        if !response.has_focus() && ui.data(|d| d.get_temp::<bool>(id.with("focus"))).unwrap_or(true) { response.request_focus(); ui.data_mut(|d| d.insert_temp(id.with("focus"), false)); }
        let x = Rect::from_center_size(egui::pos2(row.right() - 15.0, row.center().y), vec2(16.0, 16.0));
        lucide(ui, x.center(), crate::studio::LUCIDE_X, 13.0, MUTED);
        if ui.interact(x, id.with("clear"), Sense::click()).clicked() { query.clear(); }
        ui.data_mut(|d| d.insert_temp(id, query));
    } else {
        ui.painter().text(row.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, curve.as_str(), FontId::proportional(13.0), TEXT);
        lucide(ui, egui::pos2(row.right() - 15.0, row.center().y), crate::studio::LUCIDE_CHEVRON_DOWN, 14.0, MUTED);
        ui.data_mut(|d| { d.remove::<String>(id); d.insert_temp(id.with("focus"), true); });
    }
    let query: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let frame = egui::Frame::new().fill(Color32::from_rgb(0x1A, 0x1D, 0x22)).stroke(egui::Stroke::new(1.0, CARD_BORDER)).corner_radius(8).inner_margin(egui::Margin::same(4));
    egui::Popup::menu(&hit).width(row.width()).gap(4.0).frame(frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let filter = if query == *curve { String::new() } else { query.to_lowercase() };
        for name in crate::editor::property::inspector::ANIMATION_CURVES.iter().filter(|c| filter.is_empty() || c.to_lowercase().contains(&filter)) {
            let (r, h) = ui.allocate_exact_size(vec2(row.width() - 8.0, 30.0), Sense::click());
            if h.hovered() { ui.painter().rect_filled(r, 6, Color32::from_rgb(0x26, 0x29, 0x30)); }
            ui.painter().text(egui::pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, *name, FontId::proportional(13.0), TEXT);
            if *name == curve.as_str() { ui.painter().text(egui::pos2(r.right() - 16.0, r.center().y), Align2::CENTER_CENTER, "✓", FontId::proportional(13.0), TEXT); }
            if h.clicked() { *curve = (*name).to_string(); ui.close(); }
        }
    });
}

/// An audit state asked for this popup to be open (once: it stays open by itself).
fn audit_open(ui: &Ui, what: &str) -> bool {
    let id = egui::Id::new("anim_audit_open");
    let hit = ui.data(|d| d.get_temp::<String>(id)).is_some_and(|s| s == what);
    if hit { ui.data_mut(|d| d.remove::<String>(id)); }
    hit
}

/// Audit states (R-anim-*): which trigger, the effect menu (and its search), the folded cards, what
/// was copied, the Paste All fold and a popup to open ("kebab:0", "curve:0", "variable:0").
#[allow(clippy::too_many_arguments)]
pub fn audit(ctx: &egui::Context, node_id: u64, tab: usize, menu: bool, query: &str, folded: &[usize], one: Option<Animation>, all: Option<Vec<Animation>>,
    paste_all_open: bool, open: Option<&str>) {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new(("animation_trigger", node_id)), tab);
        let menu_id = egui::Id::new(("animation_menu", node_id, tab));
        d.insert_temp(menu_id, menu);
        d.insert_temp(menu_id.with("query"), query.to_string());
        d.insert_temp(menu_id.with("focus"), false);
        for position in folded { d.insert_temp(egui::Id::new(("anim-folded", node_id, tab, *position)), true); }
        d.insert_temp(egui::Id::new("animation_clipboard"), Clipboard { one, all });
        d.insert_temp(egui::Id::new(("anim-paste-all", node_id)), paste_all_open);
        if let Some(what) = open { d.insert_temp(egui::Id::new("anim_audit_open"), what.to_string()); }
    });
}
