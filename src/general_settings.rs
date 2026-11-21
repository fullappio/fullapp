//! General settings transcribed from official FlutterFlow screenshots and Arcade captures.
//! Reference material is kept in evidence/general-reference.
use crate::{
    app::*,
    model::*,
    settings::{self, get, Field, Section, F},
    settings_visual::{self, Tour, TourStep},
};
use egui::{vec2, RichText, Ui};

const DOCS: &str = "https://docs.flutterflow.io/resources/projects/settings/general-settings/";

fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(MUTED).size(12.0)).wrap());
}
fn primary(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(egui::Color32::WHITE))
            .fill(ACCENT)
            .min_size(vec2(0.0, 34.0)),
    )
}
fn section(ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui)) {
    ui.add_space(16.0);
    ui.separator();
    egui::CollapsingHeader::new(RichText::new(label).strong().size(17.0))
        .id_salt(("general-section", label))
        .default_open(true)
        .show(ui, |ui| {
            ui.add_space(10.0);
            content(ui);
            ui.add_space(10.0);
        });
}
fn field(
    app: &mut FlowApp,
    ui: &mut Ui,
    key: &'static str,
    label: &'static str,
    kind: F,
    default: &'static str,
) {
    ui.push_id((key, label), |ui| match kind {
        F::Text | F::Number | F::Multi => {
            if !label.is_empty() {
                ui.label(RichText::new(label).color(MUTED).size(12.0));
            }
            let mut value = get(&app.project, key, default);
            let edit = if matches!(kind, F::Multi) {
                egui::TextEdit::multiline(&mut value)
            } else {
                egui::TextEdit::singleline(&mut value)
            };
            if ui
                .add_sized(
                    [
                        ui.available_width(),
                        if matches!(kind, F::Multi) { 80.0 } else { 34.0 },
                    ],
                    edit,
                )
                .changed()
            {
                if matches!(kind, F::Number) {
                    value.retain(|c| c.is_ascii_digit());
                }
                app.project.settings.insert(key.into(), value);
            }
        }
        F::Special("name") => {
            ui.label(RichText::new(label).color(MUTED).size(12.0));
            ui.add_sized(
                [ui.available_width(), 34.0],
                egui::TextEdit::singleline(&mut app.project.name),
            );
        }
        _ => settings::field(
            app,
            ui,
            &Field {
                key,
                label,
                kind,
                default,
                help: "",
            },
        ),
    });
    ui.add_space(10.0);
}
fn saved_field(app: &mut FlowApp, ui: &mut Ui, s: &Section, key: &str) {
    if let Some(f) = s.fields.iter().find(|f| f.key == key) {
        ui.push_id(key, |ui| settings::field(app, ui, f));
        ui.add_space(10.0);
    }
}
fn toggle(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) -> bool {
    let mut value = get(p, key, if default { "true" } else { "false" }) == "true";
    let before = value;
    ui.horizontal(|ui| {
        if ui
            .add(egui::Label::new(label).sense(egui::Sense::click()))
            .clicked()
        {
            value = !value;
        }
        crate::setup_pages::switch(ui, &mut value, label);
    });
    if value != before {
        p.settings.insert(key.into(), value.to_string());
    }
    ui.add_space(8.0);
    value
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, s: &Section) -> bool {
    let description = match s.name {
        "App Details" => "Edit your package name, initial page, and deep linking settings.",
        "App Assets" => "Manage your app's assets.",
        "Nav Bar & App Bar" => "Customize your app's Nav Bar and App Bar styling.",
        "Walkthroughs" => "Guide your users by creating app walkthroughs.",
        _ => return false,
    };
    if s.name == "App Details" { crate::app_details::page(app, ui); return true; }
    if s.name == "App Assets" { crate::app_assets::page(app, ui); return true; }
    if s.name == "Nav Bar & App Bar" { crate::nav_bar_settings::page(app, ui); return true; }
    if s.name == "Walkthroughs" { crate::walkthroughs::page(app, ui); return true; }
    crate::settings_ui::page(ui, ("general-settings", s.name), |ui| {
        let _ = description;
        crate::settings_ui::header(ui, s.name, s.group);
        details(app, ui, s);
    });
    true
}

