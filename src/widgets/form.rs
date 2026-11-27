//! Form in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): Flutter's Form around its fields, laid out in
//! a Column that stretches them, Spacing apart (two TextFields and a Submit button on a new one,
//! WidgetSpec::children). The Validate Form action (actions.rs) checks the TextFields in it.
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the Form's key is kept in the state by widget id (`_formKeys`), and Validate Form
//! validates it (it was exported as a comment and `dynamic formValid;`).

use super::panel::{Editor, PanelCtx, Row};
use super::strip::Strip;
use super::{from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, SizeMode};
use egui::Ui;
use serde_json::{json, Value};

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
    // Its fields' rules (crate::form_validation).
    stored: &["spec.validations"],
    description: "Flutter's Form around its fields (the Form Validation widget): its child (several: in a Column that stretches them, spacing apart), Automatically Validate its autovalidateMode, each field's rules (Required, Min / Max Characters, Email, Username, Website or Custom Regex, their messages) its validator; the Validate Form action checks the fields in it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e951}'),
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
    // 17-form-validation/02: Width empty (between several children, 12 apart).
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

/// The Form's block has no head (17-form-validation/02): Width (PX | %, ∞) across the row, then « Validation » and its
/// chevron with Automatically Validate under it.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = ctx.kind;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, FIRST);
    let w = s.w;
    s.size(ui, s.x, w, "Width", "width", p, false);
    // « Validation » 39 under the field, its chevron folding the switch.
    s.ink += 90.0;
    let fold = egui::Id::new(("form-validation", s.node));
    let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(true);
    let head = egui::Rect::from_min_size(egui::pos2(s.x, s.ink - 7.0), egui::vec2(s.w, 24.0));
    let response = ui.interact(head, fold.with("head"), egui::Sense::click());
    ui.painter().text(egui::pos2(s.x, head.center().y), egui::Align2::LEFT_CENTER, "Validation", egui::FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), super::strip::TEXT);
    let chevron = if open { crate::app::LUCIDE_CHEVRON_DOWN } else { crate::app::LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(head.right_center() - egui::vec2(8.0, 0.0), egui::Align2::CENTER_CENTER, chevron.to_string(), egui::FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { super::strip::TEXT } else { super::strip::MUTED });
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
    if !open { s.finish(ui, LAST - 37.0); return; }
    s.ink += 37.0;
    let mut on = crate::widget_specs::on(p, k, "auto_validate");
    if s.switch(ui, "Automatically Validate", None, "", &mut on) { p.spec.insert("auto_validate".into(), on.to_string()); }
    // Each field of the form and its rules (crate::form_validation), under the switch.
    crate::form_validation::panel(ui, &mut s, p, ctx.children);
    s.finish(ui, LAST);
}

/// Where Width's ink is under the block's top, and where the block ends under the switch's ink (its rule 31 under it).
const FIRST: f32 = 8.0;
const LAST: f32 = 25.0;

/// `[Container(width: …, child:] Form(key: …, autovalidateMode: …, child:` its one child, or several in a Column that
/// stretches them, divided by `SizedBox(height: spacing)` when there is a spacing, for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let width = g.dimension(p, "width", p.width_mode, p.width);
    let at = ind + usize::from(width.is_some());
    let mode = if crate::widget_specs::on(p, n.kind, "auto_validate") { "AutovalidateMode.always" } else { "AutovalidateMode.disabled" };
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

/// `code()` lowered: `[Container(width:)] › Form ›` its child, or a `Column(mainAxisSize: min, crossAxisAlignment:
/// stretch)` of its children divided by `SizedBox(height: spacing)`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::Axis;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    let p = &n.props;
    let body = if n.children.len() == 1 {
        cx.child(&n.children[0])
    } else {
        let kids = cx.children(n);
        let mut children = Vec::with_capacity(kids.len() * 2);
        for (i, k) in kids.into_iter().enumerate() {
            if i > 0 && p.spacing() > 0.0 {
                children.push(compose::sized_box(&mut cx.tree, None, Some(p.spacing() as f64), None));
            }
            children.push(k);
        }
        let spec = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &children)
    };
    let form = compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(body), "Form");
    let (width, _) = crate::layout::reserved::dims(cx, p);
    if width.is_none() { return form; }
    compose::container(&mut cx.tree, compose::ContainerSpec { width, child: Some(form), ..Default::default() })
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
        assert!(code.contains("Form(\n") && code.contains("key: _formKeys['7751'] ??= GlobalKey<FormState>(),"), "{code}");
        assert!(code.contains("final formValid = _formKeys['7751']?.currentState?.validate() ?? false;"), "{code}");
        assert!(code.contains("final Map<String, GlobalKey<FormState>> _formKeys = {};") && !code.contains("dynamic formValid;"), "{code}");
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
