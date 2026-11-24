//! Typed property bindings. The inspector follows FlutterFlow's Set from Variable menu.
use crate::model::*;
use crate::render::Runtime;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    AppState, PageState, PageParameter, Constant, Environment,
    Responsive, DesignToken, Global, WidgetState, WidgetFocus,
    Conditional, InlineFunction, CustomFunction, RevenueCat,
    Internationalization, Random, Sample, RemoteConfig, CustomExpression, CombineText,
    ComponentParameter, ComponentState,
    BackendQuery, DynamicItem,
}

impl Source {
    /// The picker's order (orig/06-animations/18: Responsive Value, Page Parameters, the list's
    /// item, Design Tokens, Global Properties, App State, Widget State…).
    pub const ALL: [Self; 24] = [Self::Responsive, Self::PageParameter, Self::ComponentParameter, Self::DynamicItem,
        Self::PageState, Self::ComponentState, Self::DesignToken, Self::Global, Self::AppState,
        Self::WidgetState, Self::WidgetFocus, Self::Conditional, Self::InlineFunction,
        Self::CustomFunction, Self::RevenueCat, Self::Internationalization, Self::Random,
        Self::Sample, Self::RemoteConfig, Self::Constant, Self::Environment, Self::BackendQuery, Self::CombineText, Self::CustomExpression];
    pub fn label(&self) -> &'static str {
        match self {
            Self::AppState => "App State", Self::PageState => "Page State", Self::PageParameter => "Page Parameters",
            Self::Constant => "Constants", Self::Environment => "Environment Values",
            Self::Responsive => "Responsive Value", Self::DesignToken => "Design Tokens",
            Self::Global => "Global Properties", Self::WidgetState => "Widget State", Self::WidgetFocus => "Widget Focus State",
            Self::Conditional => "Conditional Value (If/Then/Else)", Self::InlineFunction => "Inline Function",
            Self::CustomFunction => "Custom Functions", Self::RevenueCat => "Revenue Cat",
            Self::Internationalization => "Internationalization", Self::Random => "Random Data", Self::Sample => "Sample Data",
            Self::RemoteConfig => "Firebase Remote Config",
            Self::CustomExpression => "Custom Code Expression", Self::CombineText => "Combine Text",
            Self::ComponentParameter => "Component Parameters", Self::ComponentState => "Component State",
            Self::BackendQuery => "Backend Query", Self::DynamicItem => "Generated Dynamic Children",
        }
    }
    pub fn icon(&self) -> crate::widget_icons::WidgetIcon {
        crate::variable_icons::for_source(*self)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub ty: VarType,
    pub value: String,
    #[serde(default)]
    pub variable: Option<Box<Binding>>,
}
impl Input {
    pub fn literal(ty: VarType, value: impl Into<String>) -> Self { Self { ty, value: value.into(), variable: None } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub source: Source,
    pub name: String,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, Input>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ty: Option<VarType>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub operation: String,
    /// How FlutterFlow describes the value, kept by an import when the binding computes it otherwise (a list filtered
    /// and sorted, made a code expression: « Sorted appMenu → List Contains Item by Item in List → menu_index »). The
    /// panel shows it (`describe`); the code never reads it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shown: String,
}
impl Binding {
    pub fn new(source: Source, name: impl Into<String>) -> Self {
        Self { source, name: name.into(), page: None, args: BTreeMap::new(), ty: None, operation: String::new(), shown: String::new() }
    }
}

/// The orange of a value set from a variable in FlutterFlow's panel (its chip's text, 04-…-rightpanel.png).
pub const CHIP_ORANGE: egui::Color32 = egui::Color32::from_rgb(223, 137, 89);

/// A value set from a variable as FlutterFlow's panel names it: an item of a generated list « getUserMedia item → id »,
/// a custom function « parseJson(a) » (its arguments a, b…), « Text Combination », a comparison « type == 'home' », a
/// variable by its name; the import's description when it kept one (`shown`).
pub fn describe(b: &Binding) -> String {
    if !b.shown.is_empty() { return b.shown.clone(); }
    let value = |input: &Input| match &input.variable {
        Some(inner) => describe(inner),
        None if input.ty == VarType::String => format!("'{}'", input.value),
        None => input.value.clone(),
    };
    let base = match b.source {
        Source::DynamicItem => match b.name.split_once('.') {
            Some((list, fields)) => format!("{list} item → {}", fields.replace('.', " → ")),
            None => format!("{} item", b.name),
        },
        Source::CustomFunction => {
            let letters: Vec<String> = (0..b.args.len()).map(|i| ((b'a' + (i % 26) as u8) as char).to_string()).collect();
            format!("{}({})", b.name, letters.join(", "))
        }
        Source::CombineText => "Text Combination".into(),
        Source::Conditional => "Conditional Value".into(),
        Source::CustomExpression if b.name == "__comparison" => {
            let side = |key: &str| b.args.get(key).map(value).unwrap_or_default();
            let operator = b.args.get("operator").map(|o| o.value.clone()).unwrap_or_else(|| "==".into());
            format!("{} {operator} {}", side("left"), side("right"))
        }
        Source::CustomExpression | Source::InlineFunction => "Code Expression".into(),
        Source::DesignToken => b.name.split_once(':').map(|(_, n)| n.to_string()).unwrap_or_else(|| b.name.clone()),
        _ => b.name.clone(),
    };
    let field = b.args.get("field").map(|f| format!(" → {}", f.value)).unwrap_or_default();
    let operation = if b.operation.is_empty() { String::new() } else { format!(" → {}", b.operation) };
    format!("{base}{field}{operation}")
}

/// The icon of a value's type in its chip (T a text, { } JSON, a clock a date, a toggle a Boolean, % a number, a picture
/// an image path…), as the custom code menus show the types.
pub fn type_glyph(ty: VarType, list: bool) -> char {
    if list { return '\u{e36a}'; }
    match ty {
        VarType::Integer => '\u{e0ef}', VarType::Double => '\u{e132}', VarType::Boolean => '\u{e18b}', VarType::String => '\u{e198}',
        VarType::ImagePath => '\u{e0f6}', VarType::VideoPath => '\u{e1a5}', VarType::AudioPath => '\u{e55a}', VarType::Color => '\u{e1dd}',
        VarType::Json | VarType::DataType => '\u{e36a}', VarType::DateTime => '\u{e24e}', VarType::LatLng => '\u{e111}',
        // 62-draggable/06: the database, calendar-range, map-pin, database-list and file-up icons.
        VarType::DocumentReference | VarType::Document => '\u{e0ad}', VarType::TimestampRange => '\u{e2bd}',
        VarType::GooglePlace => '\u{e468}', VarType::SqliteRow => '\u{e58a}', VarType::UploadedFile => '\u{e32a}',
        VarType::Action => crate::app::LUCIDE_ZAP,
        _ => '\u{e36a}',
    }
}

/// What a chip reports: its box clicked (edit the value), or its × (take the variable out).
pub struct ChipResponse { pub clicked: bool, pub removed: bool, pub rect: egui::Rect }

/// A value set from a variable as FlutterFlow's panel shows it: a box the field's width, 32 high, its type's icon, its
/// description in orange; a pencil at its end (`pencil`), else a × while hovered to take the variable out.
pub fn chip(ui: &mut egui::Ui, salt: impl std::hash::Hash, glyph: char, text: &str, pencil: bool) -> ChipResponse {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    let response = ui.interact(rect, ui.id().with(("value_chip", salt)), egui::Sense::click()).union(response);
    let painter = ui.painter_at(rect.expand(1.0));
    painter.rect(rect, 8, egui::Color32::TRANSPARENT, egui::Stroke::new(1.0, egui::Color32::from_rgb(46, 51, 58)), egui::StrokeKind::Inside);
    let lucide = egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into()));
    painter.text(egui::pos2(rect.left() + 17.0, rect.center().y), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide.clone(), egui::Color32::from_rgb(160, 166, 173));
    let end = if pencil || response.hovered() { 28.0 } else { 8.0 };
    // A long one wraps on two smaller lines (03b-…: « Sorted appMenu → List Contains / Item by Item in List → menu_index »).
    let wrap = rect.width() - 33.0 - end;
    // A comparison's operator in white (07-…-switch: « type == 'home' »).
    let job = |size: f32| {
        let mut job = egui::text::LayoutJob { wrap: egui::text::TextWrapping { max_width: wrap, ..Default::default() }, ..Default::default() };
        let format = |color| egui::TextFormat { font_id: egui::FontId::new(size, crate::render::bold_family()), color, ..Default::default() };
        let operators = ["==", "!=", "<=", ">=", "<", ">", "AND", "OR"];
        for (i, word) in text.split(' ').enumerate() {
            let sep = if i == 0 { "" } else { " " };
            let color = if operators.contains(&word) { egui::Color32::from_rgb(0xE6, 0xE7, 0xEA) } else { CHIP_ORANGE };
            job.append(&format!("{sep}{word}"), 0.0, format(color));
        }
        job
    };
    let mut galley = painter.layout_job(job(13.0));
    if galley.rows.len() > 1 { galley = painter.layout_job(job(11.5)); }
    let top = rect.center().y - galley.size().y / 2.0;
    painter.with_clip_rect(egui::Rect::from_min_max(rect.min, egui::pos2(rect.right() - end, rect.bottom()))).galley(egui::pos2(rect.left() + 33.0, top), galley, CHIP_ORANGE);
    let mut out = ChipResponse { rect, clicked: false, removed: false };
    let action = egui::Rect::from_center_size(egui::pos2(rect.right() - 16.0, rect.center().y), egui::vec2(22.0, 22.0));
    if pencil {
        painter.text(action.center(), egui::Align2::CENTER_CENTER, crate::app::LUCIDE_PENCIL.to_string(), lucide, egui::Color32::from_rgb(160, 166, 173));
    } else if response.hovered() {
        painter.text(action.center(), egui::Align2::CENTER_CENTER, crate::app::LUCIDE_X.to_string(), lucide, egui::Color32::from_rgb(160, 166, 173));
        if response.clicked() && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| action.contains(p)) { out.removed = true; return out; }
    }
    out.clicked = response.clicked();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
    out
}
pub type Bindings = BTreeMap<String, Binding>;

