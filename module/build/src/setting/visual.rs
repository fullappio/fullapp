//! Local rendering and saved data for reference-aligned general settings.
pub use fullapp_build_core::setting::visual::*;
use crate::{studio::*, core::{model::*, project_setting as setting}};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Stroke, StrokeKind, Ui,
};

pub(crate) fn loading_preview(p: &Project, ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 8, PANEL2);
    let size = number(p, &setting::assets::LOADING_SIZE, 40.0, 4.0, 64.0);
    let c = color(p, &setting::assets::LOADING_COLOR, "#4B39EF");
    let t = ui.input(|i| i.time) as f32;
    match setting::assets::LOADING_INDICATOR.str(p) {
        "Image" => {
            crate::render::media::paint(
                ui.painter(),
                setting::assets::LOADING_IMAGE.str(p),
                Rect::from_center_size(r.center(), vec2(size, size)),
                ImageFit::Contain,
                0.0,
            );
        }
        "Linear" => {
            let track = Rect::from_center_size(r.center(), vec2(160.0, 5.0));
            ui.painter().rect_filled(track, 3, c.gamma_multiply(0.25));
            ui.painter().rect_filled(
                Rect::from_min_size(
                    track.min + vec2((t.sin() + 1.0) * 50.0, 0.0),
                    vec2(60.0, 5.0),
                ),
                3,
                c,
            );
        }
        "Three Bounce" => {
            for i in 0..3 {
                ui.painter().circle_filled(
                    r.center() + vec2((i as f32 - 1.0) * size * 0.55, 0.0),
                    size * (0.12 + 0.06 * (t * 4.0 + i as f32).sin()),
                    c,
                );
            }
        }
        "Wave" => {
            for i in 0..5 {
                let h = size * (0.3 + 0.6 * (t * 4.0 + i as f32 * 0.7).sin().abs());
                ui.painter().rect_filled(
                    Rect::from_center_size(
                        r.center() + vec2((i as f32 - 2.0) * size * 0.2, 0.0),
                        vec2(size * 0.12, h),
                    ),
                    2,
                    c,
                );
            }
        }
        "Pulse" => {
            ui.painter()
                .circle_filled(r.center(), size * (0.25 + 0.12 * (t * 3.0).sin()), c);
        }
        "Fading Circle" => {
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0 + t * 2.0;
                ui.painter().circle_filled(
                    r.center() + vec2(a.cos(), a.sin()) * size * 0.38,
                    size * 0.07,
                    c.gamma_multiply((i + 1) as f32 / 12.0),
                );
            }
        }
        _ => {
            let points = (0..=24)
                .map(|i| {
                    let a = t * 3.0 + i as f32 * std::f32::consts::TAU * 0.75 / 24.0;
                    r.center() + vec2(a.cos(), a.sin()) * size * 0.38
                })
                .collect();
            ui.painter().add(egui::Shape::line(
                points,
                Stroke::new((size * 0.08).max(1.0), c),
            ));
        }
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(40));
}

