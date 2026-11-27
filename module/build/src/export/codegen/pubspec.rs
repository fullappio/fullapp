//! `pubspec.yaml`: the dependencies (the packages the widgets and actions used need, crate::widgets::WidgetSpec::packages),
//! the assets and the shaders.

use super::*;
use crate::core::project_setting as setting;

pub(super) fn valid_package(name:&str) -> bool {name.chars().next().is_some_and(|c|c.is_ascii_lowercase()) && name.chars().all(|c|c.is_ascii_lowercase() || c.is_ascii_digit() || c=='_')}
pub(super) fn yaml_version(version:&str) -> String {
    let version=version.trim();
    // A range like ">=0.13.4 <2.0.0" must be quoted: YAML reads a leading '>' as a folded block.
    if version.is_empty() {"any".into()} else if version=="*" {"'any'".into()} else if version.starts_with(['>','<','=']) || version.contains(' ') {format!("'{version}'")} else if version.chars().all(|c|c.is_ascii_alphanumeric() || "^.+<>= -_*".contains(c)) {version.into()} else {serde_json::to_string(version).unwrap()}
}
/// Packages a dependency brings in a version that doesn't build with Flutter 3.38.9 (Dart 3.10), or that broke the
/// code written for an earlier one, and the version overriding it (`pubspec`): (the dependency, the package, its
/// version). flutter_html 3.0.0 calls html's `matches`, gone in html 0.15.7; fleather 1.27 calls
/// `TextInputConnection.updateStyle`, Flutter 3.39's (1.28 needs Dart 3.12); pdf 3.12 holds archive under 4.1 while
/// image 4.11 calls archive 4.5's `decodeLazy`; simple_animation_progress_bar 1.9.2 renamed `foregrondColor`.
const KNOWN_BREAKS: &[(&str, &str, &str)] = &[
    ("flutter_html", "html", "0.15.6"),
    ("fleather", "fleather", "1.26.0"),
    ("pdf", "archive", "^4.6.0"),
    ("printing", "archive", "^4.6.0"),
    ("simple_animation_progress_bar", "simple_animation_progress_bar", "1.9.1"),
];

/// The `flutter_lints` version `flutter create` puts in a new project (Flutter 3.38.9).
pub const FLUTTER_LINTS: &str = "^6.0.0";