/// A setting of an action set from a variable source, as the action keeps it: `{{var:<binding>}}`, the whole value (an
/// app state field, a parameter, the authenticated user, a code expression over them…). Its Dart is the binding's
/// (`variable_sources::dart`), written where a value `{{name}}` is (`custom::value_dart`). FlutterFlow's actions set
/// their values so (an import: `ff_import_actions`).
pub fn bound_value(b: &Binding) -> String {
    format!("{{{{var:{}}}}}", serde_json::to_string(b).unwrap_or_default())
}

/// How an action shows a value: a value set from a variable source as `[App State › credits]` (a code expression as
/// its code), anything else as it is.
pub fn shown_value(value: &str) -> String {
    let Some(b) = bound(value) else { return value.to_string() };
    if matches!(b.source, Source::CustomExpression | Source::InlineFunction) {
        if let Some(code) = b.args.get("expression") { return format!("[{}]", code.value); }
    }
    let field = b.args.get("field").map(|f| format!(" › {}", f.value)).unwrap_or_default();
    // A variable by its name, as the original's conditions and summaries say it (« creditcheck == true »).
    match b.source {
        Source::AppState | Source::PageState | Source::ComponentState | Source::PageParameter | Source::ComponentParameter | Source::Constant => b.name,
        _ => format!("{}{field}", b.name),
    }
}

/// The binding of a value set from a variable source (`bound_value`), None for a typed value or `{{name}}`.
pub fn bound(value: &str) -> Option<Binding> {
    serde_json::from_str(value.trim().strip_prefix("{{var:")?.strip_suffix("}}")?).ok()
}

