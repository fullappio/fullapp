//! ConditionalBuilder in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): IF a Boolean variable THEN the
//! first branch, Else If … the next ones, ELSE the last: one child per condition, then the ELSE child (two empty slots
//! on a new one, extra::default_children). Exported as a list of the branches with the one picked: `[…][flag ? 0 : 1]`
//! (`dart::Call::picked`). The panel keeps one child per branch (`fit_branches`, called by right.rs once the panel is
//! drawn): a new Else If gets an empty branch before ELSE, a deleted one takes its branch with it. ELSE is the last
//! child (`else_branch`); children beyond the branches (agent, import) sit before it, kept but neither shown nor
//! exported (drawing the panel deleted one, the child after the conditions' branches, before).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): an empty condition is `true`. Each condition is read where its
//! variable lives (`condition_dart`; every one was written `FFAppState().<name>`, a page state variable or an
//! environment value included, and the Dart didn't compile then).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, set_spec_lines, spec_lines, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps, VarType};
use crate::right::lucide_text;
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ConditionalBuilder,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    // The branches the panel keeps (`fit_branches`): left out of the kind's fields, saving a project dropped it, and
    // the panel wrote it again when next drawn, a change (and an undo step) by only looking at the widget.
    stored: &["spec.cb_branches"],
    description: "Shows one of its children: the first while condition (a Boolean app state variable) holds, else the next for the first of elseIfConditions that holds, else the last (ELSE). One child per condition, then the ELSE child; the panel keeps that many (spec \"cb_branches\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 3] = [
    // Not `label`: the stored field holds the condition.
    PropSpec { name: "condition", label: "First Condition", ty: PropType::Text, optional: false, help: "the Boolean app state variable of the first branch (IF); \"\": always true",
        binding: None, fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("condition", v)?; Ok(()) } },
    PropSpec { name: "elseIfConditions", label: "Else If", ty: PropType::Object, optional: true,
        help: "the Else If conditions in order, each a Boolean app state variable (\"\": always true); null: none", binding: None, fields: &["spec.else_if"],
        get: |p| spec_lines(p, "else_if"), set: |p, v| set_spec_lines(p, "else_if", "elseIfConditions", v) },
    spec_prop!("shownBranch", "Show in UI Builder", PropType::Integer, SpecValue::Number, "cb_show", None,
        "the branch the editor's canvas shows, 0 for the first (the ELSE branch is the last); null: the first; not exported"),
];

/// The Conditional Builder Properties section (right/strips/conditionalbuilder).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The child of the ELSE branch: the last child (one after the conditions' branches while a branch is missing).
/// Children beyond the branches (agent, import) sit between the last Else If's branch and ELSE: never shown nor
/// exported, kept.
pub(crate) fn else_branch(conditions: usize, children: usize) -> usize {
    conditions.max(children.saturating_sub(1))
}

