//! Set from Variable sources, configured values and export support.
//! Rules: original 7.2.41 random_data module, recorded in evidence/variable-sources-deep.
use crate::{bindings::{Argument, Binding, Bindings, Choice, Input, Source}, model::*, render::Runtime};
use egui::{RichText, Ui, Vec2};
use std::collections::BTreeMap;

// Original 7.2.41 random date fallback, 0x1058014 / PP+0x3a968.
const RANDOM_DATE_MAX_EPOCH_SECONDS: i64 = 1735689600;

fn arg(key: &str, label: &str, ty: VarType, default: &str) -> Argument {
    Argument { key: key.into(), label: label.into(), ty, default: default.into(), options: vec![] }
}
fn options(key: &str, label: &str, values: &[&str]) -> Argument {
    let mut a = arg(key, label, VarType::String, values[0]);
    a.options = values.iter().map(|s| (*s).into()).collect(); a
}
fn configured(source: Source, name: &str, ty: VarType, parameters: Vec<Argument>) -> Choice {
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
        if label == "Is User Logged In" && crate::settings::get(project, "auth.enabled", "false") != "true" {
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
            arg(&p.name, &format!("{} ({}){}", p.name, crate::custom::ty(&p.ty, p.is_list, p.nullable), if p.nullable { " · optional" } else { "" }), ty,
                if p.is_list { "[]" } else if p.nullable { "null" } else { default_value(ty) })
        }).collect());
        c.is_list = f.return_list;
        c.available = crate::sources::source_error(f, &project.custom_code).is_none();
        c.hint = crate::sources::source_error(f, &project.custom_code).unwrap_or("").into();
        out.push(c);
    }
    // Original FFRevenueCatVariable_VariableType: six defined values.
    for (name, ty, list) in [("Current Offering", DataType, false), ("All Offerings", DataType, false),
        ("Active Entitlement IDs", String, true), ("Customer Info", DataType, false),
        ("Original App User ID", String, false), ("Has Active Subscription", Boolean, false)] {
        let mut c = Choice::new(Source::RevenueCat, name, ty); c.is_list = list;
        c.binding.ty = Some(ty);
        c.available = crate::settings::get(project, "revenuecat.enabled", "false") == "true";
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
        c.available = crate::settings::get(project, "firebase.remote_config", "false") == "true";
        c.hint = "Uses the configured in-app default until Firebase provides a value.".into(); out.push(c);
    }
}

/// The type of a widget's own value (Set from Variable › Widget State), None for a widget without one.
pub fn value_type(kind: Kind) -> Option<VarType> {
    use VarType::*;
    match kind {
        Kind::TextField | Kind::DropDown | Kind::RadioButton | Kind::ChoiceChips | Kind::PinCode => Some(String),
        Kind::Checkbox | Kind::Switch | Kind::CheckboxListTile | Kind::SwitchListTile | Kind::ToggleIcon => Some(Boolean),
        Kind::Slider | Kind::RatingBar | Kind::CountController => Some(Double),
        Kind::Calendar => Some(DateTime),
        // The place chosen (crate::widgets::place_picker, an Place).
        Kind::PlacePicker => Some(GooglePlace), _ => None,
    }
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

fn widget_choices(n: &Node, out: &mut Vec<Choice>) {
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
            if ITEM_STATES.contains(&state) && !crate::actions::supports_item_branch(n) {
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
const TABLE_VALUES: [(&str, &str, VarType, bool); 4] = [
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
fn list_value_dart(names: &crate::codegen::Names, id: &str, state: &str) -> String {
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
fn table_value_dart(id: &str, state: &str) -> String {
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

pub fn variables_editor(ui: &mut Ui, title: &str, values: &mut Vec<Variable>, remote: bool) {
    ui.push_id(title, |ui| {
        ui.label(title);
        if ui.small_button(if remote { "+ Add Parameter" } else { "+ Add Token" }).clicked() {
            let name = (1..).map(|i| format!("{}{}", if remote { "parameter" } else { "token" }, i)).find(|name| !values.iter().any(|v| &v.name == name)).unwrap();
            values.push(Variable::new(&name, VarType::String, ""));
        }
        let mut remove = None;
        let names: Vec<_> = values.iter().map(|v| v.name.clone()).collect();
        for (i, value) in values.iter_mut().enumerate() {
            value.is_list = false;
            ui.push_id(("parameter", i), |ui| {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut value.name).hint_text("Name").desired_width((ui.available_width() - 30.0).max(80.0)));
                        if ui.small_button("×").clicked() { remove = Some(i); }
                    });
                    if !valid_identifier(&value.name) || names.iter().enumerate().any(|(j, n)| j != i && n == &value.name) { ui.colored_label(crate::app::RED, "Enter a unique parameter name."); }
                    egui::ComboBox::from_id_salt("type").selected_text(if remote && value.ty == VarType::DataType { "JSON" } else { value.ty.label() }).show_ui(ui, |ui| {
                        for ty in VarType::ALL {
                            if !remote || matches!(ty, VarType::String | VarType::Integer | VarType::Double | VarType::Boolean | VarType::DataType) {
                                if ui.selectable_value(&mut value.ty, ty, if remote && ty == VarType::DataType { "JSON" } else { ty.label() }).changed() { value.default = default_value(ty).into(); }
                            }
                        }
                    });
                    ui.label(RichText::new("Default Value").size(11.5).color(crate::app::MUTED));
                    if value.ty == VarType::Boolean { let mut checked = value.default == "true"; if ui.checkbox(&mut checked, "True").changed() { value.default = checked.to_string(); } }
                    else { ui.add(egui::TextEdit::singleline(&mut value.default).desired_width(f32::INFINITY)); }
                });
            });
        }
        if let Some(i) = remove { values.remove(i); }

    });
}