// Original 7.2.41: fixed width at 0x20e3c04 / PP+0x164988,
// vertical resize at 0x20e85d0. Earlier notes incorrectly called these width limits.
/// The dialog's title on the original (orig/03-custom-code, orig/06-animations/18).
const VARIABLE_DIALOG_TITLE: &str = "Set Variable";
pub const VARIABLE_DIALOG_WIDTH: f32 = 310.0;
pub const VARIABLE_DIALOG_MIN_HEIGHT: f32 = 260.0;
pub const VARIABLE_DIALOG_MAX_HEIGHT: f32 = 800.0;
const VARIABLE_DIALOG_INITIAL_HEIGHT: f32 = 480.0; // Size at PP+0x164988.
const VARIABLE_DIALOG_GRIP_HEIGHT: f32 = 20.0; // Modern chrome, 0x20e8000.

#[derive(Clone, Copy)]
struct VariableDialogDrag { height: f32, pointer_y: f32 }

impl VariableDialogDrag {
    // Bottom bar branch of original 0x20e85d0: direction +1, absolute pointer Y.
    fn height(self, pointer_y: f32, maximum: f32) -> f32 {
        (self.height + pointer_y - self.pointer_y)
            .max(VARIABLE_DIALOG_MIN_HEIGHT).min(maximum)
    }
}

fn variable_dialog_body(ui: &mut egui::Ui, node: u64, key: &str,
    margin: egui::epaint::MarginF32, add: impl FnOnce(&mut egui::Ui)) {
    let size_id = egui::Id::new(("variable_selector_vertical_size", node, key));
    let drag_id = size_id.with("drag");
    // Fit this docked popup inside egui's viewport. This cap is an adapter;
    // the original accepts an optional maximum before its 800-point fallback.
    let maximum = (ui.ctx().content_rect().height() - 114.0)
        .clamp(VARIABLE_DIALOG_MIN_HEIGHT, VARIABLE_DIALOG_MAX_HEIGHT);
    let height = ui.data(|d| d.get_temp::<f32>(size_id))
        .unwrap_or(VARIABLE_DIALOG_INITIAL_HEIGHT)
        .clamp(VARIABLE_DIALOG_MIN_HEIGHT, maximum);
    let width = (VARIABLE_DIALOG_WIDTH - margin.sum().x).max(1.0);
    let inner_height = height - margin.sum().y;
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, inner_height));
    let body = egui::Rect::from_min_max(rect.min, rect.max - egui::vec2(0.0, VARIABLE_DIALOG_GRIP_HEIGHT));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("variable_picker_body")
        .max_rect(body).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(body.intersect(ui.clip_rect()));
    child.set_width(width);
    add(&mut child);
    let grip = egui::Rect::from_min_max(egui::pos2(rect.left(), body.bottom()), rect.max);
    let response = ui.interact(grip, size_id.with("grip"), egui::Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeVertical);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Resize variable picker height"));
    if response.drag_started() {
        if let Some(pointer) = ui.input(|i| i.pointer.press_origin()) {
            ui.data_mut(|d| d.insert_temp(drag_id, VariableDialogDrag { height, pointer_y: pointer.y }));
        }
    }
    let mut next_height = height;
    if response.dragged() {
        if let (Some(start), Some(pointer)) = (ui.data(|d| d.get_temp::<VariableDialogDrag>(drag_id)), response.interact_pointer_pos()) {
            next_height = start.height(pointer.y, maximum);
        }
    }
    if response.drag_stopped() { ui.data_mut(|d| d.remove::<VariableDialogDrag>(drag_id)); }
    if next_height != height { ui.ctx().request_repaint(); }
    ui.data_mut(|d| {
        d.insert_temp(size_id, next_height);
        d.insert_temp(egui::Id::new("variable_dialog_active"), (node, key.to_owned()));
        d.insert_temp(egui::Id::new(("variable_dialog_rect", node, key)), rect + margin);
        d.insert_temp(egui::Id::new(("variable_dialog_grip", node, key)), grip);
    });
    let color = if response.hovered() || response.dragged() { crate::app::ACCENT_HI } else { crate::app::MUTED };
    ui.painter().line_segment([grip.center() - egui::vec2(14.0, 0.0), grip.center() + egui::vec2(14.0, 0.0)], egui::Stroke::new(2.0, color));
    ui.advance_cursor_after_rect(rect);
}

#[derive(Clone)]
pub struct Argument { pub key: String, pub label: String, pub ty: VarType, pub default: String, pub options: Vec<String> }
#[derive(Clone)]
pub struct Choice {
    pub binding: Binding, pub ty: VarType, pub is_list: bool,
    pub label: String, pub parameters: Vec<Argument>, pub available: bool, pub hint: String,
}
impl Choice {
    pub fn new(source: Source, name: impl Into<String>, ty: VarType) -> Self {
        let name = name.into();
        Self { binding: Binding::new(source, &name), label: name, ty, is_list: false,
            parameters: vec![], available: true, hint: String::new() }
    }
}

pub fn choices(project: &Project, page: Option<&Page>) -> Vec<Choice> {
    let mut result = vec![];
    let mut add = |source: Source, vars: &[Variable]| {
        result.extend(vars.iter().map(|v| {
            let mut c = Choice::new(source, &v.name, v.ty); c.is_list = v.is_list;
            c.binding.page = if matches!(source, Source::PageState | Source::PageParameter) { page.map(|p| p.id) } else { None };
            c
        }));
    };
    if let Some(page) = page { add(Source::PageParameter, &page.params); add(Source::PageState, &page.state); }
    add(Source::AppState, &project.app_state); add(Source::Constant, &project.constants);
    result.extend(project.env_values.iter().filter(|v| !v.private).map(|v| Choice::new(Source::Environment, &v.name, v.ty)));
    crate::variable_sources::extend_choices(project, page.map(|p| &p.root), &mut result);
    for c in &mut result { if c.binding.source == Source::Global { c.binding.page = page.map(|p| p.id); } }
    result
}

