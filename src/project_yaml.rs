//! Developer Menu › "Download Project YAMLs" (round14/download-yamls.png: the original saves
//! `<project id>_yamls.zip` in Downloads and says "YAMLs downloaded!"). The archive follows the
//! original's layout (its 458 files for "My App"): folders.yaml, app-details.yaml, app-state.yaml,
//! data-structs/id-<key>.yaml, page/id-Scaffold_<key>.yaml with page/id-Scaffold_<key>/
//! page-widget-tree-outline.yaml and one node/id-<Type>_<key>.yaml per widget, the same for
//! components (whose tree is component-widget-tree-outline.yaml). Written here: names, keys, the
//! tree, data types, a Text's text and theme style, theme.yaml (typography),
//! theme/color-scheme.yaml, nav-bar.yaml and app-bar.yaml; the other widget properties, actions and
//! settings files of the original aren't mapped.

use crate::model::{Component, Node, Project, VarType, Variable};
use std::fmt::Write as _;

/// An 8-character key like the original's ("cix4ym67"), stable for an id.
pub(crate) fn key(id: u64) -> String {
    let mut v = id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5bd1_e995;
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    (0..8).map(|_| { let c = digits[(v % 36) as usize] as char; v /= 36; c }).collect()
}

pub(crate) fn name_key(name: &str) -> String {
    key(name.bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211)))
}

fn quote(s: &str) -> String {
    if s.is_empty() || s.chars().any(|c| ":#{}[],&*?|<>=!%@`'\"\n".contains(c)) || s.trim() != s || s.parse::<f64>().is_ok() || matches!(s, "true" | "false" | "null") {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
    } else { s.to_string() }
}

fn scalar(ty: VarType) -> &'static str {
    match ty {
        VarType::String => "String", VarType::Integer => "Integer", VarType::Double => "Double", VarType::Boolean => "Boolean",
        VarType::Color => "Color", VarType::DateTime => "DateTime", VarType::ImagePath => "ImagePath", VarType::DataType => "DataStruct",
        VarType::Enum => "Enum", VarType::ChildWidget => "Widget", VarType::CustomClass => "CustomClass", VarType::Action => "Action", VarType::LatLng => "LatLng",
        VarType::VideoPath => "VideoPath", VarType::AudioPath => "AudioPath", VarType::DocumentReference => "DocumentReference",
        VarType::Document => "Document", VarType::Json => "JSON", VarType::TimestampRange => "TimestampRange", VarType::GooglePlace => "FFPlace",
        VarType::SqliteRow => "SqliteRow", VarType::UploadedFile => "FFUploadedFile", VarType::CustomEnum => "CustomEnum", VarType::BuiltInEnum => "BuiltInEnum",
    }
}

fn data_type(out: &mut String, indent: &str, v: &Variable, project: &Project) {
    let mut inner = format!("{indent}  scalarType: {}\n", scalar(v.ty));
    if v.ty == VarType::DataType {
        if let Some(d) = project.data_types.iter().find(|d| d.name == v.data_type) {
            let _ = write!(inner, "{indent}  subType:\n{indent}    dataStructIdentifier:\n{indent}      name: {}\n{indent}      key: {}\n", quote(&d.name), name_key(&d.name));
        }
    }
    if v.is_list {
        let _ = write!(out, "{indent}dataType:\n{indent}  listType:\n");
        for line in inner.lines() { let _ = writeln!(out, "  {line}"); }
    } else {
        let _ = write!(out, "{indent}dataType:\n{inner}");
    }
}

pub(crate) fn style_name(style: &str) -> String {
    style.trim().to_uppercase().replace(' ', "_")
}

fn type_name(n: &Node) -> String {
    // A component instance is written as its component's root (a Container) pointing at it.
    if n.kind == crate::model::Kind::ComponentRef { return "Container".into(); }
    n.kind.label().replace(' ', "")
}

fn outline(out: &mut String, n: &Node, indent: usize) {
    let pad = "  ".repeat(indent);
    let _ = writeln!(out, "{pad}- key: {}_{}", type_name(n), key(n.id));
    if !n.children.is_empty() {
        let _ = writeln!(out, "{pad}  children:");
        for c in &n.children { outline(out, c, indent + 2); }
    }
}

