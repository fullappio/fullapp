//! MuxBroadcast and AdBanner in the widget registry (PLAN_MIGRATION.md, phase 4, family 6).
//!
//! MuxBroadcast is a widget of an online service (Mux's live streaming) that the export can't reproduce offline
//! (RESTE_A_FAIRE.md, « Impossible hors ligne »): it is written as the stand-in FullEmbed of widgets.dart (a
//! dark box naming what it is, always there: widgets::support::WIDGETS_BODY), of its height (fixed, a share of the screen, its
//! variable, filling; 16:9 of the width while unset, as the canvas). The Mux tokens of the settings (`mux.*`) aren't
//! read by the export.
//!
//! AdBanner is exported as the original does (AdBannerCodeGen, flutter_flow_ad_banner_template.dart): a
//! `FlutterFlowAdBanner(width:, height:, showsTestAd:, iOSAdUnitID:, androidAdUnitID:)` on the google_mobile_ads package
//! (widgets::dart_helpers::AD_BANNER_HELPER in widgets.dart, the package in pubspec.yaml), AdMob not being a
//! FlutterFlow service but Google's SDK in the app. Its settings: the widget's iOS / Android Ad Unit ID (the original's
//! panel rows), Settings › AdMob's Show Test Ads (`admob.test_ads`: Google's test banner, the unit IDs may then stay
//! empty), the app keys (`admob.android_app`, `admob.ios_app`: AndroidManifest.xml's APPLICATION_ID and Info.plist's
//! GADApplicationIdentifier, project_settings::patch_admob) and the request configuration (`admob.child_directed`,
//! `admob.under_age`, `admob.content_rating`: main.dart's `adMobInitialize`, which also calls
//! `MobileAds.instance.initialize()`). Nothing loads on the web or a desktop (the box of the banner's size stays
//! empty). Without an app key, or without a unit ID while test ads are off, the widget has an error (`ad_rules`).

use super::panel::{Editor, PanelCtx, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, Project};
use egui::{RichText, Ui};

pub static MUX: WidgetSpec = WidgetSpec {
    kind: Kind::MuxBroadcast,
    code: |g, n, _| super::Code::Call(mux_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A Mux live stream (MuxBroadcast). Offline, the export writes a stand-in box \"Live broadcast\" («embed») of the widget's height (16:9 of its width while unset); the Mux access tokens are in Settings › Mux Livestream. No props of its own: its size is the widget's width / height.",
    props: &[],
    rules: super::no_rules,
    panel: &MUX_PANEL,
    sections: &[],
    build: Some(build_mux),
};

pub static AD_BANNER: WidgetSpec = WidgetSpec {
    kind: Kind::AdBanner,
    code: |g, n, _| super::Code::Call(ad_code(g, n)),
    rows: &[],
    title: Some("Ad Properties"),
    packages: &[],
    stored: &[],
    description: "An AdMob banner ad (AdBanner), exported as the original's «ad_banner» (google_mobile_ads) of the widget's width and height (50 high when new): Google's test banner while Settings › AdMob › Show Test Ads is on, else this widget's iOS / Android ad unit; the AdMob app keys are in Settings › AdMob. Ads show on Android and iOS only.",
    props: &AD_PROPS,
    rules: ad_rules,
    panel: &AD_PANEL,
    sections: &AD_SECTIONS,
    build: Some(build_ad),
};

/// The original's AdBanner panel rows (FFAdBanner iOSAdUnitID / androidAdUnitID).
static AD_PROPS: [PropSpec; 2] = [
    spec_prop!("iOSAdUnitID", "iOS Ad Unit ID", PropType::Text, SpecValue::Text, "ios_ad_unit", Some("ios_ad_unit"), "the AdMob banner ad unit shown on iOS while test ads are off (Settings › AdMob › Show Test Ads); null or \"\": none"),
    spec_prop!("androidAdUnitID", "Android Ad Unit ID", PropType::Text, SpecValue::Text, "android_ad_unit", Some("android_ad_unit"), "the AdMob banner ad unit shown on Android while test ads are off; null or \"\": none"),
];
static AD_DIMENSIONS: [Row; 1] = [Row::Editor(Editor::Custom(ad_dimensions))];
static AD_SECTIONS: [super::panel::Section; 1] = [super::panel::Section::Titled("Ad Banner Dimensions", "width height size", &AD_DIMENSIONS)];

/// Ad Properties (40-adbanner): iOS Ad Unit ID ⚙ and Android Ad Unit ID ⚙; Ad Banner Dimensions: Width (in % of the
/// screen when new, no ⚙ nor ∞) | Height ⚙ (∞).
static AD_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(ad_panel))];

