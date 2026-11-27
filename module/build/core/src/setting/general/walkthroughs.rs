//! GENERAL › Walkthroughs as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 01-general/04-walkthroughs): the list (search, « Create New », the empty state or one row per walkthrough) and the
//! walkthrough editor inside the page's card: the breadcrumb, « Create walkthrough » with its issues badge and Start
//! preview, Name / Description / Page, the steps (name and description pop-up, Disabled, the target widget picked
//! in the preview, the content component, alignments, focus shape, overlay colour), and the Preview with its zoom,
//! device, rotation and dark-mode controls.
//!
//! Walkthroughs are kept in `project.settings["walk.tours"]` (settings_visual::Tour); their exported code is
//! action_exports_files::walkthroughs_file (tutorial_coach_mark), started by the Start Walkthrough action.
use crate::core::project_setting as setting;
use crate::setting::visual::{tour_errors, tours, Tour, TourStep};
use std::collections::BTreeSet;

pub const TIP_PREVIEW: &str = "Click Start preview to play the walkthrough on this page.";
pub const TIP_SELECTING: &str = "Highlight a widget below, then click Confirm to select it as the target.";
pub const TIP_STEP_CHIP: &str = "Click to add name and description";
pub const LEAVE: &str = "Are you sure you want to leave the walkthrough creating page? Any unsaved changes will be lost.";
pub const DELETE_STEP: &str = "Are you sure you want to delete this walkthrough step?";
pub const HAS_ERRORS: &str = "Walkthrough contains one or more errors.";
pub const CONTENT_ALIGNMENTS: [&str; 4] = ["top", "bottom", "left", "right"];
pub const SKIP_ALIGNMENTS: [&str; 6] = ["Top Left", "Top Center", "Top Right", "Bottom Left", "Bottom Center", "Bottom Right"];

pub const FOOTPRINTS: char = '\u{e3b9}';
pub const TARGET: char = '\u{e202}';
pub const GEM: char = '\u{e242}';
pub const SWAP: char = '\u{e146}';
pub const PLAY: char = '\u{e13c}';
pub const ALERT: char = '\u{e077}';
pub const COLLAPSE: char = '\u{e228}';
pub const MINUS: char = '\u{e11c}';
pub const FIT: char = '\u{e257}';
pub const PHONE: char = '\u{e377}';
pub const ROTATE: char = '\u{e448}';
pub const MOON: char = '\u{e11e}';
pub const SUN: char = '\u{e178}';

/// The App Bar's title as a walkthrough target (the original's « HomePage Text »): the bar is the page's own part,
/// not a node of its tree, so it has this id, derived from the page's.
pub fn app_bar_title_id(page: &crate::core::model::Page) -> u64 { page.id.rotate_left(17) ^ 0x7A11_BA27 }

/// A target's name in the step's Widget field: the node's, « Text » for the App Bar's title.
pub fn target_name(page: &crate::core::model::Page, id: u64) -> Option<String> {
    if id == 0 { return None; }
    if page.app_bar.is_some() && id == app_bar_title_id(page) { return Some("Text".into()); }
    page.root.find(id).map(|n| n.display_name())
}

/// The editor's state while a walkthrough is being written (not saved until « Add walkthrough »).
#[derive(Clone)]
pub struct Draft {
    pub tour: Tour,
    pub existing: bool,
    /// The step whose target is being picked in the preview, and the widget highlighted.
    pub picking: Option<(usize, Option<u64>)>,
    pub collapsed: BTreeSet<u64>,
    /// After Start preview or Add walkthrough with errors: the steps in error turn red.
    pub checked: bool,
    pub playing: Option<usize>,
    pub landscape: bool,
    pub dark: bool,
    pub zoom: Option<f32>,
    /// The preview's device (the original's walkthrough preview opens on the iPhone 17e).
    pub device: usize,
    pub custom: Option<[f32; 2]>,
}

/// The steps' errors, one per step at most (the original's validator reports the first problem of each step), the
/// name's first.
pub fn issues(p: &crate::core::model::Project, tour: &Tour) -> Vec<String> {
    tour_errors(p, tour)
}

/// A step's error, if any.
pub fn step_error(p: &crate::core::model::Project, tour: &Tour, index: usize) -> bool {
    let prefix = format!("Project walkthrough step {} ", index + 1);
    issues(p, tour).iter().any(|e| e.starts_with(&prefix))
}