/// Labels refer to existing inspector controls, never to invented widget types.
pub fn field(kind: Kind, label: &str) -> Option<(&'static str, VarType)> {
    use VarType::*;
    Some(match label {
        "Text" | "Title" | "Header" | "Message" | "Data" | "Button text" => ("text", String),
        "Label" | "Subtitle" | "URL" | "Animation URL" | "Media path" | "Video URL" | "Audio URL" | "YouTube URL" | "PDF URL" => ("label", String),
        "Hint" | "Hint Text" => ("hint", String),
        // Both image rows may be visible together: one binding control per property.
        "Image asset" | "Asset Image" => ("image_path", ImagePath),
        "Path" if matches!(kind, Kind::Image | Kind::CircleImage) => ("image_path", ImagePath),
        "Visible" | "Conditional" => ("visible", Boolean),
        "On at start" => ("checked", Boolean),
        "Initial Value" if matches!(kind, Kind::Switch | Kind::Checkbox | Kind::ToggleIcon | Kind::SwitchListTile | Kind::CheckboxListTile) => ("checked", Boolean),
        // Flex direction can follow a condition (FFFlexClass 0xd39f5c, flex.isHorizontalValue).
        "Is Horizontal" => ("flex_horizontal", Boolean),
        "Width" | "Button size" | "Button Size" => ("width", Double),
        "Height" | "Space" => ("height", Double),
        "Font size" => ("font_size", Double),
        "Icon size" => ("icon_size", Double),
        "Icon Size" if matches!(kind, Kind::Icon | Kind::ToggleIcon | Kind::IconButton) => ("icon_size", Double),
        "Size" if matches!(kind, Kind::Image | Kind::CircleImage) => ("width", Double),
        "Size" if matches!(kind, Kind::Icon | Kind::ToggleIcon | Kind::RatingBar) => ("icon_size", Double),
        "Corner radius" => ("radius", Double),
        "Elevation" => ("elevation", Double),
        "Border" | "Thickness" => ("border_width", Double),
        "Spacing" | "Items Spacing" => ("spacing", Double),
        "Min" | "Minimum" => ("min", Double),
        "Max" | "Maximum" | "Stars" => ("max", Double),
        "Progress" | "Rating" | "Start value" | "Start count" | "Initial Value" | "Initial Count" => ("value", Double),
        // FFPaginatedDataTableClass 0xd6eb40: "Number of Columns" (numColumnsValue) can be set from a variable.
        "Number of Columns" if kind == Kind::PaginatedDataTable => ("num_columns", Integer),
        "Columns" | "Rows" | "Length" | "Cross Axis Count" => ("columns", Integer),
        "Flex" => ("flex", Integer),
        "Item ratio" | "Aspect ratio" | "Child Aspect Ratio" => ("aspect", Double),
        "Color" | "Text Color" | "Icon Color" | "Active Color" | "Progress Color" | "Selected Color" | "Pen Color" | "Action color" => ("color", Color),
        "Fill Color" | "Tile Color" | "Background" | "Background Color" | "Track Color" | "Card color" => ("fill", Color),
        "Border Color" => ("border_color", Color),
        "Gradient to" | "Gradient To" => ("gradient_to", Color),
        _ => return None,
    })
}

#[cfg(test)]
fn compatible(expected: VarType, choice: &Choice) -> bool {
    !choice.is_list && (expected == choice.ty
        || (expected == VarType::Double && choice.ty == VarType::Integer)
        || (expected == VarType::String && matches!(choice.ty, VarType::ImagePath | VarType::Enum)))
}

/// The keys of the ⚙ buttons drawn on this thread (tests: `widgets::binding_keys` has each one a panel shows).
#[cfg(test)]
thread_local! { pub static SHOWN_KEYS: std::cell::RefCell<Vec<String>> = Default::default(); }
pub fn button_id(node: u64, key: &str) -> egui::Id { egui::Id::new(("set_from_variable", node, key)) }

/// The condition of "… Disable Options" (round13/switch/condition.png): a full-width box showing
/// the bound variable, or "Unset" in red while it has none; a click opens "Set from Variable"
/// (Type: Boolean) and the binding is kept under `key`.
pub fn condition_box(ui: &mut egui::Ui, id: u64, key: &str, bindings: &mut Bindings, choices: &[Choice]) {
    #[cfg(test)] SHOWN_KEYS.with(|s| s.borrow_mut().push(key.to_string()));
    let bound = bindings.get(key).cloned();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
    let edge = if response.hovered() { egui::Color32::from_rgb(0x45, 0x4D, 0x55) } else { egui::Color32::from_rgb(0x33, 0x3C, 0x43) };
    ui.painter().rect(rect, 8, egui::Color32::TRANSPARENT, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let (text, color) = match &bound {
        Some(b) => (format!("{} · {}", b.source.label(), b.name), crate::app::ACCENT_HI),
        None => ("Unset".to_string(), crate::right::UNSET_RED),
    };
    // « Unset » as the original's: #CB4D3B, 13, 12 in (28-button/07, 29-iconbutton/06); a variable's name as before.
    let (dx, size) = if bound.is_some() { (10.0, 13.5) } else { (12.0, 13.0) };
    ui.painter().text(rect.left_center() + egui::vec2(dx, 0.0), egui::Align2::LEFT_CENTER, &text, egui::FontId::proportional(size), color);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Disabled condition: {text}")));
    if bound.is_some() {
        let x = egui::Rect::from_center_size(rect.right_center() - egui::vec2(16.0, 0.0), egui::vec2(20.0, 20.0));
        let remove = ui.interact(x, egui::Id::new(("condition-remove", id, key)), egui::Sense::click());
        ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(15.0), crate::app::MUTED);
        if remove.on_hover_text("Remove Variable").clicked() { bindings.remove(key); return; }
    }
    let popup_frame = egui::Frame::popup(ui.style()).inner_margin(12).corner_radius(12);
    egui::Popup::menu(&response).frame(popup_frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        if response.clicked() {
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("variable_search_autofocus"), true));
        }
        variable_dialog_body(ui, id, key, popup_frame.total_margin(), |ui| {
            crate::variable_sources::picker(ui, VarType::Boolean, key, bindings, choices, VARIABLE_DIALOG_TITLE);
        });
    });
}

