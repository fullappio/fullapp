//! Named widget themes and the visual style editor, following captures 355–356.
use crate::{studio::*, core::model::*};
use crate::core::project_setting as setting;
use egui::{vec2, RichText, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

// The widgets whose name row carries "Save As Theme Widget" on the live captures
// (evidence/original-screens20261113/right/head_buttons.json and the panels).
const KINDS: [Kind; 35] = [Kind::Divider, Kind::VerticalDivider, Kind::Button, Kind::Text, Kind::TextField, Kind::Card, Kind::Container, Kind::Icon, Kind::ChoiceChips,
    Kind::IconButton, Kind::Checkbox, Kind::CheckboxGroup, Kind::CheckboxListTile, Kind::Switch, Kind::SwitchListTile, Kind::DropDown,
    Kind::Slider, Kind::RadioButton, Kind::RatingBar, Kind::CountController, Kind::PinCode, Kind::ProgressBar, Kind::ToggleIcon,
    Kind::ListTile, Kind::SlidableListTile, Kind::Badge, Kind::Calendar, Kind::Timer, Kind::Tooltip, Kind::AudioPlayer, Kind::Transform, Kind::Signature,
    Kind::CreditCardForm, Kind::LanguageSelector, Kind::PlacePicker];

/// Widgets that take theme widgets: they show "Widget Styling" and "Save As Theme Widget".
pub fn supports(kind: Kind) -> bool {
    KINDS.contains(&kind)
}

/// "Save As Theme Widget": a theme widget from this widget's look, which the widget then uses.
pub fn from_node(project: &Project, node: &Node) -> WidgetTheme {
    let mut style = create(project, node.kind);
    style.props = node.props.clone();
    style.props.widget_theme = 0;
    style
}

pub fn create(project: &Project, kind: Kind) -> WidgetTheme {
    let base = format!("{}Theme", crate::export::codegen::camel(kind.label()));
    let name = (0..).map(|i| if i == 0 { base.clone() } else { format!("{base}{i}") })
        .find(|n| !project.theme.widgets.iter().any(|s| s.name.eq_ignore_ascii_case(n))).unwrap();
    let node = Node::new(kind);
    WidgetTheme { id: new_id(), name, kind, props: node.props }
}

/// Shared styles change appearance. Content, dimensions, bindings and actions
/// remain on the individual widget, including when a style is updated/deleted.
pub fn apply(style: &WidgetTheme, node: &mut Node) {
    if node.kind != style.kind { return; }
    let p = &mut node.props;
    let s = &style.props;
    p.widget_theme = style.id;
    *p.style_mut() = s.style().clone();
    *p.color_mut() = s.color().clone();
    *p.fill_mut() = s.fill().clone();
    *p.border_color_mut() = s.border_color().clone();
    *p.border_width_mut() = s.border_width();
    *p.radius_mut() = s.radius();
    *p.elevation_mut() = s.elevation();
    *p.gradient_mut() = s.gradient();
    *p.gradient_to_mut() = s.gradient_to().clone();
    *p.font_size_mut() = s.font_size();
    *p.bold_mut() = s.bold();
    p.padding = s.padding;
    *p.italic_mut() = s.italic();
    *p.underline_mut() = s.underline();
    *p.button_mut() = s.button().clone();
}

fn visit(project: &mut Project, mut f: impl FnMut(&mut Node)) {
    fn walk(n: &mut Node, f: &mut impl FnMut(&mut Node)) {
        f(n);
        for child in &mut n.children { walk(child, f); }
    }
    for page in &mut project.pages { walk(&mut page.root, &mut f); }
    for component in &mut project.components { walk(&mut component.root, &mut f); }
}

fn name_error(project: &Project, style: &WidgetTheme) -> Option<&'static str> {
    if style.name.trim().is_empty() { return Some("Enter a theme name."); }
    if project.theme.widgets.iter().any(|s| s.id != style.id && s.name.eq_ignore_ascii_case(style.name.trim())) {
        return Some("A theme with this name already exists.");
    }
    None
}

pub fn save(project: &mut Project, mut style: WidgetTheme) -> Result<usize, &'static str> {
    if let Some(error) = name_error(project, &style) { return Err(error); }
    style.name = style.name.trim().to_owned();
    let mut count = 0;
    visit(project, |node| {
        if node.props.widget_theme == style.id && node.kind == style.kind { apply(&style, node); count += 1; }
    });
    if let Some(existing) = project.theme.widgets.iter_mut().find(|s| s.id == style.id) { *existing = style; }
    else { project.theme.widgets.push(style); }
    Ok(count)
}

