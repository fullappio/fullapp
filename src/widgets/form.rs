//! Form in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's Form around its fields, laid out in
//! a Column that stretches them, Spacing apart (two TextFields and a Submit button on a new one,
//! extra::default_children). The Validate Form action (actions.rs) checks the TextFields in it.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): Validate Form is exported as a comment and `dynamic formValid;`, so the
//! form is never validated in the app.

use super::panel::{Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Form,
    description: "Flutter's Form around its fields (the Form Validation widget): its children in a Column that stretches them, spacing apart; the Validate Form action checks the TextFields in it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

static PROPS: [PropSpec; 1] = [
    PropSpec { name: "spacing", label: "Spacing", ty: PropType::Number, optional: false, help: "the space between its children (a SizedBox between them); 0: none",
        binding: Some("spacing"), fields: &["spacing"], get: |p| json!(p.spacing), set: |p, v| { p.spacing = from("spacing", v)?; Ok(()) } },
];

/// The Form Validation Properties section: Spacing ⚙ as a slider.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Spacing", k, id, ctx.bindings, choices, |ui| {
        ui.add(egui::Slider::new(&mut p.spacing, 0.0..=40.0));
    });
}

/// `Form(autovalidateMode: AutovalidateMode.disabled,` then `child: Column(…, crossAxisAlignment:
/// CrossAxisAlignment.stretch,` and its children, divided by `SizedBox(height: spacing)` when there is a spacing, for a
/// call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let sep = (p.spacing > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox(height: {:.1})", g.number(p, "spacing", p.spacing)));
    let column = Call::new("Column").inline("mainAxisSize: MainAxisSize.min").inline("crossAxisAlignment: CrossAxisAlignment.stretch").children(g.children_block(n, ind + 1, sep));
    Call::new("Form").arg("autovalidateMode", "AutovalidateMode.disabled").arg_call("child", column)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Form).unwrap();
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Form(\n") && code.contains("autovalidateMode: AutovalidateMode.disabled,\n"), "{code}");
        assert!(code.contains("child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,\n") && code.contains("].divide(SizedBox(height: 20.0)),\n"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["spacing"], json!(20.0));
        set(&mut p, json!({ "spacing": 0 })).unwrap();
        assert!(!crate::codegen::page_file(&p, &p.pages[0]).text.contains(".divide("));
        let e = set(&mut p, json!({ "spacing": "wide" })).unwrap_err();
        assert!(e.contains("\"spacing\" can't be \"wide\""), "{e}");
    }
}
