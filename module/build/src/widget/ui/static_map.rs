pub(crate) use crate::widget::static_map::*;
use crate::export::codegen::Gen;
use crate::core::model::Node;
use crate::editor::property::widget_specs::R;
use super::panel::{Editor, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::StaticMap, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static IMAGE: [Row; 1] = [Row::Editor(Editor::Custom(image_panel))];
pub(crate) static SECTIONS: [Section; 1] = [Section::Titled("Static Map Image", "width height border radius cached box fit", &IMAGE)];
fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 0); }
fn image_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows as ff;
    let mut f = ff::Form::begin(ui);
    ff::stored_size(ui, ctx, &mut f, true);
    ff::border_radius(ui, ctx, &mut f, "radius", false, false);
    let rows = crate::editor::property::widget_specs::rows(ctx.kind);
    let tail: Vec<R> = rows.iter().filter(|r| matches!(r.key, "cached" | "fit")).copied().collect();
    ff::rows_in(ui, ctx, &mut f, &tail);
    f.finish(ui);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::core::model::ImageFit as Fit;
    let p = &n.props;
    let (w, h) = crate::render::layout::reserved::dims(cx, p);
    let (w, h) = (w.unwrap_or(p.width as f64), h.unwrap_or(p.height as f64));
    if cx.mode == crate::render::layout::Mode::Builder && crate::editor::property::widget_specs::text(p, n.kind, "key").trim().is_empty() && !p.bindings.contains_key("key") {
        return crate::render::layout::reserved::painted_sized(cx, n, Some(w), Some(h), crate::render::layout::prim::LeafRule::Biggest);
    }
    let call = code(&Gen::new(cx.project), n).flat();
    let after = |marker: &str| call.split_once(marker).map(|(_, rest)| rest.to_string());
    let url = picture_url(&call);
    let radius = after("BorderRadius.circular(").and_then(|r| r.split_once(')').and_then(|(v, _)| v.trim().parse::<f64>().ok())).unwrap_or(0.0);
    let fit_name = after("fit: BoxFit.").map(|f| f.chars().take_while(|c| c.is_alphanumeric()).collect::<String>()).unwrap_or_else(|| "cover".into());
    let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
    crate::render::layout::reserved::image(cx, &url, Some(w), Some(h), fit, radius)
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn a_map_that_fails_to_load_shows_the_image_error() {
        use crate::render::layout::Mode;
        let mut p = Project::blank("Static");
        let mut map = Node::new(Kind::StaticMap);
        map.props.spec.insert("key".into(), "pk.wrong".into());
        p.pages[0].root.children.push(map.clone());
        let url = super::picture_url(&super::code(&crate::export::codegen::Gen::new(&p), &map).flat());
        assert!(url.starts_with("https://api.mapbox.com/") && url.ends_with("access_token=pk.wrong"), "{url}");
        let rt = crate::editor::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        crate::render::media::preset(&ctx, &url, crate::render::media::ImageState::Loading);
        let (_, _, names) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(names.contains(&"RenderImage") && !names.contains(&"Placeholder"), "{names:?}");
        crate::render::media::preset(&ctx, &url, crate::render::media::ImageState::Error("Could not download image.".into()));
        let (texts, _, names) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(names.contains(&"Placeholder") && names.contains(&"FittedBox") && !names.contains(&"RenderImage"), "{names:?}");
        assert_eq!(texts, ["Could not download image."]);
        let (_, _, names) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Builder);
        assert!(!names.contains(&"Placeholder"), "{names:?}");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::StaticMap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::static_map::SPEC.props.len());
        assert_eq!((&props["mapStyle"]["choices"], &props["apiKey"]["bindable"]), (&json!(["light", "dark", "outdoors", "streets", "satellite", "detailedSatellite"]), &json!("key")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Static");
        let map = Node::new(Kind::StaticMap);
        let id = map.id;
        p.pages[0].root.children.push(map);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "apiKey": "pk.abc", "lat": 48.856613, "lng": 2.352222, "mapStyle": "streets", "zoom": 14, "tilt": 30, "rotation": 45, "markerColor": "#FF0000",
            "borderRadius": 12, "fit": "contain", "cached": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ClipRRect(borderRadius: BorderRadius.circular(12.0), child: CachedNetworkImage(imageUrl: 'https://api.mapbox.com/styles/v1/mapbox/streets-v12/static/\
            pin-s+ff0000(2.352222,48.856613)/2.352222,48.856613,14,45,30/300x300@2x?access_token=pk.abc', width: 300.0, height: 300.0, fit: BoxFit.contain)),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["markerColor"], &view["props"]["lat"]), (&json!("#FF0000"), &json!(48.856613)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "markerUrl": "https://example.com/pin.png" })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("/static/url-https%3A%2F%2Fexample.com%2Fpin.png(2.352222,48.856613)/2.352222,48.856613,"));
        set(&mut p, json!({ "apiKey": null, "lat": null, "lng": null, "mapStyle": null, "zoom": null, "tilt": null, "rotation": null, "markerColor": null, "markerUrl": null,
            "borderRadius": null, "fit": null, "cached": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/\
            styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),"));
        let e = set(&mut p, json!({ "lat": "north" })).unwrap_err();
        assert!(e.contains("\"lat\" can't be \"north\""), "{e}");
    }

    #[test]
    fn variables_sizes_and_key_reach_the_url() {
        use crate::core::model::{SizeMode, VarType, Variable};
        let mut p = Project::blank("Static");
        for (name, ty) in [("value", VarType::Double), ("token", VarType::String), ("tint", VarType::Color)] { p.app_state.push(Variable::new(name, ty, "")); }
        let bind = |n: &mut Node, key: &str, name: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap()); };
        let mut map = Node::new(Kind::StaticMap);
        for (key, name) in [("key", "token"), ("lat", "value"), ("zoom", "value"), ("rotation", "value"), ("tilt", "value"), ("marker_color", "tint"), ("height", "value")] { bind(&mut map, key, name); }
        map.props.width = 80.0;
        map.props.spec.insert("width_unit".into(), "%".into());
        let mut plain = Node::new(Kind::StaticMap);
        plain.props.spec.insert("lat".into(), String::new());
        plain.props.width_mode = SizeMode::Fill;
        let mut url = Node::new(Kind::StaticMap);
        bind(&mut url, "marker_url", "token");
        url.props.spec.insert("key".into(), "pk".into());
        p.pages[0].root.children.extend([map, plain, url]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/pin-s+${(tint).toARGB32().toRadixString(16).padLeft(8, '0').substring(2)}\
            (-79.891704,$value)/-79.891704,$value,$value,$value,$value/\
            ${(MediaQuery.sizeOf(context).width * 0.80).clamp(1, 1280).toInt()}x${((value).toDouble()).clamp(1, 1280).toInt()}@2x?access_token=$token', \
            width: MediaQuery.sizeOf(context).width * 0.80, height: (value).toDouble(), fit: BoxFit.cover)),"), "{code}");
        assert!(code.contains("static/-79.891704,9.341465,12,0,0/${MediaQuery.sizeOf(context).width.clamp(1, 1280).toInt()}x300@2x?access_token=', width: double.infinity, height: 300.0,"), "{code}");
        assert!(code.contains("static/url-${Uri.encodeComponent((token).toString().trim())}(-79.891704,9.341465)/-79.891704,9.341465,12,0,0/300x300@2x?access_token=pk',"), "{code}");
        let issues: Vec<_> = p.pages[0].root.children.iter().map(|n| super::rules(&p, n).len()).collect();
        assert_eq!(issues, [0, 0, 0]);
    }
}
