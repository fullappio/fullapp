use crate::studio::*;
use crate::core::model::*;
use egui::{pos2, vec2, Color32, CornerRadius, Rect, RichText, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, colors, Role};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

pub fn is_builder_tab(t: LeftTab) -> bool {
    matches!(t, LeftTab::Palette | LeftTab::Pages | LeftTab::Search | LeftTab::Components | LeftTab::Theme)
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, shell: &mut fullapp_module::Shell) {
    crate::editor::tone::set_light(ui.ctx(), app.dashboard.light);
    crate::editor::tone::region(ui, |ui| page_body(app, ui, shell))
}

fn page_body(app: &mut FlowApp, ui: &mut Ui, shell: &mut fullapp_module::Shell) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, color(ui, Role::BgWindow));
    if app.left == LeftTab::Design {
        app.design.embed_ui(ui, shell);
        return;
    }
    if app.left == LeftTab::Screens {
        app.screens.embed_ui(ui, shell);
        return;
    }
    if app.left == LeftTab::Storyboard {
        crate::editor::canvas::storyboard::board(&mut app.story, &mut app.canvas, &mut app.editor, ui);
        return;
    }
    if app.left != LeftTab::Settings && app.left != LeftTab::Theme {
        resource_style(ui);
    }
    let body = if matches!(app.left, LeftTab::Settings | LeftTab::Theme) {
        full.shrink2(vec2(4.0, 4.0))
    } else if app.left == LeftTab::TestMode {
        full.shrink2(vec2(4.0, 0.0))
    } else {
        Rect::from_min_max(full.min + vec2(if matches!(app.left, LeftTab::AppState | LeftTab::Media) { 10.0 } else { 4.0 }, -2.0), full.max - vec2(10.0, 6.0))
    };
    match app.left {
        LeftTab::TestMode => {
            ui.scope_builder(egui::UiBuilder::new().max_rect(full), |ui| crate::run::dart_preview::test_mode_page(&mut app.local, &mut app.ai, &mut app.canvas, &mut app.preview, &mut app.test_mode, &mut app.dart_preview, &mut app.editor, ui));
        }
        LeftTab::Backend => { ui.scope_builder(egui::UiBuilder::new().max_rect(full), |ui| crate::editor::data::backend::page(app, ui)); }
        LeftTab::CloudFunctions | LeftTab::CustomCode => two_columns(app, ui, body, 322.0, crate::editor::data::sources::list, |app, ui| crate::editor::data::sources::editor(&mut app.local, &mut app.schema, &mut app.dart_preview, &mut app.editor, ui)),
        LeftTab::ApiCalls => two_columns(app, ui, body, 320.0, |app, ui| crate::editor::data::schema::api_calls(&mut app.schema, &mut app.editor, ui), |app, ui| {
            if app.schema.api_open.is_some() {
                crate::editor::data::schema::api_editor(&mut app.schema, &mut app.editor, ui);
            } else if app.schema.group_open.is_some() {
                crate::editor::data::schema::group_editor(&mut app.schema, &mut app.editor, ui);
            } else {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-canvas-define-api-call")).family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
                    ui.add_space(0.0);
                    docs_pill(ui, "https://docs.flutterflow.io/resources/backend-logic/rest-api/");
                });
                ui.label(RichText::new(t!("build-canvas-provide-the-name-and-configuration")).color(color(ui, Role::TextMuted)));
                if app.project.api_calls.is_empty() && app.project.api_groups.is_empty() {
                    ui.add_space(32.0);
                    ui.vertical_centered(|ui| {
                        let path = &*crate::repo::root().join("asset/empty-api-calls.png").to_string_lossy().into_owned();
                        let (rect, _) = ui.allocate_exact_size(vec2(360.0, 190.0), egui::Sense::hover());
                        crate::render::media::paint(ui.painter(), path, rect, ImageFit::Contain, 0.0);
                        ui.add_space(2.0);
                        ui.label(RichText::new(t!("build-canvas-no-api-call-yet")).strong().size(15.0));
                        ui.add_space(2.0);
                        ui.label(RichText::new(t!("build-canvas-click-plus-in-the-api-calls-panel")).color(color(ui, Role::TextMuted)));
                    });
                } else {
                    empty(ui, &t!("build-canvas-select-an-api-call"));
                }
            }
        }),
        LeftTab::AppEvents => two_columns(app, ui, body, 320.0, |app, ui| crate::editor::data::schema::app_events(&mut app.schema, &mut app.editor, ui, false), |app, ui| {
            if app.project.app_events.is_empty() {
                let area = ui.available_rect_before_wrap();
                let c = area.center();
                let font = |size: f32, bold: bool| egui::FontId::new(size, egui::FontFamily::Name(if bold { "storyboard-bold" } else { "storyboard" }.into()));
                let icon = pos2(c.x, c.y - 57.5);
                let mut points = vec![
                    pos2(icon.x - 8.0, icon.y - 16.0), pos2(icon.x + 8.0, icon.y - 16.0), pos2(icon.x + 1.0, icon.y - 2.0),
                    pos2(icon.x + 9.0, icon.y - 2.0), pos2(icon.x - 7.0, icon.y + 16.0), pos2(icon.x + 1.0, icon.y + 2.0),
                    pos2(icon.x - 9.0, icon.y + 2.0),
                ];
                points.push(points[0]);
                ui.painter().add(egui::Shape::line(points, egui::Stroke::new(2.0, color(ui, Role::BuildCanvasEmptyIcon))));
                let [text, muted] = colors(ui, [Role::Text, Role::TextMuted]);
                ui.painter().text(pos2(c.x, c.y - 23.0), egui::Align2::CENTER_CENTER, t!("build-canvas-no-app-events"), font(15.0, true), text);
                ui.painter().text(pos2(c.x, c.y + 3.5), egui::Align2::CENTER_CENTER, t!("build-canvas-app-events-let-one-part"), font(13.0, false), muted);
                ui.painter().text(pos2(c.x, c.y + 22.0), egui::Align2::CENTER_CENTER, t!("build-canvas-something-happens"), font(13.0, false), muted);
                let button = Rect::from_center_size(pos2(c.x, c.y + 64.0), vec2(146.0, 32.0));
                let create = ui.put(button, egui::Button::new(RichText::new(t!("build-canvas-new-app-event-button")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent))).clicked();
                if create {
                    let n = app.project.app_events.len() + 1;
                    app.project.scope().app_events.push(crate::editor::data::schema::AppEvent { name: format!("New app event {n}"), ..Default::default() });
                }
            } else {
                egui::ScrollArea::vertical().id_salt("ev_edit").auto_shrink([false, false]).show(ui, |ui| {
                    crate::editor::data::schema::app_events(&mut app.schema, &mut app.editor, ui, true);
                });
            }
        }),
        LeftTab::AiAgents => two_columns(app, ui, body, 322.0, |app, ui| crate::editor::data::schema::ai_agents(&mut app.schema, &mut app.editor, ui), |app, ui| {
            if app.project.ai_agents.is_empty() {
                ui.add_space((ui.available_height() / 2.0 - 68.0).max(20.0));
                ui.vertical_centered(|ui| {
                    let robot = "\u{f3a8}";
                    ui.label(RichText::new(robot).family(egui::FontFamily::Name("material".into())).size(30.0).color(color(ui, Role::TextMuted)));
                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("build-canvas-no-ai-agents-yet")).family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
                    ui.label(RichText::new(t!("build-canvas-create-an-agent-to-add-ai")).color(color(ui, Role::TextMuted)));
                    ui.add_space(10.0);
                    if ui.add(egui::Button::new(RichText::new(t!("build-canvas-create-agent")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent))).clicked() {
                        app.project.scope().ai_agents.push(crate::editor::data::schema::AiAgent { name: "Agent1".into(), ..Default::default() });
                        app.schema.agent_open = Some(0);
                    }
                });
            } else {
                ui.set_max_width(ui.available_width().min(760.0));
                crate::editor::data::schema::agent_editor(&mut app.schema, &mut app.editor, ui);
            }
        }),
        LeftTab::TestPilot => two_columns(app, ui, body, 320.0, |app, ui| crate::editor::data::schema::test_pilot(&mut app.schema, &mut app.editor, ui, false), |app, ui| {
            egui::ScrollArea::vertical().id_salt("tp_edit").auto_shrink([false, false]).show(ui, |ui| {
                crate::editor::data::schema::test_pilot(&mut app.schema, &mut app.editor, ui, true);
            });
        }),
        LeftTab::DataTypes => two_columns(app, ui, body, 322.0, |app, ui| schema_list(&mut app.schema, &mut app.editor, ui), |app, ui| {
            egui::ScrollArea::vertical().id_salt("ds_edit").auto_shrink([false, false]).show(ui, |ui| {
                if app.schema.schema_tab == 1 {
                    crate::editor::data::schema::enum_editor(&mut app.schema, &mut app.editor, ui);
                } else {
                    data_type_editor(&mut app.schema, &mut app.editor, ui);
                }
            });
        }),
        LeftTab::AppState => single(app, ui, body, f32::INFINITY, |app, ui| crate::editor::data::values::page(&mut app.schema, &mut app.editor, ui)),
        LeftTab::Media => single(app, ui, body, f32::INFINITY, |app, ui| crate::editor::left::media(&mut app.left_panel, &mut app.editor, ui)),
        LeftTab::Theme => single(app, ui, body, 760.0, |app, ui| crate::editor::left::theme(&mut app.schema, &mut app.canvas, &mut app.editor, ui)),
        LeftTab::Settings => two_columns(app, ui, body, 318.0, crate::setting::nav::nav, crate::setting::content),
        _ => {}
    }
}