pub fn paint_nav(
    painter: &egui::Painter,
    bar: Rect,
    p: &Project,
    selected: u64,
    scale: f32,
) -> Vec<(u64, Rect)> {
    let pages = nav_pages(p);
    if pages.len() < 2 {
        return vec![];
    }
    let style = setting::navbar::STYLE.get(p);
    let floating = matches!(style.as_str(), "Floating" | "Floating Nav Bar");
    let google = style == "Google Nav Bar";
    let margin_xy: Vec<f32> = setting::navbar::MARGIN.str(p).split(',').filter_map(|v| v.trim().parse().ok()).collect();
    let mut bar = if floating {
        bar.shrink2(vec2(margin_xy.first().copied().unwrap_or(12.0), margin_xy.get(1).copied().unwrap_or(5.0)) * scale)
    } else {
        bar
    };
    if floating && !setting::navbar::WIDTH.str(p).is_empty() {
        let width = number(
            p,
            &setting::navbar::WIDTH,
            bar.width() / scale,
            48.0,
            bar.width() / scale,
        ) * scale;
        bar = Rect::from_center_size(bar.center(), vec2(width, bar.height()));
    }
    let radius = if floating {
        number(p, &setting::navbar::RADIUS, 22.0, 0.0, 100.0) * scale
    } else {
        0.0
    };
    let radius = CornerRadius::same(radius as u8);
    let elevation = number(p, &setting::navbar::ELEVATION, 0.0, 0.0, 24.0) * scale;
    if elevation > 0.0 {
        painter.add(
            egui::epaint::Shadow {
                offset: [0, -(elevation as i8)],
                blur: (elevation * 3.0).min(255.0) as u8,
                spread: 0,
                color: Color32::from_black_alpha(45),
            }
            .as_shape(bar, radius),
        );
    }
    painter.rect_filled(bar, radius, color(p, &setting::navbar::BACKGROUND, "#FFFFFF"));
    let legacy_labels = setting::navbar::LABELS.get(p);
    let icon_size = number(p, &setting::navbar::ICON_SIZE, 24.0, 10.0, 48.0) * scale;
    let font = FontId::proportional(number(p, &setting::navbar::LABEL_SIZE, 12.0, 8.0, 24.0) * scale);
    let gap = number(p, &setting::navbar::GAP, 8.0, 0.0, 32.0) * scale;
    let padding = number(p, &setting::navbar::BUTTON_PADDING, 8.0, 0.0, 32.0) * scale;
    let margin = number(
        p,
        &setting::navbar::BUTTON_MARGIN,
        if floating { 5.0 } else { 8.0 },
        0.0,
        20.0,
    ) * scale;
    let button_radius = number(
        p,
        &setting::navbar::BUTTON_RADIUS,
        if google { 10.0 } else { 16.0 },
        0.0,
        100.0,
    ) * scale;
    let cell_width = bar.width() / pages.len() as f32;
    let mut hit = vec![];
    for (index, page) in pages.iter().enumerate() {
        let item = page.nav_item.as_ref().unwrap();
        let cell = Rect::from_min_size(
            bar.min + vec2(cell_width * index as f32, 0.0),
            vec2(cell_width, bar.height()),
        );
        let active = page.id == selected;
        let labels = if google {
            active
        } else {
            let key = if active {
                setting::navbar::LABELS_SELECTED
            } else {
                setting::navbar::LABELS_UNSELECTED
            };
            key.or(p, &legacy_labels) == "true"
        };
        let tint_key = if active {
            setting::navbar::SELECTED
        } else {
            setting::navbar::UNSELECTED
        };
        let tint = color(
            p,
            &tint_key,
            if active { "#4B39EF" } else { "#57636C" },
        );
        let text = crate::localization::preview_text(p, &item.label);
        let text_width = painter
            .layout_no_wrap(text.clone(), font.clone(), tint)
            .size()
            .x;
        let content_width = icon_size + if labels { gap + text_width } else { 0.0 };
        let button = if google {
            let button_width =
                (content_width + padding * 2.0).min((cell.width() - margin).max(icon_size));
            let x = match setting::navbar::ALIGNMENT.or(p, "Space Between").as_str() {
                "Start" => cell.left() + margin,
                "End" => cell.right() - margin - button_width,
                _ => cell.center().x - button_width / 2.0,
            };
            Rect::from_min_size(
                pos2(x, cell.top() + margin),
                vec2(button_width, (cell.height() - margin * 2.0).max(icon_size)),
            )
        } else {
            cell.shrink(margin.min(cell.height() / 4.0))
        };
        if active && (google || floating) {
            painter.rect_filled(
                button,
                button_radius as u8,
                color(p, &setting::navbar::INDICATOR, "#E8E4FF"),
            );
        }
        if google && (active || setting::navbar::UNSELECTED_BORDER.on(p)) {
            painter.rect_stroke(
                button,
                button_radius as u8,
                Stroke::new(
                    number(p, &setting::navbar::BORDER_WIDTH, 2.0, 0.0, 8.0) * scale,
                    color(p, &setting::navbar::BORDER, "#EEEEEE"),
                ),
                StrokeKind::Inside,
            );
        }
        let icon_position = if google {
            pos2(
                button.center().x
                    - if labels {
                        (text_width + gap) / 2.0
                    } else {
                        0.0
                    },
                button.center().y,
            )
        } else {
            cell.center() - vec2(0.0, if labels { 9.0 * scale } else { 0.0 })
        };
        if active && style == "Material 3" {
            painter.rect_filled(
                Rect::from_center_size(icon_position, vec2(62.0 * scale, 30.0 * scale)),
                16,
                color(p, &setting::navbar::INDICATOR, "#E8E4FF"),
            );
        }
        painter.text(
            icon_position,
            Align2::CENTER_CENTER,
            crate::render::nav_icons::glyph(&item.icon).to_string(),
            FontId::new(
                icon_size,
                egui::FontFamily::Name("navigation-material".into()),
            ),
            tint,
        );
        if labels {
            let position = if google {
                pos2(icon_position.x + icon_size / 2.0 + gap, icon_position.y)
            } else {
                cell.center() + vec2(0.0, 16.0 * scale)
            };
            painter.text(
                position,
                if google {
                    Align2::LEFT_CENTER
                } else {
                    Align2::CENTER_CENTER
                },
                text,
                font.clone(),
                tint,
            );
        }
        hit.push((page.id, cell));
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::click;

    /// The default bar is the export's Material BottomNavigationBar, 56 dp whatever Nav Bar Height says (the page
    /// bench's « My App »: the canvas drew 60); the drawn styles are a Container of Nav Bar Height.
    #[test]
    fn the_default_nav_bar_is_materials_height() {
        let mut p = Project::blank("Nav");
        assert_eq!(nav_bar_height(&p), 56.0);
        setting::navbar::HEIGHT.set(&mut p, "72");
        assert_eq!(nav_bar_height(&p), 56.0);
        // Taller tiles grow it: the label's size above the icon, its line below.
        setting::navbar::ICON_SIZE.set(&mut p, "40");
        assert!((nav_bar_height(&p) - (40.0 + 12.0 + 12.0 * 1.17)).abs() < 1e-3);
        setting::navbar::STYLE.set(&mut p, "Google Nav Bar");
        assert_eq!(nav_bar_height(&p), 72.0);
    }

    #[test]
    fn original_walkthrough_rules_validate_names_pages_and_step_targets() {
        for name in ["Welcome Tour", "Abcd", "A-b2", "A   "] {
            assert_eq!(tour_name_error(name), None, "{name:?}");
        }
        assert_eq!(tour_name_error(""), Some("Walkthrough name cannot be empty."));
        assert_eq!(tour_name_error("Abc"), Some("Walkthrough name must be at least 4 characters long."));
        assert_eq!(tour_name_error("1abc"), Some("Walkthrough name has to start with a letter."));
        for name in ["Ab_c", "Ab.c", "Ab\tc", "Abéc", "Ab🚀"] {
            assert_eq!(tour_name_error(name), Some("Name can only have letters, numbers or hyphens."), "{name:?}");
        }
        let mut project = Project::blank("Walkthrough validation");
        let page = &mut project.pages[0];
        let target = Node::new(Kind::Text);
        let target_id = target.id;
        page.root.children.push(target);
        let page_id = page.id;
        let root_id = page.root.id;
        let component = Component { id: new_id(), name: "Content".into(), root: Node::new(Kind::Text) };
        let content = component.id;
        project.components.push(component);
        let mut tour = Tour { page: page_id, steps: vec![TourStep { target: target_id, content, placement: "Bottom".into(), ..Default::default() }], ..Default::default() };
        assert!(tour_errors(&project, &tour).is_empty());
        setting::walk::TOURS.store(&mut project, &vec![tour.clone()]);
        assert!(tour_errors(&project, &tour).is_empty());
        let mut duplicate = tour.clone();
        duplicate.id = new_id();
        assert!(tour_errors(&project, &duplicate)[0].starts_with("Only one walkthrough can be defined per page."));
        tour.steps[0].target = root_id;
        assert!(tour_errors(&project, &tour)[0].contains("cannot be the entire page"));
        tour.steps[0].target = target_id;
        tour.steps[0].content = 0;
        assert!(tour_errors(&project, &tour)[0].contains("no component selected"));
        tour.steps[0].content = content;
        tour.steps[0].placement.clear();
        assert!(tour_errors(&project, &tour)[0].contains("no content alignment"));
        assert_eq!(DEFAULT_MIN_SPLASH_DURATION, "1000");
    }

    #[test]
    fn walkthrough_controls_create_save_preview_edit_and_delete() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == "Walkthroughs").unwrap();
        let size = [1600.0, 1000.0];
        // A component for the step's content and a text to point at.
        let component = Component { id: new_id(), name: "TourContent".into(), root: Node::new(Kind::Text) };
        let component_id = component.id;
        app.project.setup().components.push(component);
        let mut target = Node::new(Kind::Text);
        *target.props.text_mut() = "Tour target".into();
        let target_id = target.id;
        app.project.setup().pages[0].root.children.push(target);
        click(&ctx, &mut app, size, "Create New");
        assert!(crate::setting::general::walkthroughs::editing(&ctx));
        click(&ctx, &mut app, size, "Add step");
        // The step's target, picked in the preview and confirmed.
        click(&ctx, &mut app, size, "Unset");
        // The widget highlighted in the preview (its place in the preview isn't an egui text), then Confirm.
        ctx.data_mut(|d| {
            let id = egui::Id::new("walkthrough-editor");
            let mut draft = d.get_temp::<crate::setting::general::walkthroughs::Draft>(id).unwrap();
            assert_eq!(draft.picking, Some((0, None)));
            draft.picking = Some((0, Some(target_id)));
            d.insert_temp(id, draft);
        });
        click(&ctx, &mut app, size, "Confirm");
        // Its content and alignment.
        click(&ctx, &mut app, size, "Select a component");
        click(&ctx, &mut app, size, "TourContent");
        click(&ctx, &mut app, size, "Select content alignment");
        click(&ctx, &mut app, size, "bottom");
        // No name yet: Add walkthrough refuses (the issues badge says why).
        click(&ctx, &mut app, size, "Add walkthrough");
        assert!(crate::setting::general::walkthroughs::editing(&ctx));
        assert!(tours(&app.project).is_empty());
        click(&ctx, &mut app, size, "Add walkthrough name...");
        for c in "Welcome Tour".chars() { crate::gate::audit::ui_test::type_char(&ctx, &mut app, size, c); }
        click(&ctx, &mut app, size, "Start preview");
        click(&ctx, &mut app, size, "Add walkthrough");
        let draft = ctx.data(|d| d.get_temp::<crate::setting::general::walkthroughs::Draft>(egui::Id::new("walkthrough-editor")));
        assert!(draft.is_none(), "{:?}", draft.map(|d| (d.tour.name.clone(), crate::setting::general::walkthroughs::issues(&app.project, &d.tour), d.tour.steps.clone())));
        let saved = tours(&app.project);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "Welcome Tour");
        assert_eq!((saved[0].steps[0].target, saved[0].steps[0].content, saved[0].steps[0].placement.as_str()), (target_id, component_id, "Bottom"));
        let loaded: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(tours(&loaded), saved);
        // The list: a row opens it again; the bin deletes it.
        click(&ctx, &mut app, size, "Welcome Tour");
        assert!(crate::setting::general::walkthroughs::editing(&ctx));
        click(&ctx, &mut app, size, "Save walkthrough");
        assert!(!crate::setting::general::walkthroughs::editing(&ctx));
        assert_eq!(tours(&app.project), saved);
    }

    #[test]
    fn legacy_walkthroughs_keep_names_pages_and_steps() {
        let mut p = Project::blank("Tours");
        let page_name = p.pages[0].name.clone();
        setting::walk::LIST.set_rows(&mut p, &[vec!["Welcome".into(), page_name, "3".into()]]);
        let migrated = tours(&p);
        assert_eq!(migrated[0].name, "Welcome");
        assert_eq!(migrated[0].page, p.pages[0].id);
        assert_eq!(migrated[0].steps.len(), 3);
        setting::walk::TOURS.store(&mut p, &migrated);
        assert_eq!(tours(&p), migrated);
    }

    #[test]
    fn bar_controls_apply_and_export_selected_style_and_order() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = 2;
        app.project.setup().show_nav_bar = true;
        click(&ctx, &mut app, [1600.0, 1400.0], "Flutter Default Nav Bar");
        click(&ctx, &mut app, [1600.0, 1400.0], "Floating Nav Bar");
        assert_eq!(setting::navbar::STYLE.or(&app.project, ""), "Floating Nav Bar");
        setting::appbar::BACKGROUND.set(app.project.setup(), "#12AB34");
        let original = app.project.pages[0].app_bar.clone();
        app.add_page("NewPage", "Blank");
        assert_eq!(app.project.pages[0].app_bar, original);
        let mut page = Page::new("Defaults");
        page.app_bar = Some(AppBar {
            title: "Defaults".into(),
            fill: ColorRef::theme("Primary"),
            text_color: ColorRef::theme("Primary Text"),
            center_title: false,
            back_button: true,
            elevation: 2.0,
            ..AppBar::default()
        });
        apply_app_bar_default(&app.project, &mut page);
        assert_eq!(
            page.app_bar.as_ref().unwrap().fill,
            ColorRef::Custom([0x12, 0xAB, 0x34, 255])
        );
        let mut p = Project::blank("Settings Preview");
        p.pages[0].root = Node::new(Kind::Text).with(|props| *props.text_mut() = "HOME VIEW".into());
        p.pages[0].nav_item = Some(NavItem {
            label: "Home".into(),
            icon: "home".into(),
        });
        let mut second = Page::new("SavedPage");
        second.root = Node::new(Kind::Text).with(|props| *props.text_mut() = "SAVED VIEW".into());
        second.nav_item = Some(NavItem {
            label: "Saved".into(),
            icon: "favorite".into(),
        });
        let second_id = second.id;
        p.pages.push(second);
        p.show_nav_bar = true;
        setting::navbar::STYLE.set(&mut p, "Floating");
        setting::navbar::SELECTED.set(&mut p, "#123456");
        setting::navbar::HEIGHT.set(&mut p, "72");
        setting::appbar::HEIGHT.set(&mut p, "68");
        let order = vec![second_id, p.pages[0].id];
        setting::navbar::ORDER.store(&mut p, &order);
        let mut default_page = Page::new("DefaultPage");
        apply_app_bar_default(&p, &mut default_page);
        assert_eq!(nav_pages(&p)[0].id, second_id);
        let code = crate::export::codegen::main_file(&p).text;
        assert!(code.contains("horizontal: 12, vertical: 5"));
        assert!(code.contains("height: 72.0"));
        assert!(code.contains("0xFF123456"));
        let path = crate::repo::root()
            .join("target/settings-preview-project.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_string_pretty(&p).unwrap()).unwrap();
    }
}
