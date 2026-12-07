pub mod widgets;
pub mod props;

use crate::core::bindings::{Binding, Input, Source};
use crate::core::model::*;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub app_name: String,
    pub pages: usize,
    pub components: usize,
    pub widgets: usize,
    pub unknown: BTreeMap<String, usize>,
    pub placeholders: usize,
    pub actions: usize,
    pub actions_skipped: usize,
    pub action_values_unread: usize,
    pub action_notes: Vec<String>,
    pub action_triggers: BTreeMap<String, usize>,
    pub action_kinds: BTreeMap<String, usize>,
    pub action_skips: BTreeMap<String, usize>,
    pub code_rewrites: Vec<(String, Vec<String>)>,
    pub data: Vec<String>,
    pub unplaced: BTreeMap<String, usize>,
    pub widget_keys: BTreeMap<String, u64>,
    pub page_keys: BTreeMap<String, u64>,
}

impl Report {
    pub fn code_summary(&self) -> String {
        if self.code_rewrites.is_empty() { return String::new(); }
        format!("; custom code said with the standard names in {} file{}", self.code_rewrites.len(), if self.code_rewrites.len() == 1 { "" } else { "s" })
    }
}

pub fn read_archive(path: &Path) -> Result<BTreeMap<String, String>, String> {
    if path.is_dir() {
        let mut out = BTreeMap::new();
        let mut stack = vec![path.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
                let p = entry.path();
                if p.is_dir() { stack.push(p); continue; }
                if let (Ok(text), Ok(rel)) = (std::fs::read_to_string(&p), p.strip_prefix(path)) {
                    out.insert(rel.to_string_lossy().replace('\\', "/"), text);
                }
            }
        }
        return Ok(out);
    }
    unzip(&std::fs::read(path).map_err(|e| e.to_string())?)
}

pub fn u16_at(b: &[u8], at: usize) -> Option<usize> { b.get(at..at + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize) }
pub fn u32_at(b: &[u8], at: usize) -> Option<usize> { b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize) }

pub fn unzip(b: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let not_zip = || "This file isn't a ZIP archive.".to_string();
    let end = (0..b.len().saturating_sub(21)).rev().find(|&i| b[i..i + 4] == [0x50, 0x4b, 0x05, 0x06]).ok_or_else(not_zip)?;
    let count = u16_at(b, end + 10).ok_or_else(not_zip)?;
    let mut at = u32_at(b, end + 16).ok_or_else(not_zip)?;
    let mut out = BTreeMap::new();
    for _ in 0..count {
        if b.get(at..at + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) { return Err(not_zip()); }
        let method = u16_at(b, at + 10).ok_or_else(not_zip)?;
        let size = u32_at(b, at + 20).ok_or_else(not_zip)?;
        let (name_len, extra_len, comment_len) = (u16_at(b, at + 28).ok_or_else(not_zip)?, u16_at(b, at + 30).ok_or_else(not_zip)?, u16_at(b, at + 32).ok_or_else(not_zip)?);
        let local = u32_at(b, at + 42).ok_or_else(not_zip)?;
        let name = String::from_utf8_lossy(b.get(at + 46..at + 46 + name_len).ok_or_else(not_zip)?).to_string();
        at += 46 + name_len + extra_len + comment_len;
        if name.ends_with('/') { continue; }
        let start = local + 30 + u16_at(b, local + 26).ok_or_else(not_zip)? + u16_at(b, local + 28).ok_or_else(not_zip)?;
        let data = b.get(start..start + size).ok_or_else(not_zip)?;
        let bytes = match method {
            0 => data.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(data, 256 << 20).map_err(|_| format!("Couldn't unpack {name}."))?,
            m => return Err(format!("{name} is packed in a way this app can't read (method {m}).")),
        };
        out.insert(name, String::from_utf8_lossy(&bytes).to_string());
    }
    Ok(out)
}

pub fn yaml(files: &BTreeMap<String, String>, path: &str) -> Option<Value> {
    files.get(path).and_then(|t| crate::editor::data::yaml_edit::to_json(t).ok())
}

pub fn at<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, k| match (v, k.parse::<usize>()) { (Value::Array(a), Ok(i)) => a.get(i), _ => v.get(k) })
}

pub fn text_of(v: &Value, path: &str) -> Option<String> {
    at(v, path).and_then(|v| match v { Value::String(s) => Some(s.clone()), Value::Number(n) => Some(n.to_string()), Value::Bool(b) => Some(b.to_string()), _ => None })
}

pub fn num(v: &Value, path: &str) -> Option<f32> {
    at(v, path).and_then(|v| match v {
        Value::Number(n) => n.as_f64().map(|f| f as f32),
        Value::String(s) if s.eq_ignore_ascii_case("infinity") || s == ".inf" => Some(f32::INFINITY),
        Value::String(s) => s.parse().ok(),
        _ => None,
    })
}

pub fn flag(v: &Value, path: &str) -> Option<bool> { at(v, path).and_then(Value::as_bool) }

pub fn theme_style(constant: &str) -> String {
    if constant == "CUSTOM" { "Body Medium".into() } else { words(constant) }
}

pub fn words(constant: &str) -> String {
    constant.split('_').filter(|w| !w.is_empty()).map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
}

pub fn camel_words(key: &str) -> String {
    let mut out = String::new();
    for (i, c) in key.chars().enumerate() {
        if i == 0 { out.extend(c.to_uppercase()); continue; }
        if c.is_uppercase() || (c.is_ascii_digit() && !out.ends_with(|d: char| d.is_ascii_digit())) { out.push(' '); }
        out.push(c);
    }
    out
}

pub fn palette_name(name: &str) -> String {
    if name.contains(' ') { name.trim().to_string() } else { camel_words(name.trim()) }
}

pub fn argb(value: &str) -> Option<[u8; 4]> {
    let v: u64 = value.trim().parse().ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8, (v >> 24) as u8])
}

thread_local! {
    static PALETTE_SEEN: std::cell::RefCell<HashMap<String, Option<[u8; 4]>>> = std::cell::RefCell::new(HashMap::new());
}

pub fn palette_leftovers(project: &mut Project) {
    let seen: Vec<(String, Option<[u8; 4]>)> = PALETTE_SEEN.with(|m| m.borrow_mut().drain().collect());
    for (name, c) in seen {
        if !project.theme.colors.iter().any(|t| t.name.eq_ignore_ascii_case(&name) || crate::export::codegen::camel(&t.name) == crate::export::codegen::camel(&name)) {
            let c = c.unwrap_or(match crate::export::codegen::camel(&name).as_str() {
                "lineColor" => [0xE0, 0xE3, 0xE7, 0xFF], "primaryBtnText" | "white" => [0xFF, 0xFF, 0xFF, 0xFF],
                "white70" => [0xFF, 0xFF, 0xFF, 0xB3], "black" => [0, 0, 0, 0xFF], "grey" | "gray" => [0x9E, 0x9E, 0x9E, 0xFF],
                _ => [0x9E, 0x9E, 0x9E, 0xFF],
            });
            project.theme.colors.push(ThemeColor { name, light: c, dark: c });
        }
    }
}

pub fn colour(v: &Value, path: &str) -> Option<ColorRef> {
    let value = at(v, path)?;
    let input = match value.get("inputValue") {
        Some(input) => input,
        None => at(value, "variable.functionCall.conditionalValue.elseValue.inputValue")?,
    };
    let input = input.get("color").unwrap_or(input);
    if let Some(name) = text_of(input, "themeColor") { return Some(ColorRef::theme(&words(&name))); }
    if let Some(name) = text_of(input, "paletteColorName") {
        let name = palette_name(&name);
        let c = text_of(input, "value").and_then(|s| argb(&s));
        PALETTE_SEEN.with(|m| { let mut m = m.borrow_mut(); let e = m.entry(name.clone()).or_insert(c); if e.is_none() { *e = c; } });
        return Some(ColorRef::theme(&name));
    }
    text_of(input, "value").and_then(|s| argb(&s)).map(ColorRef::Custom)
}

pub fn radius(v: &Value, path: &str) -> Option<f32> {
    let r = at(v, path)?;
    if text_of(r, "type").as_deref() == Some("FF_BORDER_RADIUS_ONLY") {
        if let Some(c) = num(r, "topLeftValue.inputValue") { return Some(c); }
    }
    num(r, "allValue.inputValue").or_else(|| num(r, "topLeftValue.inputValue")).or_else(|| num(r, "inputValue"))
}

pub fn padding_of(v: &Value) -> Option<[f32; 4]> {
    if let Some(all) = num(v, "allValue.inputValue") { if text_of(v, "type").as_deref() != Some("FF_PADDING_ONLY") { return Some([all; 4]); } }
    let side = |k: &str| num(v, &format!("{k}Value.inputValue"));
    let sides = [side("left"), side("top"), side("right"), side("bottom")];
    sides.iter().any(Option::is_some).then(|| sides.map(|s| s.unwrap_or(0.0)))
}

pub fn dimensions(p: &mut WidgetProps, v: &Value, path: &str) {
    p.width_mode = SizeMode::Auto;
    p.height_mode = SizeMode::Auto;
    p.spec.remove("width_unit");
    p.spec.remove("height_unit");
    let Some(d) = at(v, path) else { return };
    for (axis, wide) in [("width", true), ("height", false)] {
        let (mode, size) = if let Some(px) = num(d, &format!("{axis}.pixelsValue.inputValue")) {
            if px.is_infinite() { (SizeMode::Fill, 0.0) } else { (SizeMode::Fixed, px) }
        } else if let Some(pct) = num(d, &format!("{axis}.percentOfScreenSizeValue.inputValue")) {
            p.spec.insert(format!("{axis}_unit"), "%".into());
            (SizeMode::Fixed, pct)
        } else if let Some(value) = at(d, &format!("{axis}.pixelsValue")).filter(|v| v.get("variable").is_some()) {
            if text_of(value, "variable.source").as_deref() == Some("CONSTANTS") && text_of(value, "variable.baseVariable.constants.value").as_deref() == Some("NULL") {
                p.spec.insert(format!("{axis}_null"), "1".into());
            } else {
                p.spec.insert(crate::import::flutterflow::action::raw_bind_key(axis, VarType::Double), value.to_string());
                let shown = num(value, "mostRecentInputValue").or_else(|| text_of(value, "variable.uiBuilderValue.serializedValue").and_then(|v| v.trim().parse::<f32>().ok()))
                    .or_else(|| text_of(value, "variable.defaultValue.serializedValue").and_then(|v| v.trim().parse::<f32>().ok())).filter(|x| x.is_finite() && *x > 0.0);
                if let Some(x) = shown { if wide { p.width = x; } else { p.height = x; } }
            }
            continue;
        } else { continue };
        if wide { p.width_mode = mode; if mode == SizeMode::Fixed { p.width = size; } } else { p.height_mode = mode; if mode == SizeMode::Fixed { p.height = size; } }
    }
}

pub fn icon_name(v: &Value, path: &str) -> Option<String> { at(v, &format!("{path}.iconDataValue.inputValue")).and_then(icon_value) }

pub fn icon_value(icon: &Value) -> Option<String> {
    let family = text_of(icon, "family").unwrap_or_default();
    let package = text_of(icon, "package").unwrap_or_default();
    if family == "FontAwesomeBrands" {
        let code = num(icon, "codePoint")? as u32;
        let name = text_of(icon, "packageIcon.fontAwesome").or_else(|| text_of(icon, "name")).unwrap_or_default();
        return Some(format!("fab:{name}:{code:x}"));
    }
    if let (Some(prefix), Some(code)) = (match family.as_str() { "FontAwesomeSolid" => Some("fas"), "FontAwesomeRegular" => Some("far"), _ => None }, num(icon, "codePoint")) {
        let name = text_of(icon, "packageIcon.fontAwesome").or_else(|| text_of(icon, "name")).unwrap_or_default();
        return Some(format!("{prefix}:{name}:{:x}", code as u32));
    }
    if family == "FontAwesomeThin" {
        let name = text_of(icon, "name").unwrap_or_default();
        let base = name.strip_prefix("thin").map(|b| { let mut c = b.chars(); c.next().map(|f| f.to_lowercase().chain(c).collect::<String>()).unwrap_or_default() }).unwrap_or(name);
        return Some(free_font_awesome(&base));
    }
    if let Some(fa) = text_of(icon, "packageIcon.fontAwesome") { return Some(format!("fa:{fa}")); }
    if family.starts_with("FontAwesome") || package == "font_awesome_flutter" { return text_of(icon, "name").map(|n| format!("fa:{n}")); }
    if flag(icon, "isCustom").unwrap_or(false) || (!family.is_empty() && family != "MaterialIcons") {
        let code = num(icon, "codePoint")? as u32;
        return Some(format!("custom:{family}:{code:x}:{}", text_of(icon, "name").unwrap_or_default()));
    }
    text_of(icon, "name")
}

pub fn free_font_awesome(name: &str) -> String {
    let known = |n: &str| ["", "solid"].iter().map(|p| if p.is_empty() { n.to_string() } else { format!("{p}{}", { let mut c = n.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default() }) })
        .map(|n| format!("fa:{n}")).find(|v| crate::editor::property::icon_picker::known(v));
    let mut current = name.to_string();
    loop {
        if let Some(found) = known(&current).or_else(|| current.strip_suffix('s').and_then(known)) { return found; }
        match current.rfind(|c: char| c.is_ascii_uppercase()) {
            Some(at) if at > 0 => current.truncate(at),
            _ => return "fa:circle".into(),
        }
    }
}

pub fn main_axis(s: &str) -> MainAxis {
    match s { "main_axis_center" => MainAxis::Center, "main_axis_end" => MainAxis::End, "main_axis_space_between" => MainAxis::SpaceBetween, "main_axis_space_around" => MainAxis::SpaceAround, "main_axis_space_evenly" => MainAxis::SpaceEvenly, _ => MainAxis::Start }
}

pub fn cross_axis(s: &str) -> CrossAxis {
    match s { "cross_axis_center" => CrossAxis::Center, "cross_axis_end" => CrossAxis::End, "cross_axis_stretch" => CrossAxis::Stretch, _ => CrossAxis::Start }
}

pub fn var_type(scalar: &str) -> VarType {
    match scalar { "Integer" => VarType::Integer, "Double" => VarType::Double, "Boolean" => VarType::Boolean, "Color" => VarType::Color, "DateTime" => VarType::DateTime, "ImagePath" => VarType::ImagePath, "VideoPath" => VarType::VideoPath, "AudioPath" => VarType::AudioPath, "LatLng" => VarType::LatLng, "JSON" => VarType::Json, "Action" => VarType::Action, "Widget" | "WidgetBuilder" => VarType::ChildWidget,
        "DocumentReference" => VarType::DocumentReference, "Document" => VarType::Document, "Enum" => VarType::Enum,
        "CustomClass" => VarType::CustomClass, "UploadedFile" => VarType::UploadedFile, _ => VarType::String }
}

pub fn declared_type(t: &Value) -> (VarType, String, bool) {
    let list = t.get("listType").is_some();
    let scalar = text_of(t, "scalarType").or_else(|| text_of(t, "listType.scalarType")).unwrap_or_default();
    let structure = text_of(t, "subType.dataStructIdentifier.name").or_else(|| text_of(t, "listType.subType.dataStructIdentifier.name")).unwrap_or_default();
    if scalar == "DataStruct" && !structure.is_empty() { return (VarType::DataType, structure, list); }
    if scalar == "Enum" {
        if let Some(e) = text_of(t, "subType.enumIdentifier.name").or_else(|| text_of(t, "listType.subType.enumIdentifier.name")) { return (VarType::Enum, e, list); }
    }
    if scalar == "WidgetProperty" && text_of(t, "subType.widgetPropertyType").is_some_and(|w| w.ends_with("COLOR")) { return (VarType::Color, String::new(), list); }
    if scalar == "CustomClass" {
        let class = text_of(t, "subType.customInterfaceIdentifier.name").or_else(|| text_of(t, "listType.subType.customInterfaceIdentifier.name")).unwrap_or_default();
        return (VarType::CustomClass, class, list);
    }
    (var_type(&scalar), String::new(), list)
}

pub fn api_calls(files: &BTreeMap<String, String>, project: &mut Project) {
    let mut groups: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in files.iter().filter(|(k, _)| k.starts_with("api-group/") && k.ends_with(".yaml") && k.matches('/').count() == 1) {
        let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        let key = text_of(&v, "identifier.key").unwrap_or_else(|| path.trim_start_matches("api-group/id-").trim_end_matches(".yaml").into());
        let headers = v.get("sharedSettings").and_then(|s| s.get("headers")).and_then(Value::as_array).cloned().unwrap_or_default()
            .iter().filter_map(|h| h.as_str().and_then(header)).collect();
        groups.insert(key, name.clone());
        if !project.api_groups.iter().any(|g| g.name == name) {
            project.api_groups.push(crate::editor::data::schema::ApiGroup { name, base_url: text_of(&v, "baseUrl").unwrap_or_default(), headers });
        }
    }
    for (_, text) in files.iter().filter(|(k, _)| (k.contains("/api-group-endpoint/") || k.starts_with("api-endpoint/")) && k.ends_with(".yaml")) {
        let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        if project.api_calls.iter().any(|c| c.name == name) { continue; }
        let list = |key: &str| v.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
        let variables: Vec<crate::editor::data::schema::ApiVariable> = list("variables").iter().filter_map(|x| Some(crate::editor::data::schema::ApiVariable {
            name: text_of(x, "identifier.name")?,
            ty: var_type(&text_of(x, "type").unwrap_or_default()),
            is_list: flag(x, "isList").unwrap_or(false),
            default: text_of(x, "value.inputValue.serializedValue").unwrap_or_default(),
            test: String::new(),
        })).collect();
        let mut body = text_of(&v, "body").unwrap_or_default();
        for x in &variables { body = body.replace(&format!("<{}>", x.name), &format!("[{}]", x.name)); }
        let call = crate::editor::data::schema::ApiCall {
            name,
            group: text_of(&v, "groupIdentifier.key").and_then(|k| groups.get(&k).cloned()).unwrap_or_default(),
            method: text_of(&v, "callType").unwrap_or_else(|| "GET".into()),
            url: text_of(&v, "url").unwrap_or_default(),
            headers: list("headers").iter().filter_map(|h| h.as_str().and_then(header)).collect(),
            query: list("parameters").iter().filter_map(|x| Some(crate::editor::data::schema::KeyValue {
                key: text_of(x, "identifier.name")?,
                value: format!("[{}]", text_of(x, "variableIdentifier.name")?),
            })).collect(),
            body_type: match text_of(&v, "bodyType").as_deref() { Some("JSON") => "JSON", Some("TEXT") => "Text", Some("X_WWW_FORM_URL_ENCODED") => "X-WWW-FORM-URL-ENCODED", Some("MULTIPART") => "Multipart", _ => "None" }.into(),
            body,
            variables,
            json_paths: list("jsonPathDefinitions").iter().filter_map(|x| Some(crate::editor::data::schema::KeyValue { key: text_of(x, "identifier.name")?, value: text_of(x, "jsonPath.jsonPath")? })).collect(),
            private: flag(&v, "endpointSettings.makePrivate").unwrap_or(false),
            cache: flag(&v, "endpointSettings.cacheResults").unwrap_or(false),
            decode_json: !flag(&v, "endpointSettings.doNotDecodeJson").unwrap_or(false),
            escape: flag(&v, "endpointSettings.escapeVariablesInRequestBody").unwrap_or(true),
            streaming: flag(&v, "endpointSettings.isStreamingApi").unwrap_or(false),
            response_data_type: String::new(),
        };
        project.api_calls.push(call);
    }
}

pub fn languages(files: &BTreeMap<String, String>, project: &mut Project) {
    let Some(v) = yaml(files, "languages.yaml") else { return };
    let codes: Vec<String> = v.get("languages").and_then(Value::as_array).cloned().unwrap_or_default().iter()
        .filter_map(|l| text_of(l, "language")).collect();
    if codes.is_empty() { return; }
    let primary = text_of(&v, "primaryLanguage.language").filter(|c| codes.contains(c)).unwrap_or_else(|| codes[0].clone());
    let name = |code: &str| crate::localization::languages::CATALOG.iter().find(|(c, _)| *c == code).map(|(_, n)| n.to_string()).unwrap_or_else(|| code.to_string());
    let ordered: Vec<Vec<String>> = std::iter::once(&primary).chain(codes.iter().filter(|c| **c != primary)).map(|c| vec![c.clone(), name(c)]).collect();
    crate::core::project_setting::lang::LIST.set_rows(project, &ordered);
    crate::core::project_setting::lang::DEFAULT.set(project, primary.clone());
    if let Some(display) = text_of(&v, "displayLanguage.language").filter(|c| codes.contains(c)) { crate::core::project_setting::lang::PREVIEW.set(project, display); }
    let mut rows = vec![];
    for (_, text) in files.iter().filter(|(k, _)| k.starts_with("languages/translation/") && k.ends_with(".yaml")) {
        let Ok(t) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        let all: Vec<(String, String)> = t.get("translations").and_then(Value::as_array).cloned().unwrap_or_default().iter()
            .filter_map(|x| Some((text_of(x, "language.language")?, text_of(x, "text")?))).collect();
        let Some((_, source)) = all.iter().find(|(c, _)| *c == primary).filter(|(_, s)| !s.trim().is_empty()) else { continue };
        let key = crate::localization::key(source);
        for (code, translated) in all.iter().filter(|(c, t)| *c != primary && !t.trim().is_empty()) {
            let row = vec![key.clone(), code.clone(), translated.clone()];
            if !rows.contains(&row) { rows.push(row); }
        }
    }
    if !rows.is_empty() { crate::core::project_setting::lang::TRANSLATIONS.set_rows(project, &rows); }
}

pub fn header(line: &str) -> Option<crate::editor::data::schema::KeyValue> {
    let (key, value) = line.split_once(':')?;
    Some(crate::editor::data::schema::KeyValue { key: key.trim().into(), value: value.trim().into() })
}

pub fn item_binding(var: &Value, ty: VarType) -> Option<Binding> {
    let key = text_of(var, "nodeKeyRef.key")?;
    let mut name = format!("item@{key}");
    for op in var.get("operations").and_then(Value::as_array).cloned().unwrap_or_default() {
        name = format!("{name}.{}", text_of(&op, "accessDataStructField.fieldIdentifier.name")?);
    }
    let mut b = Binding::new(Source::DynamicItem, name);
    b.ty = Some(ty);
    Some(b)
}