pub(crate) fn resource_style(ui: &mut Ui) {
    let [panel, panel2, border] = colors(ui, [Role::SurfacePanel, Role::SurfaceRaised, Role::Line]);
    let style = ui.style_mut();
    for font in style.text_styles.values_mut() {
        if font.family != egui::FontFamily::Monospace {
            font.family = egui::FontFamily::Name("storyboard".into());
        }
    }
    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())));
    style.text_styles.insert(egui::TextStyle::Button, egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())));
    style.spacing.interact_size.y = 32.0;
    style.spacing.button_padding = vec2(12.0, 7.0);
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.visuals.extreme_bg_color = panel;
    style.visuals.selection.bg_fill = panel2;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
    style.visuals.widgets.inactive.weak_bg_fill = panel;
    style.visuals.widgets.inactive.bg_fill = panel;
}

pub(crate) fn nav_header(ui: &mut Ui, title: &str) -> egui::Response {
    nav_header_tip(ui, title, "")
}

pub(crate) fn nav_header_tip(ui: &mut Ui, title: &str, tip: &str) -> egui::Response {
    let mut response = None;
    ui.horizontal(|ui| {
        ui.set_height(32.0);
        ui.label(RichText::new(title).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().button_padding = vec2(0.0, 0.0);
            let add = ui.add_sized([32.0, 32.0], egui::Button::new(RichText::new("+").size(20.0)));
            if !tip.is_empty() { fullapp_ui::control::hover_tip(ui, &add, tip); }
            response = Some(add);
        });
    });
    ui.add_space(4.0);
    response.unwrap()
}