pub fn remove(project: &mut Project, id: u64) {
    project.theme.widgets.retain(|s| s.id != id);
    visit(project, |node| if node.props.widget_theme == id { node.props.widget_theme = 0; });
}

pub fn panel(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    egui::CollapsingHeader::new(RichText::new(format!("Theme widgets  {}", editor.project.theme.widgets.len())).strong())
        .default_open(schema.theme_tab == 2).show(ui, |ui| {
            ui.menu_button("+ Create theme widget", |ui| {
                for kind in KINDS {
                    if ui.button(kind.label()).clicked() {
                        schema.theme_editor = Some(create(&editor.project, kind));
                        ui.close();
                    }
                }
            });
            if editor.project.theme.widgets.is_empty() {
                ui.label(RichText::new("Create a shared style, then apply it in the widget inspector.").size(12.0).color(MUTED));
            }
            let mut delete = None;
            for style in editor.project.theme.widgets.clone() {
                ui.push_id(style.id, |ui| {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 90.0).max(70.0);
                        if ui.add_sized([width, 28.0], egui::Button::new(&style.name).truncate()).clicked() {
                            schema.theme_editor = Some(style.clone());
                        }
                        ui.label(RichText::new(style.kind.label()).color(MUTED).size(11.0));
                        if ui.small_button("×").on_hover_text("Delete theme; keep the appearance of linked widgets").clicked() { delete = Some(style.id); }
                    });
                });
            }
            if let Some(id) = delete { remove(editor.project.scope(), id); }
        });
}

/// The inspector uses the same style application as the editor's Save action.
pub fn selector(ui: &mut Ui, themes: &[WidgetTheme], node: &mut Node) {
    // A component's or a custom widget's instance shows it too, unset (04-, 05-…-rightpanel.png), without the head's
    // Save As Theme Widget.
    if !supports(node.kind) && !matches!(node.kind, Kind::ComponentRef | Kind::CustomWidget) { return; }
    let name = themes.iter().find(|s| s.id == node.props.widget_theme).map(|s| s.name.as_str()).unwrap_or("Theme Style Unset");
    let mut chosen = node.props.widget_theme;
    // "Widget Styling" over a full-width outlined button (live captures; 05-text/01: its ink 17 under the search box,
    // the button 38 under it).
    // widgets/flutterflow/23-text/01-ajout: the title's ink 25 under the search box, semibold; the button's edge #21252A,
    // the rule 11 under it.
    ui.add_space(12.0);
    ui.label(RichText::new("Widget Styling").font(fullapp_ui::control::semibold(13.5)).color(TEXT));
    ui.add_space(8.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT },
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0x21, 0x25, 0x2A)), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, name, egui::FontId::new(13.0, crate::render::bold_family()), TEXT);
    let styles: Vec<(u64, String)> = themes.iter().filter(|s| s.kind == node.kind).map(|s| (s.id, s.name.clone())).collect();
    if let Some(picked) = styles_popup(ui, &response, rect, &styles, chosen) { chosen = picked; }
    ui.add_space(2.0);
    ui.separator();
    // A section right under it (Visibility: 50-progressbar, 46-transform/01) has its head 21 under the rule, as under
    // any section's rule: the separator's own spacing taken back.
    // So does every widget's (34-calendar, 28-button, 35-toggleicon/01) but Text's, whose Text field follows.
    if node.kind != Kind::Text { ui.add_space(-10.0); }
    if chosen != node.props.widget_theme {
        if let Some(style) = themes.iter().find(|s| s.id == chosen) { apply(style, node); }
        else { node.props.widget_theme = 0; }
    }
}

fn token(ui: &mut Ui, project: &Project, key: &setting::Rows, value: &mut f32, all: Option<&mut [f32; 4]>) {
    let rows = key.rows(project);
    let mut selected = None;
    ui.menu_button("Tokens", |ui| {
        for row in rows {
            if let (Some(name), Some(v)) = (row.first(), row.get(1).and_then(|s| s.parse::<f32>().ok()).filter(|v| v.is_finite() && *v >= 0.0)) {
                if ui.button(format!("{name}  ·  {v}")).clicked() { selected = Some(v); ui.close(); }
            }
        }
        if selected.is_none() { ui.label(RichText::new("Manage tokens in Theme.").size(11.0).color(MUTED)); }
    });
    if let Some(v) = selected { *value = v.min(200.0); if let Some(padding) = all { *padding = [*value; 4]; } }
}

