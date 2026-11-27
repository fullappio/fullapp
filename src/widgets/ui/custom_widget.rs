pub(crate) use crate::widgets::custom_widget::*;
use crate::app::{MUTED, RED};
use crate::model::{Node, Trigger};
use egui::{RichText, Ui};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widgets::ui::WidgetUi = crate::widgets::ui::WidgetUi { kind: crate::model::Kind::CustomWidget, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 3] = [Row::Editor(Editor::Size), Row::Editor(Editor::Custom(panel)), Row::Editor(Editor::Custom(enforce))];
static SECTIONS: [Section; 0] = [];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, sources) = (ctx.id, ctx.custom_code);
    let Some(file) = sources.iter().find(|f| f.category == "Widgets" && f.name == *ctx.props.custom_name()) else {
        let p = &mut *ctx.props;
        egui::ComboBox::from_id_salt(("custom_widget", id)).selected_text(p.custom_name()).show_ui(ui, |ui| {
            for file in sources.iter().filter(|f| f.category == "Widgets") { ui.selectable_value(p.custom_name_mut(), file.name.clone(), &file.name); }
        });
        ui.colored_label(RED, "Missing custom widget definition");
        return;
    };
    let choices = ctx.choices;
    for arg in file.parameters.iter().filter(|arg| arg.ty != "Action") {
        ui.push_id(("custom_widget_parameter", arg.name.as_str()), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            let variable = crate::model::Variable { required: !arg.nullable, is_list: arg.is_list, ..crate::model::Variable::new(&arg.name, var_type(arg), "") };
            let stored = ctx.props.custom_args().get(&arg.name).cloned();
            let mut value = stored.clone().unwrap_or_default();
            let mut input = crate::bindings::Input { ty: variable.ty, value: String::new(), variable: crate::bindings::bound(&value).map(Box::new) };
            let before = input.variable.clone();
            crate::inspector::parameter_title(ui, &arg.name, &variable, &mut input, choices);
            if input.variable != before { if let Some(b) = &input.variable { value = crate::bindings::bound_value(b); } }
            let bound = crate::bindings::bound(&value);
            let named = value.strip_prefix("{{").and_then(|v| v.strip_suffix("}}")).filter(|v| !v.starts_with("var:")).map(str::to_string);
            if let Some(binding) = bound {
                let chip = crate::bindings::chip(ui, "value", crate::bindings::type_glyph(variable.ty, arg.is_list), &crate::bindings::describe(&binding), false);
                if chip.removed { value.clear(); }
            } else if let Some(name) = named {
                let chip = crate::bindings::chip(ui, "value", crate::bindings::type_glyph(variable.ty, arg.is_list), &name, false);
                if chip.removed { value.clear(); }
            } else if arg.ty == "bool" && !arg.is_list {
                let mut on = value == "true";
                if crate::right::toggle(ui, &mut on).changed() { value = on.to_string(); }
            } else if arg.ty == "Color" && !arg.is_list {
                let hex: String = value.trim_start_matches('#').chars().filter(|c| c.is_ascii_hexdigit()).collect();
                let argb = u32::from_str_radix(&hex, 16).ok().filter(|_| hex.len() == 8).or_else(|| u32::from_str_radix(&hex, 16).ok().filter(|_| hex.len() == 6).map(|v| v | 0xFF00_0000));
                let mut colour = argb.map(|v| crate::model::ColorRef::Custom([(v >> 16) as u8, (v >> 8) as u8, v as u8, (v >> 24) as u8])).unwrap_or(crate::model::ColorRef::None);
                let was = colour.clone();
                crate::right::color_chip(ui, ("custom_widget_colour", id, arg.name.as_str()), &mut colour, ctx.theme, crate::model::ColorRef::None);
                if colour != was {
                    let rgba = match &colour { crate::model::ColorRef::Custom(c) => Some(*c), crate::model::ColorRef::Theme(name) => Some(ctx.theme.color(name, false)), crate::model::ColorRef::None => None };
                    value = rgba.map(|c| format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2])).unwrap_or_default();
                }
            } else {
                ui.add(egui::TextEdit::singleline(&mut value).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center)
                    .hint_text(if arg.nullable { "Optional" } else { "" }));
            }
            if stored.as_ref() != Some(&value) && !(stored.is_none() && value.is_empty()) { ctx.props.custom_args_mut().insert(arg.name.clone(), value); }
        });
    }
    let callbacks: Vec<_> = file.parameters.iter().filter(|arg| arg.ty == "Action").collect();
    let count = callbacks.len();
    for (i, arg) in callbacks.into_iter().enumerate() {
        ui.add_space(2.0);
        ui.label(RichText::new(&arg.name).font(egui::FontId::new(13.5, crate::render::bold_family())).color(crate::app::TEXT));
        ui.add_space(4.0);
        let trigger = ctx.props.custom_args().get(&arg.name).and_then(|v| Trigger::from_label(v));
        let actions = trigger.and_then(|t| ctx.flows.iter().find(|f| f.trigger == t)).map(|f| configured(&f.actions)).unwrap_or(0);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 52.0), egui::Sense::click());
        let painter = ui.painter();
        painter.rect(rect, 8, if response.hovered() { crate::app::PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, egui::Color32::from_rgb(46, 51, 58)), egui::StrokeKind::Inside);
        painter.text(rect.left_top() + egui::vec2(12.0, 17.0), egui::Align2::LEFT_CENTER, "Open Action Flow Editor", egui::FontId::new(13.0, crate::render::bold_family()), crate::app::TEXT);
        let configured = match actions { 0 => "No actions configured".to_string(), 1 => "1 action configured".to_string(), n => format!("{n} actions configured") };
        painter.text(rect.left_top() + egui::vec2(12.0, 36.0), egui::Align2::LEFT_CENTER, configured, egui::FontId::proportional(11.5), MUTED);
        painter.text(egui::pos2(rect.right() - 18.0, rect.center().y), egui::Align2::CENTER_CENTER, "\u{e04d}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if response.clicked() {
            let trigger = trigger.unwrap_or_else(|| { let t = Trigger::callbacks(count).nth(i).unwrap_or(Trigger::OnTap); ctx.props.custom_args_mut().insert(arg.name.clone(), t.label().to_string()); t });
            ctx.open_flow = Some(trigger);
        }
        ui.add_space(6.0);
    }
}
fn enforce(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.add_space(2.0);
    let row = ui.horizontal(|ui| {
        crate::right::square_check(ui, ctx.props.enforce_custom_widget_dimensions_mut(), "Enforce Width and Height", crate::app::TEXT);
        let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, '\u{e0f9}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        ui.interact(r, ui.id().with("enforce_info"), egui::Sense::hover())
    });
    row.inner.on_hover_text("Wrap this custom widget in a Container with the specified width and height. Disable this when the widget handles its own dimensions.");
}
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved::Dim;
    use crate::model::SizeMode;
    use crate::layout::{compose, reserved};
    let p = &n.props;
    if crate::custom::find(cx.project, "Widgets", p.custom_name()).filter(|f| !f.exclude).is_none() && cx.mode == crate::layout::Mode::Exact {
        return compose::sized_box_shrink(&mut cx.tree, None);
    }
    let s = |mode: SizeMode, value: f32, key: &str, auto: f64| match mode {
        SizeMode::Fixed if p.spec.get(key).is_some_and(|u| u == "%") => Dim::Fixed((if key.starts_with('w') { cx.media.size.w } else { cx.media.size.h }) * value as f64 / 100.0),
        SizeMode::Fixed => Dim::Fixed(value as f64),
        SizeMode::Fill => Dim::Max,
        SizeMode::Auto => Dim::Fixed(auto),
    };
    let rule = reserved::RuleBox { w: s(p.width_mode, p.width, "width_unit", 220.0), h: s(p.height_mode, p.height, "height_unit", 100.0) };
    let widget = compose::single(&mut cx.tree, crate::layout::prim::Prim::Custom(std::rc::Rc::new(rule)), None, "RenderBox");
    let widget = reserved::painted(cx, n, widget, 0);
    if !p.enforce_custom_widget_dimensions() {
        return widget;
    }
    let (width, height) = reserved::dims(cx, p);
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, child: Some(widget), ..Default::default() })
}
#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CustomWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["widgetName"]["default"], &props["parameters"]["default"], &props["enforceWidthAndHeight"]["default"]), (&json!(""), &json!({}), &json!(true)));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = crate::custom::sample_project();
        let w = Node::new(Kind::CustomWidget);
        let id = w.id;
        p.pages[0].root.children.push(w);
        let set = |p: &mut crate::model::Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "widgetName": "WelcomeCard", "parameters": { "caption": "Hi there" }, "width": 120.0, "width_mode": "Fixed", "height": 40.0, "height_mode": "Fixed" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: 120.0, height: 40.0, child:\n") && code.contains("custom_widgets.WelcomeCard(width: 120.0, height: 40.0, caption: 'Hi there'),"), "{code}");
        set(&mut p, json!({ "enforceWidthAndHeight": false, "parameters": { "caption": 7 } })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("Container(width: 120.0, height: 40.0, child:") && code.contains("custom_widgets.WelcomeCard(width: 120.0, height: 40.0, caption: '7'),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["widgetName"], &view["props"]["parameters"], &view["props"]["enforceWidthAndHeight"]), (&json!("WelcomeCard"), &json!({ "caption": "7" }), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("custom_name"), "{view}");
        set(&mut p, json!({ "widgetName": "Gone" })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(super::MISSING));
        assert!(set(&mut p, json!({ "enforceWidthAndHeight": "yes" })).is_err());
    }

    #[test]
    fn enforced_size_callbacks_and_excluded_definitions() {
        use crate::model::{Action, ActionFlow, Trigger, VarType, Variable};
        let mut p = crate::custom::sample_project();
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        let file = p.custom_code.iter_mut().find(|f| f.name == "WelcomeCard").unwrap();
        file.parameters.push(crate::custom::Parameter { name: "onClear".into(), ty: "Action".into(), ..Default::default() });
        let mut w = Node::new(Kind::CustomWidget);
        *w.props.custom_name_mut() = "WelcomeCard".into();
        w.props.custom_args_mut().insert("onClear".into(), "On Long Press".into());
        w.props.width = 50.0;
        w.props.width_mode = crate::model::SizeMode::Fixed;
        w.props.spec.insert("width_unit".into(), "%".into());
        w.props.bindings.insert("height".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value" })).unwrap());
        w.flows.push(ActionFlow { trigger: Trigger::OnLongPress, actions: vec![Action::ShowSnackBar { message: "Cleared".into(), millis: 4000 }] });
        let id = w.id;
        p.pages[0].root.children.push(w);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: MediaQuery.sizeOf(context).width * 0.50, height: (value).toDouble(), child:\n"), "{code}");
        assert!(!code.contains("onLongPress:") && code.contains("onClear: () async {"), "{code}");
        let node = p.pages[0].root.find(id).unwrap();
        assert!(super::rules(&p, node).is_empty());
        p.custom_code.iter_mut().find(|f| f.name == "WelcomeCard").unwrap().exclude = true;
        let node = p.pages[0].root.find(id).unwrap();
        assert_eq!(super::rules(&p, node), [(1, "Custom widget 'WelcomeCard' is excluded from compilation: the export leaves an empty space.".to_string())]);
    }

    #[test]
    fn selecting_a_custom_widget_changes_nothing() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut p = crate::custom::sample_project();
        let file = p.custom_code.iter_mut().find(|f| f.name == "WelcomeCard").unwrap();
        file.parameters.push(crate::custom::Parameter { name: "subtitle".into(), ..Default::default() });
        let mut w = Node::new(Kind::CustomWidget);
        *w.props.custom_name_mut() = "WelcomeCard".into();
        let id = w.id;
        p.pages[0].root.children.push(w);
        app.open_project(p, None);
        let before = app.project.clone();
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..3 { crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 2000.0], vec![]); }
        assert_eq!(app.project.pages[0].root.find(id).unwrap().props.custom_args(), before.pages[0].root.find(id).unwrap().props.custom_args());
    }
}
