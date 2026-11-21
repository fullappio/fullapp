//! Contextual object inspector. Reference images and field provenance are in
//! evidence/object-inspector-reference; a saved configuration is never a claim
//! that an authenticated backend request has succeeded.
use crate::{app::*, bindings::{Binding, Choice, Input, Source}, model::*};
use egui::{RichText, Ui};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inspector {
    pub backend: Option<BackendQuery>,
    pub dynamic: Option<DynamicChildren>,
    pub documentation: String,
    /// A component's description (the root's; New Component dialog and component panel).
    pub description: String,
    pub semantic_label: String,
    pub exclude_semantics: bool,
    /// Annotations "Focus Configuration": the focus border (FFNode.focusBorder).
    pub focus_border: Option<FocusBorder>,
    /// "Wrap in Focus Traversal Group", "Focus Traversal Order" (FFNode focus config) and "Exclude
    /// Focus" (widgetDisabledCondition; a constant here, or the `exclude_focus` binding).
    pub focus_traversal_group: bool,
    pub focus_order: Option<f32>,
    pub exclude_focus: bool,
    pub testing_key: String,
    pub additional_properties: String,
    pub widget_fields: BTreeMap<String, Input>,
    // A component definition owns these; ordinary widget instances do not.
    pub component_state: Vec<Variable>,
    pub component_parameters: Vec<Variable>,
    pub component_arguments: BTreeMap<String, Input>,
    pub animation_options: [AnimationOptions; 2],
}

/// FFBorderStyle for the focus border; Unset writes a plain border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusBorderStyle { #[default] Unset, Solid, Dotted, Dashed, DashDotted }

impl FocusBorderStyle {
    pub const ALL: [Self; 5] = [Self::Unset, Self::Solid, Self::Dotted, Self::Dashed, Self::DashDotted];
    pub fn label(self) -> &'static str {
        match self { Self::Unset => "Unset", Self::Solid => "Solid", Self::Dotted => "Dotted", Self::Dashed => "Dashed", Self::DashDotted => "Dash Dotted" }
    }
    /// isStyledBorderStyle (0x1fc764): dotted, dashed and dash-dotted.
    pub fn styled(self) -> bool { matches!(self, Self::Dotted | Self::Dashed | Self::DashDotted) }
    pub fn dart(self, n: &crate::codegen::Names) -> String {
        let style = match self { Self::Dotted => "dotted", Self::Dashed => "dashed", Self::DashDotted => "dashDotted", _ => "solid" };
        format!("{}.{style}", n.dash_style)
    }
}

/// FFFocusBorder: everything starts unset, like the proto (the panel's switches only set fields).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FocusBorder {
    /// "Show Border on Focus".
    pub show: bool,
    pub width: Option<f32>,
    pub color: ColorRef,
    pub radius: f32,
    pub style: FocusBorderStyle,
    pub dash_length: Option<f32>,
    pub dash_gap: Option<f32>,
    pub padding: f32,
    /// Radio Button "Add border to text": the border wraps the radio and its label.
    pub border_text: bool,
}

impl Default for FocusBorder {
    fn default() -> Self {
        FocusBorder { show: false, width: None, color: ColorRef::None, radius: 0.0, style: FocusBorderStyle::Unset, dash_length: None, dash_gap: None, padding: 0.0, border_text: false }
    }
}

/// Dash length and gap the style switch writes (0x2783118: boxed pool doubles, estimated).
pub const FOCUS_DASH_LENGTH: f32 = 4.0;
pub const FOCUS_DASH_GAP: f32 = 4.0;

/// allowFocusBorderConfig (0x13f6d94): never a DropDown (it has its own Focus Border Color),
/// otherwise only a widget with actions. (Tooltips and a Text Field's password icon have their own
/// cases in the original, not rebuilt. Icon Buttons aren't wrapped by any generator that calls
/// wrapWithFocusIndicator, so they're left out too.)
pub fn allow_focus_border(n: &Node) -> bool {
    if n.kind == Kind::TextField && password_icon_focusable(n) {
        return true;
    }
    !matches!(n.kind, Kind::DropDown | Kind::IconButton) && n.flows.iter().any(|f| !f.actions.is_empty())
}

/// isPasswordIconKeyboardFocusConfigAvailable (0x480ca4): a password field whose eye icon is shown
/// and can be reached with the keyboard.
pub fn password_icon_focusable(n: &Node) -> bool {
    n.kind == Kind::TextField && n.props.obscure() && n.props.password_toggle() && n.props.password_icon_traversal()
}

/// Whether the node draws a focus border when it has keyboard focus.
pub fn shows_focus_border(n: &Node) -> bool {
    allow_focus_border(n) && n.inspector.focus_border.as_ref().is_some_and(|f| f.show)
}

/// _misconfiguredFocusBorderErrors (0x13f5db4).
pub fn focus_border_errors(n: &Node) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if let Some(f) = n.inspector.focus_border.as_ref().filter(|_| shows_focus_border(n)) {
        if f.width.is_none() { errors.push("Focus border width is not set"); }
        if f.color == ColorRef::None { errors.push("Focus border color is not set"); }
    }
    errors
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryKind { #[default] Collection, Document, Api, Supabase, Sqlite, Algolia }
impl QueryKind {
    pub const ALL: [Self; 6] = [Self::Collection, Self::Document, Self::Api, Self::Supabase, Self::Sqlite, Self::Algolia];
    pub fn label(self) -> &'static str { match self {
        Self::Collection => "Query Collection", Self::Document => "Document from Reference",
        Self::Api => "API Call", Self::Supabase => "Supabase Query",
        Self::Sqlite => "SQLite Query", Self::Algolia => "Algolia Search",
    } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackendQuery {
    pub kind: QueryKind,
    pub source: String,
    pub single: bool,
    pub limit: u32,
    pub single_time: bool,
    pub filters: Vec<QueryFilter>,
    pub orders: Vec<QueryOrder>,
    pub filter_any: bool,
    pub ignore_empty: bool,
    pub filter_null: bool,
    pub hide_if_empty: bool,
    pub infinite_scroll: bool,
    pub page_size: u32,
    pub listen_for_changes: bool,
    pub arguments: BTreeMap<String, Input>,
    pub reference: Input,
    pub search: Input,
    pub cache: QueryCache,
    pub loading: QueryWidget,
    pub show_empty: bool,
    pub empty: QueryWidget,
}
impl Default for BackendQuery {
    fn default() -> Self { Self {
        kind: QueryKind::Collection, source: String::new(), single: false, limit: 0,
        single_time: false, filters: vec![], orders: vec![], filter_any: false,
        ignore_empty: false, filter_null: false, hide_if_empty: false,
        infinite_scroll: false, page_size: 25, listen_for_changes: false,
        arguments: BTreeMap::new(), reference: Input::literal(VarType::String, ""),
        search: Input::literal(VarType::String, ""), cache: Default::default(),
        loading: Default::default(), show_empty: false, empty: Default::default(),
    } }
}
impl BackendQuery {
    // Original paginationPropertiesWidget, 0x1f73e84: non-positive sizes use 25.
    pub fn effective_page_size(&self) -> u32 { if self.page_size == 0 { 25 } else { self.page_size } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryFilter {
    pub field: String,
    pub relation: String,
    pub value: Input,
    pub search_type: String,
    pub language: String,
}
impl Default for QueryFilter { fn default() -> Self { Self {
    field: String::new(), relation: "Equal To".into(), value: Input::literal(VarType::String, ""),
    search_type: "Websearch".into(), language: String::new(),
} } }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryOrder { pub field: String, pub descending: bool }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryCache {
    pub enabled: bool, pub scope: String, pub name: String,
    pub unique_key: Input, pub override_cache: Input,
}
impl Default for QueryCache { fn default() -> Self { Self {
    enabled: false, scope: "Page Level".into(), name: String::new(),
    unique_key: Input::literal(VarType::String, ""), override_cache: Input::literal(VarType::Boolean, "false"),
} } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryWidget {
    pub kind: String, pub image_type: String, pub image: String, pub component: u64,
    pub width: f32, pub padding: f32, pub center: bool, pub view_in_builder: bool,
}
impl Default for QueryWidget { fn default() -> Self { Self {
    kind: "Default".into(), image_type: "Network".into(), image: String::new(), component: 0,
    width: 100.0, padding: 0.0, center: true, view_in_builder: false,
} } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicChildren { pub variable: String, pub value: Option<Binding>, pub max_items: i64 }
impl Default for DynamicChildren {
    // Original reset state 0x1f946c0 creates an empty identifier, not "item".
    fn default() -> Self { Self { variable: String::new(), value: None, max_items: 0 } }
}
impl DynamicChildren {
    // Original build 0x1f93738: zero is displayed as an empty input.
    pub fn max_items_text(&self) -> String {
        if self.max_items == 0 { String::new() } else { self.max_items.to_string() }
    }
    // 0x1f94c2c: int.tryParse(text) ?? 0. This input accepts signed decimal
    // i64 values; positive-only limiting is recovered at 0x1e0438.
    pub fn set_max_items_text(&mut self, text: &str) {
        self.max_items = text.trim().parse().unwrap_or(0);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationOptions { pub looping: bool, pub reverse: bool, pub hide_before: bool, pub apply_same: bool,
    /// On Action Trigger only: show the effects' initial state until triggered (on by default,
    /// orig/06-animations/12).
    pub apply_initial: bool }
impl Default for AnimationOptions { fn default() -> Self { Self { looping: false, reverse: false, hide_before: false, apply_same: false, apply_initial: true } } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationSettings {
    pub curve: String, pub values: BTreeMap<String, Input>,
    // Older saved Tint values are fractions and Flip values are two-axis degrees.
    #[serde(default)] pub original_units: bool,
}
impl Default for AnimationSettings { fn default() -> Self { Self { curve: "Ease In Out".into(), values: BTreeMap::new(), original_units: true } } }

pub fn dynamic_supported(kind: Kind) -> bool {
    // Verified multi-child families; Form, TabBar, ConditionalBuilder, and the
    // two-sided FlippableCard are deliberately not treated as list builders.
    matches!(kind, Kind::Column | Kind::Row | Kind::Flex | Kind::Stack | Kind::ListView | Kind::GridView |
        Kind::PageView | Kind::Wrap | Kind::StaggeredView | Kind::Carousel | Kind::SwipeableStack | Kind::PaginatedDataTable)
}

/// Original inspector predicate 0x1f9cecc: allowDynamicChildren(node) &&
/// !node.backendQuery.parameter.isList. API responses here are raw JSON;
/// they still need an explicit list/path selection in the generator.
pub fn dynamic_configurable(node: &Node) -> bool {
    let backend_list = node.inspector.backend.as_ref().is_some_and(|query| match query.kind {
        QueryKind::Collection | QueryKind::Supabase => !query.single,
        QueryKind::Algolia | QueryKind::Sqlite => true,
        QueryKind::Document | QueryKind::Api => false,
    });
    dynamic_supported(node.kind) && !backend_list
}

/// Default checks observed in 0xbb8cf0, called by 0x1f94d14. Project/library
/// collision discovery remains the local identifier adapter (see MECHANICS).
pub fn dynamic_name_error(name: &str) -> Option<&'static str> {
    if name.is_empty() { return Some("Name cannot be empty"); }
    if name.len() < 2 { return Some("Name must be at least 2 characters long."); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number."); }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return Some("Name contains invalid character."); }
    if name.contains("__") { return Some("Invalid name (double underscore)."); }
    if name.starts_with('_') || name.ends_with('_') { return Some("Name shouldn't start or end with an underscore."); }
    // Original literal collection PP+0x3b310 (44 words), not an invented list
    // of every current Dart keyword. Compare its raw and camel-case names.
    const RESERVED: &[&str] = &["else","enum","in","assert","super","extends","is","switch",
        "break","this","case","throw","catch","false","new","true","class","final","null",
        "try","const","finally","on","continue","for","var","void","default","while",
        "rethrow","with","do","bool","int","double","if","return","override",
        "algoliaSearchResults","LatLng","String","reference","parentReference","Page"];
    let camel = if name == name.to_ascii_uppercase() { name.to_ascii_lowercase() } else { crate::codegen::camel(name) };
    if RESERVED.contains(&name) || RESERVED.contains(&camel.as_str()) || !valid_identifier(name) {
        return Some("Cannot use a reserved keyword or an existing library name.");
    }
    None
}

/// FlutterFlow's name check of a variable (App State, constants, a data type's fields: variableNameValidator
/// 0x3d058c / 0xbb8cf0, seen in 7.2.41: shots/chasse-bugs/ff/C8), with its exact messages: the rules of
/// `dynamic_name_error`, the reserved word said by name, then a name another of the list already has.
pub fn variable_name_error(name: &str, others: &[&str]) -> Option<String> {
    if let Some(error) = dynamic_name_error(name) {
        return Some(if error.starts_with("Cannot use") {
            format!("Cannot use \"{name}\" as it is a reserved keyword in Dart or already used by an existing library.")
        } else {
            error.to_string()
        });
    }
    others.contains(&name).then(|| format!("Name \"{name}\" already in use."))
}

/// What FlutterFlow's name fields keep of a typed name: letters, digits and `_` (it drops a space as it is typed,
/// `my var` → `myvar`).
pub fn variable_name_text(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect()
}

pub fn triggers(node: &Node) -> Vec<Trigger> {
    use Trigger::*;
    let mut result = match node.kind {
        Kind::TextField => vec![OnChanged, OnSubmit, OnFocusChange],
        Kind::PinCode => vec![OnChanged, OnCompleted],
        Kind::Checkbox | Kind::Switch | Kind::CheckboxListTile | Kind::SwitchListTile => vec![OnToggledOn, OnToggledOff],
        Kind::DropDown | Kind::RadioButton | Kind::ChoiceChips | Kind::Slider | Kind::RatingBar => vec![OnSelected],
        Kind::PageView => vec![OnPageSwipe], Kind::ToggleIcon => vec![OnToggle],
        // ListViewCodeGen.internalGenerateCode (0x45b400) reads On Scrolled To End / Start and
        // On Scroll Direction Changed, and On Reorder on a reorderable list.
        Kind::ListView => {
            let mut list = vec![OnTap, OnDoubleTap, OnLongPress];
            if node.props.list_view().reorderable {
                list.push(OnReorder);
            }
            list.extend([OnScrolledToEnd, OnScrolledToStart, OnScrollDirectionChanged]);
            list
        }
        Kind::Spacer | Kind::Divider | Kind::VerticalDivider => vec![],
        // A Draggable dropped on a DragTarget (crate::widgets::drag_target).
        Kind::DragTarget => vec![OnTap, OnDoubleTap, OnLongPress, OnAccept],
        _ => vec![OnTap, OnDoubleTap, OnLongPress],
    };
    // Keep previously saved callbacks reachable after refining availability.
    for flow in &node.flows { if !result.contains(&flow.trigger) { result.push(flow.trigger); } }
    result
}

pub fn tabs(app: &FlowApp) -> Vec<(RightTab, &'static str, &'static str)> {
    // Glyphs of the original's tab bar (NewFFIcons, the play sign is Lucide); right::tabs picks
    // each tab's font.
    let mut tabs = vec![(RightTab::Properties, "\u{e924}", "Properties"),
        (RightTab::Actions, "\u{e906}", "Actions"),
        (RightTab::BackendQuery, "\u{e902}", "Backend Query")];
    if app.selected_node().is_some_and(dynamic_configurable) {
        tabs.push((RightTab::DynamicChildren, "\u{f492}", "Generate Dynamic Children"));
    }
    tabs.push((RightTab::Animations, "\u{e13c}", "Animations"));
    if app.selected.is_none() { tabs.push((RightTab::LocalState, "\u{e938}", "State Management")); }
    else { tabs.push((RightTab::Documentation, "\u{e961}", "Documentation")); }
    tabs
}

fn target(app: &FlowApp) -> Option<&Node> { if app.selected.is_some() { app.selected_node() } else { app.root() } }
fn target_mut(app: &mut FlowApp) -> Option<&mut Node> { if app.selected.is_some() { app.selected_node_mut() } else { app.root_mut() } }
pub fn heading(ui: &mut Ui, text: &str, help: &str) {
    ui.label(RichText::new(text).strong().size(14.0));
    if !help.is_empty() { ui.label(RichText::new(help).color(MUTED).size(12.0)); }
    ui.add_space(8.0);
}
fn field(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| { ui.label(RichText::new(name).color(MUTED).size(12.0)); add(ui); });
}
fn text(ui: &mut Ui, name: &str, value: &mut String) {
    field(ui, name, |ui| { ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY)); });
}
fn select(ui: &mut Ui, name: &str, value: &mut String, options: &[&str]) {
    // "value|Label" options show their label (TextField's lists, right/live/menu-tf-*).
    let split = |o: &str| -> (String, String) { match o.split_once('|') { Some((v, l)) => (v.into(), l.into()), None => (o.into(), o.into()) } };
    let shown = options.iter().map(|o| split(o)).find(|(v, _)| v == value).map(|(_, l)| l).unwrap_or_else(|| if value.is_empty() { "Select…".into() } else { value.clone() });
    field(ui, name, |ui| { egui::ComboBox::from_id_salt(name).width(ui.available_width() - 8.0)
        .selected_text(shown).show_ui(ui, |ui| {
            for option in options { let (v, l) = split(option); ui.selectable_value(value, v, l); }
        }); });
}
pub(crate) fn toggle(ui: &mut Ui, text: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(text).color(crate::app::MUTED).size(12.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::right::toggle(ui, value); });
    });
}
fn fold(ui: &mut Ui, name: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    ui.add_space(6.0);
    egui::CollapsingHeader::new(RichText::new(name).strong()).default_open(open).show(ui, add);
    ui.separator();
}

pub fn input_ui(ui: &mut Ui, label: &str, input: &mut Input, choices: &[Choice]) {
    input_ui_list(ui,label,input,choices,false);
}
pub fn input_ui_list(ui: &mut Ui, label: &str, input: &mut Input, choices: &[Choice], list: bool) {
    input_ui_list_named(ui, label, label, input, choices, list, "");
}
fn input_ui_list_named(ui: &mut Ui, key: &str, label: &str, input: &mut Input, choices: &[Choice], list: bool, hint: &str) {
    ui.push_id(key, |ui| {
        field(ui, label, |ui| {
            if let Some(binding) = input.variable.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(ACCENT_HI, format!("{} · {}", binding.source.label(), binding.name));
                    if ui.small_button("×").on_hover_text("Remove variable").clicked() { input.variable = None; }
                });
            } else if input.ty == VarType::Boolean && !list {
                let mut value = input.value == "true";
                if toggle_response(ui, &mut value) { input.value = value.to_string(); }
            } else {
                let response = ui.add(egui::TextEdit::singleline(&mut input.value).hint_text(hint).desired_width(f32::INFINITY));
                ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("inspector_input_rect",key)),response.rect));
            }
            ui.menu_button(RichText::new("Set from Variable").color(ACCENT_HI).size(11.5), |ui| {
                let matching: Vec<_> = choices.iter().filter(|choice| choice.is_list == list && choice.available &&
                    (choice.ty == input.ty || matches!((choice.ty, input.ty), (VarType::Integer, VarType::Double)))).collect();
                if matching.is_empty() { ui.label("No compatible variables in this scope."); }
                for choice in matching {
                    if ui.button(format!("{} · {}", choice.binding.source.label(), choice.label)).clicked() {
                        input.variable = Some(Box::new(choice.binding.clone())); ui.close();
                    }
                }
            });
        });
    });
}