pub(crate) fn docs_pill(ui: &mut Ui, url: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(64.0, 27.0), egui::Sense::click());
    let [border, muted] = colors(ui, [Role::Line, Role::TextMuted]);
    ui.painter().rect(rect, CornerRadius::same(14), Color32::TRANSPARENT, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    ui.painter().text(egui::pos2(rect.left() + 13.0, rect.center().y), egui::Align2::CENTER_CENTER,
        "\u{e05f}", egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), muted);
    ui.painter().text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER,
        t!("build-canvas-docs"), egui::FontId::new(12.5, egui::FontFamily::Name("storyboard".into())), muted);
    if response.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
    response
}

pub(crate) fn nav_header_docs_tip(ui: &mut Ui, title: &str, url: &str, docs_tip: &str, plus_tip: &str) -> egui::Response {
    let mut response = None;
    ui.horizontal(|ui| {
        ui.set_height(32.0);
        ui.label(RichText::new(title).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().button_padding = vec2(0.0, 0.0);
            let add = ui.add_sized([32.0, 32.0], egui::Button::new(RichText::new("+").size(20.0)));
            if !plus_tip.is_empty() { fullapp_ui::control::hover_tip(ui, &add, plus_tip); }
            response = Some(add);
            let docs = ui.add_sized([32.0, 32.0], egui::Button::new(RichText::new('\u{e05f}'.to_string())
                .font(egui::FontId::new(16.0, egui::FontFamily::Name("lucide-light".into())))).frame(false));
            fullapp_ui::control::hover_tip(ui, &docs, docs_tip);
            if docs.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
        });
    });
    ui.add_space(4.0);
    response.unwrap()
}

pub(crate) fn segmented_full(ui: &mut Ui, selected: &mut usize, names: &[&str]) {
    let [panel2, text, muted, bg] = colors(ui, [Role::SurfaceRaised, Role::Text, Role::TextMuted, Role::BgWindow]);
    egui::Frame::new().fill(panel2).corner_radius(6).inner_margin(3).show(ui, |ui| {
        let width = (ui.available_width() / names.len() as f32).floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, name) in names.iter().enumerate() {
                if ui.add_sized([width, 28.0], egui::Button::new(RichText::new(*name).color(if *selected == index { text } else { muted }))
                    .fill(if *selected == index { bg } else { Color32::TRANSPARENT }).stroke(Stroke::NONE)).clicked() {
                    *selected = index;
                }
            }
        });
    });
}

pub(crate) fn segmented(ui: &mut Ui, selected: &mut usize, names: &[&str]) {
    let [panel2, text, muted, bg] = colors(ui, [Role::SurfaceRaised, Role::Text, Role::TextMuted, Role::BgWindow]);
    egui::Frame::new().fill(panel2).corner_radius(6).inner_margin(3).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, name) in names.iter().enumerate() {
                if ui.add(egui::Button::new(RichText::new(*name).color(if *selected == index { text } else { muted }))
                    .fill(if *selected == index { bg } else { Color32::TRANSPARENT }).stroke(Stroke::NONE)).clicked() {
                    *selected = index;
                }
            }
        });
    });
}