pub fn query_inputs(n: &mut Node) -> Vec<&mut Input> {
    let Some(q) = n.inspector.backend.as_mut() else { return vec![] };
    let mut v: Vec<&mut Input> = vec![&mut q.reference, &mut q.search];
    v.extend(q.filters.iter_mut().map(|f| &mut f.value));
    v.extend(q.arguments.values_mut());
    v
}

pub fn unbind_items(list: &mut Node) {
    let id = list.id;
    let ours = |b: &Binding| b.source == Source::DynamicItem && b.page == Some(id);
    for child in list.children.iter_mut() {
        child.walk_mut(&mut |c| {
            c.props.bindings.retain(|_, b| { let mut uses = false; each_binding(b, &mut |b| uses |= ours(b)); !uses });
            for (name, input) in c.inspector.component_arguments.iter_mut() {
                let mut uses = false;
                if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| uses |= ours(b)); }
                if uses {
                    input.variable = None;
                    if input.value.is_empty() && input.ty == VarType::String { input.value = format!("[{name}]"); }
                }
            }
        });
    }
}

pub fn each_binding(b: &mut Binding, f: &mut dyn FnMut(&mut Binding)) {
    f(b);
    for input in b.args.values_mut() {
        if let Some(inner) = input.variable.as_deref_mut() { each_binding(inner, f); }
    }
}

pub fn global_property(property: &str) -> Option<&'static str> {
    Some(match property {
        "CURRENT_TIMESTAMP" | "CURRENT_TIME" => "Current Time",
        "IS_ANDROID" => "Is Android",
        "IS_IOS" => "Is iOS",
        "IS_WEB" => "Is Web",
        "IS_DARK_MODE" | "DARK_MODE" => "Is Dark Mode",
        "IS_LIGHT_MODE" | "LIGHT_MODE" => "Is Light Mode",
        "SCREEN_WIDTH" | "FRACTION_SCREEN_WIDTH" => "Screen Width",
        "SCREEN_HEIGHT" | "FRACTION_SCREEN_HEIGHT" => "Screen Height",
        "IS_KEYBOARD_VISIBLE" => "Is On-Screen Keyboard Visible",
        "CURRENT_DEVICE_LOCATION" => "Current Device Location",
        "IS_USER_LOGGED_IN" => "Is User Logged In",
        "LINK_TO_CURRENT_PAGE" => "Link To Current Page",
        "CURRENT_ROUTE" => "Current Route Path",
        _ => return None,
    })
}

pub fn parameters(meta: &Value, text: Option<&str>) -> Vec<Variable> {
    let Some(Value::Object(params)) = meta.get("params") else { return vec![] };
    let order = text.map(|t| crate::editor::data::yaml_edit::key_order(t, "params")).unwrap_or_default();
    let mut entries: Vec<(&String, &Value)> = params.iter().collect();
    entries.sort_by_key(|(k, _)| order.iter().position(|o| o == *k).unwrap_or(usize::MAX));
    entries.into_iter().map(|(_, v)| v).filter_map(|v| {
        let name = text_of(v, "identifier.name")?;
        let (ty, structure, list) = declared_type(v.get("dataType").unwrap_or(&Value::Null));
        let mut var = Variable::new(&name, ty, &text_of(v, "defaultValue.serializedValue").unwrap_or_default());
        var.is_list = list;
        var.data_type = structure;
        var.required = flag(v, "dataType.nonNullable").unwrap_or(false);
        if ty == VarType::Action {
            let nested = v.pointer("/dataType/nestedParams").or_else(|| v.pointer("/actionParamsValue/inputValue")).and_then(Value::as_array).cloned().unwrap_or_default();
            var.action_args = nested.iter().filter_map(|n| {
                let (ty, structure, list) = declared_type(n.get("dataType").unwrap_or(&Value::Null));
                let mut arg = Variable::new(&text_of(n, "identifier.name")?, ty, "");
                arg.is_list = list;
                arg.data_type = structure;
                arg.required = flag(n, "dataType.nonNullable").unwrap_or(false);
                Some(arg)
            }).collect();
        }
        Some(var)
    }).collect()
}

pub fn state_fields(meta: &Value) -> Vec<Variable> {
    let Some(Value::Array(fields)) = at(meta, "classModel.stateFields") else { return vec![] };
    fields.iter().filter_map(|f| {
        let name = text_of(f, "parameter.identifier.name")?;
        let (ty, structure, list) = declared_type(at(f, "parameter.dataType").unwrap_or(&Value::Null));
        let mut var = Variable::new(&name, ty, &text_of(f, "parameter.defaultValue.serializedValue").unwrap_or_default());
        var.data_type = structure;
        var.is_list = list;
        Some(var)
    }).collect()
}

pub struct Reader<'a> {
    pub files: &'a BTreeMap<String, String>,
    pub components: HashMap<String, u64>,
    pub parameters: HashMap<u64, Vec<Variable>>,
    pub parameter_keys: HashMap<u64, HashMap<String, (String, VarType)>>,
    pub kinds: HashMap<&'static str, Kind>,
    pub style_colours: HashMap<String, ColorRef>,
    pub assets: HashMap<String, String>,
    pub page_ids: HashMap<String, u64>,
    pub state_keys: HashMap<String, String>,
    pub app_state_names: std::collections::HashSet<String>,
    pub class_state_names: std::collections::HashSet<String>,
    pub class_state_keys: HashMap<(String, String), String>,
    pub state_types: HashMap<String, VarType>,
    pub widget_keys: HashMap<String, u64>,
    pub report: Report,
    pub fetched: HashMap<String, String>,
    pub data_keys: crate::import::flutterflow::data::Keys,
    pub queries: usize,
    pub cached: HashMap<String, String>,
    pub used: std::cell::RefCell<Vec<String>>,
}

pub fn asset_index(archive: Option<&Path>) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let Some(base) = archive.and_then(Path::parent) else { return found };
    let mut stack = vec![(base.to_path_buf(), 0)];
    let mut seen = 0;
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            seen += 1;
            if seen > 40_000 { return found; }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "build" | "Pods" | ".dart_tool" | "ios" | "android" | "macos" | "windows" | "linux") { continue; }
            if path.is_dir() { if depth < 4 { stack.push((path, depth + 1)); } continue; }
            let lower = name.to_lowercase();
            if [".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".json", ".riv", ".ttf", ".otf"].iter().any(|e| lower.ends_with(e)) {
                found.entry(name).or_insert_with(|| path.to_string_lossy().to_string());
            }
        }
    }
    found
}

pub const FF_ASSET_BUCKET: &str = "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/";

pub fn referenced_assets(files: &BTreeMap<String, String>) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for text in files.values() {
        let mut rest = text.as_str();
        while let Some(i) = rest.find("projects/") {
            let tail = &rest[i..];
            let end = tail.find(|c: char| c == '"' || c == '\'' || c == '\n' || c == '\r' || c == '\\').unwrap_or(tail.len());
            let path = tail[..end].trim_end();
            let parts: Vec<&str> = path.split('/').collect();
            if parts.len() >= 5 && parts[2] == "assets" && !parts[4].is_empty() && !path.contains("..") { out.insert(path.to_string()); }
            rest = &tail[end.max(1)..];
        }
    }
    out
}

pub fn fetch_assets(paths: &std::collections::BTreeSet<String>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if cfg!(any(test, feature = "test-support")) || std::env::var_os("FULLAPP_NO_ASSET_DOWNLOAD").is_some() { return out; }
    let Some(home) = std::env::var_os("HOME") else { return out };
    let root = Path::new(&home).join("Library/Caches/fullapp/flutterflow-assets");
    for path in paths {
        let file = root.join(path);
        if !file.metadata().is_ok_and(|m| m.len() > 0) {
            let Some(dir) = file.parent() else { continue };
            if std::fs::create_dir_all(dir).is_err() { continue; }
            let url = format!("{FF_ASSET_BUCKET}{}", path.split('/').map(|p| p.replace(' ', "%20")).collect::<Vec<_>>().join("/"));
            let Ok(response) = fullapp_platform::http::get_https_asset(&url, std::time::Duration::from_secs(60)) else { continue };
            let Ok(response) = response.error_for_status() else { continue };
            if fullapp_platform::http::write_limited(response, &file, 256 * 1024 * 1024).is_err() {
                continue;
            }
        }
        out.insert(path.clone(), file.to_string_lossy().to_string());
    }
    out
}

pub fn asset_reference(path: &str) -> String {
    if path.starts_with("data:") { return path.to_string(); }
    let path = path.trim().trim_end_matches('\\').trim();
    match path.strip_prefix(FF_ASSET_BUCKET).or_else(|| (path.starts_with("projects/") || path.starts_with("teams/")).then_some(path)) {
        Some(rest) => {
            let b = rest.as_bytes();
            let mut out = Vec::with_capacity(b.len());
            let mut i = 0;
            while i < b.len() {
                let hex = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
                if let (b'%', Some(Some(hi)), Some(Some(lo))) = (b[i], b.get(i + 1).map(|c| hex(*c)), b.get(i + 2).map(|c| hex(*c))) {
                    out.push(hi << 4 | lo);
                    i += 3;
                    continue;
                }
                out.push(b[i]);
                i += 1;
            }
            String::from_utf8_lossy(&out).to_string()
        }
        None => path.to_string(),
    }
}

pub fn cached_assets(assets: Option<&Path>) -> HashMap<String, String> {
    let dir = assets.map(Path::to_path_buf).or_else(|| std::env::var_os("FULLAPP_TEMPLATE_ASSETS").map(std::path::PathBuf::from));
    let Some(dir) = dir else { return HashMap::new() };
    let Some(index) = std::fs::read_to_string(dir.join("index.json")).ok().and_then(|t| serde_json::from_str::<HashMap<String, String>>(&t).ok()) else { return HashMap::new() };
    index.into_iter().filter(|(_, file)| !file.contains("..")).map(|(r, file)| (r, dir.join(file)))
        .filter(|(_, file)| file.is_file()).map(|(r, file)| (r, file.to_string_lossy().to_string())).collect()
}

