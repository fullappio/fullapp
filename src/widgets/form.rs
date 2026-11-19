//! Form in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's Form around its fields, laid out in
//! a Column that stretches them, Spacing apart (two TextFields and a Submit button on a new one,
//! extra::default_children). The Validate Form action (actions.rs) checks the TextFields in it.
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the Form's key is kept in the state by widget id (`_ffFormKeys`), and Validate Form
//! validates it (it was exported as a comment and `dynamic formValid;`).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Form,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Flutter's Form around its fields (the Form Validation widget): its children in a Column that stretches them, spacing apart; the Validate Form action checks the TextFields in it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "spacing", label: "Spacing", ty: PropType::Number, optional: false, help: "the space between its children (a SizedBox between them); 0: none",
        binding: Some("spacing"), fields: &["spacing"], get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("spacing", v)?; Ok(()) } },
];

/// The Form Validation Properties section: Spacing ⚙ as a slider.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Spacing", k, id, ctx.bindings, choices, |ui| {
        ui.add(egui::Slider::new(p.spacing_mut(), 0.0..=40.0));
    });
}

/// `Form(autovalidateMode: AutovalidateMode.disabled,` then `child: Column(…, crossAxisAlignment:
/// CrossAxisAlignment.stretch,` and its children, divided by `SizedBox(height: spacing)` when there is a spacing, for a
/// call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let sep = (p.spacing() > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox(height: {:.1})", g.number(p, "spacing", p.spacing())));
    let column = Call::new("Column").inline("mainAxisSize: MainAxisSize.min").inline("crossAxisAlignment: CrossAxisAlignment.stretch").children(g.children_block(n, ind + 1, sep));
    Call::new("Form").arg("key", format!("_ffFormKeys['{}'] ??= GlobalKey<FormState>()", n.id)).arg("autovalidateMode", "AutovalidateMode.disabled").arg_call("child", column)
}

/// `Form(key, autovalidateMode, child: Column(mainAxisSize: min, crossAxisAlignment: stretch, children: [...]
/// .divide(SizedBox(height: spacing))))`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::Axis;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    let p = &n.props;
    let kids = cx.children(n);
    let mut children = Vec::with_capacity(kids.len() * 2);
    for (i, k) in kids.into_iter().enumerate() {
        if i > 0 && p.spacing() > 0.0 {
            children.push(compose::sized_box(&mut cx.tree, None, Some(p.spacing() as f64), None));
        }
        children.push(k);
    }
    let spec = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() };
    let column = compose::flex(&mut cx.tree, spec, &children);
    compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(column), "Form")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Form).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["spacing"]["default"], &props["spacing"]["bindable"]), (&json!(12.0), &json!("spacing")));
    }

    /// The agent's spacing reaches the Form's Column; 0 takes the SizedBox away.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Form");
        let form = Node::new(Kind::Form);
        let id = form.id;
        p.pages[0].root.children.push(form);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "spacing": 20 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Form(\n") && code.contains("autovalidateMode: AutovalidateMode.disabled,\n"), "{code}");
        assert!(code.contains("child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,\n") && code.contains("].divide(SizedBox(height: 20.0)),\n"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["spacing"], json!(20.0));
        set(&mut p, json!({ "spacing": 0 })).unwrap();
        assert!(!crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(".divide("));
        let e = set(&mut p, json!({ "spacing": "wide" })).unwrap_err();
        assert!(e.contains("\"spacing\" can't be \"wide\""), "{e}");
    }

    /// Validate Form validates the Form's key, kept by widget id (it was a comment and `dynamic formValid;`).
    #[test]
    fn validate_form_validates_its_form() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Form");
        let mut form = Node::new(Kind::Form);
        form.id = 7751;
        let mut button = Node::new(Kind::Button);
        let mut validate = crate::actions::new_call(crate::actions::def("validate_form").unwrap());
        validate.params.insert("widget".into(), "7751".into());
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(validate)] });
        p.pages[0].root.children = vec![form, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Form(\n") && code.contains("key: _ffFormKeys['7751'] ??= GlobalKey<FormState>(),"), "{code}");
        assert!(code.contains("final formValid = _ffFormKeys['7751']?.currentState?.validate() ?? false;"), "{code}");
        assert!(code.contains("final Map<String, GlobalKey<FormState>> _ffFormKeys = {};") && !code.contains("dynamic formValid;"), "{code}");
    }

    /// In an app action block (no page state), a widget action reaches no controller; a page without the widget
    /// declares no map for it.
    #[test]
    fn an_action_block_reaches_no_controller() {
        use crate::model::Action;
        let mut p = Project::blank("Form");
        let mut form = Node::new(Kind::Form);
        form.id = 7761;
        p.pages[0].root.children.push(form);
        let mut validate = crate::actions::new_call(crate::actions::def("validate_form").unwrap());
        validate.params.insert("widget".into(), "7761".into());
        let mut block: crate::model::ActionBlock = serde_json::from_value(json!({ "id": 7762, "name": "Check" })).unwrap();
        block.actions = vec![Action::Do(validate)];
        p.action_blocks.push(block);
        let blocks = crate::codegen::all_files(&p).into_iter().find(|f| f.path == "lib/actions/action_blocks.dart").unwrap().text;
        assert!(blocks.contains("const formValid = false;") && !blocks.contains("FormKeys"), "{blocks}");
    }
}