pub fn pubspec(project: &Project) -> CodeFile {
    let mut deps = String::from("  flutter:\n    sdk: flutter\n  flutter_localizations:\n    sdk: flutter\n");
    // main.dart's URL strategy is flutter_web_plugins' (Platforms › Advanced Web Settings), as FlutterFlow declares it.
    if crate::setting::platform_settings::url_strategy_code(project).is_some() { deps.push_str("  flutter_web_plugins:\n    sdk: flutter\n"); }
    for dependency in crate::setting::project_setup::dependency::model::detected_dependencies(project) {
        if matches!(dependency.name.as_str(), "flutter" | "flutter_localizations") {continue;}
        // A Git dependency ("git <url> <ref>", the original's FlutterFlow forks) as a git block.
        if let Some(spec) = dependency.version.strip_prefix("git ") {
            let (url, git_ref) = spec.split_once(' ').unwrap_or((spec, ""));
            deps.push_str(&format!("  {}:\n    git:\n      url: {url}\n", dependency.name));
            if !git_ref.is_empty() { deps.push_str(&format!("      ref: {git_ref}\n")); }
            continue;
        }
        deps.push_str(&format!("  {}: {}\n",dependency.name,yaml_version(&dependency.version)));
    }
    // Project Dependencies › a custom pub dependency from git or a local path, its YAML block as written.
    crate::setting::project_setup::dependency::model::apply_custom_sources(project, &mut deps);
    for row in setting::deps::PATHS.rows(project) {if row.len()>=2 && valid_package(&row[0]) && !row[1].trim().is_empty() {let prefix=format!("  {}:",row[0]);deps=deps.lines().filter(|line|!line.starts_with(&prefix)).collect::<Vec<_>>().join("\n")+"\n";deps.push_str(&format!("  {}:\n    path: {}\n",row[0],serde_json::to_string(&row[1]).unwrap()));}}
    let mut dev=String::new();
    if project.test_groups.iter().any(|g| !g.tests.is_empty()) {dev.push_str("  flutter_test:\n    sdk: flutter\n  integration_test:\n    sdk: flutter\n");}
    for row in setting::deps::DEV.rows(project) {if row.len()>=2 && valid_package(&row[0]) && !dev.contains(&format!("  {}:",row[0])) {dev.push_str(&format!("  {}: {}\n",row[0],yaml_version(&row[1])));}}
    // The official lints, as `flutter create` writes them (Flutter 3.38.9), for the `include:` of analysis_options.yaml.
    if !dev.contains("  flutter_lints:") {dev.push_str(&format!("  flutter_lints: {FLUTTER_LINTS}\n"));}
    // App Assets' launcher icons: `flutter pub run flutter_launcher_icons:main` (the Android Adaptive Icon's help).
    let launcher_icons = crate::setting::general::app_assets::launcher_icons_yaml(project);
    if !launcher_icons.is_empty() && !dev.contains("  flutter_launcher_icons:") {dev.push_str("  flutter_launcher_icons: ^0.14.4\n");}
    let mut overrides=String::new();for row in setting::deps::OVERRIDES.rows(project) {if row.len()>=2 && valid_package(&row[0]) {overrides.push_str(&format!("  {}: {}\n",row[0],yaml_version(&row[1])));}}
    // internet_file 1.2.0 needs http 0.13.x while the other pins need 1.x: override http.
    // A template's own dependency on http 0.x (ChatMate's ^0.13.3, kept from an older FlutterFlow) can't resolve with
    // the packages FlutterFlow pins now (lottie 3.1 needs http 1.x): overridden the same way, as FlutterFlow's own
    // version takes the place of a custom dependency's.
    let old_http = deps.lines().any(|l| l.trim_start().strip_prefix("http:").is_some_and(|v| { let v = v.trim().trim_matches('\'').trim_start_matches(['^', '>', '=', '<', ' ']); v.starts_with("0.") }));
    if (deps.contains("\n  internet_file:") || old_http) && !overrides.contains("  http:") { overrides.push_str("  http: ^1.2.2\n"); }
    // A template's packages whose newest versions don't build with Flutter 3.38 (Dart 3.10) or broke the template's
    // code: the last version that does, as FlutterFlow's pinned versions keep its projects building
    // (`KNOWN_BREAKS`: Content Creator Toolkit's flutter_html, fleather and pdf; thetrailmix's progress bar).
    for (when, package, version) in KNOWN_BREAKS {
        if deps.contains(&format!("\n  {when}:")) && !overrides.contains(&format!("  {package}:")) { overrides.push_str(&format!("  {package}: {version}\n")); }
    }
    // geocoding 5 made its functions methods of a `Geocoding` object (RideNexaApp's custom action: `placemarkFromCoordinates`
    // undefined): a template that gives it no version gets the last major whose functions are top-level, as the projects
    // of its time resolved it.
    if deps.contains("\n  geocoding: any\n") && !overrides.contains("  geocoding:") { overrides.push_str("  geocoding: ^4.0.0\n"); }
    let mut text = format!("name: {}\ndescription: {}\npublish_to: 'none'\nversion: {}\n\nenvironment:\n  sdk: {}\n\ndependencies:\n{deps}",project.package_name,description(project),crate::setting::app_setting::mobile_deployment::pubspec_version(project),serde_json::to_string(&setting::dev::DART_SDK.or(project, ">=3.0.0 <4.0.0")).unwrap());
    text.push_str(&format!("\ndev_dependencies:\n{dev}"));
    if !overrides.is_empty() {text.push_str(&format!("\ndependency_overrides:\n{overrides}"));}
    text.push_str("\nflutter:\n  uses-material-design: true\n");
    // The translations are Flutter's (lot 4d): `flutter gen-l10n` makes AppLocalizations from the .arb files
    // (l10n.yaml), at `pub get` and at each build.
    text.push_str("  generate: true\n");
    text.push_str(&format!("  config:\n    enable-swift-package-manager: {}\n", !setting::ios::DISABLE_SPM.on(project)));
    let assets = crate::render::media::export_sources(project);
    let sqlite = crate::editor::property::inspector_export::uses_sqlite(project) || crate::setting::integration::sqlite::exported(project);
    // Fragment shaders are declared under `shaders:`, not `assets:`.
    let mut shaders: Vec<String> = assets.iter().filter(|s| s.to_ascii_lowercase().ends_with(".frag")).map(|s| crate::render::media::export_path(s)).collect();
    shaders.extend(crate::widget::shader::package_shaders(project));
    let files: Vec<_> = assets.iter().filter(|s| !s.to_ascii_lowercase().ends_with(".frag")).collect();
    if !files.is_empty() || sqlite {
        text.push_str("  assets:\n");
        for source in files { text.push_str(&format!("    - {}\n",crate::render::media::export_path(source))); }
        if sqlite { text.push_str("    - assets/database.db\n"); }
    }
    if !shaders.is_empty() {
        text.push_str("  shaders:\n");
        for shader in shaders { text.push_str(&format!("    - {shader}\n")); }
    }
    // The project's icon fonts (an import's custom icons: IconData(0xe801, fontFamily: 'MyFlutterApp')): without them
    // the app drew an empty box for each.
    let icon_fonts = crate::render::media::icon_fonts(project);
    // And its own text fonts (a template's « SF Pro »: regular, then bold at 700), which the theme names by family.
    let text_fonts = crate::render::media::text_fonts(project);
    if !icon_fonts.is_empty() || !text_fonts.is_empty() {
        text.push_str("  fonts:\n");
        for (family, file) in icon_fonts {
            text.push_str(&format!("    - family: {}\n      fonts:\n        - asset: {}\n", serde_json::to_string(&family).unwrap(), crate::render::media::export_path(&file)));
        }
        for (family, files) in text_fonts {
            text.push_str(&format!("    - family: {}\n      fonts:\n        - asset: {}\n", serde_json::to_string(&family).unwrap(), crate::render::media::export_path(&files[0])));
            if let Some(bold) = files.get(1).filter(|b| **b != files[0]) {
                text.push_str(&format!("        - asset: {}\n          weight: 700\n", crate::render::media::export_path(bold)));
            }
        }
    }
    text.push_str(&launcher_icons);
    CodeFile { path: "pubspec.yaml".into(), text }
}