fn polymorphic(source: Source) -> bool {
    matches!(source, Source::Responsive | Source::Conditional | Source::InlineFunction | Source::CustomExpression)
}
pub fn type_compatible(expected: VarType, actual: VarType) -> bool {
    expected == actual || expected == VarType::Double && actual == VarType::Integer
        || expected == VarType::String && matches!(actual, VarType::ImagePath | VarType::Enum)
}
fn usable(c: &Choice, ty: VarType) -> bool {
    // crossesStringMediaLine / baseVariableErrorMessage: 0x205ba30 / 0x23f6b80.
    if matches!(c.binding.source, Source::Random | Source::Sample)
        && matches!((ty, c.ty), (VarType::String, VarType::ImagePath) | (VarType::ImagePath, VarType::String)) { return false; }
    c.available && (polymorphic(c.binding.source) || type_compatible(ty, c.ty)
        || ty == VarType::String || c.is_list && matches!(ty, VarType::Integer | VarType::Boolean) || c.ty == VarType::DataType)
}
fn prepare(c: &Choice, ty: VarType) -> Choice {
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
struct Draft { choice: Choice, error: String }

#[derive(Clone, Debug, PartialEq, Eq)]
struct PickerRow { source: Source, name: Option<String> }
#[derive(Clone, Default)]
struct PickerNavigation { cursor: Option<PickerRow>, index: Option<usize>, query: String }

fn source_is_direct(source: Source) -> bool {
    matches!(source, Source::Responsive | Source::Conditional | Source::InlineFunction | Source::CustomExpression | Source::CombineText)
}

// Original _onV2KeyEvent 0x1648f78 wraps vertical movement, consumes Tab,
// activates with Enter and opens/closes groups with the horizontal arrows.
fn move_cursor(rows: &[PickerRow], cursor: Option<&PickerRow>, down: bool) -> Option<PickerRow> {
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
fn resolve_cursor(rows: &[PickerRow], navigation: &PickerNavigation, choices: &[Choice], expected: VarType) -> Option<PickerRow> {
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

fn saved_choice(binding: &Binding, choices: &[Choice], expected: VarType) -> Option<Choice> {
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

/// The full source catalogue stays discoverable even if a project has no values yet.
pub fn picker(ui: &mut Ui, expected: VarType, key: &str, bindings: &mut Bindings, choices: &[Choice], title: &str) {
    use crate::app::{MUTED, TEXT};
    // Supplied picture 2 uses a 32 px source pitch and 13 px labels.
    ui.spacing_mut().item_spacing.y = 2.0;
    let draft_id = ui.make_persistent_id("variable_draft");
    let mut draft = ui.data(|d| d.get_temp::<Draft>(draft_id));
    let mut clear_draft = false;
    // A Custom Code Expression has its own editor (01-page/91-variable-code-expression).
    if let Some(d) = draft.as_mut().filter(|d| d.choice.binding.source == Source::CustomExpression && d.choice.binding.name != "__comparison") {
        match expression_editor(ui, d, title, expected) {
            Some(true) => {
                d.error = validate(&d.choice.binding).unwrap_or_default();
                if d.error.is_empty() { bindings.insert(key.into(), d.choice.binding.clone()); clear_draft = true; ui.close(); }
            }
            Some(false) => { clear_draft = true; }
            None => {}
        }
        if clear_draft { draft = None; }
        ui.data_mut(|data| { if let Some(draft) = draft { data.insert_temp(draft_id, draft); } else { data.remove::<Draft>(draft_id); } });
        return;
    }
    ui.horizontal(|ui| {
        if draft.is_some() && ui.small_button("‹").on_hover_text("Back to sources").clicked() { draft = None; }
        ui.label(RichText::new(title).family(egui::FontFamily::Name("storyboard-bold".into())).size(13.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { if ui.small_button("×").on_hover_text("Close").clicked() { clear_draft = true; ui.close(); } });
    });
    ui.label(RichText::new(format!("Type: {}", expected.label())).color(MUTED).size(12.0));
    if let Some(d) = &mut draft {
        ui.separator();
        ui.label(RichText::new(&d.choice.label).color(TEXT).strong());
        if !d.choice.hint.is_empty() { ui.label(RichText::new(&d.choice.hint).color(MUTED).size(11.5)); }
        // Leave room for validation and Confirm/Cancel when the dialog is resized.
        let height = (ui.available_height() - 84.0).max(24.0);
        let scroll = egui::ScrollArea::vertical().id_salt("variable_parameters").max_height(height).show(ui, |ui| {
            parameters(ui, &mut d.choice, expected, choices);
        });
        ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("variable_scroll_rect"), scroll.inner_rect));
        if !d.error.is_empty() { ui.colored_label(crate::app::RED, &d.error); }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() { clear_draft = true; ui.close(); }
            if ui.add(egui::Button::new("Confirm").fill(crate::app::ACCENT)).clicked() {
                d.error = validate(&d.choice.binding).unwrap_or_default();
                if d.error.is_empty() { bindings.insert(key.into(), d.choice.binding.clone()); clear_draft = true; ui.close(); }
            }
        });
    } else {
        let search_id = ui.make_persistent_id("variable_search");
        let mut search = ui.data(|d| d.get_temp::<String>(search_id).unwrap_or_default());
        let navigation_id=ui.make_persistent_id("variable_navigation");
        let rows_id=navigation_id.with("rows");
        let mut navigation=ui.data(|d|d.get_temp::<PickerNavigation>(navigation_id).unwrap_or_default());
        let previous=ui.data(|d|d.get_temp::<Vec<PickerRow>>(rows_id).unwrap_or_default());
        let mut keys=vec![];
        ui.input_mut(|input|input.events.retain(|event| {
            if let egui::Event::Key{key,pressed:true,repeat,modifiers,..}=event {
                if !modifiers.command && !modifiers.ctrl && !modifiers.alt &&
                    (matches!(key,egui::Key::ArrowDown|egui::Key::ArrowUp|egui::Key::Enter|egui::Key::Tab)
                    || search.is_empty() && navigation.cursor.is_some() && matches!(key,egui::Key::ArrowLeft|egui::Key::ArrowRight)) {
                    if !repeat || matches!(key,egui::Key::ArrowDown|egui::Key::ArrowUp) {keys.push(*key);}
                    return false;
                }
            }
            true
        }));
        let mut activate=None;
        let mut group_action=None;
        let mut reveal=false;
        for key in keys {
            use egui::Key;
            if key!=Key::Tab {navigation.cursor=resolve_cursor(&previous,&navigation,choices,expected);}
            match key {
                Key::ArrowDown | Key::ArrowUp => {navigation.cursor=move_cursor(&previous,navigation.cursor.as_ref(),key==Key::ArrowDown);reveal=true;}
                Key::Enter => activate=navigation.cursor.clone(),
                Key::ArrowRight => if let Some(cursor)=&navigation.cursor {
                    if cursor.name.is_none() && !source_is_direct(cursor.source) {
                        let child=previous.iter().find(|row|row.source==cursor.source && row.name.is_some());
                        if let Some(child)=child {navigation.cursor=Some(child.clone());reveal=true;}
                        else {group_action=Some((cursor.source,true));}
                    }
                },
                Key::ArrowLeft => if let Some(cursor)=&navigation.cursor {
                    if cursor.name.is_some() {navigation.cursor=Some(PickerRow{source:cursor.source,name:None});reveal=true;}
                    else if !source_is_direct(cursor.source) {group_action=Some((cursor.source,false));}
                },
                _=>{},
            }
        }
        ui.add_space(8.0);
        crate::left::search_box(ui, &mut search, "Search variables");
        ui.data_mut(|d| d.insert_temp(search_id, search.clone()));
        if navigation.query!=search {navigation.query=search.clone();navigation.cursor=None;navigation.index=None;activate=None;group_action=None;}
        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new("SOURCE").family(egui::FontFamily::Name("storyboard-bold".into())).color(MUTED).size(11.0));
        ui.add_space(6.0);
        // The original stores the typed term without trimming (0x164c078),
        // then filters the hierarchy with fastSearch + literal matches.
        let query = search; let mut found = 0;
        // Original resize bars change height, so scrolling follows the actual body.
        let footer = if bindings.contains_key(key) { 70.0 } else { 0.0 };
        let height = (ui.available_height() - footer).max(24.0);
        let mut rows=vec![];
        let mut cursor_rect=None;
        // A thin bar over the list, shown while it scrolls (01-page/78-variable-liste-bas).
        ui.spacing_mut().scroll = egui::style::ScrollStyle { bar_width: 4.0, floating_width: 3.0, dormant_handle_opacity: 0.0, dormant_background_opacity: 0.0,
            active_background_opacity: 0.0, interact_background_opacity: 0.0, ..egui::style::ScrollStyle::floating() };
        let scroll = egui::ScrollArea::vertical().id_salt("variable_sources").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            // « Conditions » heads the list of a Boolean (03-column/68-conditional-unset-clic): a comparison.
            if expected == VarType::Boolean && (query.is_empty() || crate::palette_search::variable_matches("Conditions", &query)) {
                found += 1;
                let response = ui.push_id("Conditions", |ui| plain_row(ui, "Conditions", '\u{e1c4}', Trail::Chevron(false))).inner;
                if response.clicked() { draft = Some(Draft { choice: conditions_choice(), error: String::new() }); }
            }
            // An Uploaded File (Bytes) has neither Responsive Value nor Inline Function, and Design Tokens after the custom
            // classes (25-image/14-type-uploaded-file).
            let uploaded = expected == VarType::UploadedFile;
            let order: Vec<Source> = if uploaded {
                let mut o: Vec<Source> = Source::ALL.iter().copied().filter(|s| !matches!(s, Source::Responsive | Source::InlineFunction | Source::DesignToken)).collect();
                let at = o.iter().position(|s| *s == Source::Constant).unwrap_or(o.len());
                o.insert(at, Source::DesignToken);
                o
            } else { Source::ALL.to_vec() };
            for source in order {
                if matches!(source, Source::ComponentParameter | Source::ComponentState | Source::PageState | Source::AppState | Source::Environment | Source::BackendQuery | Source::DynamicItem
                    | Source::WidgetState | Source::WidgetFocus)
                    && !choices.iter().any(|c| c.binding.source == source) { continue; }
                if source == Source::CombineText && expected != VarType::String { continue; }
                // Revenue Cat only once it is set up, the language code only for a String (01-page/77-…: not for a Double).
                if source == Source::RevenueCat && !choices.iter().any(|c| c.binding.source == source && c.available) { continue; }
                if source == Source::Internationalization && expected != VarType::String { continue; }
                // Custom Enum and Custom Class Static Fields/Methods come before Constants (01-page/78-variable-liste-bas).
                if source == (if uploaded { Source::DesignToken } else { Source::Constant }) {
                    for (name, glyph) in [("Custom Enum", '\u{e093}'), ("Custom Class Static Fields/Methods", '\u{e093}')] {
                        if !query.is_empty() && !crate::palette_search::variable_matches(name, &query) { continue; }
                        found += 1;
                        let gid = ui.make_persistent_id(("variable_group", name));
                        let mut open = ui.data(|d| d.get_temp::<bool>(gid).unwrap_or(false));
                        let response = ui.push_id(name, |ui| plain_row(ui, name, glyph, Trail::Chevron(open))).inner;
                        if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(gid, open)); }
                        if open { empty_row(ui, "No options available"); }
                    }
                }
                let group_match = crate::palette_search::variable_matches(source.label(), &query);
                let matching: Vec<_> = choices.iter().filter(|c| c.binding.source == source
                    && (group_match || crate::palette_search::variable_matches(&c.label, &query))).collect();
                if !query.is_empty() && matching.is_empty() && !group_match { continue; }
                found += 1;
                let direct = source_is_direct(source);
                let row=PickerRow{source,name:None};rows.push(row.clone());
                let selected=navigation.cursor.as_ref()==Some(&row);
                if direct {
                    let c = matching.first().copied();
                    let response=ui.push_id(source.label(), |ui| source_row(ui, source, false,selected)).inner;
                    if selected {cursor_rect=Some(response.rect);}
                    if reveal && selected {response.scroll_to_me(None);}
                    if response.hovered() && ui.input(|i|i.pointer.delta()!=Vec2::ZERO) {navigation.cursor=Some(row.clone());}
                    if response.clicked() || activate.as_ref()==Some(&row) {
                        navigation.cursor=Some(row);
                        if let Some(c) = c { draft = Some(Draft { choice: prepare(c, expected), error: String::new() }); }
                    }
                } else {
                    let id = ui.make_persistent_id(("variable_group", source.label()));
                    // Searching reveals matches without changing the expansion
                    // chosen in the unfiltered list. Keep a separate transient
                    // state so filtered groups can still be opened and closed.
                    let searching = !query.is_empty();
                    let search_group_id = id.with("search");
                    let auto = matching.iter().any(|c| bindings.get(key) == Some(&c.binding));
                    let mut open = if searching {
                        ui.data(|d| d.get_temp::<(String, bool)>(search_group_id))
                            .filter(|(previous, _)| previous == &query)
                            .map(|(_, open)| open).unwrap_or(true)
                    } else { ui.data(|d| d.get_temp::<bool>(id).unwrap_or(auto)) };
                    let response=ui.push_id(source.label(), |ui| source_row(ui, source, open,selected)).inner;
                    if selected {cursor_rect=Some(response.rect);}
                    if reveal && selected {response.scroll_to_me(None);}
                    if response.hovered() && ui.input(|i|i.pointer.delta()!=Vec2::ZERO) {navigation.cursor=Some(row.clone());}
                    let toggled = response.clicked() || activate.as_ref()==Some(&row);
                    if toggled { open = !open;navigation.cursor=Some(row.clone()); }
                    let forced=group_action.filter(|(group,_)|*group==source).map(|(_,value)|value);
                    if let Some(value)=forced {open=value;}
                    if toggled || searching || forced.is_some() {
                        ui.data_mut(|d| {
                            if searching { d.insert_temp(search_group_id, (query.clone(), open)); }
                            else { d.insert_temp(id, open); }
                        });
                    }
                    if open {
                        let body = ui.vertical(|ui| {
                            match source {
                                // « + Create New … » where the original offers to make one (81-, 84-variable-*).
                                Source::PageParameter if matching.is_empty() => if create_row(ui, "Create New Page Parameter").clicked() {
                                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("variable_create_page_parameter"), true)); clear_draft = true; ui.close();
                                },
                                Source::CustomFunction if matching.is_empty() => if create_row(ui, "Create New Function").clicked() {
                                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("variable_create_function"), true)); clear_draft = true; ui.close();
                                },
                                // The original's built-in constant (90-variable-constants).
                                Source::Constant => {
                                    let enabled = expected == VarType::String;
                                    if child_row(ui, "Empty String", VarType::String, false, enabled, false).clicked() && enabled {
                                        let mut b = Binding::new(Source::CustomExpression, CODE); b.ty = Some(VarType::String);
                                        b.args.insert("expression".into(), Input::literal(VarType::String, "''"));
                                        bindings.insert(key.into(), b); ui.close();
                                    }
                                }
                                _ if matching.is_empty() => empty_row(ui, if matches!(source, Source::PageParameter | Source::CustomFunction | Source::Constant) { empty_message(source) } else { "No options available" }),
                                _ => {}
                            }
                            for c in matching {
                                let row=PickerRow{source,name:Some(c.binding.name.clone())};rows.push(row.clone());
                                let selected=navigation.cursor.as_ref()==Some(&row);
                                let enabled = usable(c, expected);
                                let response = child_row(ui, &c.label, c.ty, c.is_list, enabled, selected);
                                let response = response.on_hover_text(if c.hint.is_empty() { format!("{}{}", c.ty.label(), if c.is_list { " · List" } else { "" }) } else { c.hint.clone() });
                                if selected {cursor_rect=Some(response.rect);}
                                if reveal && selected {response.scroll_to_me(None);}
                                if response.hovered() && ui.input(|i|i.pointer.delta()!=Vec2::ZERO) {navigation.cursor=Some(row.clone());}
                                if response.clicked() || enabled && activate.as_ref()==Some(&row) {
                                    navigation.cursor=Some(row);
                                    if c.parameters.is_empty() && !c.is_list && type_compatible(expected, c.ty) {
                                        bindings.insert(key.into(), c.binding.clone()); ui.close();
                                    } else { draft = Some(Draft { choice: prepare(c, expected), error: String::new() }); }
                                }
                            }
                        });
                        // A click opens a source in place (01-page/85-variable-random-data); the keys bring it into view.
                        if activate.as_ref()==Some(&row) || forced==Some(true) {
                            // 0x1615a14 reveals descendants at the end and keeps
                            // their parent visible at the start. When the subtree
                            // exceeds the viewport, anchor its parent at the top.
                            let subtree=response.rect.union(body.response.rect);
                            if subtree.height()>height {response.scroll_to_me(Some(egui::Align::Min));}
                            else {ui.scroll_to_rect(subtree,None);}
                        }
                    }
                }
            }
            if found == 0 {
                // _buildV2Body 0x1613930–0x1613944, PP+0x1aec60/0x1aec68.
                ui.label(RichText::new(if query.is_empty() {
                    "No variables available"
                } else { "No matching variables" }).color(MUTED));
            }
        });
        ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("variable_scroll_rect"), scroll.inner_rect));
        // The search keeps the focus while the sources are opened and closed (85-, 89-variable-*).
        if ui.input(|i| i.pointer.any_click()) && scroll.inner_rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default())) {
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("variable_search_autofocus"), true));
        }
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::new("variable_scroll_offset"),scroll.state.offset.y);
            data.insert_temp(egui::Id::new("variable_cursor_rect"),cursor_rect);
        });
        if let Some(index)=navigation.cursor.as_ref().and_then(|cursor|rows.iter().position(|row|row==cursor)) {
            navigation.index=Some(index);
        }
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("variable_cursor"),navigation.cursor.as_ref().map(|row|
            (row.source.label().to_owned(),row.name.clone()))));
        ui.data_mut(|data| {data.insert_temp(navigation_id,navigation);data.insert_temp(rows_id,rows);});
        if let Some(binding) = bindings.get(key) {
            ui.separator();
            if ui.button("Edit Variable").clicked() {
                if let Some(c) = saved_choice(binding, choices, expected) {
                    let mut c = prepare(&c, expected); c.binding = binding.clone();
                    draft = Some(Draft { choice: c, error: String::new() });
                }
            }
            if ui.button("Remove Variable").clicked() { bindings.remove(key); ui.close(); }
        }
    }
    if clear_draft { draft = None; }
    ui.data_mut(|d| { if let Some(draft) = draft { d.insert_temp(draft_id, draft); } else { d.remove::<Draft>(draft_id); } });
}

