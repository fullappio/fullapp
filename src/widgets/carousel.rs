//! Carousel in the widget registry (PLAN_MIGRATION.md, phase 4, family 5).
//!
//! A Carousel is CarouselCodeGen.internalGenerateCode (0x422410): a Container sized like the widget (width / height,
//! the common stored fields) holding a carousel_slider CarouselSlider of its items (or the generated list), its
//! controller in the page state (`_ffCarouselControllers`, crate::variable_sources, only where a carousel is) and its
//! CarouselOptions. The package (carousel_slider, exported by flutter_flow_widgets.dart) stays in codegen::PACKAGES;
//! the Control Carousel action stays in actions.rs. Its children are its pages: each a PlaceholderWidget ("Carousel
//! Page") holding the item (three photos on a new Carousel, extra::default_children; the last page can't be deleted,
//! FlowApp). The "Active Page" selector above Visibility is PageView's (crate::widgets::page_view::active_page).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the panel's ⚙ (Wrap items in Center widget, Viewport fraction, Shrink
//! factor, Enable auto play, Duration, Delay) are shown and saved, never exported; Replay has no row in the panel; a
//! width or height from a variable is also a SizedBox around it.

use super::panel::{Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::{LUCIDE_CHEVRON_DOWN, LUCIDE_CHEVRON_RIGHT, MUTED, TEXT};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use crate::right::{dropdown, size_pair, title_info, toggle, value_box};
use egui::{vec2, Align2, FontId, RichText, Sense, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Carousel,
    description: "Items swiped in a carousel (carousel_slider's CarouselSlider with CarouselOptions, its controller kept in the page state), in a Container of its width and height. Its children are its pages: each a PlaceholderWidget (\"Carousel Page\") whose one child is the item (a photo on a new Carousel, which has three); they may be generated from a list. Keep at least one page. The Control Carousel action moves it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// A switch or a number of the Carousel's settings (`carousel.<field>`).
macro_rules! carousel_value {
    ($name:literal, $label:literal, $ty:expr, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: false, help: $help, binding: $binding, fields: &[concat!("carousel.", stringify!($field))],
            get: |p| json!(p.carousel.$field), set: |p, v| { p.carousel.$field = from($name, v)?; Ok(()) } }
    };
}

/// A switch the export writes negated (CarouselOptions' disableCenter, pauseAutoPlayInFiniteScroll).
macro_rules! carousel_not {
    ($name:literal, $label:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Bool, optional: false, help: $help, binding: $binding, fields: &[concat!("carousel.", stringify!($field))],
            get: |p| json!(!p.carousel.$field), set: |p, v| { p.carousel.$field = !from::<bool>($name, v)?; Ok(()) } }
    };
}

static PROPS: [PropSpec; 11] = [
    PropSpec { name: "scrollDirection", label: "Axis", ty: PropType::Choice(&["horizontal", "vertical"]), optional: false, help: "the items' axis", binding: None,
        fields: &["carousel.vertical"], get: |p| super::page_view::axis_value(p.carousel.vertical),
        set: |p, v| { p.carousel.vertical = super::page_view::axis_from("scrollDirection", v)?; Ok(()) } },
    carousel_value!("initialPage", "Initial index", PropType::Integer, initial_index, None, "the item shown first, at most the last page"),
    carousel_value!("enableInfiniteScroll", "Loop carousel contents", PropType::Bool, loop_items, None, "the items loop continuously"),
    carousel_not!("disableCenter", "Wrap items in Center widget", center_items, Some("center_items"),
        "true: the items aren't wrapped in a Center (the panel's Wrap items in Center widget switch, inverted); the ⚙ (center_items) holds that switch's value and isn't exported"),
    carousel_value!("viewportFraction", "Viewport fraction", PropType::Number, viewport_fraction, Some("viewport_fraction"), "the share of the viewport each item takes; its ⚙ isn't exported"),
    carousel_value!("enlargeFactor", "Shrink factor", PropType::Number, shrink_factor, Some("shrink_factor"), "how much the items beside the centre one shrink; 0 turns enlargeCenterPage off; its ⚙ isn't exported"),
    carousel_value!("autoPlay", "Enable auto play", PropType::Bool, auto_play, Some("auto_play"), "the items move on by themselves; its ⚙ isn't exported"),
    carousel_value!("autoPlayAnimationDuration", "Duration", PropType::Integer, auto_play_duration_ms, Some("auto_play_duration"),
        "the move to the next item, in milliseconds (written while autoPlay); its ⚙ isn't exported"),
    carousel_value!("autoPlayDelay", "Delay", PropType::Integer, auto_play_delay_ms, Some("auto_play_delay"),
        "the pause on an item, in milliseconds: autoPlayInterval is autoPlayAnimationDuration plus this (written while autoPlay); its ⚙ isn't exported"),
    carousel_not!("pauseAutoPlayInFiniteScroll", "Replay", replay, None, "auto play stops at the end of a looping carousel (false: it replays); written while autoPlay; no row in the panel"),
    super::page_view::ACTIVE_PAGE,
];