/// A colour as the YAML writes it: a theme role or an ARGB value.
fn color_yaml(out: &mut String, indent: &str, field: &str, c: &crate::model::ColorRef) {
    match c {
        crate::model::ColorRef::Theme(name) => { let _ = write!(out, "{indent}{field}:\n{indent}  inputValue:\n{indent}    themeColor: {}\n", style_name(name)); }
        crate::model::ColorRef::Custom(v) => { let _ = write!(out, "{indent}{field}:\n{indent}  inputValue:\n{indent}    value: \"{}\"\n", argb(*v)); }
        crate::model::ColorRef::None => {}
    }
}

fn number(v: f32) -> String {
    if v.is_infinite() { "Infinity".into() } else if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") }
}

fn radius_yaml(out: &mut String, indent: &str, r: f32) {
    if r > 0.0 { let _ = write!(out, "{indent}borderRadius:\n{indent}  type: FF_BORDER_RADIUS_ALL\n{indent}  allValue:\n{indent}    inputValue: {}\n", number(r)); }
}

fn dimensions_yaml(out: &mut String, indent: &str, p: &crate::model::Props) {
    use crate::model::SizeMode;
    let side = |mode: SizeMode, v: f32| match mode { SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY), SizeMode::Auto => None };
    let (w, h) = (side(p.width_mode, p.width), side(p.height_mode, p.height));
    if w.is_none() && h.is_none() { return; }
    let _ = writeln!(out, "{indent}dimensions:");
    for (name, v) in [("width", w), ("height", h)] {
        if let Some(v) = v { let _ = write!(out, "{indent}  {name}:\n{indent}    pixelsValue:\n{indent}      inputValue: {}\n", number(v)); }
    }
}

fn padding_yaml(out: &mut String, p: &[f32; 4]) {
    if p.iter().all(|v| *v == p[0]) {
        if p[0] > 0.0 { let _ = write!(out, "  padding:\n    type: FF_PADDING_ALL\n    allValue:\n      inputValue: {}\n", number(p[0])); }
        return;
    }
    // Uneven: FF_PADDING_ONLY with each side (start, top, end, bottom).
    out.push_str("  padding:\n    type: FF_PADDING_ONLY\n");
    for (name, v) in ["leftValue", "topValue", "rightValue", "bottomValue"].iter().zip(p) {
        if *v != 0.0 { let _ = write!(out, "    {name}:\n      inputValue: {}\n", number(*v)); }
    }
}

/// `expanded:` for a widget that fills its Row or Column.
fn expanded_yaml(out: &mut String, p: &crate::model::Props) {
    if p.flex > 0 { let _ = write!(out, "  expanded:\n    expandedType: {}\n", if p.flexible { "FLEXIBLE" } else { "EXPANDED" }); }
}

fn axis_names(p: &crate::model::Props) -> (&'static str, &'static str) {
    use crate::model::{CrossAxis, MainAxis};
    let main = match p.main_axis { MainAxis::Start => "main_axis_start", MainAxis::Center => "main_axis_center", MainAxis::End => "main_axis_end",
        MainAxis::SpaceBetween => "main_axis_space_between", MainAxis::SpaceAround => "main_axis_space_around", MainAxis::SpaceEvenly => "main_axis_space_evenly" };
    let cross = match p.cross_axis { CrossAxis::Start => "cross_axis_start", CrossAxis::Center => "cross_axis_center", CrossAxis::End => "cross_axis_end", CrossAxis::Stretch => "cross_axis_stretch" };
    (main, cross)
}