impl Reader<'_> {
    pub fn state_kind(&self, var: &Value) -> Option<String> {
        text_of(var, "baseVariable.localState.stateVariableType").or_else(|| self.local_name(var).filter(|n| self.app_state_names.contains(n)).map(|_| "APP_STATE".to_string()))
    }

    pub fn local_name(&self, var: &Value) -> Option<String> {
        let field_key = text_of(var, "baseVariable.localState.fieldIdentifier.key");
        if let (Some(class), Some(key)) = (text_of(var, "nodeKeyRef.key"), field_key.as_ref()) {
            if let Some(n) = self.class_state_keys.get(&(class, key.clone())) { return Some(n.clone()); }
        }
        let named = text_of(var, "baseVariable.localState.fieldIdentifier.name");
        if let Some(n) = named.as_ref().filter(|n| self.class_state_names.contains(*n) || self.app_state_names.contains(*n)) { return Some(n.clone()); }
        text_of(var, "baseVariable.localState.fieldIdentifier.key").and_then(|k| self.state_keys.get(&k).cloned()).or(named)
    }

    pub fn custom_widget_parameters(&self, name: &str) -> Vec<(String, String)> {
        self.files.iter().filter(|(path, _)| path.starts_with("custom-widgets/id-") && path.ends_with(".yaml") && !path["custom-widgets/".len()..].contains('/'))
            .filter_map(|(path, _)| yaml(self.files, path)).find(|f| text_of(f, "identifier.name").as_deref() == Some(name))
            .and_then(|f| f.get("parameters").and_then(Value::as_array).cloned())
            .unwrap_or_default().iter()
            .filter_map(|p| Some((text_of(p, "identifier.key").unwrap_or_default(), text_of(p, "identifier.name")?))).collect()
    }

    pub fn describe_variable(&self, v: &Value) -> Option<String> {
        let v = v.get("variable").unwrap_or(v);
        if let Some(input) = v.get("inputValue") { return Some(format!("'{}'", text_of(input, "serializedValue").unwrap_or_default())); }
        let mut text = match text_of(v, "source")?.as_str() {
            "LOCAL_STATE" => self.local_name(v)?,
            "WIDGET_CLASS_PARAMETER" => text_of(v, "baseVariable.widgetClass.paramIdentifier.name")?,
            "LIST_MAP" => "Item in List".into(),
            "GENERATOR_VARIABLE" => format!("{} item", text_of(v, "nodeKeyRef.key").and_then(|k| self.generator_name(&k)).unwrap_or_else(|| "List".into())),
            "API_CALL" => "API Response".into(),
            "FUNCTION_CALL" => match text_of(v, "functionCall.customFunction.name") { Some(name) => format!("{name}(a)"), None => "Code Expression".into() },
            other => words(other),
        };
        let mut sorted = None;
        for op in v.get("operations").and_then(Value::as_array).cloned().unwrap_or_default() {
            if let Some(field) = text_of(&op, "accessDataStructField.fieldIdentifier.name") { text = format!("{text} → {field}"); }
            else if op.get("listContains").is_some() { text = format!("{text} → List Contains Item"); }
            else if let Some(condition) = at(&op, "listWhereOperation.conditionVariable") {
                let shown = self.describe_variable(condition).unwrap_or_default();
                text = format!("{text} → {}", shown.rsplit(" → ").next().unwrap_or("Filtered"));
            } else if let Some(key) = at(&op, "listSortOperation.sortKey") {
                sorted = self.describe_variable(key);
            } else if let Some(o) = op.as_object().and_then(|o| o.keys().next().cloned()) {
                text = format!("{text} → {}", words(&o.chars().flat_map(|c| if c.is_uppercase() { vec!['_', c] } else { c.to_uppercase().collect() }).collect::<String>()));
            }
        }
        Some(match sorted { Some(key) => format!("Sorted {text} by {key}"), None => text })
    }

    pub fn custom_function_arguments(&self, name: &str) -> Vec<String> {
        self.files.iter().filter(|(path, _)| path.starts_with("custom-functions/id-") && path.ends_with(".yaml") && !path["custom-functions/".len()..].contains('/'))
            .filter_map(|(path, _)| yaml(self.files, path)).find(|f| text_of(f, "identifier.name").as_deref() == Some(name))
            .and_then(|f| f.get("arguments").and_then(Value::as_array).cloned())
            .unwrap_or_default().iter().filter_map(|a| text_of(a, "identifier.name")).collect()
    }

    pub fn custom_function_types(&self, name: &str) -> Vec<VarType> {
        self.files.iter().filter(|(path, _)| path.starts_with("custom-functions/id-") && path.ends_with(".yaml") && !path["custom-functions/".len()..].contains('/'))
            .filter_map(|(path, _)| yaml(self.files, path)).find(|f| text_of(f, "identifier.name").as_deref() == Some(name))
            .and_then(|f| f.get("arguments").and_then(Value::as_array).cloned())
            .unwrap_or_default().iter().map(|a| { let (ty, _, list) = declared_type(a.get("dataType").unwrap_or(&Value::Null)); if list { VarType::String } else { ty } }).collect()
    }

    pub fn generator_name(&self, key: &str) -> Option<String> {
        let suffix = format!("/id-{key}.yaml");
        let path = self.files.keys().find(|p| p.ends_with(&suffix))?;
        text_of(&yaml(self.files, path)?, "generatorVariable.identifier.name")
    }

    pub fn code_of(&self, v: &Value, owner: Option<u64>, lambda: Option<&str>, args: &mut BTreeMap<String, Input>) -> Option<String> {
        let quote = |t: &str| format!("'{}'", t.replace('\\', "\\\\").replace('\'', "\\'"));
        if let Some(input) = v.get("inputValue") {
            return Some(quote(&text_of(input, "serializedValue").or_else(|| input.as_str().map(str::to_string)).unwrap_or_default()));
        }
        let v = v.get("variable").unwrap_or(v);
        let arg = |args: &mut BTreeMap<String, Input>, name: &str, b: Binding| -> String {
            let key: String = format!("v_{}", name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>());
            args.entry(key.clone()).or_insert(Input { ty: VarType::Json, value: String::new(), variable: Some(Box::new(b)) });
            key
        };
        let mut code = match text_of(v, "source")?.as_str() {
            "LOCAL_STATE" if self.child_state(v, owner).is_some() => {
                let name = self.local_name(v).unwrap_or_else(|| "state".into());
                arg(args, &format!("{name}_state"), self.child_state(v, owner)?)
            }
            "LOCAL_STATE" => {
                let name = self.local_name(v)?;
                let b = match self.state_kind(v).as_deref() {
                    Some("APP_STATE") => Binding::new(Source::AppState, &name),
                    Some("WIDGET_CLASS_STATE") => match owner {
                        Some(component) => { let mut b = Binding::new(Source::ComponentState, &name); b.page = Some(component); b }
                        None => Binding::new(Source::PageState, &name),
                    },
                    _ => return None,
                };
                arg(args, &name, b)
            }
            "WIDGET_CLASS_PARAMETER" => {
                let (name, _) = self.parameter_of(v, owner)?;
                let b = match owner {
                    Some(component) => { let mut b = Binding::new(Source::ComponentParameter, &name); b.page = Some(component); b }
                    None => Binding::new(Source::PageParameter, &name),
                };
                arg(args, &name, b)
            }
            "GLOBAL_PROPERTIES" => {
                let name = global_property(&text_of(v, "baseVariable.globalProperties.property")?)?;
                let mut b = Binding::new(Source::Global, name);
                b.ty = Some(if name.starts_with("Is ") { VarType::Boolean } else { VarType::String });
                arg(args, name, b)
            }
            "LIST_MAP" => lambda?.to_string(),
            "GENERATOR_VARIABLE" => {
                let key = text_of(v, "nodeKeyRef.key")?;
                arg(args, &format!("item_{key}"), Binding::new(Source::DynamicItem, format!("item@{key}")))
            }
            "FUNCTION_CALL" => {
                let call = v.get("functionCall")?;
                if let Some(cv) = call.get("conditionalValue") {
                    let typed = |code: String| {
                        let literal = code.strip_prefix('\'').and_then(|c| c.strip_suffix('\'')).map(str::to_string);
                        match (text_of(cv, "returnParameter.dataType.scalarType").as_deref(), literal) {
                            (Some("Boolean"), Some(l)) if l == "true" || l == "false" => l,
                            (Some("Integer" | "Double"), Some(l)) if l.trim().parse::<f64>().is_ok() => l.trim().to_string(),
                            _ => code,
                        }
                    };
                    let mut out = typed(self.code_of(cv.get("elseValue")?, owner, lambda, args)?);
                    for case in cv.get("ifConditionalValues")?.as_array()?.iter().rev() {
                        let c = self.code_of(case.get("condition")?, owner, lambda, args)?;
                        let value = typed(self.code_of(case.get("value")?, owner, lambda, args)?);
                        out = format!("({c} ? {value} : {out})");
                    }
                    out
                } else if call.get("stringInterpolation").is_some() {
                    let parts: Option<Vec<String>> = call.get("values")?.as_array()?.iter().map(|part| self.code_of(part, owner, lambda, args)).collect();
                    format!("({})", parts?.join(" + "))
                } else if let Some(op) = text_of(call, "combineConditions.operator") {
                    let parts: Option<Vec<String>> = call.get("values")?.as_array()?.iter().map(|part| self.code_of(part, owner, lambda, args)).collect();
                    format!("({})", parts?.join(if op == "OR_OP" { " || " } else { " && " }))
                } else {
                    let parts = call.get("values")?.as_array()?.clone();
                    let empty = |x: &Value| x.get("inputValue").and_then(Value::as_object).is_some_and(|o| o.is_empty());
                    let default = parts.first().and_then(|first| self.type_of(first, owner)).map(|ty| match ty {
                        VarType::Boolean => "false", VarType::Integer | VarType::Double => "0", _ => "''",
                    });
                    let values: Option<Vec<String>> = parts.iter().map(|part| match default {
                        Some(d) if empty(part) => Some(d.to_string()),
                        _ => self.code_of(part, owner, lambda, args),
                    }).collect();
                    let values = values?;
                    let (a, b) = (values.first()?, values.get(1));
                    match (text_of(call, "condition.relation")?.as_str(), b) {
                        ("EQUAL_TO", Some(b)) => format!("({a} == {b})"),
                        ("NOT_EQUAL_TO", Some(b)) => format!("({a} != {b})"),
                        ("LESS_THAN", Some(b)) => format!("({a} < {b})"),
                        ("LESS_THAN_OR_EQUAL_TO", Some(b)) => format!("({a} <= {b})"),
                        ("GREATER_THAN", Some(b)) => format!("({a} > {b})"),
                        ("GREATER_THAN_OR_EQUAL_TO", Some(b)) => format!("({a} >= {b})"),
                        ("EXISTS_AND_NON_EMPTY", _) => format!("({a} != '' && {a} != 'null' && {a} != '[]')"),
                        ("DOES_NOT_EXIST_OR_IS_EMPTY", _) => format!("({a} == '' || {a} == 'null' || {a} == '[]')"),
                        _ => return None,
                    }
                }
            }
            _ => return None,
        };
        let inner = match lambda { None => "e".to_string(), Some(l) => format!("{l}2") };
        for op in v.get("operations").and_then(Value::as_array).cloned().unwrap_or_default() {
            if let Some(field) = text_of(&op, "accessDataStructField.fieldIdentifier.name") {
                code = format!("{code}.{field}");
            } else if let Some(path) = text_of(&op, "jsonPathOperation.jsonPath") {
                let fields: Vec<&str> = path.trim_start_matches('$').trim_start_matches('.').split('.').collect();
                if fields.iter().any(|f| f.is_empty() || !f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || f.starts_with(|c: char| c.is_ascii_digit())) { return None; }
                for f in fields { code = format!("{code}.{f}"); }
            } else if let Some(cond) = op.get("listWhereOperation").and_then(|w| w.get("conditionVariable")) {
                let c = self.code_of(cond, owner, Some(&inner), args)?;
                code = format!("{code}.where({inner} => {c})");
            } else if let Some(sort) = op.get("listSortOperation") {
                let key = self.code_of(sort.get("sortKey")?, owner, Some(&inner), args)?;
                let desc = sort.get("descending").and_then(Value::as_bool).unwrap_or(false) || text_of(sort, "sortOrder").as_deref() == Some("DESCENDING");
                code = format!("{code}.{}({inner} => {key})", if desc { "sortByDesc" } else { "sortBy" });
            } else if let Some(unique) = op.get("listUniqueOperation") {
                let key = self.code_of(unique.get("uniqueKey")?, owner, Some(&inner), args)?;
                code = format!("{code}.uniqueBy({inner} => {key})");
            } else if let Some(contains) = op.get("listContains") {
                let element = self.code_of(contains.get("element")?, owner, lambda, args)?;
                code = format!("{code}.contains({element})");
            } else if op.get("negate").is_some() {
                code = format!("!({code})");
            } else if let Some(m) = op.get("listMapOperation").and_then(|m| m.get("listMapVariable")) {
                let identity = text_of(m, "source").as_deref() == Some("LIST_MAP") && m.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
                if !identity { return None; }
            } else {
                return None;
            }
        }
        Some(code)
    }

    pub fn type_of(&self, v: &Value, owner: Option<u64>) -> Option<VarType> {
        let var = v.get("variable").unwrap_or(v);
        if var.get("operations").and_then(Value::as_array).is_some_and(|o| !o.is_empty()) { return None; }
        match text_of(var, "source")?.as_str() {
            "LOCAL_STATE" => self.state_types.get(&self.local_name(var)?).copied(),
            "WIDGET_CLASS_PARAMETER" => self.parameter_of(var, owner).map(|(_, ty)| ty),
            _ => None,
        }
    }

    pub fn read_query(&mut self, n: &mut Node, file: &Value, key: &str, owner: Option<u64>) {
        if let Some(call) = file.get("databaseRequest").and_then(|d| d.get("apiCall")) {
            if let Some(source) = text_of(call, "endpointIdentifier.name") {
                let mut arguments = BTreeMap::new();
                for x in call.get("variables").and_then(Value::as_array).cloned().unwrap_or_default() {
                    let Some(name) = text_of(&x, "variableIdentifier.name") else { continue };
                    let declared = VarType::String;
                    if let Some(input) = x.get("variable").and_then(|var| self.passed_variable(var, owner, declared)) { arguments.insert(name, input); }
                    else if let Some(value) = text_of(&x, "inputValue.serializedValue") { arguments.insert(name, Input::literal(declared, value)); }
                }
                let request = file.get("databaseRequest").cloned().unwrap_or(Value::Null);
                let cache = crate::import::flutterflow::data::query_cache(&request, &self.data_keys.clone(), &mut |v| self.passed_value(v, owner));
                n.inspector.backend = Some(crate::editor::property::inspector::BackendQuery { kind: crate::editor::property::inspector::QueryKind::Api, source, arguments, cache, ..Default::default() });
                let (id, placeholder) = (n.id, format!("query@{key}"));
                for child in n.children.iter_mut() {
                    child.walk_mut(&mut |c| {
                        let mut point = |b: &mut Binding| if b.source == Source::BackendQuery && b.name == placeholder { b.name = format!("query{id}"); b.page = Some(id); };
                        c.props.bindings.values_mut().for_each(&mut point);
                        if let Some(b) = c.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) { point(b); }
                    });
                }
            }
        }
        if let Some(request) = file.get("databaseRequest").filter(|d| d.get("apiCall").is_none()) {
            let keys = self.data_keys.clone();
            if let Some(query) = crate::import::flutterflow::data::backend_query(request, &keys, &mut |v| self.passed_value(v, owner)) { n.inspector.backend = Some(query); }
        }
    }

    pub fn query_widgets(&mut self, n: &mut Node, file: &Value) {
        let props = file.get("props").cloned().unwrap_or(Value::Null);
        if let Some(q) = props.get("queryLoadingWidget") {
            let loading = q.get("loadingWidget").and_then(|l| self.query_widget(l, q));
            if let (Some(w), Some(b)) = (loading, n.inspector.backend.as_mut()) { b.loading = w; }
        }
        let Some(e) = props.get("emptyListWidget").filter(|e| flag(e, "show") == Some(true)) else { return };
        if matches!(n.kind, Kind::ListView | Kind::StaggeredView) {
            let image = e.get("image").and_then(|i| text_of(i, "pathValue.inputValue").filter(|p| !p.trim().is_empty()).map(|p| (self.asset(&p), i.clone())));
            let component = text_of(e, "componentClassNodeKeyRef.key").and_then(|k| self.components.get(&k).copied());
            let args = component.map(|c| self.empty_list_arguments(c, e)).unwrap_or_default();
            let lv = n.props.list_view_mut();
            match (image, component) {
                (Some((path, i)), _) => {
                    lv.empty_kind = "Image".into();
                    lv.empty_image = path;
                    lv.empty_width = num(&i, "dimensions.width.pixelsValue.inputValue").filter(|x| x.is_finite());
                    lv.empty_height = num(&i, "dimensions.height.pixelsValue.inputValue").filter(|x| x.is_finite());
                }
                (None, Some(c)) => {
                    lv.empty_kind = String::new();
                    lv.empty_component = c;
                    lv.empty_args = args;
                    lv.empty_width = num(e, "componentDimensions.width.pixelsValue.inputValue").filter(|x| x.is_finite());
                    lv.empty_height = num(e, "componentDimensions.height.pixelsValue.inputValue").filter(|x| x.is_finite());
                }
                (None, None) => return,
            }
            lv.show_empty = true;
            lv.empty_center = flag(e, "center") == Some(true);
        } else if let Some(w) = self.query_widget(e, e) {
            if let Some(b) = n.inspector.backend.as_mut() { b.show_empty = true; b.empty = w; }
        }
    }

    pub fn query_widget(&self, w: &Value, outer: &Value) -> Option<crate::editor::property::inspector::QueryWidget> {
        let mut q = crate::editor::property::inspector::QueryWidget::default();
        if let Some(img) = w.get("image").filter(|i| i.is_object()) {
            let path = text_of(img, "pathValue.inputValue").filter(|p| !p.trim().is_empty())?;
            q.kind = "Image".into();
            let network = text_of(img, "type").is_some_and(|t| t.contains("NETWORK")) || path.starts_with("http");
            q.image_type = if network { "Network" } else { "Asset" }.into();
            q.image = self.asset(&path);
            if crate::render::media::is_remote(&q.image) { q.image_type = "Network".into(); }
            if let Some(width) = num(img, "dimensions.width.pixelsValue.inputValue").filter(|x| x.is_finite()) { q.width = width; }
        } else if let Some(c) = text_of(w, "componentClassNodeKeyRef.key").or_else(|| text_of(outer, "componentClassNodeKeyRef.key")).and_then(|k| self.components.get(&k).copied()) {
            q.kind = "Component".into();
            q.component = c;
        } else {
            return None;
        }
        if let Some(pad) = w.get("padding").and_then(padding_of) { q.padding = pad[0]; }
        q.center = flag(outer, "center") == Some(true);
        Some(q)
    }

    pub fn empty_list_arguments(&self, component: u64, e: &Value) -> BTreeMap<String, Input> {
        let mut out = BTreeMap::new();
        let Some(Value::Object(passes)) = at(e, "componentParameters.parameterPasses") else { return out };
        let declared = self.parameters.get(&component).cloned().unwrap_or_default();
        for pass in passes.values() {
            let Some(name) = text_of(pass, "paramIdentifier.name") else { continue };
            let key = text_of(pass, "paramIdentifier.key").unwrap_or_default();
            let name = self.parameter_keys.get(&component).and_then(|d| d.get(&key)).map(|(n, _)| n.clone()).unwrap_or(name);
            let Some(value) = text_of(pass, "inputValue.serializedValue").or_else(|| text_of(pass, "inputValue.textValue.inputValue")) else { continue };
            let ty = declared.iter().find(|v| v.name == name).map(|v| v.ty).unwrap_or(VarType::String);
            let value = if ty == VarType::ImagePath { self.asset(&value) } else { value };
            out.insert(name, Input::literal(ty, value));
        }
        out
    }

    pub fn parameter_of(&self, var: &Value, owner: Option<u64>) -> Option<(String, VarType)> {
        let name = text_of(var, "baseVariable.widgetClass.paramIdentifier.name")?;
        let key = text_of(var, "baseVariable.widgetClass.paramIdentifier.key").unwrap_or_default();
        let declared = owner.and_then(|o| self.parameter_keys.get(&o));
        Some(declared.and_then(|d| d.get(&key).cloned())
            .or_else(|| declared.and_then(|d| d.values().find(|(n, _)| *n == name).cloned()))
            .or_else(|| self.page_parameter_name(var, &key).map(|n| (n, VarType::String)))
            .unwrap_or((name, VarType::String)))
    }

    pub fn child_state(&self, var: &Value, owner: Option<u64>) -> Option<Binding> {
        if self.state_kind(var).as_deref() != Some("WIDGET_CLASS_STATE") { return None; }
        let key = text_of(var, "baseVariable.localState.fieldIdentifier.key").unwrap_or_default();
        let path = var.pointer("/componentNodePath/keyPath").and_then(Value::as_array).and_then(|a| a.last()).and_then(|k| text_of(k, "key"));
        let _ = key;
        let from_path = path.is_some();
        let component_key = path.or_else(|| text_of(var, "nodeKeyRef.key").filter(|k| self.components.contains_key(k)))?;
        let code = match self.components.get(&component_key).copied() {
            Some(component) if owner == Some(component) => return None,
            Some(component) => crate::editor::data::variable_sources::component_state_dart(component, &self.local_name(var)?),
            None if from_path => "null".to_string(),
            None => return None,
        };
        let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
        b.args.insert("expression".into(), Input::literal(VarType::String, code));
        b.ty = Some(VarType::Json);
        Some(b)
    }

    pub fn page_parameter_name(&self, var: &Value, key: &str) -> Option<String> {
        if key.is_empty() { return None; }
        let scope = text_of(var, "nodeKeyRef.key")?;
        let meta = yaml(self.files, &format!("page/id-{scope}.yaml"))?;
        let params = meta.get("params")?.as_object()?;
        params.iter().find(|(k, p)| text_of(p, "identifier.key").unwrap_or_else(|| (*k).clone()) == key).and_then(|(_, p)| text_of(p, "identifier.name"))
    }

    pub fn asset(&self, path: &str) -> String {
        if let Some(file) = self.cached.get(&asset_reference(path)) {
            let mut used = self.used.borrow_mut();
            if !used.contains(file) { used.push(file.clone()); }
            return file.clone();
        }
        if path.starts_with("http") || crate::render::media::is_data_uri(path) { return path.to_string(); }
        if let Some(file) = self.fetched.get(path) { return file.clone(); }
        let name = path.rsplit('/').next().unwrap_or(path);
        if let Some(file) = self.assets.get(name) { return file.clone(); }
        if path.starts_with("projects/") || path.starts_with("teams/") { return format!("{FF_ASSET_BUCKET}{path}"); }
        if let Some(at) = path.find("https://").or_else(|| path.find("http://")) { return self.asset(&path[at..]); }
        let size = path.split_once('?').map(|(size, _)| size).filter(|size| size.split_once('x').is_some_and(|(w, h)| !w.is_empty() && !h.is_empty() && w.chars().chain(h.chars()).all(|c| c.is_ascii_digit())));
        if size.is_some() { return format!("https://source.unsplash.com/random/{path}"); }
        path.to_string()
    }

    pub fn passed_value(&mut self, v: &Value, owner: Option<u64>) -> Option<Input> {
        let v = v.get("value").filter(|x| x.get("variable").is_some() || x.get("inputValue").is_some()).unwrap_or(v);
        if let Some(var) = v.get("variable") { return self.passed_variable(var, owner, VarType::String); }
        text_of(v, "inputValue.serializedValue").or_else(|| text_of(v, "serializedValue")).map(|s| Input::literal(VarType::String, s))
    }

    pub fn bind_parameter(&mut self, p: &mut WidgetProps, key: &str, value: Option<&Value>, owner: Option<u64>, ty: VarType) -> bool {
        let Some(var) = value.and_then(|v| v.get("variable")) else { return false };
        if text_of(var, "source").as_deref() == Some("GENERATOR_VARIABLE") {
            let Some(b) = item_binding(var, ty) else { return false };
            p.bindings.insert(key.into(), b);
            return true;
        }
        let (Some(component), Some((name, _))) = (owner, self.parameter_of(var, owner)) else { return false };
        if text_of(var, "source").as_deref() != Some("WIDGET_CLASS_PARAMETER") { return false; }
        let mut b = Binding::new(Source::ComponentParameter, &name);
        b.page = Some(component);
        b.ty = Some(ty);
        p.bindings.insert(key.into(), b);
        true
    }

    pub fn widget_builder(&mut self, var: &Value, instance: &Value, param: &str, owner: Option<u64>) -> Option<String> {
        let b = var.pointer("/baseVariable/widgetBuilder")?;
        let component = *self.components.get(&text_of(b, "widgetBuilderSource.widgetClassNodeKeyRef.key")?)?;
        let def = text_of(instance, "parameterValues.customWidgetIdentifier.key").or_else(|| text_of(instance, "customWidgetIdentifier.key"))
            .and_then(|k| yaml(self.files, &format!("custom-widgets/id-{k}.yaml")));
        let nested: Vec<String> = def.as_ref().and_then(|d| d.get("parameters")?.as_array().cloned()).unwrap_or_default().iter()
            .find(|p| text_of(p, "identifier.name").as_deref() == Some(param))
            .and_then(|p| p.pointer("/dataType/nestedParams").and_then(Value::as_array).cloned()).unwrap_or_default().iter()
            .filter_map(|p| text_of(p, "identifier.name")).collect();
        let mut args = serde_json::Map::new();
        let mut raw = serde_json::Map::new();
        for pass in b.pointer("/passedParameters/parameterPasses").and_then(Value::as_object).cloned().unwrap_or_default().values() {
            let key = text_of(pass, "paramIdentifier.key").unwrap_or_default();
            let Some((name, ty)) = self.parameter_keys.get(&component).and_then(|d| d.get(&key)).cloned()
                .or_else(|| Some((text_of(pass, "paramIdentifier.name")?, VarType::String))) else { continue };
            let value = match pass.get("variable") {
                Some(v) if text_of(v, "source").as_deref() == Some("WIDGET_BUILDER_PARAMETER") && v.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty())) =>
                    text_of(v, "baseVariable.widgetBuilderParameter.paramIdentifier.name").map(|p| format!("{{{{builderparam:{p}}}}}")),
                Some(v) => match self.passed_variable(v, owner, ty).and_then(|i| i.variable) {
                    Some(b) => Some(crate::core::bindings::bound_value(&b)),
                    None => { raw.insert(name.clone(), serde_json::json!({ "ty": ty, "var": v })); None }
                },
                None => text_of(pass, "inputValue.serializedValue"),
            };
            if let Some(value) = value { args.insert(name, Value::String(value)); }
        }
        let mut spec = serde_json::json!({"component": component, "params": nested, "args": args});
        if !raw.is_empty() { spec["raw"] = Value::Object(raw); }
        Some(format!("{{{{builder:{spec}}}}}"))
    }

    pub fn passed_variable(&mut self, var: &Value, owner: Option<u64>, ty: VarType) -> Option<Input> {
        let source = text_of(var, "source").unwrap_or_default();
        if source == "GENERATOR_VARIABLE" {
            let b = item_binding(var, ty)?;
            let shown = text_of(var, "uiBuilderValue.serializedValue").filter(|v| !v.trim().is_empty()).unwrap_or_default();
            return Some(Input { ty, value: shown, variable: Some(Box::new(b)) });
        }
        if source == "GLOBAL_PROPERTIES" {
            let mut b = Binding::new(Source::Global, global_property(&text_of(var, "baseVariable.globalProperties.property")?)?);
            b.ty = Some(ty);
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        if source == "FUNCTION_CALL" {
            let call = var.get("functionCall")?;
            let function = text_of(call, "customFunction.key")
                .and_then(|k| yaml(self.files, &format!("custom-functions/id-{k}.yaml")))
                .and_then(|d| text_of(&d, "identifier.name"))
                .or_else(|| text_of(call, "customFunction.name"))?;
            let arguments = self.custom_function_arguments(&function);
            let mut b = Binding::new(Source::CustomFunction, &function);
            b.ty = Some(ty);
            let types = self.custom_function_types(&function);
            for ((argument, value), arg_ty) in arguments.iter().zip(call.get("values").and_then(Value::as_array).cloned().unwrap_or_default()).zip(types.into_iter().chain(std::iter::repeat(VarType::String))) {
                let input = match value.get("variable") {
                    Some(v) => {
                        let has_ops = v.get("operations").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
                        let i = self.passed_variable(v, owner, arg_ty)?;
                        if has_ops && i.variable.is_none() { return None; }
                        i
                    }
                    None => Input::literal(arg_ty, text_of(&value, "inputValue.serializedValue").unwrap_or_default()),
                };
                b.args.insert(argument.clone(), input);
            }
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        let bare = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
        if source == "ENUMS" && bare {
            if let Some(element) = text_of(var, "baseVariable.enumVariable.enumElementIdentifier.name") { return Some(Input::literal(ty, element)); }
        }
        if source == "CONSTANTS" && bare {
            if let Some(builtin) = text_of(var, "baseVariable.constants.value") {
                let typed = match builtin.as_str() { "TRUE" => "true", "FALSE" => "false", "EMPTY_STRING" | "NULL" => "", "INFINITY" => "Infinity", _ => return None };
                return Some(Input::literal(ty, typed));
            }
            let name = text_of(var, "baseVariable.constants.identifier.name").or_else(|| {
                let key = text_of(var, "baseVariable.constants.identifier.key")?;
                yaml(self.files, "app-constants.yaml")?.get("fields")?.as_array()?.iter()
                    .find(|f| text_of(f, "parameter.identifier.key").as_deref() == Some(key.as_str())).and_then(|f| text_of(f, "parameter.identifier.name"))
            })?;
            let mut b = Binding::new(Source::Constant, &name);
            b.ty = Some(ty);
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        if source == "DESIGN_TOKENS" && bare {
            let kind = text_of(var, "baseVariable.designToken.tokenType")?.to_lowercase();
            let (key, token) = (text_of(var, "baseVariable.designToken.token.key"), text_of(var, "baseVariable.designToken.token.name"));
            let theme = yaml(self.files, "theme.yaml")?;
            let list = theme.get(format!("{}Tokens", crate::export::codegen::camel(&kind)))?.as_array()?.clone();
            let found = list.iter().find(|x| key.is_some() && text_of(x, "identifier.key") == key).or_else(|| list.iter().find(|x| token.is_some() && text_of(x, "identifier.name") == token))?;
            return Some(Input::literal(ty, text_of(found, "value")?));
        }
        if matches!(source.as_str(), "FIREBASE_AUTH_USER" | "SUPABASE_AUTH_USER") && bare {
            let code = match text_of(var, "baseVariable.auth.property").as_deref() {
                Some("USER_REFERENCE") => "currentUserReference",
                Some("UID" | "USER_ID") => "currentUserUid",
                Some("EMAIL") => "currentUserEmail",
                Some("DISPLAY_NAME") => "currentUserDisplayName",
                Some("PHOTO_URL") => "currentUserPhoto",
                Some("PHONE_NUMBER") => "currentUserPhoneNumber",
                _ => return None,
            };
            let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
            b.args.insert("expression".into(), Input::literal(VarType::String, code));
            b.ty = Some(ty);
            return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
        }
        let name = text_of(var, "baseVariable.widgetClass.paramIdentifier.name").or_else(|| self.local_name(var))
            .or_else(|| text_of(var, "operations.0.accessDataStructField.fieldIdentifier.name"))?;
        let reference_only = var.get("operations").and_then(Value::as_array).is_some_and(|a| a.len() == 1 && text_of(&a[0], "accessDocumentField.documentProperty").as_deref() == Some("REFERENCE"));
        let plain = reference_only || var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
        if !plain && matches!(source.as_str(), "WIDGET_CLASS_PARAMETER" | "LOCAL_STATE") {
            let ops: Vec<Value> = var.get("operations").and_then(Value::as_array).cloned().unwrap_or_default();
            let fields: Option<Vec<String>> = ops.iter()
                .map(|op| text_of(op, "accessCustomInterfaceField.fieldIdentifier.name").or_else(|| text_of(op, "accessDataStructField.fieldIdentifier.name")))
                .collect();
            if let Some(fields) = fields.filter(|f| !f.is_empty() && ops.iter().any(|op| op.get("accessCustomInterfaceField").is_some())) {
                let mut whole = var.clone();
                if let Some(o) = whole.as_object_mut() { o.remove("operations"); }
                if let Some(base) = self.passed_variable(&whole, owner, VarType::Json).and_then(|i| i.variable) {
                    let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
                    b.args.insert("base".into(), Input { ty: VarType::Json, value: String::new(), variable: Some(base) });
                    b.args.insert("expression".into(), Input::literal(VarType::String, format!("(base as dynamic).{}", fields.join("."))));
                    b.ty = Some(ty);
                    return Some(Input { ty, value: String::new(), variable: Some(Box::new(b)) });
                }
            }
        }
        let binding = match source.as_str() {
            "WIDGET_CLASS_PARAMETER" => match (owner, self.parameter_of(var, owner)) {
                (Some(component), Some((param, _))) => { let mut b = Binding::new(Source::ComponentParameter, &param); b.page = Some(component); Some(b) }
                (None, Some((param, _))) => Some(Binding::new(Source::PageParameter, &param)),
                (None, _) => Some(Binding::new(Source::PageParameter, &name)),
                _ => None,
            },
            "LOCAL_STATE" if self.child_state(var, owner).is_some() => self.child_state(var, owner),
            "LOCAL_STATE" if self.state_kind(var).as_deref() == Some("APP_STATE") => Some(Binding::new(Source::AppState, &name)),
            "LOCAL_STATE" if self.state_kind(var).as_deref() == Some("WIDGET_CLASS_STATE") => Some(match owner {
                Some(component) => { let mut b = Binding::new(Source::ComponentState, &name); b.page = Some(component); b }
                None => Binding::new(Source::PageState, &name),
            }),
            _ => None,
        }.filter(|_| plain).map(|mut b| { b.ty = Some(ty); Box::new(b) });
        let shown = text_of(var, "uiBuilderValue.serializedValue").filter(|v| !v.trim().is_empty()).unwrap_or_else(|| format!("[{name}]"));
        Some(Input { ty, value: shown, variable: binding })
    }

    pub fn bind_conditional_colour(&mut self, p: &mut WidgetProps, key: &str, value: Option<&Value>, owner: Option<u64>) {
        let Some(cv) = value.and_then(|v| at(v, "variable.functionCall.conditionalValue")) else { return };
        let Some(component) = owner else { return };
        let colour_input = |v: &Value| -> Option<Input> {
            let input = v.get("inputValue")?;
            let input = input.get("color").unwrap_or(input);
            if let Some(name) = text_of(input, "themeColor").map(|n| words(&n)).or_else(|| text_of(input, "paletteColorName").map(|n| palette_name(&n))) {
                let mut b = Binding::new(Source::DesignToken, format!("color:{name}"));
                b.ty = Some(VarType::Color);
                return Some(Input { ty: VarType::Color, value: String::new(), variable: Some(Box::new(b)) });
            }
            let c = text_of(input, "value").and_then(|s| argb(&s))?;
            Some(Input::literal(VarType::Color, format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2])))
        };
        let mut b = Binding::new(Source::Conditional, "Conditional Value");
        b.ty = Some(VarType::Color);
        let Some(Value::Array(cases)) = cv.get("ifConditionalValues") else { return };
        for (i, case) in cases.iter().enumerate() {
            let Some(call) = at(case, "condition.functionCall") else { return };
            let op = match text_of(call, "condition.relation").as_deref() {
                Some("EQUAL_TO") => "==", Some("NOT_EQUAL_TO") => "!=", Some("GREATER_THAN") => ">", Some("GREATER_THAN_OR_EQUAL_TO") => ">=",
                Some("LESS_THAN") => "<", Some("LESS_THAN_OR_EQUAL_TO") => "<=", _ => return,
            };
            let Some(Value::Array(values)) = call.get("values") else { return };
            let (Some(left), Some(right)) = (values.first(), values.get(1)) else { return };
            let Some(var) = left.get("variable") else { return };
            if text_of(var, "source").as_deref() != Some("WIDGET_CLASS_PARAMETER") || var.get("operations").is_some_and(|o| o.as_array().is_some_and(|a| !a.is_empty())) { return; }
            let Some((param, ty)) = self.parameter_of(var, owner) else { return };
            let Some(literal) = text_of(right, "inputValue.serializedValue") else { return };
            let mut parameter = Binding::new(Source::ComponentParameter, &param);
            parameter.page = Some(component);
            parameter.ty = Some(ty);
            let mut comparison = Binding::new(Source::CustomExpression, "__comparison");
            comparison.ty = Some(VarType::Boolean);
            comparison.args.insert("left".into(), Input { ty, value: String::new(), variable: Some(Box::new(parameter)) });
            comparison.args.insert("operator".into(), Input::literal(VarType::String, op));
            comparison.args.insert("right".into(), Input::literal(ty, literal));
            let Some(then) = case.get("value").and_then(colour_input) else { return };
            b.args.insert(format!("if{i}"), Input { ty: VarType::Boolean, value: "false".into(), variable: Some(Box::new(comparison)) });
            b.args.insert(format!("then{i}"), then);
        }
        let Some(otherwise) = cv.get("elseValue").and_then(colour_input) else { return };
        b.args.insert("else".into(), otherwise);
        p.bindings.insert(key.into(), b);
    }
}