fn source_row(ui: &mut Ui, source: Source, open: bool, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), egui::Sense::click());
    ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("variable_source_row",source.label())),rect));
    if response.hovered() || selected { ui.painter().rect_filled(rect, 4, crate::app::BORDER); }
    crate::variable_icons::paint(source,ui.painter(),rect.left_center()+egui::vec2(8.0,0.0),crate::app::MUTED);
    ui.painter().text(rect.left_center() + egui::vec2(25.0, 0.0), egui::Align2::LEFT_CENTER,
        source.label(), egui::FontId::proportional(13.0), crate::app::TEXT);
    let direct = matches!(source, Source::Responsive | Source::Conditional | Source::InlineFunction | Source::CustomExpression | Source::CombineText);
    // The ⓘ's text under it (01-page/79-, 80-hover-info-*).
    let info = match source {
        Source::Responsive => "Define a variable which depends on the screen width and the break points (under the hood it is still a conditional value and the conditions are customizable)",
        Source::Conditional => "Define a variable which depends on one or more conditions (e.g. if A is true, return B, otherwise return C).",
        _ => "",
    };
    let info_rect = egui::Rect::from_center_size(rect.right_center() - egui::vec2(9.0, 0.0), egui::vec2(18.0, 18.0));
    if !info.is_empty() && ui.rect_contains_pointer(info_rect) && ui.input(|i| i.pointer.time_since_last_movement()) >= 0.35 {
        crate::setup_kit::tooltip_rich(ui.ctx(), egui::pos2(info_rect.center().x, info_rect.bottom() + 3.0), egui::Align2::CENTER_TOP, ("variable_info", source.label()), &[(info, crate::app::TEXT)], 430.0);
    }
    // Supplied picture 2 has no trailing information icon on Inline Function.
    if source != Source::InlineFunction {
        ui.painter().text(rect.right_center() - egui::vec2(9.0, 0.0), egui::Align2::CENTER_CENTER,
            if direct { '\u{e0f9}' } else if open { '\u{e06d}' } else { '\u{e06f}' },
            egui::FontId::new(if direct { 14.0 } else { 12.0 }, egui::FontFamily::Name("lucide-light".into())), crate::app::MUTED);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, source.label()));
    response
}

/// The editor of a Custom Code Expression: the variable's name, the expression (« Expected an identifier. » while
/// empty), its Default Variable Value and UI Builder Display Value, the bin, Cancel and Confirm. Some(confirmed) once
/// a button is pressed (the bin and Cancel: false).
fn expression_editor(ui: &mut Ui, d: &mut Draft, title: &str, expected: VarType) -> Option<bool> {
    use crate::app::{MUTED, TEXT};
    use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind};
    let lucide = |size| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let bold = |size| FontId::new(size, crate::render::bold_family());
    let rule = Color32::from_rgb(0x23, 0x27, 0x2C);
    let edge = Color32::from_rgb(0x2E, 0x34, 0x3B);
    let red = Color32::from_rgb(0xE0, 0x4F, 0x3F);
    let full = ui.max_rect();
    let (left, right) = (full.left(), full.right());
    let w = right - left;
    let mut y = ui.cursor().top();
    let p = ui.painter().clone();
    let hline = |y: f32| p.hline((left - 11.0)..=(right + 11.0), y, Stroke::new(1.0, rule));
    p.text(pos2(left, y + 9.0), Align2::LEFT_CENTER, title, FontId::proportional(12.5), Color32::from_rgb(0xC9, 0xCE, 0xD4));
    p.text(pos2(left, y + 30.0), Align2::LEFT_CENTER, format!("Type: {}", expected.label()), bold(13.0), TEXT);
    y += 52.0; hline(y);
    p.text(pos2(left, y + 23.0), Align2::LEFT_CENTER, "Variable", FontId::proportional(12.5), Color32::from_rgb(0xC9, 0xCE, 0xD4));
    p.text(pos2(left, y + 47.0), Align2::LEFT_CENTER, "Custom Code Expression", bold(13.0), TEXT);
    p.text(pos2(right - 37.0, y + 32.0), Align2::CENTER_CENTER, '\u{e1f9}', lucide(14.0), MUTED);
    p.text(pos2(right - 9.0, y + 32.0), Align2::CENTER_CENTER, '\u{e0b7}', lucide(14.0), MUTED);
    y += 70.0; hline(y);
    p.text(pos2(left, y + 20.0), Align2::LEFT_CENTER, "Use (^ + Space) for suggestions", FontId::proportional(11.0), Color32::from_rgb(0xC9, 0xCE, 0xD4));
    p.text(pos2(right - 7.0, y + 19.0), Align2::CENTER_CENTER, '\u{e47e}', lucide(14.0), MUTED);
    let expression = d.choice.binding.args.entry("expression".into()).or_insert_with(|| Input::literal(VarType::String, ""));
    let code_rect = Rect::from_min_size(pos2(left, y + 30.0), vec2(w, 26.0));
    let focus_id = ui.make_persistent_id("custom_code_expression");
    let focused = ui.memory(|m| m.has_focus(focus_id));
    p.rect(code_rect, 6, Color32::TRANSPARENT, Stroke::new(1.0, if focused { Color32::from_rgb(0x5F, 0x54, 0xF0) } else { edge }), StrokeKind::Inside);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(code_rect.shrink2(vec2(8.0, 1.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add(egui::TextEdit::singleline(&mut expression.value).id(focus_id).frame(false).font(FontId::monospace(12.0)).text_color(TEXT)
        .margin(egui::Margin::ZERO).desired_width(code_rect.width() - 16.0));
    let error = expression_error(&expression.value);
    if let Some(e) = error { p.text(pos2(left, y + 72.0), Align2::LEFT_CENTER, e, FontId::proportional(12.5), red); }
    y += 100.0; hline(y);
    let mut answer = None;
    for (i, (label, key)) in [("Default Variable Value", "default_value"), ("UI Builder Display Value", "display_value")].into_iter().enumerate() {
        let top = y + 22.0 + 75.0 * i as f32;
        p.text(pos2(left, top), Align2::LEFT_CENTER, label, bold(13.0), Color32::from_rgb(0xC9, 0xCE, 0xD4));
        let field = Rect::from_min_size(pos2(left, top + 17.0), vec2(w, 32.0));
        p.rect(field, 6, Color32::TRANSPARENT, Stroke::new(1.0, edge), StrokeKind::Inside);
        let value = d.choice.binding.args.entry(key.into()).or_insert_with(|| Input::literal(expected, ""));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(field.min + vec2(10.0, 1.0), field.max - vec2(30.0, 1.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.add(egui::TextEdit::singleline(&mut value.value).id(ui.make_persistent_id(("custom_code_value", key))).frame(false).text_color(TEXT)
            .margin(egui::Margin::ZERO).desired_width(field.width() - 40.0));
        let x = Rect::from_center_size(pos2(field.right() - 17.0, field.center().y), vec2(18.0, 18.0));
        let xr = ui.interact(x, ui.make_persistent_id(("custom_code_clear", key)), Sense::click());
        p.text(x.center(), Align2::CENTER_CENTER, '\u{e1b2}', lucide(14.0), if xr.hovered() { TEXT } else { MUTED });
        if xr.clicked() { value.value.clear(); }
    }
    let bottom = full.bottom().min(ui.ctx().content_rect().bottom()) - 2.0;
    let trash = Rect::from_center_size(pos2(left + 4.0, bottom - 16.0), vec2(22.0, 22.0));
    let tr = ui.interact(trash, ui.make_persistent_id("custom_code_trash"), Sense::click());
    p.text(trash.center(), Align2::CENTER_CENTER, '\u{e18e}', lucide(13.0), if tr.hovered() { red } else { MUTED });
    let confirm = Rect::from_min_size(pos2(right - 80.0, bottom - 32.0), vec2(80.0, 32.0));
    let cancel = Rect::from_min_size(pos2(confirm.left() - 84.0, bottom - 32.0), vec2(75.0, 32.0));
    let cr = ui.interact(cancel, ui.make_persistent_id("custom_code_cancel"), Sense::click());
    let ok = ui.interact(confirm, ui.make_persistent_id("custom_code_confirm"), Sense::click());
    p.rect(cancel, 6, if cr.hovered() { Color32::from_rgb(0x1E, 0x22, 0x27) } else { Color32::TRANSPARENT }, Stroke::new(1.0, edge), StrokeKind::Inside);
    p.text(cancel.center(), Align2::CENTER_CENTER, "Cancel", FontId::proportional(13.0), TEXT);
    p.rect_filled(confirm, 6, if ok.hovered() { Color32::from_rgb(0x5C, 0x52, 0xE9) } else { Color32::from_rgb(0x4B, 0x39, 0xEF) });
    p.text(confirm.center(), Align2::CENTER_CENTER, "Confirm", FontId::proportional(13.0), Color32::WHITE);
    if tr.clicked() || cr.clicked() { answer = Some(false); }
    if ok.clicked() && error.is_none() { answer = Some(true); }
    if !d.error.is_empty() && error.is_none() { d.error.clear(); }
    answer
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
enum Trail { Chevron(bool) }

/// A source row that is not one of `Source` (« Conditions », « Custom Enum »…), drawn as `source_row`.
fn plain_row(ui: &mut Ui, label: &str, glyph: char, trail: Trail) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 4, crate::app::BORDER); }
    let lucide = |size| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    ui.painter().text(rect.left_center() + egui::vec2(8.0, 0.0), egui::Align2::CENTER_CENTER, glyph, lucide(14.0), crate::app::MUTED);
    ui.painter().text(rect.left_center() + egui::vec2(25.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), crate::app::TEXT);
    let Trail::Chevron(open) = trail;
    ui.painter().text(rect.right_center() - egui::vec2(9.0, 0.0), egui::Align2::CENTER_CENTER, if open { '\u{e06d}' } else { '\u{e06f}' }, lucide(12.0), crate::app::MUTED);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

/// A value of an open source: its type's icon, its label (muted when it does not fit the property), a list's type at the
/// right (« List < String > »), 32 high (83-variable-global-properties).
fn child_row(ui: &mut Ui, label: &str, ty: VarType, list: bool, enabled: bool, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    if enabled && (response.hovered() || selected) { ui.painter().rect_filled(rect, 4, crate::app::BORDER); }
    let color = if enabled { crate::app::TEXT } else { egui::Color32::from_rgb(0x7D, 0x85, 0x8E) };
    ui.painter().text(rect.left_center() + egui::vec2(34.0, 0.0), egui::Align2::CENTER_CENTER, crate::bindings::type_glyph(ty, false),
        egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), color);
    ui.painter().text(rect.left_center() + egui::vec2(51.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), color);
    if list {
        ui.painter().text(rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, format!("List < {} >", ty.label()), egui::FontId::proportional(12.0), crate::app::MUTED);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    response
}

/// « + Create New … » under an empty source.
fn create_row(ui: &mut Ui, label: &str) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 4, crate::app::BORDER); }
    ui.painter().text(rect.left_center() + egui::vec2(34.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e13d}', egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), crate::app::TEXT);
    ui.painter().text(rect.left_center() + egui::vec2(51.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), crate::app::TEXT);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

/// The muted line of an empty source (« No options available »).
fn empty_row(ui: &mut Ui, label: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
    ui.painter().text(rect.left_center() + egui::vec2(25.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), crate::app::MUTED);
}

/// « Conditions »: a comparison of two values (a Boolean's first source).
fn conditions_choice() -> Choice {
    let mut c = Choice::new(Source::InlineFunction, "Conditions", VarType::Boolean);
    let mut b = Binding::new(Source::InlineFunction, "__comparison"); b.ty = Some(VarType::Boolean);
    b.args.insert("left".into(), Input::literal(VarType::String, "")); b.args.insert("right".into(), Input::literal(VarType::String, ""));
    b.args.insert("operator".into(), Input::literal(VarType::String, "=="));
    c.binding = b;
    c.parameters = vec![arg("left", "First Value", VarType::String, ""), options("operator", "Operator", &["==", "!=", ">", ">=", "<", "<="]), arg("right", "Second Value", VarType::String, "")];
    c
}

fn empty_message(source: Source) -> &'static str {
    match source {
        Source::PageParameter => "No page parameters. Add them in Page Parameters.",
        Source::WidgetState | Source::WidgetFocus => "No compatible input widgets on this page.",
        Source::CustomFunction => "No custom functions. Create one in Custom Code.",
        Source::RemoteConfig => "No parameters. Add them in Firebase → Remote Config.",
        Source::Constant => "No constants. Add them in App Values → Constants.",
        _ => "No values defined in this project.",
    }
}

fn input_ui(ui: &mut Ui, key: &str, label: &str, input: &mut Input, choices: &[Choice], options: &[String]) {
    ui.push_id(key, |ui| {
        ui.label(RichText::new(label).color(crate::app::MUTED).size(11.5));
        if input.variable.as_ref().is_some_and(|b| b.name == "__comparison") {
            let mut remove = false;
            ui.group(|ui| {
                let b = input.variable.as_mut().unwrap();
                let mut ty = b.args.get("left").map(|v| v.ty).unwrap_or(VarType::String);
                crate::schema::type_combo(ui, "condition_type", &mut ty);
                for key in ["left", "right"] { let value = b.args.entry(key.into()).or_insert_with(|| Input::literal(ty, default_value(ty))); value.ty = ty; input_ui(ui, key, if key == "left" { "First Value" } else { "Second Value" }, value, choices, &[]); }
                let op = b.args.entry("operator".into()).or_insert_with(|| Input::literal(VarType::String, "=="));
                egui::ComboBox::from_id_salt("operator").selected_text(&op.value).show_ui(ui, |ui| { for op_value in ["==", "!=", ">", ">=", "<", "<="] { ui.selectable_value(&mut op.value, op_value.into(), op_value); } });
                if ui.small_button("Remove Condition").clicked() { remove = true; }
            });
            if remove { input.variable = None; }
            return;
        }
        if !options.is_empty() {
            egui::ComboBox::from_id_salt("option").selected_text(&input.value).show_ui(ui, |ui| {
                for value in options { ui.selectable_value(&mut input.value, value.clone(), value); }
            }); return;
        }
        ui.horizontal(|ui| {
            if let Some(binding) = &input.variable {
                let label = choices.iter().find(|c| c.binding.source == binding.source && c.binding.name == binding.name).map(|c| c.label.as_str()).unwrap_or(&binding.name);
                let width = (ui.available_width() - 35.0).max(40.0);
                ui.add_sized([width, 22.0], egui::Label::new(RichText::new(format!("{} · {label}", binding.source.label())).color(crate::app::ACCENT_HI)).truncate());
                if ui.small_button("×").clicked() { input.variable = None; }
            } else if input.ty == VarType::Boolean { let mut value = input.value == "true"; if ui.checkbox(&mut value, "True").changed() { input.value = value.to_string(); } }
            else {
                let response = ui.add(egui::TextEdit::singleline(&mut input.value).desired_width((ui.available_width() - 70.0).max(40.0)));
                ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("variable_argument", key)), response.rect));
            }
            if key != "expression" && key != "path" {
                ui.menu_button("ƒ", |ui| {
                    ui.label("Set from Variable");
                    if input.ty == VarType::Boolean && ui.button("Condition").clicked() {
                        let mut b = Binding::new(Source::InlineFunction, "__comparison"); b.ty = Some(VarType::Boolean);
                        b.args.insert("left".into(), Input::literal(VarType::String, "")); b.args.insert("right".into(), Input::literal(VarType::String, ""));
                        b.args.insert("operator".into(), Input::literal(VarType::String, "==")); input.variable = Some(Box::new(b)); ui.close();
                    }
                    for source in Source::ALL {
                        let matching: Vec<_> = choices.iter().filter(|c| c.binding.source == source && c.available && !c.is_list && c.parameters.is_empty() && !polymorphic(c.binding.source) && type_compatible(input.ty, c.ty)).collect();
                        if !matching.is_empty() { ui.menu_button(source.label(), |ui| {
                            for c in matching { if ui.button(&c.label).clicked() { input.variable = Some(Box::new(c.binding.clone())); ui.close(); } }
                        }); }
                    }
                });
            }
        });
    });
}

