//! Dart expressions of values: colours, theme styles, strings, icons, insets, sizes, literals of the variable types,
//! and the statement of an App State list update.

use super::*;

/// A colour: the theme's (`context.appColors.primary`, lot 4c), its value, or none.
pub(crate) fn color(c: &ColorRef) -> String {
    match c {
        ColorRef::Theme(name) => theme_color(name),
        ColorRef::Custom(v) => format!("Color(0x{:02X}{:02X}{:02X}{:02X})", v[3], v[0], v[1], v[2]),
        ColorRef::None => "Colors.transparent".into(),
    }
}

/// Dart Curves for a curve label of the specs (None for "Unset").
pub(crate) fn curve_dart(label: &str) -> Option<&'static str> {
    Some(match label {
        "Linear" => "Curves.linear", "Ease" => "Curves.ease", "Ease In" => "Curves.easeIn", "Ease Out" => "Curves.easeOut",
        "Ease In Out" => "Curves.easeInOut", "Fast Out Slow In" => "Curves.fastOutSlowIn", "Bounce In" => "Curves.bounceIn",
        "Bounce Out" => "Curves.bounceOut", "Elastic In" => "Curves.elasticIn", "Elastic Out" => "Curves.elasticOut",
        _ => return None,
    })
}

/// MainAxisAlignment names for the six alignment labels.
pub(crate) fn main_axis_name(label: &str) -> &'static str {
    match label { "Center" => "center", "End" => "end", "Space Evenly" => "spaceEvenly", "Space Around" => "spaceAround", "Space Between" => "spaceBetween", _ => "start" }
}

/// BoxFit names for the specs' fit labels.
pub(crate) fn fit_dart(label: &str) -> &'static str {
    match label { "Contain" => "contain", "Fill" => "fill", "Fit Width" => "fitWidth", "Fit Height" => "fitHeight", "None" => "none", "Scale Down" => "scaleDown", _ => "cover" }
}

/// A text style of the theme: `context.appTextStyles.bodyMedium` (lot 4c, codegen::theme).
pub(crate) fn style(name: &str) -> String {
    format!("context.{}.{}", super::theme::STYLES_GETTER, camel(name))
}

/// A colour of the theme: `context.appColors.primary` (lot 4c, codegen::theme).
pub(crate) fn theme_color(name: &str) -> String {
    format!("context.{}.{}", super::theme::COLORS_GETTER, camel(name))
}

pub fn dart_str(s: &str) -> String {
    // {{var}} becomes the app state's var
    let mut out = String::from("'");
    let mut rest = s;
    while let Some(i) = rest.find("{{") {
        out.push_str(&esc(&rest[..i]));
        if let Some(j) = rest[i..].find("}}") {
            let key = rest[i + 2..i + j].trim();
            out.push_str(&format!("${{{}}}", app_state_value(&camel(key))));
            rest = &rest[i + j + 2..];
        } else {
            out.push_str(&esc(&rest[i..]));
            rest = "";
        }
    }
    out.push_str(&esc(rest));
    out.push('\'');
    out
}

pub(crate) fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r")
}

pub(crate) fn icon(name: &str) -> String {
    crate::editor::property::icon_picker::dart(name)
}

pub(crate) fn edge(p: &[f32; 4]) -> String {
    if p.iter().all(|v| *v == p[0]) {
        format!("EdgeInsets.all({:.1})", p[0])
    } else {
        format!("EdgeInsetsDirectional.fromSTEB({:.1}, {:.1}, {:.1}, {:.1})", p[0], p[1], p[2], p[3])
    }
}

/// A double as Dart reads it, not rounded: `0.25`, `2.0`.
pub(crate) fn dart_f32(v: f32) -> String {
    if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") }
}

pub(crate) fn dim(mode: SizeMode, v: f32) -> Option<String> {
    match mode {
        SizeMode::Auto => None,
        SizeMode::Fixed => Some(format!("{v:.1}")),
        SizeMode::Fill => Some("double.infinity".into()),
    }
}

pub(super) fn literal(ty: VarType, v: &str) -> String {
    match ty {
        VarType::String | VarType::ImagePath | VarType::Enum => format!("'{}'", esc(v)),
        VarType::Integer => v.trim().parse::<i64>().unwrap_or(0).to_string(),
        VarType::Double => format!("{:.1}", v.trim().parse::<f64>().unwrap_or(0.0)),
        VarType::Boolean => (v.trim() == "true").to_string(),
        VarType::Color => "Color(0xFF000000)".into(),
        VarType::DateTime => "DateTime.now()".into(),
        VarType::DataType | VarType::CustomClass | VarType::Action => "null".into(),
        VarType::LatLng => {
            let parts: Vec<f64> = v.split(',').filter_map(|s| s.trim().parse::<f64>().ok()).filter(|f| f.is_finite()).collect();
            match parts.as_slice() { [lat, lng] => format!("LatLng({lat:?}, {lng:?})"), _ => "LatLng(0.0, 0.0)".into() }
        }
        // An empty child slot (_generateChildSlotParamsCode 0x188e10).
        VarType::ChildWidget => "const SizedBox.shrink()".into(),
        VarType::VideoPath | VarType::AudioPath => format!("'{}'", esc(v)),
        VarType::TimestampRange | VarType::DocumentReference | VarType::Document | VarType::Json | VarType::GooglePlace
            | VarType::SqliteRow | VarType::UploadedFile | VarType::CustomEnum | VarType::BuiltInEnum => "null".into(),
    }
}

