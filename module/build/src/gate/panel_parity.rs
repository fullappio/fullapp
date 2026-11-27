//! Named states for the left/right panel parity pass (`--audit <dir> --panel-parity-only`): each
//! one sets the rebuild up and scripts real clicks, hovers and typing, so its screenshot shows the
//! same moment as the original's capture in evidence/original-screens20261114/panels/.

use crate::studio::{FlowApp, LeftTab};
use crate::editor::Editor;

/// One scripted input, aimed at the first visible text shape with this exact text.
#[derive(Clone, Copy)]
pub enum Step {
    Click(&'static str),
    RightClick(&'static str),
    Hover(&'static str),
}

/// Every state, with the left tab it opens on.
pub fn cases() -> Vec<(&'static str, LeftTab)> {
    let mut v = vec![];
    for name in [
        "P01-Palette", "P01-Palette-List", "P01-Palette-Components", "P01-Palette-Templates",
        "P01-Palette-Theme", "P01-Palette-Search", "P01-Palette-NoResults", "P01-Palette-AddMenu",
        "P01-Palette-AddPage", "P01-Palette-AddComponent", "P01-Palette-AddCustomCode",
        "P01-Palette-Detached", "P01-Palette-RequestWidget", "P01-Palette-FolderDialog",
        "P01-Gallery-Page", "P01-Gallery-Component", "P01-Gallery-Flows",
        "P01-Hover-Builtin", "P01-Hover-Components", "P01-Hover-Templates", "P01-Hover-Theme",
        "P01-Hover-Detach", "P01-Hover-Add", "P01-Hover-Grid", "P01-Hover-UseMyTheme",
    ] {
        v.push((name, LeftTab::Palette));
    }
    for name in [
        "P02-Explorer", "P02-Explorer-Pages", "P02-Explorer-Components", "P02-Explorer-Custom",
        "P02-Hover-All", "P02-Hover-Pages", "P02-Hover-Add", "P02-Hover-ViewAllPages",
        "P02-Hover-Lock", "P02-Hover-Split", "P02-Hover-Collapse",
        "P02-PageMenu", "P02-PageMenu-Usages", "P02-PageMenu-Move", "P02-ComponentMenu", "P02-FolderMenu",
        "P02-Rename", "P02-Delete", "P02-WidgetMenu", "P02-Wrap", "P02-Replace", "P02-Insert",
    ] {
        v.push((name, LeftTab::Pages));
    }
    for name in ["P03-Search", "P03-Search-Filter", "P03-Hover-Filter", "P03-Search-Results", "P03-Search-Expanded"] {
        v.push((name, LeftTab::Search));
    }
    for name in ["P04-Storyboard", "P04-View", "P04-Search", "P04-PageMenu", "P04-Hover-Search", "P04-Hover-Fit", "P04-Hover-Arrange", "P04-Hover-Undo", "P04-Hover-Refresh"] {
        v.push((name, LeftTab::Storyboard));
    }
    for name in ["P07-DataTypes", "P07-Hover-Plus", "P07-PlusMenu", "P07-Create", "P07-Edit", "P07-RowMenu", "P07-Kebab",
        "P07-Hover-FieldName", "P07-Hover-Default", "P07-Enums"] {
        v.push((name, LeftTab::DataTypes));
    }
    for name in ["P08-AppState", "P08-Hover-Warn", "P08-Hover-Edit", "P08-Hover-Delete", "P08-Constants"] {
        v.push((name, LeftTab::AppState));
    }
    for name in ["P09-Api", "P09-Hover-Plus", "P09-Hover-Import", "P09-PlusMenu", "P09-Import"] {
        v.push((name, LeftTab::ApiCalls));
    }
    for (names, tab) in [
        (vec!["P10-Media", "P10-Team", "P10-Hover-Upload"], LeftTab::Media),
        (vec!["P11-CloudFunctions", "P11-Hover-Plus", "P11-Hover-Docs", "P11-PlusMenu"], LeftTab::CloudFunctions),
        (vec!["P12-Tests", "P12-Hover-Plus"], LeftTab::TestPilot),
        (vec!["P13-Agents", "P13-Hover-Plus", "P13-Hover-Docs"], LeftTab::AiAgents),
        (vec!["P14-AppEvents", "P14-Hover-Plus", "P14-Hover-Docs"], LeftTab::AppEvents),
        (vec!["P15-Theme", "P15-StartFrom", "P15-Hover-Dark", "P15-Hover-AddColor"], LeftTab::Theme),
        (vec!["P16-Settings"], LeftTab::Settings),
        // Project YAMLs (code menu): the tree, a widget's file, an edit with an error.
        (vec!["P17-Yamls", "P17-Yamls-Node", "P17-Yamls-Error"], LeftTab::Pages),
    ] {
        for name in names { v.push((name, tab)); }
    }
    for name in RIGHT_WIDGETS.iter().map(|(n, _)| *n).chain(["R-page", "R-tab-actions", "R-tab-backend", "R-tab-anim", "R-tab-docs", "R-page-actions", "R-page-backend", "R-page-anim", "R-page-state"]) {
        v.push((name, LeftTab::Pages));
    }
    for name in ["P06-Firestore", "P06-Hover-Gear", "P06-Hover-Plus", "P06-Create", "P06-Settings"] {
        v.push((name, LeftTab::Firestore));
    }
    // Custom Code files (evidence/rubriques20261114/orig/03-custom-code) and the page's State
    // Management tab (orig/02-page-tabs).
    for (name, _) in FILE_STATES { v.push((name, LeftTab::Pages)); }
    for (name, _) in CUSTOM_STATES { v.push((name, LeftTab::Pages)); }
    for name in ["R-page-state-draft", "R-page-state-type", "R-page-state-string", "R-page-state-list", "R-page-state-field", "R-page-state-expanded"] {
        v.push((name, LeftTab::Pages));
    }
    // The page's Actions tab (orig/04-actions): Action Blocks, + Add Action, each category open,
    // the trigger menu and Action 1's ⋮.
    for name in ACTION_STATES.iter().map(|(n, _)| *n) { v.push((name, LeftTab::Pages)); }
    // The page's Backend Query window (orig/05-backend): its type menu, then each type.
    for (name, _) in BACKEND_STATES { v.push((name, LeftTab::Pages)); }
    // A Container's Animations tab (orig/06-animations).
    for name in ANIM_STATES { v.push((name, LeftTab::Pages)); }
    // A Container in a ListView, its properties scrolled page by page (orig/07-properties).
    for name in PROP_STATES { v.push((name, LeftTab::Pages)); }
    // Widgets whose properties were changed in the panel, to see the canvas follow.
    for name in ["R-edit-radiobutton", "R-edit-pincode", "R-edit-dropdown", "R-edit-checkboxgroup", "R-edit-switch", "R-edit-textfield",
        "R-edit-barcode", "R-edit-calendar", "R-edit-placepicker", "R-edit-expandable",
        "R-edit-chart", "R-edit-transform", "R-edit-googlemap", "R-edit-staticmap", "R-edit-videoplayer", "R-edit-mediadisplay",
        "R-edit-swipeablestack", "R-edit-webview", "R-edit-pdfviewer", "R-edit-audioplayer", "R-edit-youtubeplayer"] { v.push((name, LeftTab::Pages)); }
    v
}

/// The Animations states, each matching one capture of the original (orig/06-animations).
pub const ANIM_STATES: &[&str] = &[
    "R-anim-pageload", "R-anim-trigger", "R-anim-menu", "R-anim-search-sh", "R-anim-fade", "R-anim-kebab", "R-anim-curve", "R-anim-variable",
    "R-anim-folded", "R-anim-apply-same", "R-anim-pl-fade", "R-anim-paste-one", "R-anim-paste-both", "R-anim-three-folded",
    "R-anim-paste-all-open", "R-anim-all-folded", "R-anim-kebab-many", "R-anim-fx-fade", "R-anim-fx-shake", "R-anim-fx-slide", "R-anim-fx-rotate",
    "R-anim-fx-saturate", "R-anim-fx-tint", "R-anim-fx-scale", "R-anim-fx-blur", "R-anim-fx-tilt", "R-anim-fx-flip", "R-anim-fx-shimmer",
    "R-anim-add-existing",
];

/// The Container's properties, scrolled 880 pixels at a time like the original's captures.
pub const PROP_STATES: &[&str] = &["R-prop-container-0", "R-prop-container-1", "R-prop-container-2", "R-prop-container-3", "R-prop-container-4",
    "R-prop-docs-0", "R-prop-docs-advanced-0", "R-prop-docs-advanced-1", "R-prop-docs-advanced-2"];

/// A Container inside a ListView, selected, its properties scrolled to one page.
fn prop_setup(name: &str, editor: &mut Editor, ctx: &egui::Context) {
    use crate::core::model::{Kind, Node};
    let page: f32 = name.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
    // The original's Container (the list's card): no size, a 12 radius on every corner.
    let mut container = Node::new(Kind::Container);
    container.props.width_mode = crate::core::model::SizeMode::Auto;
    container.props.height_mode = crate::core::model::SizeMode::Auto;
    *container.props.radius_mut() = 12.0;
    // The original's card opens its page on tap: one action (its tree shows the action mark).
    if name.contains("docs") { container.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![crate::core::model::Action::NavigateBack] }); }
    let id = container.id;
    let list = Node::new(Kind::ListView).kids(vec![container]);
    if let Some(p) = editor.page_mut() { p.root.children.insert(0, Node::new(Kind::Column).kids(vec![list])); }
    editor.selected = Some(id);
    editor.right = if name.contains("docs") { crate::studio::RightTab::Documentation } else { crate::studio::RightTab::Properties };
    if name.contains("advanced") { ctx.data_mut(|d| d.insert_temp(egui::Id::new(("semantics_open", id)), true)); }
    // The original's captures scrolled 22 lines (880 px) for the properties, 20 (800 px) for the docs.
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("audit_right_scroll"), page * if name.contains("docs") { 800.0 } else { 880.0 }));
}