/// A column of App Details: label (with a red asterisk when required) and a 32-high field.
fn labelled(ui: &mut Ui, width: f32, label: &str, required: bool, value: &mut String, hint: &str) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.label(RichText::new(label).size(13.0).color(MUTED));
            if required { ui.label(RichText::new("*").size(13.0).color(RED)); }
        });
        ui.add_space(2.0);
        changed = ui.add_sized([width, 32.0], egui::TextEdit::singleline(value).hint_text(hint).vertical_align(egui::Align::Center)).changed();
    });
    changed
}

/// A section of App Details: a rule, then "Title ⌄" (folds it) with optional chips.
fn details_section(ui: &mut Ui, title: &str, foldable: bool, open_default: bool, chips: &[(char, &str, &str)], content: impl FnOnce(&mut Ui)) {
    ui.add_space(20.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([egui::pos2(r.left() - 20.0, r.top()), egui::pos2(r.right() + 20.0, r.top())], egui::Stroke::new(1.0, BORDER));
    ui.add_space(12.0);
    let id = ui.make_persistent_id(("app-details-section", title));
    let mut open = !foldable || ui.data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    ui.horizontal(|ui| {
        let title_resp = ui.add(egui::Label::new(RichText::new(title).font(egui::FontId::new(15.0, crate::render::bold_family())).color(TEXT)).sense(egui::Sense::click()));
        if foldable {
            let chevron = ui.add(egui::Label::new(RichText::new(if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string())
                .font(egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into()))).color(MUTED)).sense(egui::Sense::click()));
            if title_resp.clicked() || chevron.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
        }
        for (glyph, label, url) in chips {
            let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::new(12.5, crate::render::bold_family()), TEXT);
            let (cr, resp) = ui.allocate_exact_size(vec2(galley.size().x + 34.0, 24.0), egui::Sense::click());
            ui.painter().rect(cr, 12, if resp.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
            ui.painter().text(cr.left_center() + vec2(13.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(11.5, egui::FontFamily::Name("lucide-light".into())), TEXT);
            ui.painter().galley(cr.left_center() + vec2(22.0, -galley.size().y / 2.0), galley, TEXT);
            if !url.is_empty() && resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        }
    });
    if open {
        ui.add_space(6.0);
        content(ui);
    }
}

/// A switch left of its label (the original's App Details toggles).
fn switch_row(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) -> bool {
    let mut value = get(p, key, if default { "true" } else { "false" }) == "true";
    let before = value;
    ui.horizontal(|ui| {
        crate::setup_pages::switch(ui, &mut value, label);
        if ui.add(egui::Label::new(RichText::new(label).size(14.0)).sense(egui::Sense::click())).clicked() { value = !value; }
    });
    if value != before { p.settings.insert(key.into(), value.to_string()); }
    ui.add_space(8.0);
    value
}

const COLUMN: f32 = 327.0;