pub(crate) fn code_empty_image(ui: &mut Ui) {
    let id = egui::Id::new("original_code_empty_image");
    let texture = ui.ctx().data_mut(|data| data.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let image = image::load_from_memory(include_bytes!("../../../../../asset/emptyCustomCode.png")).unwrap().into_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let texture = ui.ctx().load_texture("original_code_empty", egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()), egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    });
    ui.image((texture.id(), vec2(270.0, 180.0)));
}

fn empty(ui: &mut Ui, text: &str) {
    ui.add_space(40.0);
    let muted = color(ui, Role::TextMuted);
    ui.vertical_centered(|ui| ui.label(RichText::new(text).color(muted).size(14.0)));
}

fn card_frame(ui: &Ui) -> egui::Frame {
    egui::Frame::new().fill(color(ui, Role::SurfacePanel)).stroke(Stroke::new(1.0, color(ui, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(12))
}

pub(crate) fn two_columns(app: &mut FlowApp, ui: &mut Ui, body: Rect, list_w: f32, list: impl FnOnce(&mut FlowApp, &mut Ui), main: impl FnOnce(&mut FlowApp, &mut Ui)) {
    let resource = app.left != LeftTab::Settings;
    let wide = matches!(app.left, LeftTab::DataTypes | LeftTab::ApiCalls);
    let mut left = Rect::from_min_size(body.min, vec2(list_w.min(body.width() * 0.36), body.height()));
    let mut right = Rect::from_min_max(pos2(left.right() + 6.0, body.top()), body.max);
    if !resource {
        let full = body.expand(4.0);
        left = Rect::from_min_max(pos2(full.left() + 4.0, full.top()), pos2(full.left() + 4.0 + 322.0, full.bottom() - 4.0));
        right = Rect::from_min_max(pos2(left.right() + 6.0, full.top() + 2.0), pos2(full.right() - 10.0, left.bottom()));
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("settings_card_rect"), right));
    }
    let card = card_frame(ui);
    let [column_fill, column_edge, card_fill, card_edge] = colors(ui, [Role::BuildCanvasSettingsColumn, Role::BuildPanelEdge, Role::FormSurface, Role::BuildCanvasSettingsCardEdge]);
    let frame = |column: bool| if resource { card } else {
        if column { card.fill(column_fill).stroke(Stroke::new(1.0, column_edge)).corner_radius(10) }
        else { card.fill(card_fill).stroke(Stroke::new(1.0, card_edge)).corner_radius(10) }
    };
    ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| {
        frame(true).show(ui, |ui| {
            let padding = if resource { 26.0 } else { 24.0 };
            ui.set_min_size(left.size() - vec2(padding, padding));
            ui.set_max_width(left.width() - padding);
            if resource { egui::ScrollArea::vertical().id_salt("ws_list").auto_shrink([false, false]).show(ui, |ui| list(app, ui)); } else { list(app, ui); }
        });
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
        let margin = if resource { 20 } else { 12 };
        let package_editor = app.left == LeftTab::CloudFunctions && app.schema.cloud_package_open;
let inner = if package_editor { egui::Margin { left: 16, right: 16, top: 5, bottom: 12 } }
            else if wide { egui::Margin { left: 30, right: 30, top: 20, bottom: 20 } }
            else if resource { egui::Margin::same(margin) } else { egui::Margin { left: 8, right: 8, top: 13, bottom: 12 } };
        frame(false).inner_margin(inner).show(ui, |ui| {
            let padding = if package_editor { vec2(32.0, 17.0) }
                else if wide { vec2(62.0, 42.0) }
                else if resource { vec2(margin as f32 * 2.0 + 2.0, margin as f32 * 2.0 + 2.0) } else { vec2(18.0, 27.0) };
            ui.set_min_size(right.size() - padding);
            ui.set_max_width(right.width() - padding.x);
            main(app, ui);
        });
    });
}

fn single(app: &mut FlowApp, ui: &mut Ui, body: Rect, max_w: f32, content: impl FnOnce(&mut FlowApp, &mut Ui)) {
    let w = body.width().min(max_w);
    let r = Rect::from_min_size(pos2(body.center().x - w / 2.0, body.top()), vec2(w, body.height()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
        let margin = if matches!(app.left, LeftTab::AppState | LeftTab::Media | LeftTab::TestMode) { 20 } else { 12 };
        let frame = if app.left == LeftTab::TestMode { egui::Frame::new().fill(color(ui, Role::BgWindow)) } else { card_frame(ui) };
        frame.inner_margin(egui::Margin::same(margin)).show(ui, |ui| {
            let padding = margin as f32 * 2.0 + if matches!(app.left, LeftTab::AppState | LeftTab::Media) { 2.0 } else { 0.0 };
            ui.set_min_size(r.size() - vec2(padding, padding));
            ui.set_max_width(r.width() - padding);
            egui::ScrollArea::vertical().id_salt("ws_single").auto_shrink([false, false]).show(ui, |ui| content(app, ui));
        });
    });
}