/// Sets up one Animations state on a selected Container.
fn anim_setup(name: &str, app: &mut FlowApp, ctx: &egui::Context) {
    use crate::editor::property::animation::{added, audit};
    use crate::core::model::{AnimTrigger as T, Effect as E};
    right_setup("R-container", app);
    app.right = crate::studio::RightTab::Animations;
    let id = app.selected.unwrap_or(0);
    let stack = |effects: &[E], trigger: T| {
        let mut out: Vec<crate::core::model::Animation> = Vec::new();
        for e in effects { let earlier: Vec<&crate::core::model::Animation> = out.iter().collect(); let a = added(*e, trigger, &earlier, true); out.push(a); }
        out
    };
    let all = crate::editor::property::animation::EFFECT_MENU;
    let fade = stack(&[E::Fade], T::OnActionTrigger);
    let (tab, animations, menu, query, folded, one, every, paste_open, open): (usize, Vec<crate::core::model::Animation>, bool, &str, Vec<usize>, Option<crate::core::model::Animation>, Option<Vec<crate::core::model::Animation>>, bool, Option<&str>) = match name {
        "R-anim-pageload" => (0, vec![], false, "", vec![], None, None, false, None),
        "R-anim-trigger" => (1, vec![], false, "", vec![], None, None, false, None),
        "R-anim-menu" => (1, vec![], true, "", vec![], None, None, false, None),
        "R-anim-search-sh" => (1, fade.clone(), true, "sh", vec![], None, None, false, None),
        "R-anim-fade" => (1, fade.clone(), false, "", vec![], None, None, false, None),
        "R-anim-kebab" => (1, fade.clone(), false, "", vec![], None, None, false, Some("kebab:0")),
        "R-anim-curve" => (1, fade.clone(), false, "", vec![], None, None, false, Some("curve:0")),
        "R-anim-variable" => (1, fade.clone(), false, "", vec![], None, None, false, Some("variable:0")),
        "R-anim-folded" => (1, fade.clone(), false, "", vec![0], None, None, false, None),
        "R-anim-apply-same" => (1, stack(&[E::Fade, E::Shake], T::OnActionTrigger), false, "", vec![], None, None, false, None),
        "R-anim-pl-fade" => (0, stack(&[E::Fade], T::OnPageLoad), false, "", vec![], None, None, false, None),
        "R-anim-paste-one" => (0, vec![], false, "", vec![], fade.first().cloned(), None, false, None),
        "R-anim-paste-both" => (1, vec![], false, "", vec![], fade.first().cloned(), Some(stack(&all, T::OnActionTrigger)), false, None),
        "R-anim-three-folded" => (1, stack(&[E::Slide, E::Tint, E::Shimmer], T::OnActionTrigger), false, "", vec![0, 1, 2], fade.first().cloned(), Some(stack(&all, T::OnActionTrigger)), false, None),
        "R-anim-paste-all-open" => (1, stack(&[E::Slide, E::Tint, E::Shimmer], T::OnActionTrigger), false, "", vec![0, 1, 2], fade.first().cloned(), Some(stack(&all, T::OnActionTrigger)), true, None),
        "R-anim-all-folded" => (1, stack(&[E::Fade, E::Shake, E::Slide, E::Rotate, E::Saturate, E::Tint, E::Scale, E::Blur, E::Tilt, E::Flip, E::Shimmer], T::OnActionTrigger),
            false, "", (0..11).collect(), fade.first().cloned(), Some(stack(&all, T::OnActionTrigger)), false, None),
        // A page-load Fade, then the 11 copied effects added folded after it (orig/11-add-existing/06).
        "R-anim-add-existing" => {
            let mut v = stack(&[E::Fade], T::OnPageLoad);
            v.extend(stack(&[E::Fade, E::Shake, E::Slide, E::Rotate, E::Saturate, E::Tint, E::Scale, E::Blur, E::Tilt, E::Flip, E::Shimmer], T::OnPageLoad));
            (0, v, false, "", (1..12).collect(), fade.first().cloned(), Some(stack(&all, T::OnActionTrigger)), false, None)
        }
        "R-anim-kebab-many" => (1, stack(&[E::Fade, E::Shake], T::OnActionTrigger), false, "", vec![], None, None, false, Some("kebab:0")),
        n => match n.strip_prefix("R-anim-fx-").and_then(|fx| all.iter().find(|e| crate::editor::property::animation::effect_name(**e).eq_ignore_ascii_case(fx))) {
            Some(e) => (1, stack(&[*e], T::OnActionTrigger), false, "", vec![], None, None, false, None),
            None => return,
        },
    };
    if name == "R-anim-apply-same" { if let Some(node) = app.selected_node_mut().as_deref_mut() { node.inspector.animation_options[1].apply_same = true; } }
    if let Some(node) = app.selected_node_mut().as_deref_mut() { node.animations = animations; }
    audit(ctx, id, tab, menu, query, &folded, one, every, paste_open, open);
}

