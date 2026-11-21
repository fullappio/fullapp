//! Named widget themes and the visual style editor, following captures 355–356.
use crate::{app::*, model::*};
use egui::{vec2, RichText, Ui};

// The widgets whose name row carries "Save As Theme Widget" on the live captures
// (evidence/original-screens20261113/right/head_buttons.json and the panels).
const KINDS: [Kind; 34] = [Kind::Divider, Kind::VerticalDivider, Kind::Button, Kind::Text, Kind::TextField, Kind::Card, Kind::Container, Kind::Icon, Kind::ChoiceChips,
    Kind::IconButton, Kind::Checkbox, Kind::CheckboxGroup, Kind::CheckboxListTile, Kind::Switch, Kind::SwitchListTile, Kind::DropDown,
    Kind::Slider, Kind::RadioButton, Kind::RatingBar, Kind::CountController, Kind::PinCode, Kind::ProgressBar, Kind::ToggleIcon,
    Kind::ListTile, Kind::Badge, Kind::Calendar, Kind::Timer, Kind::Tooltip, Kind::AudioPlayer, Kind::Transform, Kind::Signature,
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
    let base = format!("{}Theme", crate::codegen::camel(kind.label()));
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

pub fn panel(app: &mut FlowApp, ui: &mut Ui) {
    egui::CollapsingHeader::new(RichText::new(format!("Theme widgets  {}", app.project.theme.widgets.len())).strong())
        .default_open(app.theme_tab == 2).show(ui, |ui| {
            ui.menu_button("+ Create theme widget", |ui| {
                for kind in KINDS {
                    if ui.button(kind.label()).clicked() {
                        app.schema.theme_editor = Some(create(&app.project, kind));
                        ui.close();
                    }
                }
            });
            if app.project.theme.widgets.is_empty() {
                ui.label(RichText::new("Create a shared style, then apply it in the widget inspector.").size(12.0).color(MUTED));
            }
            let mut delete = None;
            for style in app.project.theme.widgets.clone() {
                ui.push_id(style.id, |ui| {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 90.0).max(70.0);
                        if ui.add_sized([width, 28.0], egui::Button::new(&style.name).truncate()).clicked() {
                            app.schema.theme_editor = Some(style.clone());
                        }
                        ui.label(RichText::new(style.kind.label()).color(MUTED).size(11.0));
                        if ui.small_button("×").on_hover_text("Delete theme; keep the appearance of linked widgets").clicked() { delete = Some(style.id); }
                    });
                });
            }
            if let Some(id) = delete { remove(&mut app.project, id); }
        });
}

/// The inspector uses the same style application as the editor's Save action.
pub fn selector(ui: &mut Ui, themes: &[WidgetTheme], node: &mut Node) {
    // A component's or a custom widget's instance shows it too, unset (04-, 05-…-rightpanel.png), without the head's
    // Save As Theme Widget.
    if !supports(node.kind) && !matches!(node.kind, Kind::ComponentRef | Kind::CustomWidget) { return; }
    let name = themes.iter().find(|s| s.id == node.props.widget_theme).map(|s| s.name.as_str()).unwrap_or("Theme Style Unset");
    let mut chosen = node.props.widget_theme;
    // "Widget Styling" over a full-width outlined button (live captures).
    ui.label(RichText::new("Widget Styling").font(egui::FontId::new(13.5, crate::render::bold_family())).color(TEXT));
    ui.add_space(8.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT },
        egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, name, egui::FontId::new(13.0, crate::render::bold_family()), TEXT);
    egui::Popup::menu(&response).show(|ui| {
        ui.set_min_width(rect.width() - 12.0);
        ui.selectable_value(&mut chosen, 0, "Unset");
        let mut any = false;
        for style in themes.iter().filter(|s| s.kind == node.kind) { any = true; ui.selectable_value(&mut chosen, style.id, &style.name); }
        if !any { ui.label(RichText::new("Add theme widgets in the Theme panel.").size(11.5).color(MUTED)); }
    });
    ui.add_space(2.0);
    ui.separator();
    if chosen != node.props.widget_theme {
        if let Some(style) = themes.iter().find(|s| s.id == chosen) { apply(style, node); }
        else { node.props.widget_theme = 0; }
    }
}