fn controls(ui: &mut Ui, project: &Project, style: &mut WidgetTheme) {
    let p = &mut style.props;
    ui.label(RichText::new("Button Text / Typography").strong());
    ui.label("Preview text");
    ui.add(egui::TextEdit::singleline(p.text_mut()).desired_width(f32::INFINITY));
    egui::ComboBox::from_id_salt("theme_text_style").selected_text(p.style()).width(ui.available_width()).show_ui(ui, |ui| {
        for s in &project.theme.styles { ui.selectable_value(p.style_mut(), s.name.clone(), &s.name); }
    });
    ui.horizontal(|ui| {
        ui.label("Font size"); ui.add(egui::DragValue::new(p.font_size_mut()).range(0.0..=120.0));
        ui.checkbox(p.bold_mut(), "Bold");
    });
    ui.label(RichText::new("0 uses the theme text size").size(11.0).color(MUTED));
    ui.label("Text Color");
    crate::editor::property::color_field(ui, "style_text_color", p.color_mut(), &project.theme, true);
    ui.separator();
    ui.label(RichText::new("Fill & Border").strong());
    crate::editor::property::color_field(ui, "style_fill", p.fill_mut(), &project.theme, true);
    ui.checkbox(p.gradient_mut(), "Gradient");
    if p.gradient() { crate::editor::property::color_field(ui, "style_gradient", p.gradient_to_mut(), &project.theme, false); }
    ui.horizontal(|ui| {
        ui.label("Corner radius"); ui.add(egui::DragValue::new(p.radius_mut()).range(0.0..=200.0));
        token(ui, project, &setting::theme::RADII, p.radius_mut(), None);
    });
    crate::editor::property::color_field(ui, "style_border", p.border_color_mut(), &project.theme, true);
    ui.horizontal(|ui| { ui.label("Border width"); ui.add(egui::DragValue::new(p.border_width_mut()).range(0.0..=20.0)); });
    ui.separator();
    ui.label(RichText::new("Shadows").strong());
    ui.horizontal(|ui| {
        ui.label("Elevation"); ui.add(egui::DragValue::new(p.elevation_mut()).range(0.0..=24.0));
        token(ui, project, &setting::theme::SHADOWS, p.elevation_mut(), None);
    });
    ui.separator();
    ui.label(RichText::new("Padding").strong());
    for (i, name) in ["Left", "Top", "Right", "Bottom"].into_iter().enumerate() {
        ui.horizontal(|ui| { ui.add_sized([65.0, 24.0], egui::Label::new(name)); ui.add(egui::DragValue::new(&mut p.padding[i]).range(0.0..=200.0)); });
    }
    let mut all = p.padding[0];
    token(ui, project, &setting::theme::SPACING, &mut all, Some(&mut p.padding));
}