/// The Backend Query window's states and the type each shows (None for the open menu), in the
/// order of the original's menu for a project without Supabase tables.
pub const BACKEND_STATES: &[(&str, Option<usize>)] = &[
    ("R-page-backend-menu", None), ("R-page-backend-collection", Some(0)), ("R-page-backend-docref", Some(1)), ("R-page-backend-apicall", Some(2)),
    ("R-page-backend-sqlite", Some(3)), ("R-page-backend-algolia", Some(4)), ("R-page-backend-customclass", Some(5)),
];

/// The page Actions states and the category each opens ("" for none).
pub const ACTION_STATES: &[(&str, &str)] = &[
    ("R-page-actions-blocks", ""), ("R-page-actions-added", ""), ("R-page-actions-trigger", ""), ("R-page-actions-kebab", ""),
    ("R-page-actions-navigation", "Navigation"), ("R-page-actions-backend", "Backend/Database"), ("R-page-actions-state", "State Management"),
    ("R-page-actions-widgetui", "Widget/UI Interactions"), ("R-page-actions-alerts", "Alerts/Notifications"), ("R-page-actions-utilities", "Utilities"),
    ("R-page-actions-share", "Share"), ("R-page-actions-animation", "Animation"), ("R-page-actions-integrations", "Integrations"),
    ("R-page-actions-custom", "Custom Actions"), ("R-page-actions-cloudfn", "Firebase Cloud Function"), ("R-page-actions-edgefn", "Supabase Edge Function"),
    ("R-page-actions-accessibility", "Accessibility"),
];

/// The Custom Code file states: the file opened, and what is open on it.
pub const FILE_STATES: &[(&str, &str)] = &[
    ("F01-main", "lib/main.dart"), ("F02-main-initial", "lib/main.dart"), ("F03-main-final", "lib/main.dart"),
    ("F04-main-variable", "lib/main.dart"), ("F05-main-setvariable", "lib/main.dart"), ("F06-main-discard", "lib/main.dart"),
    ("F07-manifest", "android/app/src/main/AndroidManifest.xml"), ("F08-manifest-activity", "android/app/src/main/AndroidManifest.xml"),
    ("F09-manifest-application", "android/app/src/main/AndroidManifest.xml"), ("F10-manifest-component", "android/app/src/main/AndroidManifest.xml"),
    ("F11-manifest-variable", "android/app/src/main/AndroidManifest.xml"),
    ("F12-proguard", "android/app/proguard-rules.pro"), ("F13-proguard-rule", "android/app/proguard-rules.pro"),
    ("F14-gradle", "android/app/build.gradle"), ("F15-gradle-dependency", "android/app/build.gradle"),
    ("F16-gradle-plugin", "android/app/build.gradle"), ("F17-gradle-repository", "android/app/build.gradle"),
    ("F18-mainactivity", "android/app/src/main/kotlin/com/example/app/MainActivity.kt"),
    ("F19-plist", "ios/Runner/Info.plist"), ("F20-plist-property", "ios/Runner/Info.plist"),
    ("F21-entitlements", "ios/Runner/Runner.entitlements"), ("F22-entitlements-entitlement", "ios/Runner/Runner.entitlements"),
    ("F23-appdelegate", "ios/Runner/AppDelegate.swift"), ("F24-appdelegate-import", "ios/Runner/AppDelegate.swift"),
    ("F25-appdelegate-snippet", "ios/Runner/AppDelegate.swift"), ("F26-podfile", "ios/Podfile"),
];