pub fn row(ui: &mut egui::Ui, label: &str, kind: Kind, id: u64, bindings: &mut Bindings, choices: &[Choice], add: impl FnOnce(&mut egui::Ui)) {
    use crate::app::MUTED;
    let Some((key, expected)) = field(kind, label) else {
        ui.vertical(|ui| { ui.label(egui::RichText::new(label).color(MUTED).size(12.5)); ui.horizontal_wrapped(add); });
        return;
    };
    row_keyed(ui, label, id, key, expected, bindings, choices, add);
}

/// "Label ⚙ …… [control]" on one row: the variable button after the label, the control on the right
/// (switch rows such as the list tiles' "Dense").
#[allow(clippy::too_many_arguments)]
pub fn row_inline(ui: &mut egui::Ui, label: &str, id: u64, key: &'static str, expected: VarType, bindings: &mut Bindings, choices: &[Choice], add: impl FnOnce(&mut egui::Ui)) {
    use crate::app::MUTED;
    ui.push_id(("property_binding_inline", id, key), |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).color(MUTED).size(12.5));
            variable_button(ui, label, id, key, expected, bindings, choices);
            if !bindings.contains_key(key) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
            }
        });
        // Set from a variable: FlutterFlow's chip under the label, in place of the switch.
        if let Some(binding) = bindings.get(key).cloned() {
            let chip = chip(ui, key, type_glyph(binding.ty.unwrap_or(expected), false), &describe(&binding), false);
            if chip.removed { bindings.remove(key); }
        }
    });
}

/// The orange "Set from variable" button and its picker (BuilderV2SetFromVariableIcon).
#[allow(clippy::too_many_arguments)]
pub fn variable_button(ui: &mut egui::Ui, label: &str, id: u64, key: &'static str, expected: VarType, bindings: &mut Bindings, choices: &[Choice]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(23.0, 21.0), egui::Sense::hover());
    variable_button_at(ui, rect, label, id, key, expected, bindings, choices);
}

/// The variable button drawn in `rect` (a section title's ⚙).
#[allow(clippy::too_many_arguments)]
pub fn variable_button_at(ui: &mut egui::Ui, rect: egui::Rect, label: &str, id: u64, key: &'static str, expected: VarType, bindings: &mut Bindings, choices: &[Choice]) {
    #[cfg(test)] SHOWN_KEYS.with(|s| s.borrow_mut().push(key.to_string()));
    let response = ui.interact(rect, button_id(id, key), egui::Sense::click());
    let orange = egui::Color32::from_rgb(221, 151, 109);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}",
        egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), orange);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Set from Variable: {label}")));
    // No tooltip on ⚙: the original shows none (04-appbar/10-hover-variable-couleur).
    variable_popup(ui, &response, id, key, expected, bindings, choices);
}

/// The « Set Variable » dialog of a ⚙, opened by a click on `response` (a box standing for the ⚙: Marker Documents).
#[allow(clippy::too_many_arguments)]
pub fn variable_popup(ui: &mut egui::Ui, response: &egui::Response, id: u64, key: &'static str, expected: VarType, bindings: &mut Bindings, choices: &[Choice]) {
    let popup_frame = egui::Frame::popup(ui.style()).inner_margin(12).corner_radius(12);
    // Beside the panel, to its left (orig/06-animations/18).
    let gap = (response.rect.left() - ui.clip_rect().left() + 6.0).max(4.0);
    // Its top 67 above the button (orig/06-animations/18: title at 459 for a button at 507); 49 above an Uploaded File's
    // box (25-image/14: the menu's top at 507 for the box at 556).
    let anchor = response.rect.translate(egui::vec2(0.0, if key == "uploaded_file" { -49.0 } else { -67.0 }));
    egui::Popup::menu(response).anchor(egui::PopupAnchor::ParentRect(anchor)).frame(popup_frame).align(egui::RectAlign::LEFT_START).gap(gap).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        if response.clicked() { ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("variable_search_autofocus"), true)); }
        variable_dialog_body(ui, id, key, popup_frame.total_margin(), |ui| {
            crate::variable_sources::picker(ui, expected, key, bindings, choices, VARIABLE_DIALOG_TITLE);
        });
    });
}

