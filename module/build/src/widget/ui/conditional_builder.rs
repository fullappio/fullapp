pub(crate) use crate::widget::conditional_builder::*;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::model::{Kind, Node, VarType};
use egui::{Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ConditionalBuilder, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| panel_rows(ui, lay, ctx));
}
fn panel_rows(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx) {
    use egui::{pos2, Id, Rect};
    use super::fine::FIELD;
    let (id, vars) = (ctx.id, ctx.vars);
    let child_names: Vec<String> = ctx.children.iter().map(|c| if c.kind == Kind::PlaceholderWidget { c.children.first().map(|g| g.display_name()).unwrap_or_default() } else { c.display_name() }).collect();
    let p = &mut *ctx.props;
    let red = color(ui, Role::BuildPanelConditionError);
    let line = color(ui, Role::BuildPanelConditionLine);
    let (chip_text, chip_fill, accent) = (color(ui, Role::BuildPanelConditionChipText), color(ui, Role::BuildPanelWell), color(ui, Role::Accent));
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mut conditions = conditions(p);
    let shown_branch: usize = p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut show = shown_branch;
    let mut remove = None;
    let (x, w) = (lay.x, lay.w);
    let field_x = x + 60.0;
    let chip = |ui: &mut Ui, top: f32, text: &str, ink: Color32, fill: Color32| {
        let r = Rect::from_min_size(pos2(x, top), vec2(48.0, FIELD));
        ui.painter().rect(r, 6, fill, Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, fullapp_ui::control::semibold(11.0), ink);
        r
    };
    let branch = |ui: &mut Ui, top: f32, right: f32, index: usize| {
        let r = Rect::from_min_max(pos2(field_x, top), pos2(right, top + FIELD));
        crate::editor::property::text_panel::frame(ui, r, Color32::TRANSPARENT, false);
        let name = child_names.get(index).cloned().unwrap_or_default();
        ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, if name.is_empty() { ff("Empty") } else { name.clone() }, fullapp_ui::control::regular(13.0), if name.is_empty() { red } else { color(ui, Role::Text) });
        let pencil = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(20.0, 20.0));
        ui.painter().text(pencil.center(), Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), lucide(16.0), color(ui, Role::TextMuted));
        ui.interact(pencil, Id::new(("cb-edit", id, index)), Sense::hover()).on_hover_text(t!("build-panel-conditional-builder-edit-in-tree"));
    };
    let check = |ui: &mut Ui, cy: f32, index: usize, show: &mut usize| {
        let boxr = Rect::from_center_size(pos2(field_x + 8.0, cy), vec2(16.0, 16.0));
        let t = ui.painter().text(pos2(field_x + 24.0, cy), Align2::LEFT_CENTER, ff("Show in UI Builder"), fullapp_ui::control::regular(13.0), color(ui, Role::BuildPanelConditionCheckText));
        let on = *show == index;
        if on {
            ui.painter().rect_filled(boxr, 3, color(ui, Role::Accent));
            ui.painter().text(boxr.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHECK.to_string(), fullapp_ui::control::lucide(12.0), color(ui, Role::AccentText));
        } else {
            ui.painter().rect(boxr, 3, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::BuildPanelGridDot)), StrokeKind::Inside);
        }
        if ui.interact(boxr.union(t), Id::new(("cb-show", id, index)), Sense::click()).clicked() && !on { *show = index; }
    };
    let mut y = lay.y;
    let mut last_check = y;
    for (i, condition) in conditions.iter_mut().enumerate() {
        let label = ui.painter().text(pos2(x, y - 1.0), Align2::LEFT_TOP, if i == 0 { ff("First Condition") } else { ff("Otherwise") }, fullapp_ui::control::regular(12.0), color(ui, Role::TextMuted));
        if i > 0 {
            let trash = Rect::from_center_size(pos2(x + w - 41.0, label.center().y), vec2(20.0, 20.0));
            ui.painter().text(trash.center(), Align2::CENTER_CENTER, '\u{e18d}'.to_string(), lucide(14.0), red);
            if ui.interact(trash, Id::new(("cb-delete", id, i)), Sense::click()).on_hover_text(t!("build-panel-conditional-builder-delete-condition")).clicked() { remove = Some(i); }
        }
        let top = y + 22.0;
        let c = chip(ui, top, &if i == 0 { ff("IF") } else { ff("ELSE IF") }, chip_text, chip_fill);
        let field = Rect::from_min_max(pos2(field_x, top), pos2(x + w - 33.0, top + FIELD));
        let shown = if condition.is_empty() { ff("Unset") } else { condition.clone() };
        let cid = Id::new(("cb-cond", id, i));
        let resp = ui.interact(field, cid, Sense::click());
        crate::editor::property::text_panel::frame(ui, field, Color32::TRANSPARENT, false);
        ui.painter().text(pos2(field.left() + 12.0, field.center().y), Align2::LEFT_CENTER, &shown, fullapp_ui::control::regular(13.0), if condition.is_empty() { red } else { color(ui, Role::Text) });
        egui::Popup::menu(&resp).show(|ui| {
            let booleans: Vec<&String> = vars.iter().filter(|(_, t)| *t == VarType::Boolean).map(|(v, _)| v).collect();
            if booleans.is_empty() { let tint = color(ui, Role::TextMuted); ui.label(RichText::new(t!("build-panel-conditional-builder-no-boolean")).color(tint).size(12.0)); }
            for v in booleans { if ui.selectable_label(*condition == *v, v).clicked() { *condition = v.clone(); ui.close(); } }
            if !condition.is_empty() && ui.button(t!("build-panel-conditional-builder-clear-condition")).clicked() { condition.clear(); ui.close(); }
        });
        let menu = Rect::from_center_size(pos2(x + w - 10.0, top + 34.0), vec2(20.0, 20.0));
        ui.painter().text(menu.center(), Align2::CENTER_CENTER, '\u{e115}'.to_string(), lucide(16.0), color(ui, Role::TextMuted));
        let menu_resp = ui.interact(menu, Id::new(("cb-menu", id, i)), Sense::click());
        egui::Popup::menu(&menu_resp).show(|ui| {
            if ui.button(t!("build-panel-conditional-builder-clear-condition")).clicked() { condition.clear(); ui.close(); }
            if i > 0 && ui.button(t!("build-panel-conditional-builder-delete-condition")).clicked() { remove = Some(i); ui.close(); }
        });
        let then = chip(ui, top + 38.0, &ff("THEN"), accent, chip_fill);
        branch(ui, top + 38.0, x + w - 33.0, i);
        ui.painter().vline(c.center().x, c.bottom()..=then.top(), Stroke::new(1.0, line));
        last_check = top + 86.0;
        check(ui, last_check, i, &mut show);
        ui.painter().vline(c.center().x, then.bottom()..=last_check + 42.0, Stroke::new(1.0, line));
        y = last_check + 31.0;
    }
    let plus_y = last_check + 42.0;
    ui.painter().hline(x..=x + w, plus_y, Stroke::new(1.0, color(ui, Role::BuildPanelConditionRule)));
    let plus = Rect::from_center_size(pos2(x + 23.5, plus_y), vec2(27.0, 27.0));
    ui.painter().vline(plus.center().x, plus_y..=plus_y + 26.0, Stroke::new(1.0, line));
    ui.painter().circle(plus.center(), 13.5, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::BuildPanelConditionPlusEdge)));
    let pc = plus.center();
    ui.painter().line_segment([pc - vec2(6.0, 0.0), pc + vec2(6.0, 0.0)], Stroke::new(2.0, color(ui, Role::Text)));
    ui.painter().line_segment([pc - vec2(0.0, 6.0), pc + vec2(0.0, 6.0)], Stroke::new(2.0, color(ui, Role::Text)));
    let add = ui.interact(plus, Id::new(("cb-add", id)), Sense::click()).on_hover_text(t!("build-panel-conditional-builder-add-condition")).clicked();
    let else_top = plus_y + 26.0;
    let else_index = else_branch(conditions.len(), child_names.len());
    chip(ui, else_top, &ff("ELSE"), chip_text, chip_fill);
    branch(ui, else_top, x + w, else_index);
    check(ui, else_top + 48.0, else_index, &mut show);
    lay.y = else_top + 48.0 + 15.0 + super::fine::AFTER;
    lay.first = false;
    if let Some(i) = remove { conditions.remove(i); p.spec.insert("cb_remove".into(), i.to_string()); if show >= i && show > 0 { show -= 1; } }
    if add { conditions.push(String::new()); p.spec.insert("cb_add".into(), "1".into()); show = conditions.len() - 1; }
    *p.label_mut() = conditions.first().cloned().unwrap_or_default();
    let extra: Vec<String> = conditions.iter().skip(1).cloned().collect();
    if extra.is_empty() { p.spec.remove("else_if"); } else { p.spec.insert("else_if".into(), extra.join("\n")); }
    if show == 0 { p.spec.remove("cb_show"); } else { p.spec.insert("cb_show".into(), show.to_string()); }
    let branches = conditions.len() + 1;
    if p.spec.get("cb_branches").and_then(|v| v.parse::<usize>().ok()).unwrap_or(2) != branches {
        p.spec.insert("cb_branches".into(), branches.to_string());
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::reserved::{self, Dim};
    let p = &n.props;
    let builder = cx.mode == crate::render::layout::Mode::Builder;
    let index = if builder {
        p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0)
    } else {
        let conditions = conditions(p);
        let holds = |name: &str| {
            let v = cx.rt.app_state.get(name).map(|s| s.as_str()).unwrap_or("false");
            !(v == "false" || v == "0" || v.is_empty())
        };
        conditions.iter().position(|c| c.is_empty() || holds(c)).unwrap_or_else(|| else_branch(conditions.len(), n.children.len()))
    };
    match n.children.get(index) {
        Some(c) if builder && c.kind == Kind::PlaceholderWidget && c.children.is_empty() => {
            let line = crate::render::layout::compose::single(&mut cx.tree, crate::render::layout::prim::Prim::Custom(std::rc::Rc::new(reserved::RuleBox { w: Dim::Max, h: Dim::Fixed(40.0) })), None, "RenderBox");
            reserved::painted(cx, n, line, index.min(255) as u8)
        }
        Some(c) => {
            let c = c.clone();
            cx.child(&c)
        }
        None => crate::render::layout::compose::sized_box(&mut cx.tree, None, None, None),
    }
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ConditionalBuilder).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::conditional_builder::SPEC.props.len());
        assert_eq!((&props["condition"]["default"], &props["elseIfConditions"]["default"], &props["shownBranch"]["default"]), (&json!(""), &Value::Null, &Value::Null));
        assert_eq!(props["elseIfConditions"]["type"], json!("object"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Builder");
        let mut builder = Node::new(Kind::ConditionalBuilder);
        let id = builder.id;
        builder.children = ["Yes", "Maybe", "No"].iter().map(|t| { let mut c = Node::new(Kind::Text); *c.props.text_mut() = (*t).into(); c }).collect();
        p.pages[0].root.children.push(builder);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "condition": "flag", "elseIfConditions": ["ready"], "shownBranch": 2 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("][flag ? 0 : ready ? 1 : 2],\n") && code.contains("Text('Maybe',"), "{code}");
        let node = p.pages[0].root.find(id).unwrap();
        assert_eq!((node.props.label().as_str(), node.props.spec.get("else_if").map(String::as_str), node.props.spec.get("cb_show").map(String::as_str)), ("flag", Some("ready"), Some("2")));
        let view = crate::ai::builder::compact_node(node);
        assert_eq!((&view["props"]["condition"], &view["props"]["elseIfConditions"], &view["props"]["shownBranch"]), (&json!("flag"), &json!(["ready"]), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("label"), "{view}");
        set(&mut p, json!({ "condition": "", "elseIfConditions": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("][0],\n"));
        let e = set(&mut p, json!({ "elseIfConditions": "ready" })).unwrap_err();
        assert!(e.contains("\"elseIfConditions\" can't be \"ready\""), "{e}");
    }

    #[test]
    fn selecting_a_builder_keeps_its_extra_children() {
        use crate::studio::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut p = Project::blank("Builder");
        let mut builder = Node::new(Kind::ConditionalBuilder);
        *builder.props.label_mut() = "flag".into();
        builder.children = ["Then", "Extra", "Else"].iter().map(|t| { let mut c = Node::new(Kind::Text); *c.props.text_mut() = (*t).into(); c }).collect();
        let id = builder.id;
        p.pages[0].root.children.push(builder);
        app.open_project(p, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..3 { crate::gate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 2000.0], vec![]); }
        let node = app.project.pages[0].root.find(id).unwrap();
        let texts: Vec<&str> = node.children.iter().map(|c| c.props.text().as_str()).collect();
        assert_eq!(texts, ["Then", "Extra", "Else"]);
        let code = crate::export::codegen::widgets_page_file(&app.project, &app.project.pages[0]).text;
        assert!(code.contains("Text('Then',") && code.contains("Text('Else',") && !code.contains("Text('Extra',"), "{code}");
    }

    #[test]
    fn extra_children_stay_before_else() {
        let mut n = Node::new(Kind::ConditionalBuilder);
        n.children = ["If", "Extra", "Else"].iter().map(|t| { let mut c = Node::new(Kind::Text); *c.props.text_mut() = (*t).into(); c }).collect();
        n.props.spec.insert("cb_branches".into(), "2".into());
        super::fit_branches(&mut n);
        let texts = |n: &Node| n.children.iter().map(|c| if c.kind == Kind::PlaceholderWidget { "_".to_string() } else { c.props.text().clone() }).collect::<Vec<_>>();
        assert_eq!(texts(&n), ["If", "Extra", "Else"]);
        n.props.spec.insert("cb_branches".into(), "3".into());
        n.props.spec.insert("cb_add".into(), "1".into());
        super::fit_branches(&mut n);
        assert_eq!(texts(&n), ["If", "_", "Extra", "Else"]);
        assert!(!n.props.spec.contains_key("cb_add"));
        n.props.spec.insert("cb_branches".into(), "2".into());
        n.props.spec.insert("cb_remove".into(), "1".into());
        super::fit_branches(&mut n);
        assert_eq!(texts(&n), ["If", "Extra", "Else"]);
        assert_eq!((super::else_branch(1, 3), super::else_branch(1, 2), super::else_branch(2, 2)), (2, 1, 2));
    }

    #[test]
    fn the_branches_follow_the_conditions() {
        let mut n = Node::new(Kind::ConditionalBuilder);
        n.children = ["If", "Else"].iter().map(|t| { let mut c = Node::new(Kind::Text); *c.props.text_mut() = (*t).into(); c }).collect();
        n.props.spec.insert("cb_branches".into(), "3".into());
        super::fit_branches(&mut n);
        let kinds: Vec<Kind> = n.children.iter().map(|c| c.kind).collect();
        assert_eq!(kinds, [Kind::Text, Kind::PlaceholderWidget, Kind::Text]);
        n.props.spec.insert("cb_branches".into(), "2".into());
        n.props.spec.insert("cb_remove".into(), "0".into());
        super::fit_branches(&mut n);
        assert_eq!((n.children[0].kind, n.children[1].props.text().as_str()), (Kind::PlaceholderWidget, "Else"));
        assert!(!n.props.spec.contains_key("cb_remove"));
    }
}