/// The original's `props:` block for the widgets it's mapped for.
fn props_yaml(n: &Node) -> String {
    use crate::model::Kind;
    let p = &n.props;
    let mut out = String::new();
    match n.kind {
        Kind::Text => {
            let _ = write!(out, "props:\n  text:\n    themeStyle: {}\n    textValue:\n      inputValue: {}\n", style_name(&p.style), quote(&p.text));
            // The Text's own colour, size and weight over its theme style.
            color_yaml(&mut out, "    ", "colorValue", &p.color);
            if p.font_size > 0.0 { let _ = write!(out, "    fontSizeValue:\n      inputValue: {}\n", number(p.font_size)); }
            if p.bold { out.push_str("    fontWeightValue:\n      inputValue: w600\n"); }
        }
        Kind::Container => {
            out.push_str("props:\n  container:\n");
            let mut decoration = String::new();
            radius_yaml(&mut decoration, "      ", p.radius);
            color_yaml(&mut decoration, "      ", "colorValue", &p.fill);
            if p.border_width > 0.0 && p.border_color != crate::model::ColorRef::None {
                decoration.push_str("      border:\n");
                color_yaml(&mut decoration, "        ", "colorValue", &p.border_color);
                let _ = write!(decoration, "        widthValue:\n          inputValue: {}\n", number(p.border_width));
            }
            if !decoration.is_empty() { out.push_str("    boxDecoration:\n"); out.push_str(&decoration); }
            dimensions_yaml(&mut out, "    ", p);
            let _ = writeln!(out, "    clipContent: {}", p.container.clip);
            padding_yaml(&mut out, &p.padding);
        }
        Kind::Button => {
            let _ = write!(out, "props:\n  button:\n    text:\n      textValue:\n        inputValue: {}\n", quote(&p.text));
            color_yaml(&mut out, "      ", "colorValue", &p.color);
            radius_yaml(&mut out, "    ", p.radius);
            dimensions_yaml(&mut out, "    ", p);
            color_yaml(&mut out, "    ", "fillColorValue", &p.fill);
            if !p.icon.is_empty() {
                let _ = write!(out, "    iconValue:\n      inputValue:\n        sizeValue:\n          inputValue: {}\n        iconDataValue:\n          inputValue:\n            family: MaterialIcons\n            name: {}\n", number(p.icon_size), p.icon);
            }
        }
        Kind::Image => {
            let fit = format!("FF_BOX_FIT_{}", format!("{:?}", p.image_fit).chars().fold(String::new(), |mut s, c| { if c.is_uppercase() && !s.is_empty() { s.push('_'); } s.extend(c.to_uppercase()); s }));
            let source = if p.image_path.starts_with("http") { "FF_IMAGE_TYPE_NETWORK" } else { "FF_IMAGE_TYPE_ASSET" };
            let _ = write!(out, "props:\n  image:\n    type: {source}\n    fit: {fit}\n");
            dimensions_yaml(&mut out, "    ", p);
            radius_yaml(&mut out, "    ", p.radius);
            if !p.image_path.is_empty() { let _ = write!(out, "    pathValue:\n      inputValue: {}\n", quote(&p.image_path)); }
        }
        Kind::Column | Kind::Row => {
            let (main, cross) = axis_names(p);
            let _ = write!(out, "props:\n  {}:\n    scrollable: {}\n", if n.kind == Kind::Row { "row" } else { "column" }, p.scroll.scrollable);
            if p.spacing > 0.0 { let _ = write!(out, "    listSpacing:\n      spacingValue:\n        inputValue: {}\n", number(p.spacing)); }
            let _ = write!(out, "    mainAxisAlignmentValue:\n      inputValue: {main}\n    crossAxisAlignmentValue:\n      inputValue: {cross}\n");
            padding_yaml(&mut out, &p.padding);
        }
        Kind::Icon => {
            let _ = write!(out, "props:\n  icon:\n    sizeValue:\n      inputValue: {}\n", number(p.icon_size));
            color_yaml(&mut out, "    ", "colorValue", &p.color);
            let _ = write!(out, "    iconDataValue:\n      inputValue:\n        family: MaterialIcons\n        name: {}\n", p.icon);
        }
        Kind::TextField => {
            let border = match p.text_field.border_type.as_str() { "Underline" => "underline", "None" => "none", _ => "outline" };
            let _ = write!(out, "props:\n  textField:\n    inputDecoration:\n      inputBorderType: {border}\n");
            if !p.label.is_empty() { let _ = write!(out, "      labelText:\n        textValue:\n          inputValue: {}\n", quote(&p.label)); }
            if !p.hint.is_empty() { let _ = write!(out, "      hintText:\n        textValue:\n          inputValue: {}\n", quote(&p.hint)); }
            let _ = write!(out, "      filledValue:\n        inputValue: {}\n", !p.text_field.not_filled);
        }
        Kind::ListView => {
            let axis = if crate::model::lays_out_horizontally(n) { "FF_AXIS_HORIZONTAL" } else { "FF_AXIS_VERTICAL" };
            let _ = write!(out, "props:\n  listView:\n    axis: {axis}\n");
            if p.spacing > 0.0 { let _ = write!(out, "    listSpacing:\n      spacingValue:\n        inputValue: {}\n", number(p.spacing)); }
            let shrink = p.height_mode == crate::model::SizeMode::Auto && p.flex == 0;
            let _ = write!(out, "    shrinkWrapValue:\n      inputValue: {shrink}\n    scrollPhysics: FF_SCROLL_PHYSICS_DEFAULT\n");
        }
        Kind::ChoiceChips => {
            out.push_str("props:\n  choiceChips:\n    options:\n");
            for option in &p.options { let _ = write!(out, "      - label:\n          textValue:\n            inputValue: {}\n", quote(option)); }
        }
        Kind::Tab => { let _ = write!(out, "props:\n  tab:\n    text:\n      textValue:\n        inputValue: {}\n", quote(&p.text)); }
        _ => {}
    }
    if !out.is_empty() || p.flex > 0 {
        if out.is_empty() { out.push_str("props:\n"); }
        expanded_yaml(&mut out, p);
    }
    out
}