/// A package the generated app adds only when the project uses it (like the original's pubspec).
pub(super) struct Pkg {
    pub(super) name: &'static str,
    pub(super) version: &'static str,
    pub(super) export: &'static str,
    pub(super) actions: &'static [&'static str],
}

pub(super) const PACKAGES: &[Pkg] = &[
    Pkg { name: "permission_handler", version: "^12.0.1", export: "export 'package:permission_handler/permission_handler.dart' show Permission, PermissionActions;", actions: &["request_permissions"] },
    Pkg { name: "flutter_rating_bar", version: "4.0.1", export: "export 'package:flutter_rating_bar/flutter_rating_bar.dart';", actions: &[] },
    Pkg { name: "percent_indicator", version: "4.2.2", export: "export 'package:percent_indicator/percent_indicator.dart';", actions: &[] },
    Pkg { name: "pin_code_fields", version: "8.0.1", export: "export 'package:pin_code_fields/pin_code_fields.dart';", actions: &[] },
    // PageViewCodeGen imports it with the `smooth_page_indicator` prefix; version estimated.
    Pkg { name: "smooth_page_indicator", version: "1.1.0", export: "", actions: &[] },
    Pkg { name: "carousel_slider", version: "5.0.0", export: "export 'package:carousel_slider/carousel_slider.dart';", actions: &[] },
    Pkg { name: "flutter_staggered_grid_view", version: "0.7.0", export: "export 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';", actions: &[] },
    Pkg { name: "flip_card", version: "0.7.0", export: "export 'package:flip_card/flip_card.dart';\nexport 'package:flip_card/flip_card_controller.dart';", actions: &[] },
    // ExpandableCodeGen (round19/code/Expandable.dart): ExpandableNotifier, ExpandablePanel; the offline package cache's.
    Pkg { name: "expandable", version: "5.0.1", export: "export 'package:expandable/expandable.dart';", actions: &["toggle_expandable"] },
    Pkg { name: "sticky_headers", version: "0.3.0+2", export: "export 'package:sticky_headers/sticky_headers.dart';", actions: &[] },
    Pkg { name: "flutter_markdown", version: "0.7.3+1", export: "export 'package:flutter_markdown/flutter_markdown.dart';", actions: &[] },
    Pkg { name: "flutter_widget_from_html_core", version: "^0.16.0", export: "export 'package:flutter_widget_from_html_core/flutter_widget_from_html_core.dart' show HtmlWidget;", actions: &[] },
    Pkg { name: "barcode_widget", version: "2.0.3", export: "export 'package:barcode_widget/barcode_widget.dart';", actions: &[] },
    Pkg { name: "lottie", version: "3.1.2", export: "export 'package:lottie/lottie.dart' show Lottie, FrameRate;", actions: &[] },
    Pkg { name: "rive", version: "0.13.20", export: "export 'package:rive/rive.dart' show RiveAnimation, RiveAnimationController, SimpleAnimation, OneShotAnimation;", actions: &[] },
    Pkg { name: "data_table_2", version: "2.5.10", export: "", actions: &[] },
    // ShaderWrapperCodeGen.requiredPackagesInternal (0x40c124); 1.5.0 is the first release with
    // all 37 presets the original lists (version estimated).
    Pkg { name: "material_palette", version: "^1.5.0", export: "", actions: &[] },
    Pkg { name: "scrollable_positioned_list", version: "^0.3.8", export: "export 'package:scrollable_positioned_list/scrollable_positioned_list.dart';", actions: &["scroll_to_index"] },
    Pkg { name: "flutter_slidable", version: "^3.1.1", export: "export 'package:flutter_slidable/flutter_slidable.dart';", actions: &[] },
    Pkg { name: "signature", version: "5.4.0", export: "export 'package:signature/signature.dart';", actions: &[] },
    Pkg { name: "share_plus", version: "^10.0.2", export: "export 'package:share_plus/share_plus.dart' show Share;", actions: &["share"] },
    // The Place Picker calls Google's Places API (New) with it (widgets::dart_helpers::PLACE_PICKER_HELPER).
    Pkg { name: "http", version: "^1.2.2", export: "", actions: &["api_call"] },
    Pkg { name: "flutter_barcode_scanner", version: "git https://github.com/FlutterFlow/flutter_barcode_scanner 3b315cdeb48e06d1758c5110b3d2dbc3e922a7ce", export: "export 'package:flutter_barcode_scanner/flutter_barcode_scanner.dart';", actions: &["scan_barcode"] },
    Pkg { name: "local_auth", version: "2.3.0", export: "export 'package:local_auth/local_auth.dart' show LocalAuthentication, AuthenticationOptions;", actions: &["biometric_verification"] },
    // StopSoundActionCodeGen::requiredPackages 0x290c4f4: "just_audio"; 0.10.4, the original's (snapshot
    // _Dependency@9ca61, between intl 0.20.3 @9ca63 and local_auth 2.3.0 @9ca5e).
    Pkg { name: "just_audio", version: "0.10.4", export: "export 'package:just_audio/just_audio.dart' show AudioPlayer;", actions: &["play_sound", "stop_sound", "text_to_speech"] },
    // The Audio Player widget: FlutterFlow's forks (snapshot _Dependency@9caf7 and @9caf6).
    Pkg { name: "assets_audio_player", version: "git https://github.com/FlutterFlow/Flutter-AssetsAudioPlayer.git 243f9533279b73fa9dae345cc96e5d7d84cac0ac", export: "", actions: &[] },
    Pkg { name: "assets_audio_player_web", version: "git https://github.com/FlutterFlow/Flutter-AssetsAudioPlayerWeb.git cae7ceb6af99f4da1ec27136d312d0ef045c83d9", export: "", actions: &[] },
    // Packages of the specialised widgets (versions: the offline package cache).
    Pkg { name: "video_player", version: "2.10.0", export: "", actions: &[] },
    Pkg { name: "chewie", version: "1.11.3", export: "", actions: &[] },
    Pkg { name: "youtube_player_iframe", version: "5.2.1", export: "", actions: &[] },
    Pkg { name: "webview_flutter", version: "4.13.0", export: "", actions: &[] },
    Pkg { name: "fl_chart", version: "1.0.0", export: "export 'package:fl_chart/fl_chart.dart';", actions: &[] },
    // Google Map and PDF Viewer (the original's packages; versions as resolved online 14/11/2026).
    Pkg { name: "google_maps_flutter", version: "2.12.2", export: "", actions: &[] },
    Pkg { name: "pdfx", version: "2.9.2", export: "", actions: &[] },
    Pkg { name: "internet_file", version: "1.2.0", export: "", actions: &[] },
    // The original's Tooltip package and version (Project Dependencies, round16/deps).
    // The original's Badge package and version (Project Dependencies, round16/deps), imported with its prefix
    // (crate::widgets::badge::IMPORT).
    Pkg { name: "badges", version: "2.0.2", export: "", actions: &[] },
    // FlutterFlowDropDown's package (its menu under the field, height limit, offset, search, multi select), at the
    // version FlutterFlow pins.
    Pkg { name: "dropdown_button2", version: "2.3.9", export: "", actions: &[] },
    Pkg { name: "aligned_tooltip", version: "0.0.1", export: "export 'package:aligned_tooltip/aligned_tooltip.dart' show AlignedTooltip;", actions: &[] },
];