// ComponentPropertyEditor.get_title, 0x24b743c; parameterTypeTitle,
// 0x111e990. Data Type/Enum retain this model's local labels.
pub fn component_parameter_title(variable: &Variable) -> String {
    let ty = if variable.ty == VarType::ImagePath { "Image Path" } else { variable.ty.label() };
    let ty = if variable.is_list { format!("List < {ty} >") } else { ty.into() };
    format!("{}  [{}]", variable.name, ty)
}

/// A parameter's title as FlutterFlow's instance panel writes it (04-…-rightpanel.png): « mediaID  [String] », a red *
/// when it is required, then the orange ⚙ whose menu sets it from a variable (`choices` of its type).
pub fn parameter_title(ui: &mut Ui, salt: &str, variable: &Variable, input: &mut Input, choices: &[Choice]) {
    let ty = if variable.ty == VarType::ImagePath { "Image Path".to_string() } else if variable.ty == VarType::Json { "Json".to_string() } else { variable.ty.label().to_string() };
    let ty = if variable.is_list { format!("List < {ty} >") } else { ty };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut job = egui::text::LayoutJob::default();
        let font = egui::FontId::proportional(12.5);
        job.append(&variable.name, 0.0, egui::TextFormat { font_id: font.clone(), color: MUTED, ..Default::default() });
        job.append(&format!("  [{ty}]"), 0.0, egui::TextFormat { font_id: font.clone(), color: MUTED, ..Default::default() });
        if variable.required { job.append(" *", 0.0, egui::TextFormat { font_id: font, color: crate::app::RED, ..Default::default() }); }
        ui.label(job);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::hover());
        let response = ui.interact(rect, ui.id().with(("parameter_variable", salt)), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}", egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), egui::Color32::from_rgb(221, 151, 109));
        let response = response.on_hover_text("Set from variable");
        egui::Popup::menu(&response).show(|ui| {
            let matching: Vec<_> = choices.iter().filter(|choice| choice.is_list == variable.is_list && choice.available &&
                (choice.ty == variable.ty || matches!((choice.ty, variable.ty), (VarType::Integer, VarType::Double)))).collect();
            if matching.is_empty() { ui.label("No compatible variables in this scope."); }
            for choice in matching {
                if ui.button(format!("{} · {}", choice.binding.source.label(), choice.label)).clicked() {
                    input.variable = Some(Box::new(choice.binding.clone())); ui.close();
                }
            }
        });
    });
}

/// A component instance's parameter: its title (`parameter_title`), then its value: a variable as FlutterFlow's chip
/// (its type's icon, « getUserMedia item → id », × while hovered), a Boolean as a switch, anything else typed. The value
/// is its input, else the one an import left (`imported`, the one exported), else the parameter's default.
pub fn component_parameter_ui(ui: &mut Ui, variable: &Variable, arguments: &mut BTreeMap<String, Input>, choices: &[Choice], imported: Option<&str>) {
    let mut input = arguments.get(&variable.name).cloned()
        .unwrap_or_else(|| Input::literal(variable.ty, imported.unwrap_or(&variable.default)));
    let before = input.clone();
    let literal_string = variable.ty == VarType::String && !variable.is_list && input.variable.is_none();
    // 0x24b8010: presence and string length are separate checks. An empty
    // literal remains a supplied value; clearing it removes its presence.
    let hint = if !literal_string { "" } else if arguments.contains_key(&variable.name) { "[Empty String]" } else { "Unset" };
    ui.push_id(("component_parameter", variable.name.as_str()), |ui| {
        // The title close over its value (04-…: rows 58 apart).
        ui.spacing_mut().item_spacing.y = 3.0;
        parameter_title(ui, &variable.name, variable, &mut input, choices);
        if let Some(binding) = input.variable.clone() {
            let chip = crate::bindings::chip(ui, "value", crate::bindings::type_glyph(variable.ty, variable.is_list), &crate::bindings::describe(&binding), false);
            if chip.removed { input.variable = None; }
        } else if input.ty == VarType::Boolean && !variable.is_list {
            let mut value = input.value == "true";
            if toggle_response(ui, &mut value) { input.value = value.to_string(); }
        } else {
            let response = ui.add(egui::TextEdit::singleline(&mut input.value).hint_text(hint).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center));
            ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("inspector_input_rect",variable.name.as_str())),response.rect));
        }
    });
    if input != before { arguments.insert(variable.name.clone(), input); }
    if literal_string && arguments.contains_key(&variable.name) {
        let clear = ui.push_id(("component_parameter_clear", &variable.name), |ui| ui.small_button("Clear value")).inner;
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("component_parameter_clear_rect",variable.name.as_str())),clear.rect));
        // String clear callback 0x24b82a0 and setter 0x24b8304. The Rust
        // model represents an absent override by omitting its map entry.
        if clear.clicked() { arguments.remove(&variable.name); }
    }
}
fn toggle_response(ui: &mut Ui, value: &mut bool) -> bool { crate::right::toggle(ui, value).changed() }

pub fn scoped_choices(app: &FlowApp) -> Vec<Choice> {
    let mut choices = crate::bindings::choices(&app.project, app.page());
    if let Editing::Component(id) = app.editing {
        if let Some(component) = app.project.component(id) {
            for (source, variables) in [(Source::ComponentParameter, &component.root.inspector.component_parameters),
                (Source::ComponentState, &component.root.inspector.component_state)] {
                choices.extend(variables.iter().filter(|variable| variable.ty != VarType::ChildWidget).map(|variable| {
                    let mut choice = Choice::new(source, &variable.name, variable.ty);
                    choice.is_list = variable.is_list; choice.binding.page = Some(id); choice
                }));
            }
        }
    }
    if let Some(root) = app.root() {
        let selected = app.selected.unwrap_or(root.id);
        fn ancestors<'a>(node: &'a Node, selected: u64, path: &mut Vec<&'a Node>) -> bool {
            path.push(node);
            if node.id == selected { return true; }
            for child in &node.children { if ancestors(child, selected, path) { return true; } }
            path.pop(); false
        }
        let mut path = vec![];
        ancestors(root, selected, &mut path);
        for node in path {
            if let Some(query) = &node.inspector.backend {
                let mut choice = Choice::new(Source::BackendQuery, format!("query{}", node.id), VarType::DataType);
                choice.binding.page = Some(node.id); choice.label = format!("{} · {}", node.display_name(), query.source);
                choice.is_list = !query.single && query.kind != QueryKind::Document;
                choices.push(choice);
            }
            if node.id != selected {
                // stateVariables 0x490ffc / canAccessStateVariable 0x3feb34: "Dynamic Column Index"
                // for the widgets inside a table whose columns are generated.
                if crate::model::data_table_columns_dynamic(node) {
                    let mut choice = Choice::new(Source::WidgetState, format!("{} Dynamic Column Index", node.display_name()), VarType::Integer);
                    choice.binding.ty = Some(VarType::Integer);
                    choice.binding.name = format!("{}:_DynamicColumnIndex_", node.id);
                    choice.binding.page = Some(node.id);
                    choices.push(choice);
                }
                if let Some(dynamic) = &node.inspector.dynamic {
                    let item_type=dynamic.value.as_ref().and_then(|b|choices.iter().find(|c|c.binding.source==b.source&&c.binding.name==b.name).map(|c|c.ty)).unwrap_or(VarType::String);
                    let mut choice = Choice::new(Source::DynamicItem, &dynamic.variable, item_type);
                    choice.binding.page = Some(node.id); choices.push(choice);
                    let mut index = Choice::new(Source::DynamicItem, format!("{}Index", dynamic.variable), VarType::Integer);
                    index.binding.page = Some(node.id); choices.push(index);
                    if let Some(binding) = &dynamic.value {
                        if binding.source == Source::BackendQuery {
                            if let Some(query) = root.find(binding.page.unwrap_or(0)).and_then(|node| node.inspector.backend.as_ref()) {
                                for variable in query_fields(&app.project, query) {
                                    let mut choice = Choice::new(Source::DynamicItem, format!("{}.{}", dynamic.variable, variable.name), variable.ty);
                                    choice.binding.page = Some(node.id); choices.push(choice);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    choices
}

fn query_sources(project: &Project, kind: QueryKind) -> Vec<String> {
    match kind {
        QueryKind::Collection | QueryKind::Document => project.collections.iter().map(|c| c.name.clone()).collect(),
        QueryKind::Algolia => crate::settings::rows(project,"algolia.indexes").iter().filter_map(|row|row.first().cloned()).collect(),
        QueryKind::Supabase => project.data_types.iter().filter(|table| table.folder == "Supabase").map(|c| c.name.clone()).collect(),
        QueryKind::Api => project.api_calls.iter().map(|call| call.name.clone()).collect(),
        QueryKind::Sqlite => serde_json::from_str::<Vec<crate::provider_pages::SqlQuery>>(&crate::settings::get(project, "sqlite.read_queries", "[]"))
            .unwrap_or_default().into_iter().map(|query| query.name).collect(),
    }
}
fn query_fields<'a>(project: &'a Project, query: &BackendQuery) -> Vec<&'a Variable> {
    let schema = if query.kind == QueryKind::Supabase { &project.data_types } else { &project.collections };
    schema.iter().find(|c| c.name == query.source).map(|c| c.fields.iter().collect()).unwrap_or_default()
}

/// The "Backend Query" window's state: open, the chosen type (index in its menu), the source.
#[derive(Clone, Default)]
pub struct QueryWindow { pub open: bool, pub kind: Option<usize>, pub source: String, pub menu: bool }

/// Audit states (R-page-backend-*): the window open, on a type ("" for the menu).
pub fn query_window_audit(ctx: &egui::Context, kind: Option<usize>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("backend_query_window"), QueryWindow { open: true, kind, source: String::new(), menu: kind.is_none() }));
}

/// The query types the window offers, in the original's order (orig/05-backend/03): Supabase
/// only once its tables are imported; Custom Class Query isn't part of this version.
fn window_kinds(project: &Project) -> Vec<(&'static str, Option<QueryKind>)> {
    let mut v = vec![("Query Collection", Some(QueryKind::Collection)), ("Document from Reference", Some(QueryKind::Document)), ("API Call", Some(QueryKind::Api))];
    if !query_sources(project, QueryKind::Supabase).is_empty() { v.push(("Supabase Query", Some(QueryKind::Supabase))); }
    v.extend([("SQLite Query", Some(QueryKind::Sqlite)), ("Algolia Search", Some(QueryKind::Algolia)), ("Custom Class Query", None)]);
    v
}

/// The window's picture: a page with two nodes sending arrows to the FlutterFlow mark.
fn query_illustration(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 160.0), egui::Sense::hover());
    let p = ui.painter();
    let frame = egui::Rect::from_center_size(rect.center(), egui::vec2(250.0, 160.0));
    p.rect(frame, 6, egui::Color32::from_rgb(0x2B, 0x2F, 0x36), egui::Stroke::NONE, egui::StrokeKind::Inside);
    for i in 0..3 { p.circle_filled(frame.left_top() + egui::vec2(10.0 + i as f32 * 7.0, 8.0), 2.0, egui::Color32::from_rgb(0x8A, 0x90, 0x99)); }
    let inner = egui::Rect::from_min_max(frame.left_top() + egui::vec2(8.0, 18.0), frame.right_bottom() - egui::vec2(8.0, 8.0));
    p.rect_filled(inner, 4, egui::Color32::from_rgb(0x1E, 0x21, 0x26));
    let green = egui::Color32::from_rgb(0x3C, 0xC8, 0xA8);
    for (k, y) in [(0, inner.top() + 26.0), (1, inner.bottom() - 30.0)] {
        let c = egui::pos2(inner.left() + 34.0, y);
        for (dx, dy) in [(0.0, -7.0), (-7.0, 5.0), (7.0, 5.0)] {
            let hex: Vec<egui::Pos2> = (0..6).map(|j| { let a = std::f32::consts::FRAC_PI_3 * j as f32 + std::f32::consts::FRAC_PI_6; c + egui::vec2(dx + 6.0 * a.cos(), dy + 6.0 * a.sin()) }).collect();
            p.add(egui::Shape::closed_line(hex, egui::Stroke::new(1.6, green)));
        }
        let start = c + egui::vec2(22.0, 0.0);
        p.circle_stroke(start, 4.0, egui::Stroke::new(1.4, egui::Color32::from_rgb(0xB0, 0xB6, 0xBE)));
        let end = egui::pos2(inner.left() + 145.0, inner.center().y + if k == 0 { -14.0 } else { 6.0 });
        let mid = egui::pos2((start.x + end.x) / 2.0, if k == 0 { start.y } else { start.y });
        let pts: Vec<egui::Pos2> = (0..=16).map(|i| { let s = i as f32 / 16.0; let a = start.lerp(mid, s); let b = mid.lerp(end, s); a.lerp(b, s) }).collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(1.4, egui::Color32::from_rgb(0xB0, 0xB6, 0xBE))));
        p.add(egui::Shape::convex_polygon(vec![end, end + egui::vec2(-7.0, -4.0), end + egui::vec2(-7.0, 4.0)], egui::Color32::from_rgb(0xB0, 0xB6, 0xBE), egui::Stroke::NONE));
        for (j, w) in [52.0, 40.0, 46.0].iter().enumerate() {
            p.rect_filled(egui::Rect::from_min_size(egui::pos2(inner.left() + 14.0, y + 22.0 + j as f32 * 7.0), egui::vec2(*w, 3.0)), 1, egui::Color32::from_rgb(0x46, 0x4A, 0x52));
        }
    }
    let logo = egui::pos2(inner.right() - 50.0, inner.top() + 36.0);
    let purple = egui::Color32::from_rgb(0x6E, 0x4B, 0xF2);
    for (dx, dy) in [(0.0, 0.0), (-6.0, 10.0), (-12.0, 20.0)] {
        let o = logo + egui::vec2(dx, dy);
        p.add(egui::Shape::closed_line(vec![o, o + egui::vec2(18.0, 0.0), o + egui::vec2(12.0, 8.0), o + egui::vec2(-6.0, 8.0)], egui::Stroke::new(1.8, purple)));
    }
    for j in 0..4 { p.rect_filled(egui::Rect::from_min_size(egui::pos2(inner.right() - 70.0, inner.center().y + 10.0 + j as f32 * 7.0), egui::vec2(56.0 - (j % 2) as f32 * 12.0, 3.0)), 1, egui::Color32::from_rgb(0x46, 0x4A, 0x52)); }
}

/// The window's dropdown menus (orig/05-backend/03): 30-pixel rows, text 17 pixels in, a lighter
/// card with a border. Returns the clicked row.
fn query_menu(ui: &mut Ui, items: &[&str], selected: Option<usize>) -> Option<usize> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(2.0);
    for (i, label) in items.iter().enumerate() {
        let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::click());
        if hit.hovered() || selected == Some(i) { ui.painter().rect_filled(row.shrink2(egui::vec2(4.0, 1.0)), 6, egui::Color32::from_rgb(0x2E, 0x33, 0x3B)); }
        ui.painter().text(row.left_center() + egui::vec2(17.0, 0.0), egui::Align2::LEFT_CENTER, *label, egui::FontId::proportional(13.0), TEXT);
        if hit.clicked() { picked = Some(i); }
    }
    ui.add_space(4.0);
    picked
}

/// One of the window's 31-pixel dropdown fields; the menu hangs below it, as wide.
fn query_dropdown(ui: &mut Ui, shown: &str, placeholder: bool, focused: bool, open: bool, items: &[&str], selected: Option<usize>) -> Option<usize> {
    let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 31.0), egui::Sense::click());
    ui.painter().rect(row, 6, egui::Color32::TRANSPARENT, egui::Stroke::new(1.0, if focused { crate::app::ACCENT } else { crate::settings_ui::FIELD_BORDER }), egui::StrokeKind::Inside);
    ui.painter().text(row.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, shown, egui::FontId::proportional(13.0), if placeholder { MUTED } else { TEXT });
    ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, "\u{e06d}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let menu_id = egui::Popup::default_response_id(&hit);
    if open { egui::Popup::open_id(ui.ctx(), menu_id); }
    let frame = egui::Frame::new().fill(egui::Color32::from_rgb(0x1F, 0x23, 0x29)).stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(6);
    egui::Popup::menu(&hit).width(row.width()).gap(6.0).frame(frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| { let picked = query_menu(ui, items, selected); if picked.is_some() { ui.close(); } picked }).and_then(|r| r.inner)
}

