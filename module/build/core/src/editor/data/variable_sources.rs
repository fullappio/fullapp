//! Set from Variable sources, configured values and export support.
//! Rules: original 7.2.41 random_data module, recorded in evidence/variable-sources-deep.
use crate::core::{bindings::{Argument, Binding, Choice, Input, Source}, model::*};
use std::collections::BTreeMap;

// Original 7.2.41 random date fallback, 0x1058014 / PP+0x3a968.
pub const RANDOM_DATE_MAX_EPOCH_SECONDS: i64 = 1735689600;

pub fn arg(key: &str, label: &str, ty: VarType, default: &str) -> Argument {
    Argument { key: key.into(), label: label.into(), ty, default: default.into(), options: vec![] }
}
pub fn options(key: &str, label: &str, values: &[&str]) -> Argument {
    let mut a = arg(key, label, VarType::String, values[0]);
    a.options = values.iter().map(|s| (*s).into()).collect(); a
}
pub fn configured(source: Source, name: &str, ty: VarType, parameters: Vec<Argument>) -> Choice {
    let mut c = Choice::new(source, name, ty);
    for a in &parameters { c.binding.args.insert(a.key.clone(), Input::literal(a.ty, &a.default)); }
    c.parameters = parameters; c
}
pub fn default_value(ty: VarType) -> &'static str {
    match ty { VarType::Boolean => "false", VarType::Double | VarType::Integer => "0", VarType::Color => "#000000", _ => "" }
}

pub fn extend_choices(project: &Project, root: Option<&Node>, out: &mut Vec<Choice>) {
    use VarType::*;
    // These sources have the property's return type, chosen when opened.
    for source in [Source::Responsive, Source::Conditional, Source::InlineFunction, Source::CustomExpression, Source::CombineText] {
        out.push(Choice::new(source, source.label(), if source == Source::CombineText { String } else { DataType }));
    }
    for v in &project.design_tokens { let mut c = Choice::new(Source::DesignToken, &v.name, v.ty); c.is_list = v.is_list; out.push(c); }
    for color in &project.theme.colors { let mut c = Choice::new(Source::DesignToken, format!("Colors / {}", color.name), Color); c.binding.name = format!("color:{}", color.name); out.push(c); }
    for style in &project.theme.styles { let mut c = Choice::new(Source::DesignToken, format!("Typography / {} / Font Size", style.name), Double); c.binding.name = format!("font:{}", style.name); out.push(c); }
    for (label, ty) in [
        ("Is User Logged In", Boolean), ("Current Time", DateTime), ("Current Device Location", DataType),
        ("Link To Current Page", String), ("Current Route Path", String), ("Current Route Stack", String),
        ("Fraction of Screen Width", Double), ("Fraction of Screen Height", Double), ("Screen Width", Double), ("Screen Height", Double),
        ("Is Android", Boolean), ("Is iOS", Boolean), ("Is Web", Boolean), ("Is Debug Mode", Boolean),
        ("Is Dark Mode", Boolean), ("Is Light Mode", Boolean), ("Is On-Screen Keyboard Visible", Boolean), ("Current Environment", String),
    ] {
        let parameters = if label.starts_with("Fraction") { vec![arg("fraction", "Fraction", Double, "0.5")] } else { vec![] };
        let mut c = configured(Source::Global, label, ty, parameters);
        c.is_list = label == "Current Route Stack";
        if label == "Is User Logged In" && !crate::core::project_setting::auth::ENABLED.on(project) {
            c.available = false; c.hint = "Enable Authentication in App Settings.".into();
        }
        if label == "Current Device Location" { c.hint = "Requires location permission on the running device.".into(); }
        out.push(c);
    }
    // Custom authentication's session (the values its Log In action keeps).
    if custom_auth(project) {
        for (label, ty) in [("Auth Token", String), ("Auth Refresh Token", String), ("Auth Token Expiry", DateTime), ("Auth User ID", String)] {
            out.push(configured(Source::Global, label, ty, vec![]));
        }
        out.push(configured(Source::Global, "Auth User Data", DataType, vec![arg("field", "Field", String, "")]));
    }
    if let Some(root) = root { widget_choices(root, out); }
    for f in project.custom_code.iter().filter(|f| f.category == "Functions") {
        let ty = VarType::ALL.into_iter().find(|ty| ty.dart() == f.return_type).unwrap_or(DataType);
        let mut c = configured(Source::CustomFunction, &f.name, ty, f.parameters.iter().map(|p| {
            let ty = VarType::ALL.into_iter().find(|ty| ty.dart() == p.ty).unwrap_or(DataType);
            arg(&p.name, &format!("{} ({}){}", p.name, crate::editor::code::custom::ty(&p.ty, p.is_list, p.nullable), if p.nullable { " · optional" } else { "" }), ty,
                if p.is_list { "[]" } else if p.nullable { "null" } else { default_value(ty) })
        }).collect());
        c.is_list = f.return_list;
        c.available = crate::editor::data::sources::source_error(f, &project.custom_code).is_none();
        c.hint = crate::editor::data::sources::source_error(f, &project.custom_code).unwrap_or("").into();
        out.push(c);
    }
    // Original FFRevenueCatVariable_VariableType: six defined values.
    for (name, ty, list) in [("Current Offering", DataType, false), ("All Offerings", DataType, false),
        ("Active Entitlement IDs", String, true), ("Customer Info", DataType, false),
        ("Original App User ID", String, false), ("Has Active Subscription", Boolean, false)] {
        let mut c = Choice::new(Source::RevenueCat, name, ty); c.is_list = list;
        c.binding.ty = Some(ty);
        c.available = crate::core::project_setting::revenuecat::ENABLED.on(project);
        c.hint = if c.available { "Read from RevenueCat on the running app; no subscription data is fabricated in the canvas." } else { "Enable and configure RevenueCat in App Settings." }.into();
        out.push(c);
    }
    out.push(Choice::new(Source::Internationalization, "Current Language Code", String));
    for (name, ty, parameters) in [
        // Selecting a type follows the original type-change callback 0x205d728.
        ("Random Integer", Integer, vec![arg("min", "Min", Integer, "0"), arg("max", "Max", Integer, "1000")]),
        ("Random Double", Double, vec![arg("min", "Min", Double, "0"), arg("max", "Max", Double, "1000")]),
        ("Random String", String, vec![arg("min_length", "Min Length", Integer, "1"), arg("max_length", "Max Length", Integer, "10"),
            arg("lowercase", "Lowercase Characters", Boolean, "true"), arg("uppercase", "Uppercase Characters", Boolean, "false"), arg("digits", "Digits", Boolean, "false")]),
        ("Random Date", DateTime, vec![]),
        ("Random Color", Color, vec![]),
    ] { out.push(configured(Source::Random, name, ty, parameters)); }
    // randomDataOptions (0x1204a4c) puts these two types under SAMPLE_DATA.
    out.push(configured(Source::Sample, "Name", String, vec![options("name_type", "Name Type", &["First and Last Name", "First Name", "Last Name"])]));
    out.push(configured(Source::Sample, "Image", ImagePath, vec![arg("width", "Width", Integer, "200"), arg("height", "Height", Integer, "200")]));
    for v in &project.remote_config {
        let mut c = Choice::new(Source::RemoteConfig, &v.name, v.ty);
        c.available = crate::core::project_setting::firebase::REMOTE_CONFIG.on(project);
        c.hint = "Uses the configured in-app default until Firebase provides a value.".into(); out.push(c);
    }
}

pub fn value_type(kind: Kind) -> Option<VarType> {
    crate::widget::value(kind).map(|v| v.ty)
}

/// An action reading a widget's value (FlutterFlow's Widget State in an action's value): `{{widget:57}}` in a value,
/// `widget:57` as a condition's left side, 57 being the widget's id (the agent's Dart may give its name instead: the
/// reader writes the id).
pub const WIDGET_REF: &str = "widget:";

/// The widget an action's value names (`widget:57` → `57`), if it is one.
pub fn widget_ref(key: &str) -> Option<&str> {
    key.trim().strip_prefix(WIDGET_REF).map(str::trim)
}

/// The Dart of a widget's value read by an action: the page's or component's `_values`, as a Widget State binding
/// reads it, typed as the widget's value (a Slider's a double…), in parentheses (it goes in conditions and texts).
pub fn widget_value_dart(id: &str, project: &Project) -> String {
    let mut b = Binding::new(Source::WidgetState, id);
    b.ty = Some(node(project, id.parse().unwrap_or(0)).map(|n| widget_type(n.kind)).unwrap_or(VarType::String));
    format!("({})", dart(&b, project))
}