fn mux_panel(ui: &mut Ui, _: &mut PanelCtx) {
    ui.label(RichText::new("Live streaming needs an online video account; Preview shows a stand-in.").color(MUTED).size(12.0));
}

/// The original's note (its "Properties for this ad banner." help, shortened) and the two ad unit IDs.
fn ad_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use crate::model::VarType;
    let mut f = ff::Form::begin(ui);
    for (label, key) in [("iOS Ad Unit ID", "ios_ad_unit"), ("Android Ad Unit ID", "android_ad_unit")] {
        let cap = f.line();
        ff::label_var(ui, f.x, cap, label, Some((key, VarType::String)), ctx.id, ctx.bindings, ctx.choices);
        let cell = f.full(cap + 19.0);
        if ff::bound_chip(ui, cell, key, VarType::String, ctx.bindings) { continue; }
        let mut value = ctx.props.spec.get(key).cloned().unwrap_or_default();
        if ff::text_field(ui, cell, egui::Id::new(("ad-unit", ctx.id, key)), &mut value, "", 0.0).changed() {
            if value.is_empty() { ctx.props.spec.remove(key); } else { ctx.props.spec.insert(key.into(), value); }
        }
    }
    f.finish(ui);
}

fn ad_dimensions(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use crate::model::{SizeMode, VarType};
    use egui::{pos2, vec2, Id, Rect};
    let mut f = ff::Form::begin(ui);
    let cap = f.line_of(20.0, ff::FIELD);
    for (c, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        let bind = (c == 1).then_some(("height", VarType::Double));
        ff::label_var(ui, x, cap, label, bind, ctx.id, ctx.bindings, ctx.choices);
        let unit_key = format!("{key}_unit");
        let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
        if ff::units(ui, Id::new(("ad-units", ctx.id, key)), x + ff::HALF, cap, &mut percent) {
            if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
        }
        let cell = Rect::from_min_size(pos2(x, cap + 20.0), vec2(ff::HALF, ff::FIELD));
    f.finish(ui);
        if bind.is_some() && ff::bound_chip(ui, cell, "height", VarType::Double, ctx.bindings) { continue; }
        let p = &mut *ctx.props;
        let (mode, v) = if c == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
        if let Some(new) = ff::size_field(ui, cell, Id::new(("ad-size", ctx.id, key)), value, c == 1, "Set to infinity (fill the available height)") {
            let (m, val) = match new { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
            if c == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
}

/// A banner's ad unit ID on `key` ("ios_ad_unit", "android_ad_unit"), trimmed; None while unset.
fn ad_unit<'a>(n: &'a Node, key: &str) -> Option<&'a str> {
    n.props.spec.get(key).map(|s| s.trim()).filter(|s| !s.is_empty())
}

/// Whether the project shows Google's test ads (Settings › AdMob › Show Test Ads, on until set).
fn test_ads(p: &Project) -> bool {
    crate::settings::get(p, "admob.test_ads", "true") == "true"
}

/// The original's AdBanner errors: no AdMob app key ("AdMob banner requires either an iOS or Android AdMob app key…",
/// the original's message; AdMob off counts as none), and, while test ads are off, a platform with an app key but no
/// ad unit ID (the banner couldn't load there).
fn ad_rules(p: &Project, n: &Node) -> Vec<(u8, String)> {
    let key = |k: &str| crate::settings::get(p, "admob.enabled", "false") == "true" && !crate::settings::get(p, k, "").trim().is_empty();
    let (android, ios) = (key("admob.android_app"), key("admob.ios_app"));
    if !android && !ios {
        return vec![(2, "AdMob Config: AdMob banner requires either an iOS or Android AdMob app key. Please navigate to the AdMob settings in App Settings to configure your app keys, or remove the AdBanner widget from your project.".into())];
    }
    let mut v = vec![];
    if !test_ads(p) {
        for (has_key, platform, unit) in [(ios, "iOS", "ios_ad_unit"), (android, "Android", "android_ad_unit")] {
            if has_key && ad_unit(n, unit).is_none() && !n.props.bindings.contains_key(unit) {
                v.push((2, format!("AdBanner needs an {platform} Ad Unit ID while Show Test Ads is off (Settings › AdMob).")));
            }
        }
    }
    v
}

/// Whether a page or component of the project has an AdBanner (google_mobile_ads, FlutterFlowAdBanner, the app keys).
pub fn uses_ad_banner(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { n.kind == Kind::AdBanner || n.children.iter().any(walk) }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

/// main.dart's start of the Mobile Ads SDK when the project has an AdBanner: `adMobInitialize(…)` with the
/// settings' request configuration (the original's adMobUpdateRequestConfiguration: Child-directed setting, Users under
/// the age of consent, Ad content filtering), each written only when set.
pub fn admob_initialize(project: &Project) -> Option<String> {
    let n = &crate::codegen::Names::STANDARD;
    if !uses_ad_banner(project) {
        return None;
    }
    let on = |k: &str| crate::settings::get(project, k, "false") == "true";
    let mut args = vec![];
    if on("admob.child_directed") {
        args.push("childDirected: true".to_string());
    }
    if on("admob.under_age") {
        args.push("underAgeOfConsent: true".to_string());
    }
    let rating = crate::settings::get(project, "admob.content_rating", "");
    if matches!(rating.as_str(), "G" | "PG" | "T" | "MA") {
        args.push(format!("maxAdContentRating: '{rating}'"));
    }
    // Settings › AdMob › Show GDPR Consent Dialog at App Launch.
    if on("admob.consent_at_launch") {
        args.push("showConsentAtLaunch: true".to_string());
    }
    Some(format!("{ad_mob_initialize}({})", args.join(", "), ad_mob_initialize = n.ad_mob_initialize))
}

/// `FullEmbed(kind: '…', url: ''` without its size.
fn stand_in_box(g: &Gen, kind: &str) -> Call {
    Call::new(g.names.embed).one_line().arg("kind", format!("'{kind}'")).arg("url", g.text(""))
}

/// A MuxBroadcast's stand-in: "Live broadcast", its height (a fixed one, a share of the screen, its variable, or the
/// space it fills); an unset height is the canvas' 16:9 of the width (an AspectRatio around it).
pub fn mux_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    match g.dimension(p, "height", p.height_mode, p.height) {
        Some(height) => stand_in_box(g, "Live broadcast").arg("height", height),
        None => Call::new("AspectRatio").one_line().arg("aspectRatio", "16 / 9").arg_call("child", stand_in_box(g, "Live broadcast").arg("height", "null")),
    }
}

/// An AdBanner: `FlutterFlowAdBanner(width: …, height: …, showsTestAd: …, iOSAdUnitID: '…', androidAdUnitID: '…')` on
/// one line, of the banner's width and height (across the page, 50 high when new); an unset ad unit ID isn't written.
pub fn ad_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let size = |key: &str, mode, value| g.dimension(p, key, mode, value).unwrap_or_else(|| "null".into());
    let mut c = Call::new(g.names.ad_banner).one_line()
        .arg("width", size("width", p.width_mode, p.width))
        .arg("height", size("height", p.height_mode, p.height))
        .arg("showsTestAd", test_ads(g.project).to_string());
    for (name, key) in [("iOSAdUnitID", "ios_ad_unit"), ("androidAdUnitID", "android_ad_unit")] {
        // The ID's ⚙: the variable's value.
        if let Some(value) = crate::bindings::dart_value(g.project, p, key) {
            c = c.arg(name, value);
        } else if let Some(id) = ad_unit(n, key) {
            c = c.arg(name, crate::localization::dart_string(id));
        }
    }
    c
}