/// The "Backend Query" window beside the panel (orig/05-backend): its type dropdown, the chosen
/// type's source (or its picture and what's missing), Cancel and Confirm. Returns the query on Confirm.
/// Measured on the original: 309 by 599 pixels, 315 left of the panel's button and 49 above it.
fn query_window(app: &mut FlowApp, ui: &mut Ui, anchor: egui::Rect) -> Option<BackendQuery> {
    let id = egui::Id::new("backend_query_window");
    let mut w: QueryWindow = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if !w.open { return None; }
    let kinds = window_kinds(&app.project);
    let mut confirmed = None;
    let pos = egui::pos2((anchor.left() - 315.0).max(8.0), (anchor.top() - 49.0).max(8.0));
    let menu_open = std::mem::take(&mut w.menu);
    egui::Area::new(egui::Id::new("backend_query_area")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let frame = egui::Frame::new().fill(egui::Color32::from_rgb(0x1A, 0x1D, 0x22)).stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER))
            .corner_radius(10).shadow(ui.style().visuals.popup_shadow).inner_margin(egui::Margin { left: 17, right: 11, top: 18, bottom: 13 });
        frame.show(ui, |ui| {
            ui.set_width(281.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let top = ui.cursor().min.y;
            let (left, right) = (ui.max_rect().left() - 17.0, ui.max_rect().right() + 11.0);
            ui.horizontal(|ui| {
                ui.set_height(20.0);
                ui.label(RichText::new("Backend Query").font(crate::settings_ui::bold(14.0)).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(4.0);
                    if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(MUTED)).frame(false)).clicked() { w.open = false; }
                });
            });
            ui.add_space(15.0);
            // The type: empty until chosen, its menu open at first.
            let labels: Vec<&str> = kinds.iter().map(|k| k.0).collect();
            let shown = w.kind.and_then(|i| kinds.get(i)).map(|k| k.0).unwrap_or("");
            if let Some(i) = query_dropdown(ui, shown, false, w.kind.is_none(), menu_open, &labels, w.kind) { w.kind = Some(i); w.source.clear(); }
            let mut ready = false;
            if let Some((_, kind)) = w.kind.and_then(|i| kinds.get(i)).copied() {
                // A line across the window under the type (orig/05-backend/04).
                ui.add_space(12.0);
                let y = ui.cursor().min.y;
                ui.painter().hline(left..=right, y, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER));
                let sources = kind.map(|k| query_sources(&app.project, k)).unwrap_or_default();
                if sources.is_empty() {
                    ui.add_space(38.0);
                    query_illustration(ui);
                    let (title, text) = match kind {
                        Some(QueryKind::Collection | QueryKind::Document) => ("No collections added", "Go to the Firestore tab on the left to create your first Firestore collection. Then, come back to query the collection."),
                        Some(QueryKind::Api) => ("No API calls defined", "Go to the API tab on the left to create your first API call. Then, come back to query the call."),
                        Some(QueryKind::Sqlite) => ("No SQLite queries defined", "Go to the SQLite settings page on the left to create your first query!"),
                        Some(QueryKind::Algolia) => ("No Algolia indexed\ncollections configured", "Learn more about using Algolia in your project in the Algolia tab under Integrations in Project Settings."),
                        Some(QueryKind::Supabase) => ("No tables imported", "Import your tables in Supabase settings first."),
                        None => ("No custom classes", "Define a custom class with a method that returns Future<T> or Stream<T> to use this query type."),
                    };
                    ui.vertical_centered(|ui| {
                        ui.add_space(32.0);
                        ui.label(RichText::new(title).font(crate::settings_ui::bold(14.0)).color(TEXT));
                        ui.add_space(10.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(egui::Label::new(RichText::new(text).size(13.0).color(MUTED).line_height(Some(19.0))).wrap());
                    });
                    // The original lets Confirm through for SQLite only (orig/05-backend/010).
                    ready = kind == Some(QueryKind::Sqlite);
                } else if let Some(kind) = kind {
                    ui.add_space(16.0);
                    let label = match kind { QueryKind::Api => "API Call Name", QueryKind::Supabase => "Table", QueryKind::Sqlite => "Query Name", QueryKind::Algolia => "Index", _ => "Collection" };
                    ui.label(RichText::new(label).size(12.5).color(MUTED));
                    ui.add_space(6.0);
                    let items: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
                    let selected = sources.iter().position(|s| *s == w.source);
                    let shown = if w.source.is_empty() { "Select…".to_string() } else { w.source.clone() };
                    if let Some(i) = query_dropdown(ui, &shown, w.source.is_empty(), false, false, &items, selected) { w.source = sources[i].clone(); }
                    ready = !w.source.is_empty();
                }
            }
            // The buttons sit at the window's foot (orig/05-backend/03): a line, then Cancel and Confirm.
            let rest = (599.0 - 18.0 - 57.0 - (ui.cursor().min.y - top)).max(0.0);
            ui.add_space(rest);
            let y = ui.cursor().min.y;
            ui.painter().hline(left..=right, y, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 9.0;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(5.0);
                    let confirm = egui::Button::new(RichText::new("Confirm").size(13.5).color(if ready { egui::Color32::WHITE } else { egui::Color32::from_rgb(0x9A, 0x93, 0xD8) }))
                        .fill(if ready { crate::app::ACCENT } else { egui::Color32::from_rgb(0x3A, 0x33, 0x8C) }).corner_radius(6).min_size(egui::vec2(81.0, 32.0));
                    if ui.add(confirm).clicked() && ready {
                        if let Some((_, Some(kind))) = w.kind.and_then(|i| kinds.get(i)).copied() {
                            confirmed = Some(BackendQuery { kind, source: w.source.clone(), ..Default::default() });
                        }
                        w.open = false;
                    }
                    if ui.add(egui::Button::new(RichText::new("Cancel").size(13.5).color(TEXT)).fill(egui::Color32::TRANSPARENT).corner_radius(6).min_size(egui::vec2(75.0, 32.0)).stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER))).clicked() { w.open = false; }
                });
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(id, w));
    confirmed
}

pub fn backend_panel(app: &mut FlowApp, ui: &mut Ui) {
    let project = app.project.clone();
    let choices = scoped_choices(app);
    let clipboard = egui::Id::new("backend_query_clipboard");
    let has_query = target(app).is_some_and(|n| n.inspector.backend.is_some());
    if !has_query {
        // Only "Add Query" until there is one (right/tabs/tab-backend-0.png); it opens the
        // "Backend Query" window to choose the type and source (orig/05-backend).
        let add = crate::right::accent_wide(ui, Some(('\u{e902}', "flutterflow-icons")), "Add Query").on_hover_text("Add a backend query to this widget.");
        // The type menu opens with the window, as the original's (orig/05-backend/03).
        if add.clicked() { ui.data_mut(|d| d.insert_temp(egui::Id::new("backend_query_window"), QueryWindow { open: true, menu: true, ..Default::default() })); }
        if let Some(query) = query_window(app, ui, add.rect) {
            if let Some(node) = target_mut(app) { node.inspector.backend = Some(query); }
        }
        if let Some(query) = ui.ctx().data(|data| data.get_temp::<BackendQuery>(clipboard)) {
            if ui.button("Paste Backend Query").clicked() {
                if let Some(node) = target_mut(app) { node.inspector.backend = Some(query); }
            }
        }
        return;
    }
    let mut remove = false;
    let mut move_up = false;
    let can_move = app.selected.and_then(|id| app.root().and_then(|root| root.parent_of(id)))
        .and_then(|(id, _)| app.root().and_then(|root| root.find(id)))
        .is_some_and(|parent| parent.inspector.backend.is_none());
    let Some(node) = target_mut(app) else { return };
    let query = node.inspector.backend.as_mut().unwrap();
    ui.horizontal_wrapped(|ui| {
        if ui.button("Copy Query").clicked() { ui.ctx().data_mut(|data| data.insert_temp(clipboard, query.clone())); }
        if ui.add_enabled(can_move, egui::Button::new("Move to Parent")).clicked() { move_up = true; }
        if ui.button("Remove Query").clicked() { remove = true; }
    });
    field(ui, "Query Type", |ui| {
        let before = query.kind;
        egui::ComboBox::from_id_salt("backend_query_type").width(ui.available_width() - 8.0)
            .selected_text(query.kind.label()).show_ui(ui, |ui| {
                for kind in QueryKind::ALL { ui.selectable_value(&mut query.kind, kind, kind.label()); }
            });
        if before != query.kind { *query = BackendQuery { kind: query.kind, ..Default::default() }; }
    });
    let sources = query_sources(&project, query.kind);
    let source_label = match query.kind { QueryKind::Api => "API Call Name", QueryKind::Supabase => "Table", QueryKind::Sqlite => "Query Name", _ => "Collection" };
    let before = query.source.clone();
    select(ui, source_label, &mut query.source, &sources.iter().map(String::as_str).collect::<Vec<_>>());
    if before != query.source { query.filters.clear(); query.orders.clear(); query.arguments.clear(); }
    if sources.is_empty() { ui.colored_label(YELLOW, match query.kind {
        QueryKind::Api => "Add an API call in API Calls first.", QueryKind::Supabase => "Import your tables in Supabase settings first.",
        QueryKind::Sqlite => "Add a Read Query in SQLite settings first.", _ => "Create a collection in Firestore first.",
    }); }
    if matches!(query.kind, QueryKind::Collection | QueryKind::Supabase) {
        field(ui, "Query Result", |ui| {
            egui::ComboBox::from_id_salt("backend_result").selected_text(if query.single {
                if query.kind == QueryKind::Supabase { "Single Row" } else { "Single Document" }
            } else if query.kind == QueryKind::Supabase { "List of Rows" } else { "List of Documents" }).show_ui(ui, |ui| {
                ui.selectable_value(&mut query.single, false, if query.kind == QueryKind::Supabase { "List of Rows" } else { "List of Documents" });
                ui.selectable_value(&mut query.single, true, if query.kind == QueryKind::Supabase { "Single Row" } else { "Single Document" });
            });
        });
        if !query.single { field(ui, "Limit (0 = no limit)", |ui| { ui.add(egui::DragValue::new(&mut query.limit).range(0..=100000)); }); }
        let fields = query_fields(&project, query);
        fold(ui, "Filters", true, |ui| {
            if query.kind == QueryKind::Collection {
                ui.horizontal(|ui| { ui.selectable_value(&mut query.filter_any, false, "AND"); ui.selectable_value(&mut query.filter_any, true, "OR"); });
            }
            let mut remove = None;
            for (i, filter) in query.filters.iter_mut().enumerate() {
                ui.push_id(("filter", i), |ui| {
                    ui.horizontal(|ui| { ui.strong(format!("Filter {}", i + 1)); if ui.small_button("×").clicked() { remove = Some(i); } });
                    let before = filter.field.clone();
                    select(ui, "Field", &mut filter.field, &fields.iter().map(|v| v.name.as_str()).collect::<Vec<_>>());
                    if before != filter.field { if let Some(variable) = fields.iter().find(|v| v.name == filter.field) {
                        filter.value = Input::literal(variable.ty, "");
                    } }
                    let mut relations = vec!["Equal To", "Not Equal To", "Less Than", "Less Than Or Equal To", "Greater Than", "Greater Than Or Equal To", "In", "Not In"];
                    if query.kind == QueryKind::Collection { relations.extend(["Array Contains", "Array Contains Any"]); }
                    else { relations.extend(["Is", "Like", "ILike", "Contains", "Search (Full-Text)"]); }
                    select(ui, "Relation", &mut filter.relation, &relations);
                    if filter.relation == "Search (Full-Text)" {
                        select(ui, "Search Type", &mut filter.search_type, &["Websearch", "All Words", "Phrase", "Raw tsquery"]);
                        text(ui, "Language", &mut filter.language);
                    }
                    input_ui_list(ui, "Value", &mut filter.value, &choices, ["In", "Not In", "Array Contains Any", "Contains"].contains(&filter.relation.as_str()));
                    ui.separator();
                });
            }
            if let Some(index) = remove { query.filters.remove(index); }
            if ui.button("+ Add Filter").clicked() { query.filters.push(QueryFilter::default()); }
        });
        fold(ui, "Ordering", true, |ui| {
            let mut remove = None;
            for (i, order) in query.orders.iter_mut().enumerate() {
                ui.push_id(("order", i), |ui| {
                    select(ui, "Order By", &mut order.field, &fields.iter().map(|v| v.name.as_str()).collect::<Vec<_>>());
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut order.descending, false, "Increasing");
                        ui.selectable_value(&mut order.descending, true, "Decreasing");
                        if ui.small_button("×").clicked() { remove = Some(i); }
                    });
                });
            }
            if let Some(index) = remove { query.orders.remove(index); }
            if ui.button("+ Add Order").clicked() { query.orders.push(QueryOrder::default()); }
        });
        if query.kind == QueryKind::Collection {
            toggle(ui, "Single Time Query", &mut query.single_time);
            toggle(ui, "Hide Widget If No Match", &mut query.hide_if_empty);
            toggle(ui, "Ignore Empty Filter Values", &mut query.ignore_empty);
            toggle(ui, "Filter on Null Values", &mut query.filter_null);
        }
        if !query.single {
            toggle(ui, "Enable Infinite Scroll", &mut query.infinite_scroll);
            if query.infinite_scroll {
                let mut page_size=query.effective_page_size();
                field(ui, "Page Size", |ui| { if ui.add(egui::DragValue::new(&mut page_size).range(1..=1000)).changed() { query.page_size=page_size; } });
            }
            if query.kind==QueryKind::Supabase || (query.kind==QueryKind::Collection && query.infinite_scroll) {
                toggle(ui,"Listen For Changes",&mut query.listen_for_changes);
                if query.kind==QueryKind::Collection {
                    ui.label(RichText::new("Keep loaded documents up to date. New or deleted items do not change the list.").size(11.0).color(MUTED));
                }
            }
        }
    }
    if query.kind == QueryKind::Document { input_ui(ui, "Document Reference", &mut query.reference, &choices); toggle(ui, "Single Time Query", &mut query.single_time); }
    if query.kind == QueryKind::Algolia { input_ui(ui, "Search Term", &mut query.search, &choices); field(ui, "Max Results", |ui| { ui.add(egui::DragValue::new(&mut query.limit).range(0..=10000)); }); }
    if query.kind == QueryKind::Api {
        if let Some(call) = project.api_calls.iter().find(|call| call.name == query.source) {
            fold(ui, "Variables", true, |ui| {
                for variable in &call.variables {
                    let input = query.arguments.entry(variable.name.clone()).or_insert_with(|| Input::literal(variable.ty, &variable.default));
                    input_ui_list(ui, &variable.name, input, &choices, variable.is_list);
                }
                if call.variables.is_empty() { ui.label(RichText::new("This API call has no variables.").color(MUTED)); }
            });
        }
    }
    if query.kind == QueryKind::Sqlite {
        let queries: Vec<crate::provider_pages::SqlQuery> = serde_json::from_str(&crate::settings::get(&project, "sqlite.read_queries", "[]")).unwrap_or_default();
        if let Some(sql) = queries.iter().find(|sql| sql.name == query.source) {
            fold(ui, "Variables", true, |ui| {
                for variable in &sql.variables {
                    if let Some(name) = variable.first() {
                        let ty = match variable.get(1).map(String::as_str) { Some("Integer") => VarType::Integer, Some("Double") => VarType::Double, Some("Boolean") => VarType::Boolean, _ => VarType::String };
                        input_ui(ui, name, query.arguments.entry(name.clone()).or_insert_with(|| Input::literal(ty, "")), &choices);
                    }
                }
            });
        }
    }
    fold(ui, "Backend Query Loading Widget", false, |ui| query_widget_ui(ui, &mut query.loading, &project));
    if !query.single && query.kind != QueryKind::Document {
        toggle(ui, "Show Empty List Widget", &mut query.show_empty);
        if query.show_empty { fold(ui, "Empty List Widget", true, |ui| query_widget_ui(ui, &mut query.empty, &project)); }
    }
    fold(ui, "Query Cache Settings", false, |ui| {
        toggle(ui, "Enable Query Caching", &mut query.cache.enabled);
        if query.cache.enabled {
            select(ui, "Scope", &mut query.cache.scope, &["App Level", "Page Level"]);
            text(ui, "Query Name", &mut query.cache.name);
            input_ui(ui, "Unique Key", &mut query.cache.unique_key, &choices);
            input_ui(ui, "Should Override Cache", &mut query.cache.override_cache, &choices);
        }
    });
    for issue in query_errors(&project, query) { ui.colored_label(YELLOW, issue); }
    ui.hyperlink_to("Backend Query documentation", "https://docs.flutterflow.io/resources/backend-query/");
    if remove { node.inspector.backend = None; }
    if move_up {
        let old_id=node.id;
        let query = node.inspector.backend.take();
        let parent = app.selected.and_then(|id| app.root().and_then(|root| root.parent_of(id))).map(|(id, _)| id);
        if let Some(parent) = parent {
            if let Some(root)=app.root_mut(){
                if let Some(node)=root.find_mut(parent){node.inspector.backend=query;}
                root.walk_mut(&mut |node| {
                    for binding in node.props.bindings.values_mut(){if binding.source==Source::BackendQuery&&binding.page==Some(old_id){binding.page=Some(parent);binding.name=format!("query{parent}");}}
                    if let Some(value)=node.inspector.dynamic.as_mut().and_then(|d|d.value.as_mut()){if value.source==Source::BackendQuery&&value.page==Some(old_id){value.page=Some(parent);value.name=format!("query{parent}");}}
                });
            }
        }
    }
}

fn query_widget_ui(ui: &mut Ui, widget: &mut QueryWidget, project: &Project) {
    select(ui, "Loading Widget Type", &mut widget.kind, &["Default", "Image", "Component"]);
    if widget.kind == "Default" { return; }
    toggle(ui, "View in UI Builder", &mut widget.view_in_builder);
    if widget.kind == "Image" {
        select(ui, "Image Type", &mut widget.image_type, &["Network", "Asset"]);
        if widget.image_type == "Asset" { select(ui, "Image", &mut widget.image, &project.assets.iter().map(String::as_str).collect::<Vec<_>>()); }
        else { text(ui, "Image URL", &mut widget.image); }
    } else {
        field(ui, "Component", |ui| {
            let selected = project.component(widget.component).map(|c| c.name.as_str()).unwrap_or("Select component…");
            egui::ComboBox::from_id_salt("query_widget_component").selected_text(selected).show_ui(ui, |ui| {
                for component in &project.components { ui.selectable_value(&mut widget.component, component.id, &component.name); }
            });
        });
    }
    field(ui, "Width", |ui| { ui.add(egui::DragValue::new(&mut widget.width).range(1.0..=4000.0).suffix(" px")); });
    field(ui, "Padding", |ui| { ui.add(egui::DragValue::new(&mut widget.padding).range(0.0..=200.0).suffix(" px")); });
    toggle(ui, "Center Image", &mut widget.center);
}

/// The query window's hint while no source is chosen (the project's error says it in FlutterFlow's words: `node_errors`).
const SOURCE_HINT: &str = "Select an existing data source.";

pub fn query_errors(project: &Project, query: &BackendQuery) -> Vec<String> {
    let mut issues = vec![];
    if !query_sources(project, query.kind).contains(&query.source) { issues.push(SOURCE_HINT.into()); }
    if query.cache.enabled && query.cache.name.trim().is_empty() { issues.push("Enter a query name to enable caching.".into()); }
    let fields = query_fields(project, query);
    for filter in &query.filters { if !fields.iter().any(|v| v.name == filter.field) { issues.push(format!("Select a field for filter {}.", issues.len() + 1)); } }
    if query.kind == QueryKind::Supabase && query.listen_for_changes && query.filters.len() > 1 { issues.push("Supabase real-time streaming supports only one filter.".into()); }
    if query.infinite_scroll && query.kind == QueryKind::Supabase && query.orders.is_empty() { issues.push("Order by the table's primary key for infinite scroll.".into()); }
    if query.kind == QueryKind::Supabase && crate::settings::get(project,"supabase.enabled","false") != "true" { issues.push("Enable and connect Supabase in Settings before running this query.".into()); }
    if query.kind == QueryKind::Sqlite && crate::settings::get(project,"sqlite.database","").is_empty() { issues.push("Upload the SQLite database in Settings before running this query.".into()); }
    // A call processing a streaming response is only run by an API Call action (crate::online_actions).
    if query.kind == QueryKind::Api { if let Some(error) = crate::online_actions::streaming_query_error(project, &query.source) { issues.push(error.into()); } }
    issues
}

/// Each problem said with its page or component ("HomePage › Collection not set in backend query for Column"), for
/// the export's report; the editor lists them at their widget (`widget_errors`).
pub fn project_errors(project: &Project) -> Vec<String> {
    widget_errors(project).into_iter().map(|(owner, _, message)| {
        let name = project.page(owner).map(|pg| pg.name.clone()).or_else(|| project.component(owner).map(|c| c.name.clone())).unwrap_or_default();
        format!("{name} › {message}")
    }).collect()
}

/// The widgets' problems with their page or component and widget ids: FlutterFlow's messages, which name the widget
/// ("Collection not set in backend query for Column", 7.2.41 pp+0xd79a0; seen: shots/chasse-bugs/ff/C10). They were
/// "Column: Select an existing data source.", which didn't say which of a project's Columns.
pub fn widget_errors(project: &Project) -> Vec<(u64, u64, String)> {
    let mut errors = vec![];
    let owners = project.pages.iter().map(|pg| (pg.id, &pg.root)).chain(project.components.iter().map(|c| (c.id, &c.root)));
    for (owner, root) in owners {
        root.walk(&mut |node| errors.extend(node_errors(project, node).into_iter().map(|e| (owner, node.id, e))));
    }
    errors
}