pub fn widget_choices(n: &Node, out: &mut Vec<Choice>) {
    use VarType::*;
    if let Some(ty) = value_type(n.kind) {
        let mut c = Choice::new(Source::WidgetState, n.display_name(), ty);
        c.binding.ty = Some(ty);
        c.is_list = n.kind == Kind::ChoiceChips;
        c.binding.name = n.id.to_string(); c.binding.page = Some(n.id); out.push(c);
    }
    // A list's scroll values (ListViewCodeGen.stateVariables 0x4907fc); the visible items only
    // on a list that can scroll by item (scrollTargetSupportsItemBranch 0x4094d0).
    if n.kind == Kind::ListView {
        for (label, state, ty, list) in LIST_VALUES {
            if ITEM_STATES.contains(&state) && !crate::action::supports_item_branch(n) {
                continue;
            }
            let mut c = Choice::new(Source::WidgetState, format!("{} {label}", n.display_name()), ty);
            c.binding.ty = Some(ty);
            c.is_list = list;
            c.binding.name = format!("{}:{state}", n.id);
            c.binding.page = Some(n.id);
            out.push(c);
        }
    }
    // A paginated data table's values (PaginatedDataTableCodeGen.stateVariables 0x490ffc).
    if n.kind == Kind::PaginatedDataTable {
        for (label, state, ty, list) in TABLE_VALUES {
            let mut c = Choice::new(Source::WidgetState, format!("{} {label}", n.display_name()), ty);
            c.binding.ty = Some(ty);
            c.is_list = list;
            c.binding.name = format!("{}:{state}", n.id);
            c.binding.page = Some(n.id);
            out.push(c);
        }
    }
    if matches!(n.kind, Kind::TextField | Kind::PinCode) {
        let mut c = Choice::new(Source::WidgetFocus, n.display_name(), Boolean);
        c.binding.ty = Some(Boolean);
        c.binding.name = n.id.to_string(); c.binding.page = Some(n.id); out.push(c);
    }
    for child in &n.children { widget_choices(child, out); }
}

/// The data table's values: label, state name, type and whether it is a list
/// (stateVariables 0x490ffc).
pub const TABLE_VALUES: [(&str, &str, VarType, bool); 4] = [
    ("Selected Rows", "_SelectedIndexes_", VarType::Integer, true),
    ("Sort Column Index", "_SortColumnIndex_", VarType::Integer, false),
    ("Sorted Ascending", "_SortedAscending_", VarType::Boolean, false),
    ("Rows Per Page", "_RowsPerPage_", VarType::Integer, false),
];

/// A ListView's values (ListViewCodeGen.stateVariables 0x4907fc): label, state name, type, list.
/// Scroll Direction is FFScrollDirection in the original; the rebuild gives its name as text.
pub const LIST_VALUES: [(&str, &str, VarType, bool); 6] = [
    ("Scroll Offset", "_ScrollOffset_", VarType::Double, false),
    ("Max Scroll Extent", "_ScrollMaxExtent_", VarType::Double, false),
    ("Scroll Direction", "_ScrollDirection_", VarType::String, false),
    ("First Visible Index", "_FirstVisibleIndex_", VarType::Integer, false),
    ("Last Visible Index", "_LastVisibleIndex_", VarType::Integer, false),
    ("Visible Indexes", "_VisibleIndexes_", VarType::Integer, true),
];
/// Values read from the scroll position (nodeReadsPixelScrollState 0x3f0fcc).
pub const PIXEL_STATES: [&str; 2] = ["_ScrollOffset_", "_ScrollMaxExtent_"];
/// Values read from the visible items (nodeReadsItemPositionsState 0x3f0e60).
pub const ITEM_STATES: [&str; 3] = ["_FirstVisibleIndex_", "_LastVisibleIndex_", "_VisibleIndexes_"];

/// Whether something under `root` binds one of these values of the list.
pub fn root_reads(root: &Node, list: u64, states: &[&str]) -> bool {
    let needles: Vec<String> = states.iter().map(|s| format!("\"{list}:{s}\"")).collect();
    let mut found = false;
    root.walk(&mut |n| {
        if !found {
            let text = serde_json::to_string(&n.props.bindings).unwrap_or_default() + &serde_json::to_string(&n.inspector).unwrap_or_default();
            found = needles.iter().any(|needle| text.contains(needle.as_str()));
        }
    });
    found
}

/// Whether the page or component holding the list binds one of these values.
pub fn list_reads(project: &Project, list: u64, states: &[&str]) -> bool {
    project.roots().into_iter()
        .find(|root| root.find(list).is_some())
        .is_some_and(|root| root_reads(root, list, states))
}

/// stateVarCode (0x3ead5c) / internalGenerateStateInfo (0x49bad4): each list value's field,
/// 0.0 / ListScrollDirection.idle / 0 / [] until the list reports it.
pub fn list_value_dart(names: &crate::export::codegen::Names, id: &str, state: &str) -> String {
    match state {
        "_ScrollOffset_" => format!("(_scrollOffsets['{id}'] ?? 0.0)"),
        "_ScrollMaxExtent_" => format!("(_scrollMaxExtents['{id}'] ?? 0.0)"),
        "_ScrollDirection_" => format!("(_scrollDirections['{id}'] ?? {}.idle).name", names.scroll_direction),
        "_FirstVisibleIndex_" => format!("(_firstVisibleIndexes['{id}'] ?? 0)"),
        "_LastVisibleIndex_" => format!("(_lastVisibleIndexes['{id}'] ?? 0)"),
        _ => format!("(_visibleIndexes['{id}'] ?? <int>[])"),
    }
}

/// stateVarCode (0x3ebac0): the controller field each table value reads.
pub fn table_value_dart(id: &str, state: &str) -> String {
    let controller = format!("_dataTableControllers['{id}']");
    match state {
        "_SelectedIndexes_" => format!("({controller}?.selectedRows.toList() ?? <int>[])"),
        "_SortColumnIndex_" => format!("({controller}?.sortColumnIndex ?? 0)"),
        "_SortedAscending_" => format!("({controller}?.sortAscending ?? false)"),
        // The generated column's index, in scope inside List.generate (0x464bc0).
        "_DynamicColumnIndex_" => "columnIndex".into(),
        _ => format!("({controller}?.rowsPerPage ?? 0)"),
    }
}

pub fn extend_widget_choices(root: Option<&Node>, out: &mut Vec<Choice>) {
    if let Some(root) = root { widget_choices(root, out); }
}

pub fn polymorphic(source: Source) -> bool {
    matches!(source, Source::Responsive | Source::Conditional | Source::InlineFunction | Source::CustomExpression)
}
pub fn type_compatible(expected: VarType, actual: VarType) -> bool {
    expected == actual || expected == VarType::Double && actual == VarType::Integer
        || expected == VarType::String && matches!(actual, VarType::ImagePath | VarType::Enum)
}
pub fn usable(c: &Choice, ty: VarType) -> bool {
    // crossesStringMediaLine / baseVariableErrorMessage: 0x205ba30 / 0x23f6b80.
    if matches!(c.binding.source, Source::Random | Source::Sample)
        && matches!((ty, c.ty), (VarType::String, VarType::ImagePath) | (VarType::ImagePath, VarType::String)) { return false; }
    c.available && (polymorphic(c.binding.source) || type_compatible(ty, c.ty)
        || ty == VarType::String || c.is_list && matches!(ty, VarType::Integer | VarType::Boolean) || c.ty == VarType::DataType)
}
pub fn prepare(c: &Choice, ty: VarType) -> Choice {
    use VarType::*;
    let mut c = c.clone(); c.binding.ty = Some(ty);
    let val = |key, label| arg(key, label, ty, default_value(ty));
    c.parameters = match c.binding.source {
        Source::Responsive => [val("mobile", "Mobile"), val("tablet", "Tablet"), val("desktop", "Desktop"), val("wide", "Wide")].into(),
        Source::Conditional => vec![arg("if0", "IF", Boolean, "false"), val("then0", "THEN"), val("else", "ELSE")],
        Source::InlineFunction => vec![arg("expression", "Expression", String, "")],
        Source::CustomExpression => vec![arg("expression", "Expression", String, "")],
        Source::Sample if c.binding.name == "Sample Data" => vec![val("value", "Value")],
        Source::CombineText => vec![arg("text0", "Text 1", String, ""), arg("text1", "Text 2", String, "")],
        _ => c.parameters,
    };
    for a in &c.parameters { c.binding.args.entry(a.key.clone()).or_insert_with(|| Input::literal(a.ty, &a.default)); }
    if c.is_list {
        c.binding.operation = if ty == VarType::Integer { "Number of Items" } else if ty == VarType::Boolean { "Is Set and Not Empty" } else { "Item at Index" }.into();
        c.binding.args.insert("index".into(), Input::literal(Integer, "0"));
    } else if c.ty == DataType && !polymorphic(c.binding.source) {
        c.binding.operation = "Get JSON Field".into();
        c.parameters.push(arg("path", "JSON Path", String, "$."));
        c.binding.args.insert("path".into(), Input::literal(String, "$."));
    } else if ty == String && !type_compatible(ty, c.ty) { c.binding.operation = "To String".into(); }
    c
}