pub fn components_name(p: &crate::core::model::Project, id: u64) -> String {
    p.components.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_step_is_the_originals() {
        let s = TourStep::default();
        assert_eq!((s.title.as_str(), s.placement.as_str(), s.shape.as_str(), s.skip_alignment.as_str(), s.overlay.as_str(), s.disabled), ("", "", "Circle", "Bottom Right", "#000000", false));
    }

    #[test]
    fn the_issues_name_the_first_problem_of_each_step() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let mut tour = Tour { name: String::new(), page: p.initial_page, ..Default::default() };
        assert_eq!(issues(&p, &tour), vec!["Walkthrough name cannot be empty.".to_string()]);
        tour.steps.push(TourStep::default());
        assert_eq!(issues(&p, &tour)[1], "Project walkthrough step 1 has invalid widget selected.");
        let target = p.pages[0].root.children.first().map(|n| n.id).unwrap_or(p.pages[0].root.id);
        let mut text = crate::core::model::Node::new(crate::core::model::Kind::Text);
        let tid = text.id;
        if target == p.pages[0].root.id { p.pages[0].root.children.push(std::mem::replace(&mut text, crate::core::model::Node::new(crate::core::model::Kind::Text))); }
        tour.steps[0].target = if target == p.pages[0].root.id { tid } else { target };
        tour.name = "Welcome".into();
        assert_eq!(issues(&p, &tour), vec!["Project walkthrough step 1 has no component selected.".to_string()]);
    }
}