/// Widget kinds and action kinds the project uses.
pub(super) fn usage(project: &Project) -> (std::collections::HashSet<Kind>, std::collections::HashSet<String>) {
    let mut kinds = std::collections::HashSet::new();
    let mut acts = std::collections::HashSet::new();
    let visit_node = |n: &Node, kinds: &mut std::collections::HashSet<Kind>, acts: &mut std::collections::HashSet<String>| {
        kinds.insert(n.kind);
        for f in &n.flows {
            crate::action::walk(&f.actions, &mut |a| {
                if let Action::Do(c) = a {
                    acts.insert(c.kind.clone());
                }
            });
        }
    };
    for p in &project.pages {
        // Its body and its slots (the App Bar's title, Leading and Actions, the drawers: Beef's Badge in an action).
        p.walk_all(&mut |n| visit_node(n, &mut kinds, &mut acts));
        crate::action::walk(&p.on_load, &mut |a| {
            if let Action::Do(c) = a {
                acts.insert(c.kind.clone());
            }
        });
        crate::action::walk(&p.on_dispose, &mut |a| {
            if let Action::Do(c) = a {
                acts.insert(c.kind.clone());
            }
        });
    }
    for c in &project.components {
        c.root.walk(&mut |n| visit_node(n, &mut kinds, &mut acts));
        for list in [&c.root.inspector.component_on_init, &c.root.inspector.component_on_dispose] {
            crate::action::walk(list, &mut |a| if let Action::Do(c) = a { acts.insert(c.kind.clone()); });
        }
    }
    // The action blocks' actions (an app's, a page's or a component's own).
    for b in &project.action_blocks {
        crate::action::walk(&b.actions, &mut |a| if let Action::Do(c) = a { acts.insert(c.kind.clone()); });
    }
    (kinds, acts)
}