fn details(app: &mut FlowApp, ui: &mut Ui, s: &Section) {
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.spacing_mut().interact_size.y = 20.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        // As FlutterFlow (7.2.41, shots/chasse-bugs/ff/C9): the name typed is checked as it is typed and kept only
        // while valid (an invalid one shows its message, and the field gets the last valid name back when left); the
        // pubspec's name follows it (`model::package_for`: "FullApp chasse bugs" → full_app_chasse_bugs).
        let draft_id = egui::Id::new("app-details-project-name");
        let mut name = ui.data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| app.project.name.clone());
        let mut error = crate::model::project_name_error(&name);
        ui.vertical(|ui| {
            if labelled(ui, COLUMN, "Project Name", true, &mut name, "") {
                error = crate::model::project_name_error(&name);
                if error.is_none() {
                    app.project.name = name.clone();
                    app.project.package_name = crate::model::package_for(&name);
                }
            }
            if let Some(error) = error { ui.label(RichText::new(error).size(12.0).color(RED)); }
        });
        // Kept while it is typed into: the field has the focus or the text differs from the project's name.
        if name != app.project.name && ui.memory(|m| m.focused().is_some()) { ui.data_mut(|d| d.insert_temp(draft_id, name)); } else { ui.data_mut(|d| d.remove::<String>(draft_id)); }
        let mut description = get(&app.project, "app.description", "");
        let rest = (ui.available_width()).max(120.0);
        if labelled(ui, rest, "Project Description", false, &mut description, "") { app.project.settings.insert("app.description".into(), description); }
    });
    details_section(ui, "App Names", false, true, &[], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let mut package = crate::model::bundle_id(&app.project);
            if labelled(ui, COLUMN, "Package Name", true, &mut package, "") { app.project.settings.insert("app.package_id".into(), package); }
            let mut display = get(&app.project, "app.display_name", "");
            if labelled(ui, COLUMN, "Display Name", false, &mut display, "") { app.project.settings.insert("app.display_name".into(), display); }
        });
        ui.add_space(12.0);
        if switch_row(&mut app.project, ui, "app.platform_names", "Use different names per platform", false) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (key, label) in [("app.android_name", "Android Display Name"), ("app.ios_name", "iOS Display Name"), ("app.web_name", "Web Display Name")] {
                    let mut value = get(&app.project, key, "");
                    if labelled(ui, COLUMN, label, false, &mut value, "") { app.project.settings.insert(key.into(), value); }
                }
            });
        }
    });
    details_section(ui, "Pinned FullApp Version", true, true, &[('\u{e05f}', "Docs", "https://docs.flutterflow.io/")], |ui| {
        ui.label(RichText::new("Pin project to specific version").size(13.0).color(MUTED));
        // The versions come from FlutterFlow's version service; unpinned is the local state.
        egui::ComboBox::from_id_salt("pinned-version").width(284.0).selected_text("Latest Version (Unpinned)").show_ui(ui, |ui| {
            let _ = ui.selectable_label(true, "Latest Version (Unpinned)");
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Upgrading a pinned project can break things. Reverting discards edits made after the upgrade.").size(13.0).color(MUTED));
    });
    details_section(ui, "Initial Page", true, true, &[], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.vertical(|ui| {
                ui.set_width(COLUMN);
                field(app, ui, "", "Entry Page", F::Special("initial_page"), "");
            });
            if get(&app.project, "auth.enabled", "false") == "true" {
                ui.vertical(|ui| { ui.set_width(COLUMN); saved_field(app, ui, s, "app.logged_in_page"); });
            }
        });
    });
    details_section(ui, "Download Settings", true, true, &[], |ui| {
        switch_row(&mut app.project, ui, "download.dart_fix", "Run \"dart fix\"", false);
        switch_row(&mut app.project, ui, "download.unused_assets", "Download Unused Project Assets", false);
    });
    details_section(ui, "Routing & Deep Linking", true, true, &[('\u{e13c}', "Tutorial", "")], |ui| {
        if switch_row(&mut app.project, ui, "routing.override_transition", "Override Default Transition", false) {
            saved_field(app, ui, s, "routing.transition");
            saved_field(app, ui, s, "routing.transition_ms");
        }
        switch_row(&mut app.project, ui, "routing.observers", "Enable Route Observers", false);
        ui.add_space(6.0);
        ui.label(RichText::new("Links that open your app on the right page, and fall back to the store or your web app when it is not installed.").size(13.0).color(MUTED));
        ui.add_space(4.0);
        let label = "Set up Dynamic Links";
        let galley = ui.painter().layout_no_wrap(label.into(), egui::FontId::proportional(14.0), TEXT);
        let (br, bresp) = ui.allocate_exact_size(vec2(galley.size().x + 50.0, 32.0), egui::Sense::click());
        ui.painter().rect(br, 8, if bresp.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
        ui.painter().text(br.left_center() + vec2(22.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e102}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), TEXT);
        ui.painter().galley(br.left_center() + vec2(38.0, -galley.size().y / 2.0), galley, TEXT);
        if bresp.clicked() {
            app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|x| x.name == "Setup" && x.group == "DYNAMIC LINKS").unwrap_or(0);
        }
        ui.add_space(12.0);
        ui.label(RichText::new("URL Scheme").size(13.0).color(MUTED));
        ui.horizontal(|ui| {
            let mut scheme = get(&app.project, "routing.scheme", "");
            if ui.add_sized([229.0, 32.0], egui::TextEdit::singleline(&mut scheme).hint_text("myapp")).changed() { app.project.settings.insert("routing.scheme".into(), scheme); }
            ui.label(RichText::new("://").color(MUTED));
            let mut host = get(&app.project, "routing.host", "");
            if ui.add_sized([229.0, 32.0], egui::TextEdit::singleline(&mut host).hint_text("myapp.com")).changed() { app.project.settings.insert("routing.host".into(), host); }
        });
        ui.add_space(12.0);
        egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::symmetric(22, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::CollapsingHeader::new(RichText::new("Advanced Route Settings").font(egui::FontId::new(14.0, crate::render::bold_family())))
                .id_salt("advanced-route-settings").default_open(false).show(ui, |ui| {
                    switch_row(&mut app.project, ui, "routing.auth_default", "Pages Require Authentication by Default", false);
                });
        });
    });
    details_section(ui, "Display Settings", true, true, &[], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let mut min = get(&app.project, "display.min_text_scale", "");
            if labelled(ui, COLUMN, "Min Text Scaling Factor", false, &mut min, "") { app.project.settings.insert("display.min_text_scale".into(), min); }
            let mut max = get(&app.project, "display.max_text_scale_factor", "");
            if labelled(ui, COLUMN, "Max Text Scaling Factor", false, &mut max, "") { app.project.settings.insert("display.max_text_scale_factor".into(), max); }
        });
        ui.add_space(14.0);
        switch_row(&mut app.project, ui, "display.persist_text_scale", "Persist Text Scaling Factor", false);
        switch_row(&mut app.project, ui, "app.text_selection", "Enable Text Selection", false);
    });
    details_section(ui, "UI Settings", true, false, &[], |ui| {
        switch_row(&mut app.project, ui, "app.component_preview", "Show Component Preview in Palette", true);
    });
    ui.add_space(12.0);
}