pub fn editor(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    let Some(mut draft) = schema.theme_editor.take() else { return };
    let mut save_clicked = false;
    let mut cancel = false;
    let w = (ctx.content_rect().width() - 96.0).clamp(700.0, 1200.0);
    let h = (ctx.content_rect().height() - 100.0).clamp(430.0, 780.0);
    let error = name_error(&editor.project, &draft);
    egui::Modal::new(egui::Id::new("theme_widget_editor")).show(ctx, |ui| {
        ui.set_width(w);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Create Themed").size(22.0).strong());
            ui.label(RichText::new(draft.kind.label()).color(YELLOW));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(error.is_none(), egui::Button::new("Save").fill(ACCENT)).clicked() { save_clicked = true; }
                if ui.button("Cancel").clicked() { cancel = true; }
            });
        });
        ui.add(egui::TextEdit::singleline(&mut draft.name).desired_width(300.0).hint_text("Theme name"));
        if let Some(error) = name_error(&editor.project, &draft) { ui.label(RichText::new(error).color(RED)); }
        ui.label(RichText::new("Save updates all widgets linked to this style.").size(12.0).color(MUTED));
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            let preview_w = w - 330.0;
            ui.allocate_ui_with_layout(vec2(preview_w, h - 110.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.horizontal(|ui| { ui.label("Preview"); ui.checkbox(&mut schema.theme_preview_dark, "Dark mode"); });
                let (r, _) = ui.allocate_exact_size(vec2(preview_w, h - 146.0), egui::Sense::hover());
                let dark = schema.theme_preview_dark;
                ui.painter().rect_filled(r, 8.0, crate::render::c32(editor.project.theme.color("Primary Background", dark)));
                let rt = crate::render::Runtime::from_project(&editor.project);
                let mut renderer = crate::render::Renderer::new(&editor.project, &rt, ui.painter().with_clip_rect(r), dark, 1.0, false, editor.time);
                renderer.viewport = r.size();
                let mut node = Node::new(draft.kind);
                node.props = draft.props.clone();
                if matches!(node.kind, Kind::Container | Kind::Card) {
                    node.props.width_mode = SizeMode::Fixed; node.props.width = 220.0;
                    node.props.height_mode = SizeMode::Fixed; node.props.height = 120.0;
                    node.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Theme preview".into()));
                }
                let size = renderer.size(&node, preview_w - 48.0, r.height() - 48.0);
                renderer.draw(&node, egui::Rect::from_center_size(r.center(), size), 0);
            });
            ui.allocate_ui_with_layout(vec2(312.0, h - 110.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(312.0);
                egui::ScrollArea::vertical().id_salt("theme_widget_properties").max_height(h - 110.0).show(ui, |ui| controls(ui, &editor.project, &mut draft));
            });
        });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { cancel = true; }
    if save_clicked {
        match save(editor.project.scope(), draft.clone()) {
            Ok(count) => editor.toast(format!("Theme saved · {count} linked widgets updated")),
            Err(error) => { editor.toast(error); schema.theme_editor = Some(draft); }
        }
    } else if !cancel { schema.theme_editor = Some(draft); }
}

#[cfg(test)]
mod tests {
    use crate::editor::property::inspector::Fresh;
    use super::*;

    #[test]
    fn shared_theme_updates_pages_and_components_without_changing_content_or_actions() {
        let mut p = Project::blank("Themes");
        let mut style = create(&p, Kind::Button);
        *style.props.radius_mut() = 24.0;
        let mut node = Node::new(Kind::Button).with(|p| { *p.text_mut() = "Checkout".into(); p.width = 300.0; });
        node.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        apply(&style, &mut node);
        let comp = Component { id: new_id(), name: "Shared".into(), root: node.cloned_fresh() };
        p.components.push(comp);
        p.pages[0].root.children.push(node);
        *style.props.radius_mut() = 32.0;
        *style.props.text_mut() = "Preview only".into();
        assert_eq!(save(&mut p, style.clone()), Ok(2));
        let n = &p.pages[0].root.children[0];
        assert_eq!(n.props.radius(), 32.0);
        assert_eq!(n.props.text(), "Checkout");
        assert_eq!(n.props.width, 300.0);
        assert_eq!(n.flows[0].actions, vec![Action::NavigateBack]);
        let json = serde_json::to_string(&p).unwrap();
        let mut restored: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, p);
        remove(&mut restored, style.id);
        assert_eq!(restored.pages[0].root.children[0].props.widget_theme, 0);
        assert_eq!(restored.pages[0].root.children[0].props.radius(), 32.0);
        assert!(restored.theme.widgets.is_empty());
    }

    #[test]
    fn theme_names_are_unique_and_old_projects_keep_loading() {
        let mut p = Project::blank("Themes");
        let style = create(&p, Kind::Button);
        save(&mut p, style.clone()).unwrap();
        let mut duplicate = style.clone(); duplicate.id = new_id();
        assert!(save(&mut p, duplicate).is_err());
        assert_ne!(create(&p, Kind::Button).name, style.name);
        let mut old = serde_json::to_value(p).unwrap();
        old["theme"].as_object_mut().unwrap().remove("widgets");
        old.as_object_mut().unwrap().remove("test_parameters");
        let p: Project = serde_json::from_value(old).unwrap();
        assert!(p.theme.widgets.is_empty());
        assert!(p.test_parameters.is_empty());
    }

    #[test]
    fn style_editor_save_and_cancel_work_at_both_viewport_sizes() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            let mut draft = create(&app.project, Kind::Button);
            *draft.props.radius_mut() = 26.0;
            app.schema.theme_editor = Some(draft.clone());
            crate::gate::audit::ui_test::click(&ctx, &mut app, size, "Cancel");
            assert!(app.schema.theme_editor.is_none());
            assert!(app.project.theme.widgets.is_empty());
            app.schema.theme_editor = Some(draft.clone());
            crate::gate::audit::ui_test::click(&ctx, &mut app, size, "Save");
            assert!(app.schema.theme_editor.is_none());
            assert_eq!(app.project.theme.widgets[0].props.radius(), 26.0);
            assert_eq!(app.project.theme.widgets[0].name, draft.name);
        }
    }
}