#[derive(Clone)]
pub struct Draft { pub choice: Choice, pub error: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerRow { pub source: Source, pub name: Option<String> }
#[derive(Clone, Default)]
pub struct PickerNavigation { pub cursor: Option<PickerRow>, pub index: Option<usize>, pub query: String }

pub fn source_is_direct(source: Source) -> bool {
    matches!(source, Source::Responsive | Source::Conditional | Source::InlineFunction | Source::CustomExpression | Source::CombineText)
}

// Original _onV2KeyEvent 0x1648f78 wraps vertical movement, consumes Tab,
// activates with Enter and opens/closes groups with the horizontal arrows.
pub fn move_cursor(rows: &[PickerRow], cursor: Option<&PickerRow>, down: bool) -> Option<PickerRow> {
    if rows.is_empty() { return None; }
    let index=cursor.and_then(|row|rows.iter().position(|r|r==row));
    let next=match (index,down) {
        (None,true)=>0, (None,false)=>rows.len()-1,
        (Some(i),true)=>(i+1)%rows.len(), (Some(i),false)=>(i+rows.len()-1)%rows.len(),
    };
    Some(rows[next].clone())
}

// _resolveCursor 0x1646928 retains the identity, then its visible ancestor,
// then clamps the previous index. With no identity, _firstMatchIndex
// 0x1646ca4 prefers a matching actionable leaf, then a matching row, then 0.
// Its matching predicate is literal (0x1646f78), independently of fuzzy filtering.
pub fn resolve_cursor(rows: &[PickerRow], navigation: &PickerNavigation, choices: &[Choice], expected: VarType) -> Option<PickerRow> {
    if rows.is_empty() { return None; }
    if let Some(cursor) = &navigation.cursor {
        if rows.contains(cursor) { return Some(cursor.clone()); }
        let parent = PickerRow { source: cursor.source, name: None };
        if cursor.name.is_some() && rows.contains(&parent) { return Some(parent); }
        return Some(rows[navigation.index.unwrap_or(0).min(rows.len()-1)].clone());
    }
    if navigation.query.is_empty() { return None; }
    let query = navigation.query.to_lowercase();
    let matches = |row: &&PickerRow| {
        if let Some(name) = &row.name {
            choices.iter().find(|choice| choice.binding.source==row.source && choice.binding.name==*name)
                .is_some_and(|choice| choice.label.to_lowercase().contains(&query))
        } else { row.source.label().to_lowercase().contains(&query) }
    };
    let actionable = |row: &&PickerRow| {
        (row.name.is_some() || source_is_direct(row.source)) && choices.iter().any(|choice|
            choice.binding.source==row.source && row.name.as_ref().is_none_or(|name|choice.binding.name==*name)
                && usable(choice,expected))
    };
    rows.iter().filter(matches).find(actionable)
        .or_else(||rows.iter().find(matches)).or_else(||rows.first()).cloned()
}

pub fn saved_choice(binding: &Binding, choices: &[Choice], expected: VarType) -> Option<Choice> {
    if let Some(c) = choices.iter().find(|c| c.binding.source == binding.source && c.binding.name == binding.name) { return Some(c.clone()); }
    // Retain editing of projects saved before the original source grouping was recovered.
    if binding.source == Source::Sample && binding.name == "Sample Data" {
        return Some(Choice::new(Source::Sample, "Sample Data", expected));
    }
    if binding.source == Source::Random {
        let name = match binding.name.as_str() { "Random Name" => "Name", "Random Image" => "Image", _ => return None };
        return choices.iter().find(|c| c.binding.source == Source::Sample && c.binding.name == name).cloned();
    }
    None
}

/// What the expression editor says of an expression (empty: « Expected an identifier. »; unbalanced brackets).
pub fn expression_error(expression: &str) -> Option<&'static str> {
    let e = expression.trim();
    if e.is_empty() { return Some("Expected an identifier."); }
    if !balanced(e) { return Some("Expected to find ')'."); }
    None
}

/// Where a picker row's label ends: an ⓘ, a chevron (open or not), nothing.
#[derive(Clone, Copy)]
pub enum Trail { Chevron(bool) }

/// « Conditions »: a comparison of two values (a Boolean's first source).
pub fn conditions_choice() -> Choice {
    let mut c = Choice::new(Source::InlineFunction, "Conditions", VarType::Boolean);
    let mut b = Binding::new(Source::InlineFunction, "__comparison"); b.ty = Some(VarType::Boolean);
    b.args.insert("left".into(), Input::literal(VarType::String, "")); b.args.insert("right".into(), Input::literal(VarType::String, ""));
    b.args.insert("operator".into(), Input::literal(VarType::String, "=="));
    c.binding = b;
    c.parameters = vec![arg("left", "First Value", VarType::String, ""), options("operator", "Operator", &["==", "!=", ">", ">=", "<", "<="]), arg("right", "Second Value", VarType::String, "")];
    c
}

pub fn empty_message(source: Source) -> &'static str {
    match source {
        Source::PageParameter => "No page parameters. Add them in Page Parameters.",
        Source::WidgetState | Source::WidgetFocus => "No compatible input widgets on this page.",
        Source::CustomFunction => "No custom functions. Create one in Custom Code.",
        Source::RemoteConfig => "No parameters. Add them in Firebase → Remote Config.",
        Source::Constant => "No constants. Add them in App Values → Constants.",
        _ => "No values defined in this project.",
    }
}

pub fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars(); chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
pub fn validate(b: &Binding) -> Option<String> {
    for (key, input) in &b.args {
        if let Some(v) = &input.variable { if let Some(error) = validate(v) { return Some(error); } continue; }
        if key == "expression" || input.value == "null" || input.value.starts_with('[') { continue; }
        let valid = match input.ty { VarType::Integer => input.value.parse::<i64>().is_ok(), VarType::Double => input.value.parse::<f64>().is_ok_and(f64::is_finite),
            VarType::Boolean => matches!(input.value.as_str(), "true" | "false"), VarType::Color => { let v = input.value.trim_start_matches('#'); matches!(v.len(), 6 | 8) && u32::from_str_radix(v, 16).is_ok() }, _ => true };
        if !valid { return Some(format!("{key}: enter a valid {} value.", input.ty.label())); }
    }
    let raw = |key: &str| b.args.get(key).map(|v| v.value.as_str()).unwrap_or("");
    if matches!(b.source, Source::Random | Source::Sample) {
        if matches!(b.name.as_str(), "Random Integer" | "Random Double") && raw("min").parse::<f64>().ok()? > raw("max").parse::<f64>().ok()? { return Some("Min must be less than or equal to Max.".into()); }
        if b.name == "Random String" {
            let min = raw("min_length").parse::<i64>().ok()?; let max = raw("max_length").parse::<i64>().ok()?;
            if min < 0 || max < min || max > 10000 { return Some("Use lengths from 0 to 10000, with Min Length ≤ Max Length.".into()); }
            if ["lowercase", "uppercase", "digits"].iter().all(|k| raw(k) != "true") { return Some("Select at least one character set.".into()); }
        }
        if matches!(b.name.as_str(), "Image" | "Random Image") && ["width", "height"].iter().any(|k| b.args.get(*k).is_some_and(|v| v.variable.is_none() && v.value.parse::<i64>().unwrap_or(0) <= 0)) { return Some("Image Width and Height must be positive.".into()); }
        if b.name == "Random Date" && b.args.contains_key("start") && (raw("start").is_empty() || raw("end").is_empty() || raw("start") > raw("end")) { return Some("Enter a start date before the end date.".into()); }
    }
    if matches!(b.source, Source::InlineFunction | Source::CustomExpression) && b.name != "__comparison" && raw("expression").trim().is_empty() { return Some("Enter an expression.".into()); }
    if b.operation == "Get JSON Field" && raw("path").trim_start_matches("$.").is_empty() { return Some("Enter a JSON field path.".into()); }
    None
}