/// The Nav Bar's responsive visibility: all four sizes unless set (the original's default).
pub fn nav_visibility(p: &Project) -> crate::responsive::Visibility { crate::nav_bar_settings::nav_visibility(p) }

/// The nav bar component contract (App pool strings): an Integer `selectedIndex`, non-nullable; an
/// Action `onItemTapped` taking exactly one non-nullable Integer; no other required parameter and
/// no required child slot. Each problem is one of the original's messages.
pub fn nav_bar_contract(c: &Component) -> Vec<String> {
    let params = &c.root.inspector.component_parameters;
    let mut problems = Vec::new();
    match params.iter().find(|v| v.name == "selectedIndex") {
        None => problems.push("missing parameter `selectedIndex`".to_string()),
        Some(v) => {
            if v.ty != VarType::Integer || v.is_list { problems.push("parameter `selectedIndex` must be Integer".into()); }
            if !v.required { problems.push("parameter `selectedIndex` must be non-nullable".into()); }
        }
    }
    match params.iter().find(|v| v.name == "onItemTapped") {
        None => problems.push("missing parameter `onItemTapped`".to_string()),
        Some(v) if v.ty != VarType::Action => problems.push("parameter `onItemTapped` must be an Action".into()),
        Some(v) => {
            if !v.required { problems.push("parameter `onItemTapped` must be non-nullable".into()); }
            match v.action_args.as_slice() {
                [arg] => {
                    if arg.ty != VarType::Integer || arg.is_list { problems.push("parameter `onItemTapped`'s argument must be Integer".into()); }
                    if !arg.required { problems.push("parameter `onItemTapped`'s argument must be non-nullable".into()); }
                }
                _ => problems.push("parameter `onItemTapped` must take exactly one Integer argument".into()),
            }
        }
    }
    let extra: Vec<&str> = params.iter()
        .filter(|v| v.required && v.ty != VarType::ChildWidget && !matches!(v.name.as_str(), "selectedIndex" | "onItemTapped"))
        .map(|v| v.name.as_str()).collect();
    if !extra.is_empty() { problems.push(format!("extra required parameters not allowed: {}", extra.join(", "))); }
    let slots: Vec<&str> = params.iter().filter(|v| v.required && v.ty == VarType::ChildWidget).map(|v| v.name.as_str()).collect();
    if !slots.is_empty() { problems.push(format!("required child slots not allowed: {}", slots.join(", "))); }
    problems
}

/// The chosen nav bar component when the style is "Custom Nav Bar Component" and it satisfies the
/// contract.
pub fn nav_bar_component(project: &Project) -> Option<&Component> {
    if get(project, "navbar.style", "Flutter Default Nav Bar") != "Custom Nav Bar Component" { return None; }
    let id: u64 = get(project, "navbar.component", "").parse().ok()?;
    project.components.iter().find(|c| c.id == id).filter(|c| nav_bar_contract(c).is_empty())
}

