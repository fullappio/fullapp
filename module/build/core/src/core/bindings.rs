//! Typed property bindings. The inspector follows FlutterFlow's Set from Variable menu.
use crate::core::model::*;

pub use crate::core::model::bindings::*;



/// The orange of a value set from a variable in FlutterFlow's panel (its chip's text, 04-…-rightpanel.png).
pub const CHIP_ORANGE: ecolor::Color32 = ecolor::Color32::from_rgb(223, 137, 89);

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
        VarType::Action => crate::studio::LUCIDE_ZAP,
        _ => '\u{e36a}',
    }
}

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
pub const VARIABLE_DIALOG_TITLE: &str = "Set Variable";
pub const VARIABLE_DIALOG_WIDTH: f32 = 310.0;
pub const VARIABLE_DIALOG_MIN_HEIGHT: f32 = 260.0;
pub const VARIABLE_DIALOG_MAX_HEIGHT: f32 = 800.0;
pub const VARIABLE_DIALOG_INITIAL_HEIGHT: f32 = 480.0; // Size at PP+0x164988.
pub const VARIABLE_DIALOG_GRIP_HEIGHT: f32 = 20.0; // Modern chrome, 0x20e8000.

#[derive(Clone, Copy)]
pub struct VariableDialogDrag { pub height: f32, pub pointer_y: f32 }

impl VariableDialogDrag {
    // Bottom bar branch of original 0x20e85d0: direction +1, absolute pointer Y.
    pub fn height(self, pointer_y: f32, maximum: f32) -> f32 {
        (self.height + pointer_y - self.pointer_y)
            .max(VARIABLE_DIALOG_MIN_HEIGHT).min(maximum)
    }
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
    crate::editor::data::variable_sources::extend_choices(project, page.map(|p| &p.root), &mut result);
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

#[cfg(any(test, feature = "test-support"))]
pub fn compatible(expected: VarType, choice: &Choice) -> bool {
    !choice.is_list && (expected == choice.ty
        || (expected == VarType::Double && choice.ty == VarType::Integer)
        || (expected == VarType::String && matches!(choice.ty, VarType::ImagePath | VarType::Enum)))
}

/// The keys of the ⚙ buttons drawn on this thread (tests: `widgets::binding_keys` has each one a panel shows).
#[cfg(any(test, feature = "test-support"))]
thread_local! { pub static SHOWN_KEYS: std::cell::RefCell<Vec<String>> = Default::default(); }

pub trait BindingDart {
    fn dart(&self, project: &Project) -> std::string::String;
}

impl BindingDart for Binding {
    fn dart(&self, project: &Project) -> std::string::String {
        crate::editor::data::variable_sources::dart(self, project)
    }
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

pub struct Number<T> { pub value: T, pub expression: Option<String> }
impl<T: std::fmt::Display> std::fmt::Display for Number<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.expression { Some(expr) => f.write_str(expr), None => self.value.fmt(f) }
    }
}
pub fn number<T: std::fmt::Display>(project: &Project, props: &WidgetProps, key: &str, value: T) -> Number<T> {
    let expression = dart_value(project, props, key).map(|s| if matches!(key, "columns" | "flex" | "num_columns") { format!("({s}).toInt()") } else { format!("({s}).toDouble()") });
    Number { value, expression }
}
