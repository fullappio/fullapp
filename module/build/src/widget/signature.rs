use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Signature,
    label: "Signature",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["signature"],
    stored: &[],
    description: "A box to draw a signature in (Signature), its controller kept by the page for the Clear Signatures and Upload Signature actions. Its colours are fixed once it has started.",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e979}'),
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
    p.height_mode = SizeMode::Fixed;
    p.height = 120.0;
    *p.color_mut() = ColorRef::theme("Primary Text");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.export_background_mut() = ColorRef::Custom([255, 255, 255, 255]);
    *p.pen_stroke_width_mut() = 2.0;
}

fn rules(project: &crate::core::model::Project, n: &Node) -> Vec<(u8, String)> {
    let saved = crate::action::export::calls(project).iter()
        .any(|c| c.kind == "upload_signature" && c.params.get("widget").is_some_and(|w| w.trim() == n.id.to_string()));
    if saved { return vec![]; }
    vec![(0, "Signature: what is drawn is lost unless an Upload Signature action saves it (Actions › Upload Signature).".into())]
}

pub(crate) const STATIC: &str = "Colors in the signature widget are static. This means they will not change once the widget has initialized.";

static PROPS: [PropSpec; 4] = [
    PropSpec { name: "penColor", label: "Pen Color", ty: PropType::Color, optional: true, help: "SignatureController's; null: transparent", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("penColor", v)?; Ok(()) }, ff: Some("signature.penColorValue"), dart: None },
    PropSpec { name: "penStrokeWidth", label: "Pen Stroke Width", ty: PropType::Number, optional: false, help: "SignatureController's; 0 or less draws and exports 2", binding: Some("pen_stroke_width"),
        fields: &["pen_stroke_width"], get: |p| json!(p.pen_stroke_width()), set: |p, v| { *p.pen_stroke_width_mut() = from("penStrokeWidth", v)?; Ok(()) }, ff: Some("signature.strokeWidthValue"), dart: None },
    PropSpec { name: "backgroundColor", label: "Background Color", ty: PropType::Color, optional: true, help: "null: transparent", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: Some("signature.backgroundColorValue"), dart: None },
    PropSpec { name: "exportBackgroundColor", label: "Export Background Color", ty: PropType::Color, optional: true,
        help: "SignatureController's: the background of the PNG Upload Signature saves; null: transparent", binding: Some("export_background"), fields: &["export_background"],
        get: |p| color_value(p.export_background()), set: |p, v| { *p.export_background_mut() = color_from("exportBackgroundColor", v)?; Ok(()) }, ff: Some("signature.exportBackgroundColorValue"), dart: None },
];

pub(crate) const EXPORT_TIP: &str = "Change the color of the signature PNG that is saved.  Colors in the signature widget are static. This means they will not change once the widget has initialized.";

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let controller = Call::new("SignatureController").one_line().trailing_comma()
        .arg("penStrokeWidth", format!("{:.1}", g.number(p, "pen_stroke_width", crate::core::model::signature_pen_width(p))))
        .arg("penColor", g.bound_color(p, "color", p.color()))
        .arg("exportBackgroundColor", g.bound_color(p, "export_background", p.export_background()));
    let signature = Call::new("Signature").one_line().trailing_comma()
        .arg("controller", format!("_signatures['{}'] ??= {}", n.id, controller.flat()))
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()))
        .arg("height", format!("{:.1}", g.number(p, "height", p.height)));
    let width = g.dimension(p, "width", p.width_mode, p.width).filter(|_| p.width_mode == crate::core::model::SizeMode::Fixed || p.bindings.contains_key("width"));
    let signature = match width { Some(w) => signature.arg("width", w), None => signature };
    Call::new("ClipRect").one_line().trailing_comma().child_inline(signature)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Signature).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["penColor"]["default"], json!("Primary Text"));
        assert_eq!(props["penColor"]["bindable"], json!("color"));
        assert_eq!(props["penStrokeWidth"]["default"], json!(2.0));
        assert_eq!(props["backgroundColor"]["bindable"], json!("fill"));
        assert_eq!(props["exportBackgroundColor"]["default"], json!("#FFFFFF"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Signature");
        let signature = Node::new(Kind::Signature);
        let id = signature.id;
        p.pages[0].root.children.push(signature);
        let set = json!({ "penColor": "#FF5722", "penStrokeWidth": 3.5, "backgroundColor": null, "exportBackgroundColor": "Primary", "height": 200 });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.pen_stroke_width(), n.props.height), (3.5, 200.0));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            ClipRect(child: Signature(controller: _signatures['{id}'] ??= SignatureController(penStrokeWidth: 3.5, penColor: Color(0xFFFF5722), exportBackgroundColor: context.appColors.primary,), backgroundColor: Colors.transparent, height: 200.0,),),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["penColor"], &view["props"]["backgroundColor"], &view["props"]["exportBackgroundColor"]), (&json!("#FF5722"), &json!(null), &json!("Primary")));
        assert!(view["props"].get("color").is_none() && view["props"].get("fill").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "penStrokeWidth": "thick" }) }).is_err());
    }

    #[test]
    fn a_fixed_width_is_exported() {
        let mut p = Project::blank("Bugs");
        let mut fixed = Node::new(Kind::Signature);
        fixed.props.width_mode = crate::core::model::SizeMode::Fixed;
        fixed.props.width = 300.0;
        let mut percent = Node::new(Kind::Signature);
        percent.props.width_mode = crate::core::model::SizeMode::Fixed;
        percent.props.width = 80.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        p.pages[0].root.children = vec![fixed, percent, Node::new(Kind::Signature)];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("height: 120.0, width: 300.0,)") && code.contains("height: 120.0, width: MediaQuery.sizeOf(context).width * 0.80,)"), "{code}");
        assert_eq!(code.matches("width: ").count(), 2, "{code}");
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::core::model::{Kind, Node, Project, SizeMode};

    #[test]
    fn a_signature_takes_its_variables_and_suggests() {
        let mut p = Project::blank("Signature");
        p.app_state.push(crate::core::model::Variable::new("stroke", crate::core::model::VarType::Double, "3"));
        let mut n = Node::new(Kind::Signature);
        assert_eq!(n.props.width_mode, SizeMode::Auto);
        n.props.bindings.insert("pen_stroke_width".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "stroke", "ty": "Double" })).unwrap());
        assert_eq!(super::rules(&p, &n).len(), 1);
        p.pages[0].root.children = vec![n];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("penStrokeWidth: (") || code.contains("penStrokeWidth: FFAppState().stroke") || code.contains("stroke"), "{code}");
    }
}