/// Names of the packages the project adds (for App Settings › Project Dependencies).
pub fn used_package_names(project: &Project) -> Vec<String> {
    used_packages(project).iter().map(|p| p.name.to_string()).collect()
}

pub fn widget_dependencies(project: &Project) -> Vec<(String,String)> {
    used_packages(project).into_iter().map(|p|(p.name.into(),p.version.into())).collect()
}

pub(super) fn used_packages(project: &Project) -> Vec<&'static Pkg> {
    let (kinds, acts) = usage(project);
    PACKAGES
        .iter()
        .filter(|p| kinds.iter().any(|k| crate::widget::spec(*k).is_some_and(|s| s.packages.contains(&p.name))) || p.actions.iter().any(|a| acts.contains(*a)) || (p.name == "http" && !project.api_calls.is_empty()))
        .collect()
}

/// Whether the app shows a Font Awesome icon (the export then depends on font_awesome_flutter): a widget's icon, a nav
/// bar item's (Royal Tresses' « circleUser »), or one kept elsewhere by its Font Awesome name (« fab:chrome:f268 » given to
/// a component's icon parameter, a spec row).
pub fn uses_font_awesome(project: &Project) -> bool {
    // A value named by its Font Awesome prefix (a text is never one: « user » is a word, not the icon).
    let named = |v: &str| ["fa:", "fab:", "fas:", "far:"].iter().any(|p| v.starts_with(p)) && crate::editor::property::icon_picker::is_font_awesome(v);
    fn walk(n: &Node, named: &dyn Fn(&str) -> bool) -> bool {
        let f = n.props.form();
        crate::editor::property::icon_picker::is_font_awesome(n.props.icon())
            // A Count Controller's buttons (Font Awesome's minus and plus by default), a ToggleIcon's off icon.
            || (n.kind == Kind::CountController && [&f.decrement_icon, &f.increment_icon].iter().any(|i| crate::editor::property::icon_picker::is_font_awesome(i)))
            || (n.kind == Kind::ToggleIcon && crate::editor::property::icon_picker::is_font_awesome(&f.off_icon))
            || n.inspector.component_arguments.values().any(|a| named(&a.value))
            || n.props.custom_args().values().any(|v| named(v)) || n.props.spec.values().any(|v| named(v))
            || n.children.iter().any(|c| walk(c, named))
    }
    project.roots().into_iter().any(|r| walk(r, &named))
        || project.pages.iter().any(|p| p.nav_item.as_ref().is_some_and(|i| crate::editor::property::icon_picker::is_font_awesome(&i.icon)) || crate::editor::property::icon_picker::is_font_awesome(&p.nav_style.active_icon))
}

