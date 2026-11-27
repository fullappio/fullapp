use crate::export::codegen::{Gen, edge, icon};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from, value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RatingBar,
    label: "RatingBar",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["flutter_rating_bar"],
    stored: &[],
    description: "A row (or column) of icons to rate with; the page keeps the rating and its On Selected actions run on each rating. initialRating can come from a Double variable (binding \"value\").",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e927}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::Double, initial: Some(super::number_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnSelected],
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
    *p.value_mut() = 3.0;
    *p.max_mut() = 5.0;
    *p.color_mut() = ColorRef::theme("Primary");
    *p.icon_mut() = "star_rounded".into();
    *p.icon_size_mut() = 24.0;
}

const DIRECTIONS: &[&str] = &["horizontal", "vertical"];

static PROPS: [PropSpec; 9] = [
    PropSpec { name: "initialRating", label: "Initial Rating", ty: PropType::Number, optional: false,
        help: "the rating at the start (and in the editor) when it has no variable; the page then keeps the person's rating",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("initialRating", v)?; Ok(()) }, ff: Some("ratingBar.initialRatingValue"), dart: None },
    PropSpec { name: "ignoreGestures", label: "Interactive", ty: PropType::Bool, optional: false, help: "the panel's Interactive turned off: the rating can't be changed",
        binding: None, fields: &["form.interactive"], get: |p| json!(!p.form().interactive), set: |p, v| { p.form_mut().interactive = !from::<bool>("ignoreGestures", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "itemCount", label: "Icon Count", ty: PropType::Integer, optional: false, help: "how many icons", binding: Some("max"), fields: &["max"],
        get: |p| value::whole(p.max()), set: |p, v| { *p.max_mut() = from("itemCount", v)?; Ok(()) }, ff: Some("ratingBar.iconCountValue"), dart: None },
    PropSpec { name: "itemSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "each icon's size", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("itemSize", v)?; Ok(()) }, ff: Some("ratingBar.iconSizeValue"), dart: None },
    PropSpec { name: "icon", label: "Icon Selector", ty: PropType::Text, optional: false, help: "empty for star_rounded; else as an Icon's icon: a Material icon's name (\"arrow_back\"), \"fa:<name>\" for Font Awesome, or a project icon as the icon picker writes it",
        binding: None, fields: &["icon"], get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "ratedColor", label: "Rated Color", ty: PropType::Color, optional: true, help: "the rated icons (and the glow)", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("ratedColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "unratedColor", label: "Unrated Color", ty: PropType::Color, optional: true, help: "", binding: Some("unrated_color"), fields: &["form.unrated_color"],
        get: |p| color_value(&p.form().unrated_color), set: |p, v| { p.form_mut().unrated_color = color_from("unratedColor", v)?; Ok(()) }, ff: Some("ratingBar.unratedColorValue"), dart: None },
    PropSpec { name: "itemPadding", label: "Icon Padding", ty: PropType::Object, optional: false, help: "around each icon: [start, top, end, bottom]", binding: None, fields: &["form.icon_padding"],
        get: |p| json!(p.form().icon_padding), set: |p, v| { p.form_mut().icon_padding = from("itemPadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "direction", label: "Axis", ty: PropType::Choice(DIRECTIONS), optional: false, help: "", binding: None, fields: &["form.vertical"],
        get: |p| json!(DIRECTIONS[usize::from(p.form().vertical)]),
        set: |p, v| {
            let s: String = from("direction", v)?;
            p.form_mut().vertical = match s.as_str() { "horizontal" => false, "vertical" => true, _ => return Err(format!("\"direction\" is one of {}", DIRECTIONS.join(", "))) };
            Ok(())
        }, ff: None, dart: None },
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let glyph = if p.icon().is_empty() { "Icons.star_rounded".to_string() } else { icon(p.icon()) };
    let rated = g.bound_color(p, "color", p.color());
    let (head, body) = value::on_changed(g, n, "v");
    Call::new("RatingBar.builder").one_line().trailing_comma()
        .arg_callback("onRatingUpdate", head, body)
        .arg("itemBuilder", format!("(context, index) => Icon({glyph}, color: {rated})"))
        .arg("direction", if f.vertical { "Axis.vertical" } else { "Axis.horizontal" })
        .arg("initialRating", value::double(g, n))
        .arg("unratedColor", g.bound_color(p, "unrated_color", &f.unrated_color))
        .arg("itemCount", g.integer(p, "max", p.max() as i32))
        .arg("itemSize", format!("{:.1}", g.number(p, "icon_size", p.icon_size())))
        .arg("glowColor", rated)
        .arg_if(!f.interactive, "ignoreGestures", || "true".into())
        .arg_if(f.icon_padding.iter().any(|v| *v > 0.0), "itemPadding", || edge(&f.icon_padding))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::RatingBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialRating"]["default"], json!(3.0));
        assert_eq!(props["itemCount"]["default"], json!(5));
        assert_eq!(props["itemCount"]["bindable"], json!("max"));
        assert_eq!(props["icon"]["default"], json!("star_rounded"));
        assert_eq!(props["ratedColor"]["default"], json!("Primary"));
        assert_eq!(props["ignoreGestures"]["default"], json!(false));
        assert_eq!(props["direction"]["default"], json!("horizontal"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("RatingBar");
        let rating = Node::new(Kind::RatingBar);
        let id = rating.id;
        p.pages[0].root.children.push(rating);
        let set = json!({ "initialRating": 2.5, "ignoreGestures": true, "itemCount": 7, "itemSize": 32, "icon": "favorite", "ratedColor": "#FF5722", "unratedColor": "Alternate",
            "itemPadding": [4, 0, 4, 0], "direction": "vertical" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.max(), n.props.form().interactive, n.props.form().vertical), (7.0, false, true));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("RatingBar.builder(onRatingUpdate: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}}, itemBuilder: (context, index) => Icon(Icons.favorite, color: Color(0xFFFF5722)), direction: Axis.vertical, initialRating: ((_values['{id}'] as num?)?.toDouble() ?? 2.5), unratedColor: context.appColors.alternate, itemCount: 7, itemSize: 32.0, glowColor: Color(0xFFFF5722), ignoreGestures: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0),),");
        assert!(code.contains(&expected), "{code}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "direction": "diagonal" }) }).is_err());
    }
}