/// The conditions: the first (IF), then the Else If ones.
fn conditions(p: &WidgetProps) -> Vec<String> {
    std::iter::once(p.label().clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect()
}

/// "Conditional Builder Properties" (right/strips/conditionalbuilder): First Condition — IF [condition] ≡, THEN
/// [branch ✎] and Show in UI Builder; "+" adds an Else If; ELSE [branch ✎] and Show in UI Builder. Branch i is child i;
/// the ELSE branch is the last child.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, vars) = (ctx.id, ctx.vars);
    // An empty page slot reads "Empty" (right/strips/conditionalbuilder).
    let child_names: Vec<String> = ctx.children.iter().map(|c| if c.kind == Kind::PlaceholderWidget { c.children.first().map(|g| g.display_name()).unwrap_or_default() } else { c.display_name() }).collect();
    let p = &mut *ctx.props;
    let red = Color32::from_rgb(0xFF, 0x59, 0x63);
    let mut conditions = conditions(p);
    let shown_branch: usize = p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut show = shown_branch;
    let mut remove = None;
    let chip = |ui: &mut Ui, text: &str, fill: Color32| {
        let (r, _) = ui.allocate_exact_size(vec2(34.0, 28.0), Sense::hover());
        ui.painter().rect_filled(r, 6, fill);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), TEXT);
    };
    let branch_row = |ui: &mut Ui, label: &str, fill: Color32, index: usize, show: &mut usize| {
        ui.horizontal(|ui| {
            chip(ui, label, fill);
            let name = child_names.get(index).cloned().unwrap_or_default();
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 30.0, 28.0), Sense::hover());
            ui.painter().rect(r, 6, Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
            ui.painter().text(r.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, if name.is_empty() { "Empty" } else { name.as_str() }, FontId::proportional(12.5), if name.is_empty() { red } else { TEXT });
            ui.add(egui::Button::new(lucide_text('\u{e1f9}', 13.0).color(MUTED)).frame(false)).on_hover_text("Edit in the widget tree");
        });
        let mut on = *show == index;
        if ui.checkbox(&mut on, RichText::new("Show in UI Builder").color(MUTED).size(12.5)).changed() && on { *show = index; }
    };
    for (i, condition) in conditions.iter_mut().enumerate() {
        ui.label(RichText::new(if i == 0 { "First Condition" } else { "Else If" }).color(MUTED).size(12.5));
        ui.horizontal(|ui| {
            chip(ui, if i == 0 { "IF" } else { "ELSE IF" }, Color32::from_rgb(0x2B, 0x2E, 0x36));
            let shown = if condition.is_empty() { "Unset".to_string() } else { condition.clone() };
            let mut picked = None;
            ui.allocate_ui(vec2(ui.available_width() - 30.0, 28.0), |ui| {
                egui::ComboBox::from_id_salt(("cb-cond", id, i)).width(ui.available_width()).selected_text(RichText::new(shown).color(if condition.is_empty() { red } else { TEXT })).show_ui(ui, |ui| {
                    for (v, t) in vars { if *t == VarType::Boolean && ui.selectable_label(*condition == *v, v).clicked() { picked = Some(v.clone()); } }
                });
            });
            if let Some(v) = picked { *condition = v; }
            let menu = ui.add(egui::Button::new(lucide_text('\u{e115}', 14.0).color(MUTED)).frame(false));
            egui::Popup::menu(&menu).show(|ui| {
                if ui.button("Clear condition").clicked() { condition.clear(); ui.close(); }
                if i > 0 && ui.button("Delete condition").clicked() { remove = Some(i); ui.close(); }
            });
        });
        branch_row(ui, "THEN", Color32::from_rgb(0x24, 0x2F, 0x5C), i, &mut show);
        ui.add_space(4.0);
    }
    let mut add = false;
    ui.vertical_centered(|ui| { add = ui.add(egui::Button::new(lucide_text('\u{e13d}', 14.0).color(TEXT)).frame(false)).on_hover_text("Add Condition").clicked(); });
    let else_index = else_branch(conditions.len(), child_names.len());
    branch_row(ui, "ELSE", Color32::from_rgb(0x2B, 0x2E, 0x36), else_index, &mut show);
    if let Some(i) = remove { conditions.remove(i); p.spec.insert("cb_remove".into(), i.to_string()); if show >= i && show > 0 { show -= 1; } }
    if add { conditions.push(String::new()); p.spec.insert("cb_add".into(), "1".into()); }
    *p.label_mut() = conditions.first().cloned().unwrap_or_default();
    let extra: Vec<String> = conditions.iter().skip(1).cloned().collect();
    if extra.is_empty() { p.spec.remove("else_if"); } else { p.spec.insert("else_if".into(), extra.join("\n")); }
    if show == 0 { p.spec.remove("cb_show"); } else { p.spec.insert("cb_show".into(), show.to_string()); }
    // The structure follows: one child per condition, then the ELSE child. Written only when it changes: drawing the
    // panel of a new Conditional Builder (2 branches, nothing stored) must not edit the project (one more undo step).
    let branches = conditions.len() + 1;
    if p.spec.get("cb_branches").and_then(|v| v.parse::<usize>().ok()).unwrap_or(2) != branches {
        p.spec.insert("cb_branches".into(), branches.to_string());
    }
}

/// The children fitted to the branches the panel asked for (spec "cb_branches"), once the panel is drawn: a new Else
/// If (spec "cb_add") gets an empty branch after the other Else If ones; a deleted one (spec "cb_remove") takes its
/// branch with it; missing branches are added before ELSE. Children beyond the branches (agent, import) are kept
/// where they are, before ELSE (`else_branch`): drawing the panel never deletes a child.
pub fn fit_branches(n: &mut Node) {
    let want: usize = n.props.spec.get("cb_branches").and_then(|v| v.parse().ok()).unwrap_or(2);
    if let Some(i) = n.props.spec.remove("cb_remove").and_then(|v| v.parse::<usize>().ok()) { if i < n.children.len() && n.children.len() > want { n.children.remove(i); } }
    // With extra children the count doesn't show the new Else If: its branch goes after the other Else If ones.
    if n.props.spec.remove("cb_add").is_some() && want >= 2 && n.children.len() >= want { n.children.insert(want - 2, Node::new(Kind::PlaceholderWidget)); }
    while n.children.len() < want { let at = if n.children.len() >= 2 { n.children.len() - 1 } else { n.children.len() }; n.children.insert(at, Node::new(Kind::PlaceholderWidget)); }
}

/// A condition, the name of a variable the panel offers (PanelCtx::vars: the app state, the constants, the page state,
/// then the environment values as `env.<name>`), read where that variable lives, as any value from that source is
/// (variable_sources::dart): `FFAppState().flag`, `pageOpen`, `FFDevEnvironmentValues().debugMode`. A name that
/// none of them has stays `FFAppState().<name>`.
fn condition_dart(project: &crate::model::Project, name: &str) -> String {
    use crate::bindings::{Binding, Source};
    let has = |vars: &[crate::model::Variable]| vars.iter().any(|v| v.name == name);
    let env = name.strip_prefix("env.").filter(|e| project.env_values.iter().any(|v| v.name == *e && !v.private));
    let binding = if has(&project.app_state) { Binding::new(Source::AppState, name) }
        else if has(&project.constants) { Binding::new(Source::Constant, name) }
        else if project.pages.iter().any(|p| has(&p.state)) { Binding::new(Source::PageState, name) }
        else if let Some(e) = env { Binding::new(Source::Environment, e) }
        else { Binding::new(Source::AppState, name) };
    binding.dart(project)
}