/// A widget's problems.
fn node_errors(project: &Project, node: &Node) -> Vec<String> {
    let mut errors = vec![];
    let name = node.display_name();
    for (key,input) in &node.inspector.widget_fields {
        let mut binding=Binding::new(Source::Sample,"Property");binding.args.insert(key.clone(),input.clone());
        if let Some(error)=crate::variable_sources::validate(&binding){errors.push(format!("{name}: {error}"));}
    }
    errors.extend(additional_errors(node.kind,&node.inspector.additional_properties).into_iter().map(|error|format!("{name}: {error}")));
    if let Some(query) = &node.inspector.backend {
        let sourced = query_sources(project, query.kind).contains(&query.source);
        // FlutterFlow's messages for the source of each kind of query (pp+0xd79a0…, "API call not found", "SQLite
        // query not found", "Table is not properly set in database query for …").
        let source_error = match query.kind {
            _ if sourced => None,
            QueryKind::Collection | QueryKind::Document if query.source.trim().is_empty() => Some(format!("Collection not set in backend query for {name}")),
            QueryKind::Collection | QueryKind::Document => Some(format!("Non-existent Collection specified in backend query for {name}")),
            QueryKind::Api => Some("API call not found".to_string()),
            QueryKind::Supabase => Some(format!("Table is not properly set in database query for {name}")),
            QueryKind::Sqlite => Some("SQLite query not found".to_string()),
            QueryKind::Algolia => Some(format!("{name}: Select an existing data source.")),
        };
        errors.extend(source_error);
        errors.extend(query_errors(project,query).into_iter().filter(|e| e != SOURCE_HINT).map(|error|format!("{name}: {error}")));
    }
    if let Some(dynamic) = &node.inspector.dynamic {
        // FlutterFlow's two messages (pp+0xd7980, pp+0xd7990).
        if dynamic_name_error(&dynamic.variable).is_some() {
            errors.push(format!("Dynamic children variable name is invalid on {name}"));
        } else if dynamic.value.is_none() || node.children.is_empty() {
            errors.push(format!("Dynamic children variable not properly configured for {name}"));
        }
    }
    errors
}

pub fn remap_references(node: &mut Node, ids: &std::collections::HashMap<u64,u64>) {
    fn binding(binding: &mut Binding, ids: &std::collections::HashMap<u64,u64>) {
        if matches!(binding.source,Source::DynamicItem|Source::BackendQuery) { if let Some(id) = binding.page { if let Some(new) = ids.get(&id) {binding.page=Some(*new);} } }
        if matches!(binding.source,Source::WidgetState|Source::WidgetFocus) { if let Ok(id)=binding.name.parse::<u64>() {if let Some(new)=ids.get(&id) {binding.name=new.to_string();}} }
        for value in binding.args.values_mut() { input(value,ids); }
    }
    fn input(value: &mut Input, ids:&std::collections::HashMap<u64,u64>) {if let Some(b)=value.variable.as_mut(){binding(b,ids);}}
    // An action's widget (Validate Form's Form, Set Form Field's field…): the copy's own when it was copied with it,
    // as FlutterFlow's paste and Duplicate (shots/chasse-bugs/ff2, D1); a widget outside the copy stays the original.
    fn actions(list: &mut [crate::model::Action], ids: &std::collections::HashMap<u64,u64>) {
        use crate::model::Action;
        for action in list {
            match action {
                Action::Do(call) => {
                    let widget_params: Vec<&str> = crate::actions::def(&call.kind).map(|d| d.params.iter().filter(|p| matches!(p.kind, crate::actions::P::Widget(_))).map(|p| p.key).collect()).unwrap_or_default();
                    for key in widget_params {
                        if let Some(value) = call.params.get_mut(key) {
                            if let Some(new) = value.trim().parse::<u64>().ok().and_then(|id| ids.get(&id)) { *value = new.to_string(); }
                        }
                    }
                }
                Action::Conditional { then, else_ifs, otherwise, .. } => {
                    actions(then, ids);
                    for branch in else_ifs { actions(&mut branch.actions, ids); }
                    actions(otherwise, ids);
                }
                Action::Loop { body, .. } => actions(body, ids),
                Action::Parallel { branches } => for branch in branches { actions(branch, ids); },
                Action::TryCatch { body, catch } => { actions(body, ids); actions(catch, ids); }
                _ => {}
            }
        }
    }
    node.walk_mut(&mut |node| {
        for flow in &mut node.flows { actions(&mut flow.actions, ids); }
        for b in node.props.bindings.values_mut(){binding(b,ids);}
        if let Some(dynamic)=node.inspector.dynamic.as_mut(){if let Some(b)=dynamic.value.as_mut(){binding(b,ids);}}
        for value in node.inspector.component_arguments.values_mut(){input(value,ids);}
        for value in node.inspector.widget_fields.values_mut(){input(value,ids);}
        for animation in &mut node.animations {for value in animation.settings.values.values_mut(){input(value,ids);}}
        if let Some(query)=node.inspector.backend.as_mut(){
            for value in query.arguments.values_mut(){input(value,ids);}
            for filter in &mut query.filters{input(&mut filter.value,ids);}
            for value in [&mut query.reference,&mut query.search,&mut query.cache.unique_key,&mut query.cache.override_cache]{input(value,ids);}
        }
    });
}

pub fn dynamic_panel(app: &mut FlowApp, ui: &mut Ui) {
    let Some(node) = app.selected_node().filter(|node| dynamic_configurable(node)) else { return };
    let id = node.id;
    ui.push_id(("dynamic_children", id), |ui| dynamic_settings(app, ui));
}

fn dynamic_settings(app: &mut FlowApp, ui: &mut Ui) {
    let choices = scoped_choices(app);
    let Some(node) = app.selected_node_mut() else { return };
    if !dynamic_configurable(node) { return; }
    if node.inspector.dynamic.is_none() {
        heading(ui, "Generate Dynamic Children", "Repeat the first child for each item in a list variable.");
        if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("+ Generate Dynamic Children").fill(ACCENT)).clicked() {
            node.inspector.dynamic = Some(DynamicChildren::default());
        }
        if node.children.is_empty() { ui.colored_label(YELLOW, "Add a child widget to use as the template."); }
        ui.hyperlink_to("Generate Dynamic Children documentation", "https://docs.flutterflow.io/resources/ui/widgets/composing-widgets/generate-dynamic-children/");
        return;
    }
    // FlutterFlow's tab once set (03b-…-generate-dynamic-children.png): the orange title, Variable Name, Max Items, the
    // list as its chip (its description, a pencil), an orange Remove.
    ui.label(RichText::new("Generating Children from Variable").font(egui::FontId::new(13.5, crate::render::bold_family())).color(crate::bindings::CHIP_ORANGE));
    ui.add_space(8.0);
    let max_id = egui::Id::new(("dynamic_max_items", node.id));
    let name_id = egui::Id::new(("dynamic_variable_name", node.id));
    let template_missing = node.children.is_empty();
    let dynamic = node.inspector.dynamic.as_mut().unwrap();
    let label = |ui: &mut Ui, text: &str| { ui.label(RichText::new(text).color(MUTED).size(12.5)); };
    label(ui, "Variable Name");
    if ui.add(egui::TextEdit::singleline(&mut dynamic.variable).id(name_id).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center)).changed() {
        // Original generator build 0x1f93640: allow [a-zA-Z0-9_].
        dynamic.variable.retain(|c| c.is_ascii_alphanumeric() || c == '_');
    }
    if let Some(error) = dynamic_name_error(&dynamic.variable) { ui.colored_label(YELLOW, error); }
    ui.add_space(6.0);
    label(ui, "Max Items");
    // Keep incomplete signed input (e.g. "-") while editing; normalize
    // only after focus leaves. The buffer belongs to this selected node.
    let (stored, mut value) = ui.ctx().data_mut(|data| data.get_temp::<(i64, String)>(max_id))
        .unwrap_or_else(|| (dynamic.max_items, dynamic.max_items_text()));
    if stored != dynamic.max_items { value = dynamic.max_items_text(); }
    let response = ui.add(egui::TextEdit::singleline(&mut value).id(max_id).hint_text("Leave empty for no limit...")
        .desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center));
    if response.changed() { dynamic.set_max_items_text(&value); }
    if response.lost_focus() { value = dynamic.max_items_text(); }
    ui.ctx().data_mut(|data| data.insert_temp(max_id, (dynamic.max_items, value)));
    ui.add_space(6.0);
    label(ui, "Value");
    let lists: Vec<&Choice> = choices.iter().filter(|c| c.is_list && c.available).collect();
    let pick = |ui: &mut Ui, value: &mut Option<Binding>| {
        if lists.is_empty() { ui.label(RichText::new("Create a List field in App State, Local State or Page Parameters, or add a list backend query.").color(MUTED)); }
        for choice in &lists {
            if ui.button(format!("{} · {}", choice.binding.source.label(), choice.label)).clicked() { *value = Some(choice.binding.clone()); ui.close(); }
        }
    };
    match dynamic.value.clone() {
        Some(binding) => {
            let chip = crate::bindings::chip(ui, "dynamic_value", crate::bindings::type_glyph(VarType::Json, true), &crate::bindings::describe(&binding), true);
            let response = ui.interact(chip.rect, ui.id().with("dynamic_value_menu"), egui::Sense::click());
            egui::Popup::menu(&response).show(|ui| pick(ui, &mut dynamic.value));
        }
        None => {
            let response = ui.add_sized([ui.available_width(), 32.0], egui::Button::new(RichText::new("Set from Variable").color(crate::bindings::CHIP_ORANGE)));
            egui::Popup::menu(&response).show(|ui| pick(ui, &mut dynamic.value));
        }
    }
    if let Some(binding) = dynamic.value.as_mut() {
        if binding.source == Source::BackendQuery {
            input_ui(ui, "JSON Path", binding.args.entry("path".into()).or_insert_with(|| Input::literal(VarType::String, "$")), &[]);
        }
    }
    if template_missing { ui.colored_label(YELLOW, "Add a child widget to use as the template."); }
    ui.add_space(22.0);
    let remove = ui.add(egui::Button::new(RichText::new("Remove").color(RED).size(13.0)).fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(58, 44, 40))).corner_radius(6.0).min_size(egui::vec2(88.0, 32.0)));
    if remove.clicked() { node.inspector.dynamic = None; }
}

pub fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.all(|c| c.is_ascii_alphanumeric() || c == '_') &&
        !["class", "if", "else", "return", "null", "true", "false", "final", "var", "void", "this", "widget", "context", "super"].contains(&name)
}

/// One field of the State Management draft (rubriques20261114/orig/02-page-tabs): the variable,
/// whether a type was chosen ("Select type" until then), the card open, the list editor open.
#[derive(Clone, PartialEq)]
pub struct DraftField { pub var: Variable, pub typed: bool, pub open: bool, pub list_open: bool }

#[derive(Clone, Default)]
struct StateDraft { owner: u64, fields: Vec<DraftField>, type_menu: Option<usize>, focus: Option<usize> }

fn state_draft_id() -> egui::Id { egui::Id::new("local_state_draft") }

/// Audit states (panel_parity R-page-state-*): what the original showed after each click.
pub fn local_state_audit(app: &mut FlowApp, ctx: &egui::Context, name: &str) {
    let Some(page) = app.page_mut() else { return };
    let owner = page.id;
    let field = |name: &str, ty: Option<VarType>, list: bool, open: bool, list_open: bool, default: &str| {
        let mut var = Variable::new(name, ty.unwrap_or(VarType::String), default);
        var.is_list = list;
        DraftField { var, typed: ty.is_some(), open, list_open }
    };
    let mut draft = StateDraft { owner, fields: vec![], type_menu: None, focus: None };
    match name {
        // Added as a click adds it: its name has the focus.
        "R-page-state-draft" => { draft.fields.push(field("", None, false, true, false, "")); draft.focus = Some(0); }
        "R-page-state-type" => { draft.fields.push(field("", None, false, true, false, "")); draft.type_menu = Some(0); }
        "R-page-state-string" => draft.fields.push(field("parityTest", Some(VarType::String), false, true, false, "")),
        "R-page-state-list" => draft.fields.push(field("parityTest", Some(VarType::String), true, true, true, "[\"Hello World\"]")),
        "R-page-state-field" | "R-page-state-expanded" => {
            let mut var = Variable::new("parityTest", VarType::String, "[\"Hello World\"]");
            var.is_list = true;
            page.state = vec![var.clone()];
            draft.fields.push(DraftField { var, typed: true, open: name == "R-page-state-expanded", list_open: false });
        }
        _ => return,
    }
    ctx.data_mut(|d| d.insert_temp(state_draft_id(), draft));
}

/// The type's label as the original's cards show it ("List < String >").
fn state_type_label(v: &Variable) -> String {
    let base = match v.ty { VarType::DataType | VarType::Enum | VarType::CustomClass if !v.data_type.is_empty() => v.data_type.clone(), ty => ty.label().to_string() };
    if v.is_list { format!("List < {base} >") } else { base }
}

fn lucide(glyph: char, size: f32, color: egui::Color32) -> RichText {
    RichText::new(glyph.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(size).color(color)
}

fn glyph_button(ui: &mut Ui, glyph: char, tip: &str) -> egui::Response {
    ui.add(egui::Button::new(lucide(glyph, 14.0, MUTED)).frame(false)).on_hover_text(tip)
}

/// "Local Page State Variables" (State Management, orig/02-page-tabs/09..28): a draft of the
/// fields, each a "State Field" card (Field Name, Description, Type with its 22 kinds, Is List |
/// Nullable, Initial Field Value), "+ Add Field", and Cancel / Confirm while it differs.
pub fn local_state_panel(app: &mut FlowApp, ui: &mut Ui) {
    let component = matches!(app.editing, Editing::Component(_));
    ui.label(RichText::new(if component { "Local Component State Variables" } else { "Local Page State Variables" }).font(crate::settings_ui::bold(13.5)).color(TEXT));
    ui.add_space(4.0);
    let mut types = crate::values::type_names(&app.project);
    types.extend(crate::custom_classes::classes(&app.project).into_iter().filter(|c| !c.is_enum).map(|c| format!("class:{}", c.name)));
    let owner = if component { app.root_mut().map(|r| r.id).unwrap_or(0) } else { app.page_mut().map(|p| p.id).unwrap_or(0) };
    let state = if component { &mut app.root_mut().unwrap().inspector.component_state } else { &mut app.page_mut().unwrap().state };
    let committed: Vec<DraftField> = state.iter().map(|v| DraftField { var: v.clone(), typed: true, open: false, list_open: false }).collect();
    let mut draft: StateDraft = ui.data(|d| d.get_temp(state_draft_id())).filter(|d: &StateDraft| d.owner == owner).unwrap_or(StateDraft { owner, fields: committed.clone(), type_menu: None, focus: None });
    let dirty = draft.fields.iter().map(|f| (&f.var, f.typed)).ne(committed.iter().map(|f| (&f.var, f.typed)));
    if draft.fields.is_empty() {
        ui.label(RichText::new(if component { "No state variables yet. Add a field to store values in this component." } else { "No state variables yet. Add a field to store values on this page." }).size(12.5).color(MUTED));
        ui.add_space(8.0);
    }
    let names: Vec<String> = draft.fields.iter().map(|f| f.var.name.clone()).collect();
    let mut remove = None;
    let type_menu = draft.type_menu.take();
    let focus = draft.focus.take();
    for (i, field) in draft.fields.iter_mut().enumerate() {
        ui.push_id(("state_field", i), |ui| {
            egui::Frame::new().stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if field.open {
                            ui.label(RichText::new("State Field").font(crate::settings_ui::bold(13.0)).color(TEXT));
                        } else {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(RichText::new(&field.var.name).font(crate::settings_ui::bold(13.0)).color(TEXT));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.label(lucide(field.var.ty.state_icon(), 12.0, MUTED));
                                    ui.label(RichText::new(state_type_label(&field.var)).size(12.0).color(MUTED));
                                });
                            });
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if glyph_button(ui, if field.open { '\u{e06d}' } else { '\u{e06f}' }, if field.open { "Collapse" } else { "Expand" }).clicked() { field.open = !field.open; }
                            if glyph_button(ui, '\u{e18e}', "Delete").clicked() { remove = Some(i); }
                        });
                    });
                });
                if !field.open { return; }
                // Measured on orig/02-page-tabs/10-add-field: a rule under the header, fields 32
                // tall, 22 px from a field to the next label.
                let rule = ui.min_rect().bottom();
                ui.painter().hline(ui.min_rect().x_range(), rule, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER));
                egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 14 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.label(RichText::new("Field Name").size(12.5).color(MUTED));
                    let name_edit = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut field.var.name).vertical_align(egui::Align::Center));
                    // A new field's name takes the focus (orig/02-page-tabs/10-add-field).
                    if focus == Some(i) { name_edit.request_focus(); }
                    ui.add_space(8.0);
                    ui.label(RichText::new("Description").size(12.5).color(MUTED));
                    ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut field.var.description).vertical_align(egui::Align::Center));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Type").size(12.5).color(MUTED));
                    // The type dropdown: "Select type" until chosen, each kind with its icon.
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
                    ui.painter().rect_stroke(rect, 8, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
                    if field.typed {
                        ui.painter().text(rect.left_center() + egui::vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, field.var.ty.state_icon().to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), TEXT);
                        ui.painter().text(rect.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, field.var.ty.label(), egui::FontId::proportional(13.0), TEXT);
                    } else {
                        ui.painter().text(rect.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, "Select type", egui::FontId::proportional(13.0), MUTED);
                    }
                    ui.painter().text(rect.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, "\u{e06d}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
                    let popup_id = egui::Popup::default_response_id(&response);
                    if type_menu == Some(i) { egui::Popup::open_id(ui.ctx(), popup_id); }
                    egui::Popup::menu(&response).width(rect.width()).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
                            // One row every 32 px (orig/02-page-tabs/11-type-menu).
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (ty, glyph) in VarType::STATE_TYPES {
                                let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
                                if hit.hovered() || (field.typed && field.var.ty == ty) { ui.painter().rect_filled(row, 6, crate::app::PANEL2); }
                                ui.painter().text(row.left_center() + egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
                                ui.painter().text(row.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, ty.label(), egui::FontId::proportional(13.0), TEXT);
                                if hit.clicked() {
                                    if !field.typed || field.var.ty != ty { field.var.default.clear(); }
                                    field.var.ty = ty; field.typed = true; ui.close();
                                }
                            }
                        });
                    });
                    if matches!(field.var.ty, VarType::DataType | VarType::Enum) && field.typed {
                        let is_enum = field.var.ty == VarType::Enum;
                        select(ui, if is_enum { "Enum" } else { "Data Type Name" }, &mut field.var.data_type,
                            &types.iter().filter(|name| name.starts_with("enum:") == is_enum && !name.starts_with("class:")).map(|name| name.trim_start_matches("enum:")).collect::<Vec<_>>());
                    }
                    if field.var.ty == VarType::CustomClass && field.typed {
                        select(ui, "Class", &mut field.var.data_type, &types.iter().filter_map(|name| name.strip_prefix("class:")).collect::<Vec<_>>());
                    }
                    // Is List | Nullable (Nullable only for a single, typed value).
                    ui.columns(2, |cols| {
                        let before = field.var.is_list;
                        crate::right::square_check(&mut cols[0], &mut field.var.is_list, "Is List", MUTED);
                        if field.var.is_list != before { field.var.default.clear(); }
                        if field.typed && !field.var.is_list {
                            let mut nullable = !field.var.required;
                            if crate::right::square_check(&mut cols[1], &mut nullable, "Nullable", MUTED).changed() { field.var.required = !nullable; }
                        }
                    });
                    if !field.typed { return; }
                    ui.add_space(4.0);
                    let required = field.var.required && !field.var.is_list;
                    // Spacing measured on orig/02-page-tabs/24-add-item.
                    ui.add_space(12.0);
                    ui.label(RichText::new(if required { "Initial Field Value (Required)" } else { "Initial Field Value (Optional)" }).size(12.5).color(MUTED));
                    let icon = field.var.ty.state_icon();
                    if field.var.is_list {
                        // "☰ List < T > ›": opens the items, each numbered with a trash, and "+ Add Item".
                        let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
                        ui.painter().rect_stroke(row, 8, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
                        ui.painter().text(row.left_center() + egui::vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, "\u{e106}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
                        ui.painter().text(row.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, state_type_label(&field.var), egui::FontId::proportional(13.0), TEXT);
                        ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, if field.list_open { "\u{e06d}" } else { "\u{e06f}" }, egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
                        if hit.clicked() { field.list_open = !field.list_open; }
                        if field.list_open {
                            ui.add_space(4.0);
                            let mut items: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(&field.var.default).unwrap_or_default().into_iter()
                                .map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).collect();
                            let before = items.clone();
                            let mut drop = None;
                            for (n, item) in items.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add_space(12.0);
                                    ui.label(RichText::new((n + 1).to_string()).size(12.5).color(MUTED));
                                    ui.add_space(8.0);
                                    egui::Frame::new().stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(8).inner_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(lucide(icon, 13.0, MUTED));
                                            ui.add_sized([ui.available_width() - 34.0, 30.0], egui::TextEdit::singleline(item).frame(false).vertical_align(egui::Align::Center));
                                        });
                                    });
                                    if glyph_button(ui, '\u{e18e}', "Delete item").clicked() { drop = Some(n); }
                                });
                            }
                            if let Some(n) = drop { items.remove(n); }
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.add_space(24.0);
                                if ui.add(egui::Button::new(RichText::new("+   Add Item").size(13.0).color(TEXT)).frame(false)).clicked() {
                                    items.push(match field.var.ty { VarType::String => "Hello World".into(), VarType::Integer | VarType::Double => "0".into(), VarType::Boolean => "false".into(), _ => String::new() });
                                }
                            });
                            if items != before { field.var.default = serde_json::to_string(&items).unwrap_or_default(); }
                            ui.add_space(8.0);
                        }
                    } else {
                        egui::Frame::new().stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 0)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(lucide(icon, 13.0, MUTED));
                                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut field.var.default).frame(false).hint_text(field.var.ty.label()).vertical_align(egui::Align::Center));
                            });
                        });
                    }
                    if !field.var.name.is_empty() && !valid_identifier(&field.var.name) { ui.colored_label(YELLOW, "Enter a valid field name."); }
                    if names.iter().filter(|name| **name == field.var.name).count() > 1 { ui.colored_label(YELLOW, "This field name is already in use."); }
                });
            });
            ui.add_space(4.0);
        });
    }
    if let Some(i) = remove { draft.fields.remove(i); }
    if crate::settings_ui::primary_wide(ui, Some('\u{e13d}'), "Add Field").clicked() {
        draft.fields.push(DraftField { var: Variable::new("", VarType::String, ""), typed: false, open: true, list_open: false });
        draft.focus = Some(draft.fields.len() - 1);
    }
    if dirty {
        ui.add_space(10.0);
        let mut confirm = false; let mut cancel = false;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                confirm = ui.add(egui::Button::new(RichText::new("Confirm").color(egui::Color32::WHITE)).fill(crate::app::ACCENT).min_size(egui::vec2(80.0, 34.0))).clicked();
                cancel = ui.add(egui::Button::new("Cancel").min_size(egui::vec2(76.0, 34.0)).stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER))).clicked();
            });
        });
        let valid = draft.fields.iter().all(|f| f.typed && valid_identifier(&f.var.name))
            && draft.fields.iter().all(|f| draft.fields.iter().filter(|g| g.var.name == f.var.name).count() == 1);
        if confirm && !valid { ui.colored_label(YELLOW, "Give every field a valid, unique name and a type."); }
        if confirm && valid {
            *state = draft.fields.iter().map(|f| f.var.clone()).collect();
            for f in &mut draft.fields { f.open = false; }
        }
        if cancel { draft.fields = committed; }
    }
    ui.data_mut(|d| d.insert_temp(state_draft_id(), draft));
}