fn parameters(ui: &mut Ui, c: &mut Choice, expected: VarType, choices: &[Choice]) {
    ui.label(RichText::new(format!("Return Type: {}", expected.label())).size(11.5).color(crate::app::MUTED));
    if c.is_list {
        let ops: &[&str] = if expected == VarType::Boolean { &["Is Set and Not Empty"] } else if expected == VarType::Integer { &["Number of Items", "Item at Index", "First Item", "Last Item"] }
            else { &["Item at Index", "First Item", "Last Item"] };
        egui::ComboBox::from_id_salt("list_operation").selected_text(&c.binding.operation).show_ui(ui, |ui| {
            for op in ops { ui.selectable_value(&mut c.binding.operation, (*op).into(), *op); }
        });
        if c.binding.operation == "Item at Index" { input_ui(ui, "index", "Index", c.binding.args.entry("index".into()).or_insert_with(|| Input::literal(VarType::Integer, "0")), choices, &[]); }
    }
    if c.binding.source == Source::Conditional {
        let count = c.binding.args.keys().filter(|k| k.starts_with("if")).count();
        for i in 0..count {
            for (key, label, ty) in [(format!("if{i}"), if i == 0 { "IF" } else { "ELSE IF" }, VarType::Boolean), (format!("then{i}"), "THEN", expected)] {
                let input = c.binding.args.entry(key.clone()).or_insert_with(|| Input::literal(ty, default_value(ty)));
                input_ui(ui, &key, label, input, choices, &[]);
            }
            if i > 0 && ui.small_button(format!("Remove condition {}", i + 1)).clicked() {
                for j in i..count - 1 { for prefix in ["if", "then"] { if let Some(v) = c.binding.args.remove(&format!("{prefix}{}", j + 1)) { c.binding.args.insert(format!("{prefix}{j}"), v); } } }
                c.binding.args.remove(&format!("if{}", count - 1)); c.binding.args.remove(&format!("then{}", count - 1)); break;
            }
        }
        if ui.small_button("+ Else If").clicked() { c.binding.args.insert(format!("if{count}"), Input::literal(VarType::Boolean, "false")); c.binding.args.insert(format!("then{count}"), Input::literal(expected, default_value(expected))); }
        input_ui(ui, "else", "ELSE", c.binding.args.entry("else".into()).or_insert_with(|| Input::literal(expected, default_value(expected))), choices, &[]);
        return;
    }
    for p in &c.parameters {
        let input = c.binding.args.entry(p.key.clone()).or_insert_with(|| Input::literal(p.ty, &p.default));
        if p.key == "expression" {
            ui.label("Expression");
            let response = ui.add(egui::TextEdit::multiline(&mut input.value).code_editor().desired_rows(4).desired_width(f32::INFINITY));
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("variable_argument", p.key.as_str())), response.rect));
        } else { input_ui(ui, &p.key, &p.label, input, choices, &p.options); }
    }
    if matches!(c.binding.source, Source::InlineFunction | Source::CustomExpression) {
        let keys: Vec<_> = c.binding.args.keys().filter(|k| k.as_str() != "expression").cloned().collect();
        let mut rename = None; let mut remove = None;
        for key in keys {
            ui.push_id(&key, |ui| {
                let mut name = key.clone();
                ui.horizontal(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut name).desired_width(100.0)).changed() && valid_identifier(&name) && !c.binding.args.contains_key(&name) { rename = Some((key.clone(), name)); }
                    crate::schema::type_combo(ui, "argument_type", &mut c.binding.args.get_mut(&key).unwrap().ty);
                    if ui.small_button("×").clicked() { remove = Some(key.clone()); }
                });
                input_ui(ui, &key, "Value", c.binding.args.get_mut(&key).unwrap(), choices, &[]);
            });
        }
        if let Some((old, new)) = rename { if let Some(v) = c.binding.args.remove(&old) { c.binding.args.insert(new, v); } }
        if let Some(key) = remove { c.binding.args.remove(&key); }
        if ui.small_button("+ Add Argument").clicked() {
            let name = (1..).map(|i| format!("var{i}")).find(|k| !c.binding.args.contains_key(k)).unwrap();
            c.binding.args.insert(name, Input::literal(VarType::Double, "0"));
        }
        ui.label(RichText::new("Dart expressions run in Dart Preview and the exported app. The canvas supports basic arithmetic and comparisons.").size(11.0).color(crate::app::MUTED));
    }
    if c.binding.source == Source::CombineText {
        let keys: Vec<_> = c.binding.args.keys().filter(|k| k.starts_with("text") && !matches!(k.as_str(), "text0" | "text1")).cloned().collect();
        for key in keys { input_ui(ui, &key, &format!("Text {}", key.trim_start_matches("text").parse::<usize>().unwrap_or(0) + 1), c.binding.args.get_mut(&key).unwrap(), choices, &[]); }
        if ui.small_button("+ Add Text").clicked() { let count = c.binding.args.keys().filter(|k| k.starts_with("text")).count(); c.binding.args.insert(format!("text{count}"), Input::literal(VarType::String, "")); }
    }
    if matches!(c.binding.source, Source::Global) && c.binding.name == "Current Time" && expected == VarType::String {
        ui.label("Date Format");
        let format = c.binding.args.entry("format".into()).or_insert_with(|| Input::literal(VarType::String, "yyyy-MM-dd"));
        ui.add(egui::TextEdit::singleline(&mut format.value).hint_text("yyyy/MM/dd HH:mm"));
    }
}