pub fn node(project: &Project, id: u64) -> Option<&Node> {
    crate::studio::find_node(project, id)
}

/// The name of a Custom Code Expression binding written in `code_expr` (its `expression` argument), its other arguments
/// the variables it reads: an import's generated list (FlutterFlow's filtered, sorted or conditional list values).
pub const CODE: &str = "__code";
/// A Dart expression in the export's names over its arguments (each a variable, `final dynamic <name> = …`), its value
/// dynamic: an import's value (FlutterFlow's functions, operations, conditions: `ff_import_actions`).
pub const DART: &str = "__dart";
pub fn json_text(v: &serde_json::Value) -> String { v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()) }

pub fn sample_names() -> &'static (Vec<String>, Vec<String>) {
    static NAMES: std::sync::OnceLock<(Vec<String>, Vec<String>)> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| (serde_json::from_str(include_str!("sample_first_names.json")).expect("recovered first names"),
        serde_json::from_str(include_str!("sample_last_names.json")).expect("recovered last names")))
}

/// Whether `code` changes its local `name` (`++name`, `name--`, `name = …`, `name += …`): the local is then declared
/// without `final` (Cafeza's `++previousQuantity`, a code expression's argument, didn't compile).
pub fn reassigned(code: &str, name: &str) -> bool {
    if name.is_empty() { return false }
    let b = code.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let mut from = 0;
    while let Some(i) = code[from..].find(name).map(|i| i + from) {
        let end = i + name.len();
        from = end;
        if (i > 0 && ident(b[i - 1])) || (end < b.len() && ident(b[end])) { continue }
        let before = code[..i].trim_end();
        let after = code[end..].trim_start();
        // A field of something else (`x.name = …`) isn't the local.
        if before.ends_with('.') { continue }
        if before.ends_with("++") || before.ends_with("--") || after.starts_with("++") || after.starts_with("--") { return true }
        const COMPOUND: [&str; 12] = ["+=", "-=", "*=", "/=", "~/=", "%=", "??=", "|=", "&=", "^=", "<<=", ">>="];
        if COMPOUND.iter().any(|op| after.starts_with(op)) { return true }
        if after.starts_with('=') && !after.starts_with("==") && !after.starts_with("=>") { return true }
    }
    false
}

pub fn literal(input: &Input, project: &Project) -> String {
    if let Some(b) = &input.variable { return dart(b, project); }
    if input.value == "null" { return "null".into(); }
    if let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&input.value) {
        return format!("[{}]", items.iter().map(|v| crate::export::codegen::state_literal(input.ty, &json_text(v))).collect::<Vec<_>>().join(", "));
    }
    crate::export::codegen::state_literal(input.ty, &input.value)
}
pub fn random_dart(b: &Binding, project: &Project) -> String {
    let n = &crate::export::codegen::Names::STANDARD;
    let arg = |key: &str| b.args.get(key).map(|v| literal(v, project)).unwrap_or_else(|| "null".into());
    match b.name.as_str() {
        "Random Integer" => format!("{random_int}({}, {})", arg("min"), arg("max"), random_int = n.random_int),
        "Random Double" => format!("{random_double}({}, {})", arg("min"), arg("max"), random_double = n.random_double),
        "Random String" => format!("{random_string}({}, {}, {}, {}, {})", arg("min_length"), arg("max_length"), arg("lowercase"), arg("uppercase"), arg("digits"), random_string = n.random_string),
        "Random Color" => n.apply("«random_color»()"),
        // A name without its type (an import's « Sample Data »): a full name.
        "Name" | "Random Name" => format!("{random_name}({})", b.args.get("name_type").map(|v| literal(v, project)).filter(|v| v != "null").unwrap_or_else(|| "'Full Name'".into()), random_name = n.random_name),
        "Image" | "Random Image" => format!("{random_image}({}, {})", arg("width"), arg("height"), random_image = n.random_image),
        "Random Date" if b.args.contains_key("start") => format!("{random_date}({}, {})", arg("start"), arg("end"), random_date = n.random_date),
        "Random Date" => n.apply("«random_date»()"), _ => "null".into(),
    }
}