/// The value Update App State sets (Set, Increment, Decrement): a text with `{{name}}` in it interpolates the variable
/// (a widget's value, an action input…), a number or boolean given as a whole `{{name}}` is that variable; else the
/// literal of the variable's type.
pub(super) fn state_value(project: &Project, ty: VarType, value: &str) -> String {
    let text = matches!(ty, VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath | VarType::Enum);
    // A value set from a variable source is its value, whatever the type.
    if crate::core::bindings::bound(value).is_some() { return crate::editor::code::custom::value_dart(value.trim(), &Default::default(), project); }
    let reference = value.trim().strip_prefix("{{").and_then(|r| r.strip_suffix("}}")).is_some_and(|r| !r.contains("{{") && !r.starts_with("fn:"));
    match (text, value.contains("{{")) {
        (true, true) => crate::editor::code::custom::string_dart(value, project),
        (false, true) if reference && matches!(ty, VarType::Integer | VarType::Double | VarType::Boolean) => crate::editor::code::custom::value_dart(value.trim(), &Default::default(), project),
        _ => literal(ty, value),
    }
}

/// An app state list operation (Update App State's Add to List, Remove from List, Remove from Index, Insert at
/// Index, Update Item at Index, Clear List): the list copied, changed and assigned back, so that its setter saves a
/// persisted variable. A value or index `{{name}}` is that variable (or action input), a function value its call; a
/// variable that isn't a list (an error of the project) gets a comment.
pub(crate) fn list_update_dart(project: &Project, variable: &str, op: StateOp, value: &str, index: &str) -> String {
    let Some(var) = project.app_state.iter().find(|x| x.name == variable).filter(|x| x.is_list) else {
        return format!("// Update App State: {} needs a list variable", op.label());
    };
    let target = app_state_target(&camel(variable));
    let reference = |s: &str| s.trim().strip_prefix("{{").and_then(|r| r.strip_suffix("}}")).is_some_and(|r| !r.contains("{{") && !r.starts_with("fn:"));
    let item = if let Some(function) = crate::editor::code::custom::decode(value) {
        crate::editor::code::custom::function_dart(&function, project)
    } else if reference(value) {
        crate::editor::code::custom::value_dart(value.trim(), &Default::default(), project)
    } else if matches!(var.ty, VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath) {
        crate::editor::code::custom::string_dart(value, project)
    } else {
        literal(var.ty, value)
    };
    let at = if reference(index) {
        crate::editor::code::custom::value_dart(index.trim(), &Default::default(), project)
    } else {
        index.trim().parse::<i64>().unwrap_or(0).to_string()
    };
    match op {
        StateOp::AddToList => format!("{target} = {target}.toList()..add({item});"),
        StateOp::RemoveFromList => format!("{target} = {target}.toList()..remove({item});"),
        StateOp::RemoveAtIndex => format!("{target} = {target}.toList()..removeAt({at});"),
        StateOp::InsertAtIndex => format!("{target} = {target}.toList()..insert({at}, {item});"),
        StateOp::SetAtIndex => format!("{target} = {target}.toList()..[{at}] = {item};"),
        StateOp::ClearList => format!("{target} = [];"),
        _ => format!("// Update App State: {} isn't a list operation", op.label()),
    }
}

pub(crate) fn state_literal(ty: VarType, value: &str) -> String {
    match ty {
        VarType::Double => {
            let value = value.trim().parse::<f64>().ok().filter(|value| value.is_finite()).unwrap_or(0.0);
            format!("{value:?}")
        }
        VarType::Color => {
            let hex = value.trim().trim_start_matches('#').trim_start_matches("0x");
            let hex = if hex.len() == 6 { format!("FF{hex}") } else { hex.into() };
            let color = u32::from_str_radix(&hex, 16).unwrap_or(0xFF000000);
            format!("Color(0x{color:08X})")
        }
        VarType::DateTime if !value.is_empty() => format!("(DateTime.tryParse({}) ?? DateTime.now())", crate::localization::dart_string(value)),
        VarType::DataType if serde_json::from_str::<serde_json::Value>(value).is_ok() => format!("jsonDecode({})", crate::localization::dart_string(value)),
        _ => literal(ty, value),
    }
}

pub(crate) fn list_literal(ty: VarType, value: &str) -> String {
    let items: Vec<serde_json::Value> = serde_json::from_str(value).unwrap_or_default();
    format!("<{}>[{}]", ty.dart(), items.iter().map(|v| state_literal(ty, &crate::editor::property::inspector::json_text(v))).collect::<Vec<_>>().join(", "))
}