fn valid_identifier(name: &str) -> bool {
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

fn node(project: &Project, id: u64) -> Option<&Node> {
    crate::app::find_node(project, id)
}
fn input_value(input: &Input, p: Option<&Project>, rt: &Runtime, viewport: Vec2, dark: bool) -> Option<String> {
    if let Some(b) = &input.variable { evaluate(b, p, rt, viewport, dark) } else { Some(rt.resolve(&input.value)) }
}

/// The name of a Custom Code Expression binding written in `code_expr` (its `expression` argument), its other arguments
/// the variables it reads: an import's generated list (FlutterFlow's filtered, sorted or conditional list values).
pub const CODE: &str = "__code";
/// A Dart expression in the export's names over its arguments (each a variable, `final dynamic <name> = …`), its value
/// dynamic: an import's value (FlutterFlow's functions, operations, conditions: `ff_import_actions`).
pub const DART: &str = "__dart";

pub fn evaluate(b: &Binding, p: Option<&Project>, rt: &Runtime, viewport: Vec2, dark: bool) -> Option<String> {
    let arg = |key: &str| b.args.get(key).and_then(|v| input_value(v, p, rt, viewport, dark));
    let num = |key: &str, default: f64| arg(key).and_then(|v| v.parse::<f64>().ok()).unwrap_or(default);
    let result = match b.source {
        Source::AppState => rt.app_state.get(&b.name).cloned(),
        Source::BackendQuery => rt.constants.get(&format!("query.{}", b.page.unwrap_or(0))).cloned(),
        Source::DynamicItem => rt.constants.get(&format!("dynamic.{}.{}", b.page.unwrap_or(0), b.name)).cloned(),
        Source::PageState | Source::ComponentState => rt.page_state.get(&b.name).cloned().or_else(|| {
            p.and_then(|p| if b.source == Source::ComponentState {
                p.components.iter().filter(|c| b.page.is_none_or(|id| c.id == id)).flat_map(|c| &c.root.inspector.component_state).find(|v|v.name == b.name)
            } else { p.pages.iter().filter(|page|b.page.is_none_or(|id|page.id==id)).flat_map(|page|&page.state).find(|v|v.name==b.name) }).map(|v|v.default.clone())
        }),
        Source::ComponentParameter => {
            let component = p.and_then(|p| p.components.iter().find(|c| b.page.is_none_or(|id| c.id == id)
                && c.root.inspector.component_parameters.iter().any(|v|v.name==b.name)))?;
            let declared = component.root.inspector.component_parameters.iter().find(|v|v.name==b.name);
            rt.constants.get(&format!("component.{}.parameter.{}", component.id, b.name)).cloned()
                .or_else(|| declared.map(|v|v.default.clone()))
                .map(|v| unset_date(v, declared.map(|d| d.ty)))
        }
        Source::PageParameter => {
            let declared = p.and_then(|p| p.pages.iter().filter(|p| b.page.is_none_or(|id| p.id == id)).flat_map(|p| &p.params).find(|v| v.name == b.name));
            rt.constants.get(&format!("parameter.{}", b.name)).cloned().or_else(|| declared.map(|v| v.default.clone()))
                .map(|v| unset_date(v, declared.map(|d| d.ty)))
        }
        Source::Constant => rt.constants.get(&b.name).cloned(),
        Source::Environment => rt.constants.get(&format!("env.{}", b.name)).cloned(),
        Source::Responsive => {
            let category = p.map(|p| p.theme.breakpoints).unwrap_or_default().category(viewport.x);
            arg(["mobile", "tablet", "desktop", "wide"][category])
        }
        Source::Conditional => {
            let mut selected = "else".to_string();
            for i in 0..b.args.len() { if !b.args.contains_key(&format!("if{i}")) { break; } if arg(&format!("if{i}")).as_deref() == Some("true") { selected = format!("then{i}"); break; } }
            arg(&selected)
        }
        Source::Sample if matches!(b.name.as_str(), "Name" | "Image") => random_value(b, rt),
        Source::Sample => arg("value"),
        Source::CombineText => {
            let mut text = String::new();
            for i in 0..b.args.len() { if let Some(value) = arg(&format!("text{i}")) { text.push_str(&value); } }
            Some(text)
        }
        Source::DesignToken => {
            let p = p?;
            if let Some(name) = b.name.strip_prefix("color:") {
                p.theme.colors.iter().find(|c| c.name == name).map(|c| {
                    let c = if dark { c.dark } else { c.light }; format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2])
                })
            } else if let Some(name) = b.name.strip_prefix("font:") { Some(p.theme.style(name).size.to_string()) }
            else { p.design_tokens.iter().find(|v| v.name == b.name).map(|v| v.default.clone()) }
        }
        Source::WidgetState | Source::WidgetFocus => {
            let id = b.name.parse::<u64>().ok()?;
            if b.source == Source::WidgetFocus { rt.constants.get(&format!("focus.{id}")).cloned().or(Some("false".into())) }
            else {
                let n = p.and_then(|p| node(p, id)); let value = rt.vals.get(&id);
                Some(match n.map(|n| n.kind) {
                    Some(Kind::Checkbox | Kind::CheckboxListTile | Kind::Switch | Kind::SwitchListTile | Kind::ToggleIcon) => value.and_then(|v| v.on).unwrap_or_else(|| n.unwrap().props.checked()).to_string(),
                    Some(Kind::Slider | Kind::RatingBar | Kind::CountController) => value.and_then(|v| v.num).unwrap_or_else(|| n.unwrap().props.value()).to_string(),
                    Some(Kind::ChoiceChips) => {
                        let selected: Vec<_> = value.map(|v| if v.multi.is_empty() { v.sel.into_iter().collect() } else { v.multi.clone() }).unwrap_or_default();
                        serde_json::to_string(&selected.iter().filter_map(|i| n.and_then(|n| n.props.options().get(*i))).collect::<Vec<_>>()).ok()?
                    }
                    Some(Kind::DropDown | Kind::RadioButton) => {
                        value.and_then(|v| v.sel).and_then(|i| n.and_then(|n| n.props.options().get(i))).cloned().unwrap_or_default()
                    }
                    _ => value.map(|v| v.text.clone()).unwrap_or_default(),
                })
            }
        }
        Source::Global => match b.name.as_str() {
            "Screen Width" => Some(viewport.x.to_string()), "Screen Height" => Some(viewport.y.to_string()),
            "Fraction of Screen Width" => Some((viewport.x as f64 * num("fraction", 0.5)).to_string()),
            "Fraction of Screen Height" => Some((viewport.y as f64 * num("fraction", 0.5)).to_string()),
            "Is Dark Mode" => Some(dark.to_string()), "Is Light Mode" => Some((!dark).to_string()),
            "Is Android" | "Is iOS" | "Is Web" | "Is On-Screen Keyboard Visible" => Some("false".into()),
            "Is Debug Mode" => Some(cfg!(debug_assertions).to_string()),
            "Current Time" => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
                Some(format_time(now, b.args.get("format").map(|v| v.value.as_str()).unwrap_or("yyyy-MM-ddTHH:mm:ss")))
            }
            "Current Environment" => p.map(|p| crate::schema::env_name(&p.current_env).into()),
            "Auth Token" | "Auth Refresh Token" | "Auth User ID" | "Auth Token Expiry" | "Auth User Data" => Some(rt.constants.get(&format!("global.{}", b.name)).cloned().unwrap_or_default()),
            "Current Route Path" => p.and_then(|p| p.pages.iter().find(|p| b.page == Some(p.id)).or_else(|| p.pages.first()).map(|p| p.route.clone())),
            _ => rt.constants.get(&format!("global.{}", b.name)).cloned(),
        },
        Source::Internationalization => p.map(crate::localization::shown_language),
        Source::RemoteConfig => rt.constants.get(&format!("remote.{}", b.name)).cloned().or_else(|| p.and_then(|p| p.remote_config.iter().find(|v| v.name == b.name).map(|v| v.default.clone()))),
        Source::RevenueCat => rt.constants.get(&format!("revenuecat.{}", b.name)).cloned(),
        Source::Random => random_value(b, rt),
        Source::InlineFunction | Source::CustomExpression => {
            if b.name == "__comparison" {
                return expression(&format!("left {} right", arg("operator")?), &BTreeMap::from([("left".into(), arg("left")?), ("right".into(), arg("right")?)]));
            }
            // Dart (an import's value): computed by the app only.
            if b.name == DART { return None; }
            if b.name == CODE {
                // A code expression over variables (an import's generated list: `code_expr`), each argument a variable.
                let source = b.args.get("expression").map(|v| v.value.clone())?;
                let vars: std::collections::HashMap<String, String> = b.args.iter().filter(|(k, _)| k.as_str() != "expression")
                    .map(|(k, v)| (k.clone(), input_value(v, p, rt, viewport, dark).unwrap_or_default())).collect();
                return crate::code_expr::parse(&source).ok().and_then(|e| crate::code_expr::eval(&e, &vars));
            }
            let vars: BTreeMap<_, _> = b.args.iter().filter(|(k, _)| k.as_str() != "expression").filter_map(|(k, v)| input_value(v, p, rt, viewport, dark).map(|value| (k.clone(), value))).collect();
            expression(arg("expression")?.as_str(), &vars)
        }
        Source::CustomFunction => None, // Executed by the existing Dart Preview, never faked in egui.
    }?;
    match b.operation.as_str() {
        "Number of Items" => Some(serde_json::from_str::<Vec<serde_json::Value>>(&result).ok()?.len().to_string()),
        "Is Set and Not Empty" => Some(serde_json::from_str::<Vec<serde_json::Value>>(&result).ok().is_some_and(|a| !a.is_empty()).to_string()),
        "Item at Index" | "First Item" | "Last Item" => {
            let list: Vec<serde_json::Value> = serde_json::from_str(&result).ok()?;
            let index = if b.operation == "Last Item" { list.len().checked_sub(1)? } else if b.operation == "First Item" { 0 } else { num("index", 0.0).max(0.0) as usize };
            list.get(index).map(json_text)
        }
        "Get JSON Field" => {
            let mut value: serde_json::Value = serde_json::from_str(&result).ok()?;
            for key in arg("path")?.trim_start_matches('$').trim_start_matches('.').replace('[', ".").replace(']', "").split('.').filter(|s| !s.is_empty()) {
                value = if let Ok(i) = key.parse::<usize>() { value.get(i)? } else { value.get(key)? }.clone();
            }
            Some(json_text(&value))
        }
        _ => Some(result),
    }
}
fn json_text(v: &serde_json::Value) -> String { v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()) }

fn sample_names() -> &'static (Vec<String>, Vec<String>) {
    static NAMES: std::sync::OnceLock<(Vec<String>, Vec<String>)> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| (serde_json::from_str(include_str!("sample_first_names.json")).expect("recovered first names"),
        serde_json::from_str(include_str!("sample_last_names.json")).expect("recovered last names")))
}

// Runtime formulas: original contribute 0x1058014, PP+0x3a968 / PP+0x3a970.
// Native preview keeps its stable local PRNG so values do not change every repaint.
fn random_value(b: &Binding, rt: &Runtime) -> Option<String> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    b.name.hash(&mut h); serde_json::to_string(&b.args).ok()?.hash(&mut h); rt.constants.get("__random_seed").hash(&mut h);
    let mut state = h.finish();
    let mut next = || { state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (state >> 11) as f64 / ((1u64 << 53) as f64) };
    let raw = |k: &str| b.args.get(k).map(|v| v.variable.as_ref().and_then(|b| evaluate(b, None, rt, Vec2::ZERO, false)).unwrap_or_else(|| v.value.clone())).unwrap_or_default();
    let num = |k: &str, default: f64| raw(k).parse::<f64>().unwrap_or(default);
    Some(match b.name.as_str() {
        "Random Integer" => { let min = num("min", 0.0).ceil(); let max = num("max", 1000.0).floor(); if max < min { return None; } (min + (next() * (max - min + 1.0)).floor()).to_string() }
        "Random Double" => { let min = num("min", 0.0); let max = num("max", 1000.0); if max < min { return None; } (min + next() * (max - min)).to_string() }
        "Random String" => {
            let mut alphabet = String::new(); for (key, chars) in [("lowercase", "abcdefghijklmnopqrstuvwxyz"), ("uppercase", "ABCDEFGHIJKLMNOPQRSTUVWXYZ"), ("digits", "0123456789")] { if raw(key) == "true" { alphabet.push_str(chars); } }
            if alphabet.is_empty() { return None; }
            let min = num("min_length", 1.0).clamp(0.0, 10000.0) as usize; let max = num("max_length", 10.0).clamp(0.0, 10000.0) as usize;
            if max < min { return None; }
            (0..min + (next() * (max - min + 1) as f64) as usize).map(|_| alphabet.as_bytes()[(next() * alphabet.len() as f64) as usize] as char).collect()
        }
        "Random Color" => format!("#{:02X}{:02X}{:02X}", (next() * 255.0) as u8, (next() * 255.0) as u8, (next() * 255.0) as u8),
        "Image" | "Random Image" => format!("https://picsum.photos/seed/{}/{}/{}", (next() * 1000.0) as u32, num("width", 200.0) as u32, num("height", 200.0) as u32),
        "Name" | "Random Name" => {
            let (first, last) = sample_names(); let kind = raw("name_type"); let mut parts = vec![];
            if kind != "Last Name" { parts.push(first[(next() * first.len() as f64) as usize].as_str()); }
            if kind != "First Name" { parts.push(last[(next() * last.len() as f64) as usize].as_str()); }
            parts.join(" ")
        }
        "Random Date" => {
            let (start, end) = if b.args.contains_key("start") { (date_seconds(&raw("start"))?, date_seconds(&raw("end"))?) }
                else { (0, RANDOM_DATE_MAX_EPOCH_SECONDS) };
            if end < start { return None; }
            format_time(start + (next() * (end - start + 1) as f64) as i64, "yyyy-MM-ddTHH:mm:ss")
        }
        _ => return None,
    })
}