pub fn variables_ui(ui: &mut Ui, variables: &mut Vec<Variable>, types: &[String], base: &str) {
    variables_ui_with(ui, variables, types, base, false);
}

/// `child_widget` also offers the "Child Widget" type (component parameters only,
/// allowedWidgetClassParametersMap 0xbcc298 includeChildWidget).
pub fn variables_ui_with(ui: &mut Ui, variables: &mut Vec<Variable>, types: &[String], base: &str, child_widget: bool) {
    let names: Vec<_> = variables.iter().map(|v| v.name.clone()).collect();
    let mut remove = None;
    for (i, variable) in variables.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            crate::app::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Field {}", i + 1)).color(MUTED));
                    if ui.small_button("Delete").clicked() { remove = Some(i); }
                });
                text(ui, "Field Name", &mut variable.name);
                field(ui, "Data Type", |ui| {
                    egui::ComboBox::from_id_salt("local_field_type").selected_text(variable.ty.label()).show_ui(ui, |ui| {
                        for ty in VarType::ALL { ui.selectable_value(&mut variable.ty, ty, ty.label()); }
                        if child_widget { ui.selectable_value(&mut variable.ty, VarType::ChildWidget, VarType::ChildWidget.label()); }
                    });
                });
                if matches!(variable.ty, VarType::DataType | VarType::Enum) {
                    let is_enum = variable.ty == VarType::Enum;
                    select(ui, if is_enum { "Enum" } else { "Data Type Name" }, &mut variable.data_type,
                        &types.iter().filter(|name| name.starts_with("enum:") == is_enum && !name.starts_with("class:")).map(|name| name.trim_start_matches("enum:")).collect::<Vec<_>>());
                }
                if variable.ty == VarType::CustomClass {
                    select(ui, "Class", &mut variable.data_type,
                        &types.iter().filter_map(|name| name.strip_prefix("class:")).collect::<Vec<_>>());
                }
                if variable.ty == VarType::ChildWidget {
                    variable.is_list = false;
                    return;
                }
                toggle(ui, "Is List", &mut variable.is_list);
                if variable.ty == VarType::Boolean && !variable.is_list {
                    let mut value = variable.default == "true";
                    if toggle_response(ui, &mut value) { variable.default = value.to_string(); }
                    ui.label(RichText::new("Default Value").size(11.5).color(MUTED));
                } else { text(ui, if variable.is_list { "Default Value (JSON list)" } else { "Default Value" }, &mut variable.default); }
                if variable.is_list && !variable.default.is_empty() && serde_json::from_str::<Vec<serde_json::Value>>(&variable.default).is_err() {
                    ui.colored_label(YELLOW, "Enter a JSON list, for example [\"first\", \"second\"].");
                }
                if !valid_identifier(&variable.name) { ui.colored_label(YELLOW, "Enter a valid field name."); }
                if names.iter().filter(|name| **name == variable.name).count() > 1 { ui.colored_label(YELLOW, "This field name is already in use."); }
            });
        });
    }
    if let Some(index) = remove { variables.remove(index); }
    if ui.button("+ Add Field").clicked() {
        let index = (1..).find(|i| !names.contains(&format!("{base}{i}"))).unwrap();
        variables.push(Variable::new(&format!("{base}{index}"), VarType::String, ""));
    }
}

/// The advanced semantic properties the original lists, in order (orig/10-documentation/04-06):
/// a switch, a text field, or a short (half-width) field.
pub(crate) const SEMANTIC_PROPERTIES: &[(&str, u8)] = &[
    ("Is Container", 0), ("Is Image", 0), ("Is Button", 0), ("Is Heading", 0), ("Explicit Child Nodes", 0), ("Exclude Semantics", 0),
    ("Merge Semantics", 0), ("Is Live Region", 0), ("Hint Text", 1), ("Tooltip Text", 1), ("On Tap Hint", 1), ("On Long Press Hint", 1),
    ("Ordinal Sort Key", 2), ("Value", 1), ("Enabled", 0), ("On Tap Action", 0), ("Checked", 0), ("Selected", 0), ("Toggled", 0), ("Is Link", 0),
    ("Is Text Field", 0), ("Is Slider", 0), ("Increased Value", 1), ("Decreased Value", 1), ("Is Keyboard Key", 0), ("Read Only", 0),
    ("Obscured", 0), ("Multiline", 0), ("Focusable", 0), ("Focused", 0), ("Hidden", 0), ("Names Route", 0), ("Scopes Route", 0),
    ("In Mutually Exclusive Group", 0), ("Block User Actions", 0), ("Mixed", 0), ("Link URL", 1), ("Heading Level", 2), ("Max Value Length", 2),
    ("Current Value Length", 2), ("Identifier", 1), ("On Tap Hint ", 1), ("On Long Press Hint ", 1),
];
/// The semantic roles (orig/10-documentation/07-09).
const SEMANTIC_ROLES: &[&str] = &["None", "Main", "Navigation", "Region", "Complementary", "Content Info", "Form", "Dialog", "Alert Dialog", "Alert", "Status", "List", "Tab Panel", "Loading Spinner"];

/// A bold title for the docs tab's blocks, with its optional Lucide glyph.
fn docs_title(ui: &mut Ui, glyph: Option<char>, title: &str) -> egui::Rect {
    let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
    let x = if let Some(g) = glyph {
        ui.painter().text(row.left_center() + egui::vec2(7.0, 0.0), egui::Align2::CENTER_CENTER, g.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), crate::app::TEXT);
        row.left() + 22.0
    } else { row.left() };
    ui.painter().text(egui::pos2(x, row.center().y), egui::Align2::LEFT_CENTER, title, egui::FontId::new(13.5, crate::render::bold_family()), crate::app::TEXT);
    row
}

/// "Label ⓘ ⚙" over a field or beside a switch: the ⓘ shows `info`, the ⚙ binds a variable.
fn docs_label(ui: &mut Ui, row: egui::Rect, text: &str, info: Option<&str>, owner: u64, key: &'static str, ty: VarType, bindings: &mut crate::bindings::Bindings, choices: &[Choice]) {
    let t = ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(13.0), egui::Color32::from_rgb(0xC4, 0xC6, 0xCB));
    let mut x = t.right() + 6.0;
    if let Some(info) = info {
        let r = egui::Rect::from_center_size(egui::pos2(x + 7.0, row.center().y), egui::vec2(14.0, 14.0));
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "\u{e0f9}", egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        ui.interact(r, ui.id().with(("docs-info", text)), egui::Sense::hover()).on_hover_text(info);
        x += 20.0;
    }
    crate::bindings::variable_button_at(ui, egui::Rect::from_min_size(egui::pos2(x - 2.0, row.center().y - 11.0), egui::vec2(20.0, 22.0)), text, owner, key, ty, bindings, choices);
}

fn docs_field(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> egui::Response {
    ui.add_sized([width, 31.0], egui::TextEdit::singleline(value).hint_text(hint).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 0)))
}

/// A semantic property's key among the widget fields.
pub(crate) fn semantic_key(name: &str) -> String { format!("sem_{}", name.trim().to_lowercase().replace(' ', "_")) }

pub fn documentation_panel(app: &mut FlowApp, ui: &mut Ui) {
    // orig/10-documentation/01: "Documentation" with its comment box, a line, "Semantic Label" with
    // its field and the folded advanced properties, a line, "Focus Configuration", "Project Settings".
    let choices = scoped_choices(app);
    let line = |ui: &mut Ui| {
        ui.add_space(14.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().hline((r.left() - 12.0)..=(r.right() + 12.0), r.center().y, egui::Stroke::new(1.0, crate::app::BORDER));
        ui.add_space(14.0);
    };
    let help = |ui: &mut Ui, text: &str| { ui.add(egui::Label::new(RichText::new(text).color(MUTED).size(12.5)).wrap()); };
    ui.spacing_mut().item_spacing.y = 0.0;
    docs_title(ui, Some('\u{e0cc}'), "Documentation");
    help(ui, "This will appear as a comment in your code.");
    ui.add_space(8.0);
    let page_selected = app.selected.is_none() && matches!(app.editing, Editing::Page(_));
    let description = |ui: &mut Ui, text: &mut String| {
        ui.add_sized([ui.available_width(), 90.0], egui::TextEdit::multiline(text).hint_text("Add a description here...").desired_rows(4).margin(egui::Margin::symmetric(10, 9)));
    };
    if page_selected {
        let page = app.page_mut().unwrap();
        description(ui, &mut page.description);
    } else if let Some(node) = target_mut(app) {
        description(ui, &mut node.inspector.documentation);
    }
    line(ui);
    let theme = app.project.theme.clone();
    if let Some(node) = target_mut(app) {
        let owner = node.id;
        docs_title(ui, Some('\u{e060}'), "Semantic Label");
        ui.add_space(2.0);
        help(ui, "Add a semantic description for this widget for accessibility and SEO purposes.");
        ui.add_space(8.0);
        let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::hover());
        docs_label(ui, row, "Semantic Label", Some("Add your semantic label here..."), owner, "semantic_label", VarType::String, &mut node.props.bindings, &choices);
        // A set label can be cleared with the trash at the right (orig/10-documentation/02).
        if !node.inspector.semantic_label.is_empty() {
            let r = egui::Rect::from_center_size(egui::pos2(row.right() - 10.0, row.center().y), egui::vec2(20.0, 20.0));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, crate::app::LUCIDE_TRASH.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
            if ui.interact(r, ui.id().with("semantic-clear"), egui::Sense::click()).clicked() { node.inspector.semantic_label.clear(); }
        }
        ui.add_space(8.0);
        docs_field(ui, &mut node.inspector.semantic_label, "Unset", ui.available_width());
        ui.add_space(14.0);
        // "Advanced Semantic Properties", folded at first (orig/10-documentation/01, 04).
        let fold_id = egui::Id::new(("semantics_open", owner));
        let mut open = ui.data(|d| d.get_temp::<bool>(fold_id)).unwrap_or(false);
        let head = docs_title(ui, None, "Advanced Semantic Properties");
        ui.painter().text(egui::pos2(head.right() - 8.0, head.center().y), egui::Align2::CENTER_CENTER, if open { crate::app::LUCIDE_CHEVRON_DOWN } else { crate::app::LUCIDE_CHEVRON_RIGHT }.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if ui.interact(head, ui.id().with("semantics-fold"), egui::Sense::click()).clicked() { open = !open; }
        ui.data_mut(|d| d.insert_temp(fold_id, open));
        if open {
            ui.add_space(6.0);
            let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::hover());
            ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, "Role", egui::FontId::proportional(13.0), egui::Color32::from_rgb(0xC4, 0xC6, 0xCB));
            ui.add_space(6.0);
            let role = node.inspector.widget_fields.entry("sem_role".into()).or_insert_with(|| Input::literal(VarType::String, "None"));
            let shown = role.value.clone();
            let (field, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 31.0), egui::Sense::click());
            ui.painter().rect_stroke(field, 6, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
            ui.painter().text(field.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, &shown, egui::FontId::proportional(13.0), crate::app::TEXT);
            ui.painter().text(egui::pos2(field.right() - 15.0, field.center().y), egui::Align2::CENTER_CENTER, crate::app::LUCIDE_CHEVRON_DOWN.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
            egui::Popup::menu(&hit).width(field.width()).show(|ui| {
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for r in SEMANTIC_ROLES { if ui.selectable_label(shown == *r, *r).clicked() { role.value = r.to_string(); ui.close(); } }
                });
            });
            ui.add_space(6.0);
            for (name, kind) in SEMANTIC_PROPERTIES {
                let key: &'static str = Box::leak(semantic_key(name).into_boxed_str());
                if *kind == 0 {
                    let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
                    docs_label(ui, row, name.trim(), None, owner, key, VarType::Boolean, &mut node.props.bindings, &choices);
                    let mut on = if *name == "Exclude Semantics" { node.inspector.exclude_semantics }
                        else { node.inspector.widget_fields.get(key).is_some_and(|i| i.value == "true") };
                    let before = on;
                    let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
                    crate::right::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut on);
                    if on != before {
                        if *name == "Exclude Semantics" { node.inspector.exclude_semantics = on; }
                        else { node.inspector.widget_fields.insert(key.into(), Input::literal(VarType::Boolean, &on.to_string())); }
                    }
                } else {
                    ui.add_space(4.0);
                    let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
                    docs_label(ui, row, name.trim(), None, owner, key, if *kind == 2 { VarType::Integer } else { VarType::String }, &mut node.props.bindings, &choices);
                    ui.add_space(6.0);
                    let mut value = node.inspector.widget_fields.get(key).map(|i| i.value.clone()).unwrap_or_default();
                    let width = if *kind == 2 { 159.0_f32.min(ui.available_width()) } else { ui.available_width() };
                    if docs_field(ui, &mut value, "", width).changed() { node.inspector.widget_fields.insert(key.into(), Input::literal(if *kind == 2 { VarType::Integer } else { VarType::String }, &value)); }
                    ui.add_space(6.0);
                }
            }
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
            ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, "Action Callbacks", egui::FontId::proportional(13.0), egui::Color32::from_rgb(0xC4, 0xC6, 0xCB));
            ui.add_space(6.0);
            let configured = node.flows.iter().map(|f| f.actions.len()).sum::<usize>();
            egui::Frame::new().stroke(egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Open Action Flow Editor").font(egui::FontId::new(13.0, crate::render::bold_family())).color(crate::app::TEXT));
                ui.label(RichText::new(format!("{configured} action{} configured", if configured == 1 { "" } else { "s" })).size(12.0).color(MUTED));
            });
        }
        line(ui);
        // AnnotationsPanelWidget.build (0x2781498): "Focus Configuration"; the focus border rows only
        // where a border can show (0x13f6d94), as for the original's Container with an action.
        {
            let id = node.id;
            let focusable = allow_focus_border(node);
            docs_title(ui, None, "Focus Configuration");
            ui.add_space(4.0);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
                ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, "Wrap in Focus Traversal Group", egui::FontId::proportional(13.0), egui::Color32::from_rgb(0xC4, 0xC6, 0xCB));
                let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
                crate::right::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut node.inspector.focus_traversal_group);
                let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
                docs_label(ui, row, "Focus Traversal Order", Some("The order in which widgets are focused when the user navigates using the keyboard. This is used to determine the order of focus traversal for accessibility.\n\nWidgets with lower order values receive focus earlier, and focus moves in ascending order."), id, "focus_order", VarType::Double, &mut node.props.bindings, &choices);
                ui.add_space(6.0);
                let mut order = node.inspector.focus_order.map(|o| crate::shaders::dart_double(o as f64)).unwrap_or_default();
                if docs_field(ui, &mut order, "", ui.available_width()).changed() { node.inspector.focus_order = order.trim().parse::<f32>().ok(); }
                ui.add_space(6.0);
                if focusable {
                let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
                docs_label(ui, row, "Exclude Focus", None, id, "exclude_focus", VarType::Boolean, &mut node.props.bindings, &choices);
                let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
                crate::right::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut node.inspector.exclude_focus)
                    .on_hover_text("When this condition is true, the widget will be excluded from keyboard focus traversal and the focus border will not appear. Use this when your widget is conditionally disabled.");
                // A password field's border is its eye icon's (0x480c24).
                let password = password_icon_focusable(node);
                let is_radio = node.kind == Kind::RadioButton;
                let focus = node.inspector.focus_border.get_or_insert_with(FocusBorder::default);
                let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
                let t = ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, if password { "Show Border on Focus (Password Visibility Icon)" } else { "Show Border on Focus" }, egui::FontId::proportional(13.0), egui::Color32::from_rgb(0xC4, 0xC6, 0xCB));
                ui.interact(t, ui.id().with("focus-border-tip"), egui::Sense::hover()).on_hover_text(if password {
                    "If true, the password visibility icon will show a border when it is focused. This is useful for accessibility to indicate which widget is focused."
                } else {
                    "If true, the widget will show a border when it is focused. This is useful for accessibility to indicate which widget is focused."
                });
                let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
                crate::right::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut focus.show);
                if focus.show && is_radio {
                    ui.horizontal(|ui| {
                        ui.label("Add border to text");
                        crate::right::toggle(ui, &mut focus.border_text).on_hover_text("If true, the focus border will wrap both the radio button and its text label.");
                    });
                }
                if focus.show {
                    ui.horizontal(|ui| {
                        ui.label("Border Width");
                        let mut set = focus.width.is_some();
                        if ui.checkbox(&mut set, "").changed() { focus.width = set.then_some(1.0); }
                        if let Some(w) = focus.width.as_mut() { ui.add(egui::DragValue::new(w).range(0.0..=20.0)); }
                    }).response.on_hover_text("The thickness of the focus border, important for ensuring the focus indicator is clearly visible for keyboard navigation.");
                    ui.horizontal(|ui| {
                        ui.label("Border Color");
                        crate::right::color_field(ui, ("focus-border-color", id), &mut focus.color, &theme, true);
                    }).response.on_hover_text("The color of the focus border, which should provide sufficient contrast to indicate keyboard focus state clearly.");
                    ui.horizontal(|ui| { ui.label("Border Radius"); ui.add(egui::DragValue::new(&mut focus.radius).range(0.0..=200.0)); });
                    ui.horizontal(|ui| {
                        ui.label("Border Style");
                        let before = focus.style;
                        egui::ComboBox::from_id_salt(("focus-border-style", id)).selected_text(focus.style.label()).show_ui(ui, |ui| {
                            for style in FocusBorderStyle::ALL { ui.selectable_value(&mut focus.style, style, style.label()); }
                        }).response.on_hover_text("The style of the focus border line: solid (default), dotted, dashed, or dash-dotted.");
                        // 0x2783118: a styled style gets a dash length and gap.
                        if focus.style != before && focus.style.styled() {
                            focus.dash_length.get_or_insert(FOCUS_DASH_LENGTH);
                            focus.dash_gap.get_or_insert(FOCUS_DASH_GAP);
                        }
                    });
                    if focus.style.styled() {
                        if focus.style != FocusBorderStyle::Dotted {
                            if let Some(v) = focus.dash_length.as_mut() {
                                ui.horizontal(|ui| { ui.label("Dash Length"); ui.add(egui::DragValue::new(v).range(0.0..=100.0)); })
                                    .response.on_hover_text("The length of each dash when the focus border style is dashed or dash-dotted.");
                            }
                        }
                        if let Some(v) = focus.dash_gap.as_mut() {
                            let label = if focus.style == FocusBorderStyle::Dotted { "Dot Spacing" } else { "Dash Gap" };
                            ui.horizontal(|ui| { ui.label(label); ui.add(egui::DragValue::new(v).range(0.0..=100.0)); })
                                .response.on_hover_text("The gap between dashes/dots when the focus border style is not solid.");
                        }
                    }
                    ui.horizontal(|ui| { ui.label("Padding"); ui.add(egui::DragValue::new(&mut focus.padding).range(0.0..=200.0)); });
                }
                }
            });
        }
    }
    // "Project Settings" (0x2782b98): an app-wide switch, shown with a widget's annotations, under a
    // line (orig/10-documentation/01).
    if app.selected.is_some() {
        let mut on = app.project.settings.get(SEMANTIC_WARNINGS).map(|v| v == "true").unwrap_or(false);
        ui.add_space(14.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().hline((r.left() - 12.0)..=(r.right() + 12.0), r.center().y, egui::Stroke::new(1.0, crate::app::BORDER));
        ui.add_space(14.0);
        docs_title(ui, None, "Project Settings");
        ui.add_space(4.0);
        let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
        ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, "Add Warnings for Semantic Widgets", egui::FontId::proportional(13.0), egui::Color32::from_rgb(0xC4, 0xC6, 0xCB));
        let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
        if crate::right::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut on).on_hover_text("If true, this will add a project warning whenever any widget that has an onTap or onLongPress action does not have a description (for accessibility). This prevents you from forgetting to add descriptions for any widgets that have actions.").changed() {
            app.project.settings.insert(SEMANTIC_WARNINGS.into(), on.to_string());
        }
    }
}