fn node_file(n: &Node) -> String {
    let mut out = format!("key: {}_{}\ntype: {}\n", type_name(n), key(n.id), type_name(n));
    out.push_str(&props_yaml(n));
    let _ = writeln!(out, "name: {}", quote(&n.display_name()));
    if n.kind == crate::model::Kind::ComponentRef {
        let _ = write!(out, "componentClassKeyRef:\n  key: Container_{}\n", key(n.props.component));
    }
    out
}

/// "Primary Text" → primaryText, "Accent 1" → accent1 (color-scheme.yaml's keys).
fn camel_key(name: &str) -> String {
    let mut out = String::new();
    for (i, word) in name.split_whitespace().enumerate() {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            if i == 0 { out.extend(first.to_lowercase()); } else { out.extend(first.to_uppercase()); }
            out.push_str(&chars.as_str().to_lowercase());
        }
    }
    out
}

/// A colour as the YAML's ARGB number ("4283120111").
fn argb(c: [u8; 4]) -> String {
    (((c[3] as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32).to_string()
}

/// A setting's colour: a theme colour by role (`themeColor: PRIMARY_TEXT`) or a value.
fn color_lines(out: &mut String, indent: &str, field: &str, project: &Project, setting: &str) {
    let value = crate::settings::get(project, setting, "");
    let value = value.trim();
    if value.is_empty() { return; }
    if project.theme.colors.iter().any(|c| c.name == value) {
        let _ = write!(out, "{indent}{field}:\n{indent}  themeColor: {}\n", style_name(value));
    } else if let Some(hex) = value.strip_prefix('#') {
        let digits = u32::from_str_radix(hex, 16).ok();
        let rgba = match (hex.len(), digits) {
            (6, Some(v)) => Some([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]),
            (8, Some(v)) => Some([(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]),
            _ => None,
        };
        if let Some(c) = rgba { let _ = write!(out, "{indent}{field}:\n{indent}  value: \"{}\"\n", argb(c)); }
    }
}

fn theme_files(files: &mut Vec<(String, String)>, project: &Project) {
    let theme = &project.theme;
    let mut scheme = String::new();
    for c in &theme.colors {
        let _ = write!(scheme, "{}:\n  value: \"{}\"\n  darkModeColor:\n    value: \"{}\"\n", camel_key(&c.name), argb(c.light), argb(c.dark));
    }
    let _ = write!(scheme, "darkModeEnabled: {}\ndisplayDarkMode: false\n", theme.dark_mode_supported);
    files.push(("theme/color-scheme.yaml".into(), scheme));
    let mut typography = format!("defaultTypography:\n  primaryFontFamily: {}\n  secondaryFontFamily: {}\n", quote(&theme.heading_font), quote(&theme.body_font));
    for s in &theme.styles {
        let family = if s.heading_font { &theme.heading_font } else { &theme.body_font };
        let _ = write!(typography, "  {}:\n    fontFamily: {}\n    fontSizeValue:\n      inputValue: {}\n", camel_key(&s.name), quote(family), s.size);
        if s.bold { typography.push_str("    fontWeightValue:\n      inputValue: w600\n"); }
    }
    files.push(("theme.yaml".into(), typography));
    let mut nav = String::new();
    color_lines(&mut nav, "", "backgroundColor", project, "navbar.background");
    color_lines(&mut nav, "", "selectedIconColor", project, "navbar.selected");
    color_lines(&mut nav, "", "unselectedIconColor", project, "navbar.unselected");
    files.push(("nav-bar.yaml".into(), nav));
    let mut bar = String::new();
    color_lines(&mut bar, "", "backgroundColor", project, "appbar.background");
    if let Ok(elevation) = crate::settings::get(project, "appbar.elevation", "").trim().parse::<f32>() { let _ = writeln!(bar, "elevation: {elevation}"); }
    let style = crate::settings::get(project, "appbar.text_style", "");
    let size = crate::settings::get(project, "appbar.title_size", "");
    if !style.trim().is_empty() || !size.trim().is_empty() {
        bar.push_str("textStyle:\n");
        if !style.trim().is_empty() { let _ = writeln!(bar, "  themeStyle: {}", style_name(&style)); }
        if let Ok(size) = size.trim().parse::<f32>() { let _ = write!(bar, "  fontSizeValue:\n    inputValue: {size}\n"); }
        color_lines(&mut bar, "  ", "colorValue", project, "appbar.title_color");
    }
    files.push(("app-bar.yaml".into(), bar));
}

fn settings_files(files: &mut Vec<(String, String)>, project: &Project) {
    use crate::settings::get;
    let on = |key: &str, default: &str| get(project, key, default) == "true";
    let codes = crate::localization::codes(project);
    let mut languages = String::from("languages:\n");
    for code in &codes { let _ = writeln!(languages, "  - language: {code}"); }
    let first = codes.first().cloned().unwrap_or_else(|| "en".into());
    // Translation editor: lang.default (Primary Language) and lang.preview (Display Language).
    let primary = get(project, "lang.default", &first);
    let display = get(project, "lang.preview", &primary);
    let _ = write!(languages, "primaryLanguage:\n  language: {primary}\ndisplayLanguage:\n  language: {display}\n");
    files.push(("languages.yaml".into(), languages));
    files.push(("material-theme.yaml".into(), "useMaterial2: true\n".into()));
    let mut web = String::from("webSettings:\n  PROD:\n");
    color_lines(&mut web, "    ", "statusBarColor", project, "web.status_bar_color");
    web.push_str("    orientation: PORTRAIT_PRIMARY\n");
    files.push(("web-publishing.yaml".into(), web));
    let env = crate::schema::env_name(&project.current_env).to_string();
    let env_key = if env == "Production" { "PROD".to_string() } else { env.to_uppercase().replace(' ', "_") };
    files.push(("environment-settings.yaml".into(), format!("currentEnvironment:\n  name: {}\n  key: {env_key}\n", quote(&env))));
    files.push(("download-code-settings.yaml".into(), format!("applyFixesToGithub: true\napplyFixesToDownload: {}\n", on("download.dart_fix", "false"))));
    files.push(("tests.yaml".into(), if project.test_groups.is_empty() { "rootGroup: {}\n".into() } else { format!("rootGroup:\n  groups: {}\n", project.test_groups.len()) }));
    files.push(("authentication.yaml".into(), format!("active: {}\nfirebase: {{}}\n", on("auth.enabled", "false"))));
    files.push(("push-notifications.yaml".into(), format!("autoPromptUsersForNotificationsPermission: {}\n", on("push.permission_on_launch", "true"))));
    files.push(("firebase-analytics.yaml".into(), format!("enabled: {}\n", on("analytics.enabled", "true"))));
    files.push(("ad-mob.yaml".into(), format!("showTestAds: {}\nenabled: {}\n", on("admob.test_ads", "true"), on("admob.enabled", "false"))));
    files.push(("revenue-cat.yaml".into(), format!("enabled: {}\nloadDataAfterAppLaunch: {}\n", on("revenuecat.enabled", "false"), on("revenuecat.load_on_launch", "true"))));
    files.push(("sqlite.yaml".into(), format!("enabled: {}\n", on("sqlite.enabled", "false"))));
}

/// "On Tap" → ON_TAP.
fn trigger_name(trigger: crate::model::Trigger) -> String {
    trigger.label().trim().to_uppercase().replace([' ', '-'], "_")
}

/// One action's file body (the original's shape for Navigate To and Show Snack Bar).
fn action_body(a: &crate::model::Action, action_key: &str) -> String {
    use crate::model::Action;
    let body = match a {
        Action::NavigateTo { page } => format!("navigate:\n  allowBack: true\n  replaceRoute: false\n  pageNodeKeyRef:\n    key: Scaffold_{}\n", key(*page)),
        Action::NavigateBack => "navigateBack: {}\n".to_string(),
        Action::ShowSnackBar { message, millis } => format!("snackBar:\n  textMessage:\n    inputValue:\n      serializedValue: {}\n  durationMillis: {millis}\n", quote(message)),
        Action::Do(c) => {
            let mut name = String::new();
            for (i, part) in c.kind.split('_').enumerate() {
                if i == 0 { name.push_str(part); } else { let mut ch = part.chars(); if let Some(f) = ch.next() { name.extend(f.to_uppercase()); name.push_str(ch.as_str()); } }
            }
            format!("{name}: {{}}\n")
        }
        other => format!("{}: {{}}\n", camel_key(other.title())),
    };
    format!("{body}key: {action_key}\n")
}

/// The trigger files of a widget: the chain of its actions and one file per action.
fn action_files(files: &mut Vec<(String, String)>, node_dir: &str, n: &Node) {
    for flow in &n.flows {
        if flow.actions.is_empty() { continue; }
        let trigger = trigger_name(flow.trigger);
        let seed = |i: usize, salt: u64| key(n.id.wrapping_mul(31).wrapping_add(i as u64 * 7919 + salt));
        let mut chain = String::new();
        for (i, a) in flow.actions.iter().enumerate() {
            let indent = "  ".repeat(i);
            let action_key = seed(i, 1);
            if i == 0 {
                let _ = write!(chain, "rootAction:\n  key: {}\n  action:\n    key: {action_key}\n", seed(i, 2));
            } else {
                let _ = write!(chain, "{indent}followUpAction:\n{indent}  key: {}\n{indent}  action:\n{indent}    key: {action_key}\n", seed(i, 2));
            }
            files.push((format!("{node_dir}/trigger_actions/id-{trigger}/action/id-{action_key}.yaml"), action_body(a, &action_key)));
        }
        let _ = write!(chain, "trigger:\n  triggerType: {trigger}\n");
        files.push((format!("{node_dir}/trigger_actions/id-{trigger}.yaml"), chain));
    }
}

fn tree_files(files: &mut Vec<(String, String)>, base: &str, scaffold: &str, root: &Node) {
    let mut tree = format!("node:\n  key: {scaffold}\n  body:\n    key: {}_{}\n", type_name(root), key(root.id));
    if !root.children.is_empty() {
        tree.push_str("    children:\n");
        for c in &root.children { outline(&mut tree, c, 3); }
    }
    let outline_name = if base.starts_with("component/") { "component-widget-tree-outline" } else { "page-widget-tree-outline" };
    files.push((format!("{base}/{outline_name}.yaml"), tree));
    files.push((format!("{base}/{outline_name}/node/id-{scaffold}.yaml"), format!("key: {scaffold}\ntype: {}\n", scaffold.split('_').next().unwrap_or("Scaffold"))));
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        files.push((format!("{base}/{outline_name}/node/id-{}_{}.yaml", type_name(n), key(n.id)), node_file(n)));
        action_files(files, &format!("{base}/{outline_name}/node/id-{}_{}", type_name(n), key(n.id)), n);
        stack.extend(n.children.iter());
    }
}

/// Every file of the archive, path and text.
pub fn files(project: &Project) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let folder = name_key("pages");
    let mut folders = format!("rootFolders:\n  - key: {folder}\n    name: pages\nwidgetClassKeyToFolderKey:\n");
    for page in &project.pages { let _ = writeln!(folders, "  Scaffold_{}: {folder}", key(page.id)); }
    files.push(("folders.yaml".into(), folders));
    let initial = key(project.initial_page);
    files.push(("app-details.yaml".into(), format!("name: {}\nroutingSettings:\n  enableRouting: true\n  pagesAreSubroutesOfRoot: false\ninitialPageKeyRef:\n  key: Scaffold_{initial}\n", quote(&project.name))));
    let mut state = String::from("fields:\n");
    for v in &project.app_state {
        let _ = write!(state, "  - parameter:\n      identifier:\n        name: {}\n        key: {}\n", quote(&v.name), name_key(&v.name));
        data_type(&mut state, "      ", v, project);
        let _ = writeln!(state, "    persisted: {}", v.persisted);
    }
    files.push(("app-state.yaml".into(), state));
    theme_files(&mut files, project);
    settings_files(&mut files, project);
    for d in &project.data_types {
        let mut text = format!("identifier:\n  name: {}\n  key: {}\nfields:\n", quote(&d.name), name_key(&d.name));
        for f in &d.fields {
            let _ = write!(text, "  - identifier:\n      name: {}\n      key: {}\n", quote(&f.name), name_key(&format!("{}.{}", d.name, f.name)));
            data_type(&mut text, "    ", f, project);
        }
        files.push((format!("data-structs/id-{}.yaml", name_key(&d.name)), text));
    }
    for page in &project.pages {
        let scaffold = format!("Scaffold_{}", key(page.id));
        files.push((format!("page/id-{scaffold}.yaml"), format!("name: {}\nnode:\n  key: {scaffold}\n", quote(&page.name))));
        tree_files(&mut files, &format!("page/id-{scaffold}"), &scaffold, &page.root);
    }
    for component in &project.components {
        let Component { name, root, id } = component;
        let container = format!("Container_{}", key(*id));
        files.push((format!("component/id-{container}.yaml"), format!("name: {}\nnode:\n  key: {container}\n", quote(name))));
        tree_files(&mut files, &format!("component/id-{container}"), &container, root);
    }
    files
}

/// The archive's file name: `<project id>_yamls.zip` (the project's package name stands for its id).
pub fn archive_name(project: &Project) -> String {
    format!("{}_yamls.zip", project.package_name.replace('_', "-"))
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for b in data {
        crc ^= *b as u32;
        for _ in 0..8 { crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 }; }
    }
    !crc
}