fn list_row(ui: &mut Ui, on: bool, text: &str, sub: &str, bad: bool) -> egui::Response {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), egui::Sense::click());
    let p = ui.painter();
    let [row_on, panel2, red, ink, muted] = colors(ui, [Role::BuildCanvasListRowOn, Role::SurfaceRaised, Role::BuildEditorRed, Role::Text, Role::TextMuted]);
    if on {
        p.rect_filled(r, CornerRadius::same(6), row_on);
    } else if resp.hovered() {
        p.rect_filled(r, CornerRadius::same(6), panel2);
    }
    let col = if bad { red } else if on { ink } else { muted };
    if sub.is_empty() {
        p.text(r.left_center() + vec2(18.0, 0.0), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(13.0), col);
    } else {
        p.text(pos2(r.left() + 18.0, r.top() + 13.0), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(13.0), col);
        p.text(pos2(r.left() + 18.0, r.top() + 29.0), egui::Align2::LEFT_CENTER, sub, egui::FontId::proportional(11.0), muted);
    }
    resp
}

fn schema_list(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let add = nav_header_tip(ui, &t!("build-canvas-data-schema"), &t!("add"));
    egui::Popup::menu(&add).show(|ui| {
        let text = color(ui, Role::Text);
        if schema.schema_tab == 0 {
            if menu_item(ui, '\u{e176}', &t!("build-canvas-add-data-type"), text).clicked() { open_data_type_dialog(ui.ctx(), None, String::new(), String::new()); ui.close(); }
            if menu_item(ui, '\u{e190}', &t!("build-canvas-create-data-type-from-json"), text).clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FROM_JSON), String::new())); ui.close(); }
        } else if menu_item(ui, '\u{e176}', &t!("build-canvas-add-enum"), text).clicked() {
            let name = (1..).map(|n| format!("Status{n}")).find(|name| !editor.project.enums.iter().any(|e| &e.name == name)).unwrap();
            editor.project.scope().enums.push(crate::editor::data::schema::EnumDef { name, ..Default::default() });
            schema.enum_sel = editor.project.enums.len() - 1;
            schema.schema_tab = 1;
            ui.close();
        }
        if menu_item(ui, '\u{e2a3}', &t!("build-canvas-add-folder"), text).clicked() { schema.new_folder = Some(String::new()); ui.close(); }
    });
    data_type_dialogs(schema, editor, ui.ctx());
    let (types_tab, enums_tab) = (t!("build-canvas-data-types"), t!("build-canvas-enums"));
    segmented_full(ui, &mut schema.schema_tab, &[types_tab.as_str(), enums_tab.as_str()]);
    if schema.schema_tab == 0 {
        ui.add_space(12.0);
        crate::editor::left::search_box(ui, &mut schema.schema_query, &t!("build-canvas-search-data-types"));
        ui.add_space(8.0);
    } else {
        ui.add_space(12.0);
    }
    let mut create: Option<String> = None;
    if let Some(name) = schema.new_folder.as_mut() {
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(name).hint_text(t!("build-canvas-new-folder-name")).desired_width(150.0));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.small_button(t!("build-canvas-create")).clicked() || enter) && !name.trim().is_empty() {
                create = Some(name.trim().to_string());
            }
            if ui.small_button("✕").clicked() {
                create = Some(String::new());
            }
        });
    }
    if let Some(n) = create {
        if !n.is_empty() && !editor.project.schema_folders.contains(&n) {
            editor.project.scope().schema_folders.push(n);
        }
        schema.new_folder = None;
    }
    let mut folders = editor.project.schema_folders.clone();
    for f in editor.project.data_types.iter().map(|d| d.folder.clone()).chain(editor.project.enums.iter().map(|e| e.folder.clone())) {
        if !f.is_empty() && !folders.contains(&f) {
            folders.push(f);
        }
    }
    let mut moves: Vec<(bool, usize, String)> = vec![];
    let kind = schema.schema_tab.min(1);
    for kind in [kind] {
        let is_enum = kind == 1;
        let items: Vec<(usize, String, String, String, bool)> = if is_enum {
            editor.project.enums.iter().enumerate().map(|(i, e)| (i, e.name.clone(), t!("build-canvas-values-count", count = e.values.len().to_string()), e.folder.clone(), crate::editor::data::schema::enum_error(e, &editor.project.enums).is_some())).collect()
        } else {
            editor.project.data_types.iter().enumerate().map(|(i, d)| (i, d.name.clone(), t!("build-canvas-fields-count", count = d.fields.len().to_string()), d.folder.clone(), false)).collect()
        };
        if items.is_empty() && !is_enum {
            ui.label(RichText::new(t!("build-canvas-no-data-types-yet")).color(color(ui, Role::TextMuted)).size(12.0));
        }
        let groups: Vec<String> = std::iter::once(String::new()).chain(folders.iter().cloned()).collect();
        for g in groups {
            let in_g: Vec<&(usize, String, String, String, bool)> = items.iter().filter(|it| it.3 == g && it.1.to_lowercase().contains(&schema.schema_query.to_lowercase())).collect();
            if !g.is_empty() {
                if in_g.is_empty() {
                    continue;
                }
                ui.horizontal(|ui| {
                    folder_icon(ui);
                    ui.label(RichText::new(&g).color(color(ui, Role::TextMuted)).size(12.5));
                });
            }
            for (i, name, _, _, bad) in in_g.into_iter().cloned() {
                let on = schema.schema_tab == kind && if is_enum { schema.enum_sel == i } else { schema.selected_type == i };
                ui.horizontal(|ui| {
                    if !g.is_empty() {
                        ui.add_space(12.0);
                    }
                    let resp = list_row(ui, on, &format!("{{ }}  {name}"), "", bad);
                    if resp.clicked() {
                        if is_enum {
                            schema.enum_sel = i;
                        } else {
                            schema.selected_type = i;
                        }
                        schema.schema_tab = kind;
                    }
                    resp.context_menu(|ui| {
                        let [text, red] = colors(ui, [Role::Text, Role::BuildEditorRed]);
                        if !is_enum {
                            data_type_menu(editor, ui, i, false);
                        }
                        if !folders.is_empty() { ui.menu_button(t!("build-canvas-move-to-folder"), |ui| {
                            if ui.button(t!("build-canvas-no-folder")).clicked() {
                                moves.push((is_enum, i, String::new()));
                                ui.close();
                            }
                            for f in &folders {
                                if ui.button(f.as_str()).clicked() {
                                    moves.push((is_enum, i, f.clone()));
                                    ui.close();
                                }
                            }
                        }); }
                        if menu_item(ui, '\u{e19e}', &t!("build-canvas-move-to-new-folder"), text).clicked() {
                            let n = (1..).map(|k| format!("Folder {k}")).find(|f| !folders.contains(f)).unwrap_or_default();
                            moves.push((is_enum, i, n));
                            ui.close();
                        }
                        if !is_enum && menu_item(ui, '\u{e1b9}', &t!("build-canvas-delete-data-type"), red).clicked() {
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(DELETE_TYPE), i));
                            ui.close();
                        }
                    });
                });
            }
        }
    }
    let empty_folders: Vec<String> = editor.project.schema_folders.iter().filter(|f| !editor.project.data_types.iter().any(|d| &d.folder == *f) && !editor.project.enums.iter().any(|e| &e.folder == *f)).cloned().collect();
    if !empty_folders.is_empty() {
        ui.add_space(10.0);
        for f in empty_folders {
            ui.horizontal(|ui| {
                folder_icon(ui);
                ui.label(RichText::new(t!("build-canvas-folder-empty", folder = f.clone())).color(color(ui, Role::TextMuted)).size(12.5));
                if ui.small_button("🗑").on_hover_text(t!("build-canvas-delete-folder")).clicked() {
                    editor.project.scope().schema_folders.retain(|x| *x != f);
                }
            });
        }
    }
    for (is_enum, i, f) in moves {
        if !f.is_empty() && !editor.project.schema_folders.contains(&f) {
            editor.project.scope().schema_folders.push(f.clone());
        }
        if is_enum {
            editor.project.scope().enums[i].folder = f;
        } else {
            editor.project.scope().data_types[i].folder = f;
        }
    }
}

