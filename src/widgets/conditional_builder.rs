//! ConditionalBuilder in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): IF a Boolean variable THEN the
//! first branch, Else If … the next ones, ELSE the last: one child per condition, then the ELSE child (two empty slots
//! on a new one, WidgetSpec::children). Exported as a list of the branches with the one picked: `[…][flag ? 0 : 1]`
//! (`dart::Call::picked`). The panel keeps one child per branch (`fit_branches`, called by right.rs once the panel is
//! drawn): a new Else If gets an empty branch before ELSE, a deleted one takes its branch with it. ELSE is the last
//! child (`else_branch`); children beyond the branches (agent, import) sit before it, kept but neither shown nor
//! exported (drawing the panel deleted one, the child after the conditions' branches, before).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): an empty condition is `true`. Each condition is read where its
//! variable lives (`condition_dart`; every one was written `<name>`, a page state variable or an
//! environment value included, and the Dart didn't compile then).

use crate::bindings::BindingDart;
use super::panel::{Editor, PanelCtx, Row};
use super::{from, set_spec_lines, spec_lines, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps, VarType};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ConditionalBuilder,
    label: "ConditionalBuilder",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    // The branches the panel keeps (`fit_branches`): left out of the kind's fields, saving a project dropped it, and
    // the panel wrote it again when next drawn, a change (and an undo step) by only looking at the widget.
    stored: &["spec.cb_branches"],
    description: "Shows one of its children: the first while condition (a Boolean app state variable) holds, else the next for the first of elseIfConditions that holds, else the last (ELSE). One child per condition, then the ELSE child; the panel keeps that many (spec \"cb_branches\").",
    props: &PROPS,
    // 59-conditionalbuilder/02: 2 errors while the first condition is unset and its branch is empty.
    rules: |_, n| {
        let mut v = vec![];
        if n.props.label().trim().is_empty() { v.push((2, "Widget Configuration: ConditionalBuilder condition is not set.".into())); }
        if n.children.first().is_none_or(|c| c.kind == Kind::PlaceholderWidget && c.children.is_empty()) { v.push((2, "Widget Configuration: ConditionalBuilder branch widget is empty.".into())); }
        v
    },
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e98c}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
    *p.label_mut() = String::new();
}

fn new_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // A new builder's THEN and ELSE read "Empty" (right/strips/conditionalbuilder): two empty slots.
    vec![Node::new(Kind::PlaceholderWidget), Node::new(Kind::PlaceholderWidget)]
}