/// A ZIP archive of the files, stored without compression.
pub fn zip(files: &[(String, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (path, text) in files {
        let (name, data) = (path.as_bytes(), text.as_bytes());
        let crc = crc32(data);
        let offset = out.len() as u32;
        let header = |sig: u32, central: bool| {
            let mut h = Vec::new();
            h.extend_from_slice(&sig.to_le_bytes());
            if central { h.extend_from_slice(&20u16.to_le_bytes()); }
            h.extend_from_slice(&20u16.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            h.extend_from_slice(&0x21u16.to_le_bytes());
            h.extend_from_slice(&crc.to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            if central {
                h.extend_from_slice(&0u16.to_le_bytes());
                h.extend_from_slice(&0u16.to_le_bytes());
                h.extend_from_slice(&0u16.to_le_bytes());
                h.extend_from_slice(&0u32.to_le_bytes());
                h.extend_from_slice(&offset.to_le_bytes());
            }
            h.extend_from_slice(name);
            h
        };
        out.extend(header(0x0403_4b50, false));
        out.extend_from_slice(data);
        central.extend(header(0x0201_4b50, true));
    }
    let start = out.len() as u32;
    let size = central.len() as u32;
    out.extend(central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_archive_follows_the_original_layout() {
        let project = crate::model::project_from_template("Travel App", "My App");
        let files = files(&project);
        let names: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        for expected in ["folders.yaml", "app-details.yaml", "app-state.yaml"] { assert!(names.contains(&expected), "{expected}"); }
        let page = &project.pages[0];
        let scaffold = format!("page/id-Scaffold_{}", key(page.id));
        assert!(names.contains(&format!("{scaffold}.yaml").as_str()));
        assert!(names.contains(&format!("{scaffold}/page-widget-tree-outline.yaml").as_str()));
        assert!(names.iter().any(|n| n.starts_with(&format!("{scaffold}/page-widget-tree-outline/node/id-"))));
        let details = &files.iter().find(|(p, _)| p == "app-details.yaml").unwrap().1;
        assert!(details.starts_with("name: My App\n"));
        // Theme files as the original's: ARGB numbers with dark mode colours, typography families.
        let scheme = &files.iter().find(|(p, _)| p == "theme/color-scheme.yaml").unwrap().1;
        assert!(scheme.starts_with("primary:\n  value: \"4283120111\"\n  darkModeColor:\n    value: \"4283120111\"\n"), "{scheme}");
        assert!(scheme.contains("primaryText:\n  value: \"4279506971\"\n  darkModeColor:\n    value: \"4294967295\"\n"));
        assert_eq!(camel_key("Accent 1"), "accent1");
        let theme = &files.iter().find(|(p, _)| p == "theme.yaml").unwrap().1;
        assert!(theme.starts_with("defaultTypography:\n  primaryFontFamily: "));
        assert!(names.contains(&"nav-bar.yaml") && names.contains(&"app-bar.yaml"));
        for expected in ["languages.yaml", "material-theme.yaml", "web-publishing.yaml", "environment-settings.yaml", "tests.yaml", "sqlite.yaml"] { assert!(names.contains(&expected), "{expected}"); }
        let languages = &files.iter().find(|(p, _)| p == "languages.yaml").unwrap().1;
        assert!(languages.starts_with("languages:\n  - language: ") && languages.contains("primaryLanguage:\n  language: "));
        // Widget properties in the original's shape.
        let mut boxed = crate::model::Node::new(crate::model::Kind::Container);
        boxed.props.radius = 12.0;
        boxed.props.fill = crate::model::ColorRef::theme("Secondary Background");
        let text = node_file(&boxed);
        assert!(text.contains("  container:\n    boxDecoration:\n      borderRadius:\n        type: FF_BORDER_RADIUS_ALL\n        allValue:\n          inputValue: 12\n      colorValue:\n        inputValue:\n          themeColor: SECONDARY_BACKGROUND\n"), "{text}");
        let mut row = crate::model::Node::new(crate::model::Kind::Row);
        row.props.main_axis = crate::model::MainAxis::SpaceAround;
        assert!(node_file(&row).contains("mainAxisAlignmentValue:\n      inputValue: main_axis_space_around\n"));
        let mut field = crate::model::Node::new(crate::model::Kind::TextField);
        field.props.label = "Nom complet".into();
        field.props.flex = 1;
        field.props.padding = [12.0, 8.0, 12.0, 8.0];
        let text = node_file(&field);
        assert!(text.contains("  textField:\n    inputDecoration:\n      inputBorderType: outline\n      labelText:\n        textValue:\n          inputValue: Nom complet\n"), "{text}");
        assert!(text.contains("  expanded:\n    expandedType: EXPANDED\n"), "{text}");
        // Actions: the chain file and one file per action, in the archive's shape.
        let mut button = crate::model::Node::new(crate::model::Kind::Button);
        button.flows.push(crate::model::ActionFlow { trigger: crate::model::Trigger::OnTap, actions: vec![
            crate::model::Action::NavigateTo { page: 42 },
            crate::model::Action::ShowSnackBar { message: "Rendez-vous confirmé".into(), millis: 4000 },
        ] });
        let mut action_out = Vec::new();
        action_files(&mut action_out, "node/id-Button_x", &button);
        let chain = &action_out.iter().find(|(p, _)| p.ends_with("trigger_actions/id-ON_TAP.yaml")).unwrap().1;
        assert!(chain.starts_with("rootAction:\n  key: ") && chain.contains("\n  followUpAction:\n") && chain.ends_with("trigger:\n  triggerType: ON_TAP\n"), "{chain}");
        assert!(action_out.iter().any(|(_, t)| t.starts_with(&format!("navigate:\n  allowBack: true\n  replaceRoute: false\n  pageNodeKeyRef:\n    key: Scaffold_{}\n", key(42)))));
        assert!(action_out.iter().any(|(_, t)| t.starts_with("snackBar:\n  textMessage:\n    inputValue:\n      serializedValue: Rendez-vous confirmé\n  durationMillis: 4000\n")));
        let mut chips = crate::model::Node::new(crate::model::Kind::ChoiceChips);
        chips.props.options = vec!["Coupe".into()];
        chips.props.padding = [12.0, 8.0, 12.0, 8.0];
        let text = node_file(&chips);
        assert!(text.contains("    options:\n      - label:\n          textValue:\n            inputValue: Coupe\n"), "{text}");
        let mut with_component = project.clone();
        with_component.components.push(crate::model::Component { id: 7, name: "Card".into(), root: crate::model::Node::new(crate::model::Kind::Column) });
        let component_files = super::files(&with_component);
        assert!(component_files.iter().any(|(p, _)| p == &format!("component/id-Container_{}/component-widget-tree-outline.yaml", key(7))));
        // The archive opens: local headers, central directory and its end record.
        let bytes = zip(&files);
        assert_eq!(&bytes[..4], &[0x50, 0x4b, 0x03, 0x04]);
        assert_eq!(&bytes[bytes.len() - 22..bytes.len() - 18], &[0x50, 0x4b, 0x05, 0x06]);
        assert_eq!(key(42).len(), 8);
    }
}