/// Whether `code` changes its local `name` (`++name`, `name--`, `name = …`, `name += …`): the local is then declared
/// without `final` (Cafeza's `++previousQuantity`, a code expression's argument, didn't compile).
pub(crate) fn reassigned(code: &str, name: &str) -> bool {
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

fn literal(input: &Input, project: &Project) -> String {
    if let Some(b) = &input.variable { return dart(b, project); }
    if input.value == "null" { return "null".into(); }
    if let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&input.value) {
        return format!("[{}]", items.iter().map(|v| crate::codegen::state_literal(input.ty, &json_text(v))).collect::<Vec<_>>().join(", "));
    }
    crate::codegen::state_literal(input.ty, &input.value)
}
fn random_dart(b: &Binding, project: &Project) -> String {
    let n = &crate::codegen::Names::STANDARD;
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
    let names = &crate::codegen::Names::STANDARD;
    use VarType::*;
    let arg = |key: &str| b.args.get(key).map(|v| literal(v, project)).unwrap_or_else(|| "null".into());
    let name = crate::codegen::camel(&b.name);
    let q = |s: &str| crate::codegen::state_literal(String, s);
    let raw = match b.source {
        Source::AppState | Source::Constant => crate::codegen::app_state_value(&name),
        // The result of a widget's query (`query<id>`, declared by its builder): null for a widget that has none (an
        // imported value naming a query this build doesn't make), whose name no code declares.
        Source::BackendQuery => match b.page.and_then(|id| crate::app::find_node(project, id)) {
            // A page's own query read from its App Bar or drawers (outside its body's builder): its last result.
            Some(n) if n.inspector.backend.is_some() && OutsideBody::active() && project.pages.iter().any(|p| p.root.id == n.id) => format!("{}.lastResults['{}']", names.backend_query, n.id),
            Some(n) if n.inspector.backend.is_some() => format!("query{}", n.id),
            _ => "null".into(),
        },
        Source::DynamicItem => crate::inspector::dynamic_item_dart(b),
        Source::PageState | Source::ComponentState => name,
        Source::PageParameter | Source::ComponentParameter => {
            let variable = if b.source == Source::ComponentParameter {
                project.components.iter().filter(|c|b.page.is_none_or(|id|c.id==id)).flat_map(|c|&c.root.inspector.component_parameters).find(|v|v.name==b.name)
            } else { project.pages.iter().filter(|p| b.page.is_none_or(|id| p.id == id)).flat_map(|p| &p.params).find(|v| v.name == b.name) };
            let default = variable.map(|v| if v.is_list { crate::codegen::list_literal(v.ty,&v.default) } else { crate::codegen::state_literal(v.ty, &v.default) }).unwrap_or_else(|| "''".into());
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
            if let Some(name) = b.name.strip_prefix("color:") { crate::codegen::theme_color(name) }
            else if let Some(name) = b.name.strip_prefix("font:") { format!("({}.fontSize ?? 14.0)", crate::codegen::style(name)) }
            else { project.design_tokens.iter().find(|v| v.name == b.name).map(|v| {
                if v.is_list { crate::codegen::list_literal(v.ty, &v.default) }
                else { crate::codegen::state_literal(v.ty, &v.default) }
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
            "Current Environment" => q(crate::schema::env_name(&project.current_env)),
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
            format!("(_values[{}] ?? {})", q(&b.name), crate::codegen::state_literal(ty, default_value(ty)))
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
            let local = |key: &str| if key.contains('_') { crate::codegen::camel(key) } else { key.to_string() };
            let code = crate::code_expr::parse(source).map(|e| crate::code_expr::dart_dynamic(&e)).unwrap_or_else(|_| "null".into());
            let code = crate::codegen::standard::rename_identifiers(&code, |word| b.args.contains_key(word).then(|| local(word)).filter(|n| n != word));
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
fn widget_type(k: Kind) -> VarType { match k {
    Kind::Checkbox | Kind::CheckboxListTile | Kind::Switch | Kind::SwitchListTile | Kind::ToggleIcon => VarType::Boolean,
    Kind::Slider | Kind::RatingBar | Kind::CountController => VarType::Double, Kind::PlacePicker => VarType::GooglePlace, _ => VarType::String,
} }

#[cfg(test)]
mod tests {
    /// An unset DateTime parameter is the app's `?? DateTime.now()`: the current time as Dart writes it.
    #[test]
    fn an_unset_date_parameter_shows_the_current_time() {
        let v = super::unset_date(String::new(), Some(crate::model::VarType::DateTime));
        // 2026-11-18 09:15:01.123456
        assert_eq!(v.len(), 26, "{v}");
        assert_eq!((&v[4..5], &v[10..11], &v[19..20]), ("-", " ", "."), "{v}");
        assert_eq!(super::unset_date("2020-01-01".into(), Some(crate::model::VarType::DateTime)), "2020-01-01");
        assert_eq!(super::unset_date(String::new(), Some(crate::model::VarType::String)), "");
    }

    use super::*;
    use crate::{app::{FlowApp, LeftTab}, audit::ui_test::{frame, click, click_at}};

    #[test]
    fn recovered_cursor_retains_parent_then_clamps_and_prefers_literal_leaf_matches() {
        let parent=PickerRow{source:Source::Global,name:None};
        let fraction=PickerRow{source:Source::Global,name:Some("Fraction of Screen Width".into())};
        let width=PickerRow{source:Source::Global,name:Some("Screen Width".into())};
        let rows=vec![parent.clone(),fraction.clone(),width.clone()];
        let choices=vec![Choice::new(Source::Global,"Fraction of Screen Width",VarType::Double),
            Choice::new(Source::Global,"Screen Width",VarType::Double)];
        let mut navigation=PickerNavigation{query:"SCREEN WIDTH".into(),..Default::default()};
        assert_eq!(resolve_cursor(&rows,&navigation,&choices,VarType::Double),Some(fraction));
        navigation.query="scren widht".into();
        assert_eq!(resolve_cursor(&rows,&navigation,&choices,VarType::Double),Some(parent.clone()));
        navigation.query.clear();
        assert_eq!(resolve_cursor(&rows,&navigation,&choices,VarType::Double),None);
        navigation.cursor=Some(PickerRow{source:Source::Global,name:Some("removedValue".into())});
        navigation.index=Some(99);
        assert_eq!(resolve_cursor(&rows,&navigation,&choices,VarType::Double),Some(parent));
        navigation.cursor=Some(PickerRow{source:Source::AppState,name:Some("removedValue".into())});
        assert_eq!(resolve_cursor(&rows,&navigation,&choices,VarType::Double),Some(width));
        navigation.index=Some(0);
        assert_eq!(resolve_cursor(&rows,&navigation,&choices,VarType::Double),Some(rows[0].clone()));
        assert_eq!(resolve_cursor(&[],&navigation,&choices,VarType::Double),None);
    }

    fn configured_binding(p: &Project, source: Source, name: &str, ty: VarType) -> Binding {
        let choices = crate::bindings::choices(p, p.pages.first());
        prepare(choices.iter().find(|c| c.binding.source == source && c.binding.name == name).unwrap(), ty).binding
    }
    #[test]
    fn all_reference_sources_remain_discoverable_without_project_data() {
        let p = Project::blank("Sources");
        let choices = crate::bindings::choices(&p, p.pages.first());
        let ctx = egui::Context::default(); crate::setup_style(&ctx); let mut bindings = Bindings::new();
        let mut labels = vec![];
        for _ in 0..3 {
            let out = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(450.0, 1100.0))), ..Default::default() }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| { ui.set_width(310.0); picker(ui, VarType::Double, "width", &mut bindings, &choices, "Set from Variable"); });
            });
            labels = out.shapes.iter().filter_map(|s| if let egui::Shape::Text(t) = &s.shape { Some(t.galley.job.text.clone()) } else { None }).collect();
        }
        for source in [Source::Responsive, Source::PageParameter, Source::DesignToken, Source::Global,
            Source::Conditional, Source::InlineFunction, Source::CustomFunction,
            Source::Random, Source::Sample, Source::RemoteConfig, Source::Constant, Source::CustomExpression] {
            assert!(labels.iter().any(|l| l == source.label()), "Missing {} in {labels:?}", source.label());
        }
        // The sources that don't apply here stay out of the list, as in the original (proprietes 01-page/77…91): no
        // widget state without a selected widget, no Revenue Cat nor language code in a project without them.
        for source in [Source::WidgetState, Source::RevenueCat, Source::Internationalization] {
            assert!(!labels.iter().any(|l| l == source.label()), "{} shown in {labels:?}", source.label());
        }
        assert!(choices.iter().filter(|c| c.binding.source == Source::RevenueCat).all(|c| !c.available));
    }

    #[test]
    fn responsive_and_conditional_values_survive_save_and_drive_real_properties() {
        let mut p = Project::blank("Configured values");
        p.theme.breakpoints = crate::responsive::Breakpoints { small: 480.0, medium: 768.0, large: 1024.0 };
        let mut rt = Runtime::from_project(&p);
        let mut responsive = configured_binding(&p, Source::Responsive, "Responsive Value", VarType::Double);
        for (key, value) in [("mobile", "120"), ("tablet", "220"), ("desktop", "320"), ("wide", "420")] { responsive.args.get_mut(key).unwrap().value = value.into(); }
        let mut props = WidgetProps::default(); props.bindings.insert("width".into(), responsive.clone());
        for (width, expected) in [(479.0, 120.0), (480.0, 220.0), (768.0, 320.0), (1024.0, 420.0)] {
            let resolved = crate::bindings::resolve_in(&props, Some(&p), &rt, egui::vec2(width, 900.0), false); assert_eq!(resolved.width, expected);
        }
        p.app_state.push(Variable::new("enabled", VarType::Boolean, "false"));
        let mut conditional = configured_binding(&p, Source::Conditional, Source::Conditional.label(), VarType::String);
        conditional.args.get_mut("if0").unwrap().variable = Some(Box::new(Binding::new(Source::AppState, "enabled")));
        conditional.args.get_mut("then0").unwrap().value = "Yes".into(); conditional.args.get_mut("else").unwrap().value = "No".into();
        rt.app_state.insert("enabled".into(), "false".into()); assert_eq!(evaluate(&conditional, Some(&p), &rt, Vec2::ZERO, false).as_deref(), Some("No"));
        rt.app_state.insert("enabled".into(), "true".into()); assert_eq!(evaluate(&conditional, Some(&p), &rt, Vec2::ZERO, false).as_deref(), Some("Yes"));
        props.bindings.insert("text".into(), conditional);
        let restored: WidgetProps = serde_json::from_str(&serde_json::to_string(&props).unwrap()).unwrap(); assert_eq!(restored.bindings, props.bindings);
        assert!(dart(&responsive, &p).contains("width < 480"));
        let old: Binding = serde_json::from_str(r#"{"source":"AppState","name":"enabled"}"#).unwrap(); assert_eq!(old, Binding::new(Source::AppState, "enabled"));
    }

    #[test]
    fn widget_state_parameters_and_functions_use_project_definitions() {
        let mut p = Project::blank("Project sources");
        let text = Node::new(Kind::TextField); let id = text.id; p.pages[0].root.children.push(text);
        let mut f = crate::custom::new_file(&p, "Functions"); f.name = "total".into(); f.return_type = "double".into();
        f.parameters = vec![crate::custom::Parameter { name: "amount".into(), ty: "double".into(), ..Default::default() }];
        crate::custom::update_signature(&mut f); p.custom_code.push(f);
        let choices = crate::bindings::choices(&p, p.pages.first());
        let widget = choices.iter().find(|c| c.binding.source == Source::WidgetState && c.binding.name == id.to_string()).unwrap();
        let mut rt = Runtime::from_project(&p); rt.vals.entry(id).or_default().text = "Typed input".into();
        assert_eq!(evaluate(&widget.binding, Some(&p), &rt, Vec2::ZERO, false).as_deref(), Some("Typed input"));
        let mut function = configured_binding(&p, Source::CustomFunction, "total", VarType::Double); function.args.get_mut("amount").unwrap().value = "123.5".into();
        assert_eq!(dart(&function, &p), "functions.total(123.5)");
        p.remote_config.push(Variable::new("discount", VarType::Double, "15.5"));
        assert_eq!(evaluate(&Binding::new(Source::RemoteConfig, "discount"), Some(&p), &rt, Vec2::ZERO, false).as_deref(), Some("15.5"));
        let mut random = configured_binding(&p, Source::Random, "Random String", VarType::String);
        random.args.get_mut("min_length").unwrap().value = "7".into(); random.args.get_mut("max_length").unwrap().value = "3".into(); assert!(validate(&random).is_some());
    }

    #[test]
    fn original_random_and_sample_catalogue_types_and_saved_values() {
        let p = Project::blank("Original sources");
        let choices = crate::bindings::choices(&p, p.pages.first());
        let labels = |source| choices.iter().filter(|c| c.binding.source == source).map(|c| c.label.as_str()).collect::<Vec<_>>();
        assert_eq!(labels(Source::Random), ["Random Integer", "Random Double", "Random String", "Random Date", "Random Color"]);
        assert_eq!(labels(Source::Sample), ["Name", "Image"]);
        let image = choices.iter().find(|c| c.binding.source == Source::Sample && c.label == "Image").unwrap();
        let name = choices.iter().find(|c| c.binding.source == Source::Sample && c.label == "Name").unwrap();
        assert!(usable(image, VarType::ImagePath)); assert!(!usable(image, VarType::String));
        assert!(usable(name, VarType::String)); assert!(!usable(name, VarType::ImagePath));
        let random = configured_binding(&p, Source::Random, "Random String", VarType::String);
        assert_eq!(random.args["min_length"].value, "1"); assert_eq!(random.args["max_length"].value, "10");
        assert_eq!(random.args["lowercase"].value, "true"); assert_eq!(random.args["uppercase"].value, "false"); assert_eq!(random.args["digits"].value, "false");
        let date = configured_binding(&p, Source::Random, "Random Date", VarType::DateTime);
        assert!(date.args.is_empty()); assert_eq!(dart(&date, &p), "randomDate()");
        for source in [Source::Random, Source::Sample] {
            for c in choices.iter().filter(|c| c.binding.source == source) {
                let b = prepare(c, c.ty).binding;
                let saved: Binding = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
                assert_eq!(saved, b); assert!(validate(&saved).is_none());
            }
        }
        let mut old = Binding::new(Source::Sample, "Sample Data"); old.args.insert("value".into(), Input::literal(VarType::String, "Saved sample"));
        assert!(saved_choice(&old, &choices, VarType::String).is_some());
        assert_eq!(evaluate(&old, Some(&p), &Runtime::from_project(&p), Vec2::ZERO, false).as_deref(), Some("Saved sample"));
        assert!(saved_choice(&Binding::new(Source::Random, "Random Name"), &choices, VarType::String).is_some());
        assert!(saved_choice(&Binding::new(Source::Random, "Random Image"), &choices, VarType::ImagePath).is_some());
    }

    #[test]
    fn original_sample_tables_and_random_bounds_drive_preview_and_export() {
        let p = Project::blank("Recovered random"); let mut rt = Runtime::from_project(&p);
        let (first, last) = sample_names(); assert_eq!((first.len(), last.len()), (2000, 1000));
        assert_eq!((&first[0], &last[0]), (&"Jose".to_string(), &"Garcia".to_string()));
        for seed in 0..512 {
            rt.constants.insert("__random_seed".into(), seed.to_string());
            let get = |source, name, ty| random_value(&configured_binding(&p, source, name, ty), &rt).unwrap();
            let image = get(Source::Sample, "Image", VarType::ImagePath);
            let path: Vec<_> = image.split('/').collect(); assert!(path[4].parse::<u32>().unwrap() < 1000); assert_eq!(&path[5..], ["200", "200"]);
            let color = get(Source::Random, "Random Color", VarType::Color);
            for i in [1, 3, 5] { assert!(u8::from_str_radix(&color[i..i+2], 16).unwrap() < 255); }
            let date = get(Source::Random, "Random Date", VarType::DateTime);
            assert!((0..=1_735_689_600).contains(&date_seconds(&date).unwrap()));
            let mut name = configured_binding(&p, Source::Sample, "Name", VarType::String);
            name.args.get_mut("name_type").unwrap().value = "First Name".into(); assert!(first.contains(&random_value(&name, &rt).unwrap()));
            name.args.get_mut("name_type").unwrap().value = "Last Name".into(); assert!(last.contains(&random_value(&name, &rt).unwrap()));
        }
        let export = export_file(&p).text;
        assert!(!export.contains("/*FF_")); assert!(export.contains("1735689600"));
        assert!(export.contains("_random.nextInt(1000)")); assert!(export.contains("_random.nextInt(255)"));
        assert!(export.contains("Estefania") && export.contains("Chowdhury"));
    }

    #[test]
    fn popup_configures_confirms_edits_and_cancels_without_losing_literal() {
        let ctx = egui::Context::default(); let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false); app.screenshot = None;
        let mut p = Project::blank("Variable UI"); let mut button = Node::new(Kind::Button); *button.props.text_mut() = "Original".into(); let id = button.id;
        p.pages[0].root.children.push(button); app.open_project(p, None); app.left = LeftTab::Pages; app.selected = Some(id); app.prop_query = "Button Text".into();
        let size = [1600.0, 1000.0]; for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let pos = ctx.read_response(crate::bindings::button_id(id, "text")).unwrap().rect.center(); click_at(&ctx, &mut app, size, pos);
        click(&ctx, &mut app, size, "Responsive Value"); click(&ctx, &mut app, size, "Confirm");
        assert_eq!(app.selected_node().unwrap().props.bindings["text"].source, Source::Responsive);
        assert_eq!(app.selected_node().unwrap().props.text(), "Original");
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let pos = ctx.read_response(crate::bindings::button_id(id, "text")).unwrap().rect.center();
        click_at(&ctx, &mut app, size, pos); click(&ctx, &mut app, size, "Edit Variable"); click(&ctx, &mut app, size, "Cancel");
        assert_eq!(app.selected_node().unwrap().props.bindings["text"].source, Source::Responsive);
    }

    #[test]
    fn searching_preserves_source_expansion_and_filtered_groups_can_collapse() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Source expansion");
        let button = Node::new(Kind::Button);
        let id = button.id;
        project.pages[0].root.children.push(button);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.prop_query = "width".into();
        let size = [1600.0, 1000.0];
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let pos = ctx.read_response(crate::bindings::button_id(id, "width")).unwrap().rect.center();
        click_at(&ctx, &mut app, size, pos);
        let visible = |app: &mut FlowApp, label: &str| {
            let out = frame(&ctx, app, size, vec![]);
            out.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
                if text.galley.job.text == label && shape.clip_rect.contains(text.pos + text.galley.size()/2.0)))
        };
        let search = |app: &mut FlowApp, query: &str| {
            for _ in 0..4 { frame(&ctx, app, size, vec![]); }
            let rect = ctx.data(|data| data.get_temp::<egui::Rect>(
                egui::Id::new(("search_box_rect", "Search variables")))).unwrap();
            click_at(&ctx, app, size, rect.center());
            frame(&ctx, app, size, vec![egui::Event::Key { key: egui::Key::A, physical_key: None,
                pressed: true, repeat: false, modifiers: egui::Modifiers { command: true, mac_cmd: true, ..Default::default() } }]);
            let event = if query.is_empty() {
                egui::Event::Key { key: egui::Key::Backspace, physical_key: None, pressed: true,
                    repeat: false, modifiers: egui::Modifiers::NONE }
            } else { egui::Event::Text(query.into()) };
            frame(&ctx, app, size, vec![event]);
        };
        assert!(!visible(&mut app, "Current Time"));
        search(&mut app, "Screen Width");
        assert!(visible(&mut app, "Fraction of Screen Width"));
        search(&mut app, "");
        assert!(!visible(&mut app, "Current Time"), "Search must not expand the normal list");
        click(&ctx, &mut app, size, "Global Properties");
        assert!(visible(&mut app, "Current Time"));
        search(&mut app, "Screen Width");
        click(&ctx, &mut app, size, "Global Properties");
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        assert!(!visible(&mut app, "Fraction of Screen Width"), "A filtered group must stay collapsed");
        search(&mut app, "Screen Height");
        assert!(visible(&mut app, "Fraction of Screen Height"));
        search(&mut app, "Screen Width");
        assert!(visible(&mut app, "Fraction of Screen Width"), "A new query must reveal its matches again");
        search(&mut app, "");
        assert!(visible(&mut app, "Current Time"), "Search must retain an already expanded group");
        assert!(app.selected_node().unwrap().props.bindings.is_empty());
        click(&ctx, &mut app, size, "Global Properties");
        let original = app.project.clone();
        frame(&ctx, &mut app, size, vec![egui::Event::Key { key: egui::Key::Delete,
            physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        assert_eq!(app.project, original, "Delete in a picker must not delete a canvas widget");
        frame(&ctx, &mut app, size, vec![egui::Event::Key { key: egui::Key::Escape,
            physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        assert_eq!(app.selected, Some(id), "Escape must first close the picker and retain selection");
        assert!(!egui::Popup::is_any_open(&ctx));
        frame(&ctx, &mut app, size, vec![egui::Event::Key { key: egui::Key::Escape,
            physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE }]);
        frame(&ctx, &mut app, size, vec![egui::Event::Key { key: egui::Key::Escape,
            physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        assert_eq!(app.selected, None, "Canvas Escape must continue to deselect after the picker closes");
    }

    #[test]
    fn sample_image_picker_binds_through_one_image_property_control() {
        let ctx = egui::Context::default(); let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false); app.screenshot = None;
        let mut p = Project::blank("Sample Image UI"); let image = Node::new(Kind::Image); let id = image.id;
        p.pages[0].root.children.push(image); app.open_project(p, None); app.left = LeftTab::Pages; app.selected = Some(id); app.prop_query = "Image".into();
        let size = [1600.0, 1000.0];
        for _ in 0..4 {
            let out = frame(&ctx, &mut app, size, vec![]);
            assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text.contains("First use of widget ID"))));
        }
        let pos = ctx.read_response(crate::bindings::button_id(id, "image_path")).unwrap().rect.center();
        click_at(&ctx, &mut app, size, pos);
        // The original-height popup scrolls. Search for the lower source instead
        // of clicking the old offscreen text shape (which closes the popup).
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let search = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("search_box_rect", "Search variables")))).unwrap();
        click_at(&ctx, &mut app, size, search.center());
        frame(&ctx, &mut app, size, vec![egui::Event::Text("Sample Data".into())]);
        click(&ctx, &mut app, size, "Sample Data");
        // The selected widget is also named Image; choose the source menu's last matching row.
        let out = frame(&ctx, &mut app, size, vec![]);
        let target = out.shapes.iter().rev().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Image" && s.clip_rect.contains(t.pos + t.galley.size()/2.0) => Some(t.pos + t.galley.size()/2.0), _ => None,
        }).unwrap();
        click_at(&ctx, &mut app, size, target); click(&ctx, &mut app, size, "Confirm");
        let binding = &app.selected_node().unwrap().props.bindings["image_path"];
        assert_eq!(binding.source, Source::Sample); assert_eq!(binding.name, "Image");
        assert_eq!(binding.args["width"].value, "200"); assert_eq!(binding.args["height"].value, "200");
    }

    #[test]
    fn complete_variable_export_fixture() {
        let mut p = Project::blank("Variable source checks");
        p.settings.insert("lang.default".into(), "fr".into());
        p.design_tokens.push(Variable::new("spacing", VarType::Double, "24"));
        if std::env::var("FLOW_VARIABLE_SERVICES").is_ok() {
            p.settings.insert("firebase.remote_config".into(), "true".into());
            p.settings.insert("revenuecat.enabled".into(), "true".into());
            p.remote_config.push(Variable::new("discount", VarType::Double, "15.5"));
            p.remote_config.push(Variable::new("content", VarType::DataType, r#"{"title":"Hello"}"#));
            p.settings.insert("auth.enabled".into(), "true".into());
            for (source, name, path) in [(Source::Global, "Current Device Location", "$.latitude"), (Source::RevenueCat, "Current Offering", "$.availablePackages[0].storeProduct.price"), (Source::RemoteConfig, "discount", "")] {
                let mut binding = configured_binding(&p, source, name, VarType::Double);
                if !path.is_empty() { binding.operation = "Get JSON Field".into(); binding.args.insert("path".into(), Input::literal(VarType::String, path)); }
                let mut n = Node::new(Kind::Button); n.props.bindings.insert("width".into(), binding); p.pages[0].root.children.push(n);
            }
        }
        let input = Node::new(Kind::TextField); let input_id = input.id; p.pages[0].root.children.push(input);
        for (source, name, ty, key) in [(Source::Responsive, "Responsive Value", VarType::Double, "width"),
            (Source::Conditional, Source::Conditional.label(), VarType::String, "text"),
            (Source::Random, "Random Double", VarType::Double, "width"), (Source::Random, "Random String", VarType::String, "text"),
            (Source::Global, "Screen Width", VarType::Double, "width"), (Source::Global, "Current Time", VarType::String, "text"),
            (Source::WidgetState, &input_id.to_string(), VarType::String, "text"), (Source::WidgetFocus, &input_id.to_string(), VarType::Boolean, "visible"),
            (Source::InlineFunction, "Inline Function", VarType::Double, "width"), (Source::CustomExpression, "Custom Code Expression", VarType::Double, "width"),
            (Source::Internationalization, "Current Language Code", VarType::String, "text"), (Source::DesignToken, "spacing", VarType::Double, "height")] {
            let mut b = configured_binding(&p, source, name, ty);
            if matches!(source, Source::InlineFunction | Source::CustomExpression) { b.args.get_mut("expression").unwrap().value = "12.0 + 3.0 * 2.0".into(); }
            if source == Source::Global && name == "Current Time" { b.args.insert("format".into(), Input::literal(VarType::String, "yyyy/MM/dd")); }
            let mut n = Node::new(Kind::Button); n.props.bindings.insert(key.into(), b); p.pages[0].root.children.push(n);
        }
        if let Ok(path) = std::env::var("FLOW_VARIABLE_EXPORT") { crate::codegen::export(&p, std::path::Path::new(&path)).unwrap(); }
        let files = crate::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path.ends_with("variable_sources.dart")));
        let page = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(page.contains("_values")); assert!(page.contains("_focus")); assert!(page.contains("functions") && page.contains("formatDate"));
        assert_eq!(expression("12 + 3 * 2", &BTreeMap::new()).as_deref(), Some("18"));
    }
}