fn folder_icon(ui: &mut Ui) {
    let ch = crate::editor::left::material_icon("folder").map(|c| c.to_string()).unwrap_or_default();
    let muted = color(ui, Role::TextMuted);
    ui.label(RichText::new(ch).family(egui::FontFamily::Name("material".into())).size(16.0).color(muted));
}

const DATA_TYPE_DIALOG: &str = "data_type_dialog";
const FROM_JSON: &str = "data_type_from_json";
const DELETE_TYPE: &str = "data_type_delete";
const DUPLICATE_TYPE: &str = "data_type_duplicate";

fn open_data_type_dialog(ctx: &egui::Context, index: Option<usize>, name: String, description: String) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(DATA_TYPE_DIALOG), (index, name, description)));
}

pub(crate) fn menu_item(ui: &mut Ui, icon: char, text: &str, color: egui::Color32) -> egui::Response {
    let font = egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into()));
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let width = (30.0 + galley.size().x + 46.0).max(235.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 26.0), egui::Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, CornerRadius::same(4), fullapp_theme::color(ui, Role::SurfaceRaised)); }
    ui.painter().text(egui::pos2(rect.left() + 10.0, rect.center().y), egui::Align2::CENTER_CENTER,
        icon.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), fullapp_theme::color(ui, Role::TextMuted));
    ui.painter().galley(egui::pos2(rect.left() + 30.0, rect.center().y - galley.size().y / 2.0), galley, color);
    response
}