/// Opens the state's file in the Custom Code scope and, once the panel supports it, what the
/// original showed open on it (a chooser, an add dialog, a new variable, the discard prompt).
/// A new custom function, action or widget open in the code editor (orig/08-custom-items).
pub const CUSTOM_STATES: &[(&str, &str)] = &[
    ("F30-cfunction", "Functions"), ("F31-caction", "Actions"), ("F32-cwidget", "Widgets"),
    ("F33-cfunction-type", "Functions"), ("F34-cfunction-arg", "Functions"), ("F35-cfunction-copilot", "Functions"), ("F36-cfunction-discard", "Functions"),
    ("F37-cfunction-delete", "Functions"), ("F38-caction-return", "Actions"), ("F39-caction-boilerplate", "Actions"), ("F40-caction-argtype", "Actions"),
    ("F41-cwidget-preview", "Widgets"), ("F42-cwidget-arg", "Widgets"), ("F43-cwidget-argtype", "Widgets"), ("F44-cwidget-duplicate", "Widgets"), ("F45-cwidget-boilerplate", "Widgets"),
];

fn file_setup(name: &str, app: &mut FlowApp, ctx: &egui::Context) {
    if let Some((_, category)) = CUSTOM_STATES.iter().find(|(n, _)| *n == name) {
        let file = crate::editor::code::custom::new_original(&app.project, category);
        let path = crate::editor::data::sources::source_path(&file);
        app.project.setup().custom_code.push(file);
        let index = app.project.custom_code.len() - 1;
        crate::editor::code::file_editor::open(&mut app.schema, &mut app.editor, &path);
        crate::editor::code::custom_editor::audit(ctx, app, index, name);
        return;
    }
    let Some((_, path)) = FILE_STATES.iter().find(|(n, _)| *n == name) else { return };
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("file_explorer_scope"), 3usize));
    // Its folder unfolded around it, as after clicking it in the original's tree.
    if let Some((_, label, _)) = crate::editor::code::file_editor::FILES.iter().find(|f| f.2 == *path) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("reveal_explorer_row"), label.to_string()));
    }
    crate::editor::code::file_editor::open(&mut app.schema, &mut app.editor, path);
    crate::editor::code::file_editor::audit_state(app, name);
}

/// Right-panel states: one widget of each kind captured in the original's test page
/// (evidence/original-screens20261114/right/), selected inside a Column with the Properties tab open.
pub const RIGHT_WIDGETS: &[(&str, &str)] = &[
    ("R-aspectratio", "AspectRatio"), ("R-audioplayer", "AudioPlayer"), ("R-badge", "Badge"), ("R-barcode", "Barcode"),
    ("R-blur", "Blur"), ("R-button", "Button"), ("R-calendar", "Calendar"), ("R-card", "Card"), ("R-carousel", "Carousel"),
    ("R-chart", "Chart"), ("R-checkbox", "Checkbox"), ("R-checkboxgroup", "CheckboxGroup"), ("R-checkboxlisttile", "CheckboxListTile"),
    ("R-choicechips", "ChoiceChips"), ("R-circleimage", "CircleImage"), ("R-column", "Column"), ("R-conditionalbuilder", "ConditionalBuilder"),
    ("R-container", "Container"), ("R-counterbutton", "CountController"), ("R-creditcardform", "CreditCardForm"),
    ("R-datatable", "PaginatedDataTable"), ("R-divider", "Divider"), ("R-draggable", "Draggable"), ("R-dropdown", "DropDown"),
    ("R-expandable", "Expandable"), ("R-flex", "Flex"), ("R-flippablecard", "FlippableCard"), ("R-googlemap", "GoogleMap"),
    ("R-gridview", "GridView"), ("R-icon", "Icon"), ("R-iconbutton", "IconButton"), ("R-image", "Image"),
    ("R-languageselector", "LanguageSelector"), ("R-listtile", "ListTile"), ("R-listview", "ListView"),
    ("R-lottieanimation", "LottieAnimation"), ("R-markdown", "Markdown"), ("R-mediadisplay", "MediaDisplay"),
    ("R-mouseregion", "MouseRegion"), ("R-pageview", "PageView"), ("R-pdfviewer", "PdfViewer"), ("R-pincode", "PinCode"),
    ("R-placepicker", "PlacePicker"), ("R-progressbar", "ProgressBar"), ("R-radiobutton", "RadioButton"), ("R-ratingbar", "RatingBar"),
    ("R-richtext", "RichText"), ("R-riveanimation", "RiveAnimation"), ("R-row", "Row"), ("R-signature", "Signature"),
    ("R-slidablelisttile", "SlidableListTile"), ("R-slider", "Slider"), ("R-spacer", "Spacer"), ("R-stack", "Stack"),
    ("R-staggeredview", "StaggeredView"), ("R-staticmap", "StaticMap"), ("R-stickyheader", "StickyHeader"),
    ("R-swipeablestack", "SwipeableStack"), ("R-switch", "Switch"), ("R-switchlisttile", "SwitchListTile"), ("R-tabbar", "TabBar"),
    ("R-text", "Text"), ("R-textfield", "TextField"), ("R-timer", "Timer"), ("R-toggleicon", "ToggleIcon"), ("R-tooltip", "Tooltip"),
    ("R-transform", "Transform"), ("R-verticaldivider", "VerticalDivider"), ("R-videoplayer", "VideoPlayer"), ("R-webview", "WebView"),
    ("R-wrap", "Wrap"), ("R-youtubeplayer", "YoutubePlayer"),
];