impl Reader<'_> {
    pub fn text(&mut self, p: &mut WidgetProps, field: &str, v: Option<&Value>, owner: Option<u64>) -> Option<String> {
        let v = v?;
        if let Some(s) = text_of(v, "textValue.inputValue").or_else(|| text_of(v, "translatableText.textValue.inputValue")).or_else(|| text_of(v, "inputValue")) { return Some(s); }
        let var = at(v, "textValue.variable").or_else(|| v.get("variable"))?;
        let source = text_of(var, "source").unwrap_or_default();
        let builder_value = |var: &Value| text_of(var, "uiBuilderValue.serializedValue").filter(|d| !d.trim().is_empty())
            .or_else(|| text_of(var, "defaultValue.serializedValue").filter(|d| !d.trim().is_empty()));
        let fallback = builder_value(var);
        if source == "FUNCTION_CALL" && at(var, "functionCall.stringInterpolation").is_some() {
            if let Some(Value::Array(parts)) = at(var, "functionCall.values") {
                let joined: String = parts.iter().map(|part| text_of(part, "inputValue.serializedValue")
                    .or_else(|| part.get("variable").and_then(builder_value))
                    .unwrap_or_else(|| format!("[{}]", part.get("variable").and_then(|v| text_of(v, "operations.0.accessDataStructField.fieldIdentifier.name")).unwrap_or_default()))).collect();
                return Some(joined);
            }
        }
        if source == "GENERATOR_VARIABLE" {
            let field_name = text_of(var, "operations.0.accessDataStructField.fieldIdentifier.name");
            if let Some(b) = item_binding(var, VarType::String) {
                p.bindings.insert(field.into(), b);
            }
            if let Some(shown) = fallback { return Some(shown); }
            let generator = text_of(var, "nodeKeyRef.key").and_then(|k| self.generator_name(&k)).unwrap_or_else(|| "item".into());
            self.report.placeholders += 1;
            return Some(match field_name { Some(f) => format!("[{generator} item -> {f}]"), None => format!("[{generator} item]") });
        }
        let declared = self.parameter_of(var, owner);
        let parameter = declared.as_ref().map(|(n, _)| n.clone());
        let state = self.local_name(var);
        let plain = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty())) && v.get("codeExpression").is_none();
        let source = if plain { source } else { format!("{source}+") };
        match (source.as_str(), parameter, state, owner) {
            ("WIDGET_CLASS_PARAMETER", Some(name), _, Some(component)) => {
                let mut b = Binding::new(Source::ComponentParameter, &name);
                b.page = Some(component);
                b.ty = Some(declared.map(|(_, t)| t).unwrap_or(VarType::String));
                p.bindings.insert(field.into(), b);
                if let Some(shown) = &fallback { p.spec.insert(format!("builder_{field}"), shown.clone()); }
                Some(fallback.unwrap_or(format!("[{name}]")))
            }
            ("LOCAL_STATE", _, Some(name), _) if self.state_kind(var).as_deref() == Some("APP_STATE") => {
                let mut b = Binding::new(Source::AppState, &name);
                b.ty = Some(VarType::String);
                p.bindings.insert(field.into(), b);
                Some(fallback.unwrap_or(format!("[{name}]")))
            }
            (_, parameter, state, _) => {
                if matches!(source.trim_end_matches('+'), "FIRESTORE_REQUEST" | "POSTGRES_QUERY" | "SUPABASE_REQUEST") && at(var, "nodeKeyRef.key").is_some() {
                    p.spec.insert(crate::import::flutterflow::action::raw_bind_key(field, VarType::String), serde_json::json!({ "variable": var }).to_string());
                }
                self.report.placeholders += 1;
                let field = var.get("operations").and_then(Value::as_array).and_then(|ops| ops.iter().rev().find_map(|op|
                    text_of(op, "accessDataStructField.fieldIdentifier.name").or_else(|| text_of(op, "accessDocumentField.fieldIdentifier.name"))));
                let user = (source.trim_end_matches('+') == "FIREBASE_AUTH_USER").then(|| text_of(var, "baseVariable.auth.usersDataField.name")
                    .or_else(|| text_of(var, "baseVariable.auth.property").map(|p| words(&p)))).flatten();
                let name = field.or(user).or(parameter).or(state).unwrap_or_else(|| words(&source).to_lowercase());
                Some(fallback.unwrap_or(format!("[{name}]")))
            }
        }
    }

    pub fn node(&mut self, entry: &Value, dir: &str, owner: Option<u64>) -> Option<Node> {
        let key = text_of(entry, "key")?;
        let file = yaml(self.files, &format!("{dir}/id-{key}.yaml")).unwrap_or(Value::Null);
        let ty = text_of(&file, "type").unwrap_or_else(|| key.rsplit_once('_').map(|(t, _)| t.to_string()).unwrap_or_default());
        let slots: &[&str] = if ty == "Expandable" { &[] } else { &["children", "body", "header", "collapsed", "expanded", "front", "back", "content", "title"] };
        let kids: Vec<Node> = slots.iter()
            .filter_map(|slot| entry.get(*slot))
            .flat_map(|v| match v { Value::Array(a) => a.iter().collect::<Vec<_>>(), other => vec![other] })
            .filter_map(|child| self.node(child, dir, owner)).collect();
        self.report.widgets += 1;
        if let Some(name) = text_of(&file, "parameterValues.customWidgetIdentifier.name").or_else(|| text_of(&file, "customWidgetIdentifier.name"))
            .or_else(|| text_of(&file, "parameterValues.customWidgetName")).or_else(|| text_of(&file, "customWidgetName")).filter(|n| !n.is_empty()) {
            let mut n = Node::new(Kind::CustomWidget);
            *n.props.custom_name_mut() = name;
            self.common(&mut n.props, file.get("props").unwrap_or(&Value::Null));
            self.visibility(&mut n.props, file.get("props").unwrap_or(&Value::Null), owner);
            if let Some(Value::Object(passes)) = at(&file, "parameterValues.parameterPasses") {
                let declared = self.custom_widget_parameters(n.props.custom_name());
                let pass_of = |param: &str| -> Option<&Value> {
                    declared.iter().find(|(_, name)| name == param).and_then(|(key, _)| passes.get(key))
                        .or_else(|| passes.values().filter(|pass| text_of(pass, "paramIdentifier.name").as_deref() == Some(param)).last())
                };
                if let Some(pass) = pass_of("dimensions").filter(|pass| at(pass, "widgetProperty.dimensions").is_some())
                    .or_else(|| passes.values().find(|pass| at(pass, "widgetProperty.dimensions").is_some())) { dimensions(&mut n.props, pass, "widgetProperty.dimensions"); }
                let mut names: Vec<String> = declared.iter().map(|(_, name)| name.clone()).collect();
                for pass in passes.values() {
                    if let Some(name) = text_of(pass, "paramIdentifier.name").filter(|name| !names.contains(name)) { names.push(name); }
                }
                for param in names {
                    let Some(pass) = pass_of(&param) else { continue };
                    let theme_colour = text_of(pass, "inputValue.color.themeColor")
                        .or_else(|| text_of(pass, "inputValue.themeColor"))
                        .map(|c| words(&c))
                        .or_else(|| text_of(pass, "inputValue.color.paletteColorName").map(|c| palette_name(&c)));
                    let custom_colour = text_of(pass, "inputValue.color.value")
                        .and_then(|v| v.trim().parse::<u64>().ok())
                        .map(|v| format!("#{:08X}", v as u32));
                    let value = text_of(pass, "inputValue.serializedValue").or_else(|| text_of(pass, "inputValue.translatableText.textValue.inputValue"))
                        .or_else(|| text_of(pass, "inputValue.textValue.inputValue"))
                        .or(theme_colour)
                        .or(custom_colour)
                        .or_else(|| at(pass, "widgetProperty.icon.iconDataValue.inputValue").and_then(icon_value));
                    let value = value.or_else(|| {
                        let var = pass.get("variable").filter(|v| text_of(v, "source").as_deref() == Some("WIDGET_BUILDER"))?;
                        self.widget_builder(var, &file, &param, owner)
                    });
                    let value = value.or_else(|| {
                        let var = pass.get("variable")?;
                        let input = self.passed_variable(var, owner, VarType::String)?;
                        if let Some(b) = input.variable {
                            Some(crate::core::bindings::bound_value(&b))
                        } else if text_of(var, "source").as_deref() == Some("ENUMS") || text_of(var, "source").as_deref() == Some("CONSTANTS") || text_of(var, "source").as_deref() == Some("DESIGN_TOKENS") {
                            Some(input.value)
                        } else {
                            None
                        }
                    });
                    if let Some(value) = value {
                        n.props.custom_args_mut().insert(param, value);
                    } else if let Some(var) = pass.get("variable").filter(|v| {
                        let s = text_of(v, "source").unwrap_or_default();
                        !s.is_empty() && s != "WIDGET_BUILDER"
                    }) {
                        n.props.spec.insert(crate::import::flutterflow::action::raw_custom_arg_key(&param), var.to_string());
                    }
                }
            }
            self.widget_keys.insert(key.clone(), n.id);
            return Some(n);
        }
        if let Some(component) = text_of(&file, "componentClassKeyRef.key") {
            let mut n = Node::new(Kind::ComponentRef);
            *n.props.component_mut() = self.components.get(&component).copied().unwrap_or(0);
            if let Some(name) = text_of(&file, "name") { n.name = name; }
            if let Some(Value::Object(passes)) = at(&file, "parameterValues.parameterPasses") {
                let declared = self.parameters.get(&n.props.component()).cloned().unwrap_or_default();
                for pass in passes.values() {
                    let Some(name) = text_of(pass, "paramIdentifier.name") else { continue };
                    let key = text_of(pass, "paramIdentifier.key").unwrap_or_default();
                    let name = self.parameter_keys.get(&n.props.component()).and_then(|d| d.get(&key)).map(|(n, _)| n.clone()).unwrap_or(name);
                    let theme_colour = text_of(pass, "inputValue.color.themeColor").or_else(|| text_of(pass, "inputValue.themeColor")).map(|c| words(&c));
                    let custom_colour = text_of(pass, "inputValue.color.value").or_else(|| text_of(pass, "inputValue.value")).and_then(|v| argb(&v)).map(|c| format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3]));
                    let value = text_of(pass, "inputValue.serializedValue").or_else(|| text_of(pass, "inputValue.translatableText.textValue.inputValue"))
                        .or_else(|| text_of(pass, "inputValue.textValue.inputValue")).or_else(|| at(pass, "widgetProperty.icon.iconDataValue.inputValue").and_then(icon_value))
                        .or(theme_colour).or(custom_colour);
                    let ty = declared.iter().find(|v| v.name == name).map(|v| v.ty).unwrap_or(VarType::String);
                    let value = if ty == VarType::ImagePath { value.map(|v| self.asset(&v)) } else { value };
                    if let Some(value) = value { n.inspector.component_arguments.insert(name, Input::literal(ty, value)); }
                    else if let Some(var) = pass.get("variable") {
                        let passed = self.passed_variable(var, owner, ty);
                        let has_ops = var.get("operations").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
                        let usable = passed.as_ref().is_some_and(|i| i.variable.is_some() || !has_ops);
                        if usable {
                            if let Some(input) = passed { n.inspector.component_arguments.insert(name, input); }
                        } else if !text_of(var, "source").unwrap_or_default().is_empty() {
                            n.props.spec.insert(crate::import::flutterflow::action::raw_comp_arg_key(&name, ty), var.to_string());
                        }
                    }
                }
                self.common(&mut n.props, file.get("props").unwrap_or(&Value::Null));
            }
            self.visibility(&mut n.props, file.get("props").unwrap_or(&Value::Null), owner);
            if let Some(key) = at(&file, "dynamicComponentKey.uniqueKey") {
                let input = match key.get("functionCall").filter(|call| call.get("stringInterpolation").is_some()) {
                    Some(call) => {
                        let mut b = Binding::new(Source::CombineText, "Text Combination");
                        b.ty = Some(VarType::String);
                        for (i, part) in call.get("values").and_then(Value::as_array).cloned().unwrap_or_default().iter().enumerate() {
                            let input = match part.get("variable") {
                                Some(v) => self.passed_variable(v, owner, VarType::String),
                                None => Some(Input::literal(VarType::String, text_of(part, "inputValue.serializedValue").unwrap_or_default())),
                            };
                            if let Some(input) = input { b.args.insert(format!("text{i}"), input); }
                        }
                        Some(Input { ty: VarType::String, value: String::new(), variable: Some(Box::new(b)) })
                    }
                    None => match key.get("variable") {
                        Some(v) => self.passed_variable(v, owner, VarType::String),
                        None => text_of(key, "inputValue.serializedValue").map(|v| Input::literal(VarType::String, v)),
                    },
                };
                if let Some(input) = input { crate::widget::field::write(&mut n.props, crate::widget::component_ref::UNIQUE_KEY, input); }
            }
            n.children = kids.into_iter().filter(|c| c.kind == Kind::PlaceholderWidget).collect();
            self.widget_keys.insert(key.clone(), n.id);
            return Some(n);
        }
        if ty == "PlaceholderWidget" || ty == "AppBar" {
            if ty == "AppBar" { self.report.widgets -= 1; }
            return match kids.len() {
                0 => Some(Node::new(Kind::Column)),
                1 => kids.into_iter().next(),
                _ => Some(Node::new(Kind::Column).kids(kids)),
            };
        }
        let known = self.kinds.get(ty.as_str()).copied();
        let known = match known {
            Some(Kind::ListTile) if at(&file, "props.listTile.slidable").and_then(Value::as_bool) == Some(true) => Some(Kind::SlidableListTile),
            other => other,
        };
        let mut n = match known {
            Some(kind) => Node::new(kind),
            None => {
                *self.report.unknown.entry(ty.clone()).or_default() += 1;
                let mut boxed = Node::new(Kind::Container).with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Auto; p.padding = [8.0; 4]; *p.radius_mut() = 8.0; });
                boxed.children = vec![Node::new(Kind::Text).with(|p| { *p.text_mut() = ty.clone(); *p.style_mut() = "Label Medium".into(); *p.color_mut() = ColorRef::theme("Secondary Text"); })];
                boxed.children.extend(kids);
                return Some(boxed);
            }
        };
        if let Some(name) = text_of(&file, "name") { n.name = name; }
        let props = file.get("props").cloned().unwrap_or(Value::Null);
        if matches!(n.kind, Kind::MediaDisplay | Kind::VideoPlayer) { n.props.label_mut().clear(); }
        self.apply(&mut n, &props, owner);
        self.apply_declared(&mut n, &props);
        self.apply_more(&mut n, &props, owner);
        self.apply_props(&mut n, &props, owner);
        if n.kind == Kind::Expandable {
            let mut slot = |name: &str, label: &str| {
                let read = entry.get(name).and_then(|v| self.node(v, dir, owner));
                let mut holder = match read {
                    Some(p) if p.kind == Kind::PlaceholderWidget => p,
                    other => { let mut p = Node::new(Kind::PlaceholderWidget); p.children.extend(other); p }
                };
                holder.name = label.into();
                holder
            };
            let header = slot("header", crate::widget::expandable::HEADER);
            if let Some(t) = first_text_node(&header) { *n.props.text_mut() = t.props.text().clone(); }
            n.children = vec![header, slot("collapsed", crate::widget::expandable::COLLAPSED), slot("expanded", crate::widget::expandable::EXPANDED)];
            if let Some(key) = text_of(entry, "key") { self.widget_keys.insert(key, n.id); }
            n.animations = animations(&file);
            animation_options(&file, &mut n.inspector.animation_options);
            return Some(n);
        }
        if !kids.is_empty() || matches!(n.kind, Kind::Column | Kind::Row | Kind::Stack | Kind::ListView | Kind::GridView | Kind::Wrap | Kind::Container) {
            n.children = kids;
        }
        if n.kind == Kind::TabBar {
            for (i, c) in n.children.iter_mut().enumerate() {
                if i % 2 == 1 && c.kind != Kind::PlaceholderWidget {
                    let content = std::mem::replace(c, Node::new(Kind::PlaceholderWidget));
                    c.children = vec![content];
                }
            }
        }
        if n.kind == Kind::ConditionalBuilder {
            let branches: Vec<&Value> = entry.get("children").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
            let shown = branches.iter().position(|b| {
                let file = text_of(b, "key").and_then(|k| yaml(self.files, &format!("{dir}/id-{k}.yaml"))).unwrap_or(Value::Null);
                at(&file, "props.visibility.visibleValue.mostRecentInputValue").and_then(Value::as_bool).unwrap_or(false)
            });
            if let Some(i) = shown.filter(|i| *i > 0) { n.props.spec.insert("cb_show".into(), i.to_string()); }
            let mut shown = vec![];
            let count = n.children.len().saturating_sub(1).max(1);
            for i in 0..count {
                let Some(child) = n.children.get_mut(i) else { break };
                let b = child.props.bindings.remove("visible").or_else(|| {
                    let file = branches.get(i).and_then(|b| text_of(b, "key")).and_then(|k| yaml(self.files, &format!("{dir}/id-{k}.yaml")))?;
                    let mut props = WidgetProps::default();
                    self.visibility(&mut props, file.get("props")?, owner);
                    if let Some(raw) = props.spec.remove(crate::import::flutterflow::action::RAW_VISIBLE) { n.props.spec.insert(format!("{}{i}", crate::import::flutterflow::action::RAW_CONDITION), raw); }
                    props.bindings.remove("visible")
                });
                let b = b.or_else(|| { child.props.spec.remove(crate::import::flutterflow::action::RAW_VISIBLE).map(|raw| { n.props.spec.insert(format!("{}{i}", crate::import::flutterflow::action::RAW_CONDITION), raw); }); None });
                let raw = n.props.spec.contains_key(&format!("{}{i}", crate::import::flutterflow::action::RAW_CONDITION));
                shown.push(b.as_ref().map(|b| if b.shown.is_empty() { "condition".to_string() } else { b.shown.clone() }).unwrap_or_else(|| if raw { "condition".into() } else { String::new() }));
                if let Some(b) = b { n.props.bindings.insert(crate::widget::conditional_builder::condition_key(i), b); }
            }
            *n.props.label_mut() = shown.first().cloned().unwrap_or_default();
            if n.children.len() > 2 { n.props.spec.insert("else_if".into(), shown[1..].join("\n")); }
        }
        self.read_query(&mut n, &file, &key, owner);
        self.query_widgets(&mut n, &file);
        if n.inspector.backend.is_some() { self.queries += 1; }
        if n.inspector.backend.is_some() && file.get("generatorVariable").is_none() && n.children.len() == 1
            && matches!(n.kind, Kind::ListView | Kind::GridView | Kind::Column | Kind::Row | Kind::Wrap)
            && at(&file, "databaseRequest.returnParameter.dataType.listType").is_some() {
            let collection = text_of(&file, "databaseRequest.returnParameter.dataType.subType.collectionIdentifier.name")
                .or_else(|| text_of(&file, "databaseRequest.returnParameter.dataType.subType.tableIdentifier.name")).unwrap_or_default();
            let mut item: String = ty.chars().next().map(|c| c.to_ascii_lowercase()).into_iter().chain(ty.chars().skip(1)).collect();
            item.push_str(&crate::export::codegen::pascal(&collection));
            item.push_str("Record");
            n.props.spec.insert("generator".into(), item);
        }
        if let Some(generator) = file.get("generatorVariable") {
            let name = text_of(generator, "identifier.name").unwrap_or_else(|| "item".into());
            n.props.spec.insert("generator".into(), name.clone());
            let var = generator.get("variable").cloned().unwrap_or(Value::Null);
            if matches!(text_of(&var, "source").as_deref(), Some("FIRESTORE_REQUEST" | "SUPABASE_REQUEST" | "POSTGRES_QUERY" | "SQLITE_QUERY" | "API_CALL" | "ALGOLIA_REQUEST")) {
                n.props.spec.insert("generator_query".into(), "true".into());
            }
            let plain = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
            let state = self.local_name(&var);
            if let (Some(state), true, Some("APP_STATE")) = (state, plain, self.state_kind(&var).as_deref()) {
                let mut b = Binding::new(Source::AppState, &state);
                b.ty = Some(VarType::String);
                n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
            } else if let (Some("FIRESTORE_REQUEST" | "POSTGRES_QUERY"), Some(true)) = (text_of(&var, "source").as_deref(), text_of(&var, "nodeKeyRef.key").map(|k| k == key)) {
                let mut b = Binding::new(Source::BackendQuery, format!("query{}", n.id));
                b.page = Some(n.id);
                b.ty = Some(VarType::Json);
                n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
            } else if let (Some("API_CALL"), Some(query)) = (text_of(&var, "source").as_deref(), text_of(&var, "nodeKeyRef.key")) {
                let mut b = Binding::new(Source::BackendQuery, format!("query@{query}"));
                b.ty = Some(VarType::Json);
                n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
            } else {
                let mut args = BTreeMap::new();
                let code = self.code_of(&var, owner, None, &mut args);
                if let Some(code) = code {
                    args.insert("expression".into(), Input { ty: VarType::String, value: code, variable: None });
                    let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::CODE);
                    b.args = args;
                    b.ty = Some(VarType::Json);
                    b.shown = self.describe_variable(&var).unwrap_or_default();
                    n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: name.clone(), value: Some(b), max_items: 0 });
                } else if !var.is_null() {
                    n.props.spec.insert(crate::import::flutterflow::action::RAW_GENERATOR.into(), var.to_string());
                }
            }
            let id = n.id;
            let generates = n.inspector.dynamic.is_some() || n.props.spec.contains_key(crate::import::flutterflow::action::RAW_GENERATOR);
            let prefix = format!("item@{key}");
            let bind = |b: &mut Binding| {
                if b.source != Source::DynamicItem { return; }
                if let Some(rest) = b.name.strip_prefix(&prefix).filter(|r| r.is_empty() || r.starts_with('.')) {
                    b.name = format!("{name}{rest}");
                    b.page = Some(id);
                } else if b.page.is_none() && b.name.starts_with("item.") {
                    b.name = b.name.replacen("item.", &format!("{name}."), 1);
                    b.page = Some(id);
                }
            };
            for child in n.children.iter_mut() {
                child.walk_mut(&mut |c| {
                    if !generates {
                        let ours = |b: &Binding| b.source == Source::DynamicItem && (b.name.strip_prefix(&prefix).is_some_and(|r| r.is_empty() || r.starts_with('.')) || (b.page.is_none() && b.name.starts_with("item.")));
                        c.props.bindings.retain(|_, b| { let mut uses = false; each_binding(b, &mut |b| uses |= ours(b)); !uses });
                        for (name, input) in c.inspector.component_arguments.iter_mut() {
                            let mut uses = false;
                            if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| uses |= ours(b)); }
                            if uses {
                                input.variable = None;
                                if input.value.is_empty() && input.ty == VarType::String { input.value = format!("[{name}]"); }
                            }
                        }
                        for input in query_inputs(c) {
                            let mut uses = false;
                            if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| uses |= ours(b)); }
                            if uses { input.variable = None; }
                        }
                        for value in c.props.custom_args_mut().values_mut() {
                            let Some(mut b) = crate::core::bindings::bound(value) else { continue };
                            let mut uses = false;
                            each_binding(&mut b, &mut |b| uses |= ours(b));
                            if uses { value.clear(); }
                        }
                        return;
                    }
                    for b in c.props.bindings.values_mut() { each_binding(b, &mut |b| bind(b)); }
                    for value in c.props.custom_args_mut().values_mut() {
                        if let Some(mut b) = crate::core::bindings::bound(value) {
                            each_binding(&mut b, &mut |b| bind(b));
                            *value = crate::core::bindings::bound_value(&b);
                        } else if let Some(mut spec) = value.strip_prefix("{{builder:").and_then(|v| v.strip_suffix("}}")).and_then(|j| serde_json::from_str::<Value>(j).ok()) {
                            if let Some(args) = spec.get_mut("args").and_then(Value::as_object_mut) {
                                let mut changed = false;
                                for v in args.values_mut() {
                                    if let Some(s) = v.as_str() {
                                        if let Some(mut b) = crate::core::bindings::bound(s) {
                                            each_binding(&mut b, &mut |b| bind(b));
                                            *v = Value::String(crate::core::bindings::bound_value(&b));
                                            changed = true;
                                        }
                                    }
                                }
                                if changed { *value = format!("{{{{builder:{spec}}}}}"); }
                            }
                        }
                    }
                    for input in c.inspector.component_arguments.values_mut() {
                        if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| bind(b)); }
                    }
                    if let Some(d) = c.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) {
                        for input in d.args.values_mut() {
                            if let Some(b) = input.variable.as_deref_mut() { bind(b); }
                        }
                    }
                    for input in query_inputs(c) {
                        if let Some(b) = input.variable.as_deref_mut() { each_binding(b, &mut |b| bind(b)); }
                    }
                });
            }
        }
        if let Some(key) = text_of(entry, "key") { self.widget_keys.insert(key, n.id); }
        n.animations = animations(&file);
        animation_options(&file, &mut n.inspector.animation_options);
        Some(n)
    }

    pub fn common(&mut self, p: &mut WidgetProps, v: &Value) {
        if let Some(pad) = v.get("padding").and_then(padding_of) { p.padding = pad; }
        if let Some(r) = v.get("responsiveVisibility") {
            let shown = |k: &str| flag(r, k) != Some(true);
            p.responsive_visibility = crate::export::responsive::Visibility { mobile: shown("phoneHidden"), tablet: shown("tabletHidden"), tablet_landscape: shown("tabletLandscapeHidden"), desktop: shown("desktopHidden") };
        }
        if at(v, "visibility.visibleValue").is_some() { p.spec.insert("conditional_visibility".into(), "1".into()); }
        if at(v, "visibility.visibleValue.variable").is_some() && at(v, "visibility.visibleValue.mostRecentInputValue").and_then(Value::as_bool) == Some(false) {
            let name = text_of(v, "visibility.visibleValue.variable.functionCall.values.0.variable.baseVariable.widgetClass.paramIdentifier.name")
                .or_else(|| text_of(v, "visibility.visibleValue.variable.baseVariable.localState.fieldIdentifier.name"))
                .unwrap_or_else(|| "condition".into());
            p.visible_if = name;
            p.show_in_builder = false;
        }
        match text_of(v, "expanded.expandedType").as_deref() {
            Some("EXPANDED") => p.flex = 1,
            Some("FLEXIBLE") => { p.flex = 1; p.flexible = true; }
            Some("UNEXPANDED") => p.flex = 0,
            _ => {}
        }
        let (ax, ay) = (num(v, "alignment.xValue.inputValue"), num(v, "alignment.yValue.inputValue"));
        if ax.is_some() || ay.is_some() {
            p.spec.insert("align_self".into(), format!("{},{}", ax.unwrap_or(0.0), ay.unwrap_or(0.0)));
        }
        if let Some(o) = num(v, "opacity.opacityValue.inputValue").filter(|o| *o < 1.0) {
            p.opacity.value = Input::literal(VarType::Double, o.to_string());
        }
    }

    pub fn visibility(&mut self, p: &mut WidgetProps, v: &Value, owner: Option<u64>) {
        let Some(value) = at(v, "visibility.visibleValue").filter(|value| value.get("variable").is_some()) else { return };
        let mut args = BTreeMap::new();
        let Some(code) = self.code_of(value, owner, None, &mut args) else { p.spec.insert(crate::import::flutterflow::action::RAW_VISIBLE.into(), value.to_string()); return };
        args.insert("expression".into(), Input { ty: VarType::String, value: code, variable: None });
        let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::CODE);
        b.args = args;
        b.ty = Some(VarType::Boolean);
        b.shown = self.describe_condition(value).unwrap_or_default();
        p.bindings.insert("visible".into(), b);
        p.visible_if.clear();
        p.show_in_builder = value.get("mostRecentInputValue").and_then(Value::as_bool) != Some(false);
        let var = value.get("variable").unwrap_or(&Value::Null);
        if value.get("mostRecentInputValue").is_none() && text_of(var, "source").as_deref() == Some("GLOBAL_PROPERTIES") {
            let property = text_of(var, "baseVariable.globalProperties.property").unwrap_or_default();
            let negated = var.get("operations").and_then(Value::as_array).is_some_and(|o| o.len() == 1 && o[0].get("negate").is_some());
            let dark = match property.as_str() { "IS_DARK_MODE" | "DARK_MODE" => Some(true), "IS_LIGHT_MODE" | "LIGHT_MODE" => Some(false), _ => None };
            if let Some(dark) = dark { p.show_in_builder = dark == negated; }
        }
    }

    pub fn describe_condition(&self, value: &Value) -> Option<String> {
        let var = value.get("variable").unwrap_or(value);
        let Some(call) = var.get("functionCall").filter(|_| text_of(var, "source").as_deref() == Some("FUNCTION_CALL")) else { return self.describe_variable(var) };
        let values = call.get("values").and_then(Value::as_array).cloned().unwrap_or_default();
        if let Some(op) = text_of(call, "combineConditions.operator") {
            let parts: Vec<String> = values.iter().filter_map(|x| self.describe_condition(x)).collect();
            return Some(parts.join(if op == "OR_OP" || op == "OR" { " OR " } else { " AND " }));
        }
        let relation = text_of(call, "condition.relation")?;
        let a = values.first().and_then(|x| self.describe_variable(x)).unwrap_or_default();
        let b = values.get(1).and_then(|x| self.describe_variable(x)).unwrap_or_default();
        Some(match relation.as_str() {
            "EQUAL_TO" => format!("{a} == {b}"), "NOT_EQUAL_TO" => format!("{a} != {b}"),
            "LESS_THAN" => format!("{a} < {b}"), "LESS_THAN_OR_EQUAL_TO" => format!("{a} <= {b}"),
            "GREATER_THAN" => format!("{a} > {b}"), "GREATER_THAN_OR_EQUAL_TO" => format!("{a} >= {b}"),
            "EXISTS_AND_NON_EMPTY" => format!("{a} is set and not empty"), "DOES_NOT_EXIST_OR_IS_EMPTY" => format!("{a} is not set or empty"),
            "IS_TRUE" => format!("{a} is true"), "IS_FALSE" => format!("{a} is false"),
            other => format!("{a} {} {b}", words(other).to_lowercase()),
        })
    }

    pub fn apply(&mut self, n: &mut Node, v: &Value, owner: Option<u64>) {
        let kind = n.kind;
        let p = &mut n.props;
        self.common(p, v);
        self.visibility(p, v, owner);
        match kind {
            Kind::Text => {
                let t = v.get("text").cloned().unwrap_or(Value::Null);
                *p.style_mut() = text_of(&t, "themeStyle").map(|s| theme_style(&s)).unwrap_or_else(|| "Body Medium".into());
                *p.color_mut() = self.style_colours.get(p.style()).cloned().unwrap_or_else(|| ColorRef::theme(Theme::style_default_color(p.style())));
                if let Some(s) = self.text(p, "text", Some(&t), owner) { *p.text_mut() = s; }
                if let Some(c) = colour(&t, "colorValue") { *p.color_mut() = c; } else { self.bind_parameter(p, "color", t.get("colorValue"), owner, VarType::Color); }
                self.bind_conditional_colour(p, "color", t.get("colorValue"), owner);
                if let Some(w) = text_of(&t, "fontWeightValue.inputValue") {
                    let weight = w.trim_start_matches('w').parse::<u32>().unwrap_or(400);
                    *p.bold_mut() = weight == 600;
                    p.button_mut().font_weight = weight as u16;
                    if weight < 600 { p.spec.insert("weight_regular".into(), "1".into()); }
                    if weight != 600 && weight != 400 { p.button_mut().font_weight = weight as u16; }
                }
                if text_of(&t, "themeStyle").as_deref() == Some("CUSTOM") {
                    if let Some(f) = text_of(&t, "fontFamily").filter(|f| !f.is_empty()) { p.button_mut().font_family = f; }
                }
                *p.text_align_mut() = match text_of(&t, "textAlignValue.inputValue").as_deref() { Some("ALIGN_CENTER") => TextAlignment::Center, Some("ALIGN_END") | Some("ALIGN_RIGHT") => TextAlignment::End, Some("ALIGN_JUSTIFY") => TextAlignment::Justify, _ => TextAlignment::Start };
            }
            Kind::Button => {
                let b = v.get("button").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "text", b.get("text"), owner) { *p.text_mut() = s; }
                match text_of(&b, "text.themeStyle") { Some(style) => *p.style_mut() = theme_style(&style), None => { *p.style_mut() = "Body Medium".into(); *p.bold_mut() = false; } }
                self.bind_conditional_colour(p, "color", at(&b, "text.colorValue"), owner);
                self.bind_conditional_colour(p, "fill", b.get("fillColorValue"), owner);
                if let Some(r) = radius(&b, "borderRadius") { *p.radius_mut() = r; }
                if let Some(icon) = icon_name(&b, "iconValue.inputValue") { *p.icon_mut() = icon; }
                else if self.bind_parameter(p, "icon", b.get("iconValue"), owner, VarType::String) {
                    if let Some(name) = at(&b, "iconValue.variable.uiBuilderValue.icon.iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                }
                if let Some(w) = text_of(&b, "text.fontWeightValue.inputValue") { p.button_mut().font_weight = w.trim_start_matches('w').parse().unwrap_or(0); }
                if colour(&b, "fillColorValue").is_none() { self.bind_parameter(p, "fill", b.get("fillColorValue"), owner, VarType::Color); }
                if let Some(o) = v.get("padding").and_then(padding_of).filter(|o| *o != [0.0; 4]) {
                    p.spec.insert("outer_padding".into(), o.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
                }
                p.padding = b.get("innerPadding").and_then(padding_of).unwrap_or([16.0, 0.0, 16.0, 0.0]);
                dimensions(p, &b, "dimensions");
            }
            Kind::Container => {
                let c = v.get("container").cloned().unwrap_or(Value::Null);
                *p.fill_mut() = colour(&c, "boxDecoration.colorValue").unwrap_or(ColorRef::None);
                if *p.fill() == ColorRef::None { self.bind_parameter(p, "fill", at(&c, "boxDecoration.colorValue"), owner, VarType::Color); }
                self.bind_conditional_colour(p, "fill", at(&c, "boxDecoration.colorValue"), owner);
                if let Some(b) = colour(&c, "boxDecoration.borderColorValue").or_else(|| colour(&c, "boxDecoration.border.colorValue")) { *p.border_color_mut() = b; }
                if let Some(w) = num(&c, "boxDecoration.border.widthValue.inputValue") { *p.border_width_mut() = w; }
                if let Some(blur) = num(&c, "boxDecoration.boxShadow.blurRadiusValue.inputValue").filter(|b| *b > 0.0) {
                    p.container_mut().box_shadow = true;
                    *p.elevation_mut() = p.elevation().max(blur / 3.0);
                    let e = p.elevation() as f64;
                    p.spec.insert("shadow_blur".into(), crate::render::shaders::dart_double(e * 3.0));
                    p.spec.insert("shadow_dy".into(), crate::render::shaders::dart_double(e));
                }
                if let Some(path) = text_of(&c, "boxDecoration.image.pathValue.inputValue")
                    .or_else(|| text_of(&c, "boxDecoration.image.pathValue.variable.uiBuilderValue.serializedValue"))
                    .or_else(|| text_of(&c, "boxDecoration.image.pathValue.variable.defaultValue.serializedValue"))
                    .or_else(|| text_of(&c, "boxDecoration.image.pathValue.mostRecentInputValue")).filter(|v| !v.trim().is_empty()) {
                    p.container_mut().background_image = self.asset(&path);
                    if let Some(fit) = text_of(&c, "boxDecoration.image.fit").and_then(|f| f.strip_prefix("FF_BOX_FIT_").map(str::to_lowercase)) {
                        let fit = match fit.as_str() { "fit_width" => "fitWidth".to_string(), "fit_height" => "fitHeight".to_string(), "scale_down" => "scaleDown".to_string(), f => f.to_string() };
                        p.spec.insert("bg_fit".into(), fit);
                    }
                }
                if let Some(w) = num(&c, "boxDecoration.borderWidthValue.inputValue") { *p.border_width_mut() = w; }
                if let Some(r) = radius(&c, "boxDecoration.borderRadius") { *p.radius_mut() = r; }
                if text_of(&c, "boxDecoration.boxShape").as_deref() == Some("FF_BOX_SHAPE_CIRCLE") { *p.radius_mut() = 999.0; }
                p.width_mode = SizeMode::Auto;
                p.height_mode = SizeMode::Auto;
                dimensions(p, &c, "dimensions");
                let (cx, cy) = (num(&c, "childAlignment.xValue.inputValue"), num(&c, "childAlignment.yValue.inputValue"));
                if cx.is_some() || cy.is_some() || at(&c, "childAlignment").is_some_and(|a| a.as_object().is_some_and(|o| !o.is_empty())) {
                    let (x, y) = (cx.unwrap_or(0.0), cy.unwrap_or(0.0));
                    *p.align_mut() = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
                    p.spec.insert("child_align".into(), "set".into());
                }
                else {
                    *p.align_mut() = Align9 { x: -1, y: -1 };
                    p.spec.insert("fill_child".into(), "1".into());
                }
            }
            Kind::Column | Kind::Row => {
                let c = v.get(if kind == Kind::Row { "row" } else { "column" }).cloned().unwrap_or(Value::Null);
                if let Some(m) = text_of(&c, "mainAxisAlignmentValue.inputValue").or_else(|| text_of(&c, "mainAxisAlignment")) { *p.main_axis_mut() = main_axis(&m); }
                *p.cross_axis_mut() = text_of(&c, "crossAxisAlignmentValue.inputValue").or_else(|| text_of(&c, "crossAxisAlignment")).map(|x| cross_axis(&x)).unwrap_or(CrossAxis::Center);
                if at(&c, "minSizeValue.inputValue").and_then(Value::as_bool) == Some(true) {
                    crate::widget::field::set_value(&mut n.props, "mainAxisSize", "min");
                }
            }
            Kind::Stack => {
                let s = v.get("stack").cloned().unwrap_or(Value::Null);
                dimensions(p, &s, "dimensions");
                let (sx, sy) = (num(&s, "childAlignment.xValue.inputValue"), num(&s, "childAlignment.yValue.inputValue"));
                if sx.is_some() || sy.is_some() {
                    let (x, y) = (sx.unwrap_or(0.0), sy.unwrap_or(0.0));
                    *p.align_mut() = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
                }
            }
            Kind::Icon => {
                let i = v.get("icon").cloned().unwrap_or(Value::Null);
                if let Some(name) = at(&i, "iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                if let Some(c) = colour(&i, "colorValue") { *p.color_mut() = c; } else { self.bind_parameter(p, "color", i.get("colorValue"), owner, VarType::Color); }
                self.bind_conditional_colour(p, "color", i.get("colorValue"), owner);
                if self.bind_parameter(p, "icon", Some(&i), owner, VarType::String) {
                    if let Some(name) = at(&i, "variable.uiBuilderValue.icon.iconDataValue.inputValue").and_then(icon_value) { *p.icon_mut() = name; }
                    *p.color_mut() = colour(&i, "variable.uiBuilderValue.icon.colorValue").unwrap_or_else(|| ColorRef::theme("Primary Text"));
                }
            }
            Kind::IconButton => {
                let i = v.get("iconButton").cloned().unwrap_or(Value::Null);
                *p.fill_mut() = colour(&i, "fillColorValue").unwrap_or(ColorRef::None);
            }
            Kind::Image | Kind::CircleImage => {
                p.image_path_mut().clear();
                let i = v.get("image").cloned().unwrap_or(Value::Null);
                if let Some(path) = text_of(&i, "pathValue.inputValue") { *p.image_path_mut() = self.asset(&path); }
                else {
                    let parameter_field = text_of(&i, "pathValue.variable.source").as_deref() == Some("WIDGET_CLASS_PARAMETER")
                        && i.pointer("/pathValue/variable/operations").and_then(Value::as_array).is_some_and(|o| !o.is_empty());
                    if parameter_field || !self.bind_parameter(p, "image_path", i.get("pathValue"), owner, VarType::ImagePath) {
                        if let Some(value) = i.get("pathValue").filter(|v| v.get("variable").is_some()) {
                            p.spec.insert(crate::import::flutterflow::action::raw_bind_key("image_path", VarType::ImagePath), value.to_string());
                        }
                    }
                    match ["pathValue.variable.uiBuilderValue.serializedValue", "pathValue.variable.defaultValue.serializedValue", "pathValue.mostRecentInputValue"].iter()
                        .find_map(|k| text_of(&i, k).filter(|v| !v.trim().is_empty())) {
                        Some(shown) => { p.spec.insert("builder_image".into(), self.asset(&shown)); }
                        None => { p.spec.insert("image_unset".into(), "1".into()); }
                    }
                }
                dimensions(p, &i, "dimensions");
                if let Some(r) = radius(&i, "borderRadius") { *p.radius_mut() = r; }
                *p.image_fit_mut() = match text_of(&i, "fit").as_deref() {
                    Some("FF_BOX_FIT_CONTAIN") => ImageFit::Contain, Some("FF_BOX_FIT_FILL") => ImageFit::Fill, Some("FF_BOX_FIT_FIT_WIDTH") => ImageFit::FitWidth,
                    Some("FF_BOX_FIT_FIT_HEIGHT") => ImageFit::FitHeight, Some("FF_BOX_FIT_NONE") => ImageFit::None, Some("FF_BOX_FIT_SCALE_DOWN") => ImageFit::ScaleDown,
                    _ => ImageFit::Cover,
                };
            }
            Kind::TextField => {
                let t = v.get("textField").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "label", at(&t, "inputDecoration.labelText"), owner) { *p.label_mut() = s; }
                if let Some(s) = self.text(p, "hint", at(&t, "inputDecoration.hintText"), owner) { *p.hint_mut() = s; }
            }
            Kind::ListView => {
                let l = v.get("listView").cloned().unwrap_or(Value::Null);
                match text_of(&l, "dragMode").as_deref() {
                    Some(m) if m.contains("ENTIRE") => p.list_view_mut().drag_handle = crate::core::model::DragHandle::EntireItem,
                    Some(m) if m.contains("CUSTOM") => p.list_view_mut().drag_handle = crate::core::model::DragHandle::Custom,
                    Some(_) => p.list_view_mut().drag_handle = crate::core::model::DragHandle::Default,
                    None => {}
                }
                if text_of(&l, "axis").as_deref() == Some("FF_AXIS_HORIZONTAL") {
                    crate::widget::field::set_value(&mut n.props, "scrollDirection", "horizontal");
                }
                for (key, path) in [("shrinkWrap", "shrinkWrapValue.inputValue"), ("primary", "primary"), ("reverse", "reverseValue.inputValue")] {
                    if let Some(on) = flag(&l, path) { crate::widget::field::set_value(&mut n.props, key, on.to_string()); }
                }
            }
            Kind::GridView => {
                let g = v.get("gridView").cloned().unwrap_or(Value::Null);
                if let Some(c) = num(&g, "crossAxisCountValue.inputValue").or_else(|| text_of(&g, "crossAxisCountValue.variable.uiBuilderValue.serializedValue").and_then(|v| v.parse().ok())) { *p.columns_mut() = c as u32; }
            }
            Kind::Divider => {
                let d = v.get("divider").cloned().unwrap_or(Value::Null);
                if let Some(t) = num(&d, "thicknessValue.inputValue") { *p.border_width_mut() = t; p.height = t; }
                if let Some(h) = num(&d, "heightValue.inputValue").filter(|h| h.is_finite() && *h >= 0.0) { p.height = h; }
                if let Some(w) = num(&d, "widthValue.inputValue").filter(|w| w.is_finite() && *w > 0.0) { p.form_mut().line_width = Some(w); }
                match text_of(&d, "lineStyle").as_deref() {
                    Some("DASHED") => { p.spec.insert("line_style".into(), "Dashed".into()); }
                    Some("DOTTED") => { p.spec.insert("line_style".into(), "Dotted".into()); }
                    Some("DASHDOTTED") => { p.spec.insert("line_style".into(), "Dash Dotted".into()); }
                    _ => {}
                }
            }
            Kind::Card => {
                let c = v.get("card").cloned().unwrap_or(Value::Null);
                if let Some(r) = radius(&c, "borderRadius") { *p.radius_mut() = r; }
            }
            Kind::RichTextSpan => {
                let t = at(v, "richTextSpan.textSpan").cloned().unwrap_or(Value::Null);
                if let Some(style) = text_of(&t, "themeStyle") { *p.style_mut() = theme_style(&style); }
                if let Some(s) = self.text(p, "text", Some(&t), owner) { *p.text_mut() = s; }
                if let Some(w) = text_of(&t, "fontWeightValue.inputValue") {
                    let weight = w.trim_start_matches('w').parse::<u32>().unwrap_or(400);
                    *p.bold_mut() = weight == 700;
                    if weight < 600 { p.spec.insert("weight_regular".into(), "1".into()); }
                    if weight != 700 && weight != 400 { p.button_mut().font_weight = weight as u16; }
                }
            }
            Kind::RichText => { if let Some(style) = text_of(v, "richText.textStyle.themeStyle") { *p.style_mut() = theme_style(&style); } }
            Kind::Wrap => {
                let w = v.get("wrap").cloned().unwrap_or(Value::Null);
                let alignment = |name: &str| match name {
                    "wrap_start" => Some("Start"), "wrap_end" => Some("End"), "wrap_center" => Some("Center"),
                    "wrap_space_between" => Some("Space Between"), "wrap_space_around" => Some("Space Around"), "wrap_space_evenly" => Some("Space Evenly"), _ => None,
                };
                if let Some(a) = text_of(&w, "childAlignment").as_deref().and_then(alignment) { p.form_mut().wrap_alignment = a.into(); }
                if let Some(a) = text_of(&w, "runAlignment").as_deref().and_then(alignment) { p.form_mut().run_alignment = a.into(); }
                match text_of(&w, "crossAxisAlignment").as_deref() {
                    Some("wrap_cross_start") => p.form_mut().wrap_cross = "Start".into(),
                    Some("wrap_cross_end") => p.form_mut().wrap_cross = "End".into(),
                    Some("wrap_cross_center") => p.form_mut().wrap_cross = "Center".into(),
                    _ => {}
                }
                match text_of(&w, "direction").as_deref() { Some("FF_AXIS_HORIZONTAL") => p.form_mut().wrap_vertical = false, Some("FF_AXIS_VERTICAL") => p.form_mut().wrap_vertical = true, _ => {} }
                match text_of(&w, "verticalDirection").as_deref() { Some("FF_VERTICAL_DIRECTION_DOWN") => p.form_mut().vertical_up = false, Some("FF_VERTICAL_DIRECTION_UP") => p.form_mut().vertical_up = true, _ => {} }
                match text_of(&w, "clipBehavior").as_deref() { Some("FF_CLIP_NONE") => p.form_mut().clip = "No clip".into(), Some("FF_CLIP_ANTI_ALIAS") => p.form_mut().clip = "Anti Alias".into(), _ => {} }
            }
            Kind::Switch => {
                let s = v.get("switchWidget").cloned().unwrap_or(Value::Null);
                if let Some(b) = at(&s, "initialValueValue.variable").and_then(|var| self.passed_variable(var, owner, VarType::Boolean)).and_then(|input| input.variable) {
                    p.bindings.insert("checked".into(), *b);
                }
            }
            Kind::ProgressBar => {
                let b = v.get("progressBar").cloned().unwrap_or(Value::Null);
                if let Some(pct) = num(&b, "percentValue.inputValue").or_else(|| text_of(&b, "percentValue.variable.uiBuilderValue.serializedValue").and_then(|v| v.parse().ok())) { *p.value_mut() = pct; }
                else if at(&b, "percentValue.variable").is_some() {
                    *p.value_mut() = 0.0;
                    self.bind_parameter(p, "value", b.get("percentValue"), owner, VarType::Double);
                }
                *p.circular_mut() = text_of(&b, "shape").as_deref() != Some("Linear");
                if let Some(width) = num(&b, "size.width.pixelsValue.inputValue").filter(|v| v.is_finite()) {
                    if p.circular() { p.form_mut().diameter = width; } else { p.width_mode = SizeMode::Fixed; p.width = width; p.form_mut().diameter = width; }
                }
                if let Some(share) = num(&b, "size.width.percentOfScreenSizeValue.inputValue").filter(|_| !p.circular()) {
                    p.width_mode = SizeMode::Fixed; p.width = share; p.spec.insert("width_unit".into(), "%".into());
                    p.form_mut().diameter = share; p.spec.insert("diameter_unit".into(), "%".into());
                }
                if let Some(thick) = num(&b, "size.height.pixelsValue.inputValue") { p.height = thick; }
                if let Some(style) = text_of(&b, "text.themeStyle") { *p.style_mut() = theme_style(&style); }
                if let Some(s) = self.text(p, "text", b.get("text"), owner) { *p.text_mut() = s; }
            }
            Kind::DropDown => {
                let d = v.get("dropDown").cloned().unwrap_or(Value::Null);
                if let Some(Value::Array(options)) = at(&d, "options") { *p.options_mut() = options.iter().filter_map(|o| text_of(o, "textValue.inputValue").or_else(|| text_of(o, "serializedValue"))).collect(); }
                if let Some(Value::Array(values)) = at(&d, "optionsValues.values") {
                    *p.options_mut() = values.iter().filter_map(|o| text_of(o, "serializedValue").or_else(|| text_of(o, "inputValue"))).collect();
                }
                if let Some(Value::Array(labels)) = at(&d, "optionsLabels.values") {
                    let labels: Vec<String> = labels.iter().map(|o| text_of(o, "translatableText.textValue.inputValue").or_else(|| text_of(o, "textValue.inputValue"))
                        .or_else(|| text_of(o, "serializedValue")).unwrap_or_default().replace('\n', " ")).collect();
                    if !labels.is_empty() {
                        p.spec.insert("option_labels".into(), "true".into());
                        p.spec.insert("option_label_list".into(), labels.join("\n"));
                    }
                }
                if let Some(s) = self.text(p, "hint", d.get("hintText"), owner) { *p.hint_mut() = s; }
                if let Some(Value::Array(cases)) = at(&d, "initialOptionKeyValue.variable.functionCall.conditionalValue.ifConditionalValues") {
                    if flag(&d, "optionsHasKeyValues") == Some(true) {
                        p.spec.insert("initial_label".into(), format!("[If/Then/Else ({} Conditions) Label]", cases.len() + 1));
                    }
                }
                if let Some(c) = colour(&d, "fillColorValue") { *p.fill_mut() = c; }
                dimensions(p, &d, "dimensions");
            }
            Kind::ChoiceChips => {
                let c = v.get("choiceChips").cloned().unwrap_or(Value::Null);
                if let Some(Value::Array(options)) = at(&c, "options") { *p.options_mut() = options.iter().filter_map(|o| text_of(o, "textValue.inputValue").or_else(|| text_of(o, "label.textValue.inputValue"))).collect(); }
            }
            Kind::ListTile | Kind::SlidableListTile => {
                let l = v.get("listTile").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "text", l.get("title"), owner) { *p.text_mut() = s; }
                if let Some(s) = self.text(p, "label", l.get("subtitle"), owner) { *p.label_mut() = s; }
                if let Some(r) = radius(&l, "borderRadius") { *p.radius_mut() = r; }
            }
            Kind::Expandable => {
                let e = v.get("expandable").cloned().unwrap_or(Value::Null);
                let initially = flag(&e, "initiallyExpandedValue.inputValue").unwrap_or(false);
                p.spec.insert("initial".into(), initially.to_string());
                p.spec.insert("view".into(), if initially { "Expanded" } else { "Collapsed" }.into());
                p.spec.insert("header_align".into(), "Start".into());
                dimensions(p, &e, "dimensions");
            }
            Kind::PageView => {
                let pv = v.get("pageView").cloned().unwrap_or(Value::Null);
                dimensions(p, &pv, "dimensions");
                let pv_props = p.page_view_mut();
                let side = |k: &str| num(&pv, &format!("margin.{k}Value.inputValue")).unwrap_or(0.0);
                pv_props.margin = [side("left"), side("top"), side("right"), side("bottom")];
                if let Some(x) = num(&pv, "indicatorOptions.alignment.xValue.inputValue") { pv_props.indicator_x = x; }
                if let Some(y) = num(&pv, "indicatorOptions.alignment.yValue.inputValue") { pv_props.indicator_y = y; }
                if let Some(d) = text_of(&pv, "scrollDirection") { pv_props.vertical = d.contains("VERTICAL"); }
                if let Some(b) = flag(&pv, "indicatorOptions.outline") { pv_props.outline = b; }
                if let Some(pad) = at(&pv, "indicatorOptions.indicatorPadding").and_then(padding_of) { pv_props.indicator_padding = pad; }
            }
            Kind::WebView => {
                let w = v.get("webView").cloned().unwrap_or(Value::Null);
                if let Some(url) = text_of(&w, "urlValue.inputValue").or_else(|| text_of(&w, "url")) { p.spec.insert("url".into(), url.clone()); *p.label_mut() = url; }
                else if let Some(value) = w.get("urlValue").filter(|x| x.get("variable").is_some()) {
                    p.spec.insert(crate::import::flutterflow::action::raw_bind_key("url", VarType::String), value.to_string());
                }
                if let Some(html) = text_of(&w, "htmlValue.inputValue").or_else(|| text_of(&w, "htmlContentValue.inputValue")) { p.spec.insert("html".into(), html); }
                for (key, path) in [("html_on", "loadFromHtml"), ("bypass", "bypassUrl"), ("vertical", "forceVerticalScrolling"), ("horizontal", "forceHorizontalScrolling")] {
                    if let Some(b) = flag(&w, path).or_else(|| flag(&w, &format!("{path}Value.inputValue"))) { p.spec.insert(key.into(), b.to_string()); }
                }
            }
            Kind::LottieAnimation => {
                let l = v.get("lottieAnimation").cloned().unwrap_or(Value::Null);
                if let Some(path) = text_of(&l, "pathValue.inputValue").or_else(|| text_of(&l, "networkPathValue.inputValue")) { let path = self.asset(&path); p.spec.insert("path".into(), path); }
                if text_of(&l, "source").as_deref() == Some("FF_SOURCE_TYPE_ASSET") { p.spec.insert("source".into(), "Asset".into()); }
                if let Some(auto) = l.get("initialAnimationStatusValue").and_then(|v| v.get("inputValue")).and_then(Value::as_bool) { p.spec.insert("auto".into(), auto.to_string()); }
                if let Some(t) = text_of(&l, "animationType") { p.spec.insert("type".into(), if t.ends_with("ONCE") { "Once" } else if t.ends_with("BOOMERANG") { "Boomerang" } else { "Loop" }.into()); }
                if let Some(fit) = text_of(&l, "fit").and_then(|f| f.strip_prefix("FF_BOX_FIT_").map(str::to_string)) {
                    let name: Vec<String> = fit.split('_').map(|w| { let w = w.to_lowercase(); let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect();
                    p.spec.insert("fit".into(), name.join(" "));
                }
                dimensions(p, &l, "dimensions");
                for (axis, key, mode, size) in [("width", "w", p.width_mode, p.width), ("height", "h", p.height_mode, p.height)] {
                    match mode {
                        SizeMode::Fixed => {
                            p.spec.insert(key.into(), size.to_string());
                            if p.spec.get(&format!("{axis}_unit")).is_some_and(|u| u == "%") { p.spec.insert(format!("{key}_unit"), "%".into()); }
                        }
                        SizeMode::Fill => { p.spec.insert(key.into(), "inf".into()); }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn kinds() -> HashMap<&'static str, Kind> {
    let mut map = HashMap::new();
    for category in PALETTE { for k in category.kinds { map.insert(k.label(), *k); } }
    for k in [Kind::Tab, Kind::TabBar, Kind::Container, Kind::Text, Kind::RichTextSpan, Kind::DataTableHeader, Kind::SlidableActionWidget] { map.insert(k.label(), k); }
    for (name, k) in [("Form", Kind::Form), ("RichTextSpan", Kind::RichTextSpan), ("Switch", Kind::Switch), ("ToggleIcon", Kind::ToggleIcon),
        ("GenUIChat", Kind::GenUIChat), ("HtmlView", Kind::HtmlView)] { map.insert(name, k); }
    map
}

pub fn project_from(files: &BTreeMap<String, String>) -> Result<(Project, Report), String> {
    project_from_at(files, None)
}

pub fn project_from_at(files: &BTreeMap<String, String>, archive: Option<&Path>) -> Result<(Project, Report), String> {
    if files.contains_key("fullapp-marketplace.json") {
        return marketplace_project(files);
    }
    read_project(files, archive, false)
}

pub fn marketplace_project(files: &BTreeMap<String, String>) -> Result<(Project, Report), String> {
    marketplace_project_at(files, None)
}

pub fn marketplace_project_at(files: &BTreeMap<String, String>, assets: Option<&Path>) -> Result<(Project, Report), String> {
    let (mut project, report) = read_project_cached(files, None, true, cached_assets(assets))?;
    let item = files.iter().find(|(k, _)| k.ends_with("fullapp-marketplace.json"))
        .and_then(|(_, v)| serde_json::from_str::<Value>(v).ok()).and_then(|v| v.get("item").and_then(Value::as_str).map(str::to_lowercase));
    let namespace = item.map(|id| format!("tl-{id}")).unwrap_or_else(|| project.name.clone());
    crate::run::local_backend::attach(&mut project, &namespace);
    crate::run::local_backend::seed::keep_references(&mut project, files);
    Ok((project, report))
}

pub fn read_project(files: &BTreeMap<String, String>, archive: Option<&Path>, local_marketplace: bool) -> Result<(Project, Report), String> {
    read_project_cached(files, archive, local_marketplace, HashMap::new())
}

pub fn read_project_cached(files: &BTreeMap<String, String>, archive: Option<&Path>, local_marketplace: bool, cached: HashMap<String, String>) -> Result<(Project, Report), String> {
    let prefix = files.keys().find(|k| k.ends_with("app-details.yaml")).map(|k| k.trim_end_matches("app-details.yaml").to_string())
        .ok_or("This archive has no app-details.yaml: it isn't a FlutterFlow \"Download Project YAMLs\" archive.")?;
    let mut files: BTreeMap<String, String> = files.iter().filter_map(|(k, v)| k.strip_prefix(&prefix).map(|k| (k.to_string(), v.clone()))).collect();
    crate::import::flutterflow::query_lists::rewrite(&mut files);
    if crate::import::project_yaml_read::is_fullapp(&files) {
        let mut project = crate::import::project_yaml_read::read(&files)?;
        let mut widgets = 0;
        for root in project.roots().into_iter() { root.walk(&mut |_| widgets += 1); }
        let rewritten = crate::export::codegen::custom_rewrite::upgrade_project(&mut project);
        let report = Report { app_name: project.name.clone(), pages: project.pages.len(), components: project.components.len(), widgets,
            code_rewrites: rewritten.iter().map(|r| (r.name.clone(), r.changes.clone())).collect(), ..Default::default() };
        project.code_rewrites.extend(rewritten);
        return Ok((project, report));
    }
    crate::import::flutterflow::values::resolve(&mut files);
    PALETTE_SEEN.with(|m| m.borrow_mut().clear());
    let details = yaml(&files, "app-details.yaml").unwrap_or(Value::Null);
    let name = text_of(&details, "name").unwrap_or_else(|| "Imported app".into());
    let mut project = project_from_template("Blank", &name);
    let mut reader = Reader { files: &files, components: HashMap::new(), parameters: HashMap::new(), parameter_keys: HashMap::new(), kinds: kinds(), style_colours: HashMap::new(),
        assets: asset_index(archive), fetched: HashMap::new(), page_ids: HashMap::new(), state_keys: HashMap::new(), app_state_names: Default::default(), class_state_names: Default::default(), class_state_keys: HashMap::new(), state_types: HashMap::new(), widget_keys: HashMap::new(), report: Report { app_name: name.clone(), ..Default::default() },
        data_keys: crate::import::flutterflow::data::keys(&files), queries: 0, cached, used: Default::default() };
    let referenced = referenced_assets(&files);
    if !local_marketplace { reader.fetched = fetch_assets(&referenced); }
    else { reader.fetched = referenced.iter().filter_map(|p| Some((p.clone(), reader.cached.get(&asset_reference(p))?.clone()))).collect(); }
    let mut fetched: Vec<(&String, &String)> = reader.fetched.iter().collect();
    fetched.sort();
    for (path, file) in fetched {
        if let Some(name) = path.rsplit('/').next() { reader.assets.insert(name.to_string(), file.clone()); }
    }
    let project_id = archive.and_then(|a| a.file_stem()).map(|s| s.to_string_lossy().split("_yamls").next().unwrap_or("").to_string())
        .filter(|id| referenced.iter().any(|p| p.starts_with(&format!("projects/{id}/"))))
        .or_else(|| {
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for p in &referenced { if let Some(id) = p.split('/').nth(1) { *counts.entry(id).or_default() += 1; } }
            counts.into_iter().max_by_key(|(id, n)| (*n, std::cmp::Reverse(*id))).map(|(id, _)| id.to_string())
        });
    let is_font = |p: &str| { let l = p.to_lowercase(); l.ends_with(".ttf") || l.ends_with(".otf") };
    for path in &referenced {
        if project_id.as_ref().is_some_and(|id| !path.starts_with(&format!("projects/{id}/"))) || is_font(path) { continue; }
        let source = reader.asset(path);
        if !project.assets.contains(&source) { project.assets.push(source); }
    }
    if let (Some(dir), Some(id)) = (archive.and_then(Path::parent), project_id.as_ref()) {
        if let Ok(entries) = std::fs::read_dir(dir.join(format!("{id}_media"))) {
            let mut files: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.is_file() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect();
            files.sort();
            for file in files {
                let source = file.to_string_lossy().to_string();
                if let Some(name) = file.file_name() { reader.assets.entry(name.to_string_lossy().to_string()).or_insert_with(|| source.clone()); }
                let name = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if !project.assets.iter().any(|a| a.rsplit('/').next() == Some(name.as_str())) { project.assets.push(source); }
            }
        }
    }
    for file in crate::import::flutterflow::data::code_export_media(archive, project_id.as_deref()) {
        let (source, name) = (file.to_string_lossy().to_string(), file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        reader.assets.entry(name.clone()).or_insert_with(|| source.clone());
        if !project.assets.iter().any(|a| a.rsplit('/').next() == Some(name.as_str())) { project.assets.push(source); }
    }

    if let Some(Value::Object(scheme)) = yaml(&files, "theme/color-scheme.yaml") {
        let palette: Vec<(String, Value)> = scheme.get("customPaletteColors").and_then(Value::as_array).cloned().unwrap_or_default().into_iter()
            .filter_map(|c| Some((text_of(&c, "paletteColorName")?, c))).collect();
        for (key, v) in scheme.into_iter().filter(|(k, _)| k != "customPaletteColors").chain(palette) {
            let (Some(light), dark) = (text_of(&v, "value").and_then(|s| argb(&s)), text_of(&v, "darkModeColor.value").and_then(|s| argb(&s))) else { continue };
            let colour_name = palette_name(&key);
            match project.theme.colors.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&colour_name)) {
                Some(c) => { c.light = light; c.dark = dark.unwrap_or(light); }
                None => project.theme.colors.push(ThemeColor { name: colour_name, light, dark: dark.unwrap_or(light) }),
            }
        }
    }

    for (path, text) in files.iter().filter(|(k, _)| k.starts_with("data-structs/") && k.ends_with(".yaml")) {
        let Some(v) = crate::editor::data::yaml_edit::to_json(text).ok() else { continue };
        let Some(struct_name) = text_of(&v, "identifier.name") else { continue };
        let fields = v.get("fields").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|f| {
            let name = text_of(f, "identifier.name")?;
            let (ty, structure, list) = declared_type(f.get("dataType").unwrap_or(&Value::Null));
            let default = if ty == VarType::Enum && !list {
                text_of(f, "defaultValue.serializedValue").and_then(|element| {
                    let enum_key = text_of(f, "dataType.subType.enumIdentifier.key")?;
                    yaml(&files, &format!("enums/id-{enum_key}.yaml"))?.get("elements")?.as_array()?.iter()
                        .find(|e| text_of(e, "identifier.key").as_deref() == Some(element.as_str()) || text_of(e, "identifier.name").as_deref() == Some(element.as_str()))
                        .and_then(|e| text_of(e, "identifier.name"))
                }).unwrap_or_default()
            } else { String::new() };
            let mut field = Variable::new(&name, ty, &default);
            field.is_list = list;
            field.data_type = structure;
            Some(field)
        }).collect();
        let _ = path;
        if !project.data_types.iter().any(|d| d.name == struct_name) { project.data_types.push(DataType { name: struct_name, fields, folder: String::new() }); }
    }
    api_calls(&files, &mut project);
    languages(&files, &mut project);
    if let Some(Value::Array(fields)) = yaml(&files, "app-state.yaml").and_then(|v| v.get("fields").cloned()) {
        for f in &fields {
            let Some(name) = text_of(f, "parameter.identifier.name") else { continue };
            let (ty, structure, list) = declared_type(at(f, "parameter.dataType").unwrap_or(&Value::Null));
            let defaults: Vec<String> = f.get("serializedDefaultValue").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            let default = if list && !defaults.is_empty() { serde_json::to_string(&defaults).unwrap_or_default() } else { defaults.into_iter().next().or_else(|| text_of(f, "parameter.defaultValue.serializedValue")).unwrap_or_default() };
            let mut var = Variable::new(&name, ty, &default);
            var.data_type = structure;
            var.is_list = list;
            var.persisted = flag(f, "persisted").unwrap_or(false);
            if let Some(key) = text_of(f, "parameter.identifier.key") { reader.state_keys.insert(key, name.clone()); }
            reader.app_state_names.insert(name.clone());
            if !list { reader.state_types.insert(name.clone(), ty); }
            if !project.app_state.iter().any(|v| v.name == name) { project.app_state.push(var); }
        }
    }

    for (path, text) in files.iter().filter(|(k, _)| (k.starts_with("page/id-") || k.starts_with("component/id-")) && k.ends_with(".yaml") && k.matches('/').count() == 1) {
        let Ok(meta) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        let class = path.split_once("/id-").map(|(_, rest)| rest.trim_end_matches(".yaml").to_string()).unwrap_or_default();
        for f in at(&meta, "classModel.stateFields").and_then(Value::as_array).cloned().unwrap_or_default() {
            if let (Some(key), Some(name)) = (text_of(&f, "parameter.identifier.key"), text_of(&f, "parameter.identifier.name")) {
                let (ty, _, list) = declared_type(at(&f, "parameter.dataType").unwrap_or(&Value::Null));
                if !list { reader.state_types.entry(name.clone()).or_insert(ty); }
                reader.class_state_keys.insert((class.clone(), key.clone()), name.clone());
                reader.class_state_names.insert(name.clone());
                reader.state_keys.entry(key).or_insert(name);
            }
        }
    }

    if let Some(typography) = yaml(&files, "theme.yaml").and_then(|t| t.get("defaultTypography").cloned()) {
        if let Some(f) = text_of(&typography, "primaryFontFamily") { project.theme.heading_font = f; }
        if let Some(f) = text_of(&typography, "secondaryFontFamily") { project.theme.body_font = f; }
        if let Value::Object(styles) = &typography {
            for (key, v) in styles {
                if !v.is_object() { continue; }
                let style_name = camel_words(key);
                let Some(style) = project.theme.styles.iter_mut().find(|t| t.name.eq_ignore_ascii_case(&style_name)) else { continue };
                if let Some(size) = num(v, "fontSizeValue.inputValue") { style.size = size; }
                if let Some(w) = text_of(v, "fontWeightValue.inputValue") { style.bold = w.trim_start_matches('w').parse::<u32>().unwrap_or(400) >= 600; }
                if let Some(c) = colour(v, "colorValue") { reader.style_colours.insert(style.name.clone(), c); }
                if let Some(f) = text_of(v, "fontFamily") {
                    if project.theme.body_font.is_empty() || project.theme.body_font == "Inter" && text_of(&typography, "secondaryFontFamily").is_none() { project.theme.body_font = f.clone(); }
                    if text_of(&typography, "primaryFontFamily").is_none() && (project.theme.heading_font.is_empty() || project.theme.heading_font == "Inter Tight") { project.theme.heading_font = f.clone(); }
                    style.heading_font = f == project.theme.heading_font && f != project.theme.body_font;
                }
            }
        }
    }

    let component_keys: Vec<String> = files.keys().filter_map(|k| k.strip_prefix("component/id-").and_then(|r| r.strip_suffix(".yaml")).filter(|r| !r.contains('/')).map(str::to_string)).collect();
    for key in &component_keys {
        let id = new_id();
        reader.components.insert(key.clone(), id);
        let meta = yaml(&files, &format!("component/id-{key}.yaml")).unwrap_or(Value::Null);
        reader.parameters.insert(id, parameters(&meta, files.get(&format!("component/id-{key}.yaml")).map(String::as_str)));
        if let Some(Value::Object(params)) = meta.get("params") {
            let by_key = params.iter().filter_map(|(k, v)| {
                let name = text_of(v, "identifier.name")?;
                Some((text_of(v, "identifier.key").unwrap_or_else(|| k.clone()), (name, var_type(&text_of(v, "dataType.scalarType").unwrap_or_default()))))
            }).collect();
            reader.parameter_keys.insert(id, by_key);
        }
    }
    let mut components = vec![];
    for key in &component_keys {
        let id = reader.components[key];
        let meta = yaml(&files, &format!("component/id-{key}.yaml")).unwrap_or(Value::Null);
        let outline = yaml(&files, &format!("component/id-{key}/component-widget-tree-outline.yaml")).unwrap_or(Value::Null);
        let dir = format!("component/id-{key}/component-widget-tree-outline/node");
        let Some(mut root) = outline.get("node").and_then(|n| reader.node(n, &dir, Some(id))) else { continue };
        let root_key = outline.get("node").and_then(|n| text_of(n, "key")).unwrap_or_default();
        let dummy = yaml(&files, &format!("{dir}/id-{root_key}.yaml")).and_then(|f| flag(&f, "isDummyRoot")).unwrap_or(false);
        if dummy && root.children.len() == 1 {
            let name = root.name.clone();
            root = root.children.remove(0);
            if root.name.is_empty() { root.name = name; }
        }
        root.inspector.component_parameters = parameters(&meta, files.get(&format!("component/id-{key}.yaml")).map(String::as_str));
        root.inspector.component_state = state_fields(&meta);
        if let Some(d) = text_of(&meta, "description") { root.inspector.description = d; }
        components.push(Component { id, name: text_of(&meta, "name").unwrap_or_else(|| key.clone()), root });
    }

    let page_keys: Vec<String> = files.keys().filter_map(|k| k.strip_prefix("page/id-").and_then(|r| r.strip_suffix(".yaml")).filter(|r| !r.contains('/')).map(str::to_string)).collect();
    let mut pages = vec![];
    let mut page_ids: HashMap<String, u64> = HashMap::new();
    let mut nav_icon_size: Option<f32> = None;
    reader.page_ids = page_keys.iter().map(|k| (k.clone(), crate::core::model::new_id())).collect();
    for key in &page_keys {
        let meta = yaml(&files, &format!("page/id-{key}.yaml")).unwrap_or(Value::Null);
        let outline = yaml(&files, &format!("page/id-{key}/page-widget-tree-outline.yaml")).unwrap_or(Value::Null);
        let dir = format!("page/id-{key}/page-widget-tree-outline/node");
        let page_name = text_of(&meta, "name").unwrap_or_else(|| key.clone());
        let mut page = Page::new(&page_name);
        page.description = text_of(&meta, "description").unwrap_or_default();
        page.params = parameters(&meta, files.get(&format!("page/id-{key}.yaml")).map(String::as_str));
        page.state = state_fields(&meta);
        let scaffold = outline.get("node").cloned().unwrap_or(Value::Null);
        let scaffold_props = yaml(&files, &format!("{dir}/id-{key}.yaml")).and_then(|f| f.get("props").cloned()).unwrap_or(Value::Null);
        if let Some(c) = colour(&scaffold_props, "scaffold.backgroundColorValue") { page.background = c; }
        if flag(&scaffold_props, "scaffold.navBarItem.show") == Some(true) {
            let item = at(&scaffold_props, "scaffold.navBarItem").cloned().unwrap_or(Value::Null);
            if let Some(size) = num(&item, "navIcon.sizeValue.inputValue") { nav_icon_size = Some(size); }
            page.nav_item = Some(NavItem {
                label: text_of(&item, "label.textValue.inputValue").unwrap_or_else(|| page_name.clone()),
                icon: at(&item, "navIcon.iconDataValue.inputValue").and_then(icon_value).unwrap_or_else(|| "home".into()),
            });
            page.nav_style = crate::core::model::NavItemStyle {
                always_show: flag(&item, "alwaysShowNavBar").unwrap_or(false),
                icon_size: num(&item, "navIcon.sizeValue.inputValue"),
                different_active_icon: flag(&item, "differentActiveIcon").unwrap_or(false),
                active_icon: at(&item, "navActiveIcon.iconDataValue.inputValue").and_then(icon_value).unwrap_or_default(),
                active_icon_size: num(&item, "navActiveIcon.sizeValue.inputValue"),
                custom_text_style: flag(&item, "floatingNavBarItem.customTextStyle").unwrap_or(false),
                icon_color: colour(&item, "navIcon.colorValue"),
                active_icon_color: colour(&item, "navActiveIcon.colorValue"),
            };
        }
        let scaffold_flag = |key: &str| flag(&scaffold_props, &format!("scaffold.{key}")).unwrap_or(false);
        if at(&scaffold_props, "scaffold").is_some() {
            page.hide_keyboard_on_tap = scaffold_flag("hideKeyboardOnTap");
            page.disable_android_back_button = scaffold_flag("disableAndroidBackButton");
            page.disable_resize_to_avoid_bottom_inset = scaffold_flag("disableResizeToAvoidBottomInset");
            page.exclude_background_dismiss_from_accessibility = scaffold_flag("excludeBackgroundDismissFromAccessibility");
            page.set_safe_area_enabled(scaffold_flag("safeArea"));
        }
        page.app_bar = match scaffold.get("appBar").and_then(|a| text_of(a, "key")) {
            Some(bar_key) => {
                let bar = yaml(&files, &format!("{dir}/id-{bar_key}.yaml")).and_then(|f| f.get("props").cloned()).unwrap_or(Value::Null);
                let mut app_bar = AppBar { title: String::new(), ..AppBar::default() };
                app_bar.appbar_height = num(&bar, "appBar.height.pixelsValue.inputValue").filter(|h| h.is_finite());
                app_bar.toolbar_height = num(&bar, "appBar.toolbarHeight.pixelsValue.inputValue").filter(|h| h.is_finite());
                if app_bar.appbar_height == Some(0.0) && app_bar.toolbar_height.is_none() { app_bar.toolbar_height = Some(0.0); }
                if let Some(c) = colour(&bar, "appBar.backgroundColorValue") { app_bar.fill = c; }
                if let Some(center) = flag(&bar, "appBar.centerTitleValue.inputValue") { app_bar.center_title = center; }
                if let Some(back) = flag(&bar, "appBar.defaultBackButtonValue.inputValue") { app_bar.back_button = back; }
                if let Some(e) = num(&bar, "appBar.elevationValue.inputValue") { app_bar.elevation = e; }
                if let Some(c) = colour(&bar, "appBar.backButtonColorValue") { app_bar.button_color = c; }
                app_bar.template = text_of(&bar, "appBar.templateType").unwrap_or_default();
                for (key, path) in [("appbar", "appBar.height"), ("toolbar", "appBar.toolbarHeight"), ("expanded", "appBar.expandedHeight")] {
                    if let Some(pct) = num(&bar, &format!("{path}.percentOfScreenSizeValue.inputValue")).filter(|v| v.is_finite()) {
                        crate::editor::property::app_bar::set_height(&mut app_bar, key, Some(pct), false, true);
                    }
                }
                if let Some(c) = flag(&bar, "appBar.isSliver") { app_bar.options.collapsible = c; }
                if let Some(pinned) = flag(&bar, "appBar.pinnedValue.inputValue").or_else(|| flag(&bar, "appBar.pinned")) { app_bar.options.pinned = pinned; }
                if let Some(f) = flag(&bar, "appBar.floating").or_else(|| flag(&bar, "appBar.floatingValue.inputValue")) { app_bar.options.floating = f; }
                if let Some(snap) = flag(&bar, "appBar.snapValue.inputValue").or_else(|| flag(&bar, "appBar.snap")) { app_bar.options.snap = snap; }
                if let Some(h) = num(&bar, "appBar.expandedHeight.pixelsValue.inputValue").filter(|h| h.is_finite()) { app_bar.options.expanded_height = Some(h); }
                if let Some(h) = num(&bar, "appBar.collapsedHeight.pixelsValue.inputValue").filter(|h| h.is_finite()) { app_bar.options.collapsed_height = Some(h); }
                if let Some(f) = flag(&bar, "appBar.titleInFlexibleSpaceBar") { app_bar.options.flexible_space = f; }
                if let Some(pad) = at(&bar, "appBar.titlePadding").and_then(padding_of).filter(|_| app_bar.options.flexible_space) { app_bar.options.title_padding = Some(pad); }
                let outline_text = files.get(&format!("page/id-{key}/page-widget-tree-outline.yaml")).map(String::as_str).unwrap_or("");
                app_bar.after_body = matches!((outline_text.find("\n  body:"), outline_text.find("\n  appBar:")), (Some(b), Some(a)) if b < a);
                let bar_file = yaml(&files, &format!("{dir}/id-{bar_key}.yaml")).unwrap_or(Value::Null);
                let slot_of = |key: &str| -> Option<String> {
                    bar_file.get("childPropertyMap")?.as_object()?.iter()
                        .find(|(_, v)| v.get("keyRefs").and_then(Value::as_array).is_some_and(|refs| refs.iter().any(|r| text_of(r, "key").as_deref() == Some(key))))
                        .map(|(slot, _)| slot.clone())
                };
                let entry = scaffold.get("appBar").cloned().unwrap_or(Value::Null);
                let mut entries: Vec<(String, Value)> = vec![];
                if let Some(t) = entry.get("title") { entries.push(("title".into(), t.clone())); }
                for c in entry.get("children").map(|v| match v { Value::Array(a) => a.clone(), other => vec![other.clone()] }).unwrap_or_default() {
                    let slot = text_of(&c, "key").and_then(|k| slot_of(&k)).unwrap_or_else(|| "actions".into());
                    entries.push((slot, c));
                }
                for (slot, e) in entries {
                    let Some(node) = reader.node(&e, &dir, None) else { continue };
                    match slot.as_str() {
                        "title" => {
                            if let Some(title) = first_text_node(&node) {
                                app_bar.title = title.props.text().clone();
                                app_bar.title_style = title.props.style().clone();
                                if *title.props.color() != ColorRef::None { app_bar.text_color = title.props.color().clone(); }
                            }
                            app_bar.title_widget = Some(Box::new(node));
                        }
                        "leading" => app_bar.leading = Some(Box::new(node)),
                        "background" => {
                            let mut node = node;
                            if node.kind == Kind::PlaceholderWidget && node.name.is_empty() { node.name = crate::editor::property::app_bar::BACKGROUND_NAME.into(); }
                            app_bar.options.background = Some(Box::new(node));
                        }
                        "bottom" => {
                            if app_bar.options.bottom_height.is_none() { app_bar.options.bottom_height = num(&bar, "appBar.bottomHeight.pixelsValue.inputValue").or(Some(crate::editor::property::app_bar::BOTTOM_HEIGHT)); }
                            app_bar.bottom = Some(Box::new(node));
                        }
                        _ => app_bar.actions.push(node),
                    }
                }
                reader.report.widgets += 1;
                Some(app_bar)
            }
            None => None,
        };
        let body = scaffold.get("body").and_then(|b| reader.node(b, &dir, None));
        reader.page_elements(&mut page, &scaffold, &dir);
        page.root = match body {
            Some(mut root) => {
                if root.props.width_mode == SizeMode::Auto { root.props.width_mode = SizeMode::Fill; }
                if root.props.height_mode == SizeMode::Auto && !root.props.scroll().scrollable && matches!(root.kind, Kind::Column | Kind::Row | Kind::Stack | Kind::Container) {
                    root.props.height_mode = SizeMode::Fill;
                }
                root
            }
            None => Node::new(Kind::Column).with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Fill; }),
        };
        if page.root.inspector.backend.is_none() {
            let scaffold_file = yaml(&files, &format!("{dir}/id-{key}.yaml")).unwrap_or(Value::Null);
            if scaffold_file.get("databaseRequest").is_some() {
                reader.read_query(&mut page.root, &scaffold_file, key, None);
                reader.query_widgets(&mut page.root, &scaffold_file);
                if page.root.inspector.backend.is_some() { reader.queries += 1; }
            }
        }
        if let Some(id) = reader.page_ids.get(key) { page.id = *id; }
        page_ids.insert(key.clone(), page.id);
        pages.push(page);
    }
    if !local_marketplace && pages.is_empty() && components.is_empty() { return Err("No pages or components were found in this archive.".into()); }
    reader.report.pages = pages.len();
    reader.report.components = components.len();
    if !pages.is_empty() {
        let home = text_of(&details, "authPageInfo.homePageNodeKeyRef.key").or_else(|| text_of(&details, "initialPageKeyRef.key"));
        project.initial_page = home.and_then(|k| page_ids.get(&k).copied()).unwrap_or(pages[0].id);
        project.pages = pages;
        nav_bar(&mut project, &files, &page_ids);
        if let Some(size) = nav_icon_size.filter(|_| project.show_nav_bar) { crate::core::project_setting::navbar::ICON_SIZE.set(&mut project, size.to_string()); }
    }
    project.components = components;
    custom_code_files(&mut project, &files);
    {
        let keys = reader.data_keys.clone();
        let component_ids = reader.components.clone();
        crate::import::flutterflow::data::enums(&files, &mut project);
        crate::import::flutterflow::data::library_values(&files, &mut project);
        crate::import::flutterflow::data::collections(&files, &mut project);
        crate::import::flutterflow::data::environment(&files, &mut project);
        let asset = |p: &str| reader.asset(p);
        let mut notes = vec![];
        crate::import::flutterflow::data::settings(&files, &mut project, &keys, &page_ids, &asset, &mut notes);
        crate::import::flutterflow::data::action_blocks(&files, &mut project, &keys, &component_ids, &page_ids, &mut |_| (vec![], 0));
        crate::import::flutterflow::data::app_events(&files, &mut project, &keys);
        crate::import::flutterflow::data::rename_structs(&files, &mut project);
        let folders = crate::import::flutterflow::data::folders(&files, &mut project, &page_ids, &component_ids);
        crate::import::flutterflow::data::storyboard(&files, &mut project, &page_ids, &component_ids);
        let functions = crate::import::flutterflow::data::custom_functions(&files, &mut project, &keys);
        let r = &mut reader.report;
        r.data.push(format!("{} action blocks, {} app events, {} backend queries, {folders} folders, {} media files, {functions} custom functions",
            project.action_blocks.len(), project.app_events.len(), reader.queries, project.assets.len()));
        r.data.extend(notes);
    }
    custom_widgets(&mut project, &files);
    if let Some(Value::Array(deps)) = yaml(&files, "custom-code-dependencies.yaml").and_then(|d| d.get("pubspecDependencies").cloned()) {
        let mut rows = crate::core::project_setting::deps::CUSTOM.rows(&project);
        for d in &deps {
            let Some(name) = text_of(d, "name") else { continue };
            if rows.iter().any(|r| r.first() == Some(&name)) { continue; }
            rows.push(vec![name, text_of(d, "version").unwrap_or_default()]);
        }
        crate::core::project_setting::deps::CUSTOM.set_rows(&mut project, &rows);
    }
    if let Some(Value::Array(libraries)) = yaml(&files, "dependencies.yaml").and_then(|d| d.get("dependencies").cloned()) {
        let mut words: Vec<(String, String)> = libraries.iter().filter_map(|l| text_of(l, "name"))
            .filter_map(|name| name.split_whitespace().next().map(|w| (w.to_lowercase(), name.clone()))).filter(|(w, _)| w.len() >= 4).collect();
        words.extend(libraries.iter().filter_map(|l| Some((text_of(l, "projectId")?.replace('-', "_"), text_of(l, "name").unwrap_or_default()))));
        for file in project.custom_code.iter_mut() {
            let library = file.source.lines().filter_map(|l| l.trim_start().strip_prefix("import 'package:")).filter_map(|r| r.split('/').next())
                .find_map(|package| words.iter().find(|(w, _)| package.contains(w.as_str())).map(|(_, name)| (package.to_string(), name.clone())));
            if let Some((package, name)) = library {
                file.exclude = true;
                file.description = format!("Uses package:{package}, the FlutterFlow library \"{name}\", which isn't available outside FlutterFlow: excluded from compilation.");
            }
        }
        loop {
            let excluded: Vec<String> = project.custom_code.iter().filter(|f| f.exclude && f.category == "Actions").map(|f| f.name.clone()).collect();
            let mut changed = false;
            for file in project.custom_code.iter_mut().filter(|f| !f.exclude) {
                if let Some(called) = excluded.iter().find(|n| file.source.contains(&format!("{n}("))) {
                    file.exclude = true;
                    file.description = format!("Calls {called}, which is excluded from compilation: excluded too.");
                    changed = true;
                }
            }
            if !changed { break; }
        }
    }
    if let Some(Value::Array(fields)) = yaml(&files, "app-constants.yaml").and_then(|v| v.get("fields").cloned()) {
        for f in &fields {
            let Some(name) = text_of(f, "parameter.identifier.name") else { continue };
            let (ty, structure, list) = declared_type(at(f, "parameter.dataType").unwrap_or(&Value::Null));
            let value = match f.get("serializedValue") {
                Some(Value::Array(items)) if list => serde_json::to_string(&items.iter().filter_map(|i| i.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default(),
                Some(Value::Array(items)) => items.first().and_then(Value::as_str).unwrap_or_default().to_string(),
                Some(v) => v.as_str().map(str::to_string).unwrap_or_default(),
                None => String::new(),
            };
            let mut var = Variable::new(&name, ty, &value);
            var.data_type = structure;
            var.is_list = list;
            if !project.constants.iter().any(|v| v.name == name) { project.constants.push(var); }
        }
    }
    crate::import::flutterflow::data::walkthroughs(&files, &mut project, &reader.page_ids, &reader.components, &reader.widget_keys);
    let keys = crate::import::flutterflow::action::Keys { pages: &reader.page_ids, components: &reader.components, widgets: &reader.widget_keys, state: &reader.state_keys };
    let actions = crate::import::flutterflow::action::import(&mut project, &files, &keys);
    reader.report.actions = actions.actions;
    reader.report.actions_skipped = actions.left_out;
    reader.report.action_values_unread = actions.values_unread;
    reader.report.action_notes = actions.notes;
    reader.report.action_triggers = actions.by_trigger;
    reader.report.action_kinds = actions.by_kind;
    reader.report.action_skips = actions.left_out_by;
    let mut orphans = std::collections::HashSet::new();
    for (path, text) in files.iter().filter(|(p, _)| p.starts_with("page/") && p.ends_with("/page-widget-tree-outline.yaml")) {
        let _ = path;
        let Ok(outline) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        for c in outline.pointer("/node/children").and_then(Value::as_array).cloned().unwrap_or_default() {
            let ty = text_of(&c, "key").and_then(|k| k.rsplit_once('_').map(|(t, _)| t.to_string())).unwrap_or_default();
            if matches!(ty.as_str(), "Drawer" | "EndDrawer" | "FloatingActionButton") { continue; }
            fn keys(v: &Value, out: &mut std::collections::HashSet<String>) {
                match v {
                    Value::Object(o) => { if let Some(Value::String(k)) = o.get("key") { out.insert(k.clone()); } o.values().for_each(|x| keys(x, out)) }
                    Value::Array(a) => a.iter().for_each(|x| keys(x, out)),
                    _ => {}
                }
            }
            keys(&c, &mut orphans);
        }
    }
    for path in files.keys().filter(|p| (p.starts_with("page/") || p.starts_with("component/")) && p.contains("/node/id-") && p.ends_with(".yaml") && !p.contains("/trigger_actions/")) {
        let key = path.rsplit("/id-").next().unwrap_or_default().trim_end_matches(".yaml");
        let ty = key.split('_').next().unwrap_or(key);
        if matches!(ty, "Scaffold" | "AppBar" | "Drawer" | "EndDrawer" | "FloatingActionButton" | "PlaceholderWidget") || orphans.contains(key) { continue; }
        if path.starts_with("component/") && path.split('/').nth(1).is_some_and(|c| c == format!("id-{key}")) { continue; }
        let placed = reader.widget_keys.get(key).is_some_and(|id| crate::studio::find_node(&project, *id).is_some());
        if !placed { *reader.report.unplaced.entry(ty.to_string()).or_default() += 1; }
    }
    palette_leftovers(&mut project);
    reader.report.widget_keys = reader.widget_keys.iter().map(|(k, v)| (k.clone(), *v)).collect();
    reader.report.page_keys = reader.page_ids.iter().map(|(k, v)| (k.clone(), *v)).collect();
    icon_fonts(&mut project, &files, &reader.assets, &|p| reader.asset(p));
    custom_fonts(&mut project, &files, &|p| reader.asset(p));
    for file in reader.used.take() {
        let lower = file.to_lowercase();
        if !project.assets.contains(&file) && !lower.ends_with(".ttf") && !lower.ends_with(".otf") { project.assets.push(file); }
    }
    text_fonts(&mut project, &reader.assets);
    let rewritten = crate::export::codegen::custom_rewrite::upgrade_project(&mut project);
    reader.report.code_rewrites = rewritten.iter().map(|r| (r.name.clone(), r.changes.clone())).collect();
    project.code_rewrites = rewritten;
    let mut other = project.clone();
    other.package_name.clear();
    let needed = crate::setting::project_setup::dependency::model::detected_dependencies(&other);
    while needed.iter().any(|d| d.name == project.package_name) { project.package_name.push_str("_app"); }
    Ok((project, reader.report))
}

pub fn code_file_name(def: &Value) -> Option<String> {
    let name = text_of(def, "identifier.name")?.trim().trim_start_matches('/').to_string();
    if name.is_empty() { return None; }
    Some(if name.ends_with(".dart") { name } else { format!("{name}.dart") })
}

pub fn custom_code_files(project: &mut Project, files: &BTreeMap<String, String>) {
    let defs: Vec<&String> = files.keys().filter(|k| k.starts_with("custom-code-files/id-") && k.ends_with(".yaml") && k.matches('/').count() == 1).collect();
    for path in defs {
        let Some(def) = yaml(files, path) else { continue };
        let Some(name) = code_file_name(&def) else { continue };
        if project.custom_code.iter().any(|f| f.category == crate::editor::data::sources::CODE_FILES && f.name == name) { continue; }
        project.custom_code.push(crate::editor::data::sources::SourceFile {
            name,
            category: crate::editor::data::sources::CODE_FILES.into(),
            source: text_of(&def, "code").unwrap_or_default(),
            return_type: "void".into(),
            include_context: false,
            ..Default::default()
        });
    }
}

pub fn custom_widgets(project: &mut Project, files: &BTreeMap<String, String>) {
    for (folder, category, file) in [("custom-widgets", "Widgets", "widget-code.dart"), ("custom-actions", "Actions", "action-code.dart")] {
    let defs: Vec<String> = files.keys().filter(|k| k.starts_with(&format!("{folder}/id-")) && k.ends_with(".yaml") && k.matches('/').count() == 1).cloned().collect();
    for path in defs {
        let Some(def) = yaml(files, &path) else { continue };
        let Some(name) = text_of(&def, "identifier.name") else { continue };
        if project.custom_code.iter().any(|f| f.category == category && f.name == name) { continue; }
        let code = files.get(&format!("{}/{file}", path.trim_end_matches(".yaml"))).cloned().unwrap_or_default();
        let mut uses = String::new();
        if code.contains("FFAppState") { uses.push_str("import '/app_state.dart';\n"); }
        if code.contains("FFAppConstants") { uses.push_str("import '/app_constants.dart';\n"); }
        let action_names: Vec<String> = files.keys().filter(|k| k.starts_with("custom-actions/id-") && k.ends_with(".yaml") && k.matches('/').count() == 1)
            .filter_map(|k| yaml(files, k)).filter_map(|d| text_of(&d, "identifier.name")).collect();
        if category == "Widgets" && !code.contains("custom_code/actions/index.dart") && action_names.iter().any(|a| code.contains(&format!("{a}("))) {
            uses.push_str("import '/custom_code/actions/index.dart';\n");
        }
        for dt in &project.data_types {
            if code.contains(&format!("{}Struct", crate::export::codegen::pascal(&dt.name))) {
                uses.push_str(&format!("import '/backend/schema/structs/{}_struct.dart';\n", crate::export::codegen::snake(&dt.name)));
            }
        }
        let code = if code.contains("package:flutter/material.dart") { format!("{uses}{code}") } else {
            let header = crate::editor::code::custom::original_template(&crate::export::codegen::Names::FLUTTERFLOW, category);
            let header = header.split("\n\n").next().unwrap_or("").to_string();
            format!("{header}\n{uses}\n{code}")
        };
        let mut parameters = vec![];
        if let Some(Value::Array(params)) = def.get("parameters").or_else(|| def.get("arguments")) {
            for p in params {
                let scalar = text_of(p, "dataType.scalarType").unwrap_or_default();
                let icon = scalar == "WidgetProperty" && text_of(p, "dataType.subType.widgetPropertyType").as_deref() == Some("ICON");
                if scalar == "WidgetProperty" && !icon { continue; }
                let structure = (scalar == "DataStruct" || text_of(p, "dataType.listType.scalarType").as_deref() == Some("DataStruct"))
                    .then(|| text_of(p, "dataType.subType.dataStructIdentifier.name")).flatten().map(|n| format!("{}Struct", crate::export::codegen::pascal(&n)));
                let enum_name = (scalar == "Enum" || text_of(p, "dataType.listType.scalarType").as_deref() == Some("Enum"))
                    .then(|| text_of(p, "dataType.subType.enumIdentifier.name")).flatten().map(|n| crate::export::codegen::pascal(&n));
                let ty = match scalar.as_str() { _ if icon => "Icon", _ if structure.is_some() => structure.as_deref().unwrap_or("dynamic"), _ if enum_name.is_some() => enum_name.as_deref().unwrap_or("dynamic"), "Integer" => "int", "Double" => "double", "Boolean" => "bool", "Color" => "Color", "DateTime" => "DateTime", "String" | "ImagePath" | "VideoPath" | "AudioPath" => "String", "Action" if category == "Widgets" => "Action", _ => "dynamic" };
                parameters.push(crate::editor::code::custom::Parameter {
                    name: text_of(p, "identifier.name").unwrap_or_default(),
                    ty: ty.into(),
                    is_list: ty != "Action" && at(p, "dataType.listType").is_some(),
                    nullable: flag(p, "dataType.nonNullable") != Some(true),
                });
            }
        }
        let include_context = flag(&def, "includeContext").unwrap_or(false);
        project.custom_code.push(crate::editor::data::sources::SourceFile { name, category: category.into(), source: code, parameters, include_context, ..Default::default() });
    }
    }
}

pub fn animations(file: &Value) -> Vec<Animation> {
    let Some(Value::Array(groups)) = file.get("animations") else { return vec![] };
    let mut out = vec![];
    for g in groups {
        let trigger = match text_of(g, "trigger").as_deref() { Some("ON_PAGE_LOAD") => AnimTrigger::OnPageLoad, _ => AnimTrigger::OnActionTrigger };
        let Some(Value::Array(effects)) = g.get("effects") else { continue };
        for e in effects {
            let (effect, key, fields): (Effect, &str, &[(&str, &str)]) = match () {
                _ if e.get("fade").is_some() => (Effect::Fade, "fade", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("slide").is_some() => (Effect::Slide, "slide", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("move").is_some() => (Effect::Slide, "move", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("scale").is_some() => (Effect::Scale, "scale", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("shake").is_some() => (Effect::Shake, "shake", &[("hz", "hz"), ("offsetDx", "offsetX"), ("offsetDy", "offsetY"), ("rotationDegrees", "rotation")]),
                _ if e.get("blur").is_some() => (Effect::Blur, "blur", &[("beginDx", "beginX"), ("beginDy", "beginY"), ("endDx", "endX"), ("endDy", "endY")]),
                _ if e.get("rotate").is_some() => (Effect::Rotate, "rotate", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("saturate").is_some() => (Effect::Saturate, "saturate", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("tint").is_some() => (Effect::Tint, "tint", &[("begin", "begin"), ("end", "end")]),
                _ if e.get("tilt").is_some() => (Effect::Tilt, "tilt", &[("beginHorizontal", "beginX"), ("beginVertical", "beginY"), ("endHorizontal", "endX"), ("endVertical", "endY")]),
                _ if e.get("shimmer").is_some() => (Effect::Shimmer, "shimmer", &[("angleDegrees", "angle")]),
                _ if e.get("flip").is_some() => (Effect::Flip, "flip", &[("begin", "begin"), ("end", "end")]),
                _ => continue,
            };
            let mut a = crate::editor::property::inspector::new_animation(effect, trigger);
            let ms = |path: &str| text_of(e, path).and_then(|v| v.parse::<f32>().ok());
            if let Some(d) = ms("delay.inputValue.serializedValue") { a.delay_ms = d.max(0.0) as u32; }
            if let Some(d) = ms("duration.inputValue.serializedValue") { a.duration_ms = d.max(0.0) as u32; }
            if let Some(c) = text_of(e, "curve").filter(|c| !c.is_empty() && c != "CURVE_UNDEFINED") { a.settings.curve = words(&c); }
            let effect_values = e.get(key).cloned().unwrap_or(Value::Null);
            for (from, to) in fields {
                let v = text_of(&effect_values, &format!("{from}.inputValue.serializedValue")).or_else(|| num(&effect_values, &format!("{from}.inputValue")).map(|x| x.to_string()))
                    .or_else(|| num(&effect_values, from).map(|x| x.to_string()));
                if let Some(v) = v.filter(|v| v.trim().parse::<f64>().is_ok()) { a.settings.values.insert((*to).into(), Input::literal(VarType::Double, v.trim())); }
            }
            if matches!(effect, Effect::Tint | Effect::Shimmer) {
                let input = match colour(&effect_values, "color") {
                    Some(ColorRef::Custom(v)) => Some(Input::literal(VarType::Color, format!("#{:02X}{:02X}{:02X}{:02X}", v[3], v[0], v[1], v[2]))),
                    Some(ColorRef::Theme(name)) => {
                        let mut b = Binding::new(Source::DesignToken, format!("color:{name}"));
                        b.ty = Some(VarType::Color);
                        Some(Input { ty: VarType::Color, value: String::new(), variable: Some(Box::new(b)) })
                    }
                    _ => None,
                };
                if let Some(input) = input { a.settings.values.insert("color".into(), input); }
            }
            out.push(a);
        }
    }
    out
}

pub fn animation_options(file: &Value, options: &mut [crate::editor::property::inspector::AnimationOptions; 2]) {
    let Some(Value::Array(groups)) = file.get("animations") else { return };
    for g in groups {
        let i = usize::from(text_of(g, "trigger").as_deref() != Some("ON_PAGE_LOAD"));
        let o = &mut options[i];
        if let Some(b) = flag(g, "loop") { o.looping = b; }
        if let Some(b) = flag(g, "reverse") { o.reverse = b; }
        if let Some(b) = flag(g, "hideBeforeAnimating") { o.hide_before = b; }
        if let Some(b) = flag(g, "useSameInterval") { o.apply_same = b; }
        if let Some(b) = flag(g, "applyInitialState") { o.apply_initial = b; }
    }
}

pub fn icon_fonts(project: &mut Project, files: &BTreeMap<String, String>, assets: &HashMap<String, String>, asset: &dyn Fn(&str) -> String) {
    let mut fonts: BTreeMap<String, String> = crate::core::project_setting::theme::ICON_FONTS.load(project);
    let mut rows = crate::core::project_setting::theme::ICONS.rows(project);
    for family in yaml(files, "theme.yaml").and_then(|t| t.get("customIconFamilys").and_then(Value::as_array).cloned()).unwrap_or_default() {
        let Some(name) = text_of(&family, "familyName").filter(|n| !n.trim().is_empty()) else { continue };
        if let Some(file) = text_of(&family, "iconFilePath").map(|p| asset(&p)).filter(|f| !f.starts_with("http") && Path::new(f).is_file()) {
            fonts.entry(name.clone()).or_insert(file);
        }
        for icon in family.get("icons").and_then(Value::as_array).cloned().unwrap_or_default() {
            let (Some(icon_name), Some(code)) = (text_of(&icon, "iconName"), num(&icon, "codePoint")) else { continue };
            let row = vec![icon_name, name.clone(), format!("{:x}", code as u32)];
            if !rows.contains(&row) { rows.push(row); }
        }
    }
    let mut families = std::collections::BTreeSet::new();
    for root in project.roots() {
        root.walk(&mut |n: &Node| if let Some(rest) = n.props.icon().strip_prefix("custom:") { families.insert(rest.split(':').next().unwrap_or("").to_string()); });
    }
    for f in families {
        if fonts.contains_key(&f) { continue; }
        if let Some(path) = [".ttf", ".otf"].iter().find_map(|ext| assets.get(&format!("{f}{ext}")).cloned()) { fonts.insert(f, path); }
    }
    if !fonts.is_empty() { crate::core::project_setting::theme::ICON_FONTS.store(project, &fonts); }
    if !rows.is_empty() { crate::core::project_setting::theme::ICONS.set_rows(project, &rows); }
}

pub fn custom_fonts(project: &mut Project, files: &BTreeMap<String, String>, asset: &dyn Fn(&str) -> String) {
    let Some(Value::Array(fonts)) = yaml(files, "theme.yaml").and_then(|t| t.get("customFonts").cloned()) else { return };
    let mut out: BTreeMap<String, Vec<String>> = crate::core::project_setting::theme::TEXT_FONTS.load(project);
    for font in &fonts {
        let Some(family) = text_of(font, "fontFamily") else { continue };
        let weighted: Vec<(u32, bool, String)> = font.get("fontFileData").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|f| {
            let file = asset(&text_of(f, "fontFilePath")?);
            (!file.starts_with("http") && Path::new(&file).is_file()).then(|| (text_of(f, "weight").and_then(|w| w.trim_start_matches('w').parse().ok()).unwrap_or(400), flag(f, "italic").unwrap_or(false), file))
        }).filter(|(_, italic, _)| !italic).collect();
        let nearest = |target: u32| weighted.iter().min_by_key(|(w, _, _)| (*w as i64 - target as i64).abs()).map(|(_, _, f)| f.clone());
        if let (Some(regular), Some(bold)) = (nearest(400), nearest(700)) { out.insert(family, vec![regular, bold]); }
    }
    if !out.is_empty() { crate::core::project_setting::theme::TEXT_FONTS.store(project, &out); }
}

pub fn text_fonts(project: &mut Project, assets: &HashMap<String, String>) {
    let mut fonts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for family in [&project.theme.heading_font, &project.theme.body_font] {
        if family.is_empty() || fonts.contains_key(family) || crate::core::project_setting::theme::TEXT_FONTS.raw(project).is_some_and(|t| t.contains(&format!("\"{family}\""))) { continue; }
        let file = family.replace(' ', "");
        let find = |weights: &[&str]| weights.iter().find_map(|w| [".ttf", ".otf"].iter().find_map(|e| assets.get(&format!("{file}-{w}{e}")).cloned()));
        if let Some(regular) = find(&["Regular", "Medium"]) {
            let bold = find(&["SemiBold", "Bold"]).unwrap_or_else(|| regular.clone());
            fonts.insert(family.clone(), vec![regular, bold]);
        }
    }
    if !fonts.is_empty() {
        let mut all: BTreeMap<String, Vec<String>> = crate::core::project_setting::theme::TEXT_FONTS.load(project);
        all.extend(fonts);
        crate::core::project_setting::theme::TEXT_FONTS.store(project, &all);
    }
}

pub fn nav_bar(project: &mut Project, files: &BTreeMap<String, String>, page_ids: &HashMap<String, u64>) {
    let Some(bar) = yaml(files, "nav-bar.yaml") else { return };
    project.show_nav_bar = flag(&bar, "show").unwrap_or(false);
    let hex = |project: &Project, v: Option<&Value>| -> Option<String> {
        let v = v?;
        let c = match text_of(v, "themeColor").map(|n| words(&n)).or_else(|| text_of(v, "paletteColorName").map(|n| palette_name(&n))) {
            Some(name) => project.theme.color(&name, false),
            None => argb(&text_of(v, "value")?)?,
        };
        Some(format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]))
    };
    let style = match text_of(&bar, "navBarType").as_deref() {
        Some("FLOATING_NAV_BAR") => "Floating Nav Bar",
        Some("GOOGLE_NAV_BAR") => "Google Nav Bar",
        _ => "Flutter Default Nav Bar",
    };
    if style == "Floating Nav Bar" {
        for (k, v) in [(&crate::core::project_setting::navbar::MARGIN, "0,0"), (&crate::core::project_setting::navbar::RADIUS, "8"), (&crate::core::project_setting::navbar::BUTTON_RADIUS, "8"), (crate::core::project_setting::navbar::HEIGHT.key(), "77")] { k.set(project, v); }
        if let Some(pad) = num(&bar, "floatingNavBarSettings.itemPadding.topValue.inputValue") { crate::core::project_setting::navbar::BUTTON_MARGIN.set(project, pad.to_string()); }
    }
    crate::core::project_setting::navbar::STYLE.set(project, style);
    let colours = [(crate::core::project_setting::navbar::BACKGROUND, bar.get("backgroundColor")), (crate::core::project_setting::navbar::SELECTED, bar.get("selectedIconColor")),
        (crate::core::project_setting::navbar::UNSELECTED, bar.get("unselectedIconColor")), (crate::core::project_setting::navbar::INDICATOR, at(&bar, "floatingNavBarSettings.selectedBackgroundColor"))];
    let colours: Vec<(&crate::core::project_setting::Key, String)> = colours.iter().filter_map(|(k, v)| hex(project, *v).map(|h| (k, h))).collect();
    for (k, h) in colours { k.set(project, h); }
    if !crate::core::project_setting::navbar::SELECTED.is_set(project) {
        let c = project.theme.color("Primary", false);
        crate::core::project_setting::navbar::SELECTED.set(project, format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]));
    }
    for (key, field) in [(crate::core::project_setting::navbar::LABELS_SELECTED, "showSelectedLabels"), (crate::core::project_setting::navbar::LABELS_UNSELECTED, "showUnselectedLabels")] {
        if let Some(on) = flag(&bar, field) { key.set(project, on); }
    }
    if let Some(Value::Array(order)) = bar.get("pageKeyRefOrder") {
        let ids: Vec<u64> = order.iter().filter_map(|e| text_of(e, "key")).filter_map(|k| page_ids.get(&k).copied()).collect();
        crate::core::project_setting::navbar::ORDER.store(project, &ids);
    }
}

pub fn first_text_node(n: &Node) -> Option<&Node> {
    if n.kind == Kind::Text && !n.props.text().is_empty() { return Some(n); }
    n.children.iter().find_map(first_text_node)
}

pub mod action;
pub mod data;
pub mod query_lists;
pub mod values;