fn data_type_menu(editor: &mut Editor, ui: &mut Ui, i: usize, _kebab: bool) {
    let Some(dt) = editor.project.data_types.get(i).cloned() else { return };
    let text = color(ui, Role::Text);
    if menu_item(ui, '\u{e21a}', &t!("build-canvas-edit-data-type"), text).clicked() {
        let description = crate::core::project_setting::datatype::description(&dt.name).raw(&editor.project).cloned().unwrap_or_default();
        open_data_type_dialog(ui.ctx(), Some(i), dt.name.clone(), description);
        ui.close();
    }
    if menu_item(ui, '\u{e190}', &t!("build-canvas-copy-data-type"), text).clicked() { ui.ctx().copy_text(serde_json::to_string(&dt).unwrap_or_default()); ui.close(); }
    if menu_item(ui, '\u{e0bb}', &t!("build-canvas-copy-ai-selector"), text).clicked() { ui.ctx().copy_text(format!("[Data Type \"{}\"]", dt.name)); ui.close(); }
    if menu_item(ui, '\u{e190}', &t!("build-canvas-duplicate-data-type"), text).clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(DUPLICATE_TYPE), i)); ui.close(); }
}

fn data_type_dialogs(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    if let Some(i) = ctx.data_mut(|d| d.remove_temp::<usize>(egui::Id::new(DUPLICATE_TYPE))) {
        if let Some(mut copy) = editor.project.data_types.get(i).cloned() {
            let base = format!("{}Copy", copy.name);
            copy.name = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}{n}") }).find(|name| !editor.project.data_types.iter().any(|d| &d.name == name)).unwrap();
            editor.project.scope().data_types.push(copy);
            schema.selected_type = editor.project.data_types.len() - 1;
        }
    }
    if let Some(i) = ctx.data_mut(|d| d.remove_temp::<usize>(egui::Id::new(DELETE_TYPE))) {
        if i < editor.project.data_types.len() { editor.project.scope().data_types.remove(i); schema.selected_type = 0; }
    }
    let key = egui::Id::new(DATA_TYPE_DIALOG);
    if let Some((index, mut name, mut description)) = ctx.data(|d| d.get_temp::<(Option<usize>, String, String)>(key)) {
        let mut done = None;
        let [panel, border] = colors(&true, [Role::SurfacePanel, Role::Line]);
        let frame = egui::Frame::new().fill(panel).stroke(egui::Stroke::new(1.0, border)).corner_radius(12).inner_margin(egui::Margin::same(22));
        egui::Modal::new(egui::Id::new("data_type_modal")).frame(frame).show(ctx, |ui| {
            ui.set_width(436.0);
            let [muted, notice_fill, notice_edge, accent, accent_text] = colors(ui, [Role::TextMuted, Role::BuildCanvasNoticeFill, Role::BuildCanvasNoticeEdge, Role::Accent, Role::AccentText]);
            ui.label(RichText::new(if index.is_some() { t!("build-canvas-confirm-data-type") } else { t!("build-canvas-create-data-type") }).strong().size(15.0));
            ui.add_space(12.0);
            egui::Frame::new().fill(notice_fill).stroke(egui::Stroke::new(1.0, notice_edge)).corner_radius(6).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let info = "\u{e33d}";
                    ui.label(RichText::new(info).family(egui::FontFamily::Name("material".into())).size(16.0).color(muted));
                    ui.label(RichText::new(t!("build-canvas-firestore-names-match")).size(13.0));
                });
            });
            ui.add_space(12.0);
            ui.label(RichText::new(t!("build-canvas-data-type-name")).size(13.0));
            let field = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut name).hint_text(t!("build-canvas-datatype-name-hint")));
            if ui.memory(|m| m.focused().is_none()) { field.request_focus(); }
            ui.add_space(8.0);
            let info = "\u{e33d}";
            ui.horizontal(|ui| { ui.label(RichText::new(t!("build-canvas-description-optional")).size(13.0)); ui.label(RichText::new(info).family(egui::FontFamily::Name("material".into())).size(15.0).color(muted)); });
            ui.add_sized([ui.available_width(), 60.0], egui::TextEdit::multiline(&mut description).hint_text(t!("build-canvas-enter-description")));
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clash = editor.project.data_types.iter().enumerate().any(|(i, d)| Some(i) != index && d.name == name.trim());
                let valid = !name.trim().is_empty() && !clash;
                if ui.add_enabled(valid, egui::Button::new(RichText::new(if index.is_some() { t!("build-canvas-confirm") } else { t!("build-canvas-create") }).color(accent_text)).fill(accent).corner_radius(6).min_size(vec2(96.0, 32.0))).clicked() { done = Some(true); }
                if ui.add(egui::Button::new(t!("cancel")).corner_radius(6).min_size(vec2(86.0, 32.0))).clicked() { done = Some(false); }
            });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { done = Some(false); }
        match done {
            Some(true) => {
                let name = name.trim().to_string();
                match index {
                    Some(i) => if let Some(dt) = editor.project.scope().data_types.get_mut(i) { dt.name = name.clone(); },
                    None => {
                        editor.project.scope().data_types.push(DataType { name: name.clone(), fields: vec![], folder: String::new() });
                        schema.selected_type = editor.project.data_types.len() - 1;
                    }
                }
                if !description.trim().is_empty() { crate::core::project_setting::datatype::description(&name).set(editor.project.scope(), description.trim().to_string()); }
                ctx.data_mut(|d| d.remove::<(Option<usize>, String, String)>(key));
            }
            Some(false) => ctx.data_mut(|d| d.remove::<(Option<usize>, String, String)>(key)),
            None => ctx.data_mut(|d| d.insert_temp(key, (index, name, description))),
        }
    }
    let json_key = egui::Id::new(FROM_JSON);
    if let Some(mut text) = ctx.data(|d| d.get_temp::<String>(json_key)) {
        let mut done = None;
        egui::Modal::new(egui::Id::new("data_type_json_modal")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(RichText::new(t!("build-canvas-create-data-type-from-json")).strong().size(15.0));
            ui.add_space(8.0);
            let sample = "{ \"name\": \"value\" }";
            ui.add_sized([ui.available_width(), 160.0], egui::TextEdit::multiline(&mut text).code_editor().hint_text(sample));
            ui.horizontal(|ui| {
                if ui.button(t!("cancel")).clicked() { done = Some(false); }
                if ui.button(t!("build-canvas-create")).clicked() { done = Some(true); }
            });
        });
        match done {
            Some(true) => {
                if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&text) {
                    let fields = map.iter().map(|(k, v)| {
                        let ty = match v { serde_json::Value::Bool(_) => VarType::Boolean, serde_json::Value::Number(n) if n.is_i64() => VarType::Integer, serde_json::Value::Number(_) => VarType::Double, _ => VarType::String };
                        Variable::new(k, ty, "")
                    }).collect();
                    let name = (1..).map(|n| format!("NewType{n}")).find(|name| !editor.project.data_types.iter().any(|d| &d.name == name)).unwrap();
                    editor.project.scope().data_types.push(DataType { name, fields, folder: String::new() });
                    schema.selected_type = editor.project.data_types.len() - 1;
                }
                ctx.data_mut(|d| d.remove::<String>(json_key));
            }
            Some(false) => ctx.data_mut(|d| d.remove::<String>(json_key)),
            None => ctx.data_mut(|d| d.insert_temp(json_key, text)),
        }
    }
}