/// A property row shown as `label` whose value can be set from a variable kept under `key` (the
/// list tiles' Subtitle shows "Text" like the Title but binds "label").
#[allow(clippy::too_many_arguments)]
pub fn row_keyed(ui: &mut egui::Ui, label: &str, id: u64, key: &'static str, expected: VarType, bindings: &mut Bindings, choices: &[Choice], add: impl FnOnce(&mut egui::Ui)) {
    #[cfg(test)] SHOWN_KEYS.with(|s| s.borrow_mut().push(key.to_string()));
    use crate::app::MUTED;
    ui.push_id(("property_binding", id, key), |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // A label too long for its half column ("Inactive Thumb Color ⚙") is set a little
                // smaller instead of widening the panel.
                let text_w = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(12.5), MUTED).size().x;
                let room = ui.available_width() - 22.0;
                let size = if text_w > room && text_w > 0.0 { (12.5 * room / text_w).clamp(10.5, 12.5) } else { 12.5 };
                ui.label(egui::RichText::new(label).color(MUTED).size(size));
                let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 21.0), egui::Sense::hover());
                let response = ui.interact(rect, button_id(id, key), egui::Sense::click());
                let orange = egui::Color32::from_rgb(221, 151, 109);
                // BuilderV2SetFromVariableIcon (0x2540858): NewFFIcons 0xe986 (_glyph 0x2540948).
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}",
                    egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), orange);
                response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Set from Variable: {label}")));
                // No tooltip on ⚙: the original shows none (04-appbar/10-hover-variable-couleur).
    let response = response;
                let popup_frame = egui::Frame::popup(ui.style()).inner_margin(12).corner_radius(12);
                let gap = (response.rect.left() - ui.clip_rect().left() + 6.0).max(4.0);
                let anchor = response.rect.translate(egui::vec2(0.0, -67.0));
                egui::Popup::menu(&response)
                    .anchor(egui::PopupAnchor::ParentRect(anchor))
                    .frame(popup_frame)
                    .align(egui::RectAlign::LEFT_START).gap(gap)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    if response.clicked() {
                        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("variable_search_autofocus"), true));
                    }
                    variable_dialog_body(ui, id, key, popup_frame.total_margin(), |ui| {
                        crate::variable_sources::picker(ui, expected, key, bindings, choices, VARIABLE_DIALOG_TITLE);
                    });
                });
            });
            if let Some(binding) = bindings.get(key).cloned() {
                // FlutterFlow's chip: the value's type, its description (07-…-switch: « Is Light Mode »).
                let chip = chip(ui, key, type_glyph(binding.ty.unwrap_or(expected), false), &describe(&binding), false);
                if chip.removed { bindings.remove(key); }
            } else { ui.horizontal_wrapped(add); }
        });
    });
}

impl Binding {
    pub fn dart(&self, project: &Project) -> std::string::String {
        crate::variable_sources::dart(self, project)

    }
}

#[cfg(test)]
pub fn resolve(props: &WidgetProps, rt: &Runtime) -> WidgetProps { resolve_in(props, None, rt, egui::Vec2::ZERO, false) }

pub fn resolve_in(props: &WidgetProps, project: Option<&Project>, rt: &Runtime, viewport: egui::Vec2, dark: bool) -> WidgetProps {
    if props.bindings.is_empty() { return props.clone(); }
    let mut resolved = props.clone();
    resolved.data_table_mut().columns_dynamic = props.bindings.contains_key("num_columns");
    for (key, binding) in &props.bindings {
        let Some(value) = crate::variable_sources::evaluate(binding, project, rt, viewport, dark) else { continue; };
        // A variable's label ("[userCredits]", the editor's stand-in for a value passed in) or an
        // empty value gives way to the widget's own default, as the original shows it and its
        // generated valueOrDefault(widget.x, 'voiceName') does (VocoStar CardVocalList).
        let value = match props.spec.get(&format!("builder_{key}")) {
            Some(own) if value.is_empty() || (value.starts_with('[') && value.ends_with(']')) => own.clone(),
            _ => value,
        };
        match key.as_str() {
            "text" => *resolved.text_mut() = value.into(), "label" => *resolved.label_mut() = value.into(),
            "hint" => *resolved.hint_mut() = value.into(), "image_path" => *resolved.image_path_mut() = value.into(),
            // A ChatPreview's Time (crate::widgets::chat::time).
            "chat_time" => { resolved.spec.insert("time".into(), value); }
            "icon" => if !value.trim().is_empty() { *resolved.icon_mut() = value.into() },
            "visible" | "checked" | "flex_horizontal" => if let Ok(value) = value.parse::<bool>() {
                match key.as_str() { "visible" => resolved.visible = value, "checked" => *resolved.checked_mut() = value, _ => *resolved.flex_horizontal_mut() = value }
            },
            "color" | "fill" | "border_color" | "gradient_to" => {
                let hex = value.trim().trim_start_matches('#').trim_start_matches("0x");
                if matches!(hex.len(), 6 | 8) {
                    if let Ok(v) = u32::from_str_radix(hex, 16) {
                        let color = ColorRef::Custom([(v >> 16) as u8, (v >> 8) as u8, v as u8, if hex.len() == 8 { (v >> 24) as u8 } else { 255 }]);
                        match key.as_str() { "color" => *resolved.color_mut() = color, "fill" => *resolved.fill_mut() = color, "border_color" => *resolved.border_color_mut() = color, _ => *resolved.gradient_to_mut() = color }
                    }
                }
            }
            _ => if let Ok(value) = value.parse::<f32>() {
                if !value.is_finite() { continue; }
                let value = if matches!(key.as_str(), "min" | "max" | "value") { value } else { value.max(0.0) };
                match key.as_str() {
                    "width" => { resolved.width = value; resolved.width_mode = SizeMode::Fixed; }
                    "height" => { resolved.height = value; resolved.height_mode = SizeMode::Fixed; }
                    "font_size" => *resolved.font_size_mut() = value, "icon_size" => *resolved.icon_size_mut() = value,
                    "radius" => *resolved.radius_mut() = value, "elevation" => *resolved.elevation_mut() = value,
                    "border_width" => *resolved.border_width_mut() = value, "spacing" => *resolved.spacing_mut() = value,
                    "min" => *resolved.min_mut() = value, "max" => *resolved.max_mut() = value,
                    "value" => *resolved.value_mut() = value, "aspect" => *resolved.aspect_mut() = value.max(0.01),
                    "columns" => *resolved.columns_mut() = (value as u32).max(1), "flex" => resolved.flex = value as u32,
                    "num_columns" => resolved.data_table_mut().variable_columns = Some(value as u32),
                    _ => {}
                }
            }
        }
    }
    resolved.bindings.clear();
    resolved
}

pub fn dart_value(project: &Project, props: &WidgetProps, key: &str) -> Option<String> {
    props.bindings.get(key).map(|b| b.dart(project))
}