/// `FullEmbed(kind:, url: '', width:, height:)` (widgets/support.rs `FullEmbed`): `Container(width:, height:, decoration:
/// BoxDecoration(color: Colors.black87, borderRadius: BorderRadius.circular(8)), child: Center(child: Column(mainAxisSize:
/// min, children: [Text(kind, style: TextStyle(color: Colors.white, fontSize: 16))])))`, the text in the Material's
/// `bodyMedium`; the url is always empty (no « Open » button).
pub fn stand_in_layout(cx: &mut crate::layout::BuildCx, n: &Node, width: Option<f64>, height: Option<f64>) -> crate::layout::BoxId {
    use crate::layout::geom::Axis;
    use crate::layout::prim::{FlexSpec, MainAxisSize};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::Decoration;
    use crate::layout::{compose, reserved, style};
    let kind = match n.kind {
        Kind::MuxBroadcast => "Live broadcast",
        Kind::AdBanner => "Ad banner",
        Kind::ChatPage => "Chat",
        _ => "AI chat",
    };
    let span = style::material_span(kind.into(), style::BODY_MEDIUM, Some(16.0), 400, Some(0xFFFF_FFFF));
    let label = reserved::span_text(cx, span, TextAlign::Start, None);
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, &[label]);
    let center = compose::center(&mut cx.tree, Some(column));
    let decoration = Decoration { color: Some(0xDD00_0000), border_radius: Some([8.0; 4]), ..Decoration::default() };
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, decoration: Some(decoration), child: Some(center), ..Default::default() })
}