fn right_setup(name: &str, app: &mut FlowApp) {
    use crate::core::model::{Kind, Node, PALETTE};
    app.right = crate::studio::RightTab::Properties;
    // The original's widget captures (right/live/*-0.png, 1500x1346) had its right panel
    // starting at x 1188: 318 px with this panel's margins.
    if RIGHT_WIDGETS.iter().any(|(n, _)| *n == name) && std::env::var("FULLAPP_PARITY_LIVE").is_ok() { app.right_panel_width = Some(318.0); }
    if name == "R-page" { app.selected = None; return; }
    // The page's other tabs (right/pagetabs/page-*).
    if let Some(tab) = match name { "R-page-actions" => Some(crate::studio::RightTab::Actions), n if n.starts_with("R-page-backend") => Some(crate::studio::RightTab::BackendQuery),
        "R-page-anim" => Some(crate::studio::RightTab::Animations), n if n.starts_with("R-page-state") => Some(crate::studio::RightTab::LocalState),
        n if n.starts_with("R-page-actions-") => Some(crate::studio::RightTab::Actions), _ => None } {
        app.selected = None;
        app.right = tab;
        if let Some(page) = app.page_mut() { page.state.clear(); page.on_load.clear(); }
        return;
    }
    // The other tabs of a ListTile (right/live/tab-*).
    let tab = match name { "R-tab-actions" => Some(crate::studio::RightTab::Actions), "R-tab-backend" => Some(crate::studio::RightTab::BackendQuery),
        "R-tab-anim" => Some(crate::studio::RightTab::Animations), "R-tab-docs" => Some(crate::studio::RightTab::Documentation), _ => None };
    let name = if tab.is_some() { "R-listtile" } else { name };
    let Some((_, label)) = RIGHT_WIDGETS.iter().find(|(n, _)| *n == name) else { return };
    let kinds: Vec<Kind> = PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
    let Some(kind) = kinds.into_iter().find(|k| k.label() == *label) else { return };
    let node = Node::new(kind);
    // The Rive panel lists what it reads in the file: read it before the screenshot.
    if kind == Kind::RiveAnimation { crate::render::rive::file::load_now(&crate::editor::property::widget_specs::text(&node.props, kind, "path")); }
    let id = node.id;
    let column = Node::new(Kind::Column).kids(vec![node]);
    if let Some(page) = app.page_mut() { page.root.children.insert(0, column); }
    app.selected = Some(id);
    if let Some(tab) = tab { app.right = tab; }
}