fn data_type_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if editor.project.data_types.is_empty() {
        empty(ui, &t!("build-canvas-no-data-types-create-one"));
        return;
    }
    let names = crate::editor::data::values::type_names(&editor.project);
    let idx = schema.selected_type.min(editor.project.data_types.len() - 1);
    let mut remove = false;
    let description = crate::core::project_setting::datatype::description(&editor.project.data_types[idx].name).raw(&editor.project)
        .cloned().unwrap_or_default();
    let dt = &mut editor.project.scope().data_types[idx];
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(&dt.name).size(24.0).family(egui::FontFamily::Name("storyboard-bold".into())));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let more = "\u{e404}";
            let menu = ui.add(egui::Button::new(RichText::new(more)
                .family(egui::FontFamily::Name("material".into())).size(18.0).color(color(ui, Role::TextMuted))).frame(false));
            egui::Popup::menu(&menu).show(|ui| {
                let [text, red] = colors(ui, [Role::Text, Role::BuildEditorRed]);
                if menu_item(ui, '\u{e21a}', &t!("build-canvas-edit-data-type"), text).clicked() { open_data_type_dialog(ui.ctx(), Some(idx), dt.name.clone(),
                    description.clone()); ui.close(); }
                if menu_item(ui, '\u{e190}', &t!("build-canvas-copy-data-type"), text).clicked() { ui.ctx().copy_text(serde_json::to_string(&*dt).unwrap_or_default()); ui.close(); }
                if menu_item(ui, '\u{e0bb}', &t!("build-canvas-copy-ai-selector"), text).clicked() { ui.ctx().copy_text(format!("[Data Type \"{}\"]", dt.name)); ui.close(); }
                if menu_item(ui, '\u{e190}', &t!("build-canvas-duplicate-data-type"), text).clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(DUPLICATE_TYPE), idx)); ui.close(); }
                if menu_item(ui, '\u{e1b9}', &t!("build-canvas-delete-data-type"), red).clicked() { remove = true; ui.close(); }
            });
        });
    });
    crate::editor::data::values::field_table(ui, &mut dt.fields, false, true, &names, &[], "");
    ui.add_space(12.0);
    if ui.button(t!("build-canvas-add-field")).clicked() {
        let name = (1..).map(|n| format!("field{n}")).find(|name| !dt.fields.iter().any(|f| &f.name == name)).unwrap();
        dt.fields.push(Variable::new(&name, VarType::String, ""));
    }
    if remove { editor.project.scope().data_types.remove(idx); schema.selected_type = 0; }
}