pub fn build_mux(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let p = &n.props;
    match cx.dimension(p, "height", p.height_mode, p.height) {
        Some(h) => stand_in_layout(cx, n, None, Some(h)),
        None => {
            let b = stand_in_layout(cx, n, None, None);
            crate::layout::compose::aspect_ratio(&mut cx.tree, 16.0 / 9.0, Some(b))
        }
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FlutterFlowAdBanner` (widgets/dart_helpers.rs)
/// on the emulated phone before its ad arrives (the ad itself is Google's, online): `SizedBox(width:, height:) ›
/// Container(color: black, alignment: center) › Padding(8) › Text(loadingText, TextStyle(fontSize: 10, color: white))`,
/// the text the helper picks (no ad unit for the platform, test ads, or « Ad Loading... »). The editor shows the
/// original builder's grey « AdMob Banner » band instead.
pub fn build_ad(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::text::TextAlign;
    use crate::layout::{compose, geom::Alignment, reserved, style};
    let (w, h) = reserved::dims(cx, &n.props);
    let (color, text, size, ink) = if cx.mode == crate::layout::Mode::Builder {
        (0xFFA2_A2A2, "AdMob Banner".to_string(), 14.0, 0xFF14_1414)
    } else {
        let call = crate::layout::forms::Dart::parse(&ad_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
        let ios = cx.platform == crate::layout::Platform::Ios;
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
    let padded = compose::padding(&mut cx.tree, crate::layout::geom::Edges::all(8.0), Some(label));
    let filled = compose::container(&mut cx.tree, compose::ContainerSpec { color: Some(color), alignment: Some(Alignment::CENTER), child: Some(padded), ..Default::default() });
    compose::sized_box(&mut cx.tree, w, h, Some(filled))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::MuxBroadcast).unwrap();
        assert_eq!(schema["props"].as_object().unwrap().len(), 0, "{schema}");
        assert!(schema["description"].as_str().unwrap().contains("FullEmbed"), "{schema}");
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::AdBanner).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::AD_PROPS.len(), "{schema}");
        assert!(props.contains_key("iOSAdUnitID") && props.contains_key("androidAdUnitID"), "{schema}");
        assert!(schema["description"].as_str().unwrap().contains("FullAdBanner"), "{schema}");
    }

    /// The agent's height reaches the broadcast's stand-in and the banner (its width too), the banner its ad unit
    /// IDs; an unknown name is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Embeds");
        let (mux, ad) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::AdBanner));
        let (mux_id, ad_id) = (mux.id, ad.id);
        p.pages[0].root.children.extend([mux, ad]);
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, mux_id, json!({ "height": 300.0 })).unwrap();
        set(&mut p, ad_id, json!({ "height": 90.0, "width": 320.0, "width_mode": "Fixed" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullEmbed(kind: 'Live broadcast', url: '', height: 300.0),") && code.contains("FullAdBanner(width: 320.0, height: 90.0, showsTestAd: true),"), "{code}");
        set(&mut p, ad_id, json!({ "iOSAdUnitID": "ca-app-pub-1/2", "androidAdUnitID": "ca-app-pub-1/3" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullAdBanner(width: 320.0, height: 90.0, showsTestAd: true, iOSAdUnitID: 'ca-app-pub-1/2', androidAdUnitID: 'ca-app-pub-1/3'),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(ad_id).unwrap());
        assert_eq!((&view["props"]["iOSAdUnitID"], &view["props"]["androidAdUnitID"]), (&json!("ca-app-pub-1/2"), &json!("ca-app-pub-1/3")), "{view}");
        assert!(set(&mut p, ad_id, json!({ "adUnitId": "x" })).is_err());
    }

    /// A broadcast whose height fills is double.infinity, one unset 16:9 of its width (as the canvas); a new banner
    /// spans the page, 50 high.
    #[test]
    fn stand_ins_take_their_size_modes() {
        use crate::model::SizeMode;
        let mut p = Project::blank("Embeds");
        let (mut fill, mut unset) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::MuxBroadcast));
        fill.props.height_mode = SizeMode::Fill;
        unset.props.height_mode = SizeMode::Auto;
        p.pages[0].root.children.extend([fill, unset, Node::new(Kind::AdBanner)]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(height: double.infinity, startColor: context.appColors.primary),"), "{code}");
        assert!(code.contains("FullMuxBroadcast(startColor: context.appColors.primary),"), "{code}");
        // 100 % of the screen's width when new (40-adbanner).
        assert!(code.contains("FullAdBanner(width: MediaQuery.sizeOf(context).width * 1.00, height: 50.0, showsTestAd: true),"), "{code}");
    }

    /// A project with AdMob set up and a banner with its Android unit (bug « AdBanner » of PLAN_MIGRATION.md: the
    /// banner was a stand-in box, the ad « hors ligne »).
    fn admob_project() -> (Project, u64) {
        let mut p = Project::blank("Ads");
        for (key, value) in [("admob.enabled", "true"), ("admob.android_app", "ca-app-pub-9~1"), ("admob.ios_app", "ca-app-pub-9~2")] {
            p.settings.insert(key.into(), value.into());
        }
        let mut ad = Node::new(Kind::AdBanner);
        ad.props.spec.insert("android_ad_unit".into(), "ca-app-pub-9/10".into());
        let id = ad.id;
        p.pages[0].root.children.push(ad);
        (p, id)
    }

    /// The banner is google_mobile_ads' as the original's: FullAdBanner with its test ads, the package, the
    /// helper in widgets.dart, the SDK started in main.dart with the request configuration; a project
    /// without a banner has none of it.
    #[test]
    fn ad_banner_exports_a_google_mobile_ads_banner() {
        let (mut p, _) = admob_project();
        let page = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(page.contains("FullAdBanner(width: MediaQuery.sizeOf(context).width * 1.00, height: 50.0, showsTestAd: true, androidAdUnitID: 'ca-app-pub-9/10'),") && !page.contains("FullEmbed"), "{page}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("import 'package:google_mobile_ads/google_mobile_ads.dart';\n") && widgets.contains("class FullAdBanner extends StatefulWidget"), "{widgets}");
        assert!(widgets.contains("'ca-app-pub-3940256099942544/6300978111'") && widgets.contains("void adMobInitialize("), "{widgets}");
        assert!(crate::codegen::pubspec(&p).text.contains("\n  google_mobile_ads: 8.0.0\n"));
        let main = crate::codegen::main_file(&p).text;
        assert!(main.contains("import 'core/widgets.dart' show adMobInitialize;\n") && main.contains("  WidgetsFlutterBinding.ensureInitialized();\n  adMobInitialize();\n"), "{main}");
        // Test ads off: the widget's own units; the request configuration of the settings.
        for (key, value) in [("admob.test_ads", "false"), ("admob.child_directed", "true"), ("admob.content_rating", "PG")] {
            p.settings.insert(key.into(), value.into());
        }
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("showsTestAd: false, androidAdUnitID: 'ca-app-pub-9/10'),"));
        assert!(crate::codegen::main_file(&p).text.contains("  adMobInitialize(childDirected: true, maxAdContentRating: 'PG');\n"));
        p.pages[0].root.children.clear();
        assert!(!crate::codegen::widgets_file(&p).text.contains("google_mobile_ads") && !crate::codegen::pubspec(&p).text.contains("google_mobile_ads"));
        assert!(!crate::codegen::main_file(&p).text.contains("AdMob"));
    }

    /// Without an AdMob app key the banner has the original's error; while test ads are off, a platform with a key
    /// needs its ad unit ID.
    #[test]
    fn ad_banner_without_keys_or_units_has_an_error() {
        let (mut p, id) = admob_project();
        let rules = |p: &Project| super::ad_rules(p, p.pages[0].root.find(id).unwrap());
        assert!(rules(&p).is_empty());
        p.settings.insert("admob.test_ads".into(), "false".into());
        assert_eq!(rules(&p), vec![(2, "AdBanner needs an iOS Ad Unit ID while Show Test Ads is off (Settings › AdMob).".to_string())]);
        p.settings.insert("admob.ios_app".into(), String::new());
        assert!(rules(&p).is_empty());
        p.settings.insert("admob.android_app".into(), " ".into());
        let got = rules(&p);
        assert_eq!(got.len(), 1);
        assert!(got[0].1.starts_with("AdMob Config: AdMob banner requires either an iOS or Android AdMob app key."), "{got:?}");
    }

    /// The export writes the app keys into AndroidManifest.xml and Info.plist (once, again on a second export) and
    /// takes them out with the banner.
    #[test]
    fn ad_banner_app_keys_reach_the_platform_files() {
        let (mut p, _) = admob_project();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/admob-keys");
        let _ = std::fs::remove_dir_all(&dir);
        for path in ["android/app/src/main/AndroidManifest.xml", "ios/Runner/Info.plist"] {
            std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
            std::fs::write(dir.join(path), crate::file_editor::template(&p, path)).unwrap();
        }
        let read = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap();
        assert_eq!(crate::project_settings::patch_admob(&p, &dir).len(), 2);
        assert!(crate::project_settings::patch_admob(&p, &dir).is_empty());
        let manifest = read("android/app/src/main/AndroidManifest.xml");
        assert_eq!(manifest.matches("<meta-data android:name=\"com.google.android.gms.ads.APPLICATION_ID\" android:value=\"ca-app-pub-9~1\" />").count(), 1, "{manifest}");
        assert!(manifest.find("APPLICATION_ID").unwrap() < manifest.find("</application>").unwrap());
        assert!(roxmltree::Document::parse(&manifest).is_ok());
        let plist = read("ios/Runner/Info.plist");
        assert_eq!(plist.matches("<key>GADApplicationIdentifier</key>\n\t<string>ca-app-pub-9~2</string>").count(), 1, "{plist}");
        p.pages[0].root.children.clear();
        assert_eq!(crate::project_settings::patch_admob(&p, &dir).len(), 2);
        assert!(!read("android/app/src/main/AndroidManifest.xml").contains("AdMob") && !read("ios/Runner/Info.plist").contains("GADApplicationIdentifier"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
