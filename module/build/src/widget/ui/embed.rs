pub(crate) use crate::widget::embed::*;
use crate::export::codegen::Gen;
use crate::core::model::Node;
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static MUX: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::MuxBroadcast, panel: &super::mux_panel::PANEL, sections: &super::mux_panel::SECTIONS, build: Some(super::mux_panel::build) };
pub(crate) static AD_BANNER: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::AdBanner, panel: &AD_PANEL, sections: &AD_SECTIONS, build: Some(build_ad) };

static AD_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(ad_panel))];
static AD_DIMENSIONS: [Row; 1] = [Row::Editor(Editor::Custom(ad_dimensions))];
static AD_SECTIONS: [super::panel::Section; 1] = [super::panel::Section::Titled("Ad Banner Dimensions", "width height size", &AD_DIMENSIONS)];
fn ad_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as fr;
    use crate::core::model::VarType;
    let mut f = fr::Form::begin(ui);
    for (label, key) in [("iOS Ad Unit ID", "ios_ad_unit"), ("Android Ad Unit ID", "android_ad_unit")] {
        let cap = f.line();
        fr::label_var(ui, f.x, cap, &ff(label), Some((key, VarType::String)), ctx.id, ctx.bindings, ctx.choices);
        let cell = f.full(cap + 19.0);
        if fr::bound_chip(ui, cell, key, VarType::String, ctx.bindings) { continue; }
        let mut value = ctx.props.spec.get(key).cloned().unwrap_or_default();
        if fr::text_field(ui, cell, egui::Id::new(("ad-unit", ctx.id, key)), &mut value, "", 0.0).changed() {
            if value.is_empty() { ctx.props.spec.remove(key); } else { ctx.props.spec.insert(key.into(), value); }
        }
    }
    f.finish(ui);
}
fn ad_dimensions(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as fr;
    use crate::core::model::{SizeMode, VarType};
    use egui::{pos2, vec2, Id, Rect};
    let mut f = fr::Form::begin(ui);
    let cap = f.line_of(20.0, fr::FIELD);
    for (c, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        let bind = (c == 1).then_some(("height", VarType::Double));
        fr::label_var(ui, x, cap, &ff(label), bind, ctx.id, ctx.bindings, ctx.choices);
        let unit_key = format!("{key}_unit");
        let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
        if fr::units(ui, Id::new(("ad-units", ctx.id, key)), x + fr::HALF, cap, &mut percent) {
            if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
        }
        let cell = Rect::from_min_size(pos2(x, cap + 20.0), vec2(fr::HALF, fr::FIELD));
        if bind.is_some() && fr::bound_chip(ui, cell, "height", VarType::Double, ctx.bindings) { continue; }
        let p = &mut *ctx.props;
        let (mode, v) = if c == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
        if let Some(new) = fr::size_field(ui, cell, Id::new(("ad-size", ctx.id, key)), value, c == 1, &fullapp_i18n::t!("build-panel-embed-infinite-height")) {
            let (m, val) = match new { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
            if c == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
    f.finish(ui);
}
pub fn build_ad(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::{compose, geom::Alignment, reserved, style};
    let (w, h) = reserved::dims(cx, &n.props);
    let (color, text, size, ink) = if cx.mode == crate::render::layout::Mode::Builder {
        (0xFFA2_A2A2, "AdMob Banner".to_string(), 14.0, 0xFF14_1414)
    } else {
        let call = crate::render::layout::forms::Dart::parse(&ad_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
        let ios = cx.platform == crate::render::layout::Platform::Ios;
        let unit = call.get(if ios { "iOSAdUnitID" } else { "androidAdUnitID" }).is_some();
        let test = call.flag("showsTestAd") == Some(true);
        let mut text = "Ad Loading... \n\n".to_string();
        if !test && !unit {
            text = format!("Set the {} Ad Unit ID of this AdBanner, or turn on Show Test Ads in Settings > AdMob.", if ios { "iOS" } else { "Android" });
        } else if test {
            text.push_str("If this takes a long time, you may have to check whether the ad is being covered from a parent widget. For example, a larger width than the device screen size or a large border radius encompassing the ad banner may stop ads from loading.\n\nIf a full-width banner is desired for your app, leave the width and height of the AdBanner widget empty. AdBanner will automatically match the size of the banner to the device screen.");
        }
        (0xFF00_0000, text, 10.0, 0xFFFF_FFFF)
    };
    let span = style::material_span(text, style::BODY_MEDIUM, Some(size), 400, Some(ink));
    let label = reserved::span_text(cx, span, TextAlign::Start, None);
    let padded = compose::padding(&mut cx.tree, crate::render::layout::geom::Edges::all(8.0), Some(label));
    let filled = compose::container(&mut cx.tree, compose::ContainerSpec { color: Some(color), alignment: Some(Alignment::CENTER), child: Some(padded), ..Default::default() });
    compose::sized_box(&mut cx.tree, w, h, Some(filled))
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::MuxBroadcast).unwrap();
        assert_eq!(schema["props"].as_object().unwrap().len(), super::super::mux_panel::PROPS.len(), "{schema}");
        assert!(schema["description"].as_str().unwrap().contains("FullMuxBroadcast"), "{schema}");
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::AdBanner).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::AD_PROPS.len(), "{schema}");
        assert!(props.contains_key("iOSAdUnitID") && props.contains_key("androidAdUnitID"), "{schema}");
        assert!(schema["description"].as_str().unwrap().contains("FullAdBanner"), "{schema}");
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Embeds");
        let (mux, ad) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::AdBanner));
        let (mux_id, ad_id) = (mux.id, ad.id);
        p.pages[0].root.children.extend([mux, ad]);
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, mux_id, json!({ "height": 300.0, "height_mode": "Fixed" })).unwrap();
        set(&mut p, ad_id, json!({ "height": 90.0, "width": 320.0, "width_mode": "Fixed" })).unwrap();
        p.pages[0].root.find_mut(ad_id).unwrap().props.spec.remove("width_unit");
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(height: 300.0, startColor: context.appColors.primary),") && code.contains("FullAdBanner(width: 320.0, height: 90.0, showsTestAd: true),"), "{code}");
        set(&mut p, ad_id, json!({ "iOSAdUnitID": "ca-app-pub-1/2", "androidAdUnitID": "ca-app-pub-1/3" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullAdBanner(width: 320.0, height: 90.0, showsTestAd: true, iOSAdUnitID: 'ca-app-pub-1/2', androidAdUnitID: 'ca-app-pub-1/3'),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(ad_id).unwrap());
        assert_eq!((&view["props"]["iOSAdUnitID"], &view["props"]["androidAdUnitID"]), (&json!("ca-app-pub-1/2"), &json!("ca-app-pub-1/3")), "{view}");
        assert!(set(&mut p, ad_id, json!({ "adUnitId": "x" })).is_err());
    }

    #[test]
    fn stand_ins_take_their_size_modes() {
        use crate::core::model::SizeMode;
        let mut p = Project::blank("Embeds");
        let (mut fill, mut unset) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::MuxBroadcast));
        fill.props.height_mode = SizeMode::Fill;
        unset.props.height_mode = SizeMode::Auto;
        let mut ad = Node::new(Kind::AdBanner);
        crate::widget::palette_defaults(&mut ad);
        p.pages[0].root.children.extend([fill, unset, ad]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(height: double.infinity, startColor: context.appColors.primary),"), "{code}");
        assert!(code.contains("FullMuxBroadcast(startColor: context.appColors.primary),"), "{code}");
        assert!(code.contains("FullAdBanner(width: MediaQuery.sizeOf(context).width * 1.00, height: 50.0, showsTestAd: true),"), "{code}");
    }

    fn admob_project() -> (Project, u64) {
        let mut p = Project::blank("Ads");
        for (key, value) in [(crate::core::project_setting::admob::ENABLED.key(), "true"), (&crate::core::project_setting::admob::ANDROID_APP, "ca-app-pub-9~1"), (&crate::core::project_setting::admob::IOS_APP, "ca-app-pub-9~2")] {
            key.set(&mut p, value);
        }
        let mut ad = Node::new(Kind::AdBanner);
        crate::widget::palette_defaults(&mut ad);
        ad.props.spec.insert("android_ad_unit".into(), "ca-app-pub-9/10".into());
        let id = ad.id;
        p.pages[0].root.children.push(ad);
        (p, id)
    }

    #[test]
    fn ad_banner_exports_a_google_mobile_ads_banner() {
        let (mut p, _) = admob_project();
        let page = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(page.contains("FullAdBanner(width: MediaQuery.sizeOf(context).width * 1.00, height: 50.0, showsTestAd: true, androidAdUnitID: 'ca-app-pub-9/10'),") && !page.contains("FullEmbed"), "{page}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("import 'package:google_mobile_ads/google_mobile_ads.dart';\n") && widgets.contains("class FullAdBanner extends StatefulWidget"), "{widgets}");
        assert!(widgets.contains("'ca-app-pub-3940256099942544/6300978111'") && widgets.contains("void adMobInitialize("), "{widgets}");
        assert!(crate::export::codegen::pubspec(&p).text.contains("\n  google_mobile_ads: 8.0.0\n"));
        let main = crate::export::codegen::main_file(&p).text;
        assert!(main.contains("import 'core/widgets.dart' show adMobInitialize;\n") && main.contains("  WidgetsFlutterBinding.ensureInitialized();\n  adMobInitialize();\n"), "{main}");
        for (key, value) in [(crate::core::project_setting::admob::TEST_ADS.key(), "false"), (crate::core::project_setting::admob::CHILD_DIRECTED.key(), "true"), (&crate::core::project_setting::admob::CONTENT_RATING, "PG")] {
            key.set(&mut p, value);
        }
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("showsTestAd: false, androidAdUnitID: 'ca-app-pub-9/10'),"));
        assert!(crate::export::codegen::main_file(&p).text.contains("  adMobInitialize(childDirected: true, maxAdContentRating: 'PG');\n"));
        p.pages[0].root.children.clear();
        assert!(!crate::export::codegen::widgets_file(&p).text.contains("google_mobile_ads") && !crate::export::codegen::pubspec(&p).text.contains("google_mobile_ads"));
        assert!(!crate::export::codegen::main_file(&p).text.contains("AdMob"));
    }

    #[test]
    fn ad_banner_without_keys_or_units_has_an_error() {
        let (mut p, id) = admob_project();
        let rules = |p: &Project| super::ad_rules(p, p.pages[0].root.find(id).unwrap());
        assert!(rules(&p).is_empty());
        crate::core::project_setting::admob::TEST_ADS.set(&mut p, false);
        assert_eq!(rules(&p), vec![(2, "AdBanner needs an iOS Ad Unit ID while Show Test Ads is off (Settings › AdMob).".to_string())]);
        crate::core::project_setting::admob::IOS_APP.set(&mut p, String::new());
        assert!(rules(&p).is_empty());
        crate::core::project_setting::admob::ANDROID_APP.set(&mut p, " ");
        let got = rules(&p);
        assert_eq!(got.len(), 1);
        assert!(got[0].1.starts_with("AdMob Config: AdMob banner requires either an iOS or Android AdMob app key."), "{got:?}");
    }

    #[test]
    fn ad_banner_app_keys_reach_the_platform_files() {
        let (mut p, _) = admob_project();
        let dir = crate::repo::root().join("target/test-scratch/admob-keys");
        let _ = std::fs::remove_dir_all(&dir);
        for path in ["android/app/src/main/AndroidManifest.xml", "ios/Runner/Info.plist"] {
            std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
            std::fs::write(dir.join(path), crate::editor::code::file_editor::template(&p, path)).unwrap();
        }
        let read = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap();
        assert_eq!(crate::setting::integration::admob::patch_admob(&p, &dir).len(), 2);
        assert!(crate::setting::integration::admob::patch_admob(&p, &dir).is_empty());
        let manifest = read("android/app/src/main/AndroidManifest.xml");
        assert_eq!(manifest.matches("<meta-data android:name=\"com.google.android.gms.ads.APPLICATION_ID\" android:value=\"ca-app-pub-9~1\" />").count(), 1, "{manifest}");
        assert!(manifest.find("APPLICATION_ID").unwrap() < manifest.find("</application>").unwrap());
        assert!(roxmltree::Document::parse(&manifest).is_ok());
        let plist = read("ios/Runner/Info.plist");
        assert_eq!(plist.matches("<key>GADApplicationIdentifier</key>\n\t<string>ca-app-pub-9~2</string>").count(), 1, "{plist}");
        p.pages[0].root.children.clear();
        assert_eq!(crate::setting::integration::admob::patch_admob(&p, &dir).len(), 2);
        assert!(!read("android/app/src/main/AndroidManifest.xml").contains("AdMob") && !read("ios/Runner/Info.plist").contains("GADApplicationIdentifier"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
