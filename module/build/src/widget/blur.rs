use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Blur,
    label: "Blur",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["radius"],
    description: "Blurs its one child (ImageFiltered), or with backdrop what is behind it (BackdropFilter, in rounded corners under a tinted Container); without applyBlur, the child as it is.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e0ed}'),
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
    *p.value_mut() = 2.0;
    *p.fill_mut() = ColorRef::None;
    *p.radius_mut() = 0.0;
}

static PROPS: [PropSpec; 6] = [
    PropSpec { name: "sigmaX", label: "Sigma X", ty: PropType::Number, optional: false, help: "ImageFilter.blur's horizontal sigma", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("sigmaX", v)?; Ok(()) }, ff: Some("blur.sigmaXValue"), dart: Some("sigmaX") },
    PropSpec { name: "sigmaY", label: "Sigma Y", ty: PropType::Number, optional: true, help: "the vertical sigma; null: sigmaX (its variable too)", binding: Some("sigma_y"), fields: &["form.sigma_y"],
        get: |p| json!(p.form().sigma_y), set: |p, v| { p.form_mut().sigma_y = from("sigmaY", v)?; Ok(()) }, ff: Some("blur.sigmaYValue"), dart: Some("sigmaY") },
    PropSpec { name: "applyBlur", label: "Should Apply Blur", ty: PropType::Bool, optional: false, help: "false: the child isn't blurred; from a variable, the filter's enabled", binding: Some("apply_blur"), fields: &["form.apply_blur"],
        get: |p| json!(p.form().apply_blur), set: |p, v| { p.form_mut().apply_blur = from("applyBlur", v)?; Ok(()) }, ff: Some("blur.blurValue"), dart: None },
    PropSpec { name: "backdrop", label: "Backdrop", ty: PropType::Bool, optional: false, help: "blur what is behind the widget (BackdropFilter) instead of its child", binding: None, fields: &["form.backdrop"],
        get: |p| json!(p.form().backdrop), set: |p, v| { p.form_mut().backdrop = from("backdrop", v)?; Ok(()) }, ff: Some("blur.backdrop"), dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "the corners of the backdrop's ClipRRect (shown with Backdrop and Apply Clip; an older project's stored radius until set)", binding: Some("clip_radius"), fields: &["spec.clip_radius"],
        get: |p| json!(clip_radius(p)), set: |p, v| {
            let r: f32 = from("borderRadius", v)?;
            if !(p.spec.get("clip_radius").is_none() && r == p.radius()) { p.spec.insert("clip_radius".into(), crate::render::shaders::dart_double(r as f64)); }
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "fillColor", label: "Color", ty: PropType::Color, optional: true, help: "a tint over the backdrop (a Container's color; none when new, no row in the panel)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: None, dart: None },
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let enabled = crate::core::bindings::dart_value(g.project, p, "apply_blur");
    if !p.form().apply_blur && enabled.is_none() {
        let child = g.block(ind + 1, |g, at| match n.children.first() {
            Some(c) => g.node(c, at),
            None => g.line(at, "const SizedBox(),"),
        });
        return Call::picked(child, "0".into());
    }
    let sigma_x = g.number(p, "value", p.value()).to_string();
    let sigma_x = if p.bindings.contains_key("value") { sigma_x } else { format!("{:.1}", p.value()) };
    let sigma_y = match (crate::core::bindings::dart_value(g.project, p, "sigma_y"), p.form().sigma_y) {
        (Some(v), _) => format!("({v}).toDouble()"),
        (None, Some(y)) => format!("{y:.1}"),
        (None, None) => sigma_x.clone(),
    };
    let blur = format!("ImageFilter.blur(sigmaX: {sigma_x}, sigmaY: {sigma_y})");
    if !p.form().backdrop {
        let c = Call::new("ImageFiltered");
        let c = match &enabled { Some(e) => c.inline(format!("enabled: {e}")), None => c };
        return c.inline(format!("imageFilter: {blur}")).children(g.one_child_block(n, ind));
    }
    let clip = clip_on(p);
    let depth = if clip { ind + 1 } else { ind };
    let inner = if *p.fill() != ColorRef::None || p.bindings.contains_key("fill") {
        Some(Call::new("Container").inline(format!("color: {}", g.bound_color(p, "fill", p.fill()))).children(g.one_child_block(n, depth)))
    } else { None };
    let filter = Call::new("BackdropFilter");
    let filter = match &enabled { Some(e) => filter.arg("enabled", e.clone()), None => filter };
    let filter = filter.arg("filter", blur);
    let filter = match inner { Some(tint) => filter.arg_call("child", tint), None => filter.children(g.one_child_block(n, depth)) };
    if !clip { return filter; }
    if clip_circle(p) { return Call::new("ClipOval").child_open(filter); }
    let radius = crate::core::bindings::dart_value(g.project, p, "clip_radius").map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| format!("{:.1}", clip_radius(p)));
    Call::new("ClipRRect").inline(format!("borderRadius: BorderRadius.circular({radius})")).child_open(filter)
}