/// The Carousel Properties section (FFCarouselClass.internalPropertyEditors 0xccb064, right/strips/carousel).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

/// The Width | Height pair, Axis, Initial index (half width), the two switches, Viewport fraction ⚙ | Shrink factor
/// ⚙, then "Auto Play Properties" (its own fold) with Enable auto play ⚙ and Animation Settings: Duration ⚙ | Delay ⚙.
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    size_pair(ui, k, id, p, bindings, choices);
    let c = &mut p.carousel;
    ui.label(RichText::new("Axis").color(MUTED).size(12.5));
    dropdown(ui, if c.vertical { "Vertical" } else { "Horizontal" }, |ui| {
        for (v, t) in [(false, "Horizontal"), (true, "Vertical")] { if ui.selectable_label(c.vertical == v, t).clicked() { c.vertical = v; ui.close(); } }
    });
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row(ui, "Initial index", k, id, bindings, choices, |ui| { let mut v = c.initial_index as f32; if value_box(ui, ("car-index", id), &mut v) { c.initial_index = v.max(0.0) as u32; } });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("Loop carousel contents").color(MUTED).size(12.5)).on_hover_text("Have the contents of the carousel loop continuously.");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { toggle(ui, &mut c.loop_items); });
    });
    crate::bindings::row_inline(ui, "Wrap items in Center widget", id, "center_items", VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut c.center_items).on_hover_text("Wrap the items of this carousel with a Center widget."); });
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Viewport fraction", id, "viewport_fraction", VarType::Double, bindings, choices, |ui| { value_box(ui, ("car-vf", id), &mut c.viewport_fraction); });
        crate::bindings::row_keyed(&mut cols[1], "Shrink factor", id, "shrink_factor", VarType::Double, bindings, choices, |ui| { value_box(ui, ("car-sf", id), &mut c.shrink_factor); });
    });
    let fold = ui.make_persistent_id(("carousel-autoplay", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(true);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "Auto Play Properties", FontId::new(13.0, crate::render::bold_family()), TEXT);
    ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, (if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }).to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    title_info(ui, r, ui.rect_contains_pointer(r), ui.painter().layout_no_wrap("Auto Play Properties".into(), FontId::new(13.0, crate::render::bold_family()), TEXT).size().x, "Auto Play Options.");
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
    if open {
        crate::bindings::row_keyed(ui, "Enable auto play", id, "auto_play", VarType::Boolean, bindings, choices, |ui| {
            ui.checkbox(&mut c.auto_play, RichText::new("Enable auto play").color(TEXT).size(12.5)).on_hover_text("Enable the auto play feature of the carousel.");
        });
        ui.label(RichText::new("Animation Settings").font(FontId::new(12.5, crate::render::bold_family())).color(TEXT));
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Duration", id, "auto_play_duration", VarType::Integer, bindings, choices, |ui| {
                let mut v = c.auto_play_duration_ms as f32;
                if value_box(ui, ("car-dur", id), &mut v) { c.auto_play_duration_ms = v.max(0.0) as u32; }
            });
            crate::bindings::row_keyed(&mut cols[1], "Delay", id, "auto_play_delay", VarType::Integer, bindings, choices, |ui| {
                let mut v = c.auto_play_delay_ms as f32;
                if value_box(ui, ("car-delay", id), &mut v) { c.auto_play_delay_ms = v.max(0.0) as u32; }
            });
        });
    }
}