/// A project that uses every setting of App Assets, Nav Bar & App Bar and Walkthroughs, for the export checks and
/// `flutter analyze` (FULLAPP_GENERAL_SAMPLE=<file.json> writes it).
#[cfg(any(test, feature = "test-support"))]
pub fn general_sample(media: &std::path::Path) -> crate::core::model::Project {
    use crate::core::model::*;
    let mut p = project_from_template("Blank", "mytesta");
    std::fs::create_dir_all(media).unwrap();
    let image = media.join("test_asset.png");
    image::RgbaImage::from_pixel(64, 64, image::Rgba([0x36, 0x6A, 0xD2, 0xFF])).save(&image).unwrap();
    let source = image.to_string_lossy().into_owned();
    p.assets.push(source.clone());
    for (k, v) in [
        (&setting::assets::SPLASH_IMAGE, source.as_str()), (&setting::assets::SPLASH_FIT, "Contain"), (setting::assets::SPLASH_WIDTH.key(), "200.0"), (&setting::assets::SPLASH_HEIGHT_UNIT, "%"),
        (&setting::assets::SPLASH_HEIGHT_PCT, "40"), (setting::assets::SPLASH_DURATION.key(), "1500"), (&setting::assets::SPLASH_COLOR, "Primary"), (&setting::assets::PRELOADING_COLOR, "#FF14181B"),
        (&setting::assets::LAUNCHER_ICON, source.as_str()), (&setting::assets::ADAPTIVE_ICON, source.as_str()), (&setting::assets::ADAPTIVE_BACKGROUND_TYPE, "Color"),
        (&setting::assets::ADAPTIVE_BACKGROUND, "#FFFFFFFF"), (&setting::assets::ERROR_IMAGE, source.as_str()),
        (&setting::navbar::STYLE, "Google Nav Bar"), (&setting::navbar::BUTTON_MARGIN, "4,2,4,2"), (&setting::navbar::BUTTON_PADDING, "8"), (&setting::navbar::ALIGNMENT, "Space Evenly"),
        (setting::navbar::SAFE_AREA.key(), "false"), (setting::navbar::VISIBILITY.key(), r#"{"mobile":true,"tablet":true,"tablet_landscape":false,"desktop":false}"#),
        (&setting::appbar::TYPE, "Back Button \u{2192} Left Title"), (&setting::appbar::BACK_ICON, "chevron_left_rounded"), (&setting::appbar::ICON_SIZE, "26.0"),
        (&setting::appbar::FONT_FAMILY, "Secondary Family"), (setting::appbar::TITLE_SIZE.key(), "20.0"), (&setting::appbar::TEXT_STYLE, "Title Large"),
    ] { k.set(&mut p, v); }
    // Two pages on the nav bar, the second with its own icon size and a different active icon.
    p.show_nav_bar = true;
    let mut second = page_from_template("Blank", "SecondPage");
    crate::setting::visual::apply_app_bar_default(&p, &mut second);
    second.nav_item = Some(crate::setting::general::nav_bar_settings::new_item());
    second.nav_style.icon_size = Some(26.0);
    second.nav_style.different_active_icon = true;
    second.nav_style.active_icon = "home".into();
    p.pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home_outlined".into() });
    let order = vec![p.pages[0].id, second.id];
    p.pages.push(second);
    setting::navbar::ORDER.store(&mut p, &order);
    // A walkthrough on the home page's App Bar title, its content a component, started by a button.
    let component = Component { id: new_id(), name: "TourContent".into(), root: { let mut n = Node::new(Kind::Text); *n.props.text_mut() = "Hello".into(); n } };
    let content = component.id;
    p.components.push(component);
    let mut call = crate::action::new_call(crate::action::def("walkthrough").unwrap());
    call.params.insert("action".into(), "Start".into());
    let mut b = Node::new(Kind::Button);
    *b.props.text_mut() = "Tour".into();
    b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
    let button = b.id;
    p.pages[0].root.children.push(b);
    let title = app_bar_title_id(&p.pages[0]);
    let tour = Tour { name: "Welcome Tour".into(), page: p.pages[0].id, steps: vec![
        TourStep { target: title, content, placement: "Bottom".into(), overlay: "#CC000000".into(), skip_alignment: "Top Right".into(), ..Default::default() },
        TourStep { target: button, content, placement: "Top".into(), shape: "Rectangle".into(), disabled: true, ..Default::default() },
    ], ..Default::default() };
    setting::walk::TOURS.store(&mut p, &vec![tour]);
    p
}

#[cfg(test)]
mod export_tests {
    use super::*;

    #[test]
    fn the_general_settings_reach_the_exported_code() {
        let dir = std::env::temp_dir().join(format!("fullapp-general-sample-{}", std::process::id()));
        let p = general_sample(&dir);
        assert!(issues(&p, &tours(&p)[0]).is_empty(), "{:?}", issues(&p, &tours(&p)[0]));
        let files = crate::export::codegen::all_files(&p);
        let file = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}"));
        let main = file("lib/main.dart");
        assert!(main.contains("builder: (context, child) => SplashScreen(child: child!),"), "{main}");
        assert!(main.contains("Duration(milliseconds: 1500)") && main.contains("fit: BoxFit.contain"), "{main}");
        assert!(main.contains("MainAxisAlignment.spaceEvenly") && main.contains("EdgeInsets.fromLTRB(4.0, 2.0, 4.0, 2.0)") && main.contains("EdgeInsets.all(8.0)"), "{main}");
        assert!(main.contains("responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false)"), "{main}");
        assert!(!main.contains("SafeArea(top: false, child: Container("), "{main}");
        let home = files.iter().find(|f| f.path.ends_with("home_page.dart") || f.path.contains("home_page/")).map(|f| f.text.clone()).unwrap();
        // The home page existed before: its bar keeps its own back button (none); the new page's follows the App Bar.
        let second = files.iter().find(|f| f.path.contains("second_page")).map(|f| f.text.clone()).unwrap();
        assert!(second.contains("Icons.chevron_left_rounded, size: 26.0") && second.contains("automaticallyImplyLeading: true"), "{second}");
        assert!(home.contains("titleLarge.override(color: const Color(0xFFFFFFFF), fontSize: 20.0, fontFamily: 'Inter')"), "{home}");
        assert!(home.contains(&format!("('{}'), child: Text(", app_bar_title_id(&p.pages[0]))), "{home}");
        let tours_file = file("lib/walkthroughs/walkthroughs.dart");
        assert!(tours_file.contains("TourContent()") && tours_file.contains("alignSkip: Alignment.topRight") && tours_file.contains("color: const Color(0xCC000000)"), "{tours_file}");
        // The disabled step is left out.
        assert_eq!(tours_file.matches("TargetFocus(").count(), 1, "{tours_file}");
        let pubspec = file("pubspec.yaml");
        assert!(pubspec.contains("flutter_launcher_icons:") && pubspec.contains("adaptive_icon_background: \"#FFFFFF\""), "{pubspec}");
        if let Ok(out) = std::env::var("FULLAPP_GENERAL_SAMPLE") { std::fs::write(out, crate::core::model::project_to_json(&p)).unwrap(); }
    }

    #[test]
    fn a_saved_walkthrough_reads_back() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let tour = Tour { name: "Abcd".into(), page: p.initial_page, steps: vec![TourStep { title: "Etape".into(), disabled: true, shape: "Rectangle".into(), ..Default::default() }], ..Default::default() };
        setting::walk::TOURS.store(&mut p, &vec![tour.clone()]);
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        assert_eq!(tours(&back), vec![tour]);
    }
}