/// Project setting behind "Add Warnings for Semantic Widgets".
pub const SEMANTIC_WARNINGS: &str = "a11y.semantic_warnings";

/// _missingSemanticLabelWarning (0x13fa3c8) when _nodeMissingSemanticLabel (0x13fa4ac) holds.
pub fn missing_semantic_label_warning(project: &crate::model::Project, n: &Node) -> Option<String> {
    let on = project.settings.get(SEMANTIC_WARNINGS).is_some_and(|v| v == "true");
    let acts = n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnTap | Trigger::OnLongPress) && !f.actions.is_empty());
    (on && acts && !matches!(n.kind, Kind::Button | Kind::IconButton) && n.inspector.semantic_label.trim().is_empty())
        .then(|| format!("{} has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget.", n.display_name()))
}

pub fn additional_supported(kind: Kind) -> bool {
    // The original shows the section on these too (right/strips: AspectRatio, Badge, Barcode, Blur,
    // Carousel, Checkbox, ConditionalBuilder, Draggable, Expandable, Flex, FlippableCard,
    // IconButton, LottieAnimation, Markdown, MouseRegion, ProgressBar, RatingBar, RichText,
    // RiveAnimation, Signature, Slider, StaggeredView, StickyHeader, Switch, TextField,
    // ToggleIcon, Transform).
    matches!(kind, Kind::Text | Kind::Container | Kind::Card | Kind::Image | Kind::CircleImage | Kind::Icon |
        Kind::Row | Kind::Column | Kind::Stack | Kind::ListView | Kind::GridView | Kind::Wrap | Kind::Divider | Kind::VerticalDivider | Kind::Spacer
        | Kind::AspectRatio | Kind::Badge | Kind::Barcode | Kind::Blur | Kind::Carousel | Kind::Checkbox | Kind::ConditionalBuilder
        | Kind::Draggable | Kind::Expandable | Kind::Flex | Kind::FlippableCard | Kind::IconButton | Kind::LottieAnimation | Kind::Markdown
        | Kind::MouseRegion | Kind::ProgressBar | Kind::RatingBar | Kind::RichText | Kind::RiveAnimation | Kind::Signature | Kind::Slider
        | Kind::StaggeredView | Kind::StickyHeader | Kind::Switch | Kind::TextField | Kind::ToggleIcon | Kind::Transform | Kind::SlidableListTile | Kind::ListTile | Kind::PageView | Kind::PinCode | Kind::TabBar | Kind::CheckboxListTile | Kind::SwitchListTile | Kind::Tooltip)
}
pub fn additional_errors(kind: Kind, code: &str) -> Vec<String> {
    let mut errors = vec![]; let mut names = vec![];
    for (i, line) in code.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        let Some((name, _)) = line.trim().split_once(':') else { errors.push(format!("Line {}: use a named argument followed by a comma.", i + 1)); continue };
        let name = name.trim();
        let controlled = ["key", "child", "children", "width", "height", "padding", "color", "decoration", "alignment", "style", "maxLines", "textAlign", "mainAxisAlignment", "crossAxisAlignment", "mainAxisSize", "fit", "crossAxisCount", "childAspectRatio", "elevation", "shape", "size"];
        if !valid_identifier(name) || !line.trim_end().ends_with(',') { errors.push(format!("Line {}: use one named argument per line, ending with a comma.", i + 1)); }
        if controlled.contains(&name) || advanced_fields(kind).iter().any(|field|field.0==name) { errors.push(format!("{name} is managed by the properties panel.")); }
        if names.contains(&name) { errors.push(format!("{name} is set more than once.")); } names.push(name);
    }
    if !additional_supported(kind) && !code.trim().is_empty() { errors.push("This widget does not support additional Flutter properties.".into()); }
    errors
}

pub(crate) type AdvancedField = (&'static str, &'static str, VarType, &'static str, &'static [&'static str], &'static str);
pub fn advanced_fields(kind:Kind)->Vec<AdvancedField> {
    use VarType::*;
    match kind {
        // The registry's TextField lists its own (crate::widgets::text_field).
        Kind::TextField => crate::widgets::text_field::ADVANCED.to_vec(),
        // The registry's ListView lists them, GridView shares them (crate::widgets::list_view).
        Kind::ListView|Kind::GridView => crate::widgets::list_view::ADVANCED.to_vec(),
        Kind::Flex => vec![("mainAxisSize","Main Axis Size",String,"max", &["min","max"],"MainAxisSize")],
        Kind::Row|Kind::Column => vec![("mainAxisSize","Main Axis Size",String,"max", &["min","max"],"MainAxisSize"),
            ("textDirection","Text Direction",String,"ltr", &["ltr","rtl"],"TextDirection"),
            ("verticalDirection","Vertical Direction",String,"down", &["down","up"],"VerticalDirection")],
        Kind::Stack => vec![("fit","Stack Fit",String,"loose", &["loose","expand","passthrough"],"StackFit"),
            ("clipBehavior","Clip Behavior",String,"hardEdge", &["none","hardEdge","antiAlias","antiAliasWithSaveLayer"],"Clip")],
        Kind::Text => vec![("overflow","Text Overflow",String,"clip", &["clip","ellipsis","fade","visible"],"TextOverflow")],
        Kind::Image|Kind::CircleImage => vec![("filterQuality","Filter Quality",String,"medium", &["none","low","medium","high"],"FilterQuality"),
            ("gaplessPlayback","Gapless Playback",Boolean,"false", &[],"")],
        _=>vec![],
    }
}
pub fn advanced_ui(ui:&mut Ui,q:&str,node:&mut Node,choices:&[Choice]) {
    let fields=advanced_fields(node.kind);if fields.is_empty(){return;}
    crate::right::section(ui,q,"Additional Properties","keyboard input scroll axis overflow",|ui| {
        for (key,label,ty,default,options,_) in fields {
            if node.kind==Kind::TextField && crate::widgets::text_field::drawn_by_panel(key) { continue; }
            // Password Field follows Enabled (right/strips/textfield).
            if node.kind==Kind::TextField && key=="showClearIcon" { crate::widgets::text_field::password_rows(ui,&mut node.props); }
            // Auto Fill Hint is off until Autocomplete is on.
            if key=="autofillHints" && !node.inspector.widget_fields.get("autocomplete").is_some_and(|i| i.value=="true") { ui.add_enabled_ui(false, |ui| select(ui,label,&mut String::new(),options)); continue; }
            if ty==crate::model::VarType::Boolean && options.is_empty() {
                let mut on = node.inspector.widget_fields.get(key).map(|i| i.value=="true").unwrap_or(default=="true");
                let before = on;
                toggle(ui,label,&mut on);
                if on!=before { node.inspector.widget_fields.insert(key.into(),Input::literal(crate::model::VarType::Boolean,if on {"true"} else {"false"})); }
                continue;
            }
            ui.push_id(key,|ui| {
                let mut input=node.inspector.widget_fields.get(key).cloned().unwrap_or_else(||Input::literal(ty,default));
                let before=input.clone();
                if !options.is_empty(){select(ui,label,&mut input.value,options);}else{input_ui(ui,label,&mut input,choices);}
                if input!=before{node.inspector.widget_fields.insert(key.into(),input);}
            });
        }
    });
}
pub fn apply_advanced(code:&str,node:&Node,project:&Project)->String {
    let mut code=code.to_string();let mut arguments=vec![];
    for (key,_,_,_,options,prefix) in advanced_fields(node.kind) {
        let Some(input)=node.inspector.widget_fields.get(key) else{continue};
        // TextField's (crate::widgets::text_field).
        if prefix=="special" {
            if let Some(argument)=crate::widgets::text_field::special_argument(key,&input.value,&mut code) { arguments.push(argument); }
            continue;
        }
        if prefix=="list" { if !input.value.is_empty() { arguments.push(format!("{key}: [{}],", input.value)); } continue; }
        if !options.is_empty() && input.value.is_empty() { continue; }
        if key=="maxLength"&&input.variable.is_none()&&input.value=="0"{continue;}
        // ScrollablePositionedList has no `primary` argument (crate::widgets::list_view).
        if crate::widgets::list_view::advanced_left_out(key,&code){continue;}
        // Row, Column and Flex write Main Axis Size themselves (crate::widgets::flex): adding it here wrote it twice.
        if key=="mainAxisSize"&&matches!(node.kind,Kind::Row|Kind::Column|Kind::Flex){continue;}
        // A GridView writes Axis, Shrink Wrap, Primary and Scroll Physics itself when set (crate::widgets::grid_view).
        if node.kind==Kind::GridView&&crate::widgets::grid_view::writes_field(project,node,key){continue;}
        let value=if !options.is_empty(){
            if !options.iter().any(|o| o.split('|').next()==Some(input.value.as_str())){continue;}
            if prefix=="constructor"{if input.value=="Default"{continue;}format!("const {}()",input.value)}else{format!("{prefix}.{}",input.value)}
        }else{input_dart(input,project)};
        // A ListView writes `primary: false,` and `scrollDirection: Axis.vertical,` itself (crate::widgets::list_view).
        let default=match key {"mainAxisSize"=>Some("MainAxisSize.max"),"shrinkWrap"=>Some("true"),_ if node.kind==Kind::ListView=>crate::widgets::list_view::written_default(key),_=>None};
        if let Some(default)=default{let old=format!("{key}: {default},");if code.contains(&old){code=code.replacen(&old,&format!("{key}: {value},"),1);continue;}}
        arguments.push(format!("{key}: {value},"));
    }
    if node.kind==Kind::TextField{crate::widgets::text_field::join_formatters(&mut arguments);}
    if arguments.is_empty(){code}
    // TextField uses TextFormField (crate::widgets::text_field::insert_advanced).
    else if node.kind==Kind::TextField{crate::widgets::text_field::insert_advanced(&code,node.id,&arguments.join("\n"))}
    else{insert_additional(&code,node.kind,&arguments.join("\n"))}
}

pub fn additional_ui(ui: &mut Ui, q: &str, node: &mut Node) {
    if !additional_supported(node.kind) && node.inspector.additional_properties.is_empty() { return; }
    crate::right::section(ui, q, "Additional Flutter Properties", "flutter", |ui| {
        use egui::{vec2, Color32, FontId, Stroke};
        const PITCH: f32 = 17.5;
        const GUTTER: f32 = 36.0;
        let mono = FontId::monospace(12.0);
        let grey = Color32::from_rgb(0x8A, 0x8B, 0x8C);
        let lines = node.inspector.additional_properties.split('\n').count().max(1);
        egui::Frame::new().fill(Color32::from_rgb(0x14, 0x18, 0x1A)).stroke(Stroke::new(1.0, Color32::from_rgb(0x26, 0x2B, 0x32)))
            .corner_radius(8).inner_margin(egui::Margin { left: 0, right: 0, top: 5, bottom: 5 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let line = |ui: &mut Ui, text: &str, colour: Color32, indent: f32| {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), PITCH), egui::Sense::hover());
                ui.painter().text(r.left_center() + vec2(GUTTER + indent, 0.0), egui::Align2::LEFT_CENTER, text, mono.clone(), colour);
                r
            };
            line(ui, &format!("{}(", node.kind.dart_name()), Color32::from_rgb(0x2E, 0x81, 0x72), 0.0);
            let dots = line(ui, "...", grey, 14.0);
            let band = ui.painter().add(egui::Shape::Noop);
            let numbers = ui.painter().add(egui::Shape::Noop);
            let edit = ui.horizontal(|ui| {
                ui.add_space(GUTTER + 12.0);
                ui.add(egui::TextEdit::multiline(&mut node.inspector.additional_properties).frame(false).font(mono.clone())
                    .margin(egui::Margin::ZERO).desired_rows(lines).desired_width(f32::INFINITY))
            }).inner;
            let rows = egui::Rect::from_min_max(egui::pos2(dots.left() + GUTTER - 2.0, edit.rect.top()), egui::pos2(dots.right(), edit.rect.top() + PITCH * lines as f32));
            ui.painter().set(band, egui::Shape::rect_filled(rows, 0, Color32::from_rgb(0x1F, 0x22, 0x24)));
            let mut digits = vec![];
            for i in 0..lines {
                let y = rows.top() + PITCH * (i as f32 + 0.5);
                digits.push(ui.ctx().fonts_mut(|f| egui::Shape::text(f, egui::pos2(dots.left() + GUTTER - 10.0, y), egui::Align2::RIGHT_CENTER, (i + 1).to_string(), mono.clone(), Color32::from_rgb(0xC6, 0xC6, 0xC6))));
            }
            ui.painter().set(numbers, egui::Shape::Vec(digits));
            ui.painter().line_segment([egui::pos2(dots.left() + GUTTER + 2.0, dots.top() + 2.0), egui::pos2(dots.left() + GUTTER + 2.0, rows.bottom())], Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3E, 0x44)));
            line(ui, ")", grey, 0.0);
        });
        for error in additional_errors(node.kind, &node.inspector.additional_properties) { ui.colored_label(RED, error); }
        ui.add_space(4.0);
        ui.label(RichText::new("... stands for the properties set in FullApp. Add extra properties on the highlighted lines.").color(MUTED).size(11.5));
    });
}

pub fn insert_additional(code: &str, kind: Kind, arguments: &str) -> String {
    let constructor = match kind {
        Kind::Image | Kind::CircleImage => "Image.", Kind::VerticalDivider => "VerticalDivider(",
        Kind::ListView => crate::widgets::list_view::constructor(code),
        // An Expandable's code is a Container around its ExpandablePanel.
        Kind::Expandable => "ExpandablePanel(",
        _ => kind.dart_name(),
    };
    // A Text's constructor is Text, AutoSizeText or GradientText, maybe inside a SelectionArea or an
    // AnimatedDefaultTextStyle: the first one standing as a word (not the "Text" of "TextStyle").
    let found = if kind == Kind::Text {
        code.match_indices("Text(").map(|(i, _)| i)
            .find(|&i| { let before = &code[..i]; before.is_empty() || before.ends_with("AutoSize") || before.ends_with("Gradient") || !before.ends_with(|c: char| c.is_alphanumeric() || c == '_') })
            .map(|i| i + "Text".len())
    } else if kind == Kind::StaggeredView {
        // A StaggeredView's MasonryGridView comes after its children (`final children = …; return
        // MasonryGridView.count(…)`): the last one is its own.
        code.rfind("MasonryGridView.count(").map(|start| start + "MasonryGridView.count".len())
    } else {
        code.find(constructor).and_then(|start| code[start..].find('(').map(|i|start+i))
    };
    let Some(start) = found else { return code.into() };
    // Before its child (`child:` / `children:` written last, as Dart wants them: sort_child_properties_last).
    match child_argument(code, start) {
        Some(at) => {
            // At the child's indentation when it starts its line.
            let line = code[..at].rfind('\n').map_or(0, |i| i + 1);
            let indent = &code[line..at];
            let mut result = code.to_string();
            if indent.chars().all(char::is_whitespace) {
                result.insert_str(line, &arguments.lines().map(|l| format!("{indent}{}\n", l.trim_start())).collect::<String>());
            } else { result.insert_str(at, &format!("{arguments}\n")); }
            result
        }
        None => insert_at_close(code, start, arguments),
    }
}

