use super::{
    CanvasDrag, Command, Studio, inspector,
    theme::{self, Palette},
};
use crate::model::*;
use eframe::egui::{
    self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};

impl Studio {
    pub(super) fn left(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) {
        let p = Palette::get(ui);
        egui::Panel::left("screenshots")
            .exact_size(320.)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(p.panel))
            .show(ui, |ui| {
                let area = ui.max_rect();
                ui.painter().line_segment(
                    [area.right_top() - Vec2::X, area.right_bottom() - Vec2::X],
                    Stroke::new(1., p.border),
                );
                let content = Rect::from_min_max(
                    area.min + Vec2::splat(20.),
                    Pos2::new(area.right() - 21., area.bottom() - 196.),
                );
                let mut top = ui.new_child(
                    UiBuilder::new()
                        .id_salt("project-controls")
                        .max_rect(content),
                );
                top.set_clip_rect(area);
                let (header, _) =
                    top.allocate_exact_size(Vec2::new(content.width(), 32.), Sense::hover());
                theme::bold(
                    &top,
                    header.left_center(),
                    Align2::LEFT_CENTER,
                    "PROJECT",
                    13.,
                    p.muted,
                );
                let mut tools = top.new_child(
                    UiBuilder::new()
                        .id_salt("header-icons")
                        .max_rect(Rect::from_min_size(
                            Pos2::new(header.right() - 140., header.top()),
                            Vec2::new(140., 32.),
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                tools.spacing_mut().item_spacing.x = 4.;
                let flag = theme::icon_button(&mut tools, "", "Language", Vec2::splat(32.), true);
                draw_flag(
                    &tools,
                    flag.rect.shrink(6.),
                    &self.workspace.project().current_language,
                );
                egui::Popup::menu(&flag).show(|ui| {
                    let mut lang = self.workspace.project().current_language.clone();
                    for l in self.workspace.project().project_languages.clone() {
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
                    if lang != self.workspace.project().current_language {
                        self.workspace.project_mut().current_language = lang;
                        self.changed(false)
                    }
                    ui.separator();
                    if ui.button("Edit Languages...").clicked() {
                        self.languages_open = true;
                        ui.close()
                    }
                    if ui.button("Translate All...").clicked() {
                        self.ai_confirm = Some(false);
                        ui.close()
                    }
                });
                if theme::icon_button(
                    &mut tools,
                    "magical-titles-btn",
                    "Magical Titles - AI-generated headlines",
                    Vec2::splat(32.),
                    true,
                )
                .clicked()
                {
                    self.ai_confirm = Some(true)
                }
                if theme::icon_button(&mut tools, "info", "About", Vec2::splat(32.), true).clicked()
                {
                    self.about_open = true
                }
                if theme::icon_button(
                    &mut tools,
                    "settings-btn",
                    "Settings",
                    Vec2::splat(32.),
                    true,
                )
                .clicked()
                {
                    self.settings_open = true
                }
                top.add_space(12.);
                let (row, _) =
                    top.allocate_exact_size(Vec2::new(content.width(), 46.), Sense::hover());
                let project_rect = Rect::from_min_size(row.min, Vec2::new(131., 46.));
                let response = top.interact(
                    project_rect,
                    top.scope_id().with("project-menu"),
                    Sense::click(),
                );
                top.painter().rect(
                    project_rect,
                    8.,
                    p.field,
                    Stroke::new(1., p.border),
                    StrokeKind::Inside,
                );
                theme::text(
                    &top,
                    project_rect.min + Vec2::new(12., 8.),
                    Align2::LEFT_TOP,
                    &self.workspace.project().name,
                    13.,
                    p.text,
                );
                theme::text(
                    &top,
                    project_rect.min + Vec2::new(12., 25.),
                    Align2::LEFT_TOP,
                    &format!(
                        "{} screenshot{}",
                        self.workspace.project().screenshots.len(),
                        if self.workspace.project().screenshots.len() == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ),
                    10.,
                    p.muted,
                );
                theme::chevron(
                    &top,
                    project_rect.right_center() - Vec2::new(16., 0.),
                    true,
                    p.muted,
                );
                egui::Popup::menu(&response).show(|ui| {
                    let mut selected = self.workspace.selected;
                    for (i, project) in self.workspace.projects.iter().enumerate() {
                        if ui
                            .selectable_value(
                                &mut selected,
                                i,
                                format!(
                                    "{}   {} screenshots",
                                    project.name,
                                    project.screenshots.len()
                                ),
                            )
                            .clicked()
                        {
                            ui.close()
                        }
                    }
                    if selected != self.workspace.selected {
                        self.workspace.selected = selected;
                        self.reset_history();
                        self.changed(false)
                    }
                });
                let mut controls = top.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_max(row.min + Vec2::new(139., 0.), row.max))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                controls.spacing_mut().item_spacing.x = 4.;
                for (key, title, command) in [
                    ("new-project-btn", "New Project", Command::NewProject),
                    (
                        "rename-project-btn",
                        "Rename Project",
                        Command::RenameProject,
                    ),
                    (
                        "delete-project-btn",
                        "Delete Project",
                        Command::DeleteProject,
                    ),
                    (
                        "export-project-btn",
                        "Export Project Backup",
                        Command::ExportBackup,
                    ),
                    (
                        "import-project-btn",
                        "Import Project Backup",
                        Command::ImportBackup,
                    ),
                ] {
                    if theme::icon_button(&mut controls, key, title, Vec2::new(34., 46.), true)
                        .clicked()
                    {
                        commands.push(command)
                    }
                }
                theme::divider(&mut top);
                let (heading, _) =
                    top.allocate_exact_size(Vec2::new(content.width(), 16.), Sense::hover());
                theme::bold(
                    &top,
                    heading.min,
                    Align2::LEFT_TOP,
                    "SCREENSHOTS",
                    13.,
                    p.muted,
                );
                top.add_space(16.);
                egui::ScrollArea::vertical()
                    .id_salt("screenshot-list")
                    .max_height((content.bottom() - top.cursor().top()).max(0.))
                    .show(&mut top, |ui| {
                        if self.transfer_target.is_some() {
                            let p = Palette::get(ui);
                            egui::Frame::NONE
                                .fill(p.accent.gamma_multiply(0.2))
                                .stroke(Stroke::new(1., p.accent))
                                .corner_radius(8)
                                .inner_margin(8)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(
                                            "Select a screenshot to copy style from",
                                        )
                                        .size(12.)
                                        .color(p.accent),
                                    );
                                    if ui.small_button("Cancel").clicked() {
                                        self.transfer_target = None;
                                    }
                                });
                            ui.add_space(8.);
                        }
                        let project = self.workspace.project();
                        for (i, s) in project.screenshots.iter().enumerate() {
                            ui.push_id(&s.id, |ui| {
                                let selected = i == project.selected_index;
                                let frame = egui::Frame::NONE
                                    .fill(if selected {
                                        Color32::from_rgba_unmultiplied(
                                            p.accent.r(),
                                            p.accent.g(),
                                            p.accent.b(),
                                            26,
                                        )
                                    } else {
                                        p.field
                                    })
                                    .stroke(Stroke::new(
                                        2.,
                                        if selected {
                                            p.accent
                                        } else {
                                            Color32::TRANSPARENT
                                        },
                                    ))
                                    .corner_radius(6)
                                    .inner_margin(egui::Margin::symmetric(8, 6));
                                let (row, drop) = ui.dnd_drop_zone::<usize, _>(frame, |ui| {
                                    let (rect, response) = ui.allocate_exact_size(
                                        Vec2::new((content.width() - 20.).max(0.), 42.),
                                        Sense::click_and_drag(),
                                    );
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
                                    let handle = Rect::from_center_size(
                                        rect.left_center() + Vec2::new(6., 0.),
                                        Vec2::new(12., 16.),
                                    );
                                    for x in [handle.left() + 3., handle.right() - 3.] {
                                        for y in [
                                            handle.center().y - 4.,
                                            handle.center().y,
                                            handle.center().y + 4.,
                                        ] {
                                            ui.painter().circle_filled(
                                                Pos2::new(x, y),
                                                1.,
                                                p.muted.gamma_multiply(0.5),
                                            );
                                        }
                                    }
                                    let thumb = Rect::from_min_size(
                                        rect.min + Vec2::new(24., 0.),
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
                                            p.canvas,
                                            Stroke::new(1., p.border),
                                            StrokeKind::Inside,
                                        );
                                        theme::icon(
                                            ui,
                                            "add-blank-btn",
                                            Rect::from_center_size(
                                                thumb.center(),
                                                Vec2::splat(12.),
                                            ),
                                            p.muted,
                                        )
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
                                        egui::FontId::proportional(13.),
                                        p.text,
                                    );
                                    theme::text(
                                        ui,
                                        text.min + Vec2::new(0., 24.),
                                        Align2::LEFT_TOP,
                                        &s.device_type,
                                        11.,
                                        p.muted,
                                    );
                                    if project.project_languages.len() > 1 {
                                        let mut x = text.min.x
                                            + ui.painter()
                                                .layout_no_wrap(
                                                    s.device_type.clone(),
                                                    egui::FontId::proportional(11.),
                                                    p.muted,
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
                                                12.,
                                                Color32::from_rgb(48, 209, 88),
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
                                    for y in [-4., 0., 4.] {
                                        ui.painter().circle_filled(
                                            menu_rect.center() + Vec2::new(0., y),
                                            1.2,
                                            p.muted,
                                        );
                                    }
                                    egui::Popup::menu(&menu).show(|ui| {
                                        for (action, label, key) in [
                                            (
                                                0,
                                                "Manage Translations...",
                                                "menu-screenshot-translations",
                                            ),
                                            (1, "Replace Screenshot...", "menu-screenshot-replace"),
                                            (2, "Copy style from...", "menu-screenshot-transfer"),
                                            (
                                                3,
                                                "Apply style to all...",
                                                "menu-screenshot-apply-all",
                                            ),
                                            (4, "Duplicate", "menu-screenshot-duplicate"),
                                            (5, "Remove", "menu-screenshot-delete"),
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
                                if let Some(from) = drop
                                    && *from != i
                                {
                                    commands.push(Command::MoveScreenshot(*from, i))
                                }
                                let _ = row;
                                ui.add_space(4.);
                            });
                        }
                    });
                let add_y = area.bottom() - 196.;
                ui.painter().line_segment(
                    [
                        Pos2::new(area.left(), add_y),
                        Pos2::new(area.right(), add_y),
                    ],
                    Stroke::new(1., p.border),
                );
                let mut add = ui.new_child(
                    UiBuilder::new()
                        .id_salt("add-screens")
                        .max_rect(Rect::from_min_size(
                            Pos2::new(area.left() + 20., add_y + 13.),
                            Vec2::new(280., 46.),
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                add.spacing_mut().item_spacing.x = 8.;
                if theme::button(
                    &mut add,
                    "Add Screenshots",
                    Some("add-screenshots-btn"),
                    Vec2::new(136., 46.),
                    false,
                    true,
                )
                .clicked()
                {
                    commands.push(Command::Import)
                }
                if theme::button(
                    &mut add,
                    "Blank Screen",
                    Some("add-blank-btn"),
                    Vec2::new(136., 46.),
                    false,
                    true,
                )
                .clicked()
                {
                    commands.push(Command::Blank)
                }
                let footer_y = area.bottom() - 125.;
                ui.painter().line_segment(
                    [
                        Pos2::new(area.left(), footer_y),
                        Pos2::new(area.right(), footer_y),
                    ],
                    Stroke::new(1., p.border),
                );
                let mut footer =
                    ui.new_child(UiBuilder::new().id_salt("output-and-export").max_rect(
                        Rect::from_min_max(
                            Pos2::new(area.left() + 20., footer_y + 16.),
                            area.max - Vec2::new(21., 20.),
                        ),
                    ));
                let (row, response) =
                    footer.allocate_exact_size(Vec2::new(235., 45.), Sense::click());
                footer.painter().rect(
                    row,
                    8.,
                    p.field,
                    Stroke::new(1., p.border),
                    StrokeKind::Inside,
                );
                let project = self.workspace.project();
                let name = OUTPUTS
                    .iter()
                    .find(|o| o.0 == project.output_device)
                    .map_or("Custom", |o| o.1);
                let (w, h) = project.dimensions();
                theme::text(
                    &footer,
                    row.min + Vec2::new(12., 8.),
                    Align2::LEFT_TOP,
                    name,
                    12.,
                    p.text,
                );
                theme::text(
                    &footer,
                    row.min + Vec2::new(12., 24.),
                    Align2::LEFT_TOP,
                    &format!("{w} × {h}"),
                    10.,
                    p.muted,
                );
                theme::chevron(
                    &footer,
                    row.right_center() - Vec2::new(18., 0.),
                    true,
                    p.muted,
                );
                let mut output_changed = false;
                egui::Popup::menu(&response).show(|ui| {
                    let project = self.workspace.project_mut();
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
                    if ui
                        .selectable_value(
                            &mut project.output_device,
                            "custom".into(),
                            "Custom Size",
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
                let export_rect =
                    Rect::from_min_size(row.right_top() + Vec2::new(8., 0.), Vec2::new(36., 45.));
                let mut export_ui = footer.new_child(UiBuilder::new().max_rect(export_rect));
                if self.workspace.project().screenshots.is_empty() {
                    export_ui.disable();
                    export_ui.multiply_opacity(0.4);
                }
                if theme::icon_button(
                    &mut export_ui,
                    "export-project-btn",
                    "Export current screenshot",
                    export_rect.size(),
                    true,
                )
                .clicked()
                {
                    commands.push(Command::ExportPng)
                }
                footer.add_space(8.);
                let enabled = !self.workspace.project().screenshots.is_empty();
                footer.add_enabled_ui(enabled, |ui| {
                    if !enabled {
                        ui.multiply_opacity(0.4);
                    }
                    let export = theme::button(
                        ui,
                        "Export All",
                        Some("export-project-btn"),
                        Vec2::new(279., 36.),
                        true,
                        false,
                    );
                    if export.clicked() {
                        if self.workspace.project().project_languages.len() > 1 {
                            self.export_choice_open = true;
                        } else {
                            commands.push(Command::ExportZip(false));
                        }
                    }
                });
                if output_changed {
                    self.changed(true)
                }
            });
    }
    pub(super) fn right(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) {
        let p = Palette::get(ui);
        let enabled = self.workspace.project().current().is_some();
        let mut changed = false;
        let mut tab_changed = false;
        let bg = if enabled {
            p.panel
        } else {
            Color32::from_rgb(
                ((p.panel.r() as f32 * 0.4) + (p.canvas.r() as f32 * 0.6)) as u8,
                ((p.panel.g() as f32 * 0.4) + (p.canvas.g() as f32 * 0.6)) as u8,
                ((p.panel.b() as f32 * 0.4) + (p.canvas.b() as f32 * 0.6)) as u8,
            )
        };
        egui::Panel::right("inspector")
            .exact_size(340.)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(bg))
            .show(ui, |ui| {
                let area = ui.max_rect();
                ui.painter().line_segment(
                    [area.left_top(), area.left_bottom()],
                    Stroke::new(
                        1.,
                        if enabled {
                            p.border
                        } else {
                            p.border.gamma_multiply(0.4)
                        },
                    ),
                );
                if !enabled {
                    ui.disable();
                }
                if !enabled {
                    ui.multiply_opacity(0.4)
                }
                let names = [
                    ("Background", "background"),
                    ("Device", "screenshot"),
                    ("Text", "text"),
                    ("Elements", "elements"),
                    ("Popouts", "popouts"),
                ];
                let width = (area.width() - 1.) / 5.;
                for (i, (name, key)) in names.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        area.min + Vec2::new(1. + i as f32 * width, 0.),
                        Vec2::new(width, 59.),
                    );
                    let r = ui.interact(rect, ui.scope_id().with(key), Sense::click());
                    if r.clicked() {
                        self.workspace.settings.tab = (*name).into();
                        tab_changed = true
                    }
                    let selected = self.workspace.settings.tab == *name;
                    let col = if selected { p.text } else { p.muted };
                    theme::icon(
                        ui,
                        &format!("tab-{key}"),
                        Rect::from_center_size(Pos2::new(rect.center().x, 20.), Vec2::splat(16.)),
                        col,
                    );
                    theme::text(
                        ui,
                        Pos2::new(rect.center().x, 32.),
                        Align2::CENTER_TOP,
                        name,
                        11.,
                        col,
                    );
                    if selected {
                        ui.painter().line_segment(
                            [rect.left_bottom() - Vec2::Y, rect.right_bottom() - Vec2::Y],
                            Stroke::new(2., p.accent),
                        );
                    }
                }
                ui.painter().line_segment(
                    [
                        area.left_top() + Vec2::new(1., 59.),
                        area.right_top() + Vec2::new(0., 59.),
                    ],
                    Stroke::new(1., p.border),
                );
                let body = Rect::from_min_max(
                    area.min + Vec2::new(17., 87.),
                    area.max - Vec2::new(16., 0.),
                );
                let mut body_ui =
                    ui.new_child(UiBuilder::new().id_salt("inspector-body").max_rect(body));
                body_ui.set_clip_rect(body.intersect(ui.clip_rect()));
                if !enabled {
                    body_ui.disable();
                }
                if !enabled {
                    body_ui.set_opacity(0.4)
                }
                let tab = self.workspace.settings.tab.clone();
                let lang = self.workspace.project().current_language.clone();
                egui::ScrollArea::vertical()
                    .id_salt("inspector-scroll")
                    .auto_shrink([false, false])
                    .show(&mut body_ui, |ui| {
                        if tab == "Elements" {
                            changed |= self.elements_panel(ui, commands);
                        } else if let Some(s) = self.workspace.project_mut().current_mut() {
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
                                &mut self.workspace.project_mut().defaults.background,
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
        let p = Palette::get(ui);
        let mut changed = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.canvas))
            .show(ui, |ui| {
                let area = ui.max_rect();
                let project = self.workspace.project();
                let empty = project.screenshots.is_empty();
                let index = project.selected_index;
                let key = project.current().map_or("empty", |s| s.id.as_str());
                let (w, h) = project.dimensions();
                let factor = (400. / w as f32).min(700. / h as f32);
                let size = Vec2::new(w as f32 * factor, h as f32 * factor);
                let animated_index = ui.ctx().animate_value_with_time(
                    egui::Id::unique(("preview-slide", &project.id)),
                    index as f32,
                    0.3,
                );
                let shift = (index as f32 - animated_index) * (size.x + 10.);
                let rect = Rect::from_center_size(area.center() + Vec2::new(shift, 0.), size);
                let shadow = egui::epaint::Shadow {
                    offset: [0, 25],
                    blur: 80,
                    spread: 0,
                    color: Color32::from_black_alpha(if ui.visuals().dark_mode { 128 } else { 38 }),
                };
                for offset in [-2isize, -1, 1, 2] {
                    if let Some(i) = index.checked_add_signed(offset)
                        && let Some(s) = project.screenshots.get(i)
                        && let Some(t) = self.textures.get(&s.id)
                    {
                        let target = rect.translate(Vec2::new(offset as f32 * (size.x + 10.), 0.));
                        ui.painter().add(shadow.as_shape(target, 8));
                        let r = ui.put(
                            target,
                            egui::Image::new((t.id(), size))
                                .corner_radius(8)
                                .tint(Color32::from_white_alpha(
                                    ((1. - ((i as f32 - animated_index).abs().min(1.) * 0.4))
                                        * 255.) as u8,
                                ))
                                .sense(Sense::click()),
                        );
                        if r.clicked() {
                            commands.push(Command::Select(i))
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
                    if (response.drag_started() || response.clicked())
                        && let Some(pos) = pointer
                    {
                        let uv = (pos - rect.min) / rect.size();
                        let project = self.workspace.project();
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
                            for layer in ["above-text", "above-screenshot", "behind-screenshot"] {
                                for e in s.elements.iter().rev().filter(|e| e.layer == layer) {
                                    let element_w = dims.x * e.width / 100.;
                                    let element_h = match e.kind.as_str() {
                                        "icon" | "emoji" => element_w,
                                        "graphic" => self
                                            .textures
                                            .get(&format!("element-thumb:{}", e.id))
                                            .map_or(element_w, |t| {
                                                element_w * t.size()[1] as f32 / t.size()[0] as f32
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
                                self.workspace.settings.tab = "Elements".into();
                            }
                            Some(CanvasDrag::Popout(id)) => {
                                self.selected_popout = Some(id.clone());
                                self.selected_element = None;
                                self.workspace.settings.tab = "Popouts".into();
                            }
                            _ => {}
                        }
                        self.canvas_drag = hit;
                    }
                    if response.dragged() {
                        let delta = response.drag_delta();
                        if let Some(s) = self.workspace.project_mut().current_mut() {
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
                                let blue = Stroke::new(1., p.accent);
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
                            if scroll.x < 0.
                                && index + 1 < self.workspace.project().screenshots.len()
                            {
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
                    theme::icon(ui, "empty-canvas", icon, p.text.gamma_multiply(0.3));
                    for (i, line) in ["Upload screenshots to", "get started"].iter().enumerate() {
                        theme::text(
                            ui,
                            Pos2::new(rect.center().x, icon.bottom() + 20. + i as f32 * 18.5),
                            Align2::CENTER_TOP,
                            line,
                            16.,
                            p.text.gamma_multiply(0.6),
                        );
                    }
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
        serde_json::from_str(include_str!("../../assets/languages.json"))
            .expect("upstream languages")
    });
    let flag = languages
        .get(language)
        .and_then(|v| v.get("flag"))
        .and_then(|v| v.as_str())
        .unwrap_or("🏳️");
    theme::emoji(ui, flag, rect);
}