/// The list under « Theme Style Unset » (05-text/18-theme-style-clic): « Search widget styles... » focused, the widget
/// styles of the kind (Unset first), or « No Widget Styling » with its picture, its note and « + Create Widget Style »
/// (it opens the Theme panel's widgets). The style picked.
fn styles_popup(ui: &mut Ui, button: &egui::Response, anchor: egui::Rect, styles: &[(u64, String)], chosen: u64) -> Option<u64> {
    use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind};
    let id = Id::new("widget-styles-popup");
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if button.clicked() { open = !open; ui.data_mut(|d| d.remove::<String>(id.with("q"))); }
    if !open { ui.data_mut(|d| d.insert_temp(id, false)); return None; }
    let mut query: String = ui.data(|d| d.get_temp(id.with("q"))).unwrap_or_default();
    let q = query.trim().to_lowercase();
    let shown: Vec<&(u64, String)> = styles.iter().filter(|(_, n)| n.to_lowercase().contains(&q)).collect();
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 6.0), vec2(anchor.width(), 385.0));
    let mut picked = None;
    let mut create = false;
    let area = egui::Area::new(id.with("area")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ui.ctx(), |ui| {
        ui.allocate_rect(rect, Sense::click());
        let p = ui.painter();
        p.rect(rect, 8, Color32::from_rgb(0x16, 0x18, 0x1B), Stroke::new(1.0, Color32::from_rgb(0x2E, 0x33, 0x3A)), StrokeKind::Inside);
        let field = Rect::from_min_size(pos2(rect.left() + 14.0, rect.top() + 9.0), vec2(rect.width() - 28.0, 32.0));
        crate::editor::property::text_panel::frame(ui, field, Color32::TRANSPARENT, true);
        ui.painter().text(pos2(field.left() + 16.0, field.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::SEARCH.to_string(), fullapp_ui::control::lucide(14.0), MUTED);
        let edit = ui.put(Rect::from_min_max(pos2(field.left() + 31.0, field.top() + 1.0), pos2(field.right() - 8.0, field.bottom() - 1.0)),
            egui::TextEdit::singleline(&mut query).id(id.with("search")).frame(false).font(FontId::proportional(14.0)).text_color(TEXT).margin(egui::Margin::ZERO)
                .vertical_align(egui::Align::Center).hint_text(RichText::new("Search widget styles...").size(14.0).color(MUTED)));
        if !ui.data(|d| d.get_temp::<bool>(id.with("focused"))).unwrap_or(false) { edit.request_focus(); ui.data_mut(|d| d.insert_temp(id.with("focused"), true)); }
        if shown.is_empty() {
            // The picture: four keys, a purple pill on a panel with a switch, a signature card.
            let c = rect.center().x;
            let p = ui.painter();
            let top = rect.top() + 93.0;
            for i in 0..4 {
                let k = Rect::from_min_size(pos2(c - 72.0 + i as f32 * 37.5, top), vec2(31.0, 31.0));
                p.rect(k, 6, Color32::from_rgb(0x2B, 0x2F, 0x35), Stroke::new(1.0, Color32::from_rgb(0x36, 0x3A, 0x41)), StrokeKind::Inside);
                p.rect_filled(Rect::from_center_size(k.center(), vec2(11.0, 11.0)), 2, Color32::from_rgb(0x4A, 0x4F, 0x56));
            }
            let panel = Rect::from_min_size(pos2(c - 82.0, top + 37.0), vec2(129.0, 56.0));
            p.rect(panel, 4, Color32::from_rgb(0x24, 0x27, 0x2C), Stroke::new(1.0, Color32::from_rgb(0x30, 0x34, 0x3A)), StrokeKind::Inside);
            p.rect_filled(Rect::from_min_size(pos2(panel.left() + 10.0, panel.bottom() - 22.0), vec2(54.0, 13.0)), 6, Color32::from_rgb(0x3A, 0x3E, 0x45));
            p.rect_filled(Rect::from_min_size(pos2(panel.right() - 35.0, panel.bottom() - 22.0), vec2(27.0, 13.0)), 6, crate::studio::ACCENT);
            let pill = Rect::from_min_size(pos2(c - 97.0, top + 28.0), vec2(73.0, 31.0));
            p.rect_filled(pill, 5, crate::studio::ACCENT);
            p.rect_filled(Rect::from_center_size(pill.center(), vec2(45.0, 10.0)), 5, Color32::WHITE);
            let card = Rect::from_min_size(pos2(c + 26.0, top + 21.0), vec2(75.0, 56.0));
            p.rect(card, 3, Color32::from_rgb(0x1F, 0x22, 0x27), Stroke::new(1.0, Color32::from_rgb(0x33, 0x37, 0x3D)), StrokeKind::Inside);
            let sig: Vec<egui::Pos2> = [(-20.0, 6.0), (-14.0, -12.0), (-10.0, 10.0), (-4.0, -4.0), (2.0, 4.0), (8.0, -8.0), (12.0, 6.0), (20.0, 2.0)].iter().map(|(x, y)| card.center() + vec2(*x, *y)).collect();
            p.add(egui::Shape::line(sig, Stroke::new(1.3, Color32::WHITE)));
            p.hline((card.center().x - 22.0)..=(card.center().x + 24.0), card.center().y + 12.0, Stroke::new(1.0, Color32::WHITE));
            p.text(pos2(c, rect.top() + 212.0), Align2::CENTER_CENTER, "No Widget Styling", FontId::new(22.0, crate::render::bold_family()), TEXT);
            p.text(pos2(c, rect.top() + 238.0), Align2::CENTER_CENTER, "Create widget styles to keep a consistent design", FontId::proportional(11.5), MUTED);
            p.text(pos2(c, rect.top() + 251.0), Align2::CENTER_CENTER, "language throughout your application.", FontId::proportional(11.5), MUTED);
            let b = Rect::from_min_size(pos2(c - 100.0, rect.top() + 305.0), vec2(200.0, 32.0));
            let br = ui.interact(b, id.with("create"), Sense::click());
            ui.painter().rect(b, 8, if br.hovered() { Color32::from_rgb(0x1E, 0x22, 0x27) } else { Color32::TRANSPARENT }, Stroke::new(1.0, Color32::from_rgb(0x2E, 0x33, 0x3A)), StrokeKind::Inside);
            ui.painter().text(pos2(b.left() + 36.0, b.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::PLUS.to_string(), fullapp_ui::control::lucide(14.0), TEXT);
            ui.painter().text(pos2(b.left() + 49.0, b.center().y), Align2::LEFT_CENTER, "Create Widget Style", FontId::proportional(14.0), TEXT);
            if br.clicked() { create = true; }
        } else {
            let list = Rect::from_min_max(pos2(rect.left() + 6.0, rect.top() + 49.0), pos2(rect.right() - 6.0, rect.bottom() - 6.0));
            let rows: Vec<(u64, &str)> = std::iter::once((0u64, "Unset")).chain(shown.iter().map(|(i, n)| (*i, n.as_str()))).collect();
            for (k, (sid, name)) in rows.iter().enumerate() {
                let r = Rect::from_min_size(pos2(list.left(), list.top() + k as f32 * 30.0), vec2(list.width(), 30.0));
                if r.bottom() > list.bottom() { break; }
                let resp = ui.interact(r, id.with(("row", k)), Sense::click());
                if resp.hovered() || *sid == chosen { ui.painter().rect_filled(r, 6, Color32::from_rgb(0x24, 0x28, 0x2D)); }
                ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, *name, FontId::proportional(13.0), TEXT);
                if resp.clicked() { picked = Some(*sid); }
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id.with("q"), query));
    if create { ui.data_mut(|d| d.insert_temp(Id::new(OPEN_THEME_WIDGETS), true)); }
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let outside = ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p));
    if picked.is_some() || create || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        open = false;
        ui.data_mut(|d| d.remove::<bool>(id.with("focused")));
    }
    ui.data_mut(|d| d.insert_temp(id, open));
    picked
}

/// « + Create Widget Style »: the panel on the right asks for the Theme panel (crate::editor::property::panel).
pub const OPEN_THEME_WIDGETS: &str = "theme-widgets-create";