/// Where the last argument of the call whose parenthesis is at `open` starts in `code`, when it is its `child:` or
/// `children:` (strings skipped, nested brackets counted).
fn child_argument(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0; let mut quote = None; let mut escaped = false;
    let mut last = None; let mut start = None;
    for (i, c) in code[open..].char_indices() {
        let at = open + i;
        if escaped { escaped = false; continue; }
        if let Some(q) = quote { if c == '\\' { escaped = true; } else if c == q { quote = None; } continue; }
        if depth == 1 && start.is_none() && !c.is_whitespace() && c != ')' { start = Some(at); }
        match c {
            '\'' | '"' => quote = Some(c),
            '(' | '[' | '{' => { depth += 1; if depth == 1 { start = None; } }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    if start.is_some() { last = start; }
                    let first = last?;
                    return (code[first..].starts_with("child:") || code[first..].starts_with("children:")).then_some(first);
                }
            }
            ',' if depth == 1 => { if start.is_some() { last = start; } start = None; }
            _ => {}
        }
    }
    None
}

/// The index of the parenthesis closing the one at `open` in `code` (strings skipped).
pub fn closing_paren(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0; let mut quote = None; let mut escaped = false;
    for (i, c) in code[open..].char_indices() {
        if escaped { escaped = false; continue; }
        if let Some(q) = quote { if c == '\\' { escaped = true; } else if c == q { quote = None; } continue; }
        if c == '\'' || c == '"' { quote = Some(c); continue; }
        if c == '(' { depth += 1; } else if c == ')' {
            depth -= 1;
            if depth == 0 { return Some(open + i); }
        }
    }
    None
}

/// `arguments` on their own lines before the parenthesis closing the one at `open`.
pub fn insert_at_close(code: &str, open: usize, arguments: &str) -> String {
    let Some(at) = closing_paren(code, open) else { return code.into() };
    let mut result = code.to_string();
    let comma = if code[..at].trim_end().ends_with([',','(']) { "" } else { "," };
    result.insert_str(at,&format!("{comma}\n{arguments}\n"));
    result
}

pub fn dynamic_item_dart(binding: &Binding) -> String {
    let (name, path) = binding.name.split_once('.').unwrap_or((&binding.name, ""));
    let mut value = crate::codegen::camel(name);
    for field in path.split('.').filter(|field| !field.is_empty()) {
        value = format!("{value}[{}]", crate::codegen::state_literal(VarType::String, field));
    }
    value
}

pub fn input_dart(input: &Input, project: &Project) -> String {
    input.variable.as_ref().map(|binding| crate::variable_sources::dart(binding, project))
        .unwrap_or_else(|| if serde_json::from_str::<Vec<serde_json::Value>>(&input.value).is_ok() {
            crate::codegen::list_literal(input.ty,&input.value)
        } else { crate::codegen::state_literal(input.ty, &input.value) })
}

pub fn json_text(value: &serde_json::Value) -> String {
    value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string())
}

pub fn list_values(dynamic: &DynamicChildren, project: &Project, runtime: &crate::render::Runtime) -> Option<Vec<serde_json::Value>> {
    let binding = dynamic.value.as_ref()?;
    let value = crate::variable_sources::evaluate(binding, Some(project), runtime, egui::Vec2::ZERO, false).or_else(|| {
        let vars: Vec<&Variable> = match binding.source {
            Source::PageState | Source::PageParameter => project.pages.iter().filter(|p| binding.page.is_none_or(|id| p.id == id))
                .flat_map(|p| if binding.source == Source::PageState { &p.state } else { &p.params }).collect(),
            Source::ComponentState | Source::ComponentParameter => project.components.iter().filter(|c| binding.page.is_none_or(|id| c.id == id))
                .flat_map(|c| if binding.source == Source::ComponentState { &c.root.inspector.component_state } else { &c.root.inspector.component_parameters }).collect(),
            _ => vec![],
        };
        vars.iter().find(|v| v.name == binding.name).map(|v| v.default.clone())
            // A backend query with no answer yet (no data in the runtime): no child, as the app builds the list before
            // the call answers or when it fails (VocoStar's clones drew their template).
            .or_else(|| (binding.source == Source::BackendQuery).then(String::new))
    })?;
    // An empty list (a list variable with no default: VocoStar's appQuestions) generates no child, as in the app; it
    // drew the template once.
    if value.trim().is_empty() { return Some(vec![]); }
    let mut json: serde_json::Value = serde_json::from_str(&value).ok()?;
    if binding.source == Source::BackendQuery {
        let path = binding.args.get("path").map(|arg| arg.value.as_str()).unwrap_or("$");
        for key in path.trim_start_matches('$').trim_start_matches('.').split('.').filter(|s| !s.is_empty()) {
            json = json.get(key)?.clone();
        }
    }
    let mut values = json.as_array()?.clone();
    if dynamic.max_items > 0 { values.truncate(dynamic.max_items as usize); }
    Some(values)
}

/// Expand a saved template for the native canvas, retaining its selectable ids.
/// Backend data is used only when present; no example records are invented.
pub fn expand_dynamic(node: &Node, project: &Project, runtime: &crate::render::Runtime) -> Option<Node> {
    let dynamic = node.inspector.dynamic.as_ref()?;
    if !dynamic_supported(node.kind) || dynamic_name_error(&dynamic.variable).is_some() { return None; }
    // A paginated data table keeps its headers and cells: it draws one row per item itself.
    if node.kind == Kind::PaginatedDataTable { return None; }
    let values = list_values(dynamic, project, runtime)?;
    let template = node.children.first()?;
    let mut expanded = node.clone();
    expanded.inspector.dynamic = None;
    expanded.children = values.iter().take(1000).enumerate().map(|(index, value)| bind_item(template, node.id, &dynamic.variable, index, value)).collect();
    Some(expanded)
}

/// A generated child (or table cell) with the list item's values in place of its
/// Generated Dynamic Children bindings.
pub fn bind_item(template: &Node, owner: u64, variable: &str, index: usize, value: &serde_json::Value) -> Node {
    let item = |binding: &mut Binding| {
        if binding.source != Source::DynamicItem || binding.page != Some(owner) { return; }
        let v = if binding.name == format!("{variable}Index") { serde_json::json!(index) }
        else {
            let mut v = value;
            for key in binding.name.split('.').skip(1) { v = v.get(key).unwrap_or(&serde_json::Value::Null); }
            v.clone()
        };
        let ty = binding.ty.unwrap_or(match v { serde_json::Value::Number(_) => VarType::Double, serde_json::Value::Bool(_) => VarType::Boolean, _ => VarType::String });
        *binding = Binding::new(Source::Sample, "Generated item");
        binding.args.insert("value".into(), Input::literal(ty, json_text(&v)));
    };
    let mut child = template.clone();
    child.walk_mut(&mut |n| {
        n.props.bindings.values_mut().for_each(item);
        // The item passed to a component (VocoStar UserLibrary's media cards) and read by a list inside it (onboard02's
        // answers of each question): each copy gets its own item.
        n.inspector.component_arguments.values_mut().filter_map(|input| input.variable.as_deref_mut()).for_each(item);
        if let Some(list) = n.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) {
            list.args.values_mut().filter_map(|input| input.variable.as_deref_mut()).for_each(item);
        }
    });
    child
}

/// The builder repeats a generated table's first header and cell once per column, each with that
/// column's "Dynamic Column Index" (FFPaginatedDataTableClass builder 0xb6b608).
pub fn bind_column(template: &Node, table: u64, index: usize) -> Node {
    let state = format!("{table}:_DynamicColumnIndex_");
    let mut child = template.clone();
    child.walk_mut(&mut |n| {
        for binding in n.props.bindings.values_mut().filter(|b| b.source == Source::WidgetState && b.name == state) {
            let ty = binding.ty.unwrap_or(VarType::Integer);
            *binding = Binding::new(Source::Sample, "Generated item");
            binding.args.insert("value".into(), Input::literal(ty, index.to_string()));
        }
    });
    child
}

pub fn animation_fields(effect: Effect) -> Vec<(&'static str, &'static str, f64, f64, f64)> {
    // getAnimationEffectDefaults (0x1610460), isInSelector=false. The selector
    // demo has different values; it is not the saved effect's default.
    match effect {
        Effect::Fade => vec![("begin", "Initial Opacity", 0.0, 0.0, 1.0), ("end", "Final Opacity", 1.0, 0.0, 1.0)],
        Effect::Slide => vec![("beginX", "Initial Position X", 0.0, -2000.0, 2000.0), ("beginY", "Initial Position Y", 0.0, -2000.0, 2000.0),
            ("endX", "Final Position X", 0.0, -2000.0, 2000.0), ("endY", "Final Position Y", 0.0, -2000.0, 2000.0)],
        Effect::Scale => vec![("beginX", "Initial Scale X", 1.0, 0.0, 10.0), ("beginY", "Initial Scale Y", 1.0, 0.0, 10.0),
            ("endX", "Final Scale X", 1.0, 0.0, 10.0), ("endY", "Final Scale Y", 1.0, 0.0, 10.0)],
        Effect::Rotate => vec![("begin", "Initial Turns", 0.0, -10.0, 10.0), ("end", "Final Turns", 1.0, -10.0, 10.0)],
        Effect::Shake => vec![("hz", "Frequency (Hz)", 10.0, 0.1, 30.0), ("offsetX", "Horizontal Offset (dx)", 0.0, -100.0, 100.0),
            ("offsetY", "Vertical Offset (dy)", 0.0, -100.0, 100.0), ("rotation", "Rotation Angle (degrees)", 5.0, -180.0, 180.0)],
        Effect::Blur => vec![("beginX", "Initial Radius X", 0.0, 0.0, 100.0), ("beginY", "Initial Radius Y", 0.0, 0.0, 100.0),
            ("endX", "Final Radius X", 4.0, 0.0, 100.0), ("endY", "Final Radius Y", 4.0, 0.0, 100.0)],
        Effect::Saturate => vec![("begin", "Initial Strength (%)", 0.0, 0.0, 400.0), ("end", "Final Strength (%)", 100.0, 0.0, 400.0)],
        Effect::Tilt => vec![("beginX", "Initial Tilt X (degrees)", 0.0, -360.0, 360.0), ("beginY", "Initial Tilt Y (degrees)", 0.0, -360.0, 360.0),
            ("endX", "Final Tilt X (degrees)", 0.0, -360.0, 360.0), ("endY", "Final Tilt Y (degrees)", 20.0, -360.0, 360.0)],
        Effect::Flip => vec![("begin", "Initial Flip", 1.0, -10.0, 10.0), ("end", "Final Flips", 2.0, -10.0, 10.0)],
        Effect::Shimmer => vec![("angle", "Angle", 30.0, -360.0, 360.0)],
        Effect::Tint => vec![("begin", "Initial Strength (%)", 0.0, 0.0, 100.0), ("end", "Final Strength (%)", 100.0, 0.0, 100.0)],
    }
}

pub fn animation_fields_for(animation: &Animation) -> Vec<(&'static str, &'static str, f64, f64, f64)> {
    if !animation.settings.original_units {
        if animation.effect == Effect::Tint {
            return vec![("begin", "Initial Strength", 0.0, 0.0, 1.0), ("end", "Final Strength", 1.0, 0.0, 1.0)];
        }
        if animation.effect == Effect::Flip {
            return vec![("beginX", "Initial Angle X", 0.0, -360.0, 360.0), ("beginY", "Initial Angle Y", 0.0, -360.0, 360.0),
                ("endX", "Final Angle X", 0.0, -360.0, 360.0), ("endY", "Final Angle Y", 180.0, -360.0, 360.0)];
        }
    }
    animation_fields(animation.effect)
}
pub fn new_animation(effect: Effect, trigger: AnimTrigger) -> Animation {
    Animation { trigger, effect, delay_ms: 0, duration_ms: if effect == Effect::Shake { 1000 } else { 600 }, settings: Default::default() }
}
pub const ANIMATION_CURVES: &[&str] = &["Ease In", "Ease In Out", "Ease Out", "Bounce", "Elastic", "Linear", "Ease In Out Quint"];
// Original ffValueDegreesToRadians, 0x1e369c / PP+0x3ff10. Exported to Dart.
pub use crate::verified::RADIANS_PER_DEGREE;

pub fn animations_panel(app: &mut FlowApp, ui: &mut Ui) {
    if app.selected.is_none() {
        // The original's page tab: a full-width warning, nothing to configure (orig/06-animations/01).
        let text = if matches!(app.editing, Editing::Component(_)) { "Animations not allowed for Component" } else { "Animations not allowed for Scaffold" };
        let orange = egui::Color32::from_rgb(0xE8, 0x9B, 0x3A);
        egui::Frame::new().fill(orange.gamma_multiply(0.08)).stroke(egui::Stroke::new(1.0, orange.gamma_multiply(0.35))).corner_radius(8)
            .inner_margin(egui::Margin { left: 14, right: 14, top: 11, bottom: 11 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 9.0;
                    ui.label(RichText::new(crate::app::LUCIDE_TRIANGLE_ALERT.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(15.0).color(orange));
                    ui.label(RichText::new(text).size(13.0).color(TEXT));
                });
            });
        return;
    }
    crate::animations_ui::panel(app, ui);
}

pub fn animation_number(animation: &Animation, key: &str, default: f32, project: &Project, runtime: &crate::render::Runtime) -> f32 {
    animation.settings.values.get(key).and_then(|input| input.variable.as_ref().and_then(|b|
        crate::variable_sources::evaluate(b, Some(project), runtime, egui::Vec2::ZERO, false)).or_else(|| Some(input.value.clone())))
        .and_then(|v| v.parse::<f32>().ok()).filter(|value| value.is_finite()).unwrap_or(default)
}