/// State that isn't reached by clicking (which tab of the palette, a search).
pub fn setup(name: &str, app: &mut FlowApp, ctx: &egui::Context) {
    if name.starts_with("R-") {
        right_setup(name, app);
        if name.starts_with("R-page-state-") { crate::editor::property::inspector::local_state_audit(app, ctx, name); }
        if name.starts_with("R-anim-") { anim_setup(name, app, ctx); return; }
        if name.starts_with("R-prop-") { prop_setup(name, app, ctx); return; }
        if let Some(kind) = name.strip_prefix("R-edit-") {
            right_setup(&format!("R-{kind}"), app);
            if let Some(node) = app.selected_node_mut().as_deref_mut() {
                let spec = &mut node.props.spec;
                let mut set = |k: &str, v: &str| { spec.insert(k.into(), v.into()); };
                match kind {
                    "radiobutton" => { set("axis", "Horizontal"); set("selected_color", "#e53935ff"); set("unselected_color", "#1e88e5ff"); set("spacing", "16"); node.props.form_mut().initial_option = node.props.options().first().cloned().unwrap_or_default(); }
                    "pincode" => { set("shape", "Circle"); set("field_w", "56"); set("field_h", "56"); set("inactive", "#e53935ff"); set("selected", "#43a047ff"); set("background", "#fff3e0ff"); set("hint_char", "*"); }
                    "dropdown" => { set("fill", "#fff3e0ff"); set("border_w", "2"); set("icon", "search"); set("icon_color", "#e53935ff"); set("icon_size", "30"); }
                    "checkboxgroup" => { set("border", "#e53935ff"); set("radius", "10"); set("unchecked.color", "#1e88e5ff"); set("unchecked.size", "18"); }
                    "switch" => { node.props.form_mut().inactive_track_color = crate::core::model::ColorRef::Custom([0xe5, 0x39, 0x35, 255]); node.props.form_mut().inactive_thumb_color = crate::core::model::ColorRef::Custom([0x1e, 0x88, 0xe5, 255]); }
                    "barcode" => { set("dims", "1D Barcode"); set("fg", "#e53935ff"); set("bg", "#fff3e0ff"); set("w", "260"); set("h", "90"); set("value", "FULLAPP-42"); }
                    "calendar" => { set("color", "#e53935ff"); set("cell_radius", "4"); set("monday", "true"); set("row_h", "34"); set("icon_color", "#1e88e5ff"); }
                    "placepicker" => { set("fill", "#43a047ff"); set("radius", "20"); set("border_w", "2"); set("border", "#1e88e5ff"); set("icon", "search"); set("icon_size", "22"); set("h", "52"); }
                    "expandable" => { set("background", "#fff3e0ff"); set("header_align", "Start"); set("collapsed_icon", "add"); set("expanded_icon", "remove"); set("icon_color", "#e53935ff"); }
                    "chart" => { set("x_title", "Month"); set("y_title", "Sales"); set("x_labels", "true"); set("y_labels", "true"); set("x_interval", "1"); set("y_interval", "2"); set("grid", "true"); set("border", "true"); set("dots", "true"); set("dashed", "true"); set("legend_on", "true"); set("legend", "2026"); set("color", "#e53935ff"); set("thickness", "3"); set("background", "#fff3e0ff"); set("y_title_color", "#1e88e5ff"); }
                    "transform" => { set("type", "Rotate"); set("rotate", "-12"); let mut t = crate::core::model::Node::new(crate::core::model::Kind::Container); *t.props.fill_mut() = crate::core::model::ColorRef::Custom([0xe5, 0x39, 0x35, 255]); node.children.push(t); }
                    "googlemap" => { set("map_style", "Night"); set("markers", "Single"); set("marker_color", "Green"); set("traffic", "true"); set("user_location", "true"); set("zoom", "16"); }
                    "staticmap" => { set("style", "Dark"); set("rotation", "30"); set("tilt", "40"); set("marker_color", "#e53935ff"); set("radius", "16"); }
                    "videoplayer" => { set("aspect", "1.6"); set("speed", "true"); }
                    "mediadisplay" => { set("view", "Video Player"); set("radius", "20"); set("speed", "true"); }
                    "swipeablestack" => { set("count", "3"); set("scale", "0.9"); set("offset_x", "20"); set("offset_y", "24"); }
                    "webview" => { set("html_on", "true"); set("html", "<h1>Hello</h1><p>Some <b>HTML</b> shown as text.</p>"); }
                    "pdfviewer" => { set("horizontal", "true"); }
                    "audioplayer" => { set("elevation", "6"); set("duration.color", "#e53935ff"); set("duration.size", "14"); }
                    "youtubeplayer" => { set("mute", "true"); }
                    "textfield" => { set("label.custom", "true"); set("label.color", "#e53935ff"); set("label.size", "16"); set("hint.custom", "true"); set("hint.color", "#1e88e5ff"); *node.props.label_mut() = "Email".into(); *node.props.hint_mut() = "you@example.com".into(); }
                    _ => {}
                }
            }
            return;
        }
        if let Some((_, kind)) = BACKEND_STATES.iter().find(|(n, _)| *n == name) {
            // The original's project has no collections, API calls, SQLite queries, Algolia
            // indexes or Supabase tables: each type shows what's missing.
            app.project.setup().collections.clear();
            app.project.setup().api_calls.clear();
            app.project.setup().data_types.retain(|t| t.folder != "Supabase");
            crate::core::project_setting::sqlite::READ_QUERIES.clear(app.project.setup());
            crate::core::project_setting::algolia::INDEXES.clear(app.project.setup());
            crate::editor::property::inspector::query_window_audit(ctx, *kind);
        }
        if let Some((_, category)) = ACTION_STATES.iter().find(|(n, _)| *n == name) {
            let page = app.page_mut().map(|p| p.id).unwrap_or(0);
            let target = crate::action::FlowTarget::PageLoad(page);
            match name {
                "R-page-actions-blocks" => ctx.data_mut(|d| d.insert_temp(egui::Id::new("actions_tab_blocks"), true)),
                "R-page-actions-trigger" => crate::action::inline_audit(ctx, target, false, true, None, true, false),
                "R-page-actions-kebab" => crate::action::inline_audit(ctx, target, false, true, None, false, true),
                _ => crate::action::inline_audit(ctx, target, true, true, (!category.is_empty()).then_some(*category), false, false),
            }
        }
        return;
    }
    if name.starts_with('F') { file_setup(name, app, ctx); return; }
    if !name.starts_with('P') || !name.contains('-') { return; }
    let palette_tab = |tab: usize| ctx.data_mut(|d| d.insert_temp(egui::Id::new("palette_tab"), tab));
    match name {
        "P17-Yamls" | "P17-Yamls-Node" | "P17-Yamls-Error" => {
            let path = crate::export::project_yaml::files(&app.project).into_iter().map(|(p, _)| p).find(|p| p.contains("/node/id-Text_"));
            let mut st = crate::editor::data::yaml_edit::State { open: true, ..Default::default() };
            if name != "P17-Yamls" { st.path = path; }
            if name == "P17-Yamls-Error" { st.draft = Some("key: broken\nprops: [unclosed\n".into()); }
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("project_yamls"), st));
        }
        "P01-Palette-List" => app.palette.list = true,
        "P01-Palette-Components" => { palette_tab(1); app.left = LeftTab::Components; }
        "P01-Palette-Templates" | "P01-Hover-UseMyTheme" => palette_tab(2),
        "P01-Palette-Theme" => palette_tab(3),
        "P01-Palette-Search" => app.palette.query = "FAB".into(),
        "P01-Palette-NoResults" | "P01-Palette-RequestWidget" => app.palette.query = "zzq".into(),
        _ => {}
    }
    let scope = |s: usize| ctx.data_mut(|d| d.insert_temp(egui::Id::new("file_explorer_scope"), s));
    let home = app.project.pages.first().map(|p| (p.id, p.name.clone()));
    let first_of = |app: &FlowApp, kind: crate::core::model::Kind| {
        fn find(n: &crate::core::model::Node, k: crate::core::model::Kind) -> Option<u64> { if n.kind == k { return Some(n.id); } n.children.iter().find_map(|c| find(c, k)) }
        app.root().and_then(|r| find(r, kind))
    };
    if name.starts_with("P02-") {
        // A "pages" folder holding the first page, as in the original's test project.
        if let Some((id, _)) = &home {
            let mut config = crate::editor::code::file_editor::configuration(&app.project);
            config.folders.push(crate::editor::code::file_editor::Folder { name: "pages".into(), pages: vec![*id], ..Default::default() });
            crate::editor::code::file_editor::store(app.project.setup(), &config);
        }
    }
    if name.starts_with("P06-") { app.project.setup().collections.clear(); }
    if name.starts_with("P10-") { app.project.setup().assets.clear(); }
    if name.starts_with("P11-") { app.project.setup().custom_code.retain(|f| f.category != "Cloud Functions"); }
    if name.starts_with("P12-") { app.project.setup().test_groups.clear(); app.schema.pilot_page = 0; }
    if name.starts_with("P13-") { app.project.setup().ai_agents.clear(); }
    if name.starts_with("P14-") { app.project.setup().app_events.clear(); }
    if name.starts_with("P16-") { app.schema.settings_sel = 0; }
    if name.starts_with("P09-") { app.project.setup().api_calls.clear(); app.project.setup().api_groups.clear(); app.schema.api_open = None; app.schema.group_open = None; }
    if name.starts_with("P08-") {
        app.schema.values_tab = if name == "P08-Constants" { 2 } else { 0 };
        if name == "P08-Constants" { app.project.setup().constants.clear(); }
    }
    if name.starts_with("P07-") {
        // The test project's data types (panels/07-datatypes/00-page).
        use crate::core::model::{DataType, VarType, Variable};
        let fields = [("service", VarType::String), ("date", VarType::DateTime), ("time", VarType::String), ("clientName", VarType::String), ("phone", VarType::String), ("notes", VarType::String)]
            .into_iter().map(|(n, t)| Variable::new(n, t, "")).collect();
        app.project.setup().data_types = vec![DataType { name: "Appointment".into(), fields, folder: String::new() }, DataType { name: "Todo".into(), fields: vec![], folder: String::new() }];
        app.schema.selected_type = 0;
        app.project.setup().enums.clear();
        if name == "P07-Enums" { app.schema.schema_tab = 1; } else { app.schema.schema_tab = 0; }
        if name == "P07-Create" { ctx.data_mut(|d| d.insert_temp(egui::Id::new("data_type_dialog"), (None::<usize>, String::new(), String::new()))); }
        if name == "P07-Edit" { ctx.data_mut(|d| d.insert_temp(egui::Id::new("data_type_dialog"), (Some(0usize), "Appointment".to_string(), String::new()))); }
    }
    match name {
        "P03-Search-Results" => app.left_panel.search_query = "Home".into(),
        "P03-Search-Expanded" => app.left_panel.search_query = "Image".into(),
        "P02-Explorer-Pages" | "P02-Hover-ViewAllPages" => scope(1),
        "P02-Explorer-Components" | "P02-ComponentMenu" => scope(2),
        "P02-Explorer-Custom" => scope(3),
        "P02-Rename" => if let Some((id, page)) = home { ctx.data_mut(|d| d.insert_temp(egui::Id::new("explorer_renaming"), ("page".to_string(), id, page, true))); },
        "P02-Delete" => if let Some((id, _)) = home { ctx.data_mut(|d| d.insert_temp(egui::Id::new("explorer_deleting"), ("page".to_string(), id))); },
        "P02-Wrap" => if let Some(id) = first_of(app, crate::core::model::Kind::Text) { app.selected = Some(id); ctx.data_mut(|d| d.insert_temp(egui::Id::new("wrap_replace_picker"), (id, false))); },
        "P02-Replace" => if let Some(id) = first_of(app, crate::core::model::Kind::Column) { app.selected = Some(id); ctx.data_mut(|d| d.insert_temp(egui::Id::new("wrap_replace_picker"), (id, true))); },
        "P02-Insert" => {
            app.selected = first_of(app, crate::core::model::Kind::Column);
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::studio::dialogs::GALLERY_TAB), 3usize));
            app.new_page = Some(crate::studio::NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
        }
        _ => {}
    }
}