/// `Container(width, height, child: CarouselSlider(items:` its children or the generated list, the controller
/// (`_ffCarouselControllers`), `options: CarouselOptions(…)))` for a call written at `ind`: the initial page (at most
/// the last), the viewport fraction and enlarge factor as stored (`{}`: `0.5`, `0`), disableCenter and enlargeCenterPage
/// from the switches, the loop, the axis, autoPlay, and with it its settings on one line, the replay switch written
/// negated (0x422c80: `^ 16` on the boolean).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let c = &p.carousel;
    let count = n.children.len().max(1);
    // The slider's arguments are written at ind + 2.
    let items = g.block(ind + 2, |g, at| {
        g.line(at, "items:");
        if !g.dynamic_list(n, at + 1, "", None) { g.list(&n.children, at + 1); }
    });
    let mut options = Call::new("CarouselOptions")
        .arg("initialPage", (c.initial_index as usize).min(count - 1).to_string())
        .arg("viewportFraction", c.viewport_fraction.to_string())
        .arg("disableCenter", (!c.center_items).to_string())
        .arg("enlargeCenterPage", (c.shrink_factor != 0.0).to_string())
        .arg("enlargeFactor", c.shrink_factor.to_string())
        .arg("enableInfiniteScroll", c.loop_items.to_string())
        .arg("scrollDirection", if c.vertical { "Axis.vertical" } else { "Axis.horizontal" })
        .arg("autoPlay", c.auto_play.to_string());
    if c.auto_play {
        options = options.arg_block(vec![(Some(0), format!("autoPlayAnimationDuration: Duration(milliseconds: {}), autoPlayInterval: Duration(milliseconds: ({} + {})), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: {},",
            c.auto_play_duration_ms, c.auto_play_duration_ms, c.auto_play_delay_ms, !c.replay))]);
    }
    let slider = Call::new("CarouselSlider")
        .arg_block(items)
        .arg("carouselController", format!("_ffCarouselControllers['{}'] ??= CarouselSliderController()", n.id))
        .arg_call("options", options);
    let mut container = Call::new("Container");
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { container = container.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { container = container.arg("height", h); }
    container.arg_call("child", slider)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Carousel).unwrap();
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
        crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    /// The agent's props reach the Carousel and its CarouselOptions; wrong values are refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Carousel");
        let carousel = Node::new(Kind::Carousel);
        let id = carousel.id;
        p.pages[0].root.children.push(carousel);
        set(&mut p, id, json!({ "scrollDirection": "vertical", "initialPage": 9, "enableInfiniteScroll": false, "disableCenter": false, "viewportFraction": 0.8, "enlargeFactor": 0,
            "autoPlay": true, "autoPlayAnimationDuration": 1200, "autoPlayDelay": 3000, "pauseAutoPlayInFiniteScroll": false, "activePage": 2 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        let c = &n.props.carousel;
        assert!(c.vertical && !c.loop_items && c.center_items && c.auto_play && c.replay);
        assert_eq!((c.initial_index, c.viewport_fraction, c.shrink_factor, c.auto_play_duration_ms, c.auto_play_delay_ms), (9, 0.8, 0.0, 1200, 3000));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        for line in ["child: CarouselSlider(", &format!("carouselController: _ffCarouselControllers['{id}'] ??= CarouselSliderController(),"), "initialPage: 2,", "viewportFraction: 0.8,",
            "disableCenter: false,", "enlargeCenterPage: false,", "enlargeFactor: 0,", "enableInfiniteScroll: false,", "scrollDirection: Axis.vertical,", "autoPlay: true,",
            "autoPlayAnimationDuration: Duration(milliseconds: 1200), autoPlayInterval: Duration(milliseconds: (1200 + 3000)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: false,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["disableCenter"], &view["props"]["pauseAutoPlayInFiniteScroll"], &view["props"]["activePage"]), (&json!(false), &json!(false), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("carousel") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, id, json!({ "autoPlay": false })).unwrap();
        assert!(!crate::codegen::page_file(&p, &p.pages[0]).text.contains("autoPlayAnimationDuration"));
        for (prop, wrong, message) in [("scrollDirection", json!("up"), "\"scrollDirection\" is one of horizontal, vertical"), ("initialPage", json!(-1), "\"initialPage\" can't be -1"),
            ("disableCenter", json!("yes"), "\"disableCenter\" can't be \"yes\""), ("autoPlayDelay", json!(1.5), "\"autoPlayDelay\" can't be 1.5")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }
}
