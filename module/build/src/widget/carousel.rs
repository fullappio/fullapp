use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Carousel,
    label: "Carousel",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["carousel_slider"],
    stored: &[],
    description: "Items swiped in a carousel (carousel_slider's CarouselSlider with CarouselOptions, its controller kept in the page state), in a Container of its width and height. Its children are its pages: each a PlaceholderWidget (\"Carousel Page\") whose one child is the item (a photo on a new Carousel, which has three); they may be generated from a list. Keep at least one page. The Control Carousel action moves it.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9d8}'),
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
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    (0..3).map(|_| Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Image).with(|p| {
        p.width_mode = SizeMode::Fill;
        p.height_mode = SizeMode::Fill;
        *p.radius_mut() = 8.0;
        *p.image_fit_mut() = crate::core::model::ImageFit::Cover;
        *p.image_path_mut() = crate::core::model::default_photo();
    })])).collect()
}

macro_rules! carousel_value {
    ($name:literal, $label:literal, $ty:expr, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: false, help: $help, binding: $binding, fields: &[concat!("carousel.", stringify!($field))],
            get: |p| json!(p.carousel().$field), set: |p, v| { p.carousel_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! carousel_not {
    ($name:literal, $label:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Bool, optional: false, help: $help, binding: $binding, fields: &[concat!("carousel.", stringify!($field))],
            get: |p| json!(!p.carousel().$field), set: |p, v| { p.carousel_mut().$field = !from::<bool>($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 11] = [
    PropSpec { name: "scrollDirection", label: "Axis", ty: PropType::Choice(&["horizontal", "vertical"]), optional: false, help: "the items' axis", binding: None,
        fields: &["carousel.vertical"], get: |p| super::page_view::axis_value(p.carousel().vertical),
        set: |p, v| { p.carousel_mut().vertical = super::page_view::axis_from("scrollDirection", v)?; Ok(()) }, ff: None, dart: None },
    carousel_value!("initialPage", "Initial index", PropType::Integer, initial_index, Some("initial_index"), "the item shown first, at most the last page (its variable too)").with_ff("carousel.initialPageIndexValue"),
    carousel_value!("enableInfiniteScroll", "Loop carousel contents", PropType::Bool, loop_items, None, "the items loop continuously").with_ff("carousel.infiniteScrollValue"),
    carousel_not!("disableCenter", "Wrap items in Center widget", center_items, Some("center_items"),
        "true: the items aren't wrapped in a Center (the panel's Wrap items in Center widget switch, inverted); the ⚙ (center_items) holds that switch's value"),
    carousel_value!("viewportFraction", "Viewport fraction", PropType::Number, viewport_fraction, Some("viewport_fraction"), "the share of the viewport each item takes").with_ff("carousel.viewportFractionValue"),
    carousel_value!("enlargeFactor", "Shrink factor", PropType::Number, shrink_factor, Some("shrink_factor"), "how much the items beside the centre one shrink; 0 turns enlargeCenterPage off").with_ff("carousel.shrinkFactorValue"),
    carousel_value!("autoPlay", "Enable auto play", PropType::Bool, auto_play, Some("auto_play"), "the items move on by themselves"),
    carousel_value!("autoPlayAnimationDuration", "Duration", PropType::Integer, auto_play_duration_ms, Some("auto_play_duration"),
        "the move to the next item, in milliseconds (written while autoPlay or its variable)"),
    carousel_value!("autoPlayDelay", "Delay", PropType::Integer, auto_play_delay_ms, Some("auto_play_delay"),
        "the pause on an item, in milliseconds: autoPlayInterval is autoPlayAnimationDuration plus this (written while autoPlay or its variable)"),
    carousel_not!("pauseAutoPlayInFiniteScroll", "Replay after last item", replay, None, "auto play stops at the end of a looping carousel (false: it replays: the panel's Replay after last item); written while autoPlay or its variable"),
    super::page_view::ACTIVE_PAGE,
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let c = p.carousel();
    let count = n.children.len().max(1);
    let items = g.block(ind + 2, |g, at| {
        g.line(at, "items:");
        if !g.dynamic_list(n, at + 1, "", None) { g.list(&n.children, at + 1); }
    });
    let bound = |key: &str| crate::core::bindings::dart_value(g.project, p, key);
    let shrink = bound("shrink_factor");
    let auto_play = bound("auto_play");
    let mut options = Call::new("CarouselOptions")
        .arg("initialPage", match crate::core::bindings::dart_value(g.project, p, "initial_index") { Some(i) => format!("({i}).toInt().clamp(0, {})", count - 1), None => (c.initial_index as usize).min(count - 1).to_string() })
        .arg("viewportFraction", g.number(p, "viewport_fraction", c.viewport_fraction).to_string())
        .arg("disableCenter", bound("center_items").map(|v| format!("!({v})")).unwrap_or_else(|| (!c.center_items).to_string()))
        .arg("enlargeCenterPage", shrink.as_ref().map(|v| format!("({v}) != 0")).unwrap_or_else(|| (c.shrink_factor != 0.0).to_string()))
        .arg("enlargeFactor", g.number(p, "shrink_factor", c.shrink_factor).to_string())
        .arg("enableInfiniteScroll", c.loop_items.to_string())
        .arg("scrollDirection", if c.vertical { "Axis.vertical" } else { "Axis.horizontal" })
        .arg("autoPlay", auto_play.clone().unwrap_or_else(|| c.auto_play.to_string()));
    if c.auto_play || auto_play.is_some() {
        let (duration, delay) = (g.integer(p, "auto_play_duration", c.auto_play_duration_ms), g.integer(p, "auto_play_delay", c.auto_play_delay_ms));
        options = options.arg_block(vec![(Some(0), format!("autoPlayAnimationDuration: Duration(milliseconds: {duration}), autoPlayInterval: Duration(milliseconds: ({duration} + {delay})), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: {},",
            !c.replay))]);
    }
    let slider = Call::new("CarouselSlider")
        .arg_block(items)
        .arg("carouselController", format!("_carouselControllers['{}'] ??= CarouselSliderController()", n.id))
        .arg_call("options", options);
    let mut container = Call::new("Container");
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { container = container.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { container = container.arg("height", h); }
    container.arg_call("child", slider)
}

pub(crate) fn ease_out(t: f64) -> f64 {
    let cubic = |a: f64, b: f64, m: f64| 3.0 * a * (1.0 - m) * (1.0 - m) * m + 3.0 * b * (1.0 - m) * m * m + m * m * m;
    if t <= 0.0 || t >= 1.0 {
        return t.clamp(0.0, 1.0);
    }
    let (mut start, mut end) = (0.0f64, 1.0f64);
    loop {
        let mid = (start + end) / 2.0;
        let estimate = cubic(0.0, 0.58, mid);
        if (t - estimate).abs() < 0.001 {
            return cubic(0.0, 1.0, mid);
        }
        if estimate < t { start = mid } else { end = mid }
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Carousel).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["scrollDirection"]["default"], json!("horizontal"));
        assert_eq!((&props["initialPage"]["default"], &props["enableInfiniteScroll"]["default"], &props["disableCenter"]["default"]), (&json!(1), &json!(true), &json!(true)));
        assert_eq!((&props["viewportFraction"]["default"], &props["enlargeFactor"]["default"]), (&json!(0.5), &json!(0.25)));
        assert_eq!(props["disableCenter"]["bindable"], json!("center_items"));
        assert_eq!((&props["autoPlay"]["default"], &props["autoPlayAnimationDuration"]["default"], &props["autoPlayDelay"]["default"]), (&json!(false), &json!(800), &json!(4000)));
        assert_eq!(props["pauseAutoPlayInFiniteScroll"]["default"], json!(true));
        assert_eq!(props["activePage"]["default"], Value::Null);
        let description = schema["description"].as_str().unwrap();
        for word in ["PlaceholderWidget", "Carousel Page", "CarouselSlider", "Control Carousel"] {
            assert!(description.contains(word), "{word}");
        }
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Carousel");
        let carousel = Node::new(Kind::Carousel);
        let id = carousel.id;
        p.pages[0].root.children.push(carousel);
        set(&mut p, id, json!({ "scrollDirection": "vertical", "initialPage": 9, "enableInfiniteScroll": false, "disableCenter": false, "viewportFraction": 0.8, "enlargeFactor": 0,
            "autoPlay": true, "autoPlayAnimationDuration": 1200, "autoPlayDelay": 3000, "pauseAutoPlayInFiniteScroll": false, "activePage": 2 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        let c = n.props.carousel();
        assert!(c.vertical && !c.loop_items && c.center_items && c.auto_play && c.replay);
        assert_eq!((c.initial_index, c.viewport_fraction, c.shrink_factor, c.auto_play_duration_ms, c.auto_play_delay_ms), (9, 0.8, 0.0, 1200, 3000));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["child: CarouselSlider(", &format!("carouselController: _carouselControllers['{id}'] ??= CarouselSliderController(),"), "initialPage: 2,", "viewportFraction: 0.8,",
            "disableCenter: false,", "enlargeCenterPage: false,", "enlargeFactor: 0,", "enableInfiniteScroll: false,", "scrollDirection: Axis.vertical,", "autoPlay: true,",
            "autoPlayAnimationDuration: Duration(milliseconds: 1200), autoPlayInterval: Duration(milliseconds: (1200 + 3000)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: false,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["disableCenter"], &view["props"]["pauseAutoPlayInFiniteScroll"], &view["props"]["activePage"]), (&json!(false), &json!(false), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("carousel") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, id, json!({ "autoPlay": false })).unwrap();
        assert!(!crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("autoPlayAnimationDuration"));
        for (prop, wrong, message) in [("scrollDirection", json!("up"), "\"scrollDirection\" is one of horizontal, vertical"), ("initialPage", json!(-1), "\"initialPage\" can't be -1"),
            ("disableCenter", json!("yes"), "\"disableCenter\" can't be \"yes\""), ("autoPlayDelay", json!(1.5), "\"autoPlayDelay\" can't be 1.5")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }

    #[test]
    fn the_panel_variables_are_exported() {
        let mut p = Project::blank("Carousel");
        for (name, ty, value) in [("flag", crate::core::model::VarType::Boolean, "true"), ("value", crate::core::model::VarType::Double, "0.5"), ("count", crate::core::model::VarType::Integer, "500")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut carousel = Node::new(Kind::Carousel);
        for (key, name, ty) in [("center_items", "flag", "Boolean"), ("viewport_fraction", "value", "Double"), ("shrink_factor", "value", "Double"), ("auto_play", "flag", "Boolean"),
            ("auto_play_duration", "count", "Integer"), ("auto_play_delay", "count", "Integer")] {
            carousel.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(carousel);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["viewportFraction: (value).toDouble(),", "disableCenter: !(flag),", "enlargeCenterPage: (value) != 0,",
            "enlargeFactor: (value).toDouble(),", "autoPlay: flag,",
            "autoPlayAnimationDuration: Duration(milliseconds: (count).toInt()), autoPlayInterval: Duration(milliseconds: ((count).toInt() + (count).toInt())), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: true,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
    }
}