/// `[` then a branch per condition and the ELSE branch (`const SizedBox()` for a missing child), then `][pick],`: the
/// first condition that holds picks its branch (`FFAppState().flag ? 0 : … : <ELSE>`), for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    // IF … THEN, Else If …, ELSE: one branch per condition, the last child for ELSE.
    let conditions = conditions(&n.props);
    let else_index = else_branch(conditions.len(), n.children.len());
    let branches = g.block(ind + 1, |g, at| {
        for i in (0..conditions.len()).chain([else_index]) {
            match n.children.get(i) {
                Some(c) => g.node(c, at),
                None => g.line(at, "const SizedBox(),"),
            }
        }
    });
    let mut pick = format!("{}", conditions.len());
    for (i, c) in conditions.iter().enumerate().rev() {
        // An empty condition always holds: its branch, without a constant test (dead code in the app).
        pick = if c.is_empty() { i.to_string() } else { format!("{} ? {i} : {pick}", condition_dart(g.project, c)) };
    }
    Call::picked(branches, pick)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `[branches][pick]` is the branch picked,
/// with its wrappers, or `const SizedBox()` for a missing one. The app picks the first condition that holds (the
/// app state's flag, as the canvas reads it), else ELSE (the last child); the editor shows the branch marked « Show in
/// UI Builder », an empty one as its name in a 40 high row (`widgets::platform_paint`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved::{self, Dim};
    let p = &n.props;
    let builder = cx.mode == crate::layout::Mode::Builder;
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
            let line = crate::layout::compose::single(&mut cx.tree, crate::layout::prim::Prim::Custom(std::rc::Rc::new(reserved::RuleBox { w: Dim::Max, h: Dim::Fixed(40.0) })), None, "RenderBox");
            reserved::painted(cx, n, line, index.min(255) as u8)
        }
        Some(c) => {
            let c = c.clone();
            cx.child(&c)
        }
        None => crate::layout::compose::sized_box(&mut cx.tree, None, None, None),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ConditionalBuilder).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["condition"]["default"], &props["elseIfConditions"]["default"], &props["shownBranch"]["default"]), (&json!(""), &Value::Null, &Value::Null));
        assert_eq!(props["elseIfConditions"]["type"], json!("object"));
    }

    /// The agent's conditions pick the branches in the export; the shown branch is the canvas's only.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Builder");
        let mut builder = Node::new(Kind::ConditionalBuilder);
        let id = builder.id;
        builder.children = ["Yes", "Maybe", "No"].iter().map(|t| { let mut c = Node::new(Kind::Text); *c.props.text_mut() = (*t).into(); c }).collect();
        p.pages[0].root.children.push(builder);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "condition": "flag", "elseIfConditions": ["ready"], "shownBranch": 2 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("][AppState().flag ? 0 : AppState().ready ? 1 : 2],\n") && code.contains("Text('Maybe',"), "{code}");
        let node = p.pages[0].root.find(id).unwrap();
        assert_eq!((node.props.label().as_str(), node.props.spec.get("else_if").map(String::as_str), node.props.spec.get("cb_show").map(String::as_str)), ("flag", Some("ready"), Some("2")));
        let view = crate::ai_builder::compact_node(node);
        assert_eq!((&view["props"]["condition"], &view["props"]["elseIfConditions"], &view["props"]["shownBranch"]), (&json!("flag"), &json!(["ready"]), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("label"), "{view}");
        set(&mut p, json!({ "condition": "", "elseIfConditions": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("][0],\n"));
        let e = set(&mut p, json!({ "elseIfConditions": "ready" })).unwrap_err();
        assert!(e.contains("\"elseIfConditions\" can't be \"ready\""), "{e}");
    }

    /// Selecting a builder with more children than branches (agent, import) and drawing its panel deletes none of
    /// them: the panel adds missing branches only. ELSE is the last child, as the panel shows it.
    #[test]
    fn selecting_a_builder_keeps_its_extra_children() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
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
        for _ in 0..3 { crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 2000.0], vec![]); }
        let node = app.project.pages[0].root.find(id).unwrap();
        let texts: Vec<&str> = node.children.iter().map(|c| c.props.text().as_str()).collect();
        assert_eq!(texts, ["Then", "Extra", "Else"]);
        // The export: the IF branch and ELSE, the last child.
        let code = crate::codegen::widgets_page_file(&app.project, &app.project.pages[0]).text;
        assert!(code.contains("Text('Then',") && code.contains("Text('Else',") && !code.contains("Text('Extra',"), "{code}");
    }

    /// Extra children stay where they are, before ELSE (the last child): a new Else If's empty branch goes after the
    /// other Else If ones, a deleted one takes its own branch with it.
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

    /// A new Else If gets an empty branch before ELSE; a deleted one takes its branch with it.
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