static PROPS: [PropSpec; 3] = [
    // Not `label`: the stored field holds the condition.
    PropSpec { name: "condition", label: "First Condition", ty: PropType::Text, optional: false, help: "the Boolean app state variable of the first branch (IF); \"\": always true",
        binding: Some("condition"), fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("condition", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "elseIfConditions", label: "Else If", ty: PropType::Object, optional: true,
        help: "the Else If conditions in order, each a Boolean app state variable (\"\": always true); null: none", binding: None, fields: &["spec.else_if"],
        get: |p| spec_lines(p, "else_if"), set: |p, v| set_spec_lines(p, "else_if", "elseIfConditions", v), ff: None, dart: None },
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

/// The binding key of condition `i` (0: IF, then the Else Ifs): `condition`, `condition@1`…
pub(crate) fn condition_key(i: usize) -> String {
    if i == 0 { "condition".into() } else { format!("condition@{i}") }
}

/// The conditions: the first (IF), then the Else If ones.
fn conditions(p: &WidgetProps) -> Vec<String> {
    std::iter::once(p.label().clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect()
}

/// "Conditional Builder Properties" (right/strips/conditionalbuilder): First Condition — IF [condition] ≡, THEN
/// [branch ✎] and Show in UI Builder; "+" adds an Else If; ELSE [branch ✎] and Show in UI Builder. Branch i is child i;
/// the ELSE branch is the last child.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| panel_rows(ui, lay, ctx));
}

/// The conditions and branches at the original's measures (59-conditionalbuilder/02…07): « First Condition » (12), the
/// IF box 48 × 32 and its condition (« Unset » in red) with ≡ at the right, THEN 40 under it with its branch (« Empty »
/// in red, ✎), « Show in UI Builder » 48 under THEN, a line joining the boxes down to ⊕ on a rule 41 under the last
/// checkbox, ELSE 27 under it; an Else If block opens with « Otherwise » and its 🗑.
fn panel_rows(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx) {
    use egui::{pos2, Id, Rect};
    use super::fine::FIELD;
    let (id, vars) = (ctx.id, ctx.vars);
    // An empty page slot reads "Empty" (right/strips/conditionalbuilder).
    let child_names: Vec<String> = ctx.children.iter().map(|c| if c.kind == Kind::PlaceholderWidget { c.children.first().map(|g| g.display_name()).unwrap_or_default() } else { c.display_name() }).collect();
    let p = &mut *ctx.props;
    let red = Color32::from_rgb(0xFF, 0x59, 0x63);
    let line = Color32::from_rgb(0x1E, 0x22, 0x26);
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mut conditions = conditions(p);
    let shown_branch: usize = p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut show = shown_branch;
    let mut remove = None;
    let (x, w) = (lay.x, lay.w);
    let field_x = x + 60.0;
    let chip = |ui: &mut Ui, top: f32, text: &str, color: Color32, fill: Color32| {
        let r = Rect::from_min_size(pos2(x, top), vec2(48.0, FIELD));
        ui.painter().rect(r, 6, fill, Stroke::new(1.0, Color32::from_rgb(0x2E, 0x33, 0x3A)), StrokeKind::Inside);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, crate::setup_kit::semibold(11.0), color);
        r
    };
    // A branch's box: its widget's name, « Empty » in red while none, ✎ at its end.
    let branch = |ui: &mut Ui, top: f32, right: f32, index: usize| {
        let r = Rect::from_min_max(pos2(field_x, top), pos2(right, top + FIELD));
        crate::text_panel::frame(ui, r, Color32::TRANSPARENT, false);
        let name = child_names.get(index).cloned().unwrap_or_default();
        ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, if name.is_empty() { "Empty" } else { name.as_str() }, crate::setup_kit::regular(13.0), if name.is_empty() { red } else { TEXT });
        let pencil = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(20.0, 20.0));
        ui.painter().text(pencil.center(), Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), lucide(16.0), MUTED);
        ui.interact(pencil, Id::new(("cb-edit", id, index)), Sense::hover()).on_hover_text("Edit in the widget tree");
    };
    // « Show in UI Builder » centred `cy`, its box at the branch's left.
    let check = |ui: &mut Ui, cy: f32, index: usize, show: &mut usize| {
        let boxr = Rect::from_center_size(pos2(field_x + 8.0, cy), vec2(16.0, 16.0));
        let t = ui.painter().text(pos2(field_x + 24.0, cy), Align2::LEFT_CENTER, "Show in UI Builder", crate::setup_kit::regular(13.0), Color32::from_rgb(0xC4, 0xC8, 0xCD));
        let on = *show == index;
        if on {
            ui.painter().rect_filled(boxr, 3, Color32::from_rgb(0x4B, 0x39, 0xEF));
            ui.painter().text(boxr.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::CHECK.to_string(), crate::setup_kit::lucide(12.0), Color32::WHITE);
        } else {
            ui.painter().rect(boxr, 3, Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x5A, 0x60, 0x68)), StrokeKind::Inside);
        }
        if ui.interact(boxr.union(t), Id::new(("cb-show", id, index)), Sense::click()).clicked() && !on { *show = index; }
    };
    let mut y = lay.y;
    let mut last_check = y;
    for (i, condition) in conditions.iter_mut().enumerate() {
        // « First Condition », or « Otherwise » with its 🗑 for an Else If.
        let label = ui.painter().text(pos2(x, y - 1.0), Align2::LEFT_TOP, if i == 0 { "First Condition" } else { "Otherwise" }, crate::setup_kit::regular(12.0), MUTED);
        if i > 0 {
            let trash = Rect::from_center_size(pos2(x + w - 41.0, label.center().y), vec2(20.0, 20.0));
            ui.painter().text(trash.center(), Align2::CENTER_CENTER, '\u{e18d}'.to_string(), lucide(14.0), red);
            if ui.interact(trash, Id::new(("cb-delete", id, i)), Sense::click()).on_hover_text("Delete condition").clicked() { remove = Some(i); }
        }
        // IF 32 under the label's capitals, THEN 38 under IF (59-conditionalbuilder/02).
        let top = y + 22.0;
        let c = chip(ui, top, if i == 0 { "IF" } else { "ELSE IF" }, Color32::from_rgb(0x9A, 0xA0, 0xA6), Color32::from_rgb(0x23, 0x27, 0x2E));
        // The condition: a Boolean variable, « Unset » in red.
        let field = Rect::from_min_max(pos2(field_x, top), pos2(x + w - 33.0, top + FIELD));
        let shown = if condition.is_empty() { "Unset".to_string() } else { condition.clone() };
        let cid = Id::new(("cb-cond", id, i));
        let resp = ui.interact(field, cid, Sense::click());
        crate::text_panel::frame(ui, field, Color32::TRANSPARENT, false);
        ui.painter().text(pos2(field.left() + 12.0, field.center().y), Align2::LEFT_CENTER, &shown, crate::setup_kit::regular(13.0), if condition.is_empty() { red } else { TEXT });
        egui::Popup::menu(&resp).show(|ui| {
            let booleans: Vec<&String> = vars.iter().filter(|(_, t)| *t == VarType::Boolean).map(|(v, _)| v).collect();
            if booleans.is_empty() { ui.label(RichText::new("No Boolean variables").color(MUTED).size(12.0)); }
            for v in booleans { if ui.selectable_label(*condition == *v, v).clicked() { *condition = v.clone(); ui.close(); } }
            if !condition.is_empty() && ui.button("Clear condition").clicked() { condition.clear(); ui.close(); }
        });
        let menu = Rect::from_center_size(pos2(x + w - 10.0, top + 34.0), vec2(20.0, 20.0));
        ui.painter().text(menu.center(), Align2::CENTER_CENTER, '\u{e115}'.to_string(), lucide(16.0), MUTED);
        let menu_resp = ui.interact(menu, Id::new(("cb-menu", id, i)), Sense::click());
        egui::Popup::menu(&menu_resp).show(|ui| {
            if ui.button("Clear condition").clicked() { condition.clear(); ui.close(); }
            if i > 0 && ui.button("Delete condition").clicked() { remove = Some(i); ui.close(); }
        });
        let then = chip(ui, top + 38.0, "THEN", Color32::from_rgb(0x4B, 0x39, 0xEF), Color32::from_rgb(0x23, 0x27, 0x2E));
        branch(ui, top + 38.0, x + w - 33.0, i);
        ui.painter().vline(c.center().x, c.bottom()..=then.top(), Stroke::new(1.0, line));
        last_check = top + 86.0;
        check(ui, last_check, i, &mut show);
        // The line goes on down to ⊕.
        ui.painter().vline(c.center().x, then.bottom()..=last_check + 42.0, Stroke::new(1.0, line));
        y = last_check + 31.0;
    }
    // ⊕ on its rule (Add Condition).
    let plus_y = last_check + 42.0;
    ui.painter().hline(x..=x + w, plus_y, Stroke::new(1.0, Color32::from_rgb(0x2A, 0x2E, 0x34)));
    // ⊕: a ring 27 across over the line and the rule, its « + » 12 wide (59-conditionalbuilder/03).
    let plus = Rect::from_center_size(pos2(x + 23.5, plus_y), vec2(27.0, 27.0));
    ui.painter().vline(plus.center().x, plus_y..=plus_y + 26.0, Stroke::new(1.0, line));
    ui.painter().circle(plus.center(), 13.5, crate::app_details::PANEL, Stroke::new(1.0, Color32::from_rgb(0x23, 0x26, 0x2C)));
    let pc = plus.center();
    ui.painter().line_segment([pc - vec2(6.0, 0.0), pc + vec2(6.0, 0.0)], Stroke::new(2.0, TEXT));
    ui.painter().line_segment([pc - vec2(0.0, 6.0), pc + vec2(0.0, 6.0)], Stroke::new(2.0, TEXT));
    let add = ui.interact(plus, Id::new(("cb-add", id)), Sense::click()).on_hover_text("Add Condition").clicked();
    let else_top = plus_y + 26.0;
    let else_index = else_branch(conditions.len(), child_names.len());
    chip(ui, else_top, "ELSE", Color32::from_rgb(0x9A, 0xA0, 0xA6), Color32::from_rgb(0x23, 0x27, 0x2E));
    branch(ui, else_top, x + w, else_index);
    check(ui, else_top + 48.0, else_index, &mut show);
    lay.y = else_top + 48.0 + 15.0 + super::fine::AFTER;
    lay.first = false;
    if let Some(i) = remove { conditions.remove(i); p.spec.insert("cb_remove".into(), i.to_string()); if show >= i && show > 0 { show -= 1; } }
    // A new Else If is the branch the builder shows (59-conditionalbuilder/06).
    if add { conditions.push(String::new()); p.spec.insert("cb_add".into(), "1".into()); show = conditions.len() - 1; }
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
/// (variable_sources::dart): `flag`, `pageOpen`, `EnvironmentValues().debugMode`. A name that
/// none of them has stays `<name>`.
fn condition_dart(project: &crate::model::Project, name: &str) -> String {
    use crate::bindings::{Binding, Source};
    let has = |vars: &[crate::model::Variable]| vars.iter().any(|v| v.name == name);
    let env = name.strip_prefix("env.").filter(|e| project.env_values.iter().any(|v| v.name == *e && !v.private));
    let binding = if has(&project.app_state) { Binding::new(Source::AppState, name) }
        else if has(&project.constants) { Binding::new(Source::Constant, name) }
        else if project.pages.iter().any(|p| has(&p.state)) { Binding::new(Source::PageState, name) }
        else if let Some(e) = env { Binding::new(Source::Environment, e) }
        // The import's placeholder for a condition it couldn't read (« condition », no such variable): never true,
        // rather than a field the app state doesn't have.
        else if name == "condition" { return "false".into() }
        else { Binding::new(Source::AppState, name) };
    binding.dart(project)
}

/// `[` then a branch per condition and the ELSE branch (`const SizedBox()` for a missing child), then `][pick],`: the
/// first condition that holds picks its branch (`flag ? 0 : … : <ELSE>`), for a call written at `ind`.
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
        // A condition set from variables (an import's: `condition`, then `condition@1`… for the Else Ifs): its value;
        // the shown text is its description.
        if let Some(value) = crate::bindings::dart_value(g.project, &n.props, &condition_key(i)) {
            pick = format!("({value}) == true ? {i} : {pick}");
            continue;
        }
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
        assert!(code.contains("][flag ? 0 : ready ? 1 : 2],\n") && code.contains("Text('Maybe',"), "{code}");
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
