use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, SizeMode};
use serde_json::{Value, json};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Form,
    label: "Form",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["spec.validations"],
    description: "Flutter's Form around its fields (the Form Validation widget): its child (several: in a Column that stretches them, spacing apart), Automatically Validate its autovalidateMode, each field's rules (Required, Min / Max Characters, Email, Username, Website or Custom Regex, their messages) its validator; the Validate Form action checks the fields in it.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e951}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.spacing_mut() = 12.0;
}

static PROPS: [PropSpec; 3] = [
    PropSpec { name: "spacing", label: "Spacing", ty: PropType::Number, optional: false, help: "between several children (a Column holds them, a SizedBox between them); 0: none",
        binding: Some("spacing"), fields: &["spacing"], get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("spacing", v)?; Ok(()) }, ff: None, dart: None },
    spec_prop!("autovalidate", "Automatically Validate", PropType::Bool, SpecValue::Bool, "auto_validate", None,
        "the fields are validated as they change (autovalidateMode: AutovalidateMode.always); null: false (disabled)"),
    PropSpec { name: "width", label: "Width", ty: PropType::Number, optional: true, help: "the form's width (a Container around it); null: none; Infinity: the available width",
        binding: None, fields: &["width", "width_mode"], get: |p| match p.width_mode { SizeMode::Auto => Value::Null, SizeMode::Fill => json!("Infinity"), SizeMode::Fixed => json!(p.width) },
        set: |p, v| {
            match v {
                Value::Null => p.width_mode = SizeMode::Auto,
                Value::String(s) if s == "Infinity" => p.width_mode = SizeMode::Fill,
                v => { p.width = from("width", v)?; p.width_mode = SizeMode::Fixed; }
            }
            Ok(())
        }, ff: None, dart: None },
];

pub(crate) const FIRST: f32 = 8.0;

pub(crate) const LAST: f32 = 25.0;

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let width = g.dimension(p, "width", p.width_mode, p.width);
    let at = ind + usize::from(width.is_some());
    let mode = if crate::editor::property::widget_specs::on(p, n.kind, "auto_validate") { "AutovalidateMode.always" } else { "AutovalidateMode.disabled" };
    let form = Call::new("Form").arg("key", format!("_formKeys['{}'] ??= GlobalKey<FormState>()", n.id)).arg("autovalidateMode", mode);
    let form = if n.children.len() == 1 {
        let child = g.block(at + 1, |g, at| { g.line(at, "child:"); g.node(&n.children[0], at + 1); });
        form.arg_block(child)
    } else {
        let sep = (p.spacing() > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox(height: {:.1})", g.number(p, "spacing", p.spacing())));
        let column = Call::new("Column").inline("mainAxisSize: MainAxisSize.min").inline("crossAxisAlignment: CrossAxisAlignment.stretch").children(g.children_block(n, at + 1, sep));
        form.arg_call("child", column)
    };
    match width {
        Some(w) => Call::new("Container").arg("width", w).arg_call("child", form),
        None => form,
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Form).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["spacing"]["default"], &props["spacing"]["bindable"]), (&json!(12.0), &json!("spacing")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Form");
        let form = Node::new(Kind::Form);
        let id = form.id;
        p.pages[0].root.children.push(form);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "spacing": 20 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Form(\n") && code.contains("autovalidateMode: AutovalidateMode.disabled,\n"), "{code}");
        assert!(code.contains("child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,\n") && code.contains("].divide(SizedBox(height: 20.0)),\n"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["spacing"], json!(20.0));
        set(&mut p, json!({ "spacing": 0 })).unwrap();
        assert!(!crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(".divide("));
        let e = set(&mut p, json!({ "spacing": "wide" })).unwrap_err();
        assert!(e.contains("\"spacing\" can't be \"wide\""), "{e}");
    }

    #[test]
    fn validate_form_validates_its_form() {
        use crate::core::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Form");
        let mut form = Node::new(Kind::Form);
        form.id = 7751;
        let mut button = Node::new(Kind::Button);
        let mut validate = crate::action::new_call(crate::action::def("validate_form").unwrap());
        validate.params.insert("widget".into(), "7751".into());
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(validate)] });
        p.pages[0].root.children = vec![form, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Form(\n") && code.contains("key: _formKeys['7751'] ??= GlobalKey<FormState>(),"), "{code}");
        assert!(code.contains("final formValid = _formKeys['7751']?.currentState?.validate() ?? false;"), "{code}");
        assert!(code.contains("final Map<String, GlobalKey<FormState>> _formKeys = {};") && !code.contains("dynamic formValid;"), "{code}");
    }

    #[test]
    fn an_action_block_reaches_no_controller() {
        use crate::core::model::Action;
        let mut p = Project::blank("Form");
        let mut form = Node::new(Kind::Form);
        form.id = 7761;
        p.pages[0].root.children.push(form);
        let mut validate = crate::action::new_call(crate::action::def("validate_form").unwrap());
        validate.params.insert("widget".into(), "7761".into());
        let mut block: crate::core::model::ActionBlock = serde_json::from_value(json!({ "id": 7762, "name": "Check" })).unwrap();
        block.actions = vec![Action::Do(validate)];
        p.action_blocks.push(block);
        let blocks = crate::export::codegen::all_files(&p).into_iter().find(|f| f.path == "lib/actions/action_blocks.dart").unwrap().text;
        assert!(blocks.contains("const formValid = false;") && !blocks.contains("FormKeys"), "{blocks}");
    }
}