/// Small deterministic canvas evaluator. Full Dart expressions execute through Dart Preview.
fn expression(source: &str, vars: &BTreeMap<String, String>) -> Option<String> {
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
fn balanced(s: &str) -> bool { let mut depth = 0; for c in s.chars() { if c == '(' { depth += 1; } else if c == ')' { depth -= 1; if depth < 0 { return false; } } } depth == 0 }

fn date_seconds(value: &str) -> Option<i64> {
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
fn unset_date(value: String, ty: Option<VarType>) -> String {
    if !value.trim().is_empty() || ty != Some(VarType::DateTime) {
        return value;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("{}.{:06}", format_time(now.as_secs() as i64, "yyyy-MM-dd HH:mm:ss"), now.subsec_micros())
}

fn format_time(seconds: i64, pattern: &str) -> String {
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
    format!("({}.components['{component}'] as dynamic)?.{}", crate::codegen::Names::STANDARD.variable_services, crate::codegen::camel(field))
}

/// The components whose state is read from outside them (`component_state_dart` in a value of the project).
pub fn components_read_ids(p: &Project) -> std::collections::BTreeSet<u64> {
    let marker = format!("{}.components['", crate::codegen::Names::STANDARD.variable_services);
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

fn components_read(p: &Project) -> bool {
    p.components.iter().any(|c| c.root.props.spec.contains_key(STATE_READ_OUTSIDE))
}

pub fn export_file(p: &Project) -> crate::codegen::CodeFile {
    let names = &crate::codegen::Names::STANDARD;
    let mut text = names.apply(include_str!("variable_helpers.dart"))
        .replace("/*FF_FIRST_NAMES*/", include_str!("sample_first_names.json").trim())
        .replace("/*FF_LAST_NAMES*/", include_str!("sample_last_names.json").trim());
    // Enable Route Observers (App Details): the observer is a RouteObserver, so custom widgets can implement
    // RouteAware and subscribe to it, as the original's `RouteObserver<ModalRoute>`.
    if crate::settings::get(p, "routing.observers", "false") == "true" {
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
    let remote = crate::settings::get(p, "firebase.remote_config", "false") == "true";
    let revenue = crate::settings::get(p, "revenuecat.enabled", "false") == "true";
    let auth = crate::settings::get(p, "auth.enabled", "false") == "true";
    let firebase_auth = auth && crate::settings::get(p, "auth.type", "Firebase Auth") == "Firebase Auth";
    // A Firestore query, or a Google Map's Document markers.
    let firestore_query = crate::inspector_export::uses_firestore(p);
    let location = uses_global(p, "Current Device Location");
    let supabase = auth && crate::settings::get(p, "auth.type", "Firebase Auth") == "Supabase" && crate::settings::get(p, "supabase.enabled", "false") == "true";
    // The actions calling Firebase (Cloud Functions, Storage, chat) need it initialised too (crate::online_actions).
    let firebase_actions = crate::online_actions::uses_firebase(p) || crate::action_exports::uses_firebase(p);
    if remote || firebase_auth || firestore_query || firebase_actions { text.insert_str(0, "import 'package:firebase_core/firebase_core.dart';\n"); }
    if remote { text.insert_str(0, "import 'package:firebase_remote_config/firebase_remote_config.dart';\n"); }
    if firebase_auth { text.insert_str(0, "import 'package:firebase_auth/firebase_auth.dart';\n"); }
    if supabase { text.insert_str(0, "import 'package:supabase_flutter/supabase_flutter.dart';\n"); }
    if revenue { text.insert_str(0, "import 'package:purchases_flutter/purchases_flutter.dart';\n"); }
    if revenue && !text.contains("import 'dart:async';") { text.insert_str(0, "import 'dart:async';\n"); }
    if location { text.insert_str(0, "import 'package:geolocator/geolocator.dart';\n"); }
    text.insert_str(0, "import 'package:flutter/foundation.dart';\n");
    let defaults = p.remote_config.iter().map(|v| format!("{}: {}", crate::codegen::state_literal(VarType::String, &v.name), crate::codegen::state_literal(v.ty, &v.default))).collect::<Vec<_>>().join(", ");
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
            let key = crate::codegen::state_literal(VarType::String, &v.name);
            text.push_str(&format!("      _remote[{key}] = config.{getter}({key});\n"));
        }
        text.push_str("    } catch (error) { debugPrint('Remote Config uses in-app defaults: $error'); }\n");
    }
    if revenue {
        // Settings › RevenueCat: the key of the platform, the debug logs, when the plans load (crate::payments).
        text.push_str(&crate::payments::revenuecat_init(p));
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
    if let Some(url) = crate::payments::revenuecat_paywall(p).filter(|_| revenue) {
        text.push_str(&format!("  /// The web paywall (Settings › RevenueCat), for the user given.\n  String webPaywallLink(String appUserId) => Uri.parse({}).replace(queryParameters: {{'app_user_id': appUserId}}).toString();\n", crate::codegen::state_literal(VarType::String, &url)));
    }
    text.push_str("}\n");
    crate::auth_page::session_dart(p, &mut text);
    crate::codegen::CodeFile { path: names.apply("lib/«support_dir»/variable_sources.dart"), text }
}

/// Whether the project signs its users in with Custom authentication (Settings › Authentication › Custom): its Log In
/// action keeps a session the app reads (`custom_auth_dart`).
pub fn custom_auth(p: &Project) -> bool {
    crate::settings::get(p, "auth.enabled", "false") == "true" && crate::settings::get(p, "auth.type", "Firebase Auth") == "Custom"
}

/// Custom authentication's session in the variable services: the token, refresh token, expiry, user id and user data
/// its Log In action keeps (`custom_auth_login`), cleared by Log Out.
fn custom_auth_dart() -> &'static str {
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
    let names = &crate::codegen::Names::STANDARD;
    let mut defaults = vec![]; let mut focus = vec![];
    // Carousel controllers (CarouselCodeGen 0x422410) only where a carousel is.
    let mut has_carousel = false;
    root.walk(&mut |n| has_carousel |= n.kind == Kind::Carousel);
    // ... and where a Control Carousel action reaches one (actions::dart_lines).
    let mut calls = std::collections::HashSet::new();
    root.walk(&mut |n| for f in &n.flows {
        crate::actions::walk(&f.actions, &mut |a| if let crate::model::Action::Do(c) = a { calls.insert(c.kind.clone()); });
    });
    has_carousel |= calls.contains("carousel");
    let carousels = if has_carousel { "  final Map<String, dynamic> _carouselControllers = {};\n" } else { "" };
    // Item scroll controllers and positions listeners (scrollableStateCode 0x496b58) only where
    // a list is moved by Scroll To Index.
    let mut has_positioned = false;
    root.walk(&mut |n| has_positioned |= crate::actions::uses_positioned_list(project, n));
    // Start at End (wrapInStartAtEnd 0x45c628) remembers per list that it jumped once.
    let mut starts_at_end = false;
    root.walk(&mut |n| starts_at_end |= crate::widgets::list_view::starts_at_end_as_plain_list(project, n));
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
        || crate::actions::shader_animation_targets(project).iter().any(|id| id.parse().ok().and_then(|id| root.find(id)).is_some()) {
        "  final Map<String, bool> _shaderAnimRunning = {};\n"
    } else {
        ""
    };
    // The controllers the widget actions reach (actions::controller_fields).
    let tables = format!("{tables}{shader_flags}{}", crate::actions::controller_fields(project, root));
    // The Expandables' controllers (ExpandableCodeGen: ExpandableNotifier's controller, which Toggle Expandable
    // toggles), disposed with the page.
    let mut has_expandable = calls.contains("toggle_expandable");
    root.walk(&mut |n| has_expandable |= n.kind == Kind::Expandable);
    let tables = if has_expandable { format!("{tables}  final Map<String, ExpandableController> _expandableControllers = {{}};\n") } else { tables };
    let table_dispose = if has_expandable { format!("{table_dispose}    for (final controller in _expandableControllers.values) {{ controller.dispose(); }}\n") } else { table_dispose.to_string() };
    // On Scroll Direction Changed remembers each list's last direction (scrollLastDirectionFieldName 0x45d7a4).
    let directions = if crate::widgets::list_view::uses_scroll_direction_trigger(root) { "  final Map<String, ScrollDirection> _scrollLastDirections = {};\n" } else { "" };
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
        let value = match n.kind {
            Kind::TextField | Kind::PinCode | Kind::DropDown | Kind::RadioButton | Kind::ChoiceChips => Some("''".into()),
            Kind::Checkbox | Kind::CheckboxListTile | Kind::Switch | Kind::SwitchListTile | Kind::ToggleIcon => Some(n.props.checked().to_string()),
            Kind::Slider | Kind::RatingBar | Kind::CountController => Some(n.props.value().to_string()), _ => None,
        };
        if let Some(value) = value { defaults.push(format!("'{}': {value}", n.id)); }
        if matches!(n.kind, Kind::TextField | Kind::PinCode) { focus.push(format!("'{}': FocusNode()", n.id)); }
    });
    // Signature controllers live in the state, keyed by widget id, so Clear Signatures
    // and Upload Signature can reach them (createClearSignatureCode 0x1141cc0).
    format!("  final Map<String, dynamic> _values = {{{}}};\n  final Map<String, FocusNode> _focus = {{{}}};\n  final Map<String, dynamic> _signatures = {{}};\n  final Map<String, dynamic> _eventSubscriptions = {{}};\n  final Map<String, PageController> _pageControllers = {{}};\n  final Map<String, ScrollController> _scrollControllers = {{}};\n{}{}{}{}{}  void _variableChanged() {{ if (mounted) setState(() {{}}); }}\n  @override\n  void dispose() {{\n    {variable_services}.removeListener(_variableChanged);\n    for (final node in _focus.values) {{ node.dispose(); }}\n    for (final signature in _signatures.values) {{ signature.dispose(); }}\n    for (final subscription in _eventSubscriptions.values) {{ subscription.cancel(); }}\n    for (final controller in _pageControllers.values) {{ controller.dispose(); }}\n    for (final controller in _scrollControllers.values) {{ controller.dispose(); }}\n{}    super.dispose();\n  }}\n", defaults.join(", "), focus.join(", "), carousels, positioned, start_at_end, directions, tables, table_dispose, variable_services = names.variable_services)
}