fn token(ui: &mut Ui, project: &Project, key: &str, value: &mut f32, all: Option<&mut [f32; 4]>) {
    let rows = crate::settings::rows(project, key);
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
    crate::right::color_field(ui, "style_text_color", p.color_mut(), &project.theme, true);
    ui.separator();
    ui.label(RichText::new("Fill & Border").strong());
    crate::right::color_field(ui, "style_fill", p.fill_mut(), &project.theme, true);
    ui.checkbox(p.gradient_mut(), "Gradient");
    if p.gradient() { crate::right::color_field(ui, "style_gradient", p.gradient_to_mut(), &project.theme, false); }
    ui.horizontal(|ui| {
        ui.label("Corner radius"); ui.add(egui::DragValue::new(p.radius_mut()).range(0.0..=200.0));
        token(ui, project, "theme.radii", p.radius_mut(), None);
    });
    crate::right::color_field(ui, "style_border", p.border_color_mut(), &project.theme, true);
    ui.horizontal(|ui| { ui.label("Border width"); ui.add(egui::DragValue::new(p.border_width_mut()).range(0.0..=20.0)); });
    ui.separator();
    ui.label(RichText::new("Shadows").strong());
    ui.horizontal(|ui| {
        ui.label("Elevation"); ui.add(egui::DragValue::new(p.elevation_mut()).range(0.0..=24.0));
        token(ui, project, "theme.shadows", p.elevation_mut(), None);
    });
    ui.separator();
    ui.label(RichText::new("Padding").strong());
    for (i, name) in ["Left", "Top", "Right", "Bottom"].into_iter().enumerate() {
        ui.horizontal(|ui| { ui.add_sized([65.0, 24.0], egui::Label::new(name)); ui.add(egui::DragValue::new(&mut p.padding[i]).range(0.0..=200.0)); });
    }
    let mut all = p.padding[0];
    token(ui, project, "theme.spacing", &mut all, Some(&mut p.padding));
}

pub fn editor(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(mut draft) = app.schema.theme_editor.take() else { return };
    let mut save_clicked = false;
    let mut cancel = false;
    let w = (ctx.content_rect().width() - 96.0).clamp(700.0, 1200.0);
    let h = (ctx.content_rect().height() - 100.0).clamp(430.0, 780.0);
    let error = name_error(&app.project, &draft);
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
        if let Some(error) = name_error(&app.project, &draft) { ui.label(RichText::new(error).color(RED)); }
        ui.label(RichText::new("Save updates all widgets linked to this style.").size(12.0).color(MUTED));
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            let preview_w = w - 330.0;
            ui.allocate_ui_with_layout(vec2(preview_w, h - 110.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.horizontal(|ui| { ui.label("Preview"); ui.checkbox(&mut app.schema.theme_preview_dark, "Dark mode"); });
                let (r, _) = ui.allocate_exact_size(vec2(preview_w, h - 146.0), egui::Sense::hover());
                let dark = app.schema.theme_preview_dark;
                ui.painter().rect_filled(r, 8.0, crate::render::c32(app.project.theme.color("Primary Background", dark)));
                let rt = crate::render::Runtime::from_project(&app.project);
                let mut renderer = crate::render::Renderer::new(&app.project, &rt, ui.painter().with_clip_rect(r), dark, 1.0, false, app.time);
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
                egui::ScrollArea::vertical().id_salt("theme_widget_properties").max_height(h - 110.0).show(ui, |ui| controls(ui, &app.project, &mut draft));
            });
        });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { cancel = true; }
    if save_clicked {
        match save(&mut app.project, draft.clone()) {
            Ok(count) => app.toast(format!("Theme saved · {count} linked widgets updated")),
            Err(error) => { app.toast(error); app.schema.theme_editor = Some(draft); }
        }
    } else if !cancel { app.schema.theme_editor = Some(draft); }
}

#[cfg(test)]
mod tests {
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
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut draft = create(&app.project, Kind::Button);
            *draft.props.radius_mut() = 26.0;
            app.schema.theme_editor = Some(draft.clone());
            crate::audit::ui_test::click(&ctx, &mut app, size, "Cancel");
            assert!(app.schema.theme_editor.is_none());
            assert!(app.project.theme.widgets.is_empty());
            app.schema.theme_editor = Some(draft.clone());
            crate::audit::ui_test::click(&ctx, &mut app, size, "Save");
            assert!(app.schema.theme_editor.is_none());
            assert_eq!(app.project.theme.widgets[0].props.radius(), 26.0);
            assert_eq!(app.project.theme.widgets[0].name, draft.name);
        }
    }
}