/// "Create Nav Bar Component": one tab per Nav Bar page with its icon and label, `selectedIndex`
/// colouring the current tab and each tab calling `onItemTapped` with its index. The component's
/// name and the tab layout are estimated (the original's generated tree isn't captured).
pub fn create_nav_bar_component(project: &mut Project) -> Result<u64, String> {
    use crate::bindings::{Binding, Input, Source};
    let pages: Vec<(String, String)> = settings_visual::nav_pages(project).iter()
        .filter_map(|p| p.nav_item.as_ref().map(|i| (i.icon.clone(), i.label.clone()))).collect();
    if pages.is_empty() { return Err("no Nav Bar pages".into()); }
    let id = new_id();
    let mut name = "NavBar".to_string();
    let mut n = 1;
    while project.components.iter().any(|c| c.name == name) { n += 1; name = format!("NavBar{n}"); }
    let selected = settings_visual::color(project, "navbar.selected", "#4B39EF").to_srgba_unmultiplied();
    let unselected = settings_visual::color(project, "navbar.unselected", "#57636C").to_srgba_unmultiplied();
    let hex = |c: [u8; 4]| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    let tint = |i: usize| {
        let mut parameter = Binding::new(Source::ComponentParameter, "selectedIndex");
        parameter.page = Some(id);
        let mut comparison = Binding::new(Source::CustomExpression, "__comparison");
        comparison.args.insert("left".into(), Input { ty: VarType::Integer, value: "0".into(), variable: Some(Box::new(parameter)) });
        comparison.args.insert("operator".into(), Input::literal(VarType::String, "=="));
        comparison.args.insert("right".into(), Input::literal(VarType::Integer, i.to_string()));
        let mut conditional = Binding::new(Source::Conditional, "Conditional Value");
        conditional.ty = Some(VarType::Color);
        conditional.args.insert("if0".into(), Input { ty: VarType::Boolean, value: "false".into(), variable: Some(Box::new(comparison)) });
        conditional.args.insert("then0".into(), Input::literal(VarType::Color, hex(selected)));
        conditional.args.insert("else".into(), Input::literal(VarType::Color, hex(unselected)));
        conditional
    };
    let tabs: Vec<Node> = pages.iter().enumerate().map(|(i, (icon, label))| {
        let mut call = crate::actions::new_call(crate::actions::def("execute_callback").expect("execute_callback"));
        call.params.insert("name".into(), "onItemTapped".into());
        call.params.insert("arg:index".into(), i.to_string());
        let mut icon_node = Node::new(Kind::Icon).with(|p| { *p.icon_mut() = icon.clone(); *p.icon_size_mut() = 24.0; });
        icon_node.props.bindings.insert("color".into(), tint(i));
        let mut text = Node::new(Kind::Text).with(|p| { *p.text_mut() = label.clone(); *p.style_mut() = "Label Small".into(); *p.font_size_mut() = 12.0; });
        text.props.bindings.insert("color".into(), tint(i));
        // round17/navbar-tab-column.png: padding 12 / 8, not expanded, minimum size, centred.
        let mut tab = Node::new(Kind::Column).with(|p| { p.flex = 0; p.padding = [12.0, 8.0, 12.0, 8.0]; *p.main_axis_mut() = MainAxis::Center; *p.cross_axis_mut() = CrossAxis::Center; }).kids(vec![icon_node, text]);
        tab.inspector.widget_fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, "min"));
        tab.on_tap(Action::Do(call))
    }).collect();
    // round17/navbar-row.png: the Row spaces its tabs around, centred.
    let row = Node::new(Kind::Row).with(|p| { *p.main_axis_mut() = MainAxis::SpaceAround; *p.cross_axis_mut() = CrossAxis::Center; }).kids(tabs);
    let root = Node::new(Kind::Container).with(|p| { *p.fill_mut() = ColorRef::theme("Secondary Background"); p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Auto; }).kids(vec![row]);
    let mut component = Component { id, name, root };
    let mut index = Variable::new("selectedIndex", VarType::Integer, "0");
    index.required = true;
    let mut tapped = Variable::new("onItemTapped", VarType::Action, "");
    tapped.required = true;
    let mut arg = Variable::new("index", VarType::Integer, "");
    arg.required = true;
    tapped.action_args.push(arg);
    component.root.inspector.component_parameters = vec![index, tapped];
    let problems = nav_bar_contract(&component);
    if !problems.is_empty() { return Err(problems.join(", ")); }
    project.components.push(component);
    project.settings.insert("navbar.component".into(), id.to_string());
    Ok(id)
}