thread_local! {
    static OUTSIDE_BODY: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// While a page's App Bar, drawers or other slots are written (outside the builder of its body's query).
pub struct OutsideBody;
impl OutsideBody {
    pub fn enter() -> Self { OUTSIDE_BODY.with(|c| c.set(c.get() + 1)); OutsideBody }
    pub fn active() -> bool { OUTSIDE_BODY.with(|c| c.get() > 0) }
}
impl Drop for OutsideBody {
    fn drop(&mut self) { OUTSIDE_BODY.with(|c| c.set(c.get().saturating_sub(1))); }
}

pub fn dart(b: &Binding, project: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    use VarType::*;
    let arg = |key: &str| b.args.get(key).map(|v| literal(v, project)).unwrap_or_else(|| "null".into());
    let name = crate::export::codegen::camel(&b.name);
    let q = |s: &str| crate::export::codegen::state_literal(String, s);
    let raw = match b.source {
        Source::AppState | Source::Constant => crate::export::codegen::app_state_value(&name),
        // The result of a widget's query (`query<id>`, declared by its builder): null for a widget that has none (an
        // imported value naming a query this build doesn't make), whose name no code declares.
        Source::BackendQuery => match b.page.and_then(|id| crate::studio::find_node(project, id)) {
            // A page's own query read from its App Bar or drawers (outside its body's builder): its last result.
            Some(n) if n.inspector.backend.is_some() && OutsideBody::active() && project.pages.iter().any(|p| p.root.id == n.id) => format!("{}.lastResults['{}']", names.backend_query, n.id),
            Some(n) if n.inspector.backend.is_some() => format!("query{}", n.id),
            _ => "null".into(),
        },
        Source::DynamicItem => crate::editor::property::inspector::dynamic_item_dart(b),
        Source::PageState | Source::ComponentState => name,
        Source::PageParameter | Source::ComponentParameter => {
            let variable = if b.source == Source::ComponentParameter {
                project.components.iter().filter(|c|b.page.is_none_or(|id|c.id==id)).flat_map(|c|&c.root.inspector.component_parameters).find(|v|v.name==b.name)
            } else { project.pages.iter().filter(|p| b.page.is_none_or(|id| p.id == id)).flat_map(|p| &p.params).find(|v| v.name == b.name) };
            let default = variable.map(|v| if v.is_list { crate::export::codegen::list_literal(v.ty,&v.default) } else { crate::export::codegen::state_literal(v.ty, &v.default) }).unwrap_or_else(|| "''".into());
            format!("(widget.{name} ?? {default})")
        }
        Source::Environment => format!("{dev_environment}().{name}", dev_environment = names.dev_environment),
        Source::Responsive => { let bp = project.theme.breakpoints.normalized();
            format!("(MediaQuery.sizeOf(context).width < {} ? {} : MediaQuery.sizeOf(context).width < {} ? {} : MediaQuery.sizeOf(context).width < {} ? {} : {})", bp.small, arg("mobile"), bp.medium, arg("tablet"), bp.large, arg("desktop"), arg("wide")) }
        Source::Conditional => {
            let mut s = arg("else");
            let count = b.args.keys().filter(|k| k.starts_with("if")).count();
            for i in (0..count).rev() { s = format!("({} ? {} : {s})", arg(&format!("if{i}")), arg(&format!("then{i}"))); } s
        }
        Source::Sample if matches!(b.name.as_str(), "Name" | "Image") => random_dart(b, project),
        Source::Sample => arg("value"),
        Source::CombineText => format!("[{}].join()", (0..b.args.len()).filter_map(|i| b.args.get(&format!("text{i}")).map(|v| literal(v, project))).collect::<Vec<_>>().join(", ")),
        Source::DesignToken => {
            if let Some(name) = b.name.strip_prefix("color:") { crate::export::codegen::theme_color(name) }
            else if let Some(name) = b.name.strip_prefix("font:") { format!("({}.fontSize ?? 14.0)", crate::export::codegen::style(name)) }
            else { project.design_tokens.iter().find(|v| v.name == b.name).map(|v| {
                if v.is_list { crate::export::codegen::list_literal(v.ty, &v.default) }
                else { crate::export::codegen::state_literal(v.ty, &v.default) }
            }).unwrap_or_else(|| "null".into()) }
        }
        Source::Global => match b.name.as_str() {
            "Screen Width" => "MediaQuery.sizeOf(context).width".into(), "Screen Height" => "MediaQuery.sizeOf(context).height".into(),
            "Fraction of Screen Width" => format!("(MediaQuery.sizeOf(context).width * {})", arg("fraction")),
            "Fraction of Screen Height" => format!("(MediaQuery.sizeOf(context).height * {})", arg("fraction")),
            "Current Time" => if let Some(f) = b.args.get("format") { format!("{format_date}(DateTime.now(), {})", literal(f, project), format_date = names.format_date) } else { "DateTime.now()".into() },
            "Is Dark Mode" => "(Theme.of(context).brightness == Brightness.dark)".into(), "Is Light Mode" => "(Theme.of(context).brightness == Brightness.light)".into(),
            "Is Android" => "(!kIsWeb && defaultTargetPlatform == TargetPlatform.android)".into(), "Is iOS" => "(!kIsWeb && defaultTargetPlatform == TargetPlatform.iOS)".into(), "Is Web" => "kIsWeb".into(), "Is Debug Mode" => "kDebugMode".into(),
            "Is On-Screen Keyboard Visible" => "(MediaQuery.viewInsetsOf(context).bottom > 0)".into(),
            "Current Environment" => q(crate::editor::data::schema::env_name(&project.current_env)),
            "Current Route Path" => "(ModalRoute.of(context)?.settings.name ?? '/')".into(),
            "Link To Current Page" => "Uri.base.resolve(ModalRoute.of(context)?.settings.name ?? '/').toString()".into(),
            "Current Route Stack" => names.apply("«route_observer».routes"),
            "Is User Logged In" => names.apply("«variable_services».loggedIn"),
            "Current Device Location" => names.apply("«variable_services».location"),
            // Custom authentication's session (Authentication › Custom: `custom_auth_dart`).
            "Auth Token" => names.apply("«variable_services».authToken"),
            "Auth Refresh Token" => names.apply("«variable_services».authRefreshToken"),
            "Auth Token Expiry" => names.apply("«variable_services».authTokenExpiry"),
            "Auth User ID" => names.apply("«variable_services».authUserId"),
            "Auth User Data" => match b.args.get("field").map(|f| f.value.trim()).filter(|f| !f.is_empty()) {
                Some(field) => format!("{}.authUserData?[{}]", names.variable_services, q(field)),
                None => names.apply("«variable_services».authUserData"),
            },
            _ => "null".into(),
        },
        Source::WidgetState if b.name.contains(':') => {
            let (id, state) = b.name.split_once(':').unwrap_or_default();
            if LIST_VALUES.iter().any(|v| v.1 == state) { list_value_dart(names, id, state) } else { table_value_dart(id, state) }
        }
        Source::WidgetState => {
            let ty = b.ty.unwrap_or_else(|| node(project, b.name.parse().unwrap_or(0)).map(|n| widget_type(n.kind)).unwrap_or(String));
            format!("(_values[{}] ?? {})", q(&b.name), crate::export::codegen::state_literal(ty, default_value(ty)))
        }
        Source::WidgetFocus => format!("(_focus[{}]?.hasFocus ?? false)", q(&b.name)),
        Source::Internationalization => names.apply("«localizations».of(context)!.localeName"),
        Source::RemoteConfig => {
            let ty = project.remote_config.iter().find(|v| v.name == b.name).map(|v| v.ty).unwrap_or(String);
            format!("{variable_services}.remote{}({})", match ty { Integer => "Int", Double => "Double", Boolean => "Bool", DataType => "Json", _ => "String" }, q(&b.name), variable_services = names.variable_services)
        }
        Source::RevenueCat => format!("{variable_services}.revenue[{}]", q(&b.name), variable_services = names.variable_services),
        Source::CustomFunction => {
            let args = project.custom_code.iter().find(|f| f.category == "Functions" && f.name == b.name).map(|f| f.parameters.iter().map(|p| arg(&p.name)).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            format!("functions.{}({args})", b.name)
        }
        Source::InlineFunction | Source::CustomExpression if b.name == DART => {
            let source = b.args.get("expression").map(|v| v.value.as_str()).unwrap_or("null");
            let declarations: std::string::String = b.args.iter().filter(|(key, _)| key.as_str() != "expression").map(|(key, value)| format!("{}dynamic {key} = {}; ", if reassigned(source, key) { "" } else { "final " }, literal(value, project))).collect();
            // An expression that awaits (a permission's status, `ff_import_actions`) in an async closure, awaited: the
            // expression is read in an action's async callback (AI Receptionist's, Boat Rental's « await » in a closure
            // that wasn't async).
            if source.contains("await ") {
                format!("(await (() async {{ {declarations}final dynamic computed = {source}; return computed; }})())")
            } else {
                format!("(() {{ {declarations}final dynamic computed = {source}; return computed; }})()")
            }
        }
        Source::InlineFunction | Source::CustomExpression if b.name == CODE => {
            let source = b.args.get("expression").map(|v| v.value.as_str()).unwrap_or("null");
            // The expression's names in lowerCamelCase (`v_appBoard` → `vAppBoard`, the names the FlutterFlow import
            // gives): Dart's convention for a local variable (`non_constant_identifier_names`).
            let local = |key: &str| if key.contains('_') { crate::export::codegen::camel(key) } else { key.to_string() };
            let code = crate::action::code_expr::parse(source).map(|e| crate::action::code_expr::dart_dynamic(&e)).unwrap_or_else(|_| "null".into());
            let code = crate::export::codegen::standard::rename_identifiers(&code, |word| b.args.contains_key(word).then(|| local(word)).filter(|n| n != word));
            let declarations = b.args.iter().filter(|(key, _)| key.as_str() != "expression")
                .map(|(key, value)| format!("{}dynamic {} = {};", if reassigned(&code, &local(key)) { "" } else { "final " }, local(key), literal(value, project))).collect::<Vec<_>>().join(" ");
            format!("(() {{ {declarations} return ({code}); }})()")
        }
        Source::InlineFunction | Source::CustomExpression => {
            if b.name == "__comparison" {
                let operator = b.args.get("operator").map(|v| v.value.as_str()).filter(|op| ["==", "!=", ">", ">=", "<", "<="].contains(op)).unwrap_or("==");
                return format!("({} {operator} {})", arg("left"), arg("right"));
            }
            let expr = b.args.get("expression").map(|v| v.value.as_str()).unwrap_or("null");
            let declarations = b.args.iter().filter(|(key, _)| key.as_str() != "expression")
                .map(|(key, value)| format!("{}{} {key} = {};", if reassigned(expr, key) { "" } else { "final " }, value.ty.dart(), literal(value, project))).collect::<Vec<_>>().join(" ");
            format!("(() {{ {declarations} return ({expr}); }})()")
        }
        Source::Random => random_dart(b, project),
    };
    let result = match b.operation.as_str() {
        "To String" => format!("({raw}).toString()"),
        "Number of Items" => format!("(({raw}) as List? ?? const []).length"), "Is Set and Not Empty" => format!("(({raw}) as List? ?? const []).isNotEmpty"),
        "Item at Index" => format!("{list_item}({raw}, {})", arg("index"), list_item = names.list_item), "First Item" => format!("{list_item}({raw}, 0)", list_item = names.list_item), "Last Item" => format!("{list_item}({raw}, -1)", list_item = names.list_item),
        "Get JSON Field" => format!("{json_field}({raw}, {})", arg("path"), json_field = names.json_field),
        // A date as a number (FlutterFlow's dateTimeToInteger).
        "Milliseconds Since Epoch" => format!("({raw}).millisecondsSinceEpoch"), "Microseconds Since Epoch" => format!("({raw}).microsecondsSinceEpoch"),
        "Seconds Since Epoch" => format!("({raw}).millisecondsSinceEpoch ~/ 1000"),
        _ => raw,
    };
    if matches!(b.operation.as_str(), "Item at Index" | "First Item" | "Last Item" | "Get JSON Field") || matches!(b.source, Source::RevenueCat | Source::WidgetState | Source::DynamicItem) {
        let ty = b.ty.unwrap_or(String);
        match ty { Double => format!("(({result}) as num?)?.toDouble() ?? 0.0"), Integer => format!("(({result}) as num?)?.toInt() ?? 0"),
            Boolean => format!("(({result}) as bool?) ?? false"), String | ImagePath | Enum => format!("({result})?.toString() ?? ''"), _ => result }
    } else { result }
}
pub fn widget_type(k: Kind) -> VarType {
    value_type(k).filter(|t| *t != VarType::DateTime).unwrap_or(VarType::String)
}

/// Small deterministic canvas evaluator. Full Dart expressions execute through Dart Preview.
pub fn expression(source: &str, vars: &BTreeMap<String, String>) -> Option<String> {
    let source = source.trim();
    if let Some(value) = vars.get(source) { return Some(value.clone()); }
    if matches!(source, "true" | "false") || source.parse::<f64>().is_ok() { return Some(source.into()); }
    if source.starts_with('(') && source.ends_with(')') && balanced(&source[1..source.len()-1]) { return expression(&source[1..source.len()-1], vars); }
    // Split the lowest-precedence top-level operator, right to left.
    for operators in [&["||"][..], &["&&"][..], &["==", "!="][..], &[">=", "<=", ">", "<"][..], &["+", "-"][..], &["*", "/", "%"][..]] {
        let mut depth = 0; let mut quote = None; let bytes = source.as_bytes();
        for (i, ch) in source.char_indices().rev() {
            if matches!(ch, '\'' | '"') { if quote == Some(ch) { quote = None; } else if quote.is_none() { quote = Some(ch); } continue; }
            if quote.is_some() { continue; }
            if ch == ')' { depth += 1; } else if ch == '(' { depth -= 1; }
            if depth != 0 || i == 0 { continue; }
            for op in operators {
                if !source[i..].starts_with(op) || (i > 0 && matches!(bytes[i-1], b'=' | b'!' | b'>' | b'<') && matches!(*op, "=" | ">" | "<")) { continue; }
                let left = expression(&source[..i], vars)?; let right = expression(&source[i+op.len()..], vars)?;
                return Some(match *op {
                    "==" => (left == right).to_string(), "!=" => (left != right).to_string(),
                    "&&" => (left == "true" && right == "true").to_string(), "||" => (left == "true" || right == "true").to_string(),
                    "+" if left.parse::<f64>().is_err() || right.parse::<f64>().is_err() => format!("{left}{right}"),
                    op => { let a = left.parse::<f64>().ok()?; let b = right.parse::<f64>().ok()?;
                        match op { ">=" => (a >= b).to_string(), "<=" => (a <= b).to_string(), ">" => (a > b).to_string(), "<" => (a < b).to_string(),
                            "+" => (a+b).to_string(), "-" => (a-b).to_string(), "*" => (a*b).to_string(), "/" if b != 0.0 => (a/b).to_string(), "%" if b != 0.0 => (a%b).to_string(), _ => return None }
                    }
                });
            }
        }
    }
    if source.starts_with('!') { return Some((expression(&source[1..], vars)? != "true").to_string()); }
    if source.len() >= 2 && ((source.starts_with('\'') && source.ends_with('\'')) || (source.starts_with('"') && source.ends_with('"'))) { return Some(source[1..source.len()-1].into()); }
    None
}
pub fn balanced(s: &str) -> bool { let mut depth = 0; for c in s.chars() { if c == '(' { depth += 1; } else if c == ')' { depth -= 1; if depth < 0 { return false; } } } depth == 0 }

pub fn date_seconds(value: &str) -> Option<i64> {
    let mut parts = value.split(['-', 'T', ' ', ':']);
    let mut year = parts.next()?.parse::<i64>().ok()?;
    let month = parts.next()?.parse::<i64>().ok()?; let day = parts.next()?.parse::<i64>().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) { return None; }
    year -= i64::from(month <= 2); let era = year.div_euclid(400); let yoe = year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    let hour = parts.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    let minute = parts.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    let second = parts.next().and_then(|v| v.trim_end_matches('Z').parse::<i64>().ok()).unwrap_or(0);
    Some(days * 86400 + hour * 3600 + minute * 60 + second)
}
/// A DateTime parameter nobody set: the export reads it as `widget.x ?? DateTime.now()` (`codegen::expr::literal`), so
/// the app shows the current time, as `DateTime.toString()` writes it (`2026-11-18 09:15:01.123456`, VocoStar's
/// CardCloneList); another value stays.
pub fn unset_date(value: String, ty: Option<VarType>) -> String {
    if !value.trim().is_empty() || ty != Some(VarType::DateTime) {
        return value;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("{}.{:06}", format_time(now.as_secs() as i64, "yyyy-MM-dd HH:mm:ss"), now.subsec_micros())
}

pub fn format_time(seconds: i64, pattern: &str) -> String {
    let z = seconds.div_euclid(86400) + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1; let month = mp + if mp < 10 { 3 } else { -9 }; year += i64::from(month <= 2);
    let time = seconds.rem_euclid(86400);
    pattern.replace("yyyy", &format!("{year:04}")).replace("MM", &format!("{month:02}")).replace("dd", &format!("{day:02}"))
        .replace("HH", &format!("{:02}", time / 3600)).replace("mm", &format!("{:02}", time / 60 % 60)).replace("ss", &format!("{:02}", time % 60))
}

/// The Dart that reads field `field` of the state of component `component` from outside it (a page or a component
/// around it: SmartPickers' phonePicker, Legacy's toggle, Stylla's selectedAddress), from the registry of the variable
/// services (`export_file`, `component_registration`).
pub fn component_state_dart(component: u64, field: &str) -> String {
    format!("({}.components['{component}'] as dynamic)?.{}", crate::export::codegen::Names::STANDARD.variable_services, crate::export::codegen::camel(field))
}

/// The components whose state is read from outside them (`component_state_dart` in a value of the project).
pub fn components_read_ids(p: &Project) -> std::collections::BTreeSet<u64> {
    let marker = format!("{}.components['", crate::export::codegen::Names::STANDARD.variable_services);
    let text = serde_json::to_string(p).unwrap_or_default();
    let mut ids = std::collections::BTreeSet::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find(&marker) {
        rest = &rest[i + marker.len()..];
        if let Some(id) = rest.split('\'').next().and_then(|s| s.parse::<u64>().ok()) { ids.insert(id); }
    }
    ids
}

/// The mark of a component whose state is read from outside it (its root's `spec`, set by the import).
pub const STATE_READ_OUTSIDE: &str = "state_read_outside";

pub fn components_read(p: &Project) -> bool {
    p.components.iter().any(|c| c.root.props.spec.contains_key(STATE_READ_OUTSIDE))
}

pub fn export_file(p: &Project) -> crate::export::codegen::CodeFile {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut text = names.apply(include_str!("variable_helpers.dart"))
        .replace("/*FF_FIRST_NAMES*/", include_str!("sample_first_names.json").trim())
        .replace("/*FF_LAST_NAMES*/", include_str!("sample_last_names.json").trim());
    // Enable Route Observers (App Details): the observer is a RouteObserver, so custom widgets can implement
    // RouteAware and subscribe to it, as the original's `RouteObserver<ModalRoute>`.
    if crate::core::project_setting::routing::OBSERVERS.on(p) {
        let observer = names.apply("class «variable_route_observer» extends NavigatorObserver {");
        text = text.replacen(&observer, &observer.replace("extends NavigatorObserver", "extends RouteObserver<ModalRoute<dynamic>>"), 1)
            .replacen("void didPush(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.add(route); }", "void didPush(Route<dynamic> route, Route<dynamic>? previousRoute) { super.didPush(route, previousRoute); _stack.add(route); }", 1)
            .replacen("void didPop(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.remove(route); }", "void didPop(Route<dynamic> route, Route<dynamic>? previousRoute) { super.didPop(route, previousRoute); _stack.remove(route); }", 1)
            .replacen("void didRemove(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.remove(route); }", "void didRemove(Route<dynamic> route, Route<dynamic>? previousRoute) { super.didRemove(route, previousRoute); _stack.remove(route); }", 1)
            .replacen("void didReplace({Route<dynamic>? newRoute, Route<dynamic>? oldRoute}) {\n", "void didReplace({Route<dynamic>? newRoute, Route<dynamic>? oldRoute}) {\n    super.didReplace(newRoute: newRoute, oldRoute: oldRoute);\n", 1);
    }
    // FlutterFlow's `dateTimeFormat`, for the custom code that calls it (Voyago's date pickers): the date in a
    // DateFormat pattern, '' without one.
    if p.custom_code.iter().any(|f| !f.exclude && f.source.contains("dateTimeFormat(")) && !text.contains("dateTimeFormat(") {
        text.push_str("\nString dateTimeFormat(String format, DateTime? dateTime, {String? locale}) => dateTime == null ? '' : DateFormat(format, locale).format(dateTime);\n");
    }
    let remote = crate::core::project_setting::firebase::REMOTE_CONFIG.on(p);
    let revenue = crate::core::project_setting::revenuecat::ENABLED.on(p);
    let auth = crate::core::project_setting::auth::ENABLED.on(p);
    let firebase_auth = auth && crate::core::project_setting::auth::TYPE.str(p) == "Firebase Auth";
    // A Firestore query, or a Google Map's Document markers.
    let firestore_query = crate::editor::property::inspector_export::uses_firestore(p);
    let location = uses_global(p, "Current Device Location");
    let supabase = auth && crate::core::project_setting::auth::TYPE.str(p) == "Supabase" && crate::core::project_setting::supabase::ENABLED.on(p);
    // The actions calling Firebase (Cloud Functions, Storage, chat) need it initialised too (crate::action::online).
    let firebase_actions = crate::action::online::uses_firebase(p) || crate::action::export::uses_firebase(p);
    if remote || firebase_auth || firestore_query || firebase_actions { text.insert_str(0, "import 'package:firebase_core/firebase_core.dart';\n"); }
    if remote { text.insert_str(0, "import 'package:firebase_remote_config/firebase_remote_config.dart';\n"); }
    if firebase_auth { text.insert_str(0, "import 'package:firebase_auth/firebase_auth.dart';\n"); }
    if supabase { text.insert_str(0, "import 'package:supabase_flutter/supabase_flutter.dart';\n"); }
    if revenue { text.insert_str(0, "import 'package:purchases_flutter/purchases_flutter.dart';\n"); }
    if revenue && !text.contains("import 'dart:async';") { text.insert_str(0, "import 'dart:async';\n"); }
    if location { text.insert_str(0, "import 'package:geolocator/geolocator.dart';\n"); }
    text.insert_str(0, "import 'package:flutter/foundation.dart';\n");
    let defaults = p.remote_config.iter().map(|v| format!("{}: {}", crate::export::codegen::state_literal(VarType::String, &v.name), crate::export::codegen::state_literal(v.ty, &v.default))).collect::<Vec<_>>().join(", ");
    text.push_str(&format!("\nfinal {variable_services} = {variable_services_class}();\nclass {variable_services_class} extends ChangeNotifier {{\n  final Map<String, dynamic> _remote = {{{defaults}}};\n  final Map<String, dynamic> revenue = {{}};\n  dynamic location;\n", variable_services = names.variable_services, variable_services_class = names.variable_services_class));
    // The State of each component a page reads the state of (FlutterFlow's child models: `_model.phonePickerModel`),
    // by the component's id; its changes rebuild the pages (`component_changed`).
    if components_read(p) {
        text.push_str("  final Map<String, State> components = {};\n  bool _componentNotifying = false;\n  void componentChanged() {\n    if (_componentNotifying) return;\n    _componentNotifying = true;\n    notifyListeners();\n    _componentNotifying = false;\n  }\n");
    }
    text.push_str("  String remoteString(String key) => (_remote[key] ?? '').toString();\n  int remoteInt(String key) => (_remote[key] as num?)?.toInt() ?? 0;\n  double remoteDouble(String key) => (_remote[key] as num?)?.toDouble() ?? 0.0;\n  bool remoteBool(String key) => _remote[key] == true;\n  dynamic remoteJson(String key) { final value = _remote[key]; return value is String ? jsonDecode(value) : value; }\n");
    if custom_auth(p) { text.push_str(custom_auth_dart()); }
    text.push_str(if firebase_auth { "  bool get loggedIn => Firebase.apps.isNotEmpty && FirebaseAuth.instance.currentUser != null;\n" } else if supabase { "  bool get loggedIn => Supabase.instance.client.auth.currentUser != null;\n" } else if custom_auth(p) { "  bool get loggedIn => authToken.isNotEmpty || authUserId.isNotEmpty;\n" } else { "  bool get loggedIn => false;\n" });
    text.push_str("  Future<void> initialize() async {\n");
    if remote || firebase_auth || firestore_query || firebase_actions {
        text.push_str("    try { if (Firebase.apps.isEmpty) await Firebase.initializeApp(); } catch (error) { debugPrint('Firebase initialization failed: $error'); }\n");
    }
    if firebase_auth { text.push_str("    if (Firebase.apps.isNotEmpty) FirebaseAuth.instance.authStateChanges().listen((_) => notifyListeners());\n"); }
    if supabase { text.push_str("    Supabase.instance.client.auth.onAuthStateChange.listen((_) => notifyListeners());\n"); }
    if location { text.push_str("    refreshLocation();\n"); }
    if remote {
        text.push_str(&format!("    try {{\n      final config = FirebaseRemoteConfig.instance;\n      await config.setDefaults(_remote.map((key, value) => MapEntry(key, value is Map || value is List ? jsonEncode(value) : value)));\n      await config.setConfigSettings(RemoteConfigSettings(fetchTimeout: const Duration(seconds: 30), minimumFetchInterval: const Duration(hours: 1)));\n      await config.fetchAndActivate();\n"));
        for v in &p.remote_config {
            let getter = match v.ty { VarType::Integer => "getInt", VarType::Double => "getDouble", VarType::Boolean => "getBool", _ => "getString" };
            let key = crate::export::codegen::state_literal(VarType::String, &v.name);
            text.push_str(&format!("      _remote[{key}] = config.{getter}({key});\n"));
        }
        text.push_str("    } catch (error) { debugPrint('Remote Config uses in-app defaults: $error'); }\n");
    }
    if revenue {
        // Settings › RevenueCat: the key of the platform, the debug logs, when the plans load (crate::setting::integration::payment::model).
        text.push_str(&crate::setting::integration::payment::model::revenuecat_init(p));
    }
    text.push_str("    notifyListeners();\n  }\n");
    if location {
        text.push_str(r#"  Future<void> refreshLocation() async {
    try {
      if (!await Geolocator.isLocationServiceEnabled()) return;
      var permission = await Geolocator.checkPermission();
      if (permission == LocationPermission.denied) permission = await Geolocator.requestPermission();
      if (permission == LocationPermission.denied || permission == LocationPermission.deniedForever) return;
      final position = await Geolocator.getCurrentPosition(locationSettings: const LocationSettings(timeLimit: Duration(seconds: 15)));
      location = {'latitude': position.latitude, 'longitude': position.longitude};
      notifyListeners();
    } catch (error) { debugPrint('Current device location unavailable: $error'); }
  }
"#);
    }
    if revenue {
        text.push_str(r#"  Map<String, dynamic>? _offering(Offering? value) {
    if (value == null) return null;
    return {'identifier': value.identifier, 'description': value.serverDescription, 'metadata': value.metadata,
      'availablePackages': value.availablePackages.map((p) => {'identifier': p.identifier,
        'storeProduct': {'identifier': p.storeProduct.identifier, 'title': p.storeProduct.title,
          'description': p.storeProduct.description, 'price': p.storeProduct.price,
          'priceString': p.storeProduct.priceString, 'currencyCode': p.storeProduct.currencyCode}}).toList()};
  }
  void _customer(CustomerInfo info) {
    revenue['Active Entitlement IDs'] = info.entitlements.active.keys.toList();
    revenue['Original App User ID'] = info.originalAppUserId;
    revenue['Has Active Subscription'] = info.activeSubscriptions.isNotEmpty;
    revenue['Customer Info'] = {'originalAppUserId': info.originalAppUserId, 'activeSubscriptions': info.activeSubscriptions,
      'allPurchasedProductIdentifiers': info.allPurchasedProductIdentifiers, 'latestExpirationDate': info.latestExpirationDate,
      'firstSeen': info.firstSeen, 'managementURL': info.managementURL, 'allExpirationDates': info.allExpirationDates,
      'allPurchaseDates': info.allPurchaseDates, 'requestDate': info.requestDate};
    notifyListeners();
  }
  Future<void> refreshRevenue() async {
    _customer(await Purchases.getCustomerInfo());
    final offerings = await Purchases.getOfferings();
    revenue['Current Offering'] = _offering(offerings.current);
    revenue['All Offerings'] = offerings.all.map((key, value) => MapEntry(key, _offering(value)));
    notifyListeners();
  }
"#);
    }
    // Settings › RevenueCat › Web paywall link: the page Open Web Paywall and Show Paywall on web open.
    if let Some(url) = crate::setting::integration::payment::model::revenuecat_paywall(p).filter(|_| revenue) {
        text.push_str(&format!("  /// The web paywall (Settings › RevenueCat), for the user given.\n  String webPaywallLink(String appUserId) => Uri.parse({}).replace(queryParameters: {{'app_user_id': appUserId}}).toString();\n", crate::export::codegen::state_literal(VarType::String, &url)));
    }
    text.push_str("}\n");
    crate::setting::app_setting::auth::session_dart(p, &mut text);
    crate::export::codegen::CodeFile { path: names.apply("lib/«support_dir»/variable_sources.dart"), text }
}

/// Whether the project signs its users in with Custom authentication (Settings › Authentication › Custom): its Log In
/// action keeps a session the app reads (`custom_auth_dart`).
pub fn custom_auth(p: &Project) -> bool {
    crate::core::project_setting::auth::ENABLED.on(p) && crate::core::project_setting::auth::TYPE.str(p) == "Custom"
}

/// Custom authentication's session in the variable services: the token, refresh token, expiry, user id and user data
/// its Log In action keeps (`custom_auth_login`), cleared by Log Out.
pub fn custom_auth_dart() -> &'static str {
    "  String authToken = '';\n  String authRefreshToken = '';\n  DateTime? authTokenExpiry;\n  String authUserId = '';\n  dynamic authUserData;\n  void signIn({String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}) {\n    authToken = token ?? '';\n    authRefreshToken = refreshToken ?? '';\n    authTokenExpiry = expiry;\n    authUserId = userId ?? '';\n    authUserData = userData;\n    notifyListeners();\n  }\n  void signOut() => signIn();\n"
}

pub fn uses_global(project: &Project, name: &str) -> bool {
    fn has(binding: &Binding, name: &str) -> bool {
        binding.source == Source::Global && binding.name == name
            || binding.args.values().any(|value| value.variable.as_ref().is_some_and(|b| has(b, name)))
    }
    let mut found = false;
    for root in project.roots().into_iter() {
        root.walk(&mut |n| { found |= n.props.bindings.values().any(|b| has(b, name)); });
    }
    found
}

pub fn widget_fields(root: &Node, project: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut defaults = vec![]; let mut focus = vec![];
    // Carousel controllers (CarouselCodeGen 0x422410) only where a carousel is.
    let mut has_carousel = false;
    root.walk(&mut |n| has_carousel |= n.kind == Kind::Carousel);
    // ... and where a Control Carousel action reaches one (actions::dart_lines).
    let mut calls = std::collections::HashSet::new();
    root.walk(&mut |n| for f in &n.flows {
        crate::action::walk(&f.actions, &mut |a| if let crate::core::model::Action::Do(c) = a { calls.insert(c.kind.clone()); });
    });
    has_carousel |= calls.contains("carousel");
    let carousels = if has_carousel { "  final Map<String, dynamic> _carouselControllers = {};\n" } else { "" };
    // Item scroll controllers and positions listeners (scrollableStateCode 0x496b58) only where
    // a list is moved by Scroll To Index.
    let mut has_positioned = false;
    root.walk(&mut |n| has_positioned |= crate::action::uses_positioned_list(project, n));
    // Start at End (wrapInStartAtEnd 0x45c628) remembers per list that it jumped once.
    let mut starts_at_end = false;
    root.walk(&mut |n| starts_at_end |= crate::widget::list_view::starts_at_end_as_plain_list(project, n));
    let start_at_end = if starts_at_end { "  final Map<String, bool> _startAtEndApplied = {};\n" } else { "" };
    // The data tables' controllers (PaginatedDataTableCodeGen.stateVarCode 0x3ebac0).
    let mut has_table = false;
    root.walk(&mut |n| has_table |= n.kind == Kind::PaginatedDataTable);
    let tables = if has_table { &names.apply("  final Map<String, «data_table_controller»<dynamic>> _dataTableControllers = {};\n") } else { "" };
    // internalGenerateStateInfo (0x49d818) disposes the table's controller with the page.
    let table_dispose = if has_table { "    for (final controller in _dataTableControllers.values) { controller.dispose(); }\n" } else { "" };
    // generateShaderAnimStateInfo (0x49ecb0): a running flag per shader a Shader Animation
    // action drives (`bool <name>ShaderAnimRunning = false;`), kept here in one map by widget id.
    let shader_flags = if serde_json::to_string(root).unwrap_or_default().contains("\"shader_animation\"")
        || crate::action::shader_animation_targets(project).iter().any(|id| id.parse().ok().and_then(|id| root.find(id)).is_some()) {
        "  final Map<String, bool> _shaderAnimRunning = {};\n"
    } else {
        ""
    };
    // The controllers the widget actions reach (actions::controller_fields).
    let tables = format!("{tables}{shader_flags}{}", crate::action::controller_fields(project, root));
    // The Expandables' controllers (ExpandableCodeGen: ExpandableNotifier's controller, which Toggle Expandable
    // toggles), disposed with the page.
    let mut has_expandable = calls.contains("toggle_expandable");
    root.walk(&mut |n| has_expandable |= n.kind == Kind::Expandable);
    let tables = if has_expandable { format!("{tables}  final Map<String, ExpandableController> _expandableControllers = {{}};\n") } else { tables };
    let table_dispose = if has_expandable { format!("{table_dispose}    for (final controller in _expandableControllers.values) {{ controller.dispose(); }}\n") } else { table_dispose.to_string() };
    // On Scroll Direction Changed remembers each list's last direction (scrollLastDirectionFieldName 0x45d7a4).
    let directions = if crate::widget::list_view::uses_scroll_direction_trigger(root) { "  final Map<String, ScrollDirection> _scrollLastDirections = {};\n" } else { "" };
    // internalGenerateStateInfo (0x49bad4): the values a page reads from its lists.
    let mut reads = (false, false, false);
    root.walk(&mut |n| {
        if n.kind == Kind::ListView {
            reads.0 |= root_reads(root, n.id, &PIXEL_STATES);
            reads.1 |= root_reads(root, n.id, &["_ScrollDirection_"]);
            reads.2 |= root_reads(root, n.id, &ITEM_STATES);
        }
    });
    let mut list_values = String::new();
    if reads.0 {
        list_values.push_str("  final Map<String, double> _scrollOffsets = {};\n  final Map<String, double> _scrollMaxExtents = {};\n  final Map<String, double> _scrollOffsetsRebuilt = {};\n");
    }
    if reads.1 {
        list_values.push_str(&names.apply("  final Map<String, «scroll_direction»> _scrollDirections = {};\n"));
    }
    if reads.2 {
        list_values.push_str("  final Map<String, int> _firstVisibleIndexes = {};\n  final Map<String, int> _lastVisibleIndexes = {};\n  final Map<String, List<int>> _visibleIndexes = {};\n  final Map<String, bool> _itemPositionsAttached = {};\n");
    }
    let directions = format!("{directions}{list_values}");
    let positioned = if has_positioned {
        "  final Map<String, ItemScrollController> _itemScrollControllers = {};\n  final Map<String, ItemPositionsListener> _itemPositionsListeners = {};\n"
    } else {
        ""
    };
    root.walk(&mut |n| {
        let Some(own) = crate::widget::value(n.kind) else { return };
        if let Some(initial) = own.initial { defaults.push(format!("'{}': {}", n.id, initial(n))); }
        if own.focus { focus.push(format!("'{}': FocusNode()", n.id)); }
    });
    // Signature controllers live in the state, keyed by widget id, so Clear Signatures
    // and Upload Signature can reach them (createClearSignatureCode 0x1141cc0).
    format!("  final Map<String, dynamic> _values = {{{}}};\n  final Map<String, FocusNode> _focus = {{{}}};\n  final Map<String, dynamic> _signatures = {{}};\n  final Map<String, dynamic> _eventSubscriptions = {{}};\n  final Map<String, PageController> _pageControllers = {{}};\n  final Map<String, ScrollController> _scrollControllers = {{}};\n{}{}{}{}{}  void _variableChanged() {{ if (mounted) setState(() {{}}); }}\n  @override\n  void dispose() {{\n    {variable_services}.removeListener(_variableChanged);\n    for (final node in _focus.values) {{ node.dispose(); }}\n    for (final signature in _signatures.values) {{ signature.dispose(); }}\n    for (final subscription in _eventSubscriptions.values) {{ subscription.cancel(); }}\n    for (final controller in _pageControllers.values) {{ controller.dispose(); }}\n    for (final controller in _scrollControllers.values) {{ controller.dispose(); }}\n{}    super.dispose();\n  }}\n", defaults.join(", "), focus.join(", "), carousels, positioned, start_at_end, directions, tables, table_dispose, variable_services = names.variable_services)
}