/// App Details › Project Description in the pubspec (« A new Flutter project. » without one), quoted for YAML.
pub fn description(project: &Project) -> String {
    let d = setting::app::DESCRIPTION.get(project);
    let d = d.trim();
    if d.is_empty() { "A new Flutter project.".into() } else { serde_json::to_string(&d.replace('\n', " ")).unwrap() }
}

/// The pubspec `text` with the project's own dependencies (Project Dependencies, a template's `pubspecDependencies`) at
/// any version: what a second resolution tries when theirs and the generated app's don't resolve together (a
/// template's `firebase_messaging: ^15.2.7` or old `syncfusion_flutter_charts` beside the newer packages the export
/// pins). None when there is nothing to relax.
pub fn relaxed_pubspec(text: &str, project: &Project) -> Option<String> {
    let names: Vec<String> = crate::setting::project_setup::dependency::model::custom_dependencies(project).into_iter().map(|(n, _)| n).collect();
    if names.is_empty() { return None; }
    let (mut out, mut changed, mut in_deps) = (String::with_capacity(text.len()), false, false);
    for line in text.split_inclusive('\n') {
        if line.starts_with("dependencies:") { in_deps = true; } else if !line.starts_with(' ') && !line.trim().is_empty() { in_deps = false; }
        let entry = line.strip_prefix("  ").filter(|l| !l.starts_with(' ')).and_then(|l| l.trim_end().split_once(": "));
        if let Some((name, version)) = entry.filter(|_| in_deps) {
            if names.iter().any(|n| n == name) && version.trim() != "any" {
                out.push_str(&format!("  {name}: any\n"));
                changed = true;
                continue;
            }
        }
        out.push_str(line);
    }
    changed.then_some(out)
}