/// The "Custom Nav Bar Component" block of the nav bar Layout card (App pool strings).
/// Margin or padding around the nav bar component: start, top, end, bottom.
pub fn nav_component_sides(project: &Project, key: &str) -> [f32; 4] {
    let mut sides = [0.0; 4];
    for (i, v) in get(project, key, "").split(',').take(4).enumerate() {
        sides[i] = v.trim().parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0);
    }
    sides
}

/// The "Pages" card: the pages the Nav Bar shows, added from a chooser and reordered by dragging.
#[cfg(test)]
mod nav_bar_component_tests {
    use super::*;

    #[test]
    fn custom_nav_bar_component_follows_the_contract_and_exports() {
        let mut p = Project::blank("Nav Component");
        p.pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home".into() });
        let mut second = Page::new("SavedPage");
        second.nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
        p.pages.push(second);
        p.show_nav_bar = true;
        p.settings.insert("navbar.style".into(), "Custom Nav Bar Component".into());
        // An empty component breaks every rule, in the original's words.
        let empty = Component { id: new_id(), name: "Plain".into(), root: Node::new(Kind::Column) };
        assert_eq!(nav_bar_contract(&empty), ["missing parameter `selectedIndex`", "missing parameter `onItemTapped`"]);
        let mut wrong = empty.clone();
        let mut index = Variable::new("selectedIndex", VarType::String, "");
        index.required = false;
        let mut extra = Variable::new("title", VarType::String, "");
        extra.required = true;
        let mut slot = Variable::new("body", VarType::ChildWidget, "");
        slot.required = true;
        let mut tapped = Variable::new("onItemTapped", VarType::Action, "");
        tapped.action_args = vec![Variable::new("a", VarType::Integer, ""), Variable::new("b", VarType::Integer, "")];
        wrong.root.inspector.component_parameters = vec![index, tapped, extra, slot];
        assert_eq!(nav_bar_contract(&wrong), [
            "parameter `selectedIndex` must be Integer", "parameter `selectedIndex` must be non-nullable",
            "parameter `onItemTapped` must take exactly one Integer argument",
            "extra required parameters not allowed: title", "required child slots not allowed: body",
        ]);
        let id = create_nav_bar_component(&mut p).unwrap();
        assert_eq!(get(&p, "navbar.component", ""), id.to_string());
        let component = p.components.iter().find(|c| c.id == id).unwrap().clone();
        assert!(nav_bar_contract(&component).is_empty());
        assert_eq!(component.name, "NavBar");
        assert!(nav_bar_component(&p).is_some());
        let code = crate::codegen::widgets_component_file(&p, &component).text;
        assert!(code.contains("final Future Function(int index)? onItemTapped;"), "{code}");
        assert!(code.contains("await widget.onItemTapped?.call(0);"), "{code}");
        assert!(code.contains("await widget.onItemTapped?.call(1);"), "{code}");
        assert!(code.contains("widget.selectedIndex"), "{code}");
        let main = crate::codegen::main_file(&p).text;
        assert!(main.contains("NavBar(selectedIndex: tabs.keys.toList().indexOf(_currentPageName), onItemTapped: (i) async"), "{main}");
        assert!(main.contains("if (i < 0 || i >= tabs.length) return;"));
        // Outside a component Execute Callback has nothing to call.
        let call = crate::actions::new_call(crate::actions::def("execute_callback").unwrap());
        assert!(crate::actions::dart_lines(&call, &crate::codegen::Gen::new(&p))[0].starts_with("// Execute Callback"));
        // A broken choice falls back to the standard bar.
        p.settings.insert("navbar.component".into(), empty.id.to_string());
        assert!(nav_bar_component(&p).is_none());
        assert!(crate::codegen::main_file(&p).text.contains("BottomNavigationBar("));
    }
}