pub fn curve(curve: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    // kCurveNameToCurveMap (0x4ecca8). Solve cubic x before evaluating y;
    // applying a polynomial directly to time does not match Flutter's Cubic.
    let cubic = |x1: f32, x2: f32| {
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..24 {
            let u = (lo + hi) * 0.5;
            let x = 3.0*(1.0-u).powi(2)*u*x1 + 3.0*(1.0-u)*u*u*x2 + u.powi(3);
            // Flutter Cubic's stopping criterion is an x error below 0.001.
            // A more precise solve visibly disagrees near the steep Quint bend.
            if (x-t).abs()<0.001 { return 3.0*(1.0-u)*u*u+u.powi(3); }
            if x < t { lo = u; } else { hi = u; }
        }
        let u = (lo + hi) * 0.5;
        3.0*(1.0-u)*u*u + u.powi(3)
    };
    if t == 0.0 || t == 1.0 { return t; }
    match curve {
        "Linear" => t, "Ease In" => cubic(0.42,1.0), "Ease Out" => cubic(0.0,0.58),
        "Ease In Out Quint" => cubic(0.86,0.07),
        "Bounce" => {
            if t < 1.0/2.75 { 7.5625*t*t }
            else if t < 2.0/2.75 { let u=t-1.5/2.75; 7.5625*u*u+0.75 }
            else if t < 2.5/2.75 { let u=t-2.25/2.75; 7.5625*u*u+0.9375 }
            else { let u=t-2.625/2.75; 7.5625*u*u+0.984375 }
        },
        "Elastic" => 2.0_f32.powf(-10.0*t)*((t-0.1)*std::f32::consts::TAU/0.4).sin()+1.0,
        _ => cubic(0.42,0.58),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovered_effects_export_their_units_and_keep_saved_units() {
        let mut node=Node::new(Kind::Text);
        node.animations=vec![new_animation(Effect::Shake,AnimTrigger::OnPageLoad),new_animation(Effect::Tint,AnimTrigger::OnPageLoad),new_animation(Effect::Flip,AnimTrigger::OnPageLoad)];
        let code=crate::inspector_export::animation_groups(&node,&Project::blank("Verified animations"));
        assert!(code.contains("'duration': 1000.0"));
        assert!(code.contains("'hz': 10.0"));assert!(code.contains("'color': Colors.black"));
        assert!(code.contains("'end': 100.0"));assert!(code.contains("'begin': 1.0, 'end': 2.0"));
        let mut complete=node.clone();complete.animations=Effect::ALL.into_iter().map(|effect|new_animation(effect,AnimTrigger::OnPageLoad)).collect();
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/inspector-deep-effects.txt"),crate::inspector_export::animation_groups(&complete,&Project::blank("Effects probe"))).unwrap();
        let mut legacy:Animation=serde_json::from_str(r#"{"trigger":"OnPageLoad","effect":"Tint","delay_ms":0,"duration_ms":600,"settings":{"curve":"Linear","values":{}}}"#).unwrap();
        assert!(!legacy.settings.original_units);assert_eq!(animation_fields_for(&legacy)[1].2,1.0);
        legacy.effect=Effect::Flip;assert!(animation_fields_for(&legacy).iter().any(|f|f.0=="beginX"));
        let ctx=egui::Context::default();let mut app=app(&ctx);
        app.selected_node_mut().unwrap().animations=node.animations;
        app.right=RightTab::Animations;let _=frame(&ctx,&mut app,vec![]);
        assert_eq!(app.selected_node().unwrap().animations[0].duration_ms,1000);
    }
    #[test]
    fn paginated_query_paint_preserves_the_listening_choice_and_size_fallback() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.right=RightTab::BackendQuery;
        app.selected_node_mut().unwrap().inspector.backend=Some(BackendQuery{infinite_scroll:true,page_size:0,listen_for_changes:false,..Default::default()});
        let _=frame(&ctx,&mut app,vec![]);
        let q=app.selected_node().unwrap().inspector.backend.as_ref().unwrap();
        assert!(!q.listen_for_changes);assert_eq!(q.page_size,0);assert_eq!(q.effective_page_size(),25);
        let code=crate::codegen::page_file(&app.project,&app.project.pages[0]).text;
        assert!(code.contains("pageSize: 25"));
    }
    #[test]
    fn native_curve_samples_are_available_for_comparison_with_flutter() {
        // Flutter Cubic solves x; these reference points differ from smoothstep.
        assert!((curve("Ease In",0.5)-0.31640625).abs()<0.00001);
        assert!((curve("Ease Out",0.5)-0.68359375).abs()<0.00001);
        assert!((curve("Ease In Out",0.25)-0.1291619).abs()<0.001);
        let values:Vec<_>=ANIMATION_CURVES.iter().map(|name|serde_json::json!({"curve":name,"samples":(0..=100).map(|i|curve(name,i as f32/100.0)).collect::<Vec<_>>()})).collect();
        std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/inspector-deep-curves.json"),serde_json::to_string(&values).unwrap()).unwrap();
    }
    fn app(ctx:&egui::Context)->FlowApp {
        let mut app=FlowApp::new_with_context(ctx,Some(std::path::PathBuf::from("unused-inspector.png")),false);
        app.screenshot=None;crate::audit::setup_object_inspector(&mut app,"Object-Properties");app
    }
    fn frame(ctx:&egui::Context,app:&mut FlowApp,events:Vec<egui::Event>)->egui::FullOutput {
        ctx.run(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(360.0,1000.0))),events,..Default::default()},|ctx| {
            egui::CentralPanel::default().show(ctx,|ui|crate::right::panel(app,ui));
        })
    }
    fn click(ctx:&egui::Context,app:&mut FlowApp,label:&str) {
        let mut position=None;
        for _ in 0..3 {
            let output=frame(ctx,app,vec![]);
            // The topmost match: windows and menus paint after the panel behind them.
            position=output.shapes.iter().rev().find_map(|shape|match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text==label && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.pos+text.galley.size()/2.0),_=>None,
            });
        }
        let pos=position.unwrap_or_else(||{let o=frame(ctx,app,vec![]);let t:Vec<String>=o.shapes.iter().filter_map(|s|match &s.shape{egui::Shape::Text(t)=>Some(format!("{}@{:?}",t.galley.job.text,t.pos)),_=>None}).collect();panic!("Missing visible control: {label} in {t:?}")});
        for pressed in [true,false]{let _=frame(ctx,app,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}]);}
    }
    #[test]
    fn context_tabs_and_triggers_follow_the_selected_type() {
        let ctx=egui::Context::default();let mut app=app(&ctx);
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::BackendQuery));
        assert!(!tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren||*tab==RightTab::LocalState));
        app.selected=Some(app.project.pages[0].root.children[1].id);
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren));
        app.selected=None;
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::LocalState));
        // The page has an Animations tab that only says animations aren't allowed, and no
        // Documentation tab (right/page-tab4.png, page-tab5.png).
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::Animations));
        assert!(!tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::Documentation));
        assert_eq!(triggers(&Node::new(Kind::TextField)),vec![Trigger::OnChanged,Trigger::OnSubmit,Trigger::OnFocusChange]);
        assert_eq!(triggers(&Node::new(Kind::Checkbox)),vec![Trigger::OnToggledOn,Trigger::OnToggledOff]);
        assert!(triggers(&Node::new(Kind::Spacer)).is_empty());
    }
    #[test]
    fn dynamic_children_properties_follow_selection_and_keep_each_widgets_settings() {
        let ctx=egui::Context::default();let mut app=app(&ctx);
        app.prop_query.clear();
        let visible = |output:&egui::FullOutput,label:&str| output.shapes.iter().any(|shape|
            matches!(&shape.shape,egui::Shape::Text(text) if text.galley.job.text==label
                && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)));
        let original=app.project.clone();
        assert!(!visible(&frame(&ctx,&mut app,vec![]),"Generate Dynamic Children"));
        let configured=app.project.pages[0].root.children[1].id;
        app.selected=Some(configured);
        // The settings have their own tab (no block in Properties on the live captures).
        app.right=RightTab::DynamicChildren;
        for _ in 0..3 {let _=frame(&ctx,&mut app,vec![]);}
        assert!(visible(&frame(&ctx,&mut app,vec![]),"Variable Name"),
            "Selecting a compatible widget must reveal its Dynamic Children settings in its tab");
        assert_eq!(app.project,original,"Selection must not change the project");

        let mut second=Node::new(Kind::ListView);second.name="SecondList".into();
        let second_id=second.id;app.project.pages[0].root.children.push(second);
        app.selected=Some(second_id);
        click(&ctx,&mut app,"+ Generate Dynamic Children");
        assert!(app.selected_node().unwrap().inspector.dynamic.is_some());
        assert_eq!(app.root().unwrap().find(configured).unwrap().inspector.dynamic,
            original.pages[0].root.children[1].inspector.dynamic);
        click(&ctx,&mut app,"Remove");
        assert!(app.selected_node().unwrap().inspector.dynamic.is_none());
        app.selected=Some(configured);
        assert_eq!(app.selected_node().unwrap().inspector.dynamic.as_ref().unwrap().variable,"category");
        app.right=RightTab::DynamicChildren;
        app.selected=Some(app.project.pages[0].root.children[0].id);
        let output=frame(&ctx,&mut app,vec![]);
        assert!(app.right==RightTab::Properties);
        assert!(!visible(&output,"Generate Dynamic Children"));
        assert!(!visible(&output,"Variable Name"));
        app.selected=None;
        assert!(!visible(&frame(&ctx,&mut app,vec![]),"Generate Dynamic Children"));
        assert!(app.root().unwrap().find(configured).unwrap().inspector.dynamic.is_some());
    }
    #[test]
    fn dynamic_children_controls_are_limited_to_supported_selections() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.prop_query.clear();
        for kind in crate::model::PALETTE.iter().flat_map(|category|category.kinds.iter()).copied()
            .chain([Kind::ComponentRef,Kind::CustomWidget,Kind::DataTable]) {
            let supported=matches!(kind,Kind::Column|Kind::Row|Kind::Flex|Kind::Stack|Kind::ListView|Kind::GridView|
                Kind::PageView|Kind::Wrap|Kind::StaggeredView|Kind::Carousel|Kind::SwipeableStack|Kind::PaginatedDataTable);
            let node=Node::new(kind);let id=node.id;
            app.project.pages[0].root.children=vec![node];app.selected=Some(id);
            app.right=RightTab::DynamicChildren;
            let output=frame(&ctx,&mut app,vec![]);
            let has_controls=output.shapes.iter().any(|shape|
                matches!(&shape.shape,egui::Shape::Text(text) if text.galley.job.text=="+ Generate Dynamic Children"));
            // The data table's own sections come first, so its button sits below the frame's fold.
            if kind != Kind::PaginatedDataTable { assert_eq!(has_controls,supported,"{}",kind.label()); }
            assert_eq!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren),supported);
            let output=ctx.run(Default::default(),|ctx|{
                egui::CentralPanel::default().show(ctx,|ui|dynamic_panel(&mut app,ui));
            });
            assert_eq!(output.shapes.iter().any(|shape|
                matches!(&shape.shape,egui::Shape::Text(text) if text.galley.job.text=="Generate Dynamic Children")),supported);
        }
        app.selected=None;
        let output=ctx.run(Default::default(),|ctx|{
            egui::CentralPanel::default().show(ctx,|ui|dynamic_panel(&mut app,ui));
        });
        assert!(output.shapes.is_empty()||!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(_))));
    }
    #[test]
    fn original_list_query_predicate_updates_both_inspectors_without_erasing_saved_generator() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.prop_query.clear();
        app.selected=Some(app.project.pages[0].root.children[1].id);
        let generator=app.selected_node().unwrap().inspector.dynamic.clone();
        for (kind,single,expected) in [(QueryKind::Collection,false,false),(QueryKind::Collection,true,true),
            (QueryKind::Supabase,false,false),(QueryKind::Supabase,true,true),(QueryKind::Algolia,false,false),
            (QueryKind::Sqlite,false,false),(QueryKind::Document,false,true),(QueryKind::Api,false,true)] {
            app.selected_node_mut().unwrap().inspector.backend=Some(BackendQuery{kind,single,..Default::default()});
            app.right=RightTab::DynamicChildren;
            for _ in 0..3 {let _=frame(&ctx,&mut app,vec![]);}
            let output=frame(&ctx,&mut app,vec![]);
            let visible=output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text)
                if text.galley.job.text=="Variable Name"&&shape.clip_rect.contains(text.pos+text.galley.size()/2.0)));
            assert_eq!(visible,expected,"{kind:?}, single={single}");
            assert_eq!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren),expected);
            assert_eq!(app.selected_node().unwrap().inspector.dynamic,generator);
        }
    }
    #[test]
    fn original_signed_maximum_drives_real_input_preview_export_and_legacy_projects() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.prop_query.clear();
        app.selected=Some(app.project.pages[0].root.children[1].id);
        app.right=RightTab::DynamicChildren;
        for _ in 0..3 {let _=frame(&ctx,&mut app,vec![]);}
        let id=egui::Id::new(("dynamic_max_items",app.selected.unwrap()));
        let position=ctx.read_response(id).unwrap().rect.center();
        for pressed in [true,false] {let _=frame(&ctx,&mut app,vec![egui::Event::PointerMoved(position),
            egui::Event::PointerButton{pos:position,button:egui::PointerButton::Primary,pressed,modifiers:Default::default()}]);}
        // Separate events matter: a transient minus sign must survive its frame.
        for value in ["-","7"] {let _=frame(&ctx,&mut app,vec![egui::Event::Text(value.into())]);}
        assert_eq!(app.selected_node().unwrap().inspector.dynamic.as_ref().unwrap().max_items,-7);
        let runtime=crate::render::Runtime::from_project(&app.project);
        for (text,limit,count) in [("",0,3),("not a number",0,3),("-7",-7,3),("0",0,3),
            ("2",2,2),("100001",100001,3),("9223372036854775807",i64::MAX,3)] {
            app.selected_node_mut().unwrap().inspector.dynamic.as_mut().unwrap().set_max_items_text(text);
            let node=app.selected_node().unwrap();
            let dynamic=node.inspector.dynamic.as_ref().unwrap();
            assert_eq!(dynamic.max_items,limit);
            assert_eq!(expand_dynamic(node,&app.project,&runtime).unwrap().children.len(),count);
            let code=crate::codegen::page_file(&app.project,&app.project.pages[0]).text;
            assert_eq!(code.contains(&format!(".take({limit}).toList()")),limit>0);
            let restored:Project=serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
            assert_eq!(restored,app.project);
        }
        assert_eq!(DynamicChildren::default().variable,"");
        let legacy:DynamicChildren=serde_json::from_str(r#"{"variable":"legacyItem","max_items":4294967295}"#).unwrap();
        assert_eq!(legacy.max_items,4294967295);
        assert_eq!(serde_json::from_str::<DynamicChildren>(r#"{}"#).unwrap().max_items_text(),"");
        for name in ["a","a__b","_ab","ab_","class","CLASS","LatLng","parentReference"] {
            assert!(dynamic_name_error(name).is_some(),"{name}");
        }
        for name in ["item","productName","item_2"] {assert!(dynamic_name_error(name).is_none(),"{name}");}
    }
    #[test]
    fn pointer_actions_add_copy_paste_remove_queries_and_local_fields() {
        let ctx=egui::Context::default();let mut app=app(&ctx);
        click(&ctx,&mut app,"\u{e902}");assert!(app.right==RightTab::BackendQuery);
        // Add Query opens the "Backend Query" window (orig/05-backend): a type, a source, Confirm.
        if !app.project.api_calls.iter().any(|c|c.name=="getItems") { app.project.api_calls.push(crate::schema::ApiCall { name: "getItems".into(), ..Default::default() }); }
        click(&ctx,&mut app,"Add Query");assert!(app.selected_node().unwrap().inspector.backend.is_none());
        click(&ctx,&mut app,"API Call");click(&ctx,&mut app,"Select…");click(&ctx,&mut app,"getItems");click(&ctx,&mut app,"Confirm");
        assert!(app.selected_node().unwrap().inspector.backend.is_some());
        click(&ctx,&mut app,"Copy Query");click(&ctx,&mut app,"Remove Query");
        assert!(app.selected_node().unwrap().inspector.backend.is_none());
        click(&ctx,&mut app,"Paste Backend Query");assert!(app.selected_node().unwrap().inspector.backend.is_some());
        // State Management (orig/02-page-tabs): Add Field opens a draft "State Field"; it becomes a
        // page variable once named, typed and confirmed.
        app.selected=None;app.right=RightTab::LocalState;let count=app.page().unwrap().state.len();
        click(&ctx,&mut app,"Add Field");assert_eq!(app.page().unwrap().state.len(),count);
        let _=frame(&ctx,&mut app,vec![]);
        let _=frame(&ctx,&mut app,vec![egui::Event::Text("parityTest".into())]);
        click(&ctx,&mut app,"Select type");click(&ctx,&mut app,"String");
        click(&ctx,&mut app,"Confirm");
        assert_eq!(app.page().unwrap().state.len(),count+1);
        assert_eq!(app.page().unwrap().state.last().unwrap().name,"parityTest");
    }
    #[test]
    fn saved_projects_roundtrip_and_old_projects_get_empty_new_panels() {
        let mut project=crate::audit::object_project();
        let node=&mut project.pages[0].root.children[0];
        node.inspector.documentation="A documented title".into();node.inspector.semantic_label="Category title".into();
        node.inspector.backend=Some(BackendQuery{kind:QueryKind::Api,source:"GetProducts".into(),..Default::default()});
        node.animations.push(Animation{trigger:AnimTrigger::OnPageLoad,effect:Effect::Fade,delay_ms:25,duration_ms:700,settings:Default::default()});
        let serialized=serde_json::to_string(&project).unwrap();
        assert_eq!(project,serde_json::from_str::<Project>(&serialized).unwrap());
        let mut old=serde_json::to_value(Node::new(Kind::Text)).unwrap();old.as_object_mut().unwrap().remove("inspector");
        let old:Node=serde_json::from_value(old).unwrap();assert_eq!(old.inspector,Inspector::default());
        let old:Animation=serde_json::from_str(r#"{"trigger":"OnPageLoad","effect":"Fade","delay_ms":0,"duration_ms":600}"#).unwrap();assert_eq!(old.settings,AnimationSettings::default());
    }
    #[test]
    fn dynamic_children_expand_real_list_values_respect_limits_and_remap_on_duplicate() {
        let project=crate::audit::object_project();let original=&project.pages[0].root.children[1];
        let runtime=crate::render::Runtime::from_project(&project);
        let mut limited=original.clone();limited.inspector.dynamic.as_mut().unwrap().max_items=2;
        let expanded=expand_dynamic(&limited,&project,&runtime).unwrap();assert_eq!(expanded.children.len(),2);
        assert_eq!(crate::bindings::resolve_in(&expanded.children[0].props,Some(&project),&runtime,egui::Vec2::ZERO,false).text(),"Design");
        assert_eq!(crate::bindings::resolve_in(&expanded.children[1].props,Some(&project),&runtime,egui::Vec2::ZERO,false).text(),"Build");
        let duplicate=original.cloned_fresh();assert_ne!(duplicate.id,original.id);
        assert_eq!(duplicate.children[0].props.bindings["text"].page,Some(duplicate.id));
        let mut runtime=runtime;runtime.app_state.insert("categories".into(),"[]".into());
        assert!(expand_dynamic(original,&project,&runtime).unwrap().children.is_empty());
    }
    #[test]
    fn additional_arguments_preserve_positional_parameters_and_reject_managed_fields() {
        let result=insert_additional("Text('Hello (world)', style: a),",Kind::Text,"softWrap: false,");
        assert!(result.starts_with("Text('Hello (world)', style: a,"));assert!(result.contains("softWrap: false,"));
        assert!(additional_errors(Kind::Text,"softWrap: false,").is_empty());
        assert!(!additional_errors(Kind::Text,"child: Text('bad'),").is_empty());
        assert!(!additional_errors(Kind::Text,"softWrap: true,\nsoftWrap: false,").is_empty());
        assert!(!additional_supported(Kind::Button));
        // Before the child, which Dart wants last (sort_child_properties_last).
        let list=insert_additional("ListView(\n  padding: EdgeInsets.zero,\n  children: [Text('a, (b'), Container(width: 1)].divide(x),\n),",Kind::ListView,"primary: true,");
        assert_eq!(list,"ListView(\n  padding: EdgeInsets.zero,\n  primary: true,\n  children: [Text('a, (b'), Container(width: 1)].divide(x),\n),");
        let builder=insert_additional("ListView.builder(itemBuilder: (context, i) => Text(i), itemCount: 2)",Kind::ListView,"primary: true,");
        assert!(builder.ends_with("itemCount: 2,\nprimary: true,\n)"),"{builder}");
    }
    #[test]
    fn export_fixture_exercises_dynamic_data_components_queries_effects_and_callbacks() {
        use crate::bindings::{Binding,Source};
        let mut project=crate::audit::object_project();project.settings.insert("supabase.enabled".into(),"false".into());
        let title=&mut project.pages[0].root.children[0];
        title.inspector.documentation="Category chooser".into();title.inspector.semantic_label="Explore categories".into();title.inspector.testing_key="categoryTitle".into();title.inspector.additional_properties="softWrap: false,".into();
        title.animations.push(Animation{trigger:AnimTrigger::OnPageLoad,effect:Effect::Fade,delay_ms:0,duration_ms:600,settings:Default::default()});
        project.api_calls[0].url="http://127.0.0.1:50439/products".into();
        let mut products=Node::new(Kind::Column).kids(vec![Node::new(Kind::Text)]);
        products.inspector.backend=Some(BackendQuery{kind:QueryKind::Api,source:"GetProducts".into(),..Default::default()});
        let mut value=Binding::new(Source::BackendQuery,format!("query{}",products.id));value.page=Some(products.id);
        products.inspector.dynamic=Some(DynamicChildren{variable:"product".into(),value:Some(value),max_items:2});
        let mut item=Binding::new(Source::DynamicItem,"product.name");item.page=Some(products.id);item.ty=Some(VarType::String);
        products.children[0].props.bindings.insert("text".into(),item);project.pages[0].root.children.push(products);
        let mut input=Node::new(Kind::TextField);*input.props.label_mut()="Your name".into();
        input.inspector.widget_fields.insert("keyboardType".into(),Input::literal(VarType::String,"emailAddress"));
        input.inspector.widget_fields.insert("autofocus".into(),Input::literal(VarType::Boolean,"false"));
        input.inspector.widget_fields.insert("maxLength".into(),Input::literal(VarType::Integer,"120"));
        input.flows.push(ActionFlow{trigger:Trigger::OnSubmit,actions:vec![Action::ShowSnackBar{message:"Submitted".into(),millis:4000}]});
        project.pages[0].root.children.push(input);
        let mut component_binding=Binding::new(Source::ComponentParameter,"title");component_binding.page=Some(project.components[0].id);component_binding.ty=Some(VarType::String);
        project.components[0].root.children[0].props.bindings.insert("text".into(),component_binding);
        let mut instance=Node::new(Kind::ComponentRef);*instance.props.component_mut()=project.components[0].id;
        instance.inspector.component_arguments.insert("title".into(),Input::literal(VarType::String,"Reusable product card"));project.pages[0].root.children.push(instance);
        let code=crate::codegen::page_file(&project,&project.pages[0]).text;
        for expected in ["BackendQuery(","FullAnimatedWidget(","List<Widget>.generate","categoryIndex","ValueKey('categoryTitle')","Semantics(label:","softWrap: false,","onFieldSubmitted:","keyboardType: TextInputType.emailAddress","maxLength: 120","ProductCard(title: 'Reusable product card')"] {assert!(code.contains(expected),"Missing {expected}");}
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/inspector-runtime-check");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("project.json"),serde_json::to_string_pretty(&project).unwrap()).unwrap();
        crate::codegen::export(&project,&directory).unwrap();
        // A second fixture type-checks all six query branches and eleven effects.
        let mut complete=project;
        complete.settings.insert("supabase.enabled".into(),"true".into());
        for kind in QueryKind::ALL {
            let mut page=Page::new(&format!("Query{:?}",kind));
            page.root.inspector.backend=Some(BackendQuery{kind,source:if matches!(kind,QueryKind::Api|QueryKind::Sqlite){"GetProducts".into()}else{"products".into()},..Default::default()});
            page.root.children=vec![Node::new(Kind::Text)];complete.pages.push(page);
        }
        for effect in Effect::ALL {let mut node=Node::new(Kind::Text);*node.props.text_mut()=effect.label().into();node.animations.push(new_animation(effect,AnimTrigger::OnPageLoad));complete.pages.last_mut().unwrap().root.children.push(node);}
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/inspector-all-branches-check");
        std::fs::create_dir_all(&directory).unwrap();
        crate::codegen::write_generated(&directory,&crate::codegen::all_files(&complete)).unwrap();
    }
}