/// The variable a binding reads when the project declares it (app state, constants, design tokens, page and component
/// state and parameters): its type, whether it's a list, its data type. None for another source or a missing one.
pub fn declared<'a>(project: &'a Project, b: &Binding) -> Option<&'a Variable> {
    fn find<'a>(mut vars: impl Iterator<Item = &'a Variable>, name: &str) -> Option<&'a Variable> { vars.find(|v| v.name == name) }
    match b.source {
        Source::AppState => find(project.app_state.iter(), &b.name),
        Source::Constant => find(project.constants.iter(), &b.name),
        Source::DesignToken => find(project.design_tokens.iter(), &b.name),
        Source::PageState => find(project.pages.iter().filter(|pg| b.page.is_none_or(|id| pg.id == id)).flat_map(|pg| &pg.state), &b.name),
        Source::PageParameter => find(project.pages.iter().filter(|pg| b.page.is_none_or(|id| pg.id == id)).flat_map(|pg| &pg.params), &b.name),
        Source::ComponentState => find(project.components.iter().flat_map(|c| &c.root.inspector.component_state), &b.name),
        Source::ComponentParameter => find(project.components.iter().filter(|c| b.page.is_none_or(|id| c.id == id)).flat_map(|c| &c.root.inspector.component_parameters), &b.name),
        _ => None,
    }
}