pub(crate) fn clip_on(p: &crate::core::model::WidgetProps) -> bool { p.spec.get("clip").is_none_or(|v| v == "true") }

pub(crate) fn clip_circle(p: &crate::core::model::WidgetProps) -> bool { p.spec.get("clip_shape").is_some_and(|v| v == "Circle") }

pub(crate) fn clip_radius(p: &crate::core::model::WidgetProps) -> f32 {
    p.spec.get("clip_radius").and_then(|v| v.trim().parse().ok()).unwrap_or_else(|| p.radius())
}

#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Blur).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["sigmaX"]["default"], &props["sigmaX"]["bindable"]), (&json!(2.0), &json!("value")));
        assert_eq!(props["sigmaY"]["default"], Value::Null);
        assert_eq!((&props["applyBlur"]["default"], &props["backdrop"]["default"]), (&json!(true), &json!(false)));
        assert_eq!(props["borderRadius"]["default"], json!(0.0));
        assert_eq!(props["fillColor"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Blur");
        let mut blur = Node::new(Kind::Blur);
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Behind".into();
        blur.children.push(text);
        let id = blur.id;
        p.pages[0].root.children.push(blur);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "sigmaX": 8, "sigmaY": 2, "backdrop": true, "borderRadius": 6, "fillColor": "Primary" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            ClipRRect(borderRadius: BorderRadius.circular(6.0), child: BackdropFilter(
              filter: ImageFilter.blur(sigmaX: 8.0, sigmaY: 2.0),
              child: Container(color: context.appColors.primary,
                child:
                  [
                    Text('Behind',
";
        assert!(code.contains(expected), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.value(), stored.form().sigma_y, stored.spec.get("clip_radius").map(String::as_str), stored.fill()), (8.0, Some(2.0), Some("6.0"), &ColorRef::theme("Primary")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["sigmaX"], &view["props"]["sigmaY"], &view["props"]["backdrop"]), (&json!(8.0), &json!(2.0), &json!(true)));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("value"), "{view}");
        set(&mut p, json!({ "backdrop": false, "sigmaY": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 8.0, sigmaY: 8.0),\n"));
        let e = set(&mut p, json!({ "applyBlur": "no" })).unwrap_err();
        assert!(e.contains("\"applyBlur\" can't be \"no\""), "{e}");
    }

    #[test]
    fn sigma_y_and_should_apply_blur_follow_their_variables() {
        let mut p = Project::blank("Blur");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut blur = Node::new(Kind::Blur);
        blur.props.form_mut().apply_blur = false;
        blur.props.bindings.insert("value".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        blur.props.bindings.insert("apply_blur".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(blur);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ImageFiltered(enabled: flag, imageFilter: ImageFilter.blur(sigmaX: (value).toDouble(), sigmaY: (value).toDouble()),"), "{code}");
    }
}
