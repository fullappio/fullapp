use super::{
    inspector,
    theme::{self, glyph},
    CanvasDrag, Command, Studio,
};
use crate::screen::model::*;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, Ui, UiBuilder, Vec2};
use fullapp_i18n::t;
use fullapp_module::{ModuleId, Request, Shell};
use fullapp_theme::{color, Role};
use fullapp_ui as kit;
use fullapp_ui::chrome as kit_chrome;

const TABS: [(&str, char); 5] = [
    ("Background", glyph::PALETTE),
    ("Device", glyph::SMARTPHONE),
    ("Text", glyph::TYPE),
    ("Elements", glyph::LAYOUT_GRID),
    ("Popouts", glyph::ZOOM_IN),
];
const ACTIONS_HEIGHT: f32 = 98.;

fn tab_label(tab: &str) -> String {
    match tab {
        "Background" => t!("screen-tab-background"),
        "Device" => t!("screen-tab-device"),
        "Text" => t!("screen-tab-text"),
        "Elements" => t!("screen-tab-elements"),
        "Popouts" => t!("screen-tab-popouts"),
        other => other.to_string(),
    }
}

impl Studio {
    pub(super) fn tools(&mut self, ui: &mut Ui, shell: &mut Shell, commands: &mut Vec<Command>) {
        let (rect, flag) = ui.allocate_exact_size(Vec2::splat(28.), Sense::click());
        if flag.hovered() {
            ui.painter().rect_filled(
                rect,
                kit_chrome::CONTROL_RADIUS,
                color(ui, Role::SurfaceRaised),
            );
        }
        draw_flag(ui, rect.shrink(6.), &self.project().current_language);
        flag.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &t!("screen-language"))
        });
        let flag = flag.on_hover_text(&t!("screen-language"));
        egui::Popup::menu(&flag)
            .style(theme::popup_style(ui))
            .show(|ui| {
                let mut lang = self.project().current_language.clone();
                for l in self.project().project_languages.clone() {
                    if ui
                        .selectable_value(
                            &mut lang,
                            l.clone(),
                            format!(
                                "{}  {}",
                                l.to_uppercase(),
                                LANGUAGES
                                    .iter()
                                    .find(|v| v.0 == l)
                                    .map_or(l.as_str(), |v| v.1)
                            ),
                        )
                        .clicked()
                    {
                        ui.close()
                    }
                }
                if lang != self.project().current_language {
                    self.document.project.current_language = lang;
                    self.changed(false)
                }
                ui.separator();
                if ui.button(&t!("screen-edit-languages")).clicked() {
                    self.languages_open = true;
                    ui.close()
                }
                if ui.button(&t!("screen-translate-all")).clicked() {
                    self.ai_confirm = Some(false);
                    ui.close()
                }
            });
        let tool = |ui: &mut Ui, glyph: char, tip: &str| {
            kit::icon_button(ui, glyph, theme::lucide(17.), tip).clicked()
        };
        if tool(
            ui,
            glyph::SPARKLES,
            &t!("screen-magical-titles-ai-generated-headlines"),
        ) {
            self.ai_confirm = Some(true)
        }
        if tool(ui, glyph::INFO, &t!("screen-about")) {
            self.about_open = true
        }
        if tool(ui, glyph::SETTINGS, &t!("screen-settings")) {
            shell.request(Request::Preferences(ModuleId::Screen));
        }
        for (glyph, title, command) in [
            (
                glyph::FOLDER_OPEN,
                &t!("screen-import-appscreen-backup"),
                Command::ImportBackup,
            ),
            (
                glyph::DOWNLOAD,
                &t!("screen-export-appscreen-backup"),
                Command::ExportBackup,
            ),
        ] {
            if tool(ui, glyph, title) {
                commands.push(command);
            }
        }
    }

    pub(super) fn left(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) {
        let p = fullapp_theme::of(ui.visuals().dark_mode);
        egui::SidePanel::left("fullapp-screens-list")
            .exact_width(320.)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(p.get(Role::BgWindow)))
            .show_inside(ui, |ui| {
                let area = kit::card(ui);
                ui.set_clip_rect(ui.clip_rect().intersect(area));
                let inner = area.shrink(10.);
                let actions_top = area.bottom() - ACTIONS_HEIGHT;
                let mut top = ui.new_child(UiBuilder::new().id_salt("project-controls").max_rect(
                    Rect::from_min_max(inner.min, Pos2::new(inner.right(), actions_top - 6.)),
                ));
                top.set_clip_rect(area);
                kit::heading(&mut top, &t!("screen-screenshots"));
                top.add_space(2.);
                egui::ScrollArea::vertical()
                    .id_salt("screenshot-list")
                    .auto_shrink([false, false])
                    .show(&mut top, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        if self.transfer_target.is_some() {
                            egui::Frame::NONE
                                .fill(p.get(Role::Accent).gamma_multiply(0.2))
                                .stroke(Stroke::new(1., p.get(Role::Accent)))
                                .corner_radius(kit::FIELD_RADIUS)
                                .inner_margin(8)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.spacing_mut().item_spacing.y = 6.;
                                    ui.label(
                                        egui::RichText::new(&t!(
                                            "screen-select-a-screenshot-to-copy-style"
                                        ))
                                        .size(kit::LABEL_SIZE)
                                        .color(color(ui, Role::AccentHover)),
                                    );
                                    if ui.button(&t!("cancel")).clicked() {
                                        self.transfer_target = None;
                                    }
                                });
                            ui.add_space(6.);
                        }
                        let project = &self.document.project;
                        for (i, s) in project.screenshots.iter().enumerate() {
                            ui.push_id(&s.id, |ui| {
                                let selected = i == project.selected_index;
                                let (row, response) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 54.),
                                    Sense::click_and_drag(),
                                );
                                let dropping = response.dnd_hover_payload::<usize>().is_some();
                                if selected || dropping || response.hovered() {
                                    ui.painter().rect_filled(
                                        row,
                                        kit_chrome::CONTROL_RADIUS,
                                        color(
                                            ui,
                                            if selected {
                                                Role::Selection
                                            } else {
                                                Role::SurfaceRaised
                                            },
                                        ),
                                    );
                                }
                                if dropping {
                                    ui.painter().rect_stroke(
                                        row,
                                        kit_chrome::CONTROL_RADIUS,
                                        Stroke::new(1., p.get(Role::Accent)),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                if response.clicked() {
                                    if let Some(target) = self.transfer_target {
                                        if i != target {
                                            commands.push(Command::TransferStyle(i, target));
                                        }
                                    } else {
                                        commands.push(Command::Select(i));
                                    }
                                }
                                if response.drag_started() && self.transfer_target.is_none() {
                                    response.dnd_set_drag_payload(i)
                                }
                                if let Some(from) = response.dnd_release_payload::<usize>() {
                                    if *from != i {
                                        commands.push(Command::MoveScreenshot(*from, i))
                                    }
                                }
                                let rect = row.shrink2(Vec2::new(8., 6.));
                                ui.painter().text(
                                    rect.left_center() + Vec2::new(6., 0.),
                                    Align2::CENTER_CENTER,
                                    glyph::GRIP_VERTICAL.to_string(),
                                    theme::lucide(14.),
                                    p.get(Role::TextMuted).gamma_multiply(0.6),
                                );
                                let thumb = Rect::from_min_size(
                                    rect.min + Vec2::new(22., 0.),
                                    Vec2::new(24., 42.),
                                );
                                if let Some(t) = self.textures.get(&format!("thumb:{}", s.id)) {
                                    ui.painter().image(
                                        t.id(),
                                        thumb,
                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                        Color32::WHITE,
                                    );
                                } else {
                                    ui.painter().rect(
                                        thumb,
                                        3.,
                                        p.get(Role::BgWindow),
                                        Stroke::new(1., p.get(Role::Line)),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        thumb.center(),
                                        Align2::CENTER_CENTER,
                                        glyph::SQUARE_PLUS.to_string(),
                                        theme::lucide(12.),
                                        p.get(Role::TextMuted),
                                    );
                                }
                                let text = Rect::from_min_max(
                                    rect.min + Vec2::new(56., 0.),
                                    rect.max - Vec2::new(28., 0.),
                                );
                                let clip = ui.painter().with_clip_rect(text);
                                clip.text(
                                    text.min + Vec2::new(0., 5.),
                                    Align2::LEFT_TOP,
                                    &s.name,
                                    theme::sans(kit::BODY_SIZE),
                                    p.get(Role::Text),
                                );
                                clip.text(
                                    text.min + Vec2::new(0., 24.),
                                    Align2::LEFT_TOP,
                                    &s.device_type,
                                    theme::sans(kit::SMALL_SIZE),
                                    p.get(Role::TextMuted),
                                );
                                if project.project_languages.len() > 1 {
                                    let mut x = text.min.x
                                        + ui.painter()
                                            .layout_no_wrap(
                                                s.device_type.clone(),
                                                theme::sans(kit::SMALL_SIZE),
                                                p.get(Role::TextMuted),
                                            )
                                            .size()
                                            .x
                                        + 6.;
                                    for lang in s.localized_images.keys() {
                                        draw_flag(
                                            ui,
                                            Rect::from_center_size(
                                                Pos2::new(x + 8., text.min.y + 30.),
                                                Vec2::new(16., 12.),
                                            ),
                                            lang,
                                        );
                                        x += 18.;
                                    }
                                    if project
                                        .project_languages
                                        .iter()
                                        .all(|l| s.localized_images.contains_key(l))
                                    {
                                        theme::text(
                                            ui,
                                            Pos2::new(x, text.min.y + 30.),
                                            Align2::LEFT_CENTER,
                                            "✓",
                                            kit::LABEL_SIZE,
                                            color(ui, Role::ScreenDone),
                                        );
                                    }
                                }
                                let menu_rect = Rect::from_center_size(
                                    rect.right_center() - Vec2::new(10., 0.),
                                    Vec2::splat(24.),
                                );
                                let menu = ui.interact(
                                    menu_rect,
                                    response.id.with("menu"),
                                    Sense::click(),
                                );
                                if menu.hovered() {
                                    ui.painter().rect_filled(
                                        menu_rect,
                                        kit_chrome::CONTROL_RADIUS,
                                        color(ui, Role::Hover),
                                    );
                                }
                                ui.painter().text(
                                    menu_rect.center(),
                                    Align2::CENTER_CENTER,
                                    glyph::ELLIPSIS_VERTICAL.to_string(),
                                    theme::lucide(15.),
                                    if menu.hovered() {
                                        p.get(Role::Text)
                                    } else {
                                        p.get(Role::TextMuted)
                                    },
                                );
                                menu.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        true,
                                        &t!("screen-screenshot-options"),
                                    )
                                });
                                egui::Popup::menu(&menu)
                                    .style(theme::popup_style(ui))
                                    .show(|ui| {
                                        for (action, label, key) in [
                                            (
                                                0,
                                                &t!("screen-manage-translations"),
                                                "menu-screenshot-translations",
                                            ),
                                            (
                                                1,
                                                &t!("screen-replace-screenshot"),
                                                "menu-screenshot-replace",
                                            ),
                                            (
                                                2,
                                                &t!("screen-copy-style-from"),
                                                "menu-screenshot-transfer",
                                            ),
                                            (
                                                3,
                                                &t!("screen-apply-style-to-all"),
                                                "menu-screenshot-apply-all",
                                            ),
                                            (4, &t!("duplicate"), "menu-screenshot-duplicate"),
                                            (5, &t!("remove"), "menu-screenshot-delete"),
                                        ] {
                                            if theme::menu_item(ui, label, key).clicked() {
                                                match action {
                                                    0 => {
                                                        commands.push(Command::Select(i));
                                                        self.translations_open = true;
                                                    }
                                                    1 => {
                                                        commands.push(Command::Select(i));
                                                        commands.push(Command::Replace(
                                                            project.current_language.clone(),
                                                        ));
                                                    }
                                                    2 => self.transfer_target = Some(i),
                                                    3 => {
                                                        commands.push(Command::Select(i));
                                                        self.apply_style_open = true;
                                                    }
                                                    4 => commands
                                                        .push(Command::DuplicateScreenshot(i)),
                                                    _ => {
                                                        commands.push(Command::DeleteScreenshot(i))
                                                    }
                                                }
                                                ui.close();
                                            }
                                        }
                                    });
                            });
                        }
                    });
                ui.painter().hline(
                    area.x_range(),
                    actions_top,
                    Stroke::new(1., p.get(Role::Line)),
                );
                let mut actions =
                    ui.new_child(UiBuilder::new().id_salt("add-and-export").max_rect(
                        Rect::from_min_max(Pos2::new(inner.left(), actions_top + 12.), inner.max),
                    ));
                actions.spacing_mut().item_spacing = Vec2::splat(8.);
                let lucide = kit::lucide_family;
                actions.horizontal(|ui| {
                    let half = (ui.available_width() - 8.) / 2.;
                    let add = ui
                        .allocate_ui(Vec2::new(half, 34.), |ui| {
                            kit::outline_button(
                                ui,
                                Some((glyph::IMAGE_PLUS, lucide())),
                                &t!("screen-add-screenshots"),
                            )
                        })
                        .inner;
                    if add.clicked() {
                        commands.push(Command::Import)
                    }
                    let blank = ui
                        .allocate_ui(Vec2::new(half, 34.), |ui| {
                            kit::outline_button(
                                ui,
                                Some((glyph::SQUARE_PLUS, lucide())),
                                &t!("screen-blank-screen"),
                            )
                        })
                        .inner;
                    if blank.clicked() {
                        commands.push(Command::Blank)
                    }
                });
                let enabled = !self.project().screenshots.is_empty();
                actions.horizontal(|ui| {
                    if !enabled {
                        ui.disable();
                        ui.multiply_opacity(0.4);
                    }
                    let export = ui
                        .allocate_ui(Vec2::new(ui.available_width() - 40., 34.), |ui| {
                            kit::accent_button(
                                ui,
                                Some((glyph::DOWNLOAD, lucide())),
                                &t!("screen-export-all"),
                            )
                        })
                        .inner;
                    if export.clicked() {
                        if self.project().project_languages.len() > 1 {
                            self.export_choice_open = true;
                        } else {
                            commands.push(Command::ExportZip(false));
                        }
                    }
                    if kit::outlined_icon_button(
                        ui,
                        glyph::IMAGE,
                        &t!("screen-export-current-screenshot"),
                    )
                    .clicked()
                    {
                        commands.push(Command::ExportPng)
                    }
                });
            });
    }
    pub(super) fn right(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) {
        let p = fullapp_theme::of(ui.visuals().dark_mode);
        let enabled = self.project().current().is_some();
        let mut changed = false;
        let mut tab_changed = false;
        egui::SidePanel::right("fullapp-screens-inspector")
            .exact_width(340.)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(p.get(Role::BgWindow)))
            .show_inside(ui, |ui| {
                let area = kit::card(ui);
                ui.set_clip_rect(ui.clip_rect().intersect(area));
                if !enabled {
                    ui.disable();
                    ui.multiply_opacity(0.4);
                }
                let inner = area.shrink(12.);
                let mut panel = ui.new_child(UiBuilder::new().id_salt("inspector").max_rect(inner));
                panel.set_clip_rect(area.intersect(ui.clip_rect()));
                let selected = TABS
                    .iter()
                    .position(|(name, _)| self.document.tab == *name)
                    .unwrap_or(0);
                kit::heading(&mut panel, &tab_label(TABS[selected].0));
                panel.add_space(5.);
                let labels: Vec<String> = TABS.iter().map(|(name, _)| tab_label(name)).collect();
                let options: Vec<_> = TABS
                    .iter()
                    .zip(&labels)
                    .map(|((_, glyph), label)| (*glyph, theme::lucide(16.), label.as_str()))
                    .collect();
                if let Some(i) =
                    kit::segmented_icons(&mut panel, "screen-inspector-tabs", &options, selected)
                {
                    self.document.tab = TABS[i].0.into();
                    tab_changed = true;
                }
                panel.add_space(6.);
                let tab = self.document.tab.clone();
                let lang = self.project().current_language.clone();
                egui::ScrollArea::vertical()
                    .id_salt("inspector-scroll")
                    .auto_shrink([false, false])
                    .show(&mut panel, |ui| {
                        ui.spacing_mut().item_spacing.y = 6.;
                        if tab == "Elements" {
                            changed |= self.elements_panel(ui, commands);
                        } else if let Some(s) = self.document.project.current_mut() {
                            changed |= match tab.as_str() {
                                "Device" => inspector::device(ui, &mut s.screenshot),
                                "Text" => inspector::text(ui, &mut s.text, &lang, commands),
                                "Popouts" => inspector::popouts(
                                    ui,
                                    s,
                                    &mut self.selected_popout,
                                    self.source.as_ref(),
                                ),
                                _ => inspector::background(
                                    ui,
                                    &mut s.background,
                                    commands,
                                    self.textures.get(&format!("bg:{}", s.id)),
                                ),
                            };
                        } else {
                            inspector::background(
                                ui,
                                &mut self.document.project.defaults.background,
                                commands,
                                None,
                            );
                        }
                    });
            });
        if changed {
            self.changed(true)
        } else if tab_changed {
            self.changed(false)
        }
    }

    pub(super) fn center(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) {
        let p = fullapp_theme::of(ui.visuals().dark_mode);
        let mut changed = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.get(Role::BgWindow)))
            .show_inside(ui, |ui| {
                let area = ui.max_rect();
                let project = &self.document.project;
                let empty = project.screenshots.is_empty();
                let index = project.selected_index;
                let key = project.current().map_or("empty", |s| s.id.as_str());
                let (w, h) = project.dimensions();
                let factor = ((area.width() - 30.).clamp(1., 400.) / w as f32)
                    .min((area.height() - 110.).clamp(1., 700.) / h as f32)
                    * self.document.zoom;
                let size = Vec2::new(w as f32 * factor, h as f32 * factor);
                let animated_index = ui.ctx().animate_value_with_time(
                    egui::Id::new(("fullapp-screens-preview-slide", &project.id)),
                    index as f32,
                    0.3,
                );
                let shift = (index as f32 - animated_index) * (size.x + 10.);
                let rect = Rect::from_center_size(area.center() + Vec2::new(shift, 20.), size);
                let shadow = egui::epaint::Shadow {
                    offset: [0, 25],
                    blur: 80,
                    spread: 0,
                    color: color(ui, Role::ScreenShadowCard),
                };
                for offset in [-2isize, -1, 1, 2] {
                    if let Some(i) = index.checked_add_signed(offset) {
                        if let Some(s) = project.screenshots.get(i) {
                            if let Some(t) = self.textures.get(&s.id) {
                                let target =
                                    rect.translate(Vec2::new(offset as f32 * (size.x + 10.), 0.));
                                ui.painter().add(shadow.as_shape(target, 8));
                                let r = ui.put(
                                    target,
                                    egui::Image::new((t.id(), size))
                                        .corner_radius(8)
                                        .tint(Color32::from_white_alpha(
                                            ((1. - ((i as f32 - animated_index).abs().min(1.)
                                                * 0.4))
                                                * 255.)
                                                as u8,
                                        ))
                                        .sense(Sense::click()),
                                );
                                if r.clicked() {
                                    commands.push(Command::Select(i))
                                }
                            }
                        }
                    }
                }
                ui.painter().add(shadow.as_shape(rect, 8));
                if let Some(texture) = self.textures.get(key) {
                    let response = ui.put(
                        rect,
                        egui::Image::new((texture.id(), size))
                            .corner_radius(8)
                            .sense(Sense::click_and_drag()),
                    );
                    let pointer = ui
                        .input(|i| i.pointer.press_origin())
                        .or_else(|| response.interact_pointer_pos());
                    if response.drag_started() || response.clicked() {
                        if let Some(pos) = pointer {
                            let uv = (pos - rect.min) / rect.size();
                            let project = &self.document.project;
                            let dims = Vec2::new(w as f32, h as f32);
                            let hit = project.current().and_then(|s| {
                                let aspect = self
                                    .source
                                    .as_ref()
                                    .map_or(1., |t| t.size()[1] as f32 / t.size()[0] as f32);
                                for popout in s.popouts.iter().rev() {
                                    let size = Vec2::new(
                                        popout.width / 100.,
                                        popout.width / 100. * w as f32 / h as f32
                                            * aspect
                                            * popout.crop_height
                                            / popout.crop_width,
                                    );
                                    if Rect::from_center_size(
                                        Pos2::new(popout.x / 100., popout.y / 100.),
                                        size,
                                    )
                                    .contains(Pos2::new(uv.x, uv.y))
                                    {
                                        return Some(CanvasDrag::Popout(popout.id.clone()));
                                    }
                                }
                                for layer in ["above-text", "above-screenshot", "behind-screenshot"]
                                {
                                    for e in s.elements.iter().rev().filter(|e| e.layer == layer) {
                                        let element_w = dims.x * e.width / 100.;
                                        let element_h = match e.kind.as_str() {
                                            "icon" | "emoji" => element_w,
                                            "graphic" => self
                                                .textures
                                                .get(&format!("element-thumb:{}", e.id))
                                                .map_or(element_w, |t| {
                                                    element_w * t.size()[1] as f32
                                                        / t.size()[0] as f32
                                                }),
                                            _ => e.font_size * 1.5,
                                        };
                                        if Rect::from_center_size(
                                            Pos2::new(e.x / 100., e.y / 100.),
                                            Vec2::new(element_w / dims.x, element_h / dims.y),
                                        )
                                        .contains(Pos2::new(uv.x, uv.y))
                                        {
                                            return Some(CanvasDrag::Element(e.id.clone()));
                                        }
                                    }
                                }
                                if s.screenshot.use_3d {
                                    Some(if ui.input(|i| i.modifiers.alt) {
                                        CanvasDrag::Move
                                    } else {
                                        CanvasDrag::Rotate
                                    })
                                } else {
                                    None
                                }
                            });
                            match &hit {
                                Some(CanvasDrag::Element(id)) => {
                                    self.selected_element = Some(id.clone());
                                    self.selected_popout = None;
                                    self.document.tab = "Elements".into();
                                }
                                Some(CanvasDrag::Popout(id)) => {
                                    self.selected_popout = Some(id.clone());
                                    self.selected_element = None;
                                    self.document.tab = "Popouts".into();
                                }
                                _ => {}
                            }
                            self.canvas_drag = hit;
                        }
                    }
                    if response.dragged() {
                        let delta = response.drag_delta();
                        if let Some(s) = self.document.project.current_mut() {
                            let moved = match &self.canvas_drag {
                                Some(CanvasDrag::Rotate) => {
                                    s.screenshot.rotation_3d.y = (s.screenshot.rotation_3d.y
                                        + delta.x * 0.5)
                                        .clamp(-45., 45.);
                                    s.screenshot.rotation_3d.x = (s.screenshot.rotation_3d.x
                                        + delta.y * 0.5)
                                        .clamp(-45., 45.);
                                    None
                                }
                                Some(CanvasDrag::Move) => {
                                    s.screenshot.x =
                                        (s.screenshot.x + delta.x * 0.2).clamp(0., 100.);
                                    s.screenshot.y =
                                        (s.screenshot.y + delta.y * 0.2).clamp(0., 100.);
                                    None
                                }
                                Some(CanvasDrag::Element(id)) => s
                                    .elements
                                    .iter_mut()
                                    .find(|e| &e.id == id)
                                    .map(|e| (&mut e.x, &mut e.y)),
                                Some(CanvasDrag::Popout(id)) => s
                                    .popouts
                                    .iter_mut()
                                    .find(|e| &e.id == id)
                                    .map(|e| (&mut e.x, &mut e.y)),
                                _ => None,
                            };
                            if let Some((x, y)) = moved {
                                *x = (*x + delta.x / size.x * 100.).clamp(0., 100.);
                                *y = (*y + delta.y / size.y * 100.).clamp(0., 100.);
                                super::snap(x);
                                super::snap(y);
                                let blue = Stroke::new(1., p.get(Role::Accent));
                                if *x == 50. {
                                    ui.painter().line_segment(
                                        [rect.center_top(), rect.center_bottom()],
                                        blue,
                                    );
                                }
                                if *y == 50. {
                                    ui.painter().line_segment(
                                        [rect.left_center(), rect.right_center()],
                                        blue,
                                    );
                                }
                            }
                            changed = self.canvas_drag.is_some();
                        }
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    }
                    if response.drag_stopped() {
                        self.canvas_drag = None;
                    }
                    if response.hovered() {
                        let scroll = ui.input(|i| i.smooth_scroll_delta);
                        if scroll.x.abs() > 25. && scroll.x.abs() > scroll.y.abs() {
                            if scroll.x < 0. && index + 1 < self.project().screenshots.len() {
                                commands.push(Command::Select(index + 1))
                            } else if scroll.x > 0. && index > 0 {
                                commands.push(Command::Select(index - 1))
                            }
                        }
                    }
                }
                if empty {
                    let icon = Rect::from_center_size(
                        rect.center() - Vec2::new(0., 28.),
                        Vec2::splat(80.),
                    );
                    theme::icon(
                        ui,
                        "empty-canvas",
                        icon,
                        p.get(Role::Text).gamma_multiply(0.3),
                    );
                    for (i, line) in [
                        &t!("screen-upload-screenshots-to"),
                        &t!("screen-get-started"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        theme::text(
                            ui,
                            Pos2::new(rect.center().x, icon.bottom() + 20. + i as f32 * 18.5),
                            Align2::CENTER_TOP,
                            line,
                            16.,
                            p.get(Role::Text).gamma_multiply(0.6),
                        );
                    }
                }
                let before = self.document.zoom;
                let tb = Rect::from_min_size(area.min + Vec2::new(16., 4.), Vec2::new(150., 36.));
                kit::pill(ui, tb);
                let mut x = tb.left() + 8.;
                let mut tool = |ui: &mut Ui, w: f32, text: &str, font: egui::FontId, tip: &str| {
                    let r = Rect::from_min_size(Pos2::new(x, tb.top() + 4.), Vec2::new(w, 28.));
                    x += w + 2.;
                    let response =
                        kit::pill_button(ui, r, ui.id().with(("zoom", tip, w as i32)), text, font);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip)
                    });
                    response.on_hover_text(tip).clicked()
                };
                let bold = kit::bold(14.);
                if tool(ui, 28., "−", bold.clone(), &t!("screen-zoom-out")) {
                    self.document.zoom = (before / 1.25).max(0.25);
                }
                if tool(
                    ui,
                    50.,
                    &format!("{:.0}%", before * 100.),
                    bold.clone(),
                    &t!("screen-fit-preview"),
                ) {
                    self.document.zoom = 1.;
                }
                if tool(ui, 28., "+", bold, &t!("screen-zoom-in")) {
                    self.document.zoom = (before * 1.25).min(3.);
                }
                if tool(
                    ui,
                    28.,
                    &glyph::SCAN.to_string(),
                    theme::lucide(16.),
                    &t!("screen-fit"),
                ) {
                    self.document.zoom = 1.;
                }
                let project = &self.document.project;
                let name = OUTPUTS
                    .iter()
                    .find(|o| o.0 == project.output_device)
                    .map_or(t!("screen-custom"), |o| o.1.to_string());
                let dims = format!("{w} × {h}");
                let name_font = kit::bold(13.5);
                let dims_font = theme::sans(kit::BODY_SIZE);
                let name_w = ui
                    .painter()
                    .layout_no_wrap(name.clone(), name_font.clone(), p.get(Role::Text))
                    .size()
                    .x;
                let dims_w = ui
                    .painter()
                    .layout_no_wrap(dims.clone(), dims_font.clone(), p.get(Role::TextMuted))
                    .size()
                    .x;
                let db = Rect::from_min_size(
                    Pos2::new(tb.right() + 10., tb.top()),
                    Vec2::new(name_w + dims_w + 76., 36.),
                );
                kit::pill(ui, db);
                let device = ui.interact(db, ui.id().with("output-size"), Sense::click());
                if device.hovered() {
                    ui.painter().rect_filled(
                        db.shrink(4.),
                        kit_chrome::CONTROL_RADIUS,
                        color(ui, Role::SurfaceRaised),
                    );
                }
                let painter = ui.painter();
                painter.text(
                    db.left_center() + Vec2::new(20., 0.),
                    Align2::CENTER_CENTER,
                    glyph::SMARTPHONE.to_string(),
                    theme::lucide(17.),
                    p.get(Role::Text),
                );
                painter.text(
                    db.left_center() + Vec2::new(36., 0.),
                    Align2::LEFT_CENTER,
                    name,
                    name_font,
                    p.get(Role::Text),
                );
                painter.text(
                    db.left_center() + Vec2::new(44. + name_w, 0.),
                    Align2::LEFT_CENTER,
                    &dims,
                    dims_font,
                    p.get(Role::TextMuted),
                );
                painter.text(
                    db.right_center() - Vec2::new(18., 0.),
                    Align2::CENTER_CENTER,
                    glyph::CHEVRON_DOWN.to_string(),
                    theme::lucide(14.),
                    p.get(Role::Text),
                );
                device.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::ComboBox,
                        true,
                        &t!("screen-output-size"),
                    )
                });
                let mut output_changed = false;
                egui::Popup::menu(&device)
                    .style(theme::popup_style(ui))
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        let project = &mut self.document.project;
                        for o in OUTPUTS {
                            if ui
                                .selectable_value(
                                    &mut project.output_device,
                                    o.0.into(),
                                    format!("{}   {} × {}", o.1, o.2, o.3),
                                )
                                .clicked()
                            {
                                output_changed = true;
                                ui.close()
                            }
                        }
                        let custom = String::from("custom");
                        if ui
                            .selectable_value(
                                &mut project.output_device,
                                custom,
                                &t!("screen-custom-size"),
                            )
                            .clicked()
                        {
                            output_changed = true;
                        }
                        if project.output_device == "custom" {
                            ui.add_space(8.);
                            ui.horizontal(|ui| {
                                output_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut project.custom_width)
                                            .range(100..=4000),
                                    )
                                    .changed();
                                ui.label("×");
                                output_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut project.custom_height)
                                            .range(100..=4000),
                                    )
                                    .changed();
                            });
                        }
                    });
                changed |= output_changed;
                if self.document.zoom != before {
                    self.changed(false);
                }
            });
        if changed {
            self.changed(true)
        }
    }
}
pub(super) fn draw_flag(ui: &Ui, rect: Rect, language: &str) {
    static LANGUAGES: std::sync::OnceLock<std::collections::BTreeMap<String, serde_json::Value>> =
        std::sync::OnceLock::new();
    let languages = LANGUAGES.get_or_init(|| {
        serde_json::from_str(include_str!("../asset/languages.json")).expect("upstream languages")
    });
    let flag = languages
        .get(language)
        .and_then(|v| v.get("flag"))
        .and_then(|v| v.as_str())
        .unwrap_or("🏳️");
    theme::emoji(ui, flag, rect);
}