/// The scripted inputs of a state, by frame.
pub fn steps(name: &str) -> Vec<(u32, Step)> {
    use Step::*;
    match name {
        "P01-Palette-AddMenu" => vec![(50, Click("\u{e933}"))],
        "P01-Palette-AddPage" => vec![(40, Click("\u{e933}")), (55, Hover("Add Page"))],
        "P01-Palette-AddComponent" => vec![(40, Click("\u{e933}")), (55, Hover("Add Component"))],
        "P01-Palette-AddCustomCode" => vec![(40, Click("\u{e933}")), (55, Hover("Add Custom Code"))],
        "P01-Palette-Detached" => vec![(50, Click("\u{e3ae}"))],
        "P01-Palette-RequestWidget" => vec![(50, Click("+  Request Widget"))],
        "P01-Palette-FolderDialog" => vec![(40, Click("\u{e933}")), (60, Click("Add Folder"))],
        "P01-Gallery-Flows" => vec![(40, Click("\u{e933}")), (60, Click("Add Flow"))],
        "P01-Gallery-Page" => vec![(30, Click("\u{e933}")), (45, Hover("Add Page")), (75, Click("Use Template"))],
        "P01-Gallery-Component" => vec![(30, Click("\u{e933}")), (45, Hover("Add Component")), (75, Click("Use Template"))],
        "P01-Hover-Builtin" => vec![(50, Hover("\u{ef37}"))],
        "P01-Hover-Components" => vec![(50, Hover("\u{e915}"))],
        "P01-Hover-Templates" => vec![(50, Hover("\u{e207}"))],
        "P01-Hover-Theme" => vec![(50, Hover("\u{e59f}"))],
        "P01-Hover-Detach" => vec![(50, Hover("\u{e3ae}"))],
        "P01-Hover-Add" => vec![(50, Hover("\u{e933}"))],
        "P01-Hover-Grid" => vec![(50, Hover("\u{e90b}"))],
        "P01-Hover-UseMyTheme" => vec![(50, Hover("ⓘ"))],
        "P02-Hover-All" => vec![(50, Hover("\u{e92e}"))],
        "P02-Hover-Pages" => vec![(50, Hover("x<400,y>48:\u{e914}"))],
        "P02-Hover-Add" => vec![(50, Hover("x<400,y>48:\u{e933}"))],
        "P02-Hover-ViewAllPages" => vec![(50, Hover("x<400,y>48:\u{e90b}"))],
        "P02-Hover-Lock" => vec![(50, Hover("x<400,y>48:\u{e10c}"))],
        "P02-Hover-Split" => vec![(50, Hover("x<400,y>48:\u{e3b7}"))],
        "P02-Hover-Collapse" => vec![(50, Hover("x<400,y>48:\u{e694}"))],
        "P02-PageMenu" => vec![(50, RightClick("x<400,y>48:HomePage"))],
        "P02-PageMenu-Usages" => vec![(40, RightClick("x<400,y>48:HomePage")), (55, Hover("Find Usages"))],
        "P02-PageMenu-Move" => vec![(40, RightClick("x<400,y>48:HomePage")), (55, Hover("Move to Folder"))],
        "P02-ComponentMenu" => vec![(50, RightClick("x<400,y>48:PriceTag"))],
        "P02-FolderMenu" => vec![(50, RightClick("x<400,y>48:pages"))],
        "P02-WidgetMenu" => vec![(50, RightClick("x<400,y>48:Column"))],
        "P03-Search-Filter" => vec![(50, Click("x<400:\u{e986}"))],
        "P04-View" => vec![(60, Click("View"))],
        "P10-Team" => vec![(50, Click("Team"))],
        "P15-StartFrom" => vec![(50, Click("Start from..."))],
        "P15-Hover-Dark" => vec![(50, Hover("x<400:\u{e178}"))],
        "P15-Hover-AddColor" => vec![(50, Hover("x<400:\u{e13d}"))],
        "P10-Hover-Upload" => vec![(50, Hover("⇪  Upload Media"))],
        "P11-Hover-Plus" | "P12-Hover-Plus" | "P13-Hover-Plus" | "P14-Hover-Plus" => vec![(50, Hover("x<400:+"))],
        "P11-Hover-Docs" | "P13-Hover-Docs" | "P14-Hover-Docs" => vec![(50, Hover("x<400:\u{e05f}"))],
        "P11-PlusMenu" => vec![(50, Click("x<400:+"))],
        "P09-Hover-Plus" => vec![(50, Hover("x<400:+"))],
        "P09-Hover-Import" => vec![(50, Hover("x<400:\u{f05f9}"))],
        "P09-PlusMenu" => vec![(50, Click("x<400:+"))],
        "P09-Import" => vec![(50, Click("x<400:\u{f05f9}"))],
        "P08-Hover-Warn" => vec![(50, Hover("⚠"))],
        "P08-Hover-Edit" => vec![(50, Hover("x>1000:\u{f00d}"))],
        "P08-Hover-Delete" => vec![(50, Hover("x>1000:\u{efaa}"))],
        "P07-Hover-Plus" => vec![(50, Hover("x<400:+"))],
        "P07-PlusMenu" => vec![(50, Click("x<400:+"))],
        "P07-RowMenu" => vec![(50, RightClick("x<400,y>48:{ }  Appointment"))],
        "P07-Kebab" => vec![(50, Click("⋮"))],
        "P07-Hover-FieldName" => vec![(50, Hover("Field Name  ⓘ"))],
        "P07-Hover-Default" => vec![(50, Hover("Default Value  ⓘ"))],
        "P06-Hover-Gear" => vec![(50, Hover("x<400:\u{f36e}"))],
        "P06-Hover-Plus" => vec![(50, Hover("x<400:+"))],
        "P06-Create" => vec![(50, Click("x<400:+"))],
        "P06-Settings" => vec![(50, Click("x<400:\u{f36e}"))],
        "P04-Search" => vec![(60, Click("\u{e567}"))],
        "P04-PageMenu" => vec![(70, RightClick("x>400,y>100:HomePage"))],
        "P04-Hover-Search" => vec![(60, Hover("\u{e567}"))],
        "P04-Hover-Fit" => vec![(60, Hover("\u{e2cb}"))],
        "P04-Hover-Arrange" => vec![(60, Hover("Auto-arrange"))],
        "P04-Hover-Undo" => vec![(60, Hover("\u{e68c}"))],
        "P04-Hover-Refresh" => vec![(60, Hover("\u{e514}"))],
        "P03-Hover-Filter" => vec![(50, Hover("x<400:\u{e986}"))],
        "P03-Search-Expanded" => vec![(50, Click("x<400,y>90:Image"))],
        _ => vec![],
    }
}

