use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static MUX: WidgetSpec = WidgetSpec {
    kind: Kind::MuxBroadcast,
    label: "MuxBroadcast",
    new: |_| {},
    children: Vec::new,
    dropped: super::mux_panel::palette_defaults,
    code: |g, n, _| super::Code::Call(super::mux_panel::code(g, n)),
    rows: &super::mux_panel::ROWS,
    title: Some("Mux Broadcast"),
    packages: &[],
    stored: &["spec.start_w_unit", "spec.start_h_unit"],
    description: "A Mux live stream (MuxBroadcast): the camera's place with its start button and flip camera button, then, started, « ● Live », the time on air and its stop button. Mux's streaming is online: the export writes its look and local behaviour («mux_broadcast»: start, the time counting, stop, flip; nothing is sent). Its size is the widget's height (9:16 under the top while unset); the Mux access tokens are in Settings › Mux Livestream.",
    props: &super::mux_panel::PROPS,
    rules: super::mux_panel::rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e984}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

pub static AD_BANNER: WidgetSpec = WidgetSpec {
    kind: Kind::AdBanner,
    label: "AdBanner",
    new: new_ad_banner_props,
    children: Vec::new,
    dropped: super::embed::ad_banner_dropped,
    code: |g, n, _| super::Code::Call(ad_code(g, n)),
    rows: &[],
    title: Some("Ad Properties"),
    packages: &[],
    stored: &[],
    description: "An AdMob banner ad (AdBanner), exported as the original's «ad_banner» (google_mobile_ads) of the widget's width and height (50 high when new): Google's test banner while Settings › AdMob › Show Test Ads is on, else this widget's iOS / Android ad unit; the AdMob app keys are in Settings › AdMob. Ads show on Android and iOS only.",
    props: &AD_PROPS,
    rules: ad_rules,
    icon: super::WidgetIcon::new("material", '\u{e045}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_ad_banner_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 50.0;
}

pub(crate) static AD_PROPS: [PropSpec; 2] = [
    spec_prop!("iOSAdUnitID", "iOS Ad Unit ID", PropType::Text, SpecValue::Text, "ios_ad_unit", Some("ios_ad_unit"), "the AdMob banner ad unit shown on iOS while test ads are off (Settings › AdMob › Show Test Ads); null or \"\": none"),
    spec_prop!("androidAdUnitID", "Android Ad Unit ID", PropType::Text, SpecValue::Text, "android_ad_unit", Some("android_ad_unit"), "the AdMob banner ad unit shown on Android while test ads are off; null or \"\": none"),
];

fn ad_unit<'a>(n: &'a Node, key: &str) -> Option<&'a str> {
    n.props.spec.get(key).map(|s| s.trim()).filter(|s| !s.is_empty())
}

fn test_ads(p: &Project) -> bool {
    crate::core::project_setting::admob::TEST_ADS.on(p)
}

pub(crate) fn ad_rules(p: &Project, n: &Node) -> Vec<(u8, String)> {
    let key = |k: &crate::core::project_setting::Key| crate::core::project_setting::admob::ENABLED.on(p) && !k.is_blank(p);
    let (android, ios) = (key(&crate::core::project_setting::admob::ANDROID_APP), key(&crate::core::project_setting::admob::IOS_APP));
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

pub fn uses_ad_banner(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { n.kind == Kind::AdBanner || n.children.iter().any(walk) }
    project.roots().into_iter().any(walk)
}

pub fn admob_initialize(project: &Project) -> Option<String> {
    let n = &crate::export::codegen::Names::STANDARD;
    if !uses_ad_banner(project) {
        return None;
    }
    let mut args = vec![];
    if crate::core::project_setting::admob::CHILD_DIRECTED.on(project) {
        args.push("childDirected: true".to_string());
    }
    if crate::core::project_setting::admob::UNDER_AGE.on(project) {
        args.push("underAgeOfConsent: true".to_string());
    }
    let rating = crate::core::project_setting::admob::CONTENT_RATING.get(project);
    if matches!(rating.as_str(), "G" | "PG" | "T" | "MA") {
        args.push(format!("maxAdContentRating: '{rating}'"));
    }
    if crate::core::project_setting::admob::CONSENT_AT_LAUNCH.on(project) {
        args.push("showConsentAtLaunch: true".to_string());
    }
    Some(format!("{ad_mob_initialize}({})", args.join(", "), ad_mob_initialize = n.ad_mob_initialize))
}

pub(crate) fn ad_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let size = |key: &str, mode, value| g.dimension(p, key, mode, value).unwrap_or_else(|| "null".into());
    let mut c = Call::new(g.names.ad_banner).one_line()
        .arg("width", size("width", p.width_mode, p.width))
        .arg("height", size("height", p.height_mode, p.height))
        .arg("showsTestAd", test_ads(g.project).to_string());
    for (name, key) in [("iOSAdUnitID", "ios_ad_unit"), ("androidAdUnitID", "android_ad_unit")] {
        if let Some(value) = crate::core::bindings::dart_value(g.project, p, key) {
            c = c.arg(name, value);
        } else if let Some(id) = ad_unit(n, key) {
            c = c.arg(name, crate::localization::dart_string(id));
        }
    }
    c
}

pub(super) fn ad_banner_dropped(node: &mut Node) {
    node.props.width_mode = crate::core::model::SizeMode::Fixed;
    node.props.width = 100.0;
    node.props.spec.insert("width_unit".into(), "%".into());
}