pub struct Number<T> { value: T, expression: Option<String> }
impl<T: std::fmt::Display> std::fmt::Display for Number<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.expression { Some(expr) => f.write_str(expr), None => self.value.fmt(f) }
    }
}
pub fn number<T: std::fmt::Display>(project: &Project, props: &WidgetProps, key: &str, value: T) -> Number<T> {
    let expression = dart_value(project, props, key).map(|s| if matches!(key, "columns" | "flex" | "num_columns") { format!("({s}).toInt()") } else { format!("({s}).toDouble()") });
    Number { value, expression }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{FlowApp, LeftTab};
    use crate::audit::ui_test::{click, frame};

    fn bind(source: Source, name: &str) -> Binding { Binding::new(source, name) }

    #[test]
    fn variable_picker_drag_uses_original_vertical_bounds_and_start_snapshot() {
        let start = VariableDialogDrag { height: 480.0, pointer_y: 600.0 };
        assert_eq!(start.height(700.0, 800.0), 580.0);
        assert_eq!(start.height(800.0, 800.0), 680.0);
        assert_eq!(start.height(1400.0, 800.0), 800.0);
        assert_eq!(start.height(100.0, 800.0), 260.0);
        assert_eq!(start.height(1200.0, 586.0), 586.0);
        assert_eq!(start.height(600.0, 800.0), 480.0);
    }

    #[test]
    fn variable_picker_native_drag_changes_height_without_changing_width() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Vertical variable dialog");
        let button = Node::new(Kind::Button);
        let id = button.id;
        project.pages[0].root.children.push(button);
        let original = project.clone();
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.prop_query = "width".into();
        let size = [1600.0, 1000.0];
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let pos = ctx.read_response(button_id(id, "width")).unwrap().rect.center();
        crate::audit::ui_test::click_at(&ctx, &mut app, size, pos);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let rect_id = egui::Id::new(("variable_dialog_rect", id, "width"));
        let grip_id = egui::Id::new(("variable_dialog_grip", id, "width"));
        let before = ctx.data(|d| d.get_temp::<egui::Rect>(rect_id)).unwrap();
        assert_eq!(before.width(), 310.0);
        assert_eq!(before.height(), 480.0);
        let start = ctx.data(|d| d.get_temp::<egui::Rect>(grip_id)).unwrap().center();
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), egui::Event::PointerButton {
            pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        let end = start + egui::vec2(-90.0, 150.0);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(end)]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerButton {
            pos: end, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let after = ctx.data(|d| d.get_temp::<egui::Rect>(rect_id)).unwrap();
        assert_eq!(after.width(), before.width());
        assert_eq!(after.height(), 630.0);
        assert_eq!(app.project, original);
    }

    #[test]
    fn property_menu_binds_renders_exports_and_removes_a_variable() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Bindings");
        project.app_state.push(Variable::new("buttonCaption", VarType::String, "Dynamic caption"));
        let button = Node::new(Kind::Button);
        let id = button.id;
        project.pages[0].root.children.push(button);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.prop_query = "Button Text".into();
        let size = [1600.0, 1000.0];
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let pos = ctx.read_response(button_id(id, "text")).unwrap().rect.center();
        crate::audit::ui_test::click_at(&ctx, &mut app, size, pos);
        click(&ctx, &mut app, size, "App State");
        click(&ctx, &mut app, size, "buttonCaption");
        assert_eq!(app.selected_node().unwrap().props.bindings.get("text"), Some(&bind(Source::AppState, "buttonCaption")));
        frame(&ctx, &mut app, size, vec![]);
        // The button's text on the canvas (SkParagraph, painted as a texture).
        assert!(crate::layout::paint::painted_texts(&ctx).iter().any(|(t, _)| t == "Dynamic caption"));
        let restored: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(restored.pages[0].root.children[0].props.bindings, app.selected_node().unwrap().props.bindings);
        let dart = crate::codegen::page_file(&restored, &restored.pages[0]).text;
        assert!(dart.contains("child: Text(buttonCaption"), "{dart}");
        // The variable shows as FlutterFlow's chip, its × while hovered takes it out.
        let output = frame(&ctx, &mut app, size, vec![]);
        let chip = output.shapes.iter().find_map(|s| match &s.shape { egui::Shape::Text(t) if t.galley.job.text == "buttonCaption" => Some(t.pos + t.galley.size() / 2.0), _ => None }).expect("the chip");
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(chip)]);
        click(&ctx, &mut app, size, "\u{e1b2}");
        assert!(app.selected_node().unwrap().props.bindings.is_empty());
    }

    #[test]
    fn typed_bindings_keep_scopes_and_fallbacks_separate() {
        let mut rt = Runtime::default();
        rt.app_state.insert("title".into(), "App title".into());
        rt.page_state.insert("title".into(), "Page title".into());
        rt.app_state.insert("width".into(), "240".into());
        rt.app_state.insert("color".into(), "#FF112233".into());
        rt.app_state.insert("shown".into(), "false".into());
        let mut props = WidgetProps::default();
        for (key, source, name) in [("text", Source::PageState, "title"), ("label", Source::AppState, "title"),
            ("width", Source::AppState, "width"), ("fill", Source::AppState, "color"), ("visible", Source::AppState, "shown")] {
            props.bindings.insert(key.into(), bind(source, name));
        }
        let resolved = resolve(&props, &rt);
        assert_eq!(resolved.text(), "Page title"); assert_eq!(resolved.label(), "App title");
        assert_eq!(resolved.width, 240.0); assert_eq!(resolved.width_mode, SizeMode::Fixed);
        assert_eq!(*resolved.fill(), ColorRef::Custom([17, 34, 51, 255])); assert!(!resolved.visible);
        rt.app_state.insert("width".into(), "NaN".into());
        assert_eq!(resolve(&props, &rt).width, props.width);
        let mut list = Choice::new(Source::AppState, "items", VarType::String); list.is_list = true;
        assert!(!compatible(VarType::String, &list));
    }

    #[test]
    fn exported_bindings_use_typed_expressions_and_page_parameters() {
        let mut project = Project::blank("Export bindings");
        project.app_state.extend([Variable::new("buttonWidth", VarType::Double, "240"), Variable::new("tint", VarType::Color, "#112233"), Variable::new("shown", VarType::Boolean, "true")]);
        project.pages[0].params.push(Variable::new("caption", VarType::String, "Default caption"));
        project.pages[0].state.push(Variable::new("localCaption", VarType::String, "Local"));
        let mut button = Node::new(Kind::Button);
        for (key, source, name) in [("text", Source::PageParameter, "caption"), ("width", Source::AppState, "buttonWidth"), ("fill", Source::AppState, "tint"), ("visible", Source::AppState, "shown")] {
            button.props.bindings.insert(key.into(), bind(source, name));
        }
        project.pages[0].root.children.push(button);
        let dart = crate::codegen::widgets_page_file(&project, &project.pages[0]).text;
        for expected in ["this.caption", "final String? caption", "widget.caption ?? 'Default caption'", "SizedBox(width: (buttonWidth).toDouble()", "backgroundColor: tint", "context.select<AppState, bool>((s) => s.shown)"] { assert!(dart.contains(expected), "Missing {expected}: {dart}"); }
        // Layout widgets have no native width parameter; the binding must still
        // reach Flutter through the common size wrapper.
        project.pages[0].root.props.bindings.insert("width".into(), bind(Source::AppState, "buttonWidth"));
        let dart = crate::codegen::page_file(&project, &project.pages[0]).text;
        assert!(dart.contains("SizedBox(width: (buttonWidth).toDouble(), height: null, child:"));
        project.constants.push(Variable::new("brandTint", VarType::Color, "#112233"));
        assert!(crate::codegen::app_state_file(&project).text.contains("Color get brandTint => Color(0xFF112233)"));
    }

    #[test]
    fn palette_matches_original_constructor_lists() {
        let reference: serde_json::Value = serde_json::from_str(include_str!(
            "../evidence/widget-catalog-alignment/catalog-reference.json")).unwrap();
        let unavailable = reference["unavailable"].as_array().unwrap();
        let expected: Vec<_> = reference["sections"].as_array().unwrap().iter()
            .filter(|section| section["name"] != "Page Elements")
            .map(|section| {
                let kinds: Vec<Kind> = section["widgets"].as_array().unwrap().iter()
                    .filter(|widget| !unavailable.contains(&widget["class"]))
                    .map(|widget| {
                        let name = widget["class"].as_str().unwrap();
                        let name = reference["aliases"][name].as_str().unwrap_or(name);
                        serde_json::from_value(serde_json::Value::String(name.into())).unwrap()
                    }).collect();
                (section["name"].as_str().unwrap(), kinds)
            }).collect();
        let actual: Vec<_> = PALETTE.iter().map(|section|
            (section.name, section.kinds.to_vec())).collect();
        assert_eq!(actual, expected,
            "Only implemented widgets from the original palette belong in each section");
    }

    #[test]
    fn palette_uses_original_names_and_categories() {
        assert_eq!(Kind::ConditionalBuilder.label(), "ConditionalBuilder");
        // The Form's tile reads « Form Validation », the widget « Form » (17-form-validation/01-ajout).
        assert_eq!((Kind::Form.label(), crate::model::palette_label(Kind::Form)), ("Form", "Form Validation"));
        assert!(!PALETTE.iter().any(|c| matches!(c.name, "Media & Maps" | "Chat & AI")));
        let kinds: std::collections::HashSet<_> = PALETTE.iter().flat_map(|c| c.kinds.iter()).collect();
        assert_eq!(kinds.len(), palette_widget_count(""));
        let reference: serde_json::Value = serde_json::from_str(include_str!(
            "../evidence/widget-catalog-alignment/catalog-reference.json")).unwrap();
        assert_eq!(kinds.len(), reference["original_unique_widget_count"].as_u64().unwrap() as usize
            - reference["unavailable"].as_array().unwrap().len());
        // The paginated table's tile reads "DataTable" (panels/01-palette/18-list-scroll-*).
        // The original's fuzzy scorer (palette_search::named_score, threshold 2.0) also keeps near
        // names: "text" finds Text, TextField and RichText first, then fainter matches (aliases included: model::PALETTE_ALIASES).
        assert_eq!(palette_widget_count(" datatable "), 2);
        assert_eq!(palette_widget_count("Form Validation"), 1);
        assert_eq!(palette_widget_count("text"), 15);
        for name in ["HtmlView", "DataTable", "PlaceholderWidget", "ChatPage", "ChatPreview"] {
            let kind: Kind = serde_json::from_value(serde_json::Value::String(name.into())).unwrap();
            assert!(!kinds.contains(&kind), "Legacy {name} must stay readable without being advertised");
        }
        assert_eq!(PAGE_ELEMENTS, ["AppBar", "FloatingActionButton", "Drawer", "End Drawer"]);
    }
}