/// Where a text shape with exactly this text is drawn and visible. Bounds may come first:
/// "x<400,y>100:Name" keeps to that part of the window (the left panel below the top bar).
fn locate(shapes: &[egui::epaint::ClippedShape], label: &str) -> Option<egui::Pos2> {
    let (bounds, name) = match label.split_once(':') {
        Some((b, n)) if !b.is_empty() && b.split(',').all(|c| (c.starts_with('x') || c.starts_with('y')) && (c.contains('<') || c.contains('>'))) => (b, n),
        _ => ("", label),
    };
    let fits = |p: egui::Pos2| bounds.split(',').filter(|c| !c.is_empty()).all(|c| {
        let value = if c.starts_with('x') { p.x } else { p.y };
        let limit: f32 = c[2..].parse().unwrap_or(0.0);
        if c.as_bytes()[1] == b'<' { value < limit } else { value > limit }
    });
    fn all(shape: &egui::Shape, clip: egui::Rect, label: &str, out: &mut Vec<egui::Pos2>) {
        match shape {
            egui::Shape::Text(t) if t.galley.job.text == label => {
                let center = t.pos + t.galley.size() / 2.0;
                if clip.contains(center) { out.push(center); }
            }
            egui::Shape::Vec(shapes) => for s in shapes { all(s, clip, label, out) },
            _ => {}
        }
    }
    for s in shapes {
        let mut out = vec![];
        all(&s.shape, s.clip_rect, name, &mut out);
        if let Some(p) = out.into_iter().find(|p| fits(*p)) { return Some(p); }
    }
    None
}

/// The input events for this frame, read against the previous frame's shapes. A hover lasts until
/// the next step; a click presses on its frame and releases on the next.
pub fn events(name: &str, frame: u32, shapes: &[egui::epaint::ClippedShape], held: &mut Option<egui::Pos2>) -> Vec<egui::Event> {
    let press = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let steps = steps(name);
    let mut events = vec![];
    for (i, (at, step)) in steps.iter().enumerate() {
        let next = steps.get(i + 1).map(|(n, _)| *n).unwrap_or(u32::MAX);
        match *step {
            Step::Click(label) if *at == frame => {
                if let Some(pos) = locate(shapes, label) { events.extend([egui::Event::PointerMoved(pos), press(pos, true)]); *held = Some(pos); }
            }
            Step::Click(_) if *at + 1 == frame => {
                if let Some(pos) = held.take() { events.push(press(pos, false)); }
            }
            Step::RightClick(label) if *at == frame => {
                if let Some(pos) = locate(shapes, label) {
                    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE };
                    events.extend([egui::Event::PointerMoved(pos), button(true), button(false)]);
                }
            }
            // One move, then the pointer rests (tooltips wait for a still pointer).
            Step::Hover(label) if frame == *at || frame == *at + 1 => {
                if frame == *at { *held = locate(shapes, label); }
                if let Some(pos) = *held { events.push(egui::Event::PointerMoved(pos)); }
            }
            Step::Hover(_) if frame == next => { held.take(); }
            _ => {}
        }
    }
    events
}
