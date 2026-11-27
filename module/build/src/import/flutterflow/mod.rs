//! Reading a FlutterFlow project from the archive its Developer Menu › "Download Project YAMLs"
//! saves (`<project id>_yamls.zip`, or the same files unzipped): the person's own project,
//! exported from their account. Its layout is the one `project_yaml` writes: app-details.yaml,
//! theme/color-scheme.yaml, page/id-Scaffold_<key>.yaml with page-widget-tree-outline.yaml and
//! one node/id-<Type>_<key>.yaml per widget, the same for component/. The tree, names, texts,
//! theme styles, colours, sizes, paddings, radii, layout and the main settings of each widget are
//! read; values bound to page state, generated lists or functions show as "[name]", component
//! parameters stay bound to their parameter, and widget types the rebuild doesn't draw are kept
//! as a labelled box. The actions of every trigger are read once the tree is (`ff_import_actions`). An archive this
//! build wrote (`fullappFormat` in app-details.yaml) is read whole by `project_yaml_read` instead.

pub use fullapp_build_core::import::flutterflow::*;
pub use fullapp_build_core::import::flutterflow::{props};
use crate::core::bindings::{Binding, Input, Source};
use crate::core::model::*;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;

    /// A template's code files (« Add Code File », custom-code-files/) come over in their folder and are exported at
    /// lib/custom_code/<name>, their relative imports said from lib; a library's Library Values come over typed, an
    /// enum's default by its value's name.
    #[test]
    fn code_files_and_library_values_come_over() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "Lib"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("custom-code-files/id-pgk3ty.yaml", r#"{"identifier": {"name": "intl_phone_field.dart", "key": "pgk3ty"}, "folderKey": "fs18usns",
            "code": "import '../library_values.dart';\nclass IntlPhoneField {\n  final String code = FFLibraryValues().appName;\n}\n"}"#);
        put("custom-code-files/id-x2.yaml", r#"{"identifier": {"name": "providers/chat_provider.dart", "key": "x2"}, "code": "import '../models/message.dart';\nclass ChatProvider {}\n"}"#);
        put("folders.yaml", r#"{"rootFolders": [{"key": "__ff_custom_code__", "name": "CustomCode", "children": [{"key": "__ff_custom_code_actions__", "name": "Actions"}, {"key": "fs18usns", "name": "Utility"}]}]}"#);
        put("enums/id-vcqwi.yaml", r#"{"identifier": {"name": "authOption", "key": "vcqwi"}, "elements": [{"identifier": {"name": "Firebase", "key": "995lb"}}, {"identifier": {"name": "None", "key": "mmgsp"}}]}"#);
        put("library-values.yaml", r#"{"libraryParameters": [{"identifier": {"name": "appName", "key": "v1"}, "defaultValue": {}, "dataType": {"scalarType": "String", "nonNullable": true}},
            {"identifier": {"name": "bufferSize", "key": "v2"}, "defaultValue": {"serializedValue": "12"}, "dataType": {"scalarType": "Integer"}},
            {"identifier": {"name": "Authentication", "key": "v3"}, "defaultValue": {"serializedValue": "mmgsp"}, "dataType": {"scalarType": "Enum", "nonNullable": true, "subType": {"enumIdentifier": {"name": "authOption", "key": "vcqwi"}}}}]}"#);
        let (project, _) = marketplace_project(&files).unwrap();
        let code: Vec<&crate::editor::data::sources::SourceFile> = project.custom_code.iter().filter(|f| f.category == crate::editor::data::sources::CODE_FILES).collect();
        assert_eq!(code.len(), 2);
        let phone = code.iter().find(|f| f.name == "intl_phone_field.dart").unwrap();
        assert_eq!(crate::editor::data::sources::source_path(phone), "lib/custom_code/intl_phone_field.dart");
        assert!(crate::editor::data::sources::source_error(phone, &project.custom_code).is_none());
        // In the « Utility » folder of CustomCode, as FlutterFlow's explorer shows it.
        let config = crate::editor::code::file_editor::configuration(&project);
        let folder = config.source_folder(phone).map(|i| config.folders[i].name.clone());
        assert_eq!(folder.as_deref(), Some("Utility"));
        let exported = crate::editor::data::sources::export_files(&project);
        let file = exported.iter().find(|f| f.path == "lib/custom_code/intl_phone_field.dart").expect("the code file is exported");
        assert!(file.text.contains("import '/library_values.dart';"), "{}", file.text);
        let chat = exported.iter().find(|f| f.path == "lib/custom_code/providers/chat_provider.dart").expect("a code file in a folder is exported");
        assert!(chat.text.contains("import '/custom_code/models/message.dart';"), "{}", chat.text);
        let values = crate::setting::app_setting::library::values(&project);
        let by = |n: &str| values.iter().find(|v| v.name == n).cloned().unwrap();
        assert_eq!((by("appName").ty.as_str(), by("appName").nullable), ("String", false));
        assert_eq!((by("bufferSize").ty.as_str(), by("bufferSize").default.as_str()), ("Integer", "12"));
        assert_eq!((by("Authentication").ty.as_str(), by("Authentication").data_type.as_str(), by("Authentication").default.as_str()), ("Enum", "authOption", "None"));
    }

    /// The palette's own colours (`customPaletteColors`) are theme colours, which a widget's colour names
    /// (`paletteColorName`) and custom code reads by name (b0vs's primaryBtnText, ShopApp's lineColor).
    #[test]
    fn a_templates_palette_colours_are_the_themes() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("theme/color-scheme.yaml", r#"{"primary": {"value": "4283120111"}, "customPaletteColors": [{"value": "4294967295", "paletteColorName": "primaryBtnText", "darkModeColor": {"value": "4278190080"}}, {"value": "4292928487", "paletteColorName": "Icon Color"}]}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "body": {"key": "Column_b", "children": [{"key": "Icon_i"}]}}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column"}"#);
        put(&format!("{dir}/id-Icon_i.yaml"), r#"{"key": "Icon_i", "type": "Icon", "props": {"icon": {"iconDataValue": {"inputValue": {"codePoint": 58136, "family": "MaterialIcons", "name": "home"}}, "colorValue": {"inputValue": {"paletteColorName": "Icon Color"}}}}}"#);
        let (project, _) = marketplace_project(&files).unwrap();
        let colour = |name: &str| project.theme.colors.iter().find(|c| c.name == name).map(|c| (c.light, c.dark));
        assert_eq!(colour("Primary Btn Text"), Some(([255, 255, 255, 255], [0, 0, 0, 255])), "{:?}", project.theme.colors.iter().map(|c| &c.name).collect::<Vec<_>>());
        assert!(colour("Icon Color").is_some());
        let mut found = None;
        project.pages[0].root.walk(&mut |n| if n.kind == Kind::Icon { found = Some(format!("{:?}", n.props)); });
        assert!(found.as_deref().is_some_and(|p| p.contains("Icon Color")), "{found:?}");
    }

    /// The theme's own icon fonts (theme.yaml `customIconFamilys`, ShopApp's « Menu »): their file from the cache,
    /// declared for the canvas and the export, their icons the picker's; an icon of the AppBar's Leading draws its
    /// glyph, not its initial.
    #[test]
    fn a_templates_icon_fonts_come_from_its_theme() {
        let cache = std::env::temp_dir().join(format!("fullapp-template-icons-{}", std::process::id()));
        std::fs::create_dir_all(cache.join("cb")).unwrap();
        std::fs::write(cache.join("cb/menu.ttf"), b"ttf").unwrap();
        std::fs::write(cache.join("index.json"), r#"{"projects/p/assets/k/Menu.ttf": "cb/menu.ttf"}"#).unwrap();
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("theme.yaml", r#"{"customIconFamilys": [{"familyName": "Menu", "iconFilePath": "projects/p/assets/k/Menu.ttf", "icons": [{"iconName": "menu4", "codePoint": 59404}]}]}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "appBar": {"key": "AppBar_b", "children": [{"key": "IconButton_l"}]}, "body": {"key": "Column_b"}}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-AppBar_b.yaml"), r#"{"key": "AppBar_b", "type": "AppBar", "props": {"appBar": {}}}"#);
        put(&format!("{dir}/id-IconButton_l.yaml"), r#"{"key": "IconButton_l", "type": "IconButton", "props": {"iconButton": {"icon": {"iconDataValue": {"inputValue": {"codePoint": 59404, "family": "Menu", "isCustom": true, "name": "menu4"}}}}}}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column"}"#);
        let (project, _) = marketplace_project_at(&files, Some(&cache)).unwrap();
        let fonts = crate::render::media::icon_fonts(&project);
        assert_eq!(fonts, vec![("Menu".to_string(), cache.join("cb/menu.ttf").to_string_lossy().to_string())], "{:?}", project.settings);
        assert_eq!(crate::editor::property::icon_picker::custom_icons(&project), ["custom:Menu:e80c:menu4"]);
        let pubspec = crate::export::codegen::all_files(&project).into_iter().find(|f| f.path == "pubspec.yaml").unwrap().text;
        assert!(pubspec.contains("family: \"Menu\""), "{pubspec}");
        let _ = std::fs::remove_dir_all(&cache);
    }

    /// A marketplace template in the current format (marketplace_import::migrate): its pictures from the cache
    /// (no network), the widgets ff_import_widgets reads, a text FlutterFlow left out as empty, a button's text in
    /// its style's colour, a gradient, a phone-hidden widget, a FloatingActionButton, and a theme font of its own.
    #[test]
    fn a_marketplace_template_comes_over_with_its_cached_files_and_widgets() {
        let cache = std::env::temp_dir().join(format!("fullapp-template-assets-{}", std::process::id()));
        std::fs::create_dir_all(cache.join("ab")).unwrap();
        std::fs::write(cache.join("ab/photo.png"), b"png").unwrap();
        std::fs::write(cache.join("ab/font.otf"), b"otf").unwrap();
        std::fs::write(cache.join("index.json"), r#"{"projects/p/assets/k/photo.png": "ab/photo.png", "projects/p/assets/f/SF Pro.otf": "ab/font.otf"}"#).unwrap();
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("theme.yaml", r#"{"customFonts": [{"fontFamily": "SF Pro", "fontFileData": [{"fontFilePath": "projects/p/assets/f/SF Pro.otf", "weight": "w400"}]}]}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "body": {"key": "Column_b", "children": [{"key": "Image_i"}, {"key": "Tab_t"}, {"key": "Text_e"}, {"key": "Button_n"}, {"key": "Container_g"}]}, "children": [{"key": "FloatingActionButton_f", "children": [{"key": "Icon_c"}]}]}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column", "props": {"column": {}}}"#);
        put(&format!("{dir}/id-Image_i.yaml"), r#"{"key": "Image_i", "type": "Image", "props": {"image": {"pathValue": {"inputValue": "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/p/assets/k/photo.png"}}, "responsiveVisibility": {"phoneHidden": true}}}"#);
        put(&format!("{dir}/id-Tab_t.yaml"), r#"{"key": "Tab_t", "type": "Tab", "props": {"tab": {"text": {"textValue": {"inputValue": "Posts"}}}}}"#);
        put(&format!("{dir}/id-Text_e.yaml"), r#"{"key": "Text_e", "type": "Text", "props": {"text": {"themeStyle": "BODY_MEDIUM", "textValue": {}}}}"#);
        put(&format!("{dir}/id-Button_n.yaml"), r#"{"key": "Button_n", "type": "Button", "props": {"button": {"text": {"themeStyle": "LABEL_MEDIUM", "textValue": {"inputValue": "Go"}}}}}"#);
        put(&format!("{dir}/id-Container_g.yaml"), r#"{"key": "Container_g", "type": "Container", "props": {"container": {"boxDecoration": {"gradient": {"colors": [{"color": {"inputValue": {"color": {"themeColor": "PRIMARY"}}}, "transitionPoint": {"inputValue": {"serializedValue": "0"}}}, {"color": {"inputValue": {"color": {"themeColor": "SECONDARY"}}}, "transitionPoint": {"inputValue": {"serializedValue": "1"}}}], "angleValue": {"inputValue": 45}}, "image": {"pathValue": {"inputValue": "projects/p/assets/k/photo.png"}}}}}}"#);
        put(&format!("{dir}/id-FloatingActionButton_f.yaml"), r#"{"key": "FloatingActionButton_f", "type": "FloatingActionButton", "props": {"floatingActionButton": {"elevationValue": {"inputValue": 4}}}}"#);
        put(&format!("{dir}/id-Icon_c.yaml"), r#"{"key": "Icon_c", "type": "Icon", "props": {"icon": {"iconDataValue": {"inputValue": {"name": "edit"}}}}}"#);
        let (project, _) = marketplace_project_at(&files, Some(&cache)).unwrap();
        let photo = cache.join("ab/photo.png").to_string_lossy().to_string();
        let page = &project.pages[0];
        let kids = &page.root.children;
        assert_eq!((kids[0].props.image_path(), kids[0].props.responsive_visibility.mobile), (&photo, false));
        assert_eq!(kids[1].props.text(), "Posts");
        assert_eq!(kids[2].props.text(), "", "a text FlutterFlow didn't write is empty, not « Hello World »");
        assert_eq!(*kids[3].props.color(), ColorRef::theme(Theme::style_default_color("Label Medium")));
        assert!(kids[4].props.gradient());
        assert_eq!((kids[4].props.spec.get("gradient_angle").map(String::as_str), kids[4].props.container().background_image.as_str()), (Some("45"), photo.as_str()));
        assert!(project.assets.contains(&photo), "a cached picture is in the project's Media");
        assert_eq!((page.fab.as_deref(), page.fab_options.elevation), (Some("edit"), 4.0));
        let fonts: BTreeMap<String, Vec<String>> = serde_json::from_str(crate::core::project_setting::theme::TEXT_FONTS.raw(&project).unwrap()).unwrap();
        assert_eq!(fonts["SF Pro"][0], cache.join("ab/font.otf").to_string_lossy());
        let _ = std::fs::remove_dir_all(&cache);
    }

    /// The AppBar's widgets by their slot (Leading, title, Actions, Bottom), the Drawer's and EndDrawer's content, and
    /// their actions read onto them; a page's On Shortcut Press on its body's root, with its keys; the page exported
    /// with them all (`leading:`, `actions: [...]`, `bottom:`, `Drawer(child:)`, `CallbackShortcuts`).
    #[test]
    fn the_app_bar_drawer_and_shortcuts_of_a_template_come_over() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", r#"{"name": "T"}"#);
        put("fullapp-marketplace.json", r#"{"item": "x", "schema": "FFProject"}"#);
        put("page/id-Scaffold_a.yaml", r#"{"name": "Home"}"#);
        put("page/id-Scaffold_b.yaml", r#"{"name": "Other"}"#);
        put("page/id-Scaffold_b/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_b", "body": {"key": "Column_o"}}}"#);
        put("page/id-Scaffold_b/page-widget-tree-outline/node/id-Column_o.yaml", r#"{"key": "Column_o", "type": "Column"}"#);
        put("page/id-Scaffold_a/page-widget-tree-outline.yaml", r#"{"node": {"key": "Scaffold_a", "appBar": {"key": "AppBar_r", "title": {"key": "Row_t", "children": [{"key": "Image_l"}, {"key": "Text_t"}]}, "children": [{"key": "IconButton_m"}, {"key": "IconButton_s"}, {"key": "Row_x", "children": [{"key": "Text_x"}]}]}, "body": {"key": "Column_b"}, "children": [{"key": "Drawer_d", "children": [{"key": "Column_d", "children": [{"key": "Text_d"}]}]}, {"key": "EndDrawer_e", "children": [{"key": "Container_e"}]}]}}"#);
        let dir = "page/id-Scaffold_a/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_a.yaml"), r#"{"key": "Scaffold_a", "type": "Scaffold"}"#);
        put(&format!("{dir}/id-AppBar_r.yaml"), r#"{"key": "AppBar_r", "type": "AppBar", "props": {"appBar": {"bottomHeight": {"pixelsValue": {"inputValue": 40}}}}, "childPropertyMap": {"title": {"keyRefs": [{"key": "Row_t"}]}, "leading": {"keyRefs": [{"key": "IconButton_m"}]}, "actions": {"keyRefs": [{"key": "IconButton_s"}]}, "bottom": {"keyRefs": [{"key": "Row_x"}]}}}"#);
        put(&format!("{dir}/id-Row_t.yaml"), r#"{"key": "Row_t", "type": "Row"}"#);
        put(&format!("{dir}/id-Image_l.yaml"), r#"{"key": "Image_l", "type": "Image"}"#);
        put(&format!("{dir}/id-Text_t.yaml"), r#"{"key": "Text_t", "type": "Text", "props": {"text": {"textValue": {"inputValue": "Wallet"}}}}"#);
        put(&format!("{dir}/id-IconButton_m.yaml"), r#"{"key": "IconButton_m", "type": "IconButton", "props": {"iconButton": {"iconValue": {"inputValue": {"iconDataValue": {"inputValue": {"name": "menu"}}}}}}}"#);
        put(&format!("{dir}/id-IconButton_s.yaml"), r#"{"key": "IconButton_s", "type": "IconButton", "props": {"iconButton": {"iconValue": {"inputValue": {"iconDataValue": {"inputValue": {"name": "search"}}}}}}}"#);
        put(&format!("{dir}/id-Row_x.yaml"), r#"{"key": "Row_x", "type": "Row"}"#);
        put(&format!("{dir}/id-Text_x.yaml"), r#"{"key": "Text_x", "type": "Text", "props": {"text": {"textValue": {"inputValue": "Tabs"}}}}"#);
        put(&format!("{dir}/id-Column_b.yaml"), r#"{"key": "Column_b", "type": "Column"}"#);
        put(&format!("{dir}/id-Drawer_d.yaml"), r#"{"key": "Drawer_d", "type": "Drawer", "props": {"drawer": {"elevationValue": {"inputValue": 8}}}}"#);
        put(&format!("{dir}/id-Column_d.yaml"), r#"{"key": "Column_d", "type": "Column"}"#);
        put(&format!("{dir}/id-Text_d.yaml"), r#"{"key": "Text_d", "type": "Text", "props": {"text": {"textValue": {"inputValue": "Profile"}}}}"#);
        put(&format!("{dir}/id-EndDrawer_e.yaml"), r#"{"key": "EndDrawer_e", "type": "EndDrawer"}"#);
        put(&format!("{dir}/id-Container_e.yaml"), r#"{"key": "Container_e", "type": "Container"}"#);
        // Actions: the leading button opens… a page, the action button and the drawer's text navigate, the page has a
        // shortcut (Meta + Shift + G) going back.
        let navigate = |trigger: &str, to: &str| format!(r#"{{"rootAction": {{"key": "r1", "action": {{"key": "a1", "navigate": {{"isNavigateBack": false, "pageNodeKeyRef": {{"key": "{to}"}}}}}}}}, "trigger": {trigger}}}"#);
        put(&format!("{dir}/id-IconButton_m/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-IconButton_s/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-Text_d/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-Text_t/trigger_actions/id-ON_TAP.yaml"), &navigate(r#"{"triggerType": "ON_TAP"}"#, "Scaffold_b"));
        put(&format!("{dir}/id-Scaffold_a/trigger_actions/id-0.yaml"), &navigate(r#"{"triggerType": "ON_SHORTCUT_PRESS", "shortcutInfo": {"keyboardKeys": ["8589935094", "8589935090", "103"]}}"#, "Scaffold_b"));
        let (project, report) = marketplace_project(&files).unwrap();
        assert_eq!((report.actions, report.actions_skipped), (5, 0), "{:?}", report.action_notes);
        let page = project.pages.iter().find(|p| p.name == "Home").unwrap();
        let bar = page.app_bar.as_ref().unwrap();
        let tapped = |n: &Node| n.flows.iter().any(|f| f.trigger == Trigger::OnTap && !f.actions.is_empty());
        let title = bar.title_widget.as_deref().unwrap();
        assert_eq!((title.kind, title.children.len(), bar.title.as_str()), (Kind::Row, 2, "Wallet"), "a Row title stays a Row, its text mirrored");
        assert!(tapped(&title.children[1]));
        let leading = bar.leading.as_deref().unwrap();
        assert_eq!((leading.kind, leading.props.icon().as_str()), (Kind::IconButton, "menu"));
        assert!(tapped(leading));
        assert_eq!(bar.actions.len(), 1);
        assert!(tapped(&bar.actions[0]));
        assert_eq!((bar.bottom.as_ref().map(|b| b.kind), bar.options.bottom_height), (Some(Kind::Row), Some(40.0)));
        let drawer = page.drawer_options.child.as_ref().unwrap();
        assert_eq!((page.drawer, drawer.kind, page.drawer_options.elevation), (true, Kind::Column, 8.0));
        assert!(tapped(&drawer.children[0]));
        assert_eq!(page.end_drawer_options.child.as_ref().map(|c| c.kind), Some(Kind::Container));
        // Every slot's widget is found as the body's are.
        for slot in page.slots() { assert!(crate::studio::find_node(&project, slot.id).is_some()); }
        // The page's shortcut on its body's root, its keys with it.
        let shortcut = page.root.flows.iter().find(|f| f.trigger == Trigger::OnShortcut(1)).unwrap();
        assert_eq!(shortcut.actions.len(), 1);
        assert_eq!(crate::action::shortcuts::keys(&page.root, 1), vec![8589935094, 8589935090, 103]);
        // The page's code: its bar's slots, its drawers' content, its shortcut.
        let code = crate::export::codegen::page_file(&project, page).text;
        for part in ["leading: ", "actions: [", "bottom: PreferredSize(", "preferredSize: Size.fromHeight(40.0)", "drawer: Drawer(elevation: 8.0, child: ", "endDrawer: Drawer(", "CallbackShortcuts(", "LogicalKeySet(LogicalKeyboardKey(0x2000001f6), LogicalKeyboardKey(0x2000001f2), LogicalKeyboardKey(0x67))", "Focus(autofocus: true"] {
            assert!(code.contains(part), "{part} in\n{code}");
        }
        assert!(!code.contains("ListTile(title: Text("), "a drawer with its own content doesn't list the pages: {code}");
        // Saved and read back (the project's file, the YAML archive) with its slots and its shortcut.
        let json = crate::core::model::project_to_json(&project);
        let back = crate::core::model::project_from_json(&json).unwrap();
        let again = back.pages.iter().find(|p| p.name == "Home").unwrap();
        assert_eq!(again.app_bar, page.app_bar);
        assert_eq!((&again.drawer_options, &again.end_drawer_options), (&page.drawer_options, &page.end_drawer_options));
        assert_eq!(crate::action::shortcuts::keys(&again.root, 1), vec![8589935094, 8589935090, 103]);
        let archive = crate::export::project_yaml::files(&project);
        let read = crate::import::project_yaml_read::read(&archive.into_iter().collect()).unwrap();
        let read_page = read.pages.iter().find(|p| p.name == "Home").unwrap();
        assert_eq!(read_page.app_bar.as_ref().map(|b| (b.leading.is_some(), b.actions.len(), b.bottom.is_some())), Some((true, 1, true)));
        assert!(read_page.drawer_options.child.is_some());
        assert!(read_page.root.flows.iter().any(|f| f.trigger == Trigger::OnShortcut(1)));
        assert_eq!(crate::action::shortcuts::keys(&read_page.root, 1), vec![8589935094, 8589935090, 103]);
    }

    /// The storage bucket's files are one reference whatever their form (its address, a stray backslash, %-escapes).
    #[test]
    fn a_bucket_file_is_one_reference_in_any_form() {
        for form in ["https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/p/assets/k/a%402x.png", "projects/p/assets/k/a%402x.png", "projects/p/assets/k/a@2x.png\\"] {
            assert_eq!(asset_reference(form), "projects/p/assets/k/a@2x.png", "{form}");
        }
        assert_eq!(asset_reference("https://picsum.photos/600"), "https://picsum.photos/600");
    }

    /// The rebuild's own "Download Project YAMLs" archive reads back: same pages, components,
    /// texts and the start page.
    #[test]
    fn an_exported_archive_reads_back() {
        let original = crate::core::model::project_from_template("Travel App", "Round Trip");
        let zip = crate::export::project_yaml::zip(&crate::export::project_yaml::files(&original));
        let files = unzip(&zip).unwrap();
        let (project, report) = project_from(&files).unwrap();
        assert_eq!(project.name, "Round Trip");
        assert_eq!(project.pages.len(), original.pages.len());
        assert_eq!(report.pages, original.pages.len());
        assert_eq!(project.components.len(), original.components.len());
        let texts = |p: &Project| { let mut t = vec![]; for page in &p.pages { page.root.walk(&mut |n| if n.kind == Kind::Text { t.push(n.props.text().clone()) }); } t.sort(); t };
        assert_eq!(texts(&project), texts(&original));
        assert!(report.widgets > 10);
    }

    /// The rules FlutterFlow's own YAML needs: a component's dummy root goes, a Column left
    /// unset is centred across, a size left out is natural, a bar of height 0 has no title,
    /// Actions, generated-list labels and the nav bar (VocoStar's shapes, 2026-11-15).
    #[test]
    fn actions_generated_lists_and_the_nav_bar_come_over_as_the_original_shows_them() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("nav-bar.yaml", "show: true\nnavBarType: FLOATING_NAV_BAR\nfloatingNavBarSettings:\n  itemPadding:\n    topValue:\n      inputValue: 10\npageKeyRefOrder:\n  - key: Scaffold_p2\n  - key: Scaffold_p1\n");
        for (key, name) in [("Scaffold_p1", "Home"), ("Scaffold_p2", "Other")] {
            put(&format!("page/id-{key}.yaml"), &format!("name: {name}\n"));
            put(&format!("page/id-{key}/page-widget-tree-outline/node/id-{key}.yaml"), &format!("key: {key}\ntype: Scaffold\nprops:\n  scaffold:\n    navBarItem:\n      show: true\n      label:\n        textValue:\n          inputValue: {name}\n"));
        }
        put("page/id-Scaffold_p2/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p2\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: Button_n1\n      - key: ListView_l1\n        children:\n          - key: Text_t1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Button_n1.yaml"), "key: Button_n1\ntype: Button\nprops:\n  button:\n    text:\n      textValue:\n        inputValue: Go\n");
        put(&format!("{dir}/id-Button_n1/trigger_actions/id-ON_TAP.yaml"), "rootAction:\n  key: r1\n  action:\n    key: a1\n  followUpAction:\n    key: r2\n    action:\n      key: a2\ntrigger:\n  triggerType: ON_TAP\n");
        put(&format!("{dir}/id-Button_n1/trigger_actions/id-ON_TAP/action/id-a1.yaml"), "waitAction:\n  durationMillisValue:\n    inputValue: 500\nkey: a1\n");
        put(&format!("{dir}/id-Button_n1/trigger_actions/id-ON_TAP/action/id-a2.yaml"), "navigate:\n  isNavigateBack: false\n  pageNodeKeyRef:\n    key: Scaffold_p2\nkey: a2\n");
        put(&format!("{dir}/id-ListView_l1.yaml"), "key: ListView_l1\ntype: ListView\nprops:\n  listView: {}\ngeneratorVariable:\n  identifier:\n    name: appOnBoard\n");
        put(&format!("{dir}/id-Text_t1.yaml"), "key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: GENERATOR_VARIABLE\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: title\n        nodeKeyRef:\n          key: ListView_l1\n");
        let (project, report) = project_from(&files).unwrap();
        let home = project.pages.iter().find(|p| p.name == "Home").unwrap();
        let other = project.pages.iter().find(|p| p.name == "Other").unwrap();
        let button = &home.root.children[0];
        // Wait, then Navigate To (crate::import::flutterflow::action).
        let calls: Vec<(String, String)> = button.flows[0].actions.iter().filter_map(|a| if let Action::Do(c) = a { Some((c.kind.clone(), c.get(if c.kind == "wait" { "millis" } else { "page" }).to_string())) } else { None }).collect();
        assert_eq!(calls, vec![("wait".to_string(), "500".to_string()), ("navigate_to".to_string(), other.id.to_string())]);
        assert_eq!(report.actions, 2);
        // "[appOnBoard item -> title]", in a list marked for the builder's template-and-copies view.
        let list = &home.root.children[1];
        assert_eq!(list.props.spec.get("generator").map(String::as_str), Some("appOnBoard"));
        assert_eq!(list.children[0].props.text(), "[appOnBoard item -> title]");
        assert!(project.show_nav_bar && home.nav_item.as_ref().is_some_and(|i| i.label == "Home"));
        assert_eq!(crate::core::project_setting::navbar::STYLE.raw(&project).map(String::as_str), Some("Floating Nav Bar"));
        assert_eq!(crate::core::project_setting::navbar::ORDER.raw(&project).unwrap(), &serde_json::to_string(&[other.id, home.id]).unwrap());
    }

    /// Font Awesome and custom icons keep their font, a parameter is found by its key.
    /// A Wrap keeps what FlutterFlow's YAML says of it: spacing, run spacing, both alignments, cross alignment,
    /// direction, vertical direction and clip (FFWrap's fields and enum names).
    /// What the right panel shows of VocoStar comes over (vocostar-panels-20261120): a component's parameters in their
    /// declaration order, required when non-nullable; an instance's custom function values and Unique Key; a custom
    /// widget's values by its parameters' keys (not the stale passes), a colour and a page state; the Scaffold's
    /// switches; a switch set from a global property and shown under a condition; a computed list's description.
    #[test]
    fn the_right_panel_values_come_over_as_flutterflow_shows_them() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("app-state.yaml", "fields:\n  - parameter:\n      identifier:\n        name: appMenu\n        key: s1\n      dataType:\n        listType:\n          scalarType: DataStruct\n        subType:\n          dataStructIdentifier:\n            name: menu\n");
        put("custom-functions/id-f1.yaml", "identifier:\n  name: parseJson\n  key: f1\narguments:\n  - identifier:\n      name: textString\n      key: a1\n    dataType:\n      scalarType: String\nreturnParameter:\n  dataType:\n    scalarType: JSON\n");
        put("custom-widgets/id-w1.yaml", "identifier:\n  name: Camera\n  key: w1\nparameters:\n  - identifier:\n      name: dimensions\n      key: d2\n    dataType:\n      scalarType: WidgetProperty\n  - identifier:\n      name: fontSize\n      key: n2\n    dataType:\n      scalarType: Double\n  - identifier:\n      name: colour\n      key: c2\n    dataType:\n      scalarType: Color\n  - identifier:\n      name: recording\n      key: r2\n    dataType:\n      scalarType: Boolean\n");
        put("component/id-Container_c1.yaml", "name: Card\nparams:\n  zz1:\n    identifier:\n      name: mediaID\n      key: zz1\n    dataType:\n      scalarType: String\n      nonNullable: true\n  aa2:\n    identifier:\n      name: output\n      key: aa2\n    dataType:\n      scalarType: JSON\n  mm3:\n    identifier:\n      name: type\n      key: mm3\n    dataType:\n      scalarType: String\n      nonNullable: true\n");
        put("component/id-Container_c1/component-widget-tree-outline.yaml", "node:\n  key: Container_c1\n  children:\n    - key: Switch_s1\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Container_c1.yaml", "key: Container_c1\ntype: Container\nname: Card\nisDummyRoot: true\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Switch_s1.yaml",
            "key: Switch_s1\ntype: Switch\nprops:\n  visibility:\n    visibleValue:\n      variable:\n        source: FUNCTION_CALL\n        functionCall:\n          values:\n            - variable:\n                source: WIDGET_CLASS_PARAMETER\n                baseVariable:\n                  widgetClass:\n                    paramIdentifier:\n                      name: type\n                      key: mm3\n            - inputValue:\n                serializedValue: home\n          condition:\n            relation: EQUAL_TO\n      mostRecentInputValue: true\n  switchWidget:\n    initialValueValue:\n      variable:\n        source: GLOBAL_PROPERTIES\n        baseVariable:\n          globalProperties:\n            property: IS_LIGHT_MODE\n");
        put("page/id-Scaffold_p1.yaml", "name: Library\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: ListView_l1\n        children:\n          - key: Container_i1\n      - key: Container_w1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\nprops:\n  scaffold:\n    safeArea: true\n    disableAndroidBackButton: true\n    navBarItem:\n      show: true\n      alwaysShowNavBar: true\n      navIcon:\n        sizeValue:\n          inputValue: 26\n        iconDataValue:\n          inputValue:\n            name: folder_rounded\n      label:\n        textValue:\n          inputValue: Library\n");
        put(&format!("{dir}/id-ListView_l1.yaml"), "key: ListView_l1\ntype: ListView\ngeneratorVariable:\n  identifier:\n    name: menu\n  variable:\n    source: LOCAL_STATE\n    baseVariable:\n      localState:\n        fieldIdentifier:\n          name: appCategory\n          key: s1\n        stateVariableType: APP_STATE\n    operations:\n      - listWhereOperation:\n          conditionVariable:\n            source: LIST_MAP\n            baseVariable:\n              listMap: {}\n            operations:\n              - accessDataStructField:\n                  fieldIdentifier:\n                    name: app_page\n              - listContains:\n                  element:\n                    inputValue:\n                      serializedValue: library\n      - listSortOperation:\n          sortKey:\n            source: LIST_MAP\n            baseVariable:\n              listMap: {}\n            operations:\n              - accessDataStructField:\n                  fieldIdentifier:\n                    name: menu_index\n");
        put(&format!("{dir}/id-Container_i1.yaml"), "key: Container_i1\ntype: Container\ncomponentClassKeyRef:\n  key: Container_c1\nparameterValues:\n  parameterPasses:\n    zz1:\n      paramIdentifier:\n        name: mediaID\n        key: zz1\n      variable:\n        source: GENERATOR_VARIABLE\n        baseVariable:\n          generatorVariable: {}\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: id\n        nodeKeyRef:\n          key: ListView_l1\n    aa2:\n      paramIdentifier:\n        name: output\n        key: aa2\n      variable:\n        source: FUNCTION_CALL\n        functionCall:\n          values:\n            - variable:\n                source: GENERATOR_VARIABLE\n                baseVariable:\n                  generatorVariable: {}\n                operations:\n                  - accessDataStructField:\n                      fieldIdentifier:\n                        name: output\n                nodeKeyRef:\n                  key: ListView_l1\n          customFunction:\n            name: parseJson\n            key: f1\ndynamicComponentKey:\n  uniqueKey:\n    source: FUNCTION_CALL\n    functionCall:\n      stringInterpolation: {}\n      values:\n        - inputValue:\n            serializedValue: listall\n");
        put(&format!("{dir}/id-Container_w1.yaml"), "key: Container_w1\ntype: Container\nparameterValues:\n  parameterPasses:\n    d1:\n      paramIdentifier:\n        name: dimensions\n        key: d1\n      widgetProperty:\n        dimensions:\n          width:\n            percentOfScreenSizeValue:\n              inputValue: 100\n          height:\n            percentOfScreenSizeValue:\n              inputValue: 100\n    d2:\n      paramIdentifier:\n        name: dimensions\n        key: d2\n      widgetProperty:\n        dimensions:\n          width:\n            percentOfScreenSizeValue:\n              inputValue: 100\n          height:\n            percentOfScreenSizeValue:\n              inputValue: 95\n    a1:\n      paramIdentifier:\n        name: fontSize\n        key: a1\n      inputValue:\n        serializedValue: \"16.0\"\n    n2:\n      paramIdentifier:\n        name: fontSize\n        key: n2\n      inputValue:\n        serializedValue: \"24.0\"\n    c2:\n      paramIdentifier:\n        name: colour\n        key: c2\n      inputValue:\n        color:\n          value: \"4294967295\"\n    r2:\n      paramIdentifier:\n        name: recording\n        key: r2\n      variable:\n        source: LOCAL_STATE\n        baseVariable:\n          localState:\n            fieldIdentifier:\n              name: isRecording\n            stateVariableType: WIDGET_CLASS_STATE\n  customWidgetIdentifier:\n    name: Camera\n    key: w1\n");
        let (project, _) = project_from(&files).unwrap();
        let card = project.components.iter().find(|c| c.name == "Card").unwrap();
        let params: Vec<(&str, bool)> = card.root.inspector.component_parameters.iter().map(|v| (v.name.as_str(), v.required)).collect();
        assert_eq!(params, [("mediaID", true), ("output", false), ("type", true)]);
        // The switch: Is Light Mode, shown when type == 'home' (and in the builder).
        let switch = &card.root;
        assert_eq!(switch.kind, Kind::Switch);
        assert_eq!(switch.props.bindings.get("checked").map(|b| (b.source, b.name.as_str())), Some((Source::Global, "Is Light Mode")));
        let visible = switch.props.bindings.get("visible").unwrap();
        assert_eq!((crate::core::bindings::describe(visible).as_str(), switch.props.show_in_builder), ("type == 'home'", true));
        assert!(crate::export::codegen::component_file(&project, card).text.contains("'home'"), "the condition is exported");
        let page = project.pages.iter().find(|p| p.name == "Library").unwrap();
        assert!(page.disable_android_back_button && page.safe_area && !page.hide_keyboard_on_tap);
        assert!(page.nav_style.always_show && page.nav_style.icon_size == Some(26.0));
        let list = &page.root.children[0];
        let value = list.inspector.dynamic.as_ref().and_then(|d| d.value.as_ref()).unwrap();
        assert_eq!(crate::core::bindings::describe(value), "Sorted appMenu → List Contains Item by Item in List → menu_index");
        let instance = &list.children[0];
        let shown = |name: &str| instance.inspector.component_arguments.get(name).and_then(|i| i.variable.as_deref()).map(crate::core::bindings::describe);
        assert_eq!((shown("mediaID").as_deref(), shown("output").as_deref()), (Some("menu item → id"), Some("parseJson(a)")));
        let output = instance.inspector.component_arguments["output"].variable.as_deref().unwrap();
        assert_eq!(output.args["textString"].variable.as_deref().map(|b| (b.source, b.name.as_str(), b.page)), Some((Source::DynamicItem, "menu.output", Some(list.id))));
        assert_eq!(instance.props.bindings.get(crate::widget::component_ref::UNIQUE_KEY).map(crate::core::bindings::describe).as_deref(), Some("Text Combination"));
        let camera = &page.root.children[1];
        let args = camera.props.custom_args();
        assert_eq!((args["fontSize"].as_str(), args["colour"].as_str(), camera.props.height), ("24.0", "#FFFFFFFF", 95.0));
        assert_eq!(crate::core::bindings::bound(&args["recording"]).map(|b| (b.source, b.name)), Some((Source::PageState, "isRecording".to_string())));
    }

    #[test]
    fn an_old_custom_widget_instance_is_named_by_its_widget_only() {
        // WTia2voc…'s Datepicker2: a node typed Container whose custom widget is named (`customWidgetName`), not keyed.
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("custom-widgets/id-w1.yaml", "identifier:\n  name: Datepicker2\n  key: w1\nparameters:\n  - identifier:\n      name: colortext\n      key: c1\n    dataType:\n      scalarType: Color\n");
        put("page/id-Scaffold_p1.yaml", "name: Agenda\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: Container_w1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-Column_b1.yaml"), "key: Column_b1\ntype: Column\n");
        put(&format!("{dir}/id-Container_w1.yaml"), "key: Container_w1\ntype: Container\ncustomWidgetName: Datepicker2\nparameterValues:\n  customWidgetName: Datepicker2\n  parameterPasses:\n    colortext:\n      paramIdentifier:\n        name: colortext\n      inputValue:\n        color:\n          value: \"4278219775\"\n");
        let (project, _) = project_from(&files).unwrap();
        let page = project.pages.iter().find(|p| p.name == "Agenda").unwrap();
        let widget = &page.root.children[0];
        assert_eq!((widget.kind, widget.props.custom_name().as_str()), (Kind::CustomWidget, "Datepicker2"));
        assert_eq!(widget.props.custom_args()["colortext"].as_str(), "#FF0073FF");
    }

    #[test]
    fn a_wrap_reads_all_its_settings() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Wrap_w1\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Scaffold_p1.yaml", "key: Scaffold_p1\ntype: Scaffold\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Wrap_w1.yaml", "key: Wrap_w1\ntype: Wrap\nprops:\n  wrap:\n    spacingValue:\n      inputValue: 6\n    runSpacingValue:\n      inputValue: 4\n    childAlignment: wrap_space_between\n    runAlignment: wrap_center\n    crossAxisAlignment: wrap_cross_end\n    direction: FF_AXIS_VERTICAL\n    verticalDirection: FF_VERTICAL_DIRECTION_UP\n    clipBehavior: FF_CLIP_ANTI_ALIAS\n");
        let (project, _) = project_from(&files).unwrap();
        let mut found = None;
        project.pages[0].root.walk(&mut |n| if n.kind == Kind::Wrap { found = Some(n.props.clone()) });
        let p = found.expect("the Wrap");
        let f = p.form();
        assert_eq!((p.spacing(), f.run_spacing, f.wrap_alignment.as_str(), f.run_alignment.as_str(), f.wrap_cross.as_str(), f.wrap_vertical, f.vertical_up, f.clip.as_str()),
            (6.0, 4.0, "Space Between", "Center", "End", true, true, "Anti Alias"));
    }

    #[test]
    fn flutterflow_yaml_reads_with_its_own_defaults() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("component/id-Container_c1.yaml", "name: Card\nparams:\n  k1:\n    identifier:\n      name: title\n      key: k1\n    dataType:\n      scalarType: String\n");
        put("component/id-Container_c1/component-widget-tree-outline.yaml", "node:\n  key: Container_c1\n  children:\n    - key: Text_t1\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Container_c1.yaml", "key: Container_c1\ntype: Container\nname: Card\nisDummyRoot: true\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Text_t1.yaml",
            "key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: WIDGET_CLASS_PARAMETER\n        baseVariable:\n          widgetClass:\n            paramIdentifier:\n              name: oldTitle\n              key: k1\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  appBar:\n    key: AppBar_a1\n  body:\n    key: Column_b1\n    children:\n      - key: Image_i1\n      - key: Icon_f1\n      - key: Icon_g1\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-AppBar_a1.yaml", "key: AppBar_a1\ntype: AppBar\nprops:\n  appBar:\n    toolbarHeight:\n      pixelsValue:\n        inputValue: 0\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Column_b1.yaml", "key: Column_b1\ntype: Column\nprops:\n  column:\n    mainAxisAlignment: main_axis_start\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Image_i1.yaml", "key: Image_i1\ntype: Image\nprops:\n  image:\n    dimensions:\n      width:\n        pixelsValue:\n          inputValue: 175\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Icon_f1.yaml", "key: Icon_f1\ntype: Icon\nprops:\n  icon:\n    iconDataValue:\n      inputValue:\n        codePoint: 62000\n        family: FontAwesomeSolid\n        package: font_awesome_flutter\n        packageIcon:\n          fontAwesome: redoAlt\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline/node/id-Icon_g1.yaml", "key: Icon_g1\ntype: Icon\nprops:\n  icon:\n    iconDataValue:\n      inputValue:\n        codePoint: 59393\n        family: MyFlutterApp\n        isCustom: true\n        name: crownn\n");
        let mut body_first = files.clone();
        body_first.insert("page/id-Scaffold_p1/page-widget-tree-outline.yaml".into(), "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n  appBar:\n    key: AppBar_a1\n".into());
        let (project, _) = project_from(&files).unwrap();
        // The Widget Tree lists the bar where the outline writes it: first here, after the body in a page made blank.
        assert!(!project.pages[0].app_bar.as_ref().unwrap().after_body);
        assert!(project_from(&body_first).unwrap().0.pages[0].app_bar.as_ref().unwrap().after_body);
        let card = &project.components[0];
        assert_eq!(card.root.kind, Kind::Text, "the dummy root is gone");
        assert_eq!(card.root.props.bindings.get("text").map(|b| b.name.as_str()), Some("title"), "found by key");
        let page = &project.pages[0];
        let bar = page.app_bar.as_ref().unwrap();
        assert!(bar.title.is_empty());
        assert_eq!(bar.toolbar_height, Some(0.0));
        assert_eq!(page.root.props.cross_axis(), CrossAxis::Center);
        let image = &page.root.children[0].props;
        assert_eq!((image.width_mode, image.width, image.height_mode), (SizeMode::Fixed, 175.0, SizeMode::Auto));
        // A Font Awesome 5 name keeps its code point (62000 = f230), which the 6 font draws.
        assert_eq!(page.root.children[1].props.icon(), "fas:redoAlt:f230");
        assert_eq!(page.root.children[2].props.icon(), "custom:MyFlutterApp:e801:crownn");
    }

    /// VocoStar's languages, the actions on component instances, the API calls and the lists computed from app state or
    /// from a call's response: read, shown and exported (none of it came over before 2026-11-19).
    #[test]
    fn languages_instance_actions_api_calls_and_computed_lists_come_over() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("languages.yaml", "languages:\n  - language: en\n  - language: fr\n  - language: ko\nprimaryLanguage:\n  language: en\ndisplayLanguage:\n  language: en\n");
        put("languages/translation/id-t1.yaml", "translationIdentifier:\n  key: t1\ntranslations:\n  - language:\n      language: en\n    text: Hello\n  - language:\n      language: fr\n    text: Bonjour\n  - language:\n      language: ko\n    text: 안녕하세요\n");
        put("data-structs/id-d1.yaml", "identifier:\n  name: board\n  key: d1\nfields:\n  - identifier:\n      name: title\n    dataType:\n      scalarType: String\n  - identifier:\n      name: space\n    dataType:\n      scalarType: String\n  - identifier:\n      name: index\n    dataType:\n      scalarType: Integer\n");
        put("app-state.yaml", "fields:\n  - parameter:\n      identifier:\n        name: boards\n        key: s1\n      dataType:\n        listType:\n          scalarType: DataStruct\n        subType:\n          dataStructIdentifier:\n            name: board\n");
        put("api-group/id-g1.yaml", "identifier:\n  name: Gateway\n  key: g1\nbaseUrl: https://api.example.com\nsharedSettings: {}\n");
        put("api-group/id-g1/api-group-endpoint/id-e1.yaml", "identifier:\n  name: get Items\n  key: e1\nurl: /items\ncallType: POST\nvariables:\n  - identifier:\n      name: BearerAuth\n    type: String\n    testValue: secret\n  - identifier:\n      name: kind\n    type: String\nheaders:\n  - \"Authorization: Bearer [BearerAuth]\"\nbodyType: JSON\nbody: \"{\\\"kind\\\": \\\"<kind>\\\"}\"\nparameters:\n  - identifier:\n      name: k\n    variableIdentifier:\n      name: kind\ngroupIdentifier:\n  key: g1\njsonPathDefinitions:\n  - identifier:\n      name: results\n    jsonPath:\n      jsonPath: $.results\n");
        put("component/id-Container_c1.yaml", "name: Card\nparams:\n  k1:\n    identifier:\n      name: title\n      key: k1\n    dataType:\n      scalarType: String\n");
        put("component/id-Container_c1/component-widget-tree-outline.yaml", "node:\n  key: Container_c1\n  children:\n    - key: Text_t1\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Container_c1.yaml", "key: Container_c1\ntype: Container\nname: Card\nisDummyRoot: true\n");
        put("component/id-Container_c1/component-widget-tree-outline/node/id-Text_t1.yaml",
            "key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: WIDGET_CLASS_PARAMETER\n        baseVariable:\n          widgetClass:\n            paramIdentifier:\n              name: title\n              key: k1\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: Container_i1\n      - key: ListView_l1\n        children:\n          - key: Text_t2\n      - key: Container_q1\n        children:\n          - key: ListView_l2\n            children:\n              - key: Text_t3\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-Column_b1.yaml"), "key: Column_b1\ntype: Column\n");
        put(&format!("{dir}/id-Container_i1.yaml"), "key: Container_i1\ntype: Container\nname: French\ncomponentClassKeyRef:\n  key: Container_c1\nparameterValues:\n  parameterPasses:\n    k1:\n      paramIdentifier:\n        name: title\n        key: k1\n      inputValue:\n        translatableText:\n          translationIdentifier:\n            key: t1\n          textValue:\n            inputValue: Hello\n");
        put(&format!("{dir}/id-Container_i1/trigger_actions/id-ON_TAP.yaml"), "rootAction:\n  key: r1\n  action:\n    key: a1\ntrigger:\n  triggerType: ON_TAP\n");
        put(&format!("{dir}/id-Container_i1/trigger_actions/id-ON_TAP/action/id-a1.yaml"), "setAppLanguage:\n  language:\n    language: ko\nkey: a1\n");
        let field = |name: &str| format!("            operations:\n              - accessDataStructField:\n                  fieldIdentifier:\n                    name: {name}\n");
        put(&format!("{dir}/id-ListView_l1.yaml"), &format!("key: ListView_l1\ntype: ListView\ngeneratorVariable:\n  identifier:\n    name: boardItem\n  variable:\n    source: LOCAL_STATE\n    baseVariable:\n      localState:\n        fieldIdentifier:\n          name: boards\n          key: s1\n        stateVariableType: APP_STATE\n    operations:\n      - listWhereOperation:\n          conditionVariable:\n            source: FUNCTION_CALL\n            functionCall:\n              values:\n                - variable:\n                    source: LIST_MAP\n                    baseVariable:\n                      listMap: {{}}\n                    operations:\n                      - accessDataStructField:\n                          fieldIdentifier:\n                            name: space\n                - inputValue:\n                    serializedValue: onboarding\n              condition:\n                relation: EQUAL_TO\n      - listSortOperation:\n          sortKey:\n            source: LIST_MAP\n            baseVariable:\n              listMap: {{}}\n{}", field("index")));
        put(&format!("{dir}/id-Text_t2.yaml"), "key: Text_t2\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: GENERATOR_VARIABLE\n        nodeKeyRef:\n          key: ListView_l1\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: title\n");
        put(&format!("{dir}/id-Container_q1.yaml"), "key: Container_q1\ntype: Container\ndatabaseRequest:\n  apiCall:\n    endpointIdentifier:\n      name: get Items\n      key: e1\n    variables:\n      - variableIdentifier:\n          name: kind\n        inputValue:\n          serializedValue: clone\n");
        put(&format!("{dir}/id-ListView_l2.yaml"), "key: ListView_l2\ntype: ListView\ngeneratorVariable:\n  identifier:\n    name: clone\n  variable:\n    source: API_CALL\n    baseVariable:\n      apiCall: {}\n    operations:\n      - apiResponseField:\n          responseField: DATA_STRUCT\n    nodeKeyRef:\n      key: Container_q1\n");
        put(&format!("{dir}/id-Text_t3.yaml"), "key: Text_t3\ntype: Text\nprops:\n  text:\n    textValue:\n      variable:\n        source: GENERATOR_VARIABLE\n        nodeKeyRef:\n          key: ListView_l2\n        operations:\n          - accessDataStructField:\n              fieldIdentifier:\n                name: name\n");
        let (project, report) = project_from(&files).unwrap();
        // Languages: the list (primary first), the primary one, the translations keyed by the primary text.
        assert_eq!(crate::localization::codes(&project), vec!["en", "fr", "ko"]);
        let hello = crate::localization::sources(&project).into_iter().find(|s| s.text == "Hello").expect("the text passed to the card is translatable");
        assert_eq!(crate::localization::translation(&project, &hello, "fr"), "Bonjour");
        assert_eq!(crate::localization::translation(&project, &hello, "ko"), "안녕하세요");
        // The instance's action.
        let page = &project.pages[0];
        let card = &page.root.children[0];
        assert_eq!(card.kind, Kind::ComponentRef);
        let Some(Action::Do(call)) = card.flows.first().and_then(|f| f.actions.first()) else { panic!("{:?}", card.flows) };
        assert_eq!((call.kind.as_str(), call.get("language")), ("set_app_language", "ko"));
        // The API call, without its test value; the body's « <kind> » as « [kind] ».
        let api = &project.api_calls[0];
        assert_eq!((api.name.as_str(), api.group.as_str(), api.method.as_str(), api.url.as_str()), ("get Items", "Gateway", "POST", "/items"));
        assert_eq!(project.api_groups[0].base_url, "https://api.example.com");
        assert_eq!((api.headers[0].key.as_str(), api.headers[0].value.as_str()), ("Authorization", "Bearer [BearerAuth]"));
        assert_eq!((api.query[0].key.as_str(), api.query[0].value.as_str()), ("k", "[kind]"));
        assert_eq!(api.body, "{\"kind\": \"[kind]\"}");
        assert!(api.variables.iter().all(|v| v.test.is_empty()));
        assert_eq!((api.json_paths[0].key.as_str(), api.json_paths[0].value.as_str()), ("results", "$.results"));
        // The list filtered and sorted from app state: a code expression, its item's field on the text.
        let list = &page.root.children[1];
        let dynamic = list.inspector.dynamic.as_ref().expect("generated");
        let value = dynamic.value.as_ref().unwrap();
        assert_eq!((value.source, value.name.as_str()), (Source::CustomExpression, crate::editor::data::variable_sources::CODE));
        assert_eq!(value.args["expression"].value, "v_boards.where(e => (e.space == 'onboarding')).sortBy(e => e.index)");
        let title = &list.children[0].props.bindings["text"];
        assert_eq!((title.source, title.name.as_str(), title.page), (Source::DynamicItem, "boardItem.title", Some(list.id)));
        let mut rt = crate::render::Runtime::default();
        rt.app_state.insert("boards".into(), r#"[{"title":"B","space":"onboarding","index":2},{"title":"X","space":"home","index":0},{"title":"A","space":"onboarding","index":1}]"#.into());
        let items = crate::editor::property::inspector::list_values(dynamic, &project, &rt).unwrap();
        assert_eq!(items.iter().map(|i| i["title"].as_str().unwrap()).collect::<Vec<_>>(), ["A", "B"]);
        // The list of the call's response: the query of the Container around it.
        let query = &page.root.children[2];
        let backend = query.inspector.backend.as_ref().expect("the API query");
        assert_eq!((backend.kind, backend.source.as_str()), (crate::editor::property::inspector::QueryKind::Api, "get Items"));
        assert_eq!(backend.arguments["kind"].value, "clone");
        let clones = &query.children[0];
        let from = clones.inspector.dynamic.as_ref().and_then(|d| d.value.as_ref()).unwrap();
        assert_eq!((from.source, from.name.clone(), from.page), (Source::BackendQuery, format!("query{}", query.id), Some(query.id)));
        assert_eq!(clones.children[0].props.bindings["text"].name, "clone.name");
        assert_eq!(report.actions, 1);
        // Exported: the list from the expression, the item's field, the translated text passed to the card, the language.
        let code = crate::export::codegen::page_file(&project, page).text;
        for part in ["List<Widget>.generate(", "boardItem['title']", "AppLocalizations.of(context)!.", "setAppLanguage(context, 'ko')", ".where((e) =>"] {
            assert!(code.contains(part), "{part}\n{code}");
        }
    }

    /// A menu with values and labels (VocoStar UserRecordText's languages: « fr » shown as « French », translated): both
    /// come over, its labels translated with the project; it was empty.
    #[test]
    fn a_drop_down_keeps_its_values_and_translated_labels() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("languages.yaml", "languages:\n  - language: en\n  - language: fr\nprimaryLanguage:\n  language: en\n");
        put("languages/translation/id-t1.yaml", "translations:\n  - language:\n      language: en\n    text: French\n  - language:\n      language: fr\n    text: Français\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: DropDown_d1\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-DropDown_d1.yaml"), "key: DropDown_d1\ntype: DropDown\nprops:\n  dropDown:\n    optionsHasKeyValues: true\n    searchHintText:\n      textValue:\n        inputValue: Find...\n    optionsLabels:\n      values:\n        - translatableText:\n            textValue:\n              inputValue: English\n        - translatableText:\n            textValue:\n              inputValue: French\n    optionsValues:\n      values:\n        - serializedValue: en\n        - serializedValue: fr\n");
        let (project, _) = project_from(&files).unwrap();
        let menu = &project.pages[0].root;
        assert_eq!(menu.kind, Kind::DropDown);
        assert_eq!(menu.props.options(), &vec!["en".to_string(), "fr".into()]);
        assert_eq!((menu.props.spec["option_labels"].as_str(), menu.props.spec["option_label_list"].as_str(), menu.props.spec["search_hint"].as_str()), ("true", "English\nFrench", "Find..."));
        let code = crate::export::codegen::page_file(&project, &project.pages[0]).text;
        assert!(code.contains("options: ['en', 'fr'],") && code.contains("optionLabels: [AppLocalizations.of(context)!."), "{code}");
        let french = crate::localization::sources(&project).into_iter().find(|s| s.text == "French").unwrap();
        assert_eq!(crate::localization::translation(&project, &french, "fr"), "Français");
    }

    /// « expandedType: FLEXIBLE » is Flexible(flex: 1): the flag alone left flex 0 (VocoStar onboard01's bottom Column).
    #[test]
    fn a_flexible_widget_gets_its_flex() {
        let mut p = WidgetProps::default();
        let v: Value = serde_json::from_str(r#"{"expanded": {"expandedType": "FLEXIBLE"}}"#).unwrap();
        let files = BTreeMap::new();
        let mut reader = Reader { files: &files, components: HashMap::new(), parameters: HashMap::new(), parameter_keys: HashMap::new(), kinds: kinds(), style_colours: HashMap::new(),
            assets: HashMap::new(), fetched: HashMap::new(), page_ids: HashMap::new(), state_keys: HashMap::new(), app_state_names: Default::default(), class_state_names: Default::default(), class_state_keys: HashMap::new(), state_types: HashMap::new(), widget_keys: HashMap::new(), report: Report::default(),
            data_keys: Default::default(), queries: 0, cached: HashMap::new(), used: Default::default() };
        reader.common(&mut p, &v);
        assert_eq!((p.flex, p.flexible), (1, true));
    }

    #[test]
    fn words_and_colours_read_like_the_original() {
        assert_eq!(words("PRIMARY_TEXT"), "Primary Text");
        assert_eq!(words("ACCENT_1"), "Accent 1");
        assert_eq!(camel_words("secondaryBackground"), "Secondary Background");
        assert_eq!(camel_words("accent1"), "Accent 1");
        assert_eq!(argb("4294967295"), Some([255, 255, 255, 255]));
        let v: Value = serde_json::json!({"c": {"inputValue": {"themeColor": "SECONDARY_TEXT"}}, "d": {"inputValue": {"value": "4278190335"}}});
        assert_eq!(colour(&v, "c"), Some(ColorRef::theme("Secondary Text")));
        assert_eq!(colour(&v, "d"), Some(ColorRef::Custom([0, 0, 255, 255])));
    }

    /// A Lottie's size comes over in the Width / Height rows the export reads (∞ and % kept), not only in the common
    /// size, which a Lottie doesn't export.
    #[test]
    fn a_lottie_size_comes_over_in_its_rows() {
        let mut files = BTreeMap::new();
        let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
        put("app-details.yaml", "name: Sample\n");
        put("page/id-Scaffold_p1.yaml", "name: Home\n");
        put("page/id-Scaffold_p1/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_p1\n  body:\n    key: Column_b1\n    children:\n      - key: LottieAnimation_a1\n      - key: LottieAnimation_a2\n");
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        put(&format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n");
        put(&format!("{dir}/id-LottieAnimation_a1.yaml"), "key: LottieAnimation_a1\ntype: LottieAnimation\nprops:\n  lottieAnimation:\n    dimensions:\n      width:\n        pixelsValue:\n          inputValue: 120\n      height:\n        percentOfScreenSizeValue:\n          inputValue: 30\n");
        put(&format!("{dir}/id-LottieAnimation_a2.yaml"), "key: LottieAnimation_a2\ntype: LottieAnimation\nprops:\n  lottieAnimation:\n    dimensions:\n      width:\n        pixelsValue:\n          inputValue: Infinity\n");
        let (project, _) = project_from(&files).unwrap();
        let home = project.pages.iter().find(|p| p.name == "Home").unwrap();
        let code = crate::export::codegen::page_file(&project, home).text;
        assert!(code.contains("width: 120.0, height: MediaQuery.sizeOf(context).height * 0.30,"), "{code}");
        assert!(code.contains("width: double.infinity, height: 200.0,"), "{code}");
    }
}
