//! The widget registry (PLAN_MIGRATION.md, phase 3): each widget described in one module (its props, rules and
//! code), and everything else (the agent's view and schema, the generator, the checks) read from there. Text was the
//! pilot; Divider, VerticalDivider, Spacer, Wrap, Stack, Container, Row, Column and Flex followed (phase 4, family 1),
//! then Icon, IconButton, ToggleIcon, Badge, Image, CircleImage, Button, Card, RichText and its RichTextSpan children (family 2),
//! then Checkbox, CheckboxListTile, Switch, SwitchListTile, DropDown, RadioButton, ChoiceChips, CheckboxGroup,
//! TextField, Slider, RatingBar, CountController, PinCode, CreditCardForm and Signature (family 3), then ListTile,
//! SlidableListTile and its SlidableActionWidget children, ListView, GridView, StaggeredView, PaginatedDataTable and its
//! DataTableHeader children and DataTable (family 4), then TabBar and its Tab children, PageView, Carousel, Expandable and
//! StickyHeader (family 5), then ProgressBar, Timer, Tooltip, AspectRatio, Blur and Transform (family 6, group A), Form,
//! ConditionalBuilder, MouseRegion, Draggable, DragTarget, SwipeableStack and FlippableCard (group B), Markdown, HtmlView,
//! Barcode, LottieAnimation and RiveAnimation (group C), VideoPlayer, AudioPlayer, YoutubePlayer, MediaDisplay, WebView
//! and PdfViewer (group D), GoogleMap, StaticMap, PlacePicker, LanguageSelector and Calendar (group E), Chart (group F),
//! MuxBroadcast, AdBanner, ChatPage, GenUIChat and ChatPreview (group G), then ShaderWrapper and ShaderFill (family 7, group
//! A), ComponentRef, CustomWidget, ChildSlot and PlaceholderWidget (group B): every widget kind. Their canvas drawing
//! still lives in render.rs (phase 5).
//!
//! A widget's values are kept in `model::WidgetProps` (crate::model::props): the fields every widget has, then its
//! kind's own values, read and written by typed accessors (`p.text()`, `p.text_mut()`). The registry says which of
//! those a kind keeps (`own_fields`); each prop here says how to read and write them, under the name the agent uses
//! (Flutter's argument name where there is one).

pub mod animation;
pub mod aspect_ratio;
pub mod audio_player;
pub mod badge;
pub mod barcode;
pub mod barcode_codes;
pub mod blur;
pub mod button;
pub mod calendar;
pub mod card;
pub mod chart;
pub mod chat;
pub mod carousel;
pub mod checkbox;
pub mod checkbox_group;
pub mod child_slot;
pub mod choice_chips;
pub mod code;
pub mod component_ref;
pub mod conditional_builder;
pub mod container;
pub mod count_controller;
pub mod credit_card_form;
pub mod custom_widget;
pub mod dart_helpers;
pub mod data_table;
pub mod divider;
pub mod drag_target;
pub mod draggable;
pub mod drop_down;
pub mod embed;
pub mod expandable;
pub mod flex;
pub mod flippable_card;
pub mod form;
pub mod google_map;
pub mod grid_view;
pub mod icon;
pub mod icon_button;
pub mod image;
pub mod language_selector;
pub mod list_tile;
pub mod list_view;
pub mod markdown;
pub mod mouse_region;
pub mod options;
pub mod pdf_viewer;
pub mod page_view;
pub mod panel;
pub mod pin_code;
pub mod place_picker;
pub mod platform_paint;
pub mod placeholder_widget;
pub mod progress_bar;
pub mod radio_button;
pub mod rating_bar;
pub mod rich_text;
pub mod rules;
pub mod shader;
pub mod signature;
pub mod slidable_list_tile;
pub mod slider;
pub mod spacer;
pub mod stack;
pub mod staggered_view;
pub mod static_map;
pub mod sticky_header;
pub mod swipeable_stack;
pub mod support;
pub mod switch;
pub mod tab_bar;
pub mod text;
pub mod text_field;
pub mod timer;
pub mod toggle;
pub mod toggle_icon;
pub mod tooltip;
pub mod transform;
pub mod value;
pub mod vertical_divider;
pub mod video_player;
pub mod web_view;
pub mod wrap;
pub mod youtube_player;

#[cfg(test)]
mod export_tests;
#[cfg(test)]
mod stored_tests;
#[cfg(test)]
mod prop_roundtrip_tests;

use crate::model::{ColorRef, Kind, Node, Project, WidgetProps};
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropType {
    Text,
    Number,
    Integer,
    Bool,
    /// A theme colour name ("Primary"), "#RRGGBB" / "#AARRGGBB", or null for none.
    Color,
    Choice(&'static [&'static str]),
    /// A JSON object or list, shaped as `help` says.
    Object,
}

pub struct PropSpec {
    /// The name the agent reads and writes: Flutter's argument name where there is one.
    pub name: &'static str,
    /// The label of its row in the properties panel.
    pub label: &'static str,
    pub ty: PropType,
    /// Null is allowed (the prop is then unset).
    pub optional: bool,
    pub help: &'static str,
    /// The ⚙ binding key that can set it from a variable.
    pub binding: Option<&'static str>,
    /// The `WidgetProps` fields it is stored in (serialized names, nested with '.'), so the agent's view shows the prop
    /// instead of them. A field ending in "@*" stands for each numbered entry (`field_covers`: a Chart's series).
    pub fields: &'static [&'static str],
    pub get: fn(&WidgetProps) -> Value,
    pub set: fn(&mut WidgetProps, Value) -> Result<(), String>,
}

/// What a widget's `code()` gives the generator (crate::codegen::Gen::node writes it inside the common wrappers).
pub enum Code {
    /// The widget as a call of the code tree (crate::dart).
    Call(crate::dart::Call),
    /// One line written as it is (a missing definition, a component's Child Widget parameter).
    Line(String),
    /// Already written by `code()` (a page slot writes its child), or nothing to write (a slidable action, written by
    /// its tile).
    Written,
}

/// A widget's code at the indentation `ind`: built as a tree (`Code::Call`), the children written by the generator.
pub type CodeFn = fn(&mut crate::codegen::Gen, &Node, usize) -> Code;

pub struct WidgetSpec {
    pub kind: Kind,
    /// Its code: the only way the export writes a widget (`Gen::node` adds the common wrappers around it).
    pub code: CodeFn,
    /// Its spec rows (crate::widget_specs::R), drawn by `right::spec_ui`, values kept in `WidgetProps::spec`; empty for a
    /// widget drawn by its own panel rows.
    pub rows: &'static [crate::widget_specs::R],
    /// The title of its spec rows' section, when it differs from "<Kind> Properties".
    pub title: Option<&'static str>,
    /// The packages its code needs (names in crate::codegen::pubspec's list), added to the pubspec only when the
    /// project uses the widget.
    pub packages: &'static [&'static str],
    /// Stored fields of `WidgetProps` its code reads besides those of its props and spec rows (`own_fields`): top-level
    /// names (`image_seed`), or spec entries (`spec.outer_padding`).
    pub stored: &'static [&'static str],
    pub description: &'static str,
    pub props: &'static [PropSpec],
    /// Problems of one widget of this kind: (severity 2 error / 1 warning, message).
    pub rules: fn(&Project, &Node) -> Vec<(u8, String)>,
    /// The rows of its properties section, in order (crate::widgets::panel).
    pub panel: &'static [panel::Row],
    /// The sections drawn after its own (IconButton's Icon Properties…), in order.
    pub sections: &'static [panel::Section],
    /// Its lowering into the exact layout engine's boxes (docs/phase5/conception_mise_en_page.md § 3.5), read next
    /// to `code()`: `None` for a kind only its parent builds (a RichText's spans, a TabBar's tabs, a SlidableListTile's
    /// actions), a `SizedBox.shrink` on its own.
    pub build: Option<crate::layout::BuildFn>,
}

/// Every widget in the registry.
pub static ALL: [&WidgetSpec; 91] = [
    &text::SPEC, &divider::SPEC, &vertical_divider::SPEC, &spacer::SPEC, &wrap::SPEC, &stack::SPEC, &container::SPEC, &flex::ROW, &flex::COLUMN, &flex::FLEX, &icon::SPEC, &icon_button::SPEC, &toggle_icon::SPEC, &badge::SPEC, &image::SPEC, &image::CIRCLE, &button::SPEC, &card::SPEC, &rich_text::SPEC, &rich_text::SPAN, &checkbox::SPEC, &checkbox::LIST_TILE, &switch::SPEC, &switch::LIST_TILE,
    &drop_down::SPEC, &radio_button::SPEC, &choice_chips::SPEC, &checkbox_group::SPEC, &text_field::SPEC, &slider::SPEC, &rating_bar::SPEC, &count_controller::SPEC, &pin_code::SPEC, &credit_card_form::SPEC, &signature::SPEC,
    &list_tile::SPEC, &slidable_list_tile::SPEC, &slidable_list_tile::ACTION, &list_view::SPEC, &grid_view::SPEC, &staggered_view::SPEC,
    &data_table::SPEC, &data_table::HEADER, &data_table::DATA_TABLE,
    &tab_bar::SPEC, &tab_bar::TAB, &page_view::SPEC, &carousel::SPEC, &expandable::SPEC, &sticky_header::SPEC,
    &progress_bar::SPEC, &timer::SPEC, &tooltip::SPEC, &aspect_ratio::SPEC, &blur::SPEC, &transform::SPEC,
    &form::SPEC, &conditional_builder::SPEC, &mouse_region::SPEC, &draggable::SPEC, &drag_target::SPEC, &swipeable_stack::SPEC, &flippable_card::SPEC,
    &markdown::SPEC, &markdown::HTML, &barcode::SPEC, &animation::LOTTIE, &animation::RIVE,
    &video_player::SPEC, &audio_player::SPEC, &youtube_player::SPEC, &video_player::MEDIA, &web_view::SPEC, &pdf_viewer::SPEC,
    &google_map::SPEC, &static_map::SPEC, &place_picker::SPEC, &language_selector::SPEC, &calendar::SPEC,
    &chart::SPEC,
    &embed::MUX, &embed::AD_BANNER, &chat::CHAT_PAGE, &chat::GEN_UI_CHAT, &chat::PREVIEW,
    &shader::WRAPPER, &shader::FILL, &component_ref::SPEC, &custom_widget::SPEC, &child_slot::SPEC, &placeholder_widget::SPEC,
];

/// A part a widget draws itself in the exact canvas (`layout::build::Special::Paint`, conception § 3.7): its
/// `paint` with the rectangle the layout gave the part's box.
pub fn paint_part(r: &mut crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    match n.kind {
        Kind::ListTile | Kind::SlidableListTile => list_tile::paint(r, n, part, rect),
        Kind::Checkbox | Kind::CheckboxListTile => checkbox::paint(r, n, part, rect),
        Kind::Switch | Kind::SwitchListTile => switch::paint(r, n, part, rect),
        Kind::RadioButton => radio_button::paint(r, n, part, rect),
        Kind::Slider => slider::paint(r, n, part, rect),
        Kind::RatingBar => rating_bar::paint(r, n, part, rect),
        Kind::CountController => count_controller::paint(r, n, part, rect),
        Kind::CheckboxGroup => checkbox_group::paint(r, n, part, rect),
        Kind::DropDown => drop_down::paint(r, n, part, rect),
        Kind::PinCode => pin_code::paint(r, n, part, rect),
        Kind::Signature => signature::paint(r, n, part, rect),
        Kind::CustomWidget | Kind::ComponentRef | Kind::ChildSlot | Kind::ConditionalBuilder | Kind::LottieAnimation | Kind::MediaDisplay
        | Kind::ShaderFill | Kind::YoutubePlayer | Kind::VideoPlayer | Kind::WebView | Kind::PdfViewer | Kind::GoogleMap | Kind::StaticMap => {
            platform_paint::paint(r, n, part, rect)
        }
        _ => {}
    }
}

pub fn spec(kind: Kind) -> Option<&'static WidgetSpec> {
    ALL.iter().copied().find(|s| s.kind == kind)
}

/// A new widget of the kind, to compare the agent's view with and to complete what the agent left out. Node::new
/// gives each new photo a varying seed (model::default_photo); here the seed is fixed. Otherwise a stored photo that
/// happened to have the template's seed was left out of the agent's view and came back as another photo.
pub fn template(kind: Kind) -> Node {
    fn fix(v: &mut Value) {
        match v {
            Value::String(s) if s.strip_prefix("https://picsum.photos/seed/").and_then(|r| r.strip_suffix("/600")).is_some_and(|n| n.parse::<u64>().is_ok()) => {
                *s = TEMPLATE_PHOTO.into();
            }
            Value::Object(o) => o.values_mut().for_each(fix),
            Value::Array(a) => a.iter_mut().for_each(fix),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(Node::new(kind)).unwrap_or_default();
    fix(&mut v);
    serde_json::from_value(v).unwrap_or_else(|_| Node::new(kind))
}

const TEMPLATE_PHOTO: &str = "https://picsum.photos/seed/0/600";

/// The axes (width, height) whose ⚙ variable the widget's own code writes (`Gen::dimension` / `Gen::number` on the
/// "width" / "height" binding): the common SizedBox around a widget (`Gen::node_inner`) leaves them out, else the
/// size came twice. A ProgressBar's "height" is its Thickness, an IconButton's "width" its Button Size, a
/// CircleImage's its Diameter, a RadioButton's "width" / "height" each option's size (not the widget's). A StaticMap
/// writes its size twice on purpose: the Image's and the picture's in the URL.
pub fn own_bound_size(kind: Kind) -> (bool, bool) {
    match kind {
        Kind::Container | Kind::Button | Kind::Image | Kind::PageView | Kind::Carousel | Kind::CountController | Kind::GoogleMap
        | Kind::LanguageSelector | Kind::PdfViewer | Kind::CustomWidget | Kind::Signature | Kind::RadioButton | Kind::Expandable
        | Kind::FlippableCard | Kind::StaticMap | Kind::AdBanner | Kind::ShaderFill | Kind::VideoPlayer | Kind::YoutubePlayer
        | Kind::WebView | Kind::MediaDisplay => (true, true),
        Kind::Slider | Kind::DropDown | Kind::IconButton | Kind::CircleImage => (true, false),
        Kind::Divider | Kind::VerticalDivider | Kind::ProgressBar | Kind::DragTarget | Kind::MuxBroadcast | Kind::SwipeableStack => (false, true),
        _ => (false, false),
    }
}

/// The stored fields of `WidgetProps` every widget has (its plain fields): read by the common wrappers (`Gen::node`, `layout::wrap`), the
/// common sections of the panel and the canvas's size.
pub const COMMON_FIELDS: &[&str] = &["bindings", "widget_theme", "width_mode", "width", "height_mode", "height", "padding", "flex", "flexible",
    "visible", "visible_if", "responsive_visibility", "opacity", "show_in_builder"];

/// The spec entries every widget has: its own alignment (the Align around it) and its size's % units; then what the
/// FlutterFlow import marks for the builder's view (`ff_import`): a list generated from a variable ("generator"), an
/// image without a path ("image_unset"), a text written lighter than its style ("weight_regular"), a Container that
/// hands its size to its child ("fill_child"), an Expandable header's padding, a DropDown's builder label. Format 5
/// kept only a kind's own keys: saving an imported project dropped them all, and the reopened project lost its
/// generated lists' copies and its builder values (VocoStar, compared with FlutterFlow).
pub const COMMON_SPEC: &[&str] = &["align_self", "width_unit", "height_unit",
    "generator", "image_unset", "weight_regular", "fill_child", "header_padding", "initial_label"];

/// The stored fields of a kind (project format 5, docs/phase4/props_par_type.md): the common ones, those of its
/// registry props, its spec rows and its `stored`, and whatever a new widget of the kind sets. A widget keeps only
/// these; the others are a new widget's, never read (`strip_foreign`).
pub struct OwnFields {
    pub top: std::collections::BTreeSet<String>,
    /// Spec entries by key; a key stands for its numbered entries too ("values" for "values@2").
    pub spec: std::collections::BTreeSet<String>,
}

impl OwnFields {
    pub fn has(&self, field: &str) -> bool {
        self.top.contains(field)
    }
    pub fn has_spec(&self, key: &str) -> bool {
        // "builder_<field>": the UI Builder value the import gives a bound field (`bindings::resolve_in`), any kind.
        key.starts_with("builder_") || self.spec.contains(key) || self.spec.contains(key.split('@').next().unwrap_or(key))
    }
}

pub fn own_fields(kind: Kind) -> &'static OwnFields {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<Kind, &'static OwnFields>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(found) = cache.lock().unwrap().get(&kind) {
        return found;
    }
    let mut top: std::collections::BTreeSet<String> = COMMON_FIELDS.iter().map(|f| f.to_string()).collect();
    top.insert("spec".into());
    let mut spec_keys: std::collections::BTreeSet<String> = COMMON_SPEC.iter().map(|f| f.to_string()).collect();
    let mut add = |field: &str| match field.strip_prefix("spec.") {
        Some(key) => { spec_keys.insert(key.trim_end_matches("@*").to_string()); }
        None => { top.insert(field.split('.').next().unwrap_or(field).to_string()); }
    };
    if let Some(s) = spec(kind) {
        s.props.iter().flat_map(|p| p.fields.iter()).for_each(|f| add(f));
        s.stored.iter().for_each(|f| add(f));
        s.rows.iter().filter(|r| !r.key.is_empty()).for_each(|r| add(&format!("spec.{}", r.key)));
    }
    // What a new widget of the kind sets is its own.
    let fresh = serde_json::to_value(&template(kind).props).unwrap_or_default();
    let default = serde_json::to_value(WidgetProps::default()).unwrap_or_default();
    for (k, v) in fresh.as_object().into_iter().flatten() {
        if k == "spec" {
            v.as_object().into_iter().flatten().for_each(|(key, _)| add(&format!("spec.{key}")));
        } else if default.get(k) != Some(v) {
            add(k);
        }
    }
    let own: &'static OwnFields = Box::leak(Box::new(OwnFields { top, spec: spec_keys }));
    cache.lock().unwrap().insert(kind, own);
    own
}

/// A widget's stored props (JSON, whole or compact) without what isn't its kind's (`own_fields`): another kind's
/// field takes a new widget's value (`template_props`, the kind's new widget's props as JSON), another kind's spec
/// entry goes. What the widget shows, exports and lays out is unchanged: no code of the kind reads them.
pub fn strip_foreign(kind: Kind, props: &mut Value, template_props: &Value) {
    let own = own_fields(kind);
    let Some(o) = props.as_object_mut() else { return };
    let foreign: Vec<String> = o.keys().filter(|k| !own.has(k)).cloned().collect();
    for k in foreign {
        match template_props.get(&k) {
            Some(v) => { o.insert(k, v.clone()); }
            None => { o.remove(&k); }
        }
    }
    if let Some(spec) = o.get_mut("spec").and_then(|s| s.as_object_mut()) {
        spec.retain(|k, _| own.has_spec(k));
    }
}

/// A widget as format 5 keeps it (tests): its tree with only its kinds' fields (`strip_foreign`).
#[cfg(test)]
pub fn own_only(n: &Node) -> Node {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    fn walk(v: &mut Value) {
        crate::storage::strip_foreign_props(v);
        v.get_mut("children").and_then(|c| c.as_array_mut()).into_iter().flatten().for_each(walk);
    }
    walk(&mut v);
    serde_json::from_value(v).unwrap_or_else(|_| n.clone())
}

/// The first lines that differ between two widgets' debug dumps (tests' messages).
#[cfg(test)]
pub fn node_diff(a: &Node, b: &Node) -> String {
    let (a, b) = (format!("{a:#?}"), format!("{b:#?}"));
    a.lines().zip(b.lines()).enumerate().filter(|(_, (x, y))| x != y).take(6).map(|(i, (x, y))| format!("{i}: {} | {}", x.trim(), y.trim())).collect::<Vec<_>>().join("\n")
}

/// A project as format 5 keeps it (tests): every widget with only its kind's fields (`own_only`).
#[cfg(test)]
pub fn own_only_project(p: &Project) -> Project {
    let mut p = p.clone();
    for root in p.pages.iter_mut().map(|pg| &mut pg.root).chain(p.components.iter_mut().map(|c| &mut c.root)) {
        *root = own_only(root);
    }
    p
}

/// What a widget's own code writes of the wrappers common to every widget (`Gen::node`), which then leave it out.
#[derive(Clone, Copy, Default)]
pub struct OwnWrappers {
    /// Its On Tap actions (its onPressed): no InkWell around it (Button, IconButton).
    pub tap: bool,
    /// Its flex (a Spacer's `Spacer(flex:)`): no Expanded around it.
    pub flex: bool,
    /// Its padding (inside its box): no Padding around it (Container, Card, Button).
    pub padding: bool,
    /// Its focus border (TextField's decoration, RadioButton's options): no FFFocusIndicator around it.
    pub focus_border: bool,
    /// Its focus border drawn by an FFFocusIndicator around it even without gestures, as it keeps its onPressed (Button).
    pub focus_indicator: bool,
}

pub fn own_wrappers(kind: Kind) -> OwnWrappers {
    OwnWrappers {
        tap: matches!(kind, Kind::Button | Kind::IconButton),
        flex: kind == Kind::Spacer,
        padding: matches!(kind, Kind::Container | Kind::Card | Kind::Button),
        focus_border: matches!(kind, Kind::TextField | Kind::RadioButton),
        focus_indicator: kind == Kind::Button,
    }
}

/// The padding around the widget besides the common one, inside it (a Button's, spec "outer_padding": its `padding` is
/// FFButtonOptions' own).
pub fn outer_padding(n: &Node) -> Option<[f32; 4]> {
    let outer = n.props.spec.get("outer_padding").filter(|_| n.kind == Kind::Button)?;
    let v: Vec<f32> = outer.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
}

/// The widget's code with its Additional Properties (crate::inspector) put in: a TextField's go into its own
/// TextFormField (crate::widgets::text_field::insert_advanced).
pub fn insert_additional(code: &str, n: &Node) -> String {
    if n.kind == Kind::TextField { text_field::insert_advanced(code, n.id, &n.inspector.additional_properties) }
    else { crate::inspector::insert_additional(code, n.kind, &n.inspector.additional_properties) }
}

/// The kinds the registry describes, for the agent: "Text, Divider, …".
pub fn described_kinds() -> String {
    ALL.iter().map(|s| format!("{:?}", s.kind)).collect::<Vec<_>>().join(", ")
}

/// The rules of a widget that has none.
pub fn no_rules(_: &Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

/// A value of the agent's JSON as the field's type.
pub fn from<T: serde::de::DeserializeOwned>(name: &str, v: Value) -> Result<T, String> {
    serde_json::from_value(v.clone()).map_err(|_| format!("\"{name}\" can't be {v}"))
}

/// A choice kept as the panel's label (`"Space Between"`), as the agent reads it: its Flutter name from `choices`
/// (label, name), or the label itself when it isn't listed.
pub fn choice_value(choices: &[(&str, &str)], label: &str) -> Value {
    json!(choices.iter().find(|(l, _)| *l == label).map_or(label, |(_, name)| *name))
}

/// A choice as the agent writes it, kept as the panel's label: a Flutter name of `choices`, or a label.
pub fn choice_from(name: &str, choices: &[(&str, &'static str)], v: Value) -> Result<String, String> {
    let s: String = from(name, v)?;
    choices
        .iter()
        .find(|(label, flutter)| *label == s || *flutter == s)
        .map(|(label, _)| label.to_string())
        .ok_or_else(|| format!("\"{name}\" is one of {}", choices.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")))
}

/// The widget's width with its unit (spec "width_unit"), as the agent reads it: a number, or "<n>%" of the screen
/// (IconButton's buttonSize, CircleImage's diameter).
pub fn width_value(p: &WidgetProps) -> Value {
    if p.spec.get("width_unit").is_some_and(|u| u == "%") { json!(format!("{}%", p.width)) } else { json!(p.width) }
}

/// The width and its unit from a number or "<n>%" (`name` is the prop's, for the error).
pub fn set_width_value(p: &mut WidgetProps, name: &str, v: Value) -> Result<(), String> {
    let (value, percent) = match &v {
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"{name}\" can't be {v}"))?, true),
        _ => (from(name, v)?, false),
    };
    p.width = value;
    if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
    Ok(())
}

/// A colour as the agent writes it: a theme colour name, "#RRGGBB" or "#AARRGGBB", `{"Hex": "#…"}`, the stored
/// forms (`{"Theme": …}`, `{"Custom": [r, g, b, a]}`), or null for none.
pub fn color_from(name: &str, v: Value) -> Result<ColorRef, String> {
    match &v {
        // "None" is also how a project file stores no colour (ColorRef::None).
        Value::Null => Ok(ColorRef::None),
        Value::String(s) if s == "None" => Ok(ColorRef::None),
        Value::String(s) if s.starts_with('#') => hex(s).ok_or(format!("\"{name}\": {s} isn't a colour; write #RRGGBB or #AARRGGBB")),
        Value::String(s) => Ok(ColorRef::Theme(s.clone())),
        Value::Object(o) if o.contains_key("Hex") => color_from(name, o["Hex"].clone()),
        _ => from(name, v),
    }
}

/// The agent's form of a colour: the theme colour's name, "#RRGGBB" (with alpha when not opaque), or null.
pub fn color_value(c: &ColorRef) -> Value {
    match c {
        ColorRef::Theme(n) => json!(n),
        ColorRef::Custom([r, g, b, 255]) => json!(format!("#{r:02X}{g:02X}{b:02X}")),
        ColorRef::Custom([r, g, b, a]) => json!(format!("#{a:02X}{r:02X}{g:02X}{b:02X}")),
        ColorRef::None => Value::Null,
    }
}

fn hex(s: &str) -> Option<ColorRef> {
    let h = s.trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, 255])),
        8 => Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, (n >> 24) as u8])),
        _ => None,
    }
}

/// How the agent reads an entry of a widget's spec rows (`WidgetProps::spec`, widget_specs.rs), which keeps every value as
/// the text the panel wrote.
#[derive(Clone, Copy)]
pub enum SpecValue {
    Bool,
    Number,
    /// A decimal kept as written, read and written as a 64-bit number (map coordinates: an f32 would round them).
    Decimal,
    /// A colour: a theme colour's name or "#rrggbbaa"; "" is "Unset" (none).
    Color,
    Text,
    /// "start,top,end,bottom".
    Padding,
    /// A choice kept as the panel's label: (label, Flutter name).
    Choice(&'static [(&'static str, &'static str)]),
}

/// A spec entry as the agent reads it: null while it isn't stored (the row's default holds); else its value typed
/// (true / false, a number, a colour as `color_value` gives it, [start, top, end, bottom], the choice's Flutter name)
/// when the stored text is that value's own form, or the text itself ("40.0" as typed in the panel, "" for an
/// emptied number or an "Unset" colour), so that it reads back exactly (a colour written by hand in another form
/// than the panel's comes back in the panel's).
pub fn spec_value(p: &WidgetProps, key: &str, ty: SpecValue) -> Value {
    let Some(s) = p.spec.get(key) else { return Value::Null };
    let number = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite() && v.to_string() == s).and_then(|_| serde_json::from_str::<Value>(s).ok());
    let typed = match ty {
        SpecValue::Bool => match s.as_str() { "true" => Some(json!(true)), "false" => Some(json!(false)), _ => None },
        SpecValue::Number => number(s),
        SpecValue::Decimal => s.parse::<f64>().ok().filter(|v| v.is_finite() && v.to_string() == *s).and_then(|_| serde_json::from_str::<Value>(s).ok()),
        // Any colour reads as itself (a hand-written "#FF5722" comes back stored as "#ff5722ff", the same colour).
        SpecValue::Color => (!s.is_empty()).then(|| color_value(&crate::widget_specs::decode_color(s))),
        SpecValue::Text => Some(json!(s)),
        SpecValue::Padding => {
            let parts: Vec<&str> = s.split(',').collect();
            (parts.len() == 4).then(|| parts.iter().map(|x| number(x)).collect::<Option<Vec<Value>>>()).flatten().map(Value::Array)
        }
        SpecValue::Choice(choices) => choices.iter().find(|(label, _)| label == s).map(|(_, name)| json!(name)),
    };
    typed.unwrap_or_else(|| json!(s))
}

/// A spec entry as the agent writes it (`name` is the prop's, for errors): null takes the entry out (the row's
/// default), a typed value is stored in the panel's form, and a text as `spec_value` reads it back is kept as it is.
pub fn set_spec_value(p: &mut WidgetProps, key: &str, ty: SpecValue, name: &str, v: Value) -> Result<(), String> {
    let wrong = |v: &Value| format!("\"{name}\" can't be {v}");
    let text = match (ty, v) {
        (_, Value::Null) => {
            p.spec.remove(key);
            return Ok(());
        }
        (SpecValue::Bool, Value::Bool(b)) => b.to_string(),
        (SpecValue::Bool, Value::String(s)) if s == "true" || s == "false" => s,
        (SpecValue::Number, v @ Value::Number(_)) => from::<f32>(name, v)?.to_string(),
        (SpecValue::Number, Value::String(s)) if s.trim().is_empty() || s.trim().parse::<f32>().is_ok() => s,
        (SpecValue::Decimal, Value::Number(n)) => n.as_f64().filter(|v| v.is_finite()).map(|v| v.to_string()).ok_or_else(|| wrong(&Value::Number(n.clone())))?,
        (SpecValue::Decimal, Value::String(s)) if s.trim().is_empty() || s.trim().parse::<f64>().is_ok() => s,
        (SpecValue::Color, Value::String(s)) if s.is_empty() => s,
        (SpecValue::Color, v) => crate::widget_specs::encode_color(&color_from(name, v)?),
        (SpecValue::Text, Value::String(s)) => s,
        (SpecValue::Padding, v @ Value::Array(_)) => {
            let [a, b, c, d]: [f32; 4] = from(name, v)?;
            format!("{a},{b},{c},{d}")
        }
        (SpecValue::Padding, Value::String(s)) if s.split(',').count() == 4 && s.split(',').all(|x| x.trim().parse::<f32>().is_ok()) => s,
        (SpecValue::Choice(choices), v @ Value::String(_)) => choice_from(name, choices, v)?,
        (_, v) => return Err(wrong(&v)),
    };
    p.spec.insert(key.into(), text);
    Ok(())
}

/// A prop kept in an entry of the spec rows (`spec_value`): null while unset, the row's default then holding.
macro_rules! spec_prop {
    ($name:literal, $label:literal, $ty:expr, $value:expr, $key:literal, $binding:expr, $help:literal) => {
        $crate::widgets::PropSpec { name: $name, label: $label, ty: $ty, optional: true, help: $help, binding: $binding, fields: &[concat!("spec.", $key)],
            get: |p| $crate::widgets::spec_value(p, $key, $value), set: |p, v| $crate::widgets::set_spec_value(p, $key, $value, $name, v) }
    };
}
pub(crate) use spec_prop;

/// A size of a widget's spec rows (Width / Height: spec "<key>", its unit in "<key>_unit", as right::spec_ui's size
/// cell writes them), as the agent reads it: "<n>%" of the screen while the unit is %, else as `spec_value` reads a
/// number (null while unset, the row's default then holding; "inf" for ∞; "" emptied).
pub fn spec_size_value(p: &WidgetProps, key: &str) -> Value {
    if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
        return json!(format!("{}%", p.spec.get(key).map_or("", String::as_str)));
    }
    spec_value(p, key, SpecValue::Number)
}

/// A spec size from the agent: "<n>%" (or "%" emptied) keeps the unit %, anything else is a number as
/// `set_spec_value` takes it, without the unit (null: the row's default).
pub fn set_spec_size_value(p: &mut WidgetProps, key: &str, name: &str, v: Value) -> Result<(), String> {
    let unit = format!("{key}_unit");
    if let Value::String(s) = &v {
        if let Some(n) = s.strip_suffix('%') {
            if !n.trim().is_empty() && n.trim().parse::<f32>().is_err() {
                return Err(format!("\"{name}\" can't be {v}"));
            }
            p.spec.insert(key.into(), n.to_string());
            p.spec.insert(unit, "%".into());
            return Ok(());
        }
    }
    set_spec_value(p, key, SpecValue::Number, name, v)?;
    p.spec.remove(&unit);
    Ok(())
}

/// A size kept in a widget's spec rows (`spec_size_value`), its ⚙ the row's key.
macro_rules! spec_size_prop {
    ($name:literal, $label:literal, $key:literal, $help:literal) => {
        $crate::widgets::PropSpec { name: $name, label: $label, ty: $crate::widgets::PropType::Number, optional: true, help: $help, binding: Some($key),
            fields: &[concat!("spec.", $key), concat!("spec.", $key, "_unit")], get: |p| $crate::widgets::spec_size_value(p, $key),
            set: |p, v| $crate::widgets::set_spec_size_value(p, $key, $name, v) }
    };
}
pub(crate) use spec_size_prop;

/// A spec entry holding one text per line (DropDown's option labels, ChoiceChips' option icons, CheckboxGroup's
/// options initially selected), as the agent reads it: a list of texts, or null while it isn't stored.
pub fn spec_lines(p: &WidgetProps, key: &str) -> Value {
    p.spec.get(key).map_or(Value::Null, |s| json!(s.split('\n').collect::<Vec<_>>()))
}

/// The lines of a spec entry from the agent's list (null takes the entry out).
pub fn set_spec_lines(p: &mut WidgetProps, key: &str, name: &str, v: Value) -> Result<(), String> {
    match from::<Option<Vec<String>>>(name, v)? {
        Some(lines) => { p.spec.insert(key.into(), lines.join("\n")); }
        None => { p.spec.remove(key); }
    }
    Ok(())
}

/// `{"Hex": "#…"}` anywhere in the agent's JSON, stored as `{"Custom": [r, g, b, a]}`: the form AGENTS.md used to
/// give, which the project format never read.
pub fn normalize_hex_colors(v: &mut Value) {
    match v {
        Value::Object(o) if o.len() == 1 && o.get("Hex").is_some_and(|h| h.is_string()) => {
            if let Some(c) = o["Hex"].as_str().and_then(hex) {
                *v = serde_json::to_value(c).unwrap_or(Value::Null);
            }
        }
        Value::Object(o) => o.values_mut().for_each(normalize_hex_colors),
        Value::Array(a) => a.iter_mut().for_each(normalize_hex_colors),
        _ => {}
    }
}

/// Whether a prop's stored field covers the stored field at `path`: the same one, or for a field ending in "@*" each
/// numbered entry ("spec.color@*" covers "spec.color@1", "spec.color@2"…: whole numbers from 1, without leading zeros, as
/// the Chart panel writes its series 2, 3…).
pub fn field_covers(field: &str, path: &str) -> bool {
    match field.strip_suffix('*').filter(|prefix| prefix.ends_with('@')) {
        Some(prefix) => path.strip_prefix(prefix).is_some_and(|n| n.parse::<usize>().is_ok_and(|i| i >= 1 && i.to_string() == n)),
        None => field == path,
    }
}

/// A widget's props as the agent sees them: the registry's props under their names, then any other field of the
/// stored props, each only when it differs from a new widget of the kind. `stored` is the compact stored props.
pub fn agent_props(n: &Node, stored: &mut Map<String, Value>) {
    let Some(spec) = spec(n.kind) else { return };
    let fresh = template(n.kind);
    for prop in spec.props {
        for field in prop.fields {
            stored.remove(field.split('.').next().unwrap_or(field));
        }
    }
    // A shared struct (`button`) holds fields of several props: put back what isn't covered by one.
    let covered: Vec<&str> = spec.props.iter().flat_map(|p| p.fields.iter().copied()).collect();
    let full = serde_json::to_value(&n.props).unwrap_or_default();
    let fresh_full = serde_json::to_value(&fresh.props).unwrap_or_default();
    for parent in covered.iter().filter_map(|f| f.split_once('.').map(|(p, _)| p)).collect::<std::collections::BTreeSet<_>>() {
        // A map left empty isn't stored at all (`spec`).
        let empty = Map::new();
        let Some(cur) = full.get(parent).and_then(|v| v.as_object()) else { continue };
        let new = fresh_full.get(parent).and_then(|v| v.as_object()).unwrap_or(&empty);
        // A spec entry of another kind isn't the widget's (format 5, `own_fields`).
        let own = own_fields(n.kind);
        let rest: Map<String, Value> = cur.iter().filter(|(k, v)| !covered.iter().any(|f| field_covers(f, &format!("{parent}.{k}"))) && new.get(*k) != Some(*v) && (parent != "spec" || own.has_spec(k))).map(|(k, v)| (k.clone(), v.clone())).collect();
        if !rest.is_empty() {
            stored.insert(parent.to_string(), Value::Object(rest));
        }
    }
    for prop in spec.props {
        let value = (prop.get)(&n.props);
        if value != (prop.get)(&fresh.props) {
            stored.insert(prop.name.to_string(), value);
        }
    }
}

/// Lay the agent's props over a widget's: the registry's props through their setters (in the registry's order),
/// the rest left in `patch` for the stored fields. A registry prop given under a wrong type is refused.
pub fn set_agent_props(kind: Kind, props: &mut WidgetProps, patch: &mut Map<String, Value>) -> Result<(), String> {
    let Some(spec) = spec(kind) else { return Ok(()) };
    for prop in spec.props {
        // A stored field with the same name (text, color, italic…) goes through the prop too.
        if let Some(v) = patch.remove(prop.name) {
            (prop.set)(props, v)?;
        }
    }
    Ok(())
}

/// The names the agent may write for a widget's props.
pub fn agent_names(kind: Kind) -> Vec<String> {
    spec(kind).map(|s| s.props.iter().map(|p| p.name.to_string()).collect()).unwrap_or_default()
}

/// What the agent is told about a kind: its props with type, default, choices and help.
pub fn schema(kind: Kind) -> Option<Value> {
    let spec = spec(kind)?;
    let fresh = template(kind);
    let props: Map<String, Value> = spec
        .props
        .iter()
        .map(|p| {
            let ty = match p.ty {
                PropType::Text => json!("string"),
                PropType::Number => json!("number"),
                PropType::Integer => json!("integer"),
                PropType::Bool => json!("boolean"),
                PropType::Color => json!("color"),
                PropType::Choice(_) => json!("choice"),
                PropType::Object => json!("object"),
            };
            let mut o = json!({ "type": ty, "label": p.label, "default": (p.get)(&fresh.props) });
            if let PropType::Choice(c) = p.ty { o["choices"] = json!(c); }
            if p.optional { o["nullable"] = json!(true); }
            if !p.help.is_empty() { o["help"] = json!(p.help); }
            if let Some(b) = p.binding { o["bindable"] = json!(b); }
            (p.name.to_string(), o)
        })
        .collect();
    Some(json!({ "kind": format!("{:?}", spec.kind), "description": spec.description, "props": props,
        "colors": "a theme colour name (\"Primary\", \"Primary Text\"…), \"#RRGGBB\" or \"#AARRGGBB\", or null",
        "common": "padding, alignment, visibility and the other props every widget has keep their stored names (see get_page)" }))
}

#[cfg(test)]
mod tests {
    /// A reference of golden/widgets: compared, or rewritten with UPDATE_WIDGET_GOLDEN=1 (only for a wanted change,
    /// with its reason).
    macro_rules! golden_eq {
        ($got:expr, $file:literal) => {{
            let got: &str = &$got;
            if std::env::var_os("UPDATE_WIDGET_GOLDEN").is_some() {
                std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/widgets").join($file), got).unwrap();
            } else {
                assert_eq!(got, include_str!(concat!("../../golden/widgets/", $file)), "\n{got}");
            }
        }};
    }

    use super::*;

    /// A width or height bound to a variable is written once: by the widget itself when it writes its own size
    /// (Container, Button, Divider…), else by the common SizedBox around it, never by both.
    #[test]
    fn a_bound_size_is_written_once() {
        let bind = |p: &mut WidgetProps, key: &str, name: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": "Double" })).unwrap());
        };
        let both = [Kind::Container, Kind::Button, Kind::Image, Kind::PageView, Kind::Carousel, Kind::CountController, Kind::GoogleMap,
            Kind::LanguageSelector, Kind::PdfViewer, Kind::Signature, Kind::RadioButton, Kind::Expandable, Kind::FlippableCard, Kind::StaticMap,
            Kind::AdBanner, Kind::ShaderFill, Kind::Slider, Kind::DropDown, Kind::IconButton, Kind::CircleImage,
            Kind::VideoPlayer, Kind::YoutubePlayer, Kind::WebView, Kind::MediaDisplay];
        let height_only = [Kind::Divider, Kind::VerticalDivider, Kind::ProgressBar, Kind::DragTarget, Kind::MuxBroadcast, Kind::SwipeableStack];
        for (kind, width) in both.iter().map(|k| (*k, true)).chain(height_only.iter().map(|k| (*k, false))) {
            let mut p = Project::blank("Sizes");
            p.app_state.push(crate::model::Variable::new("w", crate::model::VarType::Double, "40"));
            p.app_state.push(crate::model::Variable::new("h", crate::model::VarType::Double, "30"));
            let mut n = Node::new(kind);
            if width { bind(&mut n.props, "width", "w"); }
            bind(&mut n.props, "height", "h");
            p.pages[0].root.children.push(n);
            let code = crate::codegen::page_file(&p, &p.pages[0]).text;
            let (w, h) = (code.matches("FFAppState().w").count(), code.matches("FFAppState().h").count());
            // A height the widget doesn't write itself (a Slider's, a circle's…) stays in the SizedBox; a circle writes
            // its Diameter as its width and its height.
            let own_height = !matches!(kind, Kind::Slider | Kind::DropDown | Kind::IconButton | Kind::CircleImage);
            // A StaticMap writes its size in the Image and in the URL of the picture.
            let twice = if kind == Kind::StaticMap { 2 } else { 1 };
            assert_eq!((w, h, code.contains("SizedBox(width: null, height: (FFAppState().h")), (usize::from(width) * if matches!(kind, Kind::CircleImage | Kind::StaticMap) { 2 } else { 1 }, twice, !own_height), "{kind:?}\n{code}");
            assert!(!code.contains("SizedBox(width: (FFAppState().w).toDouble(), height:"), "{kind:?}\n{code}");
        }
    }

    /// A Wrap holding a Text and a Stack (a Text and a Switch whose action body the generator writes at the margin),
    /// then a Wrap of generated children: the code the generator wrote before Wrap and Stack moved to the registry.
    #[test]
    fn wrap_and_stack_with_children_export_as_before() {
        use crate::model::{ActionFlow, Align9, Trigger, VarType};
        let mut p = Project::blank("Children");
        let mut wrap = Node::new(Kind::Wrap);
        *wrap.props.spacing_mut() = 12.0;
        wrap.props.form_mut().run_spacing = 4.0;
        wrap.props.form_mut().wrap_vertical = true;
        wrap.props.form_mut().wrap_alignment = "Space Between".into();
        wrap.props.form_mut().run_alignment = "Center".into();
        wrap.props.form_mut().wrap_cross = "End".into();
        wrap.props.form_mut().vertical_up = true;
        wrap.props.form_mut().clip = "Hard Edge".into();
        let mut hello = Node::new(Kind::Text);
        *hello.props.text_mut() = "Hello".into();
        wrap.children.push(hello);
        let mut stack = Node::new(Kind::Stack);
        *stack.props.align_mut() = Align9 { x: 1, y: 1 };
        let mut top = Node::new(Kind::Text);
        *top.props.text_mut() = "Top".into();
        top.props.padding = [4.0; 4];
        *top.props.auto_size_mut() = true;
        stack.children.push(top);
        let mut switch = Node::new(Kind::Switch);
        switch.id = 7001;
        switch.flows.push(ActionFlow { trigger: Trigger::OnToggledOn, actions: vec![crate::model::Action::ShowSnackBar { message: "On".into(), millis: 4000 }] });
        stack.children.push(switch);
        wrap.children.push(stack);
        p.pages[0].root.children.push(wrap);
        let mut names = crate::model::Variable::new("names", VarType::String, "[\"A\",\"B\"]");
        names.is_list = true;
        p.app_state.push(names);
        let mut generated = Node::new(Kind::Wrap);
        generated.id = 7002;
        generated.children.push(Node::new(Kind::Text));
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "names");
        value.ty = Some(VarType::String);
        generated.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "name".into(), value: Some(value), max_items: 0 });
        p.pages[0].root.children.push(generated);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let start = code.find("Wrap(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("\n          ],").unwrap();
        let got = &code[start..end];
        let expected = "            Wrap(spacing: 12.0, runSpacing: 4.0, direction: Axis.vertical, alignment: WrapAlignment.spaceBetween, runAlignment: WrapAlignment.center, crossAxisAlignment: WrapCrossAlignment.end, verticalDirection: VerticalDirection.up, clipBehavior: Clip.hardEdge,\n              children: <Widget>[\n                Text('Hello',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n                Stack(\n                  alignment: AlignmentDirectional(1.0, 1.0),\n                  children: <Widget>[\n                    Padding(padding: EdgeInsets.all(4.0), child:\n                      AutoSizeText('Top',\n                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                      ),\n                    ),\n                    Switch.adaptive(value: (_ffValues['7001'] as bool? ?? true), onChanged: (v) async {\nsafeSetState(() { _ffValues['7001'] = v; });\nif (v == true) {\n  ScaffoldMessenger.of(context).hideCurrentSnackBar();\n  ScaffoldMessenger.of(context).showSnackBar(\n    SnackBar(content: Text('On'), duration: Duration(milliseconds: 4000)),\n  );\n}\n}, activeColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground),\n                  ],\n                ),\n              ],\n            ),\n            Wrap(spacing: 8.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,\n              children: (() {\n                final items7002 = ((FFAppState().names) as List? ?? const []);\n                return List<Widget>.generate(items7002.length, (nameIndex) {\n                  // ignore: unused_local_variable\n                  final name = items7002[nameIndex];\n                  return [\n                    Text('Hello World',\n                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                    ),\n                  ].first;\n                });\n              })(),\n            ),";
        assert_eq!(got, expected, "\n{got}");
        // The import of the AutoSizeText in the Stack reaches the page.
        assert!(code.contains(&format!("import '{}';", crate::widgets::text::AUTO_SIZE_IMPORT)));
    }

    /// Containers in their main states: a child with padding, alignment, % width and limits; a circle with a gradient,
    /// animated; a border on some sides with its own corners and variables; a shadow, a background image and the
    /// safe area on some edges around another Container; the safe area on every edge. The code the generator wrote
    /// before Container moved to the registry.
    #[test]
    fn containers_export_as_before() {
        use crate::model::{Align9, ColorRef, SizeMode};
        let bind = |p: &mut WidgetProps, key: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
        };
        let mut p = Project::blank("Containers");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        let mut boxed = Node::new(Kind::Container);
        boxed.props.padding = [8.0, 4.0, 8.0, 4.0];
        *boxed.props.align_mut() = Align9 { x: 0, y: 1 };
        boxed.props.width = 50.0;
        boxed.props.spec.insert("width_unit".into(), "%".into());
        boxed.props.height_mode = SizeMode::Auto;
        *boxed.props.fill_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        boxed.props.container_mut().min_width = 40.0;
        boxed.props.container_mut().min_height = 25.0;
        boxed.props.spec.insert("min_height_unit".into(), "%".into());
        boxed.props.container_mut().max_width = f32::INFINITY;
        boxed.props.container_mut().clip = true;
        *boxed.props.radius_mut() = 12.0;
        let mut hello = Node::new(Kind::Text);
        *hello.props.text_mut() = "Hello".into();
        boxed.children.push(hello);
        p.pages[0].root.children.push(boxed);
        let mut circle = Node::new(Kind::Container);
        *circle.props.circular_mut() = true;
        *circle.props.radius_mut() = 8.0;
        *circle.props.gradient_mut() = true;
        *circle.props.gradient_to_mut() = ColorRef::theme("Secondary");
        bind(&mut circle.props, "gradient_to", "Color");
        circle.props.container_mut().implicit_animated = true;
        circle.props.width_mode = SizeMode::Fill;
        p.pages[0].root.children.push(circle);
        let mut bordered = Node::new(Kind::Container);
        *bordered.props.border_width_mut() = 2.0;
        *bordered.props.border_color_mut() = ColorRef::theme("Primary");
        bordered.props.container_mut().border_sides = [true, false, true, false];
        bordered.props.spec.insert("radii".into(), "4,8,12,16".into());
        *bordered.props.radius_mut() = 16.0;
        bind(&mut bordered.props, "radius_tl", "Double");
        bind(&mut bordered.props, "border_width", "Double");
        bind(&mut bordered.props, "width", "Double");
        bind(&mut bordered.props, "max_height", "Double");
        p.pages[0].root.children.push(bordered);
        let mut shadow = Node::new(Kind::Container);
        shadow.props.container_mut().box_shadow = true;
        shadow.props.container_mut().background_image = "assets/images/it's.png".into();
        shadow.props.container_mut().safe_area = true;
        shadow.props.spec.insert("safe_edges".into(), "1,0,1,1".into());
        *shadow.props.border_width_mut() = 1.0;
        let mut inner = Node::new(Kind::Container);
        *inner.props.elevation_mut() = 3.0;
        bind(&mut inner.props, "elevation", "Double");
        bind(&mut inner.props, "fill", "Color");
        let mut safe = Node::new(Kind::Container);
        safe.props.container_mut().safe_area = true;
        inner.children.push(safe);
        shadow.children.push(inner);
        p.pages[0].root.children.push(shadow);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let start = code.find("Container(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("\n          ],").unwrap();
        let got = &code[start..end];
        let expected = "            Container(\n              width: MediaQuery.sizeOf(context).width * 0.50,\n              constraints: BoxConstraints(minWidth: 40.0, minHeight: MediaQuery.sizeOf(context).height * 0.25, maxWidth: double.infinity),\n              clipBehavior: Clip.antiAlias,\n              decoration: BoxDecoration(\n                color: Color(0xFFFF5722),\n                borderRadius: BorderRadius.circular(12.0),\n              ),\n              padding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0),\n              alignment: AlignmentDirectional(0.0, 1.0),\n              child:\n                Text('Hello',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n            ),\n            AnimatedContainer(\n              duration: const Duration(milliseconds: 100),\n              curve: Curves.easeInOut,\n              width: double.infinity,\n              height: 100.0,\n              decoration: BoxDecoration(\n                shape: BoxShape.circle,\n                gradient: LinearGradient(colors: [FlutterFlowTheme.of(context).secondaryBackground, FFAppState().value], begin: AlignmentDirectional(0.0, -1.0), end: AlignmentDirectional(0, 1.0)),\n              ),\n            ),\n            Container(\n              width: (FFAppState().value).toDouble(),\n              height: 100.0,\n              constraints: BoxConstraints(maxHeight: FFAppState().value),\n              decoration: BoxDecoration(\n                color: FlutterFlowTheme.of(context).secondaryBackground,\n                borderRadius: BorderRadius.only(topLeft: Radius.circular((FFAppState().value).toDouble()), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0)),\n                border: Border(top: BorderSide(color: FlutterFlowTheme.of(context).primary, width: (FFAppState().value).toDouble()), bottom: BorderSide(color: FlutterFlowTheme.of(context).primary, width: (FFAppState().value).toDouble())),\n              ),\n            ),\n            SafeArea(top: true, left: false, right: true, bottom: true, child:\n            Container(\n              width: 100.0,\n              height: 100.0,\n              decoration: BoxDecoration(\n                image: DecorationImage(fit: BoxFit.cover, image: Image.asset('assets/images/its.png').image),\n                color: FlutterFlowTheme.of(context).secondaryBackground,\n                boxShadow: [BoxShadow(blurRadius: 6.0, color: Color(0x33000000), offset: Offset(0.0, 2.0))],\n                border: Border.fromBorderSide(BorderSide(color: Colors.transparent, width: 1.0)),\n              ),\n              alignment: AlignmentDirectional(0.0, 0.0),\n              child:\n                Container(\n                  width: 100.0,\n                  height: 100.0,\n                  decoration: BoxDecoration(\n                    color: FFAppState().value,\n                    boxShadow: [BoxShadow(blurRadius: 9.0, color: Color(0x33000000), offset: Offset(0.0, (FFAppState().value).toDouble()))],\n                  ),\n                  alignment: AlignmentDirectional(0.0, 0.0),\n                  child:\n                    SafeArea(child:\n                    Container(\n                      width: 100.0,\n                      height: 100.0,\n                      decoration: BoxDecoration(\n                        color: FlutterFlowTheme.of(context).secondaryBackground,\n                      ),\n                    ),\n                    ),\n                ),\n            ),\n            ),";
        assert_eq!(got, expected, "\n{got}");
    }

    /// Rows, Columns and Flex in their main states: a Row with spacing, minimum size and Start / End Spacing; a
    /// scrollable Column, not primary, with physics, intrinsic width and a Scroll To controller; a Column of
    /// generated children; a scrollable primary Column with an On Scrolled To End action; a vertical Flex with
    /// intrinsic size set; a horizontal scrollable Flex from a variable; a Column holding a scrollable Row with
    /// intrinsic height and a Text; variables on the axes, the spacing and Start / End Spacing; Apply to Start & End.
    /// The code the generator wrote before Row, Column and Flex moved to the registry.
    #[test]
    fn rows_columns_and_flex_export_as_before() {
        use crate::model::{Action, ActionFlow, CrossAxis, MainAxis, ScrollPhysics, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let text = |s: &str| { let mut t = Node::new(Kind::Text); *t.props.text_mut() = s.into(); t };
        let mut p = Project::blank("Flex");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("axis", VarType::String, "start"));
        p.app_state.push(crate::model::Variable::new("wide", VarType::Boolean, "true"));
        let mut names = crate::model::Variable::new("names", VarType::String, "[\"A\",\"B\"]");
        names.is_list = true;
        p.app_state.push(names);
        let mut row = Node::new(Kind::Row);
        row.id = 8001;
        *row.props.spacing_mut() = 12.0;
        *row.props.main_axis_mut() = MainAxis::SpaceBetween;
        row.inspector.widget_fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, "min"));
        row.props.list_view_mut().start_spacing = Some(8.0);
        row.props.list_view_mut().end_spacing = Some(4.5);
        row.children = vec![text("A"), text("B")];
        let mut scrolled = Node::new(Kind::Column);
        scrolled.id = 8002;
        scrolled.props.scroll_mut().scrollable = true;
        scrolled.props.scroll_mut().primary = false;
        scrolled.props.scroll_mut().physics = ScrollPhysics::Bouncing;
        scrolled.props.scroll_mut().intrinsic = true;
        *scrolled.props.cross_axis_mut() = CrossAxis::Stretch;
        scrolled.children = vec![text("C")];
        let mut generated = Node::new(Kind::Column);
        generated.id = 8003;
        *generated.props.spacing_mut() = 8.0;
        generated.props.list_view_mut().start_spacing = Some(10.0);
        generated.children = vec![text("D")];
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "names");
        value.ty = Some(VarType::String);
        generated.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "name".into(), value: Some(value), max_items: 0 });
        let mut at_end = Node::new(Kind::Column);
        at_end.id = 8004;
        at_end.props.scroll_mut().scrollable = true;
        at_end.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![Action::ShowSnackBar { message: "End".into(), millis: 4000 }] });
        at_end.children = vec![text("E")];
        let mut flex = Node::new(Kind::Flex);
        flex.id = 8005;
        flex.props.scroll_mut().intrinsic = true;
        *flex.props.cross_axis_mut() = CrossAxis::End;
        *flex.props.spacing_mut() = 3.0;
        flex.children = vec![text("F")];
        let mut flex_scrolled = Node::new(Kind::Flex);
        flex_scrolled.id = 8006;
        *flex_scrolled.props.flex_horizontal_mut() = true;
        bind(&mut flex_scrolled.props, "flex_horizontal", "wide", "Boolean");
        flex_scrolled.props.scroll_mut().scrollable = true;
        flex_scrolled.props.scroll_mut().physics = ScrollPhysics::Always;
        flex_scrolled.props.list_view_mut().start_spacing = Some(6.0);
        flex_scrolled.children = vec![text("G")];
        let mut outer = Node::new(Kind::Column);
        outer.id = 8007;
        let mut inner = Node::new(Kind::Row);
        inner.id = 8008;
        inner.props.scroll_mut().scrollable = true;
        inner.props.scroll_mut().intrinsic = true;
        inner.children = vec![text("H")];
        outer.children = vec![inner];
        let mut bound = Node::new(Kind::Column);
        bound.id = 8009;
        for (key, name, ty) in [("main_axis_size", "axis", "String"), ("main_axis", "axis", "String"), ("cross_axis", "axis", "String"), ("spacing", "value", "Double"), ("start_spacing", "value", "Double"), ("end_spacing", "value", "Double")] {
            bind(&mut bound.props, key, name, ty);
        }
        bound.children = vec![text("I"), text("J")];
        let mut both_ends = Node::new(Kind::Row);
        both_ends.id = 8010;
        *both_ends.props.spacing_mut() = 5.0;
        both_ends.props.list_view_mut().apply_to_start_end = true;
        both_ends.children = vec![text("K")];
        let mut scroll = crate::actions::new_call(crate::actions::def("scroll_to").unwrap());
        scroll.params.insert("widget".into(), "8002".into());
        let button = Node::new(Kind::Button).on_tap(Action::Do(scroll));
        p.pages[0].root.children = vec![row, scrolled, generated, at_end, flex, flex_scrolled, outer, bound, both_ends, button];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let start = code.find("Row(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("FFButtonWidget(").unwrap();
        let got = &code[start..end];
        // Main Axis Size "min" is written twice (the Additional Properties field added again by apply_advanced).
        let expected = "            Row(\n              mainAxisSize: MainAxisSize.min,\n              mainAxisAlignment: MainAxisAlignment.spaceBetween,\n              crossAxisAlignment: CrossAxisAlignment.center,\n              children: <Widget>[\n                Text('A',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n                Text('B',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n              ].divide(SizedBox(width: 12.0)).addToStart(SizedBox(width: 8.0)).addToEnd(SizedBox(width: 4.5)),\n            ),\n            SingleChildScrollView(\n              primary: false,\n              physics: const BouncingScrollPhysics(),\n              controller: _ffScrollControllers['8002'] ??= ScrollController(),\n              child:\n                IntrinsicWidth(child:\n                  Column(\n                    mainAxisSize: MainAxisSize.max,\n                    mainAxisAlignment: MainAxisAlignment.start,\n                    crossAxisAlignment: CrossAxisAlignment.stretch,\n                    children: <Widget>[\n                      Text('C',\n                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                      ),\n                    ],\n                  ),\n                ),\n            ),\n            Column(\n              mainAxisSize: MainAxisSize.max,\n              mainAxisAlignment: MainAxisAlignment.start,\n              crossAxisAlignment: CrossAxisAlignment.start,\n              children: (() {\n                final items8003 = ((FFAppState().names) as List? ?? const []);\n                return List<Widget>.generate(items8003.length, (nameIndex) {\n                  // ignore: unused_local_variable\n                  final name = items8003[nameIndex];\n                  return [\n                    Text('D',\n                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                    ),\n                  ].first;\n                });\n              })().divide(SizedBox(height: 8.0)),\n            ),\n            SingleChildScrollView(\n              child:\n                Column(\n                  mainAxisSize: MainAxisSize.max,\n                  mainAxisAlignment: MainAxisAlignment.start,\n                  crossAxisAlignment: CrossAxisAlignment.start,\n                  children: <Widget>[\n                    Text('E',\n                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                    ),\n                  ],\n                ),\n            ),\n            Flex(\n              direction: Axis.vertical,\n              mainAxisSize: MainAxisSize.max,\n              mainAxisAlignment: MainAxisAlignment.start,\n              crossAxisAlignment: CrossAxisAlignment.end,\n              children: <Widget>[\n                Text('F',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n              ].divide(SizedBox(height: 3.0)),\n            ),\n            SingleChildScrollView(\n              scrollDirection: Axis.horizontal,\n              physics: const AlwaysScrollableScrollPhysics(),\n              child:\n                Flex(\n                  direction: (FFAppState().wide) ? Axis.horizontal : Axis.vertical,\n                  mainAxisSize: MainAxisSize.max,\n                  mainAxisAlignment: MainAxisAlignment.start,\n                  crossAxisAlignment: CrossAxisAlignment.start,\n                  children: <Widget>[\n                    Text('G',\n                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                    ),\n                  ].addToStart(SizedBox(width: 6.0)),\n                ),\n            ),\n            Column(\n              mainAxisSize: MainAxisSize.max,\n              mainAxisAlignment: MainAxisAlignment.start,\n              crossAxisAlignment: CrossAxisAlignment.start,\n              children: <Widget>[\n                SingleChildScrollView(\n                  scrollDirection: Axis.horizontal,\n                  child:\n                    IntrinsicHeight(child:\n                      Row(\n                        mainAxisSize: MainAxisSize.max,\n                        mainAxisAlignment: MainAxisAlignment.start,\n                        crossAxisAlignment: CrossAxisAlignment.center,\n                        children: <Widget>[\n                          Text('H',\n                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                          ),\n                        ],\n                      ),\n                    ),\n                ),\n              ],\n            ),\n            Column(\n              mainAxisSize: MainAxisSize.values.firstWhere((e) => e.name.toLowerCase() == (FFAppState().axis).toString().replaceAll(' ', '').toLowerCase(), orElse: () => MainAxisSize.max),\n              mainAxisAlignment: MainAxisAlignment.values.firstWhere((e) => e.name.toLowerCase() == (FFAppState().axis).toString().replaceAll(' ', '').toLowerCase(), orElse: () => MainAxisAlignment.start),\n              crossAxisAlignment: CrossAxisAlignment.values.firstWhere((e) => e.name.toLowerCase() == (FFAppState().axis).toString().replaceAll(' ', '').toLowerCase(), orElse: () => CrossAxisAlignment.start),\n              children: <Widget>[\n                Text('I',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n                Text('J',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n              ].divide(SizedBox(height: (FFAppState().value).toDouble())).addToStart(SizedBox(height: (FFAppState().value).toDouble())).addToEnd(SizedBox(height: (FFAppState().value).toDouble())),\n            ),\n            Row(\n              mainAxisSize: MainAxisSize.max,\n              mainAxisAlignment: MainAxisAlignment.start,\n              crossAxisAlignment: CrossAxisAlignment.center,\n              children: <Widget>[\n                Text('K',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n              ].divide(SizedBox(width: 5.0)).addToStart(SizedBox(width: 5.0)).addToEnd(SizedBox(width: 5.0)),\n            ),\n            ";
        assert_eq!(got, expected, "\n{got}");
    }

    /// Icons, icon buttons, toggle icons and badges in their main states: a new Icon; an Icon with its size and
    /// colour from variables (and an icon from a String variable, which the code doesn't use); a Font Awesome icon;
    /// an IconButton with an action, a focus border (not allowed on it), border, Disable, hover colours and the
    /// loading indicator; an IconButton with its rows from variables; an IconButton sized in %; a ToggleIcon bound to a
    /// variable with an On Toggle action; a ToggleIcon whose off icon follows the on icon, with the off icon, size and
    /// colour from variables; a Badge holding a child (not exported), hidden, at the start, with its padding and text
    /// from a variable; a new Badge. The code the generator wrote before they moved to the registry.
    #[test]
    fn icons_and_badges_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let mut p = Project::blank("Icons");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "home"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let plain_icon = Node::new(Kind::Icon);
        let mut bound_icon = Node::new(Kind::Icon);
        *bound_icon.props.icon_mut() = "favorite".into();
        bind(&mut bound_icon.props, "icon", "name", "String");
        bind(&mut bound_icon.props, "icon_size", "value", "Double");
        bind(&mut bound_icon.props, "color", "tint", "Color");
        let mut brand = Node::new(Kind::Icon);
        *brand.props.icon_mut() = "fa:house".into();
        *brand.props.icon_size_mut() = 18.0;
        *brand.props.color_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        let mut button = Node::new(Kind::IconButton);
        button.id = 9001;
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Tapped".into(), millis: 4000 }, Action::NavigateBack] });
        button.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
        *button.props.border_color_mut() = ColorRef::theme("Secondary");
        *button.props.border_width_mut() = 2.5;
        *button.props.radius_mut() = 12.0;
        button.props.width = 48.0;
        *button.props.icon_mut() = "star".into();
        button.props.button_mut().disable_options = true;
        button.props.button_mut().disabled_color = ColorRef::theme("Alternate");
        button.props.button_mut().disabled_text_color = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
        button.props.button_mut().hover_style = true;
        button.props.button_mut().hover_color = ColorRef::theme("Accent 1");
        button.props.button_mut().hover_text_color = ColorRef::theme("Primary Text");
        button.props.form_mut().loading = true;
        let mut bound_button = Node::new(Kind::IconButton);
        bound_button.id = 9002;
        for (key, name, ty) in [("width", "value", "Double"), ("fill", "tint", "Color"), ("border_color", "tint", "Color"), ("border_width", "value", "Double"), ("radius", "value", "Double"), ("icon_size", "value", "Double"), ("color", "tint", "Color"), ("show_loading", "flag", "Boolean")] {
            bind(&mut bound_button.props, key, name, ty);
        }
        let mut percent = Node::new(Kind::IconButton);
        percent.id = 9003;
        percent.props.width = 20.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        let mut toggle = Node::new(Kind::ToggleIcon);
        toggle.id = 9004;
        bind(&mut toggle.props, "checked", "flag", "Boolean");
        toggle.flows.push(ActionFlow { trigger: Trigger::OnToggle, actions: vec![Action::ShowSnackBar { message: "Toggled".into(), millis: 4000 }] });
        let mut derived = Node::new(Kind::ToggleIcon);
        derived.id = 9005;
        *derived.props.checked_mut() = true;
        *derived.props.icon_mut() = "star".into();
        derived.props.form_mut().off_icon = String::new();
        *derived.props.icon_size_mut() = 30.0;
        let mut bound_off = Node::new(Kind::ToggleIcon);
        bound_off.id = 9006;
        bind(&mut bound_off.props, "off_icon", "name", "String");
        bind(&mut bound_off.props, "off_icon_size", "value", "Double");
        bind(&mut bound_off.props, "off_icon_color", "tint", "Color");
        let mut badge = Node::new(Kind::Badge);
        badge.id = 9007;
        badge.props.form_mut().show_badge = false;
        badge.props.form_mut().badge_start = true;
        badge.props.form_mut().badge_padding = [4.0, 2.0, 4.0, 2.0];
        *badge.props.style_mut() = "Body Small".into();
        *badge.props.font_size_mut() = 11.0;
        *badge.props.elevation_mut() = 2.5;
        badge.props.form_mut().animate = true;
        bind(&mut badge.props, "text", "value", "Double");
        let mut child = Node::new(Kind::Text);
        *child.props.text_mut() = "Inside".into();
        badge.children.push(child);
        let plain_badge = Node::new(Kind::Badge);
        p.pages[0].root.children = vec![plain_icon, bound_icon, brand, button, bound_button, percent, toggle, derived, bound_off, badge, plain_badge];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let start = code.find("Icon(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("\n          ],").unwrap();
        let got = &code[start..end];
        // Bindings on Border Color and Border Width are left out while the colour is unset or the width 0; the % size
        // is written as a number; the off icon from a String variable keeps the icon set; the Badge is the badges
        // package's, with its child, elevation and Animate.
        let expected = "            Icon(Icons.arrow_back, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),\n            Icon(Icons.favorite, color: FFAppState().tint, size: (FFAppState().value).toDouble()),\n            Icon(FontAwesomeIcons.house.data, color: Color(0x80112233), size: 18.0),\n            FlutterFlowIconButton(\n              borderColor: FlutterFlowTheme.of(context).secondary,\n              borderWidth: 2.5,\n              disabledColor: FlutterFlowTheme.of(context).alternate,\n              disabledIconColor: Color(0xFF112233),\n              hoverColor: FlutterFlowTheme.of(context).accent1,\n              hoverIconColor: FlutterFlowTheme.of(context).primaryText,\n              showLoadingIndicator: true,\n              disabled: true,\n              borderRadius: 12.0,\n              buttonSize: 48.0,\n              fillColor: FlutterFlowTheme.of(context).primary,\n              icon: Icon(Icons.star, color: FlutterFlowTheme.of(context).info, size: 24.0),\n              onPressed: () async {\n                ScaffoldMessenger.of(context).hideCurrentSnackBar();\n                ScaffoldMessenger.of(context).showSnackBar(\n                  SnackBar(content: Text('Tapped'), duration: Duration(milliseconds: 4000)),\n                );\n                context.safePop();\n              },\n            ),\n            FlutterFlowIconButton(\n              borderColor: FFAppState().tint,\n              borderWidth: (FFAppState().value).toDouble(),\n              showLoadingIndicator: FFAppState().flag,\n              borderRadius: (FFAppState().value).toDouble(),\n              buttonSize: (FFAppState().value).toDouble(),\n              fillColor: FFAppState().tint,\n              icon: Icon(Icons.arrow_back, color: FFAppState().tint, size: (FFAppState().value).toDouble()),\n              onPressed: () async {\n              },\n            ),\n            FlutterFlowIconButton(\n              borderRadius: 8.0,\n              buttonSize: MediaQuery.sizeOf(context).width * 0.20,\n              fillColor: FlutterFlowTheme.of(context).primary,\n              icon: Icon(Icons.arrow_back, color: FlutterFlowTheme.of(context).info, size: 24.0),\n              onPressed: () async {\n              },\n            ),\n            ToggleIcon(\n              value: FFAppState().flag,\n              onPressed: () async {\n                safeSetState(() => FFAppState().flag = !FFAppState().flag);\n                ScaffoldMessenger.of(context).hideCurrentSnackBar();\n                ScaffoldMessenger.of(context).showSnackBar(\n                  SnackBar(content: Text('Toggled'), duration: Duration(milliseconds: 4000)),\n                );\n              },\n              onIcon: Icon(Icons.check_box, color: FlutterFlowTheme.of(context).primary, size: 24.0),\n              offIcon: Icon(Icons.check_box_outline_blank, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),\n            ),\n            ToggleIcon(\n              value: (_ffValues['9005'] as bool? ?? true),\n              onPressed: () async {\n                safeSetState(() { _ffValues['9005'] = !(_ffValues['9005'] as bool? ?? true); });\n              },\n              onIcon: Icon(Icons.star, color: FlutterFlowTheme.of(context).primary, size: 30.0),\n              offIcon: Icon(Icons.star_border, color: FlutterFlowTheme.of(context).secondaryText, size: 30.0),\n            ),\n            ToggleIcon(\n              value: (_ffValues['9006'] as bool? ?? false),\n              onPressed: () async {\n                safeSetState(() { _ffValues['9006'] = !(_ffValues['9006'] as bool? ?? false); });\n              },\n              onIcon: Icon(Icons.check_box, color: FlutterFlowTheme.of(context).primary, size: 24.0),\n              offIcon: Icon(Icons.check_box_outline_blank, color: FFAppState().tint, size: (FFAppState().value).toDouble()),\n            ),\n            badges.Badge(\n              badgeContent: Text((FFAppState().value).toString(), style: FlutterFlowTheme.of(context).bodySmall.override(color: Color(0xFFFFFFFF), fontSize: 11.0)),\n              showBadge: false,\n              shape: badges.BadgeShape.circle,\n              badgeColor: FlutterFlowTheme.of(context).primary,\n              elevation: 2.5,\n              padding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),\n              position: badges.BadgePosition.topStart(),\n              animationType: badges.BadgeAnimationType.scale,\n              toAnimate: true,\n              child:\n                Text('Inside',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n            ),\n            badges.Badge(badgeContent: Text('1', style: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: FlutterFlowTheme.of(context).primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),";
        assert_eq!(got, expected, "\n{got}");
    }

    /// Images and circle images in their main states: a network picture with Blur Hash, Mem Width, an error image, an
    /// alignment and the hero animation; a cached network picture with an error image, Mem Height, Box Fit contain
    /// and its own corners; an asset, expandable, sized in % and ∞; a cached picture whose path comes from a
    /// variable; Blur Hash and its string from variables over the sample photo, cached; the size, the radius and the
    /// error image from variables, expandable with the hero; a circle of an asset in %, cached and expandable; a
    /// circle with its diameter and path from variables and Mem Width. The code the generator wrote before they moved
    /// to the registry, with the page's imports.
    #[test]
    fn images_export_as_before() {
        use crate::model::{Align9, ImageFit, SizeMode, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let mut p = Project::blank("Images");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("hash", VarType::String, "LEHV6nWB2yk8"));
        p.app_state.push(crate::model::Variable::new("photo", VarType::ImagePath, "https://example.com/v.png"));
        let image = |id: u64, path: &str| { let mut n = Node::new(Kind::Image); n.id = id; *n.props.image_path_mut() = path.into(); *n.props.image_seed_mut() = 7; n };
        let mut blur = image(9101, "https://example.com/a.png");
        blur.props.spec.insert("blur_hash".into(), "true".into());
        blur.props.spec.insert("blur_hash_string".into(), "LEHV6nWB2yk8".into());
        blur.props.spec.insert("mem_w".into(), "300".into());
        blur.props.form_mut().error_image = true;
        blur.props.form_mut().image_align = Align9 { x: -1, y: 1 };
        blur.props.form_mut().hero = true;
        let mut cached = image(9102, "https://example.com/b.png");
        cached.props.form_mut().cached = true;
        cached.props.form_mut().error_image = true;
        cached.props.spec.insert("mem_h".into(), "200".into());
        *cached.props.image_fit_mut() = ImageFit::Contain;
        *cached.props.radius_mut() = 16.0;
        cached.props.spec.insert("radii".into(), "4,8,12,16".into());
        let mut asset = image(9103, "assets/images/photo.png");
        asset.props.form_mut().expandable = true;
        asset.props.width = 50.0;
        asset.props.spec.insert("width_unit".into(), "%".into());
        asset.props.height_mode = SizeMode::Fill;
        *asset.props.image_fit_mut() = ImageFit::FitWidth;
        let mut bound_path = image(9104, "https://example.com/c.png");
        bound_path.props.form_mut().cached = true;
        bound_path.props.form_mut().error_image = true;
        bind(&mut bound_path.props, "image_path", "photo", "ImagePath");
        let mut bound_blur = image(9105, "");
        bound_blur.props.form_mut().cached = true;
        bind(&mut bound_blur.props, "use_blur_hash", "flag", "Boolean");
        bind(&mut bound_blur.props, "blur_hash_string", "hash", "String");
        bind(&mut bound_blur.props, "error_image", "flag", "Boolean");
        let mut bound = image(9106, "https://example.com/d.png");
        bound.props.form_mut().expandable = true;
        bound.props.form_mut().hero = true;
        for (key, name, ty) in [("width", "value", "Double"), ("radius", "value", "Double"), ("error_image", "flag", "Boolean"), ("mem_width", "value", "Integer")] {
            bind(&mut bound.props, key, name, ty);
        }
        let mut circle = Node::new(Kind::CircleImage);
        circle.id = 9107;
        *circle.props.image_path_mut() = "assets/images/photo.png".into();
        circle.props.width = 30.0;
        circle.props.spec.insert("width_unit".into(), "%".into());
        circle.props.form_mut().cached = true;
        circle.props.form_mut().expandable = true;
        circle.props.spec.insert("mem_w".into(), "64".into());
        let mut bound_circle = Node::new(Kind::CircleImage);
        bound_circle.id = 9108;
        bound_circle.props.spec.insert("mem_w".into(), "120".into());
        *bound_circle.props.image_fit_mut() = ImageFit::Contain;
        bind(&mut bound_circle.props, "width", "value", "Double");
        bind(&mut bound_circle.props, "image_path", "photo", "ImagePath");
        p.pages[0].root.children = vec![blur, cached, asset, bound_path, bound_blur, bound, circle, bound_circle];
        let file = crate::codegen::page_file(&p, &p.pages[0]);
        let code = crate::codegen::all_files(&p).into_iter().find(|f| f.path == file.path).unwrap().text;
        let imports: Vec<&str> = code.lines().filter(|l| l.starts_with("import ")).collect();
        let start = code.find("Hero(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("\n          ],").unwrap();
        let got = &code[start..end];
        // Blur Hash gives OctoImage (memCacheWidth); Cached, CachedNetworkImage with memCacheHeight and errorWidget,
        // an Image (its path a variable) errorBuilder; a bound error image keeps errorBuilder; Mem Width from a variable is written; a circle of an asset
        // isn't cached (not a URL) but is expandable, and has no error image without Show Error Image on Failure.
        let expected = "            Hero(tag: 'image9101', transitionOnUserGestures: true, child:\n            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: OctoImage(placeholderBuilder: (context) => 'LEHV6nWB2yk8'.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage('LEHV6nWB2yk8'), fit: BoxFit.cover)), image: NetworkImage('https://example.com/a.png'), memCacheWidth: 300,\n              width: 200.0,\n              height: 200.0,\n              fit: BoxFit.cover,\n              alignment: Alignment(-1.0, 1.0),\n              errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),\n            )),\n            ),\n            ClipRRect(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0)), child: CachedNetworkImage(fadeInDuration: Duration.zero, fadeOutDuration: Duration.zero, imageUrl: 'https://example.com/b.png', memCacheHeight: 200,\n              width: 200.0,\n              height: 200.0,\n              fit: BoxFit.contain,\n              errorWidget: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),\n            )),\n            InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(context, MaterialPageRoute(builder: (context) => Scaffold(backgroundColor: Colors.black, body: GestureDetector(onTap: () => Navigator.pop(context), child: Center(child: InteractiveViewer(child:\n              Image.asset('assets/images/photo_4d6977d572e3f215.png', fit: BoxFit.contain))))))),\n              child:\n            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo_4d6977d572e3f215.png',\n              width: MediaQuery.sizeOf(context).width * 0.50,\n              height: double.infinity,\n              fit: BoxFit.fitWidth,\n            )),\n            ),\n            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: (FFAppState().photo).startsWith('http') ? NetworkImage(FFAppState().photo) : AssetImage(FFAppState().photo) as ImageProvider,\n              width: 200.0,\n              height: 200.0,\n              fit: BoxFit.cover,\n              errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),\n            )),\n            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: OctoImage(placeholderBuilder: (context) => FFAppState().hash.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage(FFAppState().hash), fit: BoxFit.cover)), image: CachedNetworkImageProvider('https://picsum.photos/seed/7/600'),\n              width: 200.0,\n              height: 200.0,\n              fit: BoxFit.cover,\n              errorBuilder: (FFAppState().flag) ? (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)) : null,\n            )),\n            InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(context, MaterialPageRoute(builder: (context) => Scaffold(backgroundColor: Colors.black, body: GestureDetector(onTap: () => Navigator.pop(context), child: Center(child: InteractiveViewer(child:\n              Image.network('https://example.com/d.png', cacheWidth: (FFAppState().value).toInt(), fit: BoxFit.contain))))))),\n              child:\n            Hero(tag: 'image9106', transitionOnUserGestures: true, child:\n            ClipRRect(borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), child: Image.network('https://example.com/d.png', cacheWidth: (FFAppState().value).toInt(),\n              width: (FFAppState().value).toDouble(),\n              height: 200.0,\n              fit: BoxFit.cover,\n              errorBuilder: (FFAppState().flag) ? (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)) : null,\n            )),\n            ),\n            ),\n            InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(context, MaterialPageRoute(builder: (context) => Scaffold(backgroundColor: Colors.black, body: GestureDetector(onTap: () => Navigator.pop(context), child: Center(child: InteractiveViewer(child:\n              Image.asset('assets/images/photo_4d6977d572e3f215.png', cacheWidth: 64, fit: BoxFit.contain))))))),\n              child:\n            Container(width: MediaQuery.sizeOf(context).width * 0.30, height: MediaQuery.sizeOf(context).width * 0.30, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),\n              child: Image.asset('assets/images/photo_4d6977d572e3f215.png', cacheWidth: 64, width: double.infinity, height: double.infinity, fit: BoxFit.cover),\n            ),\n            ),\n            Container(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),\n              child: Image(image: (FFAppState().photo).startsWith('http') ? NetworkImage(FFAppState().photo) : AssetImage(FFAppState().photo) as ImageProvider, width: double.infinity, height: double.infinity, fit: BoxFit.contain),\n            ),";
        assert_eq!(got, expected, "\n{got}");
        assert_eq!(imports, [
            "import '/flutter_flow/flutter_flow_theme.dart';",
            "import '/flutter_flow/flutter_flow_util.dart';",
            "import '/flutter_flow/flutter_flow_widgets.dart';",
            "import '/app_state.dart';",
            "import '/custom_code/actions/index.dart' as actions;",
            "import '/custom_code/functions/index.dart' as functions;",
            "import '/custom_code/widgets/index.dart' as custom_widgets;",
            "import '/actions/action_blocks.dart' as action_blocks;",
            "import 'package:flutter/material.dart';",
            "import 'package:cached_network_image/cached_network_image.dart';",
            "import 'package:octo_image/octo_image.dart';",
            "import 'package:flutter_blurhash/flutter_blurhash.dart';",
            "import 'package:flutter/scheduler.dart';",
            "import 'package:flutter/semantics.dart';",
            "import 'package:flutter/services.dart';",
            "import 'package:provider/provider.dart';",
        ]);
    }

    /// Buttons in their main states: a new Button with an action; an icon at the end with its padding and colour,
    /// Disable (with its condition from a variable, its colours) and the hover style, without the loading indicator,
    /// sized in %; a focus border, with the padding around it and an alignment; a theme widget style applied; the
    /// text and most rows from variables; a translated text with every text style setting, ∞ wide, its own corners.
    /// The code the generator wrote before Button moved to the registry.
    #[test]
    fn buttons_export_as_before() {
        use crate::model::{Action, ActionFlow, Align9, ColorRef, SizeMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let mut p = Project::blank("Buttons");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "home"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let plain = Node::new(Kind::Button).on_tap(Action::ShowSnackBar { message: "Tapped".into(), millis: 4000 });
        let mut icon = Node::new(Kind::Button).on_tap(Action::NavigateBack);
        *icon.props.icon_mut() = "star".into();
        *icon.props.icon_size_mut() = 18.0;
        icon.props.button_mut().icon_color = ColorRef::theme("Primary Text");
        icon.props.button_mut().icon_trailing = true;
        icon.props.button_mut().icon_padding = [4.0, 0.0, 0.0, 0.0];
        icon.props.button_mut().disable_options = true;
        bind(&mut icon.props, "disabled", "flag", "Boolean");
        icon.props.button_mut().disabled_color = ColorRef::theme("Alternate");
        icon.props.button_mut().disabled_text_color = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
        icon.props.button_mut().hover_style = true;
        icon.props.button_mut().hover_color = ColorRef::theme("Accent 1");
        icon.props.button_mut().hover_text_color = ColorRef::theme("Primary Text");
        icon.props.button_mut().hover_border_color = ColorRef::theme("Secondary");
        icon.props.button_mut().hover_elevation = Some(2.0);
        icon.props.button_mut().show_loading = false;
        icon.props.width_mode = SizeMode::Fixed;
        icon.props.width = 50.0;
        icon.props.spec.insert("width_unit".into(), "%".into());
        let mut focused = Node::new(Kind::Button);
        focused.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        focused.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, padding: 2.0, ..Default::default() });
        focused.props.spec.insert("outer_padding".into(), "4,8,4,8".into());
        *focused.props.align_mut() = Align9 { x: 0, y: 0 };
        let mut style = crate::theme_widgets::create(&p, Kind::Button);
        *style.props.fill_mut() = ColorRef::theme("Secondary");
        *style.props.border_color_mut() = ColorRef::theme("Primary");
        *style.props.border_width_mut() = 1.5;
        *style.props.radius_mut() = 20.0;
        *style.props.elevation_mut() = 3.0;
        style.props.padding = [24.0, 4.0, 24.0, 4.0];
        *style.props.style_mut() = "Body Large".into();
        p.theme.widgets.push(style.clone());
        let mut themed = Node::new(Kind::Button).on_tap(Action::NavigateBack);
        crate::theme_widgets::apply(&style, &mut themed);
        let mut bound = Node::new(Kind::Button);
        for (key, name, ty) in [("text", "name", "String"), ("color", "tint", "Color"), ("fill", "tint", "Color"), ("font_size", "value", "Double"), ("line_height", "value", "Double"),
            ("letter_spacing", "value", "Double"), ("elevation", "value", "Double"), ("border_color", "tint", "Color"), ("border_width", "value", "Double"), ("radius", "value", "Double"),
            ("width", "value", "Double"), ("height", "value", "Double"), ("icon", "name", "String"), ("icon_size", "value", "Double"), ("icon_color", "tint", "Color"), ("show_loading", "flag", "Boolean")] {
            bind(&mut bound.props, key, name, ty);
        }
        *bound.props.icon_mut() = "add".into();
        let mut translated = Node::new(Kind::Button).on_tap(Action::NavigateBack);
        *translated.props.text_mut() = "Réserver".into();
        *translated.props.style_mut() = "Label Large".into();
        translated.props.button_mut().font_family = "Inter".into();
        translated.props.button_mut().font_weight = 700;
        *translated.props.font_size_mut() = 18.0;
        *translated.props.italic_mut() = true;
        *translated.props.underline_mut() = true;
        translated.props.button_mut().strikethrough = true;
        translated.props.button_mut().letter_spacing = 0.5;
        translated.props.button_mut().line_height = 1.4;
        translated.props.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
        translated.props.width_mode = SizeMode::Fill;
        translated.props.height = 48.0;
        translated.props.spec.insert("radii".into(), "4,8,12,16".into());
        translated.props.padding = [8.0; 4];
        p.pages[0].root.children = vec![plain, icon, focused, themed, bound, translated];
        crate::settings::set_rows(&mut p, "lang.list", &[vec!["en".into()], vec!["fr".into()]]);
        let source = crate::localization::sources(&p).into_iter().find(|s| s.text == "Réserver").unwrap();
        crate::settings::set_rows(&mut p, "lang.translations", &[vec![source.key.clone(), "fr".into(), "Réserver (fr)".into()]]);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let start = code.find("FFButtonWidget(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("\n          ],").unwrap();
        let got = &code[start..end];
        // The variable on the width (and height) adds a SizedBox around the button as well as its own size; the icon
        // from a String variable keeps the icon chosen; the padding is FFButtonOptions' own, the padding around it is
        // spec "outer_padding"; the focus border wraps the button, outside its alignment and padding.
        let expected = "            FFButtonWidget(\n              onPressed: () async {\n                ScaffoldMessenger.of(context).hideCurrentSnackBar();\n                ScaffoldMessenger.of(context).showSnackBar(\n                  SnackBar(content: Text(FFLocalizations.of(context).getText('txt_d1a50e852b3314b7', fallback: 'Tapped', variables: {})), duration: Duration(milliseconds: 4000)),\n                );\n              },\n              text: FFLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),\n              options: FFButtonOptions(\n                iconPadding: EdgeInsets.all(0.0),\n                height: 40.0,\n                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),\n                color: FlutterFlowTheme.of(context).primary,\n                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),\n                elevation: 0.0,\n                borderRadius: BorderRadius.circular(8.0),\n              ),\n            ),\n            FFButtonWidget(\n              onPressed: (FFAppState().flag) ? null : () async {\n                context.safePop();\n              },\n              text: FFLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),\n              icon: Icon(Icons.star, size: 18.0),\n              showLoadingIndicator: false,\n              options: FFButtonOptions(\n                iconColor: FlutterFlowTheme.of(context).primaryText,\n                iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 0.0, 0.0),\n                iconAlignment: IconAlignment.end,\n                disabledColor: FlutterFlowTheme.of(context).alternate,\n                disabledTextColor: Color(0xFF112233),\n                hoverColor: FlutterFlowTheme.of(context).accent1,\n                hoverTextColor: FlutterFlowTheme.of(context).primaryText,\n                hoverBorderSide: BorderSide(color: FlutterFlowTheme.of(context).secondary, width: 1.0),\n                hoverElevation: 2.0,\n                width: MediaQuery.sizeOf(context).width * 0.50,\n                height: 40.0,\n                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),\n                color: FlutterFlowTheme.of(context).primary,\n                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),\n                elevation: 0.0,\n                borderRadius: BorderRadius.circular(8.0),\n              ),\n            ),\n            FFFocusIndicator(\n              border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0),\n              borderRadius: BorderRadius.circular(8.0),\n              padding: EdgeInsets.all(2.0),\n              child:\n              Padding(padding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 4.0, 8.0), child:\n                FFButtonWidget(\n                  onPressed: () async {\n                    context.safePop();\n                  },\n                  text: FFLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),\n                  options: FFButtonOptions(\n                    iconPadding: EdgeInsets.all(0.0),\n                    height: 40.0,\n                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),\n                    color: FlutterFlowTheme.of(context).primary,\n                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),\n                    elevation: 0.0,\n                    borderRadius: BorderRadius.circular(8.0),\n                  ),\n                ),\n              ),\n            ),\n            FFButtonWidget(\n              onPressed: () async {\n                context.safePop();\n              },\n              text: FFLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),\n              options: FFButtonOptions(\n                iconPadding: EdgeInsets.all(0.0),\n                height: 40.0,\n                padding: EdgeInsetsDirectional.fromSTEB(24.0, 4.0, 24.0, 4.0),\n                color: FlutterFlowTheme.of(context).secondary,\n                textStyle: FlutterFlowTheme.of(context).bodyLarge.override(color: Color(0xFFFFFFFF)),\n                elevation: 3.0,\n                borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 1.5),\n                borderRadius: BorderRadius.circular(20.0),\n              ),\n            ),\n            FFButtonWidget(\n              onPressed: () async {\n              },\n              text: FFAppState().name,\n              icon: Icon(Icons.add, size: (FFAppState().value).toDouble()),\n              showLoadingIndicator: FFAppState().flag,\n              options: FFButtonOptions(\n                iconColor: FFAppState().tint,\n                iconPadding: EdgeInsets.all(0.0),\n                width: (FFAppState().value).toDouble(),\n                height: (FFAppState().value).toDouble(),\n                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),\n                color: FFAppState().tint,\n                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()),\n                elevation: (FFAppState().value).toDouble(),\n                borderSide: BorderSide(color: FFAppState().tint, width: (FFAppState().value).toDouble()),\n                borderRadius: BorderRadius.circular((FFAppState().value).toDouble()),\n              ),\n            ),\n            FFButtonWidget(\n              onPressed: () async {\n                context.safePop();\n              },\n              text: FFLocalizations.of(context).getText('txt_cbd20f75d75e6136', fallback: 'Réserver', variables: {}),\n              options: FFButtonOptions(\n                iconPadding: EdgeInsets.all(0.0),\n                width: double.infinity,\n                height: 48.0,\n                padding: EdgeInsets.all(8.0),\n                color: FlutterFlowTheme.of(context).primary,\n                textStyle: FlutterFlowTheme.of(context).labelLarge.override(color: Color(0xFFFFFFFF), fontFamily: 'Inter', fontWeight: FontWeight.w700, fontSize: 18.0, fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),\n                elevation: 0.0,\n                borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0)),\n              ),\n            ),";
        assert_eq!(got, expected, "\n{got}");
    }

    /// Cards, tooltips and rich texts in their main states: a Card holding a Text; a Card with padding, its own
    /// corners, colour and elevation; a Card from variables without a child; a Card with a corner from a variable;
    /// tooltips (sharing Card's code before) with and without a child, shown on focus; a RichText of spans (plain,
    /// styled, tappable, from variables, a focus border with and without an action, a number from a variable)
    /// aligned with Max Lines; a tappable RichText with padding; a span outside a RichText; a component holding a
    /// RichText; a RichText of a project with Enable Text Selection. The code the generator wrote before Card,
    /// RichText and RichTextSpan moved to the registry, with the imports.
    #[test]
    fn cards_and_rich_texts_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, TextAlignment, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let text = |s: &str| { let mut t = Node::new(Kind::Text); *t.props.text_mut() = s.into(); t };
        let span = |s: &str| { let mut n = Node::new(Kind::RichTextSpan); *n.props.text_mut() = s.into(); n };
        let mut p = Project::blank("Rich");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let mut plain_card = Node::new(Kind::Card);
        plain_card.children.push(text("In card"));
        let mut styled_card = Node::new(Kind::Card);
        styled_card.props.padding = [8.0, 4.0, 8.0, 4.0];
        *styled_card.props.radius_mut() = 16.0;
        styled_card.props.spec.insert("radii".into(), "4,8,12,16".into());
        *styled_card.props.fill_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
        *styled_card.props.elevation_mut() = 3.0;
        styled_card.children.push(text("Padded"));
        let mut bound_card = Node::new(Kind::Card);
        for (key, name, ty) in [("fill", "tint", "Color"), ("elevation", "value", "Double"), ("radius", "value", "Double")] {
            bind(&mut bound_card.props, key, name, ty);
        }
        let mut corner_card = Node::new(Kind::Card);
        bind(&mut corner_card.props, "radius_tl", "value", "Double");
        corner_card.props.padding = [6.0; 4];
        corner_card.children.push(text("Corner"));
        corner_card.children.push(text("Second, not exported"));
        let mut tooltip = Node::new(Kind::Tooltip);
        *tooltip.props.text_mut() = "Help".into();
        tooltip.children.push(text("Hover me"));
        let mut focus_tooltip = Node::new(Kind::Tooltip);
        focus_tooltip.props.spec.insert("focus".into(), "true".into());
        let mut rich = Node::new(Kind::RichText);
        rich.id = 9301;
        *rich.props.style_mut() = "Title Large".into();
        *rich.props.text_align_mut() = TextAlignment::Center;
        *rich.props.max_lines_mut() = 2;
        *rich.props.font_size_mut() = 20.0;
        *rich.props.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        rich.props.button_mut().font_family = "Inter".into();
        rich.props.button_mut().font_weight = 700;
        rich.props.button_mut().line_height = 1.4;
        rich.props.button_mut().letter_spacing = 0.5;
        bind(&mut rich.props, "max_lines", "value", "Integer");
        let mut styled = span("bold");
        *styled.props.color_mut() = ColorRef::theme("Primary");
        *styled.props.font_size_mut() = 18.0;
        *styled.props.bold_mut() = true;
        *styled.props.italic_mut() = true;
        *styled.props.underline_mut() = true;
        let mut tappable = span(" tap me");
        tappable.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Span".into(), millis: 4000 }, Action::NavigateBack] });
        let mut bound = span("Name");
        bind(&mut bound.props, "text", "name", "String");
        bind(&mut bound.props, "color", "tint", "Color");
        bind(&mut bound.props, "font_size", "value", "Double");
        let focus = crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() };
        let mut focused = span("focused");
        focused.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        focused.inspector.focus_border = Some(focus.clone());
        // Without an action a span shows no focus border; with one, a dashed border and its padding.
        let mut focused_still = span("still");
        focused_still.inspector.focus_border = Some(focus.clone());
        let mut dashed = span("dashed");
        dashed.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        dashed.inspector.focus_border = Some(crate::inspector::FocusBorder { padding: 2.0, style: crate::inspector::FocusBorderStyle::Dashed, dash_length: Some(4.0), ..focus.clone() });
        let mut number = span("n");
        bind(&mut number.props, "text", "value", "Double");
        rich.children = vec![span("Hello "), styled, tappable, bound, focused, focused_still, dashed, number];
        let mut tapped_rich = Node::new(Kind::RichText).on_tap(Action::NavigateBack);
        tapped_rich.props.padding = [4.0; 4];
        tapped_rich.children.truncate(2);
        let mut column = Node::new(Kind::Column);
        column.children.push(span("lost"));
        p.pages[0].root.children = vec![plain_card, styled_card, bound_card, corner_card, tooltip, focus_tooltip, rich, tapped_rich, column];
        let mut component = crate::model::Component { id: 9310, name: "RichCard".into(), root: Node::new(Kind::Column) };
        let mut in_component = Node::new(Kind::RichText);
        in_component.children.truncate(1);
        component.root.children.push(in_component);
        p.components.push(component);
        let files = crate::codegen::all_files(&p);
        let page = crate::codegen::page_file(&p, &p.pages[0]);
        let code = files.iter().find(|f| f.path == page.path).unwrap().text.clone();
        let imports: Vec<&str> = code.lines().filter(|l| l.starts_with("import ")).collect();
        let start = code.find("Card(").map(|i| code[..i].rfind('\n').unwrap() + 1).unwrap();
        let end = start + code[start..].find("\n          ],").unwrap();
        let got = &code[start..end];
        let component_code = files.iter().find(|f| f.path.contains("rich_card")).unwrap().text.clone();
        // Selectable: the RichText joins the app's SelectionArea.
        p.settings.insert("app.text_selection".into(), "true".into());
        p.pages[0].root.children.truncate(7);
        p.pages[0].root.children.drain(..6);
        p.components.clear();
        let selectable = crate::codegen::page_file(&p, &p.pages[0]).text;
        let s_start = selectable.find("Builder(").map(|i| selectable[..i].rfind('\n').unwrap() + 1).unwrap();
        let s_end = s_start + selectable[s_start..].find("\n          ],").unwrap();
        let selectable_got = &selectable[s_start..s_end];
        // A Card writes its first child only; a span outside a RichText is `const SizedBox()`; the RichText's own
        // Font Size, Text Color, Font Family, Font Weight, Line Height and Letter Spacing aren't exported, nor
        // the variable on its Max Lines.
        let expected = "            Card(\n              clipBehavior: Clip.antiAliasWithSaveLayer,\n              color: FlutterFlowTheme.of(context).secondaryBackground,\n              elevation: 0.0,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),\n              child:\n                Text('In card',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n            ),\n            Card(\n              clipBehavior: Clip.antiAliasWithSaveLayer,\n              color: Color(0xFF112233),\n              elevation: 3.0,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),\n              child:\n                Padding(padding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), child:\n                  Text('Padded',\n                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                  ),\n                ),\n            ),\n            Card(\n              clipBehavior: Clip.antiAliasWithSaveLayer,\n              color: FFAppState().tint,\n              elevation: (FFAppState().value).toDouble(),\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),\n            ),\n            Card(\n              clipBehavior: Clip.antiAliasWithSaveLayer,\n              color: FlutterFlowTheme.of(context).secondaryBackground,\n              elevation: 0.0,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular((FFAppState().value).toDouble()), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(8.0), bottomRight: Radius.circular(8.0))),\n              child:\n                Padding(padding: EdgeInsets.all(6.0), child:\n                  Text('Corner',\n                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                  ),\n                ),\n            ),\n            AlignedTooltip(\n              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Help', style: FlutterFlowTheme.of(context).bodyLarge)),\n              triggerMode: TooltipTriggerMode.tap,\n              preferredDirection: AxisDirection.down,\n              backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,\n              elevation: 4.0,\n              borderRadius: BorderRadius.circular(8.0),\n              offset: 4.0,\n              tailBaseWidth: 24.0,\n              tailLength: 12.0,\n              waitDuration: const Duration(milliseconds: 100),\n              showDuration: const Duration(milliseconds: 1500),\n              child:\n                Text('Hover me',\n                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),\n                ),\n            ),\n            FFTooltipOnFocus(builder: (tooltipController) =>\n            AlignedTooltip(\n              controller: tooltipController,\n              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).bodyLarge)),\n              triggerMode: TooltipTriggerMode.tap,\n              preferredDirection: AxisDirection.down,\n              backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,\n              elevation: 4.0,\n              borderRadius: BorderRadius.circular(8.0),\n              offset: 4.0,\n              tailBaseWidth: 24.0,\n              tailLength: 12.0,\n              waitDuration: const Duration(milliseconds: 100),\n              showDuration: const Duration(milliseconds: 1500),\n              child: const SizedBox(),\n            ),\n            ),\n            RichText(\n              textScaler: MediaQuery.of(context).textScaler,\n              text: TextSpan(\n                children: [\n                  TextSpan(\n                    text: 'Hello ',\n                    style: FlutterFlowTheme.of(context).bodyMedium,\n                  ),\n                  TextSpan(\n                    text: 'bold',\n                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: 18.0, fontWeight: FontWeight.w700, fontStyle: FontStyle.italic, decoration: TextDecoration.underline),\n                  ),\n                  TextSpan(\n                    text: ' tap me',\n                    style: FlutterFlowTheme.of(context).bodyMedium,\n                    mouseCursor: SystemMouseCursors.click,\n                    recognizer: TapGestureRecognizer()..onTap = () async {\n                      ScaffoldMessenger.of(context).hideCurrentSnackBar();\n                      ScaffoldMessenger.of(context).showSnackBar(\n                        SnackBar(content: Text('Span'), duration: Duration(milliseconds: 4000)),\n                      );\n                      context.safePop();\n                    },\n                  ),\n                  TextSpan(\n                    text: FFAppState().name,\n                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble()),\n                  ),\n                  WidgetSpan(\n                    alignment: PlaceholderAlignment.baseline,\n                    baseline: TextBaseline.alphabetic,\n                    child: FFFocusIndicator(\n                      onTap: () async {\n                        context.safePop();\n                      },\n                      border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0),\n                      borderRadius: BorderRadius.circular(8.0),\n                      child: Text('focused', style: FlutterFlowTheme.of(context).bodyMedium,),\n                    ),\n                  ),\n                  TextSpan(\n                    text: 'still',\n                    style: FlutterFlowTheme.of(context).bodyMedium,\n                  ),\n                  WidgetSpan(\n                    alignment: PlaceholderAlignment.baseline,\n                    baseline: TextBaseline.alphabetic,\n                    child: FFFocusIndicator(\n                      onTap: () async {\n                        context.safePop();\n                      },\n                      border: FlutterFlowStyledBorder(side: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), style: FlutterFlowDashStyle.dashed, dashLength: 4.0),\n                      borderRadius: BorderRadius.circular(8.0),\n                      padding: EdgeInsets.all(2.0),\n                      child: Text('dashed', style: FlutterFlowTheme.of(context).bodyMedium,),\n                    ),\n                  ),\n                  TextSpan(\n                    text: (FFAppState().value).toString(),\n                    style: FlutterFlowTheme.of(context).bodyMedium,\n                  ),\n                ],\n                style: FlutterFlowTheme.of(context).titleLarge.override(color: Color(0xFFFF5722), fontSize: 20.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40),\n              ),\n              textAlign: TextAlign.center,\n              maxLines: (FFAppState().value).toInt(),\n            ),\n            InkWell(\n              onTap: () async {\n                context.safePop();\n              },\n              child:\n              Padding(padding: EdgeInsets.all(4.0), child:\n                RichText(\n                  textScaler: MediaQuery.of(context).textScaler,\n                  text: TextSpan(\n                    children: [\n                      TextSpan(\n                        text: 'RichText allows for various styles and features to be customized within one set of text, such as ',\n                        style: FlutterFlowTheme.of(context).bodyMedium,\n                      ),\n                      TextSpan(\n                        text: 'bold',\n                        style: FlutterFlowTheme.of(context).bodyMedium.override(fontWeight: FontWeight.w700),\n                      ),\n                    ],\n                    style: FlutterFlowTheme.of(context).bodyMedium,\n                  ),\n                ),\n              ),\n            ),\n            Column(\n              mainAxisSize: MainAxisSize.max,\n              mainAxisAlignment: MainAxisAlignment.start,\n              crossAxisAlignment: CrossAxisAlignment.start,\n              children: <Widget>[\n                const SizedBox(),\n              ],\n            ),";
        assert_eq!(got, expected, "\n{got}");
        assert_eq!(imports, [
            "import '/flutter_flow/flutter_flow_theme.dart';",
            "import '/flutter_flow/flutter_flow_util.dart';",
            "import '/flutter_flow/flutter_flow_widgets.dart';",
            "import '/app_state.dart';",
            "import '/custom_code/actions/index.dart' as actions;",
            "import '/custom_code/functions/index.dart' as functions;",
            "import '/custom_code/widgets/index.dart' as custom_widgets;",
            "import '/actions/action_blocks.dart' as action_blocks;",
            "import '/components/rich_card_widget.dart';",
            "import 'package:flutter/gestures.dart';",
            "import '/flutter_flow/flutter_flow_focusable_action_detector.dart';",
            "import '/flutter_flow/flutter_flow_styled_border.dart';",
            "import 'package:flutter/material.dart';",
            "import 'package:flutter/scheduler.dart';",
            "import 'package:flutter/semantics.dart';",
            "import 'package:flutter/services.dart';",
            "import 'package:provider/provider.dart';",
        ]);
        let expected_component = "import '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/flutter_flow_widgets.dart';\nimport '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\nimport '/custom_code/widgets/index.dart' as custom_widgets;\nimport '/actions/action_blocks.dart' as action_blocks;\nimport 'package:flutter/gestures.dart';\nimport 'package:flutter/material.dart';\nimport 'package:flutter/services.dart';\n\nclass RichCardWidget extends StatefulWidget {\n  const RichCardWidget({super.key});\n\n\n  @override\n  State<RichCardWidget> createState() => _RichCardWidgetState();\n}\n\nclass _RichCardWidgetState extends State<RichCardWidget> {\n  final Map<String, FocusNode> _ffFocus = {};\n  final Map<String, dynamic> _ffSignatures = {};\n  final Map<String, dynamic> _ffEventSubscriptions = {};\n  final Map<String, PageController> _ffPageControllers = {};\n  final Map<String, ScrollController> _ffScrollControllers = {};\n  void _ffVariableChanged() { if (mounted) setState(() {}); }\n  @override\n  void dispose() {\n    ffVariableServices.removeListener(_ffVariableChanged);\n    for (final node in _ffFocus.values) { node.dispose(); }\n    for (final signature in _ffSignatures.values) { signature.dispose(); }\n    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }\n    for (final controller in _ffPageControllers.values) { controller.dispose(); }\n    for (final controller in _ffScrollControllers.values) { controller.dispose(); }\n    super.dispose();\n  }\n  @override\n  void initState() { super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }\n  @override\n  Widget build(BuildContext context) {\n    return\n    Column(\n      mainAxisSize: MainAxisSize.max,\n      mainAxisAlignment: MainAxisAlignment.start,\n      crossAxisAlignment: CrossAxisAlignment.start,\n      children: <Widget>[\n        RichText(\n          textScaler: MediaQuery.of(context).textScaler,\n          text: TextSpan(\n            children: [\n              TextSpan(\n                text: 'RichText allows for various styles and features to be customized within one set of text, such as ',\n                style: FlutterFlowTheme.of(context).bodyMedium,\n              ),\n            ],\n            style: FlutterFlowTheme.of(context).bodyMedium,\n          ),\n        ),\n      ],\n    );\n  }\n}\n";
        assert_eq!(component_code, expected_component, "\n{component_code}");
        let expected_selectable = "            Builder(builder: (context) {\n              final selectionRegistrar = SelectionContainer.maybeOf(context);\n              final richText = RichText(\n                textScaler: MediaQuery.of(context).textScaler,\n                selectionRegistrar: selectionRegistrar,\n                selectionColor: DefaultSelectionStyle.of(context).selectionColor ?? DefaultSelectionStyle.defaultColor,\n                text: TextSpan(\n                  children: [\n                    TextSpan(\n                      text: 'Hello ',\n                      style: FlutterFlowTheme.of(context).bodyMedium,\n                    ),\n                    TextSpan(\n                      text: 'bold',\n                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: 18.0, fontWeight: FontWeight.w700, fontStyle: FontStyle.italic, decoration: TextDecoration.underline),\n                    ),\n                    TextSpan(\n                      text: ' tap me',\n                      style: FlutterFlowTheme.of(context).bodyMedium,\n                      mouseCursor: SystemMouseCursors.click,\n                      recognizer: TapGestureRecognizer()..onTap = () async {\n                        ScaffoldMessenger.of(context).hideCurrentSnackBar();\n                        ScaffoldMessenger.of(context).showSnackBar(\n                          SnackBar(content: Text('Span'), duration: Duration(milliseconds: 4000)),\n                        );\n                        context.safePop();\n                      },\n                    ),\n                    TextSpan(\n                      text: FFAppState().name,\n                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble()),\n                    ),\n                    WidgetSpan(\n                      alignment: PlaceholderAlignment.baseline,\n                      baseline: TextBaseline.alphabetic,\n                      child: FFFocusIndicator(\n                        onTap: () async {\n                          context.safePop();\n                        },\n                        border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0),\n                        borderRadius: BorderRadius.circular(8.0),\n                        child: Text('focused', style: FlutterFlowTheme.of(context).bodyMedium,),\n                      ),\n                    ),\n                    TextSpan(\n                      text: 'still',\n                      style: FlutterFlowTheme.of(context).bodyMedium,\n                    ),\n                    WidgetSpan(\n                      alignment: PlaceholderAlignment.baseline,\n                      baseline: TextBaseline.alphabetic,\n                      child: FFFocusIndicator(\n                        onTap: () async {\n                          context.safePop();\n                        },\n                        border: FlutterFlowStyledBorder(side: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), style: FlutterFlowDashStyle.dashed, dashLength: 4.0),\n                        borderRadius: BorderRadius.circular(8.0),\n                        padding: EdgeInsets.all(2.0),\n                        child: Text('dashed', style: FlutterFlowTheme.of(context).bodyMedium,),\n                      ),\n                    ),\n                    TextSpan(\n                      text: (FFAppState().value).toString(),\n                      style: FlutterFlowTheme.of(context).bodyMedium,\n                    ),\n                  ],\n                  style: FlutterFlowTheme.of(context).titleLarge.override(color: Color(0xFFFF5722), fontSize: 20.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40),\n                ),\n                textAlign: TextAlign.center,\n                maxLines: (FFAppState().value).toInt(),\n              );\n              if (selectionRegistrar == null) {\n                return richText;\n              }\n              return MouseRegion(\n                cursor: DefaultSelectionStyle.of(context).mouseCursor ?? SystemMouseCursors.text,\n                child: richText,\n              );\n            }),";
        assert_eq!(selectable_got, expected_selectable, "\n{selectable_got}");
    }

    /// The layout widgets' problems, in the order the issues list gives them: nested dynamic children below a
    /// Column, Row, Flex, Stack, Wrap, ListView and GridView, nested primary scrollables, a Row whose children hold
    /// a RichTextSpan. The list FlowApp::issues gave before Row, Column and Flex moved to the registry.
    #[test]
    fn layout_issues_come_as_before() {
        let level = |kind: Kind, child: Option<Node>| {
            let mut n = Node::new(kind);
            n.inspector.dynamic = Some(Default::default());
            if let Some(c) = child { n.children.push(c); }
            n
        };
        let deep = |kind: Kind| level(kind, Some(level(Kind::Column, Some(level(Kind::Row, Some(level(Kind::Flex, None)))))));
        let mut p = Project::blank("Issues");
        for kind in [Kind::Column, Kind::Row, Kind::Flex, Kind::Stack, Kind::Wrap, Kind::ListView, Kind::GridView] {
            p.pages[0].root.children.push(deep(kind));
        }
        let mut outer = Node::new(Kind::Column);
        outer.props.scroll_mut().scrollable = true;
        let mut inner = Node::new(Kind::Column);
        inner.props.scroll_mut().scrollable = true;
        let mut list = Node::new(Kind::ListView);
        list.inspector.widget_fields.insert("primary".into(), crate::bindings::Input::literal(crate::model::VarType::Boolean, "true"));
        inner.children.push(list);
        outer.children.push(inner);
        p.pages[0].root.children.push(outer);
        let mut row = deep(Kind::Row);
        row.children.push(Node::new(Kind::RichTextSpan));
        p.pages[0].root.children.push(row);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        // The widgets' ids depend on the tests run before (new_id): « #12 » is written « #… ».
        let ids = regex::Regex::new(r"#\d+:").unwrap();
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, _)| ids.replace(&format!("{severity} {message}"), "#…:").into_owned()).collect();
        // The page's root Column warns too (its children hold the nested levels).
        let expected = [
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Stack #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Wrap #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › ListView #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › GridView #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Column #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Row #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "2 HomePage › Flex #…: choose a list, a valid variable name and a child template for Generate Dynamic Children.",
            "1 Column has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Column has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Row has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Flex has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Stack has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Wrap has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 List View has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Grid View has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
            "1 Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary.",
            "1 Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary.",
            "2 RichTextSpan can only be used as a child of RichText.",
            "1 Row has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// Checkboxes, switches and their list tiles in their main states: On Toggled On / Off actions; a circular,
    /// standard check disabled by a variable with its colour; a check with its value, colours and radius from
    /// variables and Disable Options without a condition; a focus border with an On Changed action; a switch with
    /// both actions; an Android switch disabled by a variable with its state colours; a switch from variables;
    /// Disable Options without colours; list tiles new, styled (title look, no subtitle, dense, leading, a corner from
    /// a variable, circular, disabled by a variable), from variables (title, subtitle, their looks, the colours), with
    /// state colours. The whole page file the generator wrote before they moved to the registry (its state lines).
    #[test]
    fn form_toggles_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, TextAlignment, TextOverflowMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let flow = |trigger: Trigger, actions: Vec<Action>| ActionFlow { trigger, actions };
        let node = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
        let mut p = Project::blank("Toggles");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let mut plain = node(Kind::Checkbox, 9101);
        plain.flows.push(flow(Trigger::OnToggledOn, vec![Action::ShowSnackBar { message: "On".into(), millis: 4000 }]));
        plain.flows.push(flow(Trigger::OnToggledOff, vec![Action::NavigateBack]));
        let mut circular = node(Kind::Checkbox, 9102);
        circular.props.form_mut().circular_check = true;
        circular.props.form_mut().density = "Standard".into();
        *circular.props.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        circular.props.form_mut().check_border_color = ColorRef::theme("Secondary");
        circular.props.form_mut().check_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        circular.props.form_mut().disable_options = true;
        bind(&mut circular.props, "disabled", "flag", "Boolean");
        circular.props.form_mut().disabled_colors[0] = ColorRef::theme("Alternate");
        let mut bound_check = node(Kind::Checkbox, 9103);
        bound_check.props.form_mut().check_radius = 6.0;
        for (key, name, ty) in [("checked", "flag", "Boolean"), ("color", "tint", "Color"), ("check_border", "tint", "Color"), ("check_color", "tint", "Color"), ("radius", "value", "Double")] {
            bind(&mut bound_check.props, key, name, ty);
        }
        bound_check.props.form_mut().disable_options = true;
        bound_check.props.form_mut().disabled_colors[0] = ColorRef::theme("Secondary Text");
        let mut focused = node(Kind::Checkbox, 9104);
        *focused.props.checked_mut() = false;
        focused.flows.push(flow(Trigger::OnChanged, vec![Action::NavigateBack]));
        focused.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
        let mut switch = node(Kind::Switch, 9105);
        switch.flows.push(flow(Trigger::OnToggledOn, vec![Action::ShowSnackBar { message: "On".into(), millis: 4000 }]));
        switch.flows.push(flow(Trigger::OnToggledOff, vec![Action::ShowSnackBar { message: "Off".into(), millis: 2000 }]));
        let mut android = node(Kind::Switch, 9106);
        android.props.form_mut().platform_android = true;
        android.props.form_mut().disable_options = true;
        bind(&mut android.props, "disabled", "flag", "Boolean");
        android.props.form_mut().disabled_colors = [ColorRef::theme("Alternate"), ColorRef::theme("Secondary Text"), ColorRef::None, ColorRef::Custom([0x44, 0x55, 0x66, 0xFF])];
        android.props.form_mut().inactive_thumb_color = ColorRef::None;
        let mut bound_switch = node(Kind::Switch, 9107);
        for (key, name, ty) in [("checked", "flag", "Boolean"), ("color", "tint", "Color"), ("active_track", "tint", "Color"), ("inactive_track", "tint", "Color"), ("inactive_thumb", "tint", "Color")] {
            bind(&mut bound_switch.props, key, name, ty);
        }
        let mut colorless = node(Kind::Switch, 9108);
        *colorless.props.checked_mut() = false;
        colorless.props.form_mut().disable_options = true;
        let mut tile = node(Kind::CheckboxListTile, 9109);
        tile.flows.push(flow(Trigger::OnToggledOn, vec![Action::NavigateBack]));
        let mut styled_tile = node(Kind::CheckboxListTile, 9110);
        *styled_tile.props.text_mut() = "It's done".into();
        styled_tile.props.label_mut().clear();
        *styled_tile.props.fill_mut() = ColorRef::None;
        let t = &mut styled_tile.props.list_tile_mut().title;
        t.style = "Headline Small".into();
        t.family = "Inter".into();
        t.weight = 700;
        t.italic = true;
        t.underline = true;
        t.strike = true;
        t.size = 22.0;
        t.color = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        t.line_height = 1.4;
        t.letter_spacing = 0.5;
        t.align = TextAlignment::Center;
        t.shadows = vec![[2.0, 2.0, 4.0]];
        t.overflow = Some(TextOverflowMode::Ellipsis);
        styled_tile.props.list_tile_mut().dense = true;
        styled_tile.props.list_tile_mut().leading = true;
        styled_tile.props.list_tile_mut().content_padding = None;
        styled_tile.props.list_tile_mut().radius = None;
        bind(&mut styled_tile.props, "radius_tl", "value", "Double");
        styled_tile.props.form_mut().circular_check = true;
        styled_tile.props.form_mut().density = "Standard".into();
        styled_tile.props.form_mut().check_radius = 9.0;
        styled_tile.props.form_mut().disable_options = true;
        bind(&mut styled_tile.props, "disabled", "flag", "Boolean");
        styled_tile.props.form_mut().disabled_colors[0] = ColorRef::theme("Alternate");
        let mut bound_tile = node(Kind::CheckboxListTile, 9111);
        for (key, name, ty) in [("checked", "flag", "Boolean"), ("fill", "tint", "Color"), ("text", "name", "String"), ("label", "name", "String"), ("title_font_size", "value", "Double"),
            ("title_text_color", "tint", "Color"), ("subtitle_line_height", "value", "Double"), ("subtitle_letter_spacing", "value", "Double"), ("color", "tint", "Color"),
            ("check_border", "tint", "Color"), ("check_color", "tint", "Color")] {
            bind(&mut bound_tile.props, key, name, ty);
        }
        bound_tile.props.list_tile_mut().subtitle.size = 12.0;
        bound_tile.props.list_tile_mut().content_padding = Some([16.0, 4.0, 8.0, 2.0]);
        let mut switch_tile = node(Kind::SwitchListTile, 9112);
        *switch_tile.props.checked_mut() = false;
        switch_tile.flows.push(flow(Trigger::OnToggledOff, vec![Action::NavigateBack]));
        let mut state_tile = node(Kind::SwitchListTile, 9113);
        state_tile.props.form_mut().platform_android = true;
        state_tile.props.form_mut().inactive_thumb_color = ColorRef::theme("Accent 1");
        state_tile.props.form_mut().inactive_track_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        state_tile.props.form_mut().disable_options = true;
        bind(&mut state_tile.props, "disabled", "flag", "Boolean");
        state_tile.props.form_mut().disabled_colors = [ColorRef::theme("Alternate"), ColorRef::None, ColorRef::Custom([0x44, 0x55, 0x66, 0xFF]), ColorRef::None];
        state_tile.props.label_mut().clear();
        bind(&mut state_tile.props, "label", "name", "String");
        state_tile.props.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
        state_tile.props.list_tile_mut().leading = true;
        let mut bound_switch_tile = node(Kind::SwitchListTile, 9114);
        *bound_switch_tile.props.fill_mut() = ColorRef::None;
        for (key, name, ty) in [("fill", "tint", "Color"), ("active_track", "tint", "Color"), ("inactive_thumb", "tint", "Color"), ("inactive_track", "tint", "Color"), ("radius_br", "value", "Double"),
            ("subtitle_font_size", "value", "Double"), ("subtitle_text_color", "tint", "Color"), ("title_line_height", "value", "Double"), ("title_letter_spacing", "value", "Double")] {
            bind(&mut bound_switch_tile.props, key, name, ty);
        }
        bound_switch_tile.props.list_tile_mut().title.size = 18.0;
        bound_switch_tile.props.form_mut().disable_options = true;
        p.pages[0].root.children = vec![plain, circular, bound_check, focused, switch, android, bound_switch, colorless, tile, styled_tile, bound_tile, switch_tile, state_tile, bound_switch_tile];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = include_str!("../../golden/widgets/form_toggles.dart");
        assert_eq!(got, expected, "\n{got}");
    }

    /// DropDowns, RadioButtons, ChoiceChips and CheckboxGroups in their main states: an On Selected action on each;
    /// options from a list variable; a DropDown with every setting (labels, multi select, search, max height,
    /// margin, the text style, colours, border, focus colour, offset, icon) and variables on its hint, width, colours
    /// and sizes; a DropDown without icon and with a transparent fill; RadioButtons styled, laid out horizontally,
    /// disabled, with a focus border (around the button only, then with its text), the selected text style off or
    /// sized, colours unset or from variables; ChoiceChips with icons, a chip style changed, an option, the initial
    /// option, Require Selection and the spacing from variables, disabled; CheckboxGroups with options initially
    /// selected, disabled from a variable, styled, their colours from variables. The whole page file the generator
    /// wrote before they moved to the registry.
    #[test]
    fn form_options_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, TextAlignment, TextOverflowMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let spec = |p: &mut WidgetProps, entries: &[(&str, &str)]| {
            for (key, value) in entries { p.spec.insert((*key).into(), (*value).into()); }
        };
        let styled = |p: &mut WidgetProps| {
            *p.style_mut() = "Title Medium".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 700;
            *p.italic_mut() = true;
            *p.font_size_mut() = 18.0;
            *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
            p.button_mut().line_height = 1.4;
            p.button_mut().letter_spacing = 0.5;
            *p.text_align_mut() = TextAlignment::Center;
            p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
            *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
        };
        let selected = |n: &mut Node, actions: Vec<Action>| n.flows.push(ActionFlow { trigger: Trigger::OnSelected, actions });
        let node = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
        let mut p = Project::blank("Options");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let mut names = crate::model::Variable::new("names", VarType::String, "[\"A\",\"B\"]");
        names.is_list = true;
        p.app_state.push(names);
        let snack = |m: &str| vec![Action::ShowSnackBar { message: m.into(), millis: 4000 }];

        let mut drop = node(Kind::DropDown, 9201);
        selected(&mut drop, snack("Picked"));
        let mut full_drop = node(Kind::DropDown, 9202);
        selected(&mut full_drop, vec![Action::NavigateBack]);
        styled(&mut full_drop.props);
        *full_drop.props.options_mut() = vec!["Red".into(), "It's".into()];
        full_drop.props.form_mut().initial_option = " Red ".into();
        full_drop.props.form_mut().disabled = true;
        spec(&mut full_drop.props, &[("option_labels", "true"), ("option_label_list", "Rouge\nC'est"), ("multi", "true"), ("search", "true"), ("search_hint", "Find…"), ("max_h", "240"),
            ("margin", "4,2,4,2"), ("fill", "Accent 1"), ("elevation", "6.5"), ("border_w", "1.5"), ("focus_border", "#e53935ff"), ("hides_underline", "true"), ("fix_position", "true"),
            ("offset_x", "4"), ("icon", "expand_more"), ("icon_size", "18"), ("icon_color", "Primary")]);
        *full_drop.props.border_color_mut() = ColorRef::theme("Secondary");
        *full_drop.props.radius_mut() = 12.0;
        let mut bound_drop = node(Kind::DropDown, 9203);
        for (key, name, ty) in [("options", "names", "String"), ("hint", "name", "String"), ("width", "value", "Double"), ("fill", "tint", "Color"), ("border_color", "tint", "Color"),
            ("radius", "value", "Double"), ("elevation", "value", "Double"), ("border_w", "value", "Double"), ("focus_border", "tint", "Color"), ("search_hint", "name", "String"),
            ("icon_size", "value", "Double"), ("icon_color", "tint", "Color"), ("font_size", "value", "Double"), ("color", "tint", "Color"), ("initial_option", "name", "String")] {
            bind(&mut bound_drop.props, key, name, ty);
        }
        spec(&mut bound_drop.props, &[("search", "true"), ("offset_y", "8")]);
        let mut bare_drop = node(Kind::DropDown, 9204);
        spec(&mut bare_drop.props, &[("fill", ""), ("icon", ""), ("option_labels", "true"), ("max_h", "")]);
        bare_drop.props.hint_mut().clear();
        bare_drop.props.form_mut().initial_option = "  ".into();

        let mut radio = node(Kind::RadioButton, 9211);
        selected(&mut radio, snack("Chosen"));
        let mut styled_radio = node(Kind::RadioButton, 9212);
        styled(&mut styled_radio.props);
        bind(&mut styled_radio.props, "options", "names", "String");
        styled_radio.props.form_mut().initial_option.clear();
        spec(&mut styled_radio.props, &[("selected.custom", "false"), ("height", "40.0"), ("width", "120"), ("spacing", "6"), ("margin", "8,4,8,4"), ("axis", "Horizontal"), ("align", "Center"),
            ("position", "Right"), ("selected_color", "Secondary"), ("unselected_color", ""), ("allow_unselected", "true"), ("disable", "true")]);
        selected(&mut styled_radio, vec![Action::NavigateBack]);
        styled_radio.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, padding: 4.0, border_text: false, ..Default::default() });
        let mut sized_radio = node(Kind::RadioButton, 9213);
        *sized_radio.props.options_mut() = vec!["It's".into(), "B".into()];
        sized_radio.props.form_mut().initial_option = "It's".into();
        spec(&mut sized_radio.props, &[("selected.style", "Title Small"), ("selected.size", "17"), ("selected.color", "#11223380"), ("align", "End")]);
        selected(&mut sized_radio, snack("Sized"));
        sized_radio.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(1.0), color: ColorRef::theme("Secondary"), radius: 4.0, border_text: true, ..Default::default() });
        let mut bound_radio = node(Kind::RadioButton, 9214);
        for (key, name, ty) in [("selected_color", "tint", "Color"), ("unselected_color", "tint", "Color"), ("selected.color", "tint", "Color"), ("font_size", "value", "Double"), ("color", "tint", "Color")] {
            bind(&mut bound_radio.props, key, name, ty);
        }

        let mut chips = node(Kind::ChoiceChips, 9221);
        selected(&mut chips, snack("Chip"));
        let mut bound_chips = node(Kind::ChoiceChips, 9222);
        for (key, name, ty) in [("options", "names", "String"), ("initial_option", "name", "String"), ("require_selection", "flag", "Boolean"), ("spacing", "value", "Double")] {
            bind(&mut bound_chips.props, key, name, ty);
        }
        bound_chips.props.chips_mut().row_spacing = None;
        bound_chips.props.chips_mut().alignment = "Space Evenly".into();
        bound_chips.props.chips_mut().disabled = true;
        selected(&mut bound_chips, vec![Action::NavigateBack]);
        let mut icon_chips = node(Kind::ChoiceChips, 9223);
        *icon_chips.props.options_mut() = vec!["It's".into(), "Two".into(), "Three".into()];
        spec(&mut icon_chips.props, &[("option_icons", "star\n\nfavorite")]);
        bind(&mut icon_chips.props, "option_1", "name", "String");
        icon_chips.props.chips_mut().initial_option.clear();
        icon_chips.props.chips_mut().multiselect = true;
        icon_chips.props.chips_mut().alignment = "Center".into();
        let s = &mut icon_chips.props.chips_mut().selected;
        s.icon_color = ColorRef::theme("Info");
        s.icon_size = Some(16.0);
        s.elevation = 2.5;
        s.border_color = ColorRef::theme("Primary");
        s.border_width = Some(2.0);
        s.radius = 16.0;
        s.padding = [8.0, 4.0, 8.0, 4.0];
        s.text.weight = 600;
        s.text.size = 13.0;
        icon_chips.props.chips_mut().unselected.color = ColorRef::None;
        icon_chips.props.chips_mut().unselected.border_width = None;
        let mut bound_looks = node(Kind::ChoiceChips, 9224);
        for selected in [true, false] {
            for (key, (name, ty)) in crate::widgets::choice_chips::chip_keys(selected).into_iter().zip([("tint", "Color"), ("tint", "Color"), ("value", "Double"), ("value", "Double"), ("tint", "Color"), ("value", "Double")]) {
                bind(&mut bound_looks.props, key, name, ty);
            }
        }
        bound_looks.props.chips_mut().unselected.color = ColorRef::None;

        let mut group = node(Kind::CheckboxGroup, 9231);
        selected(&mut group, snack("Never run"));
        let mut styled_group = node(Kind::CheckboxGroup, 9232);
        styled(&mut styled_group.props);
        bind(&mut styled_group.props, "options", "names", "String");
        spec(&mut styled_group.props, &[("initial", "Option 1\n\nIt's"), ("disabled", "true"), ("item_pad", "4,0,4,0"), ("checked", "Secondary"), ("border", "#11223380"), ("check", ""),
            ("radius", "8.5"), ("label_pad", "8,2,8,2"), ("unchecked.style", "Label Large"), ("unchecked.size", "15"), ("unchecked.color", "Error")]);
        let mut bound_group = node(Kind::CheckboxGroup, 9233);
        for (key, name, ty) in [("disabled", "flag", "Boolean"), ("checked", "tint", "Color"), ("border", "tint", "Color"), ("check", "tint", "Color"), ("radius", "value", "Double"),
            ("unchecked.color", "tint", "Color"), ("font_size", "value", "Double")] {
            bind(&mut bound_group.props, key, name, ty);
        }

        p.pages[0].root.children = vec![drop, full_drop, bound_drop, bare_drop, radio, styled_radio, sized_radio, bound_radio, chips, bound_chips, icon_chips, bound_looks, group, styled_group, bound_group];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = include_str!("../../golden/widgets/form_options.dart");
        assert_eq!(got, expected, "\n{got}");
    }

    /// TextFields in each of their forms, on a whole page (its `_ffValues` and `_ffFocus` lines): new; label, hint and
    /// initial value with On Change and On Submit actions; password fields (eye icon reachable by keyboard with a focus
    /// border, not reachable, without the icon); mask, filter, clear icon and the other Additional Properties; multiline
    /// with Min / Max Lines, Max Length and the counter hidden; custom label / hint / error styles with an underline,
    /// the decoration rows and a prefix icon; no border; every ⚙ from variables; On Focus Change with an Additional
    /// Property; Additional Flutter Properties; a fixed width and no label. The code the generator wrote before TextField
    /// moved to the registry.
    #[test]
    fn text_fields_export_as_before() {
        use crate::bindings::Input;
        use crate::model::{Action, ActionFlow, ColorRef, TextAlignment, TextOverflowMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let fields = |n: &mut Node, entries: &[(&str, VarType, &str)]| {
            for (key, ty, value) in entries { n.inspector.widget_fields.insert((*key).into(), Input::literal(*ty, *value)); }
        };
        let spec = |p: &mut WidgetProps, entries: &[(&str, &str)]| {
            for (key, value) in entries { p.spec.insert((*key).into(), (*value).into()); }
        };
        let flow = |n: &mut Node, trigger: Trigger, actions: Vec<Action>| n.flows.push(ActionFlow { trigger, actions });
        let snack = |m: &str| vec![Action::ShowSnackBar { message: m.into(), millis: 4000 }];
        let node = |id: u64| { let mut n = Node::new(Kind::TextField); n.id = id; n };
        let mut p = Project::blank("Fields");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));

        let mut plain = node(9401);
        flow(&mut plain, Trigger::OnChanged, snack("Typed"));
        let mut submit = node(9402);
        *submit.props.label_mut() = "Email".into();
        *submit.props.hint_mut() = "you@example.com".into();
        submit.props.text_field_mut().initial_value = "It's me".into();
        *submit.props.text_align_mut() = TextAlignment::Center;
        flow(&mut submit, Trigger::OnChanged, snack("Changed"));
        flow(&mut submit, Trigger::OnSubmit, vec![Action::ShowSnackBar { message: "Sent".into(), millis: 2000 }, Action::NavigateBack]);
        fields(&mut submit, &[("keyboardType", VarType::String, "emailAddress"), ("textInputAction", VarType::String, "next"), ("autocomplete", VarType::Boolean, "true"),
            ("autofillHints", VarType::String, "AutofillHints.email"), ("maxLength", VarType::Integer, "0")]);
        let mut password = node(9403);
        *password.props.label_mut() = "Password".into();
        *password.props.obscure_mut() = true;
        *password.props.password_toggle_mut() = true;
        password.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, padding: 2.0, ..Default::default() });
        fields(&mut password, &[("autocomplete", VarType::Boolean, "true"), ("autofillHints", VarType::String, "AutofillHints.password")]);
        let mut unreachable_eye = node(9404);
        *unreachable_eye.props.obscure_mut() = true;
        *unreachable_eye.props.password_toggle_mut() = true;
        *unreachable_eye.props.password_icon_traversal_mut() = false;
        let mut hidden = node(9405);
        *hidden.props.obscure_mut() = true;
        let mut masked = node(9406);
        fields(&mut masked, &[("mask", VarType::String, "(###) ###-####"), ("filter", VarType::String, "[0-9]"), ("showClearIcon", VarType::Boolean, "true"), ("readOnly", VarType::Boolean, "true"),
            ("cursorColor", VarType::Color, "#FF5722"), ("enabled", VarType::Boolean, "false"), ("autofocus", VarType::Boolean, "true"), ("textCapitalization", VarType::String, "words"),
            ("enableInteractiveSelection", VarType::Boolean, "false")]);
        let mut custom_mask = node(9407);
        fields(&mut custom_mask, &[("mask", VarType::String, "custom"), ("filter", VarType::String, "custom"), ("keyboardType", VarType::String, "numberWithOptions(decimal: true)")]);
        let mut multiline = node(9408);
        fields(&mut multiline, &[("keyboardType", VarType::String, "multiline"), ("minLines", VarType::Integer, "2"), ("maxLines", VarType::Integer, "5"), ("maxLength", VarType::Integer, "200"),
            ("maxLengthEnforcement", VarType::String, "enforced"), ("hideCounter", VarType::Boolean, "true")]);
        let mut styled = node(9409);
        let s = &mut styled.props;
        *s.style_mut() = "Title Medium".into();
        s.button_mut().font_family = "Inter".into();
        s.button_mut().font_weight = 700;
        *s.italic_mut() = true;
        *s.underline_mut() = true;
        s.button_mut().strikethrough = true;
        *s.font_size_mut() = 18.0;
        *s.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        s.button_mut().line_height = 1.4;
        s.button_mut().letter_spacing = 0.5;
        *s.text_align_mut() = TextAlignment::End;
        s.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
        *s.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
        *s.icon_mut() = "email".into();
        spec(s, &[("label.custom", "true"), ("label.style", "Title Small"), ("label.size", "12"), ("label.color", "Primary"), ("hint.custom", "true"), ("hint.style", "Body Small"),
            ("hint.size", "11.5"), ("hint.color", "#e53935ff"), ("error.custom", "true"), ("error.size", ""), ("error.color", "")]);
        let tf = s.text_field_mut();
        tf.border_type = "Underline".into();
        tf.not_filled = true;
        tf.align_label_with_hint = true;
        tf.focus_border_color = ColorRef::theme("Secondary");
        tf.error_border_color = ColorRef::theme("Error");
        tf.hover_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        tf.content_padding = [8.0, 4.0, 8.0, 0.0];
        tf.dense = true;
        *s.border_color_mut() = ColorRef::theme("Secondary");
        *s.fill_mut() = ColorRef::None;
        *s.border_width_mut() = 1.0;
        *s.radius_mut() = 0.0;
        let mut no_border = node(9410);
        no_border.props.text_field_mut().border_type = "None".into();
        no_border.props.text_field_mut().error_border_color = ColorRef::Custom([0xE5, 0x39, 0x35, 0xFF]);
        *no_border.props.icon_mut() = "star".into();
        no_border.props.style_mut().clear();
        let mut bound = node(9411);
        bound.props.text_field_mut().focus_border_color = ColorRef::theme("Primary");
        bound.props.text_field_mut().error_border_color = ColorRef::theme("Error");
        bound.props.text_field_mut().hover_color = ColorRef::theme("Accent 1");
        spec(&mut bound.props, &[("label.custom", "true")]);
        for (key, name, ty) in [("value", "value", "Double"), ("label", "name", "String"), ("hint", "value", "Double"), ("width", "value", "Double"), ("font_size", "value", "Double"),
            ("color", "tint", "Color"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double"), ("label.size", "value", "Double"), ("label.color", "tint", "Color"),
            ("border_color", "tint", "Color"), ("fill", "tint", "Color"), ("border_width", "value", "Double"), ("radius", "value", "Double"), ("focus_border_color", "tint", "Color"),
            ("error_border_color", "tint", "Color"), ("hover_color", "tint", "Color")] {
            bind(&mut bound.props, key, name, ty);
        }
        let mut focus_change = node(9412);
        flow(&mut focus_change, Trigger::OnFocusChange, snack("Focus"));
        flow(&mut focus_change, Trigger::OnSubmit, vec![Action::NavigateBack]);
        fields(&mut focus_change, &[("maxLength", VarType::Integer, "10")]);
        let mut additional = node(9413);
        additional.inspector.additional_properties = "enableSuggestions: false,".into();
        fields(&mut additional, &[("autofocus", VarType::Boolean, "true")]);

        let mut fixed = node(9414);
        fixed.props.width_mode = crate::model::SizeMode::Fixed;
        fixed.props.width = 240.0;
        fixed.props.label_mut().clear();

        p.pages[0].root.children = vec![plain, submit, password, unreachable_eye, hidden, masked, custom_mask, multiline, styled, no_border, bound, focus_change, additional, fixed];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = include_str!("../../golden/widgets/text_fields.dart");
        assert_eq!(got, expected, "\n{got}");
    }

    /// Sliders, RatingBars and CountControllers in their main states, on a whole page (its `_ffValues` lines): new
    /// with On Selected actions (Round Value on); Round Value off with On Selected and On Changed actions, Show Value,
    /// a step, Adaptive; disabled with a fixed width; every ⚙ from a variable (the value, the limits, the colours, a
    /// fixed width); a width in %; Additional Flutter Properties. A RatingBar new with actions; styled (icon, not
    /// interactive, padding, vertical, a half rating); its ⚙ from variables and no icon. A CountController new with
    /// On Changed actions; its count, step and limits; the older projects' limits; icons, colours, the text style
    /// and the container changed; every ⚙ from variables. The code the generator wrote before they moved to the
    /// registry.
    #[test]
    fn form_values_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, SizeMode, TextAlignment, TextOverflowMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let flow = |n: &mut Node, trigger: Trigger, actions: Vec<Action>| n.flows.push(ActionFlow { trigger, actions });
        let snack = |m: &str| vec![Action::ShowSnackBar { message: m.into(), millis: 4000 }];
        let node = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
        let mut p = Project::blank("Values");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "3"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "add"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));

        let mut slider = node(Kind::Slider, 9501);
        flow(&mut slider, Trigger::OnSelected, snack("Slid"));
        let mut free = node(Kind::Slider, 9502);
        free.props.form_mut().round_value = false;
        free.props.form_mut().show_value = true;
        free.props.form_mut().decimals = 1;
        free.props.form_mut().step = Some(0.5);
        free.props.form_mut().platform_android = false;
        *free.props.min_mut() = -5.0;
        *free.props.max_mut() = 20.0;
        *free.props.value_mut() = 2.5;
        flow(&mut free, Trigger::OnSelected, vec![Action::NavigateBack]);
        flow(&mut free, Trigger::OnChanged, snack("Changed"));
        let mut disabled = node(Kind::Slider, 9503);
        disabled.props.form_mut().disabled = true;
        disabled.props.width_mode = SizeMode::Fixed;
        disabled.props.width = 240.0;
        disabled.props.form_mut().step = Some(3.0);
        *disabled.props.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        disabled.props.form_mut().inactive_color = ColorRef::None;
        let mut bound_slider = node(Kind::Slider, 9504);
        bound_slider.props.width_mode = SizeMode::Fixed;
        for (key, name, ty) in [("value", "value", "Double"), ("min", "value", "Double"), ("max", "value", "Double"), ("width", "value", "Double"), ("color", "tint", "Color"), ("inactive_color", "tint", "Color")] {
            bind(&mut bound_slider.props, key, name, ty);
        }
        bound_slider.props.form_mut().show_value = true;
        let mut percent = node(Kind::Slider, 9505);
        percent.props.width_mode = SizeMode::Fixed;
        percent.props.width = 50.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        percent.props.form_mut().round_value = false;
        percent.inspector.additional_properties = "secondaryTrackValue: 0.5,".into();

        let mut rating = node(Kind::RatingBar, 9511);
        flow(&mut rating, Trigger::OnSelected, snack("Rated"));
        let mut styled_rating = node(Kind::RatingBar, 9512);
        let s = &mut styled_rating.props;
        *s.value_mut() = 2.5;
        s.form_mut().interactive = false;
        *s.max_mut() = 7.0;
        *s.icon_size_mut() = 32.0;
        *s.icon_mut() = "favorite".into();
        *s.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        s.form_mut().unrated_color = ColorRef::None;
        s.form_mut().icon_padding = [4.0, 0.0, 4.0, 0.0];
        s.form_mut().vertical = true;
        styled_rating.inspector.additional_properties = "allowHalfRating: true,".into();
        let mut bound_rating = node(Kind::RatingBar, 9513);
        bound_rating.props.icon_mut().clear();
        bound_rating.props.form_mut().icon_padding = [2.0; 4];
        for (key, name, ty) in [("value", "value", "Double"), ("max", "count", "Integer"), ("icon_size", "value", "Double"), ("color", "tint", "Color"), ("unrated_color", "tint", "Color")] {
            bind(&mut bound_rating.props, key, name, ty);
        }
        flow(&mut bound_rating, Trigger::OnSelected, vec![Action::NavigateBack]);

        let mut counter = node(Kind::CountController, 9521);
        flow(&mut counter, Trigger::OnChanged, snack("Counted"));
        let mut limited = node(Kind::CountController, 9522);
        *limited.props.value_mut() = 3.0;
        *limited.props.step_mut() = 2.0;
        limited.props.form_mut().count_min = Some(1.0);
        limited.props.form_mut().count_max = Some(9.0);
        let mut legacy = node(Kind::CountController, 9523);
        *legacy.props.limit_mut() = true;
        *legacy.props.min_mut() = 2.0;
        *legacy.props.max_mut() = 8.0;
        *legacy.props.step_mut() = 0.0;
        let mut styled_counter = node(Kind::CountController, 9524);
        let s = &mut styled_counter.props;
        s.form_mut().decrement_icon = "arrow_back".into();
        s.form_mut().increment_icon = "arrow_forward".into();
        s.form_mut().control_icon_size = 18.0;
        s.form_mut().decrement_color = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        s.form_mut().increment_color = ColorRef::theme("Secondary");
        s.form_mut().disabled_icon_color = ColorRef::None;
        *s.style_mut() = "Title Medium".into();
        s.button_mut().font_family = "Inter".into();
        s.button_mut().font_weight = 700;
        *s.italic_mut() = true;
        *s.underline_mut() = true;
        s.button_mut().strikethrough = true;
        *s.font_size_mut() = 18.0;
        *s.color_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        s.button_mut().line_height = 1.4;
        s.button_mut().letter_spacing = 0.5;
        *s.text_align_mut() = TextAlignment::Center;
        s.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
        *s.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
        s.width_mode = SizeMode::Fixed;
        s.width = 160.0;
        s.height_mode = SizeMode::Fixed;
        s.height = 48.0;
        *s.fill_mut() = ColorRef::None;
        *s.border_color_mut() = ColorRef::None;
        *s.radius_mut() = 12.0;
        *s.elevation_mut() = 3.0;
        *s.border_width_mut() = 1.5;
        s.form_mut().content_padding = [8.0, 2.0, 8.0, 2.0];
        let mut bound_counter = node(Kind::CountController, 9525);
        bound_counter.props.style_mut().clear();
        *bound_counter.props.color_mut() = ColorRef::None;
        for (key, name, ty) in [("value", "count", "Integer"), ("count_min", "count", "Integer"), ("count_max", "count", "Integer"), ("decrement_icon", "name", "String"),
            ("increment_icon", "name", "String"), ("control_icon_size", "value", "Double"), ("decrement_color", "tint", "Color"), ("increment_color", "tint", "Color"),
            ("disabled_icon_color", "tint", "Color"), ("font_size", "value", "Double"), ("color", "tint", "Color"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double"),
            ("fill", "tint", "Color"), ("border_color", "tint", "Color"), ("elevation", "value", "Double"), ("width", "value", "Double"), ("height", "value", "Double")] {
            bind(&mut bound_counter.props, key, name, ty);
        }
        flow(&mut bound_counter, Trigger::OnChanged, vec![Action::NavigateBack]);

        p.pages[0].root.children = vec![slider, free, disabled, bound_slider, percent, rating, styled_rating, bound_rating, counter, limited, legacy, styled_counter, bound_counter];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = include_str!("../../golden/widgets/form_values.dart");
        assert_eq!(got, expected, "\n{got}");
    }

    /// PinCodes, Signatures and CreditCardForms in their main states, on a whole page (its `_ffValues`, `_ffFocus` and
    /// `_ffSignatures` lines), with the shared widgets file (FFCreditCardForm) and the pubspec (pin_code_fields,
    /// signature): new with On Changed and On Completed actions; every Pin Code Properties row changed, its text style
    /// too; every ⚙ from a variable, On Completed only; On Focus Change and Additional Flutter Properties; Signatures
    /// new, styled, with a pen width of 0 and bound, a button clearing one and uploading another; CreditCardForms new,
    /// styled and bound.
    #[test]
    fn form_specialised_widgets_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, SizeMode, TextAlignment, TextOverflowMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let spec = |p: &mut WidgetProps, entries: &[(&str, &str)]| for (key, value) in entries { p.spec.insert((*key).into(), (*value).into()); };
        let flow = |n: &mut Node, trigger: Trigger, actions: Vec<Action>| n.flows.push(ActionFlow { trigger, actions });
        let snack = |m: &str| vec![Action::ShowSnackBar { message: m.into(), millis: 4000 }];
        let node = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
        let styled_text = |p: &mut WidgetProps| {
            *p.style_mut() = "Title Medium".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 700;
            *p.italic_mut() = true;
            *p.underline_mut() = true;
            p.button_mut().strikethrough = true;
            *p.font_size_mut() = 18.0;
            *p.color_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
            p.button_mut().line_height = 1.4;
            p.button_mut().letter_spacing = 0.5;
            *p.text_align_mut() = TextAlignment::Center;
            p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
            *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
        };
        let mut p = Project::blank("Specialised");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "3"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "add"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));

        let mut pin = node(Kind::PinCode, 9601);
        flow(&mut pin, Trigger::OnChanged, snack("Typed"));
        flow(&mut pin, Trigger::OnCompleted, vec![Action::NavigateBack]);
        let mut styled_pin = node(Kind::PinCode, 9602);
        *styled_pin.props.columns_mut() = 4;
        spec(&mut styled_pin.props, &[("keyboard", "Phone"), ("animation", "Fade"), ("curve", "Ease In"), ("duration", "300"), ("obscure", "true"), ("obscuring", "•"), ("blink", "true"),
            ("blink_ms", "700"), ("hint", "true"), ("hint_char", "*"), ("autofocus", "false"), ("autofill", "true"), ("align", "Center"), ("shape", "Circle"), ("field_h", "56"),
            ("field_w", "48.5"), ("radius", "8"), ("border_w", "1.5"), ("active", "#e53935ff"), ("inactive", "Secondary"), ("selected", ""), ("background", "Accent 1"),
            ("error_h", "20"), ("error_w", "3"), ("error_color", "Error"), ("read_only", "true"), ("haptic", "true"), ("active_fill", "true"), ("cursor", "true"), ("cursor_color", "Primary")]);
        styled_text(&mut styled_pin.props);
        let mut plain_pin = node(Kind::PinCode, 9603);
        spec(&mut plain_pin.props, &[("keyboard", "Email"), ("animation", "None"), ("hint", "false"), ("cursor", "false"), ("cursor_color", "Primary"), ("align", "Space Between"), ("shape", "Underline"), ("duration", "")]);
        let mut bound_pin = node(Kind::PinCode, 9604);
        for (key, name, ty) in [("columns", "count", "Integer"), ("duration", "value", "Double"), ("obscure", "flag", "Boolean"), ("blink", "flag", "Boolean"), ("blink_ms", "count", "Integer"),
            ("field_h", "value", "Double"), ("field_w", "value", "Double"), ("radius", "value", "Double"), ("border_w", "value", "Double"), ("active", "tint", "Color"), ("inactive", "tint", "Color"),
            ("selected", "tint", "Color"), ("background", "tint", "Color"), ("error_h", "value", "Double"), ("error_w", "value", "Double"), ("error_color", "tint", "Color"),
            ("read_only", "flag", "Boolean"), ("haptic", "flag", "Boolean"), ("active_fill", "flag", "Boolean"), ("cursor_color", "tint", "Color"), ("autofocus", "flag", "Boolean"),
            ("font_size", "value", "Double"), ("color", "tint", "Color")] {
            bind(&mut bound_pin.props, key, name, ty);
        }
        flow(&mut bound_pin, Trigger::OnCompleted, snack("Done"));
        let mut focused_pin = node(Kind::PinCode, 9605);
        flow(&mut focused_pin, Trigger::OnFocusChange, snack("Focus"));
        focused_pin.inspector.additional_properties = "beforeTextPaste: (text) => true,".into();
        focused_pin.props.padding = [8.0, 0.0, 8.0, 0.0];

        let mut signature = node(Kind::Signature, 9611);
        let mut styled_signature = node(Kind::Signature, 9612);
        let s = &mut styled_signature.props;
        s.width_mode = SizeMode::Fixed;
        s.width = 300.0;
        s.height = 200.0;
        *s.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        *s.pen_stroke_width_mut() = 3.5;
        *s.fill_mut() = ColorRef::None;
        *s.export_background_mut() = ColorRef::theme("Primary");
        styled_signature.inspector.additional_properties = "dynamicPressureSupported: true,".into();
        let mut zero_signature = node(Kind::Signature, 9613);
        *zero_signature.props.pen_stroke_width_mut() = 0.0;
        *zero_signature.props.color_mut() = ColorRef::None;
        *zero_signature.props.export_background_mut() = ColorRef::None;
        let mut bound_signature = node(Kind::Signature, 9614);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "value", "Double"), ("color", "tint", "Color"), ("fill", "tint", "Color")] {
            bind(&mut bound_signature.props, key, name, ty);
        }
        flow(&mut signature, Trigger::OnLongPress, snack("Signed"));
        let mut button = node(Kind::Button, 9615);
        let call = |id: &str, widget: &str| {
            let mut c = crate::actions::new_call(crate::actions::def(id).unwrap());
            c.params.insert("widget".into(), widget.into());
            Action::Do(c)
        };
        flow(&mut button, Trigger::OnTap, vec![call("clear_signatures", "9611"), call("upload_signature", "9612")]);

        let card = node(Kind::CreditCardForm, 9621);
        let mut styled_card = node(Kind::CreditCardForm, 9622);
        spec(&mut styled_card.props, &[("obscure_number", "false"), ("obscure_cvv", "true"), ("spacing", "16"), ("border_type", "Underline"), ("filled", "false"), ("border", "#e53935ff"),
            ("fill", ""), ("border_w", "2"), ("radius", "12.5"), ("content_pad", "8,4,8,4"), ("dense", "true")]);
        styled_text(&mut styled_card.props);
        let mut bound_card = node(Kind::CreditCardForm, 9623);
        for (key, name, ty) in [("obscure_number", "flag", "Boolean"), ("obscure_cvv", "flag", "Boolean"), ("spacing", "value", "Double"), ("border_type", "name", "String"),
            ("filled", "flag", "Boolean"), ("dense", "flag", "Boolean"), ("border", "tint", "Color"), ("fill", "tint", "Color"), ("border_w", "value", "Double"), ("radius", "value", "Double"),
            ("font_size", "value", "Double"), ("color", "tint", "Color"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double")] {
            bind(&mut bound_card.props, key, name, ty);
        }
        bound_card.props.style_mut().clear();
        let mut tapped_card = node(Kind::CreditCardForm, 9624);
        flow(&mut tapped_card, Trigger::OnTap, snack("Card"));

        p.pages[0].root.children = vec![pin, styled_pin, plain_pin, bound_pin, focused_pin, signature, styled_signature, zero_signature, bound_signature, button, card, styled_card, bound_card, tapped_card];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "form_specialised.dart");
        golden_eq!(widgets, "form_specialised_widgets.dart");
        golden_eq!(pubspec, "form_specialised_pubspec.yaml");
    }

    /// ListTiles and SlidableListTiles in their main states, the whole page file, flutter_flow_widgets.dart and
    /// pubspec.yaml the generator wrote before they moved to the registry: a new ListTile; its looks, tile colour,
    /// padding, different corners and Dense; corners never set with Border Radius from a variable; same corners with
    /// one from a variable; leading and trailing icons; no icon, subtitle or colour; its text, subtitle, colour, icons,
    /// Dense and looks from variables; a trailing icon without size, its colour variable without colour. A new
    /// SlidableListTile; two actions (one with On Tap actions, one without icon and named); its title, subtitle,
    /// colour, radius and Icon Color from variables, an action's text and colour too; no action; no subtitle or colour,
    /// other theme styles in its looks; a ListTile made slidable with three actions (one label with a quote) and an On
    /// Tap action of its own. Since format 3 a SlidableListTile writes the ListTile's code in its Slidable.
    #[test]
    fn list_tiles_export_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, TextAlignment, TextOverflowMode, Trigger, VarType};
        let bind = |p: &mut WidgetProps, key: &str, name: &str, ty: &str| {
            p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        };
        let node = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
        let mut p = Project::blank("Tiles");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "3"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "home"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));

        let plain = node(Kind::ListTile, 9701);
        let mut styled = node(Kind::ListTile, 9702);
        let t = &mut styled.props.list_tile_mut().title;
        t.style = "Headline Small".into();
        t.family = "Inter".into();
        t.weight = 700;
        t.italic = true;
        t.size = 22.0;
        t.color = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        t.align = TextAlignment::Center;
        t.shadows = vec![[2.0, 2.0, 4.0]];
        t.overflow = Some(TextOverflowMode::Ellipsis);
        styled.props.list_tile_mut().subtitle.underline = true;
        styled.props.list_tile_mut().subtitle.letter_spacing = 0.5;
        *styled.props.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        styled.props.list_tile_mut().content_padding = Some([16.0, 4.0, 8.0, 2.0]);
        styled.props.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
        *styled.props.radius_mut() = 4.0;
        styled.props.list_tile_mut().dense = true;
        let mut unset_corners = node(Kind::ListTile, 9703);
        *unset_corners.props.radius_mut() = 12.0;
        bind(&mut unset_corners.props, "radius", "value", "Double");
        let mut bound_corner = node(Kind::ListTile, 9704);
        bound_corner.props.list_tile_mut().radius = Some([6.0; 4]);
        *bound_corner.props.radius_mut() = 6.0;
        bound_corner.props.list_tile_mut().content_padding = Some([10.0; 4]);
        bind(&mut bound_corner.props, "radius_tl", "value", "Double");
        let mut icons = node(Kind::ListTile, 9705);
        icons.props.spec.insert("leading_icon".into(), "home".into());
        *icons.props.icon_mut() = "star".into();
        *icons.props.icon_size_mut() = 30.0;
        *icons.props.color_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
        let mut bare = node(Kind::ListTile, 9706);
        bare.props.icon_mut().clear();
        bare.props.label_mut().clear();
        *bare.props.fill_mut() = ColorRef::None;
        *bare.props.color_mut() = ColorRef::None;
        bare.props.spec.insert("leading_icon".into(), String::new());
        let mut bound = node(Kind::ListTile, 9707);
        bound.props.label_mut().clear();
        *bound.props.color_mut() = ColorRef::theme("Primary");
        for (key, name, ty) in [("text", "name", "String"), ("label", "count", "Integer"), ("fill", "tint", "Color"), ("color", "tint", "Color"), ("leading_icon", "name", "String"),
            ("trailing_icon", "name", "String"), ("dense", "flag", "Boolean"), ("title_font_size", "value", "Double"), ("subtitle_text_color", "tint", "Color")] {
            bind(&mut bound.props, key, name, ty);
        }
        let mut sizeless = node(Kind::ListTile, 9708);
        *sizeless.props.icon_size_mut() = 0.0;
        *sizeless.props.color_mut() = ColorRef::None;
        bind(&mut sizeless.props, "color", "tint", "Color");

        let slidable = |id: u64| {
            let mut n = node(Kind::SlidableListTile, id);
            for (i, c) in n.children.iter_mut().enumerate() { c.id = id * 10 + i as u64; }
            n
        };
        let new_slidable = slidable(9711);
        let mut two = slidable(9712);
        two.children[0].flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Deleted".into(), millis: 4000 }, Action::NavigateBack] });
        let mut archive = node(Kind::SlidableActionWidget, 97121);
        archive.name = "Archive action".into();
        *archive.props.text_mut() = "Archive".into();
        archive.props.icon_mut().clear();
        *archive.props.color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        two.children.push(archive);
        let mut bound_slidable = slidable(9713);
        for (key, name, ty) in [("text", "name", "String"), ("label", "count", "Integer"), ("fill", "tint", "Color"), ("radius", "value", "Double"), ("color", "tint", "Color")] {
            bind(&mut bound_slidable.props, key, name, ty);
        }
        bind(&mut bound_slidable.children[0].props, "text", "name", "String");
        bind(&mut bound_slidable.children[0].props, "color", "tint", "Color");
        let mut no_actions = slidable(9714);
        no_actions.children.clear();
        let mut bare_slidable = slidable(9715);
        bare_slidable.props.label_mut().clear();
        *bare_slidable.props.fill_mut() = ColorRef::None;
        *bare_slidable.props.icon_mut() = "arrow_forward_ios".into();
        bare_slidable.props.list_tile_mut().title.style = "Headline Small".into();
        bare_slidable.props.list_tile_mut().subtitle.style = "Body Small".into();
        *bare_slidable.props.radius_mut() = 12.0;
        let mut made_slidable = node(Kind::ListTile, 9716);
        made_slidable.kind = Kind::SlidableListTile;
        made_slidable.children = (0..3).map(|i| node(Kind::SlidableActionWidget, 97160 + i)).collect();
        *made_slidable.children[1].props.text_mut() = "Don't".into();
        made_slidable.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });

        p.pages[0].root.children = vec![plain, styled, unset_corners, bound_corner, icons, bare, bound, sizeless, new_slidable, two, bound_slidable, no_actions, bare_slidable, made_slidable];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "list_tiles.dart");
        golden_eq!(widgets, "list_tiles_widgets.dart");
        golden_eq!(pubspec, "list_tiles_pubspec.yaml");
    }

    /// A ListView with two Text children, every id fixed (the export writes some).
    fn list_view(id: u64) -> Node {
        let mut n = Node::new(Kind::ListView);
        n.id = id;
        n.children = (0..2).map(|i| { let mut t = Node::new(Kind::Text); t.id = id * 10 + i; t }).collect();
        n
    }

    /// Its children generated from the app state list `items` (one Text template).
    fn generated_from_items(n: &mut Node) {
        n.children.truncate(1);
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
        value.ty = Some(crate::model::VarType::String);
        n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    }

    /// A Text showing a value of a list (Widget State: its scroll offset, first visible index, scroll direction…).
    fn list_value_text(id: u64, list: u64, state: &str) -> Node {
        let mut text = Node::new(Kind::Text);
        text.id = id;
        let mut binding = crate::bindings::Binding::new(crate::bindings::Source::WidgetState, &format!("{list}:{state}"));
        binding.ty = Some(crate::model::VarType::String);
        binding.operation = "To String".into();
        text.props.bindings.insert("text".into(), binding);
        text
    }

    /// ListViews in their main states: plain; horizontal with the spacing at the ends, Primary, Reverse, no Shrink Wrap
    /// and a physics; Start / End Spacing; Items and Start Spacing from a variable; a component separator; reorderable
    /// with each drag handle (the whole item one starting at its end) and On Reorder reading the indexes; Start at End;
    /// On Scrolled To End / Start and On Scroll Direction Changed reading the scroll values, its direction shown by a
    /// Text; a Scroll To Index target (ScrollablePositionedList); a list whose visible items a Text shows; Empty List
    /// Widget component and image; infinite scroll (Start at End ignored); a Scroll To target whose offset a Text shows.
    /// The whole page file and pubspec.yaml the generator wrote before ListView moved to the registry.
    #[test]
    fn list_views_export_as_before() {
        use crate::model::{Action, ActionFlow, Component, DragHandle, SeparatorType, Trigger, VarType};
        let mut p = Project::blank("Lists");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        for (id, name) in [(9851, "ItemDivider"), (9852, "Grip"), (9853, "NoItems")] {
            let mut root = Node::new(Kind::Container);
            root.id = id * 10;
            p.components.push(Component { id, name: name.into(), root });
        }
        let field = |n: &mut Node, key: &str, ty: VarType, value: &str| { n.inspector.widget_fields.insert(key.into(), crate::bindings::Input::literal(ty, value)); };
        let bind = |n: &mut Node, key: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap()); };
        let snack = |message: &str| Action::ShowSnackBar { message: message.into(), millis: 4000 };
        let button = |id: u64, kind: &str, list: u64| {
            let mut call = crate::actions::new_call(crate::actions::def(kind).unwrap());
            call.params.insert("widget".into(), list.to_string());
            let mut b = Node::new(Kind::Button).on_tap(Action::Do(call));
            b.id = id;
            b
        };

        let plain = list_view(9801);
        let mut horizontal = list_view(9802);
        field(&mut horizontal, "scrollDirection", VarType::String, "horizontal");
        field(&mut horizontal, "primary", VarType::Boolean, "true");
        field(&mut horizontal, "reverse", VarType::Boolean, "true");
        field(&mut horizontal, "shrinkWrap", VarType::Boolean, "false");
        field(&mut horizontal, "physics", VarType::String, "BouncingScrollPhysics");
        *horizontal.props.spacing_mut() = 12.0;
        horizontal.props.list_view_mut().apply_to_start_end = true;
        let mut edges = list_view(9803);
        *edges.props.spacing_mut() = 0.0;
        edges.props.list_view_mut().start_spacing = Some(16.0);
        edges.props.list_view_mut().end_spacing = Some(24.0);
        let mut bound = list_view(9804);
        bind(&mut bound, "spacing");
        bind(&mut bound, "start_spacing");
        bound.props.list_view_mut().end_spacing = Some(4.0);
        let mut separated = list_view(9805);
        separated.props.list_view_mut().separator = SeparatorType::Component;
        separated.props.list_view_mut().separator_component = 9851;
        separated.props.list_view_mut().separator_height = Some(12.0);
        separated.props.list_view_mut().apply_to_start_end = true;
        let reorderable = |id: u64, handle: DragHandle| {
            let mut n = list_view(id);
            generated_from_items(&mut n);
            n.props.list_view_mut().reorderable = true;
            n.props.list_view_mut().drag_handle = handle;
            n.props.list_view_mut().drag_component = 9852;
            n.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![snack("Moved {{reorderableOldIndex}} to {{reorderableNewIndex}}")] });
            n
        };
        let reorder_default = reorderable(9806, DragHandle::Default);
        let mut reorder_whole = reorderable(9807, DragHandle::EntireItem);
        reorder_whole.props.list_view_mut().start_at_end = true;
        let reorder_custom = reorderable(9808, DragHandle::Custom);
        let mut start_at_end = list_view(9809);
        start_at_end.props.list_view_mut().start_at_end = true;
        let mut triggers = list_view(9810);
        triggers.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![snack("At {{scrollPixels}} of {{scrollMaxExtent}}")] });
        triggers.flows.push(ActionFlow { trigger: Trigger::OnScrolledToStart, actions: vec![snack("Top")] });
        triggers.flows.push(ActionFlow { trigger: Trigger::OnScrollDirectionChanged, actions: vec![snack("{{scrollDirection}}")] });
        let mut index_target = list_view(9811);
        generated_from_items(&mut index_target);
        field(&mut index_target, "primary", VarType::Boolean, "true");
        let mut positions = list_view(9813);
        generated_from_items(&mut positions);
        *positions.props.spacing_mut() = 0.0;
        let mut empty_component = list_view(9814);
        generated_from_items(&mut empty_component);
        let lv = empty_component.props.list_view_mut();
        lv.show_empty = true;
        lv.empty_kind = "Component".into();
        lv.empty_component = 9853;
        lv.empty_width = Some(200.0);
        lv.empty_center = true;
        let mut infinite = list_view(9815);
        generated_from_items(&mut infinite);
        infinite.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
        infinite.props.list_view_mut().start_at_end = true;
        let mut offset = list_view(9816);
        offset.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![snack("More")] });
        let mut empty_image = list_view(9817);
        generated_from_items(&mut empty_image);
        let lv = empty_image.props.list_view_mut();
        lv.show_empty = true;
        lv.empty_kind = "Image".into();
        lv.empty_image = "https://example.com/empty.png".into();
        lv.empty_height = Some(80.0);
        lv.empty_center = true;

        p.pages[0].root.children = vec![plain, horizontal, edges, bound, separated, reorder_default, reorder_whole, reorder_custom, start_at_end, triggers,
            index_target, button(9890, "scroll_to_index", 9811), positions, list_value_text(9891, 9813, "_FirstVisibleIndex_"), empty_component, infinite,
            offset, list_value_text(9892, 9816, "_ScrollOffset_"), button(9893, "scroll_to", 9816), empty_image, list_value_text(9894, 9810, "_ScrollDirection_")];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "list_views.dart");
        golden_eq!(pubspec, "list_views_pubspec.yaml");
    }

    /// Every rule a ListView has, in `FlowApp::issues()` order, as they came before ListView moved to the registry:
    /// infinite scroll with Reorderable and Start at End, reorderable without generated children, custom drag handle
    /// without a component or with a deleted one, the optimisation hint of a generated list that shrink-wraps, a
    /// component separator without a component or with a deleted one (ignored on a reorderable list), a primary list in
    /// a primary list, too many nested levels of dynamic children, Scroll To Index on a list that isn't generated or
    /// without a list, and a generated list without its variable.
    #[test]
    fn list_view_issues_come_as_before() {
        use crate::model::{Action, DragHandle, SeparatorType, VarType};
        let mut p = Project::blank("List issues");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        let mut everything = list_view(9901);
        everything.name = "Everything".into();
        everything.props.list_view_mut().reorderable = true;
        everything.props.list_view_mut().start_at_end = true;
        everything.props.list_view_mut().drag_handle = DragHandle::Custom;
        everything.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
        let mut deleted_handle = list_view(9902);
        generated_from_items(&mut deleted_handle);
        deleted_handle.name = "People".into();
        deleted_handle.props.list_view_mut().reorderable = true;
        deleted_handle.props.list_view_mut().drag_handle = DragHandle::Custom;
        deleted_handle.props.list_view_mut().drag_component = 42;
        deleted_handle.props.list_view_mut().separator = SeparatorType::Component;
        let mut no_separator = list_view(9903);
        no_separator.props.list_view_mut().separator = SeparatorType::Component;
        let mut deleted_separator = list_view(9904);
        deleted_separator.props.list_view_mut().separator = SeparatorType::Component;
        deleted_separator.props.list_view_mut().separator_component = 7;
        let mut not_wrapped = list_view(9905);
        generated_from_items(&mut not_wrapped);
        not_wrapped.inspector.widget_fields.insert("shrinkWrap".into(), crate::bindings::Input::literal(VarType::Boolean, "false"));
        let primary = |id: u64| {
            let mut n = list_view(id);
            n.inspector.widget_fields.insert("primary".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
            n
        };
        let mut outer = primary(9906);
        outer.children[1] = primary(9907);
        let level = |kind: Kind, id: u64, child: Option<Node>| {
            let mut n = Node::new(kind);
            n.id = id;
            n.inspector.dynamic = Some(Default::default());
            if let Some(c) = child { n.children.push(c); }
            n
        };
        let mut deep = level(Kind::ListView, 9908, Some(level(Kind::Column, 9909, Some(level(Kind::Row, 9910, Some(level(Kind::Flex, 9911, None)))))));
        deep.name = "Deep".into();
        let index = |id: u64, list: Option<u64>| {
            let mut call = crate::actions::new_call(crate::actions::def("scroll_to_index").unwrap());
            if let Some(list) = list { call.params.insert("widget".into(), list.to_string()); }
            let mut b = Node::new(Kind::Button).on_tap(Action::Do(call));
            b.id = id;
            b
        };
        // The page's root Column warns too (its children hold the nested levels).
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = vec![everything, deleted_handle, no_separator, deleted_separator, not_wrapped, outer, deep, index(9912, Some(9903)), index(9913, None)];
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
            "2 HomePage › Everything #9901: Select an existing data source. None",
            "2 HomePage › Deep #9908: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Column #9909: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Row #9910: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Flex #9911: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "1 Column has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues. Some(9900)",
            "2 Reorderable List View cannot use Infinite Scrolling. Some(9901)",
            "2 Start at End isn't supported on infinite-scrolling lists. Some(9901)",
            "2 Reorderable List View must have dynamic children. Some(9901)",
            "2 Custom drag handle requires a component to be selected. Some(9901)",
            "2 ListView's drag handle is set to a non-existent component. Some(9902)",
            "0 Go to People. Some(9902)",
            "2 List View separator requires a component to be selected. Some(9903)",
            "2 ListView's separator is set to a non-existent component. Some(9904)",
            "1 Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary. Some(9906)",
            "1 List View has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues. Some(9908)",
            "2 Scroll To Index requires a dynamic (generated) list. Some(9912)",
            "2 Scroll To Index action improperly set. Some(9913)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// A GridView or StaggeredView with two Text children, every id fixed (the export writes some).
    fn grid(kind: Kind, id: u64) -> Node {
        let mut n = list_view(id);
        n.kind = kind;
        n.props = Node::new(kind).props;
        n
    }

    /// GridViews and StaggeredViews in their main states, the whole page file and pubspec.yaml the generator wrote
    /// before they moved to the registry. GridView: new; three columns, its spacings and aspect ratio; Start / End
    /// Spacing; horizontal with one end spacing; Shrink Wrap off, Primary, a physics and horizontal (each of these
    /// Additional Properties fields written once, by the GridView, since 16/11); Shrink Wrap on and the
    /// Default physics written back; every number, Is Horizontal, Shrink Wrap and Primary from variables; Main Axis
    /// Spacing unset; generated children; a Scroll To target; infinite scroll; Additional Flutter Properties.
    /// StaggeredView: as the palette adds it; three columns, the spacings, Start / End Spacing, Shrink Wrap on and not
    /// scrollable; only End Spacing; generated children; every number from a variable (the panel's ⚙ keys); no
    /// column (written as one); Additional Flutter Properties.
    #[test]
    fn grids_export_as_before() {
        use crate::model::{Action, VarType};
        let mut p = Project::blank("Grids");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "3"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        let field = |n: &mut Node, key: &str, ty: VarType, value: &str| { n.inspector.widget_fields.insert(key.into(), crate::bindings::Input::literal(ty, value)); };
        let binding = |name: &str, ty: &str| -> crate::bindings::Binding { serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap() };
        let bind = |n: &mut Node, key: &str, name: &str, ty: &str| { n.props.bindings.insert(key.into(), binding(name, ty)); };

        let plain = grid(Kind::GridView, 9701);
        let mut numbers = grid(Kind::GridView, 9702);
        *numbers.props.columns_mut() = 3;
        *numbers.props.spacing_mut() = 4.5;
        numbers.props.form_mut().main_spacing = Some(6.0);
        *numbers.props.aspect_mut() = 1.5;
        let mut edges = grid(Kind::GridView, 9703);
        edges.props.list_view_mut().start_spacing = Some(16.0);
        edges.props.list_view_mut().end_spacing = Some(24.0);
        let mut horizontal_edge = grid(Kind::GridView, 9704);
        field(&mut horizontal_edge, "scrollDirection", VarType::String, "horizontal");
        horizontal_edge.props.list_view_mut().end_spacing = Some(8.0);
        let mut scroll_fields = grid(Kind::GridView, 9705);
        field(&mut scroll_fields, "scrollDirection", VarType::String, "horizontal");
        field(&mut scroll_fields, "shrinkWrap", VarType::Boolean, "false");
        field(&mut scroll_fields, "primary", VarType::Boolean, "true");
        field(&mut scroll_fields, "physics", VarType::String, "BouncingScrollPhysics");
        let mut written_defaults = grid(Kind::GridView, 9706);
        field(&mut written_defaults, "scrollDirection", VarType::String, "vertical");
        field(&mut written_defaults, "shrinkWrap", VarType::Boolean, "true");
        field(&mut written_defaults, "primary", VarType::Boolean, "false");
        field(&mut written_defaults, "physics", VarType::String, "Default");
        let mut bound = grid(Kind::GridView, 9707);
        bind(&mut bound, "columns", "count", "Integer");
        for key in ["spacing", "main_spacing", "aspect", "start_spacing", "end_spacing"] {
            bind(&mut bound, key, "value", "Double");
        }
        bind(&mut bound, "scroll_horizontal", "flag", "Boolean");
        for key in ["shrinkWrap", "primary"] {
            let mut input = crate::bindings::Input::literal(VarType::Boolean, "true");
            input.variable = Some(Box::new(binding("flag", "Boolean")));
            bound.inspector.widget_fields.insert(key.into(), input);
        }
        let mut main_unset = grid(Kind::GridView, 9708);
        *main_unset.props.spacing_mut() = 12.0;
        let mut generated = grid(Kind::GridView, 9709);
        generated_from_items(&mut generated);
        let target = grid(Kind::GridView, 9710);
        let mut call = crate::actions::new_call(crate::actions::def("scroll_to").unwrap());
        call.params.insert("widget".into(), "9710".into());
        let mut button = Node::new(Kind::Button).on_tap(Action::Do(call));
        button.id = 9790;
        let mut infinite = grid(Kind::GridView, 9711);
        generated_from_items(&mut infinite);
        infinite.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
        let mut additional = grid(Kind::GridView, 9712);
        additional.inspector.additional_properties = "cacheExtent: 100.0,".into();

        let mut staggered = grid(Kind::StaggeredView, 9751);
        crate::extra::defaults(Kind::StaggeredView, &mut staggered.props);
        let mut styled = grid(Kind::StaggeredView, 9752);
        *styled.props.columns_mut() = 3;
        *styled.props.spacing_mut() = 4.5;
        styled.props.form_mut().main_spacing = Some(6.0);
        styled.props.list_view_mut().start_spacing = Some(8.0);
        styled.props.list_view_mut().end_spacing = Some(2.5);
        styled.props.spec.insert("shrink_wrap".into(), "true".into());
        styled.props.spec.insert("scrollable".into(), "false".into());
        let mut end_only = grid(Kind::StaggeredView, 9753);
        *end_only.props.columns_mut() = 2;
        end_only.props.list_view_mut().end_spacing = Some(12.0);
        let mut staggered_generated = grid(Kind::StaggeredView, 9754);
        *staggered_generated.props.columns_mut() = 2;
        generated_from_items(&mut staggered_generated);
        let mut staggered_bound = grid(Kind::StaggeredView, 9755);
        *staggered_bound.props.columns_mut() = 2;
        bind(&mut staggered_bound, "cross_axis_count", "count", "Integer");
        for key in ["cross_axis_spacing", "main_axis_spacing", "start_spacing", "end_spacing"] {
            bind(&mut staggered_bound, key, "value", "Double");
        }
        let no_column = grid(Kind::StaggeredView, 9756);
        let mut staggered_additional = grid(Kind::StaggeredView, 9757);
        *staggered_additional.props.columns_mut() = 2;
        staggered_additional.inspector.additional_properties = "cacheExtent: 100.0,".into();

        p.pages[0].root.children = vec![plain, numbers, edges, horizontal_edge, scroll_fields, written_defaults, bound, main_unset, generated, target, button, infinite, additional,
            staggered, styled, end_only, staggered_generated, staggered_bound, no_column, staggered_additional];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "grids.dart");
        golden_eq!(pubspec, "grids_pubspec.yaml");
    }

    /// Every rule a GridView or a StaggeredView meets, in `FlowApp::issues()` order, as they came before they moved to
    /// the registry: too many nested levels of dynamic children below a GridView (not below a StaggeredView), a primary
    /// GridView holding a primary ListView, Generate Dynamic Children without a list on both.
    #[test]
    fn grid_issues_come_as_before() {
        use crate::model::VarType;
        let mut p = Project::blank("Grid issues");
        let level = |kind: Kind, id: u64, child: Option<Node>| {
            let mut n = Node::new(kind);
            n.id = id;
            n.inspector.dynamic = Some(Default::default());
            if let Some(c) = child { n.children.push(c); }
            n
        };
        let mut deep = level(Kind::GridView, 9801, Some(level(Kind::Column, 9802, Some(level(Kind::Row, 9803, Some(level(Kind::Wrap, 9804, None)))))));
        deep.name = "DeepGrid".into();
        let mut staggered_deep = level(Kind::StaggeredView, 9805, Some(level(Kind::Column, 9806, Some(level(Kind::Row, 9807, Some(level(Kind::Wrap, 9808, None)))))));
        staggered_deep.name = "DeepStaggered".into();
        let primary = |kind: Kind, id: u64| {
            let mut n = grid(kind, id);
            n.inspector.widget_fields.insert("primary".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
            n
        };
        let mut outer = primary(Kind::GridView, 9809);
        outer.children[1] = primary(Kind::ListView, 9810);
        let mut primary_staggered = primary(Kind::StaggeredView, 9811);
        primary_staggered.children[1] = primary(Kind::GridView, 9812);
        p.pages[0].root.id = 9800;
        p.pages[0].root.children = vec![deep, staggered_deep, outer, primary_staggered];
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
            "2 HomePage › DeepGrid #9801: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Column #9802: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Row #9803: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Wrap #9804: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › DeepStaggered #9805: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Column #9806: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Row #9807: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Wrap #9808: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "1 Column has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues. Some(9800)",
            "1 Grid View has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues. Some(9801)",
            "1 Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary. Some(9809)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// A Paginated Data Table as new (three headers, three cells), every node numbered from `id` (the export writes
    /// the table's id).
    fn data_table(id: u64) -> Node {
        let mut n = Node::new(Kind::PaginatedDataTable);
        n.id = id;
        // As before a new table was Expanded (data_table::a_new_table_is_expanded_and_lays_out_without_error): the
        // export of its options alone.
        n.props.flex = 0;
        let mut next = id * 10;
        for c in n.children.iter_mut() {
            c.id = next;
            next += 1;
            for label in c.children.iter_mut() { label.id = next; next += 1; }
        }
        n
    }

    /// Its rows generated from the app state list `items` (its headers and cells kept).
    fn rows_from_items(n: &mut Node) {
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
        value.ty = Some(crate::model::VarType::String);
        n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    }

    /// Paginated Data Tables and DataTables in their main states, the whole page file, a component holding a table,
    /// pubspec.yaml and the support file, as the generator wrote them before they moved to the registry. Paginated:
    /// new (rows from the UI Builder count); rows from a list with Selectable, Rebuild Page on Select, a sortable
    /// header and a fixed-width header, every option switched; Number of Rows; Table Width in px, Table Height in % and
    /// Min Width ∞; every colour unset and vertical dividers; styled heights, spacing, colours and radius; columns from
    /// a variable with the Dynamic Column Index in the first header and cell; columns from a variable without any cell
    /// (written out); more cells than headers; a header without its label; Widget State values in a Text; the Data
    /// Table action. DataTable: new, edited, without columns.
    #[test]
    fn data_tables_export_as_before() {
        use crate::model::{Action, ColorRef, Component, SizeMode, VarType};
        let mut p = Project::blank("Tables");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "3"));

        let plain = data_table(9901);
        let mut generated = data_table(9902);
        rows_from_items(&mut generated);
        {
            let t = generated.props.data_table_mut();
            t.selectable = true;
            t.rebuild_on_select = true;
            t.paginated = false;
            t.hide_paginator = true;
            t.show_first_last = true;
        }
        *generated.children[0].props.sortable_mut() = true;
        generated.children[1].props.width_mode = SizeMode::Fixed;
        generated.children[1].props.width = 120.0;
        let mut rows = data_table(9903);
        rows.props.data_table_mut().num_rows = Some(25);
        rows.props.data_table_mut().builder_rows = 9;
        let mut sizes = data_table(9904);
        rows_from_items(&mut sizes);
        sizes.props.data_table_mut().table_width = Some(600.0);
        sizes.props.data_table_mut().table_height = Some(50.0);
        sizes.props.data_table_mut().min_width = Some(f32::INFINITY);
        sizes.props.spec.insert("table_height_unit".into(), "%".into());
        let mut unset = data_table(9905);
        rows_from_items(&mut unset);
        {
            let t = unset.props.data_table_mut();
            t.selectable = true;
            t.add_vertical_dividers = true;
            for c in [&mut t.heading_row_color, &mut t.alternate_row_color, &mut t.sort_icon_color, &mut t.horizontal_divider_color, &mut t.vertical_divider_color,
                &mut t.checkbox_selected_fill, &mut t.checkbox_unselected_fill, &mut t.checkbox_unselected_border, &mut t.checkbox_selected_border, &mut t.checkbox_check] {
                *c = ColorRef::None;
            }
        }
        *unset.children[2].props.sortable_mut() = true;
        let mut styled = data_table(9906);
        rows_from_items(&mut styled);
        {
            let t = styled.props.data_table_mut();
            t.heading_row_height = 64.0;
            t.data_row_height = 40.5;
            t.column_spacing = 12.0;
            t.heading_row_color = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
            t.row_color = ColorRef::theme("Primary Background");
            t.alternate_row_color = ColorRef::None;
            t.border_radius = 0.0;
            t.add_horizontal_dividers = false;
            t.add_bottom_divider = true;
            t.hide_default_dividers = false;
            t.horizontal_divider_thickness = 0.5;
            t.add_vertical_dividers = true;
            t.vertical_divider_color = ColorRef::theme("Alternate");
            t.vertical_divider_thickness = 2.0;
        }
        let mut columns = data_table(9907);
        rows_from_items(&mut columns);
        bind_var(&mut columns.props, "num_columns", "count", "Integer");
        let index = |table: u64| {
            let mut b = crate::bindings::Binding::new(crate::bindings::Source::WidgetState, &format!("{table}:_DynamicColumnIndex_"));
            b.ty = Some(VarType::String);
            b.operation = "To String".into();
            b
        };
        columns.children[0].children[0].props.bindings.insert("text".into(), index(9907));
        columns.children[3].props.bindings.insert("text".into(), index(9907));
        *columns.children[0].props.sortable_mut() = true;
        let mut columns_no_cells = data_table(9908);
        rows_from_items(&mut columns_no_cells);
        bind_var(&mut columns_no_cells.props, "num_columns", "count", "Integer");
        columns_no_cells.children.retain(|c| c.kind == Kind::DataTableHeader);
        let mut more_cells = data_table(9909);
        rows_from_items(&mut more_cells);
        more_cells.children.remove(2);
        let mut no_label = data_table(9910);
        rows_from_items(&mut no_label);
        no_label.children[1].children.clear();
        let mut values = Node::new(Kind::Text);
        values.id = 9920;
        for (key, state) in [("text", "_SelectedIndexes_"), ("label", "_SortColumnIndex_")] {
            let mut b = crate::bindings::Binding::new(crate::bindings::Source::WidgetState, &format!("9902:{state}"));
            b.ty = Some(VarType::String);
            b.operation = "To String".into();
            values.props.bindings.insert(key.into(), b);
        }
        let mut call = crate::actions::new_call(crate::actions::def("data_table").unwrap());
        call.params.insert("widget".into(), "9902".into());
        call.params.insert("type".into(), "Update Sorting".into());
        call.params.insert("column".into(), "1".into());
        let mut button = Node::new(Kind::Button).on_tap(Action::Do(call));
        button.id = 9921;

        let mut dt = Node::new(Kind::DataTable);
        dt.id = 9931;
        let mut dt_edited = Node::new(Kind::DataTable);
        dt_edited.id = 9932;
        *dt_edited.props.options_mut() = vec!["Id".into(), "It's".into()];
        *dt_edited.props.columns_mut() = 7;
        let mut dt_empty = Node::new(Kind::DataTable);
        dt_empty.id = 9933;
        dt_empty.props.options_mut().clear();
        *dt_empty.props.columns_mut() = 0;

        p.pages[0].root.children = vec![plain, generated, rows, sizes, unset, styled, columns, columns_no_cells, more_cells, no_label, values, button, dt, dt_edited, dt_empty];
        let mut root = Node::new(Kind::Column);
        root.id = 9941;
        let mut held = data_table(9942);
        rows_from_items(&mut held);
        root.children.push(held);
        p.components.push(Component { id: 9940, name: "TableCard".into(), root });
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "data_tables.dart");
        golden_eq!(component, "data_tables_component.dart");
        golden_eq!(pubspec, "data_tables_pubspec.yaml");
        let files = crate::codegen::all_files(&p);
        let support: Vec<_> = files.iter().filter(|f| f.path == "lib/flutter_flow/flutter_flow_data_table.dart").collect();
        assert_eq!(support.len(), 1);
        assert_eq!(support[0].text, include_str!("../flutter_flow_data_table.dart"));
        // Without a Paginated Data Table (a DataTable alone): no support file, no data_table_2.
        p.pages[0].root.children.retain(|n| n.kind == Kind::DataTable);
        p.components.clear();
        assert!(!crate::codegen::all_files(&p).iter().any(|f| f.path == "lib/flutter_flow/flutter_flow_data_table.dart"));
        assert!(!crate::codegen::pubspec(&p).text.contains("data_table_2"));
    }

    /// Every rule a Paginated Data Table meets, in `FlowApp::issues()` order, as they came before it moved to the
    /// registry: no header, rows not generated, headers and cells not matching, each with the checks around it (a
    /// Visibility variable before, the semantic label warning after); a well-formed table has none.
    #[test]
    fn data_table_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Table issues");
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut bare = data_table(9961);
        bare.name = "Bare".into();
        bare.props.visible_if = "missing".into();
        bare.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        let mut uneven = data_table(9962);
        uneven.name = "Uneven".into();
        rows_from_items(&mut uneven);
        uneven.children.remove(4);
        let mut good = data_table(9963);
        rows_from_items(&mut good);
        let mut not_generated = data_table(9964);
        not_generated.name = "Static".into();
        p.pages[0].root.id = 9960;
        p.pages[0].root.children = vec![bare, uneven, good, not_generated];
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // Opening gives a table without headers one column (extra::upgrade_data_tables): its children go afterwards.
        app.root_mut().unwrap().find_mut(9961).unwrap().children.clear();
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
            "1 Visibility uses an unknown variable \"missing\" Some(9961)",
            "2 Data Table must have at least 1 header. Some(9961)",
            "2 Data Table rows must be generated dynamically. Some(9961)",
            "1 Bare has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9961)",
            "2 Column headers and data are not properly set in Data Table. Some(9962)",
            "2 Data Table rows must be generated dynamically. Some(9964)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// A TabBar as new (three tabs and their pages), every node numbered from `id`.
    fn tab_bar(id: u64) -> Node {
        let mut n = Node::new(Kind::TabBar);
        n.id = id;
        let mut next = id * 10;
        n.walk_mut(&mut |c| if c.id != id { c.id = next; next += 1; });
        n
    }

    /// TabBars in their main states, the whole page file, a component holding a button bar, pubspec.yaml and the
    /// support file, as the generator wrote them before TabBar and Tab moved to the registry: new (indicator) with
    /// tab icons (above, inline with and without a margin, with an icon margin) and tab actions; the button style with
    /// every button setting at the bottom, scrollable; the toggle button style with Keep Tab State Alive, Prevent
    /// Swiping and an Initial Tab Index beyond the tabs; the indicator's weight, Label Padding, a Tab Bar Margin, a
    /// scrollable bar at the start, both label styles changed (italic, shadows…); the unselected style left to the
    /// label's; a bold label; every ⚙ (and a tab's text from a variable); a page missing; no tab at all; a page before
    /// its tab.
    #[test]
    fn tab_bars_export_as_before() {
        use crate::model::{Action, ColorRef, Component, TabBarStyle, TextAlignment, TextOverflowMode, VarType};
        let mut p = Project::blank("Tabs");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let custom = |r: u8| ColorRef::Custom([r, 0x34, 0x56, 0xFF]);

        let mut plain = tab_bar(9801);
        *plain.children[0].props.icon_mut() = "home".into();
        *plain.children[2].props.icon_mut() = "star".into();
        *plain.children[2].props.icon_inline_mut() = true;
        plain.children[2].props.padding = [0.0, 0.0, 8.0, 0.0];
        *plain.children[2].props.color_mut() = custom(0x10);
        *plain.children[2].props.icon_size_mut() = 18.0;
        *plain.children[4].props.icon_mut() = "settings".into();
        plain.children[4].props.padding = [0.0, 4.0, 0.0, 0.0];
        plain.children[4] = plain.children[4].clone().on_tap(Action::NavigateBack);
        plain.children[0] = plain.children[0].clone().on_tap(Action::ShowSnackBar { message: "first".into(), millis: 4000 });
        let mut inline_bare = tab_bar(9802);
        *inline_bare.children[0].props.icon_mut() = "add".into();
        *inline_bare.children[0].props.icon_inline_mut() = true;
        let mut text = Node::new(Kind::Text);
        text.id = 98099;
        inline_bare.children[1].children[0].children.push(text);
        let mut button = tab_bar(9803);
        {
            let t = button.props.tab_bar_mut();
            t.style = TabBarStyle::Button;
            t.fill_color = custom(0x40);
            t.idle_fill_color = ColorRef::theme("Secondary Background");
            t.border_color = custom(0x50);
            t.idle_border_color = ColorRef::None;
            t.border_width = 1.5;
            t.border_radius = 20.0;
            t.elevation = 2.0;
            t.button_margin = [4.0, 2.0, 4.0, 2.0];
            t.at_bottom = true;
            t.scrollable = true;
            t.alignment = 1.0;
        }
        let mut toggle = tab_bar(9804);
        {
            let t = toggle.props.tab_bar_mut();
            t.style = TabBarStyle::ToggleButton;
            t.keep_alive = true;
            t.prevent_swipe = true;
            t.initial_index = 7;
        }
        let mut indicator = tab_bar(9805);
        {
            let p = &mut indicator.props;
            *p.color_mut() = custom(0x60);
            *p.style_mut() = "Body Large".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 700;
            *p.font_size_mut() = 18.0;
            p.button_mut().line_height = 1.4;
            p.button_mut().letter_spacing = 0.5;
            *p.text_align_mut() = TextAlignment::Center;
            p.button_mut().text_shadows = vec![[1.0, 2.0, 3.0]];
            *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
            *p.italic_mut() = true;
            let t = p.tab_bar_mut();
            t.unselected_label_color = custom(0x70);
            t.indicator_color = custom(0x80);
            t.indicator_weight = 3.0;
            t.label_padding = Some([4.0, 2.0, 4.0, 2.0]);
            t.padding = [8.0, 0.0, 8.0, 4.0];
            t.scrollable = true;
            t.alignment = -1.0;
            t.initial_index = 1;
            t.unselected_style = "Label Medium".into();
            t.unselected_family = "Rob'oto".into();
            t.unselected_weight = 300;
            t.unselected_size = 12.0;
            t.unselected_line_height = 1.2;
            t.unselected_letter_spacing = 0.25;
            t.unselected_align = TextAlignment::End;
            t.unselected_shadows = vec![[0.0, 1.0, 2.0], [2.0, 2.0, 4.0]];
            t.unselected_overflow = Some(TextOverflowMode::Fade);
        }
        let mut same_style = tab_bar(9806);
        same_style.props.tab_bar_mut().custom_unselected_style = false;
        *same_style.props.font_size_mut() = 15.0;
        *same_style.props.underline_mut() = true;
        same_style.props.button_mut().strikethrough = true;
        let mut bold = tab_bar(9807);
        *bold.props.bold_mut() = true;
        bold.props.tab_bar_mut().unselected_weight = 400;
        let mut bound = tab_bar(9808);
        for (key, name, ty) in [("color", "tint", "Color"), ("unselected_color", "tint", "Color"), ("font_size", "value", "Double"), ("line_height", "value", "Double"),
            ("letter_spacing", "value", "Double"), ("unselected_size", "value", "Double"), ("unselected_line_height", "value", "Double"),
            ("unselected_letter_spacing", "value", "Double"), ("indicator_color", "tint", "Color"), ("indicator_weight", "count", "Integer"),
            ("initial_tab_index", "count", "Integer"), ("prevent_swipe", "flag", "Boolean")] {
            bind_var(&mut bound.props, key, name, ty);
        }
        bind_var(&mut bound.children[0].props, "text", "name", "String");
        bind_var(&mut bound.children[2].props, "text", "value", "Double");
        let mut missing_page = tab_bar(9809);
        missing_page.children.pop();
        let mut empty = tab_bar(9810);
        empty.children.clear();
        let mut swapped = tab_bar(9811);
        swapped.children.swap(0, 1);

        p.pages[0].root.children = vec![plain, inline_bare, button, toggle, indicator, same_style, bold, bound, missing_page, empty, swapped];
        let mut root = Node::new(Kind::Column);
        root.id = 9841;
        let mut held = tab_bar(9842);
        held.props.tab_bar_mut().style = TabBarStyle::Button;
        root.children.push(held);
        p.components.push(Component { id: 9840, name: "TabsCard".into(), root });
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "tab_bars.dart");
        golden_eq!(component, "tab_bars_component.dart");
        golden_eq!(pubspec, "tab_bars_pubspec.yaml");
        let files = crate::codegen::all_files(&p);
        let support: Vec<_> = files.iter().filter(|f| f.path == "lib/flutter_flow/flutter_flow_button_tabbar.dart").collect();
        assert_eq!(support.len(), 1);
        assert_eq!(support[0].text, include_str!("../flutter_flow_button_tabbar.dart"));
        // Only the button styles need the support file: indicator bars alone don't.
        p.pages[0].root.children.retain(|n| n.props.tab_bar().style == TabBarStyle::Indicator);
        p.components.clear();
        assert!(!crate::codegen::all_files(&p).iter().any(|f| f.path == "lib/flutter_flow/flutter_flow_button_tabbar.dart"));
        assert!(!crate::codegen::page_file(&p, &p.pages[0]).text.contains("flutter_flow_button_tabbar.dart"));
    }

    /// Every rule a TabBar meets, in `FlowApp::issues()` order, as they came before it moved to the registry: no tab,
    /// a page before its tab, a tab in a page's place, each with the checks around it (a Visibility variable before,
    /// the semantic label warning after); a well-formed bar and one missing a page have none.
    #[test]
    fn tab_bar_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = Project::blank("Tab issues");
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut bare = tab_bar(9861);
        bare.name = "Bare".into();
        bare.props.visible_if = "missing".into();
        bare.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        let mut swapped = tab_bar(9862);
        swapped.name = "Swapped".into();
        swapped.children.swap(0, 1);
        let good = tab_bar(9863);
        let mut two_tabs = tab_bar(9864);
        two_tabs.name = "TwoTabs".into();
        two_tabs.children.swap(1, 2);
        let mut odd = tab_bar(9865);
        odd.children.pop();
        p.pages[0].root.id = 9860;
        p.pages[0].root.children = vec![bare, swapped, good, two_tabs, odd];
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // Opening gives a bar without tabs one tab (extra::upgrade_tab_bars): its children go afterwards.
        app.root_mut().unwrap().find_mut(9861).unwrap().children.clear();
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
            "1 Visibility uses an unknown variable \"missing\" Some(9861)",
            "2 TabBar has no tabs Some(9861)",
            "1 Bare has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9861)",
            "2 TabBar is improperly configured. You may need to delete and rebuild it. Some(9862)",
            "2 TabBar is improperly configured. You may need to delete and rebuild it. Some(9864)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// A widget of `kind` as new, every node numbered from `id` (its children from `id * 10`).
    fn numbered(kind: Kind, id: u64) -> Node {
        let mut n = Node::new(kind);
        n.id = id;
        let mut next = id * 10;
        n.walk_mut(&mut |c| if c.id != id { c.id = next; next += 1; });
        // A new photo's seed is random (model::default_photo).
        n.walk_mut(&mut |c| if c.kind == Kind::Image { *c.props.image_path_mut() = format!("https://picsum.photos/seed/{}/600", c.id % 1000); });
        n
    }

    /// The project of `navigation_widgets_export_as_before`: PageViews, Carousels, Expandables and StickyHeaders in
    /// their main states, and a component holding a PageView and a Carousel.
    fn navigation_project() -> Project {
        use crate::model::{Action, ActionFlow, ColorRef, Component, SizeMode, Trigger, VarType};
        let mut p = Project::blank("Navigation");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let snack = |m: &str| vec![Action::ShowSnackBar { message: m.into(), millis: 4000 }];
        let text = |id: u64, t: &str| { let mut n = Node::new(Kind::Text); n.id = id; *n.props.text_mut() = t.into(); n };
        let generated = |n: &mut Node| {
            n.children.truncate(1);
            let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
            value.ty = Some(VarType::String);
            n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        };

        // PageView: new, a Text in its first page.
        let mut plain = numbered(Kind::PageView, 7001);
        plain.children[0].children[0].children.push(text(70019, "First"));
        // Every option: vertical, no swiping, Keep Page State Alive, Update Page on Swipe, a margin, an Initial Page
        // Index beyond the pages, no indicator; Additional Flutter Properties.
        let mut options = numbered(Kind::PageView, 7002);
        {
            let v = options.props.page_view_mut();
            v.vertical = true;
            v.allow_swipe = false;
            v.keep_alive = true;
            v.update_on_swipe = true;
            v.margin = [4.0, 8.0, 12.0, 16.0];
            v.initial_index = 7;
            v.show_indicator = false;
        }
        options.inspector.additional_properties = "padEnds: false,".into();
        // The indicator styled (ExpandingDotsEffect), no margin, On Page Swipe actions (Update Page on Swipe left out).
        let mut styled = numbered(Kind::PageView, 7003);
        {
            let v = styled.props.page_view_mut();
            v.margin = [0.0; 4];
            v.update_on_swipe = true;
            v.indicator_x = -1.0;
            v.indicator_y = -1.0;
            v.indicator_padding = [2.0, 4.0, 6.0, 8.0];
            v.active_color = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
            v.inactive_color = ColorRef::theme("Secondary");
            v.dot_width = 12.0;
            v.dot_height = 6.0;
            v.spacing = 4.5;
            v.expansion_factor = 3.0;
            v.radius = 2.0;
            v.outline = true;
        }
        styled.flows.push(ActionFlow { trigger: Trigger::OnPageSwipe, actions: snack("Swiped") });
        // On Page Swipe without actions; a vertical indicator.
        let mut empty_swipe = numbered(Kind::PageView, 7004);
        empty_swipe.props.page_view_mut().vertical = true;
        empty_swipe.flows.push(ActionFlow { trigger: Trigger::OnPageSwipe, actions: vec![] });
        // Every ⚙ of the panel (size, Initial Page Index, the indicator's colours and dots).
        let mut bound = numbered(Kind::PageView, 7005);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "value", "Double"), ("initial_page_index", "count", "Integer"), ("indicator_inactive", "tint", "Color"),
            ("indicator_active", "tint", "Color"), ("dot_width", "value", "Double"), ("dot_height", "value", "Double"), ("dot_spacing", "value", "Double"),
            ("expansion_factor", "value", "Double"), ("dot_radius", "value", "Double")] {
            bind_var(&mut bound.props, key, name, ty);
        }
        // A width in %, a fixed height; a second PageView in a page (its own controller).
        let mut sized = numbered(Kind::PageView, 7006);
        sized.props.width_mode = SizeMode::Fixed;
        sized.props.width = 80.0;
        sized.props.spec.insert("width_unit".into(), "%".into());
        sized.props.height = 300.0;
        sized.props.spec.insert("active_page".into(), "1".into());
        let mut inner = numbered(Kind::PageView, 7007);
        inner.props.width_mode = SizeMode::Auto;
        inner.props.height_mode = SizeMode::Auto;
        inner.props.flex = 0;
        sized.children[1].children[0].children.push(inner);
        // No page at all; generated pages (the template page).
        let mut no_pages = numbered(Kind::PageView, 7008);
        no_pages.children.clear();
        let mut generated_pages = numbered(Kind::PageView, 7009);
        generated(&mut generated_pages);

        // Carousel: new (three photos).
        let carousel = numbered(Kind::Carousel, 7101);
        // Every option: vertical, an Initial index beyond the pages, no loop, centred items, viewport fraction, no
        // shrink factor; Additional Flutter Properties.
        let mut carousel_options = numbered(Kind::Carousel, 7102);
        {
            let c = carousel_options.props.carousel_mut();
            c.vertical = true;
            c.initial_index = 9;
            c.loop_items = false;
            c.center_items = true;
            c.viewport_fraction = 0.8;
            c.shrink_factor = 0.0;
        }
        carousel_options.inspector.additional_properties = "disableGesture: true,".into();
        // Auto play, with and without Replay.
        let mut auto_play = numbered(Kind::Carousel, 7103);
        auto_play.props.carousel_mut().auto_play = true;
        auto_play.props.carousel_mut().auto_play_duration_ms = 1200;
        auto_play.props.carousel_mut().auto_play_delay_ms = 3000;
        let mut replay = numbered(Kind::Carousel, 7104);
        replay.props.carousel_mut().auto_play = true;
        replay.props.carousel_mut().replay = true;
        // Every ⚙ of the panel; generated items; no item.
        let mut carousel_bound = numbered(Kind::Carousel, 7105);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "value", "Double"), ("center_items", "flag", "Boolean"), ("viewport_fraction", "value", "Double"),
            ("shrink_factor", "value", "Double"), ("auto_play", "flag", "Boolean"), ("auto_play_duration", "count", "Integer"), ("auto_play_delay", "count", "Integer")] {
            bind_var(&mut carousel_bound.props, key, name, ty);
        }
        let mut carousel_generated = numbered(Kind::Carousel, 7106);
        generated(&mut carousel_generated);
        let mut carousel_empty = numbered(Kind::Carousel, 7107);
        carousel_empty.children.clear();
        carousel_empty.props.width_mode = SizeMode::Auto;
        carousel_empty.props.height_mode = SizeMode::Auto;

        // Expandable: new (no child).
        let expandable = numbered(Kind::Expandable, 7201);
        // Every row changed, two children, a fixed size (not exported), Additional Flutter Properties.
        let mut expandable_options = numbered(Kind::Expandable, 7202);
        *expandable_options.props.text_mut() = "It's here".into();
        for (key, value) in [("view", "Expanded"), ("initial", "true"), ("tap_header", "false"), ("tap_expand", "true"), ("tap_collapse", "true"), ("background", "Primary"),
            ("header_align", "Start"), ("has_icon", "false"), ("collapsed_icon", "add"), ("expanded_icon", "remove"), ("icon_size", "20"), ("icon_color", "#e53935ff")] {
            expandable_options.props.spec.insert(key.into(), value.into());
        }
        expandable_options.props.width_mode = SizeMode::Fixed;
        expandable_options.props.width = 240.0;
        expandable_options.props.height_mode = SizeMode::Fixed;
        expandable_options.props.height = 120.0;
        expandable_options.children = vec![text(72021, "Body"), numbered(Kind::Column, 72022)];
        expandable_options.inspector.additional_properties = "maintainState: true,".into();
        let mut expandable_end = numbered(Kind::Expandable, 7203);
        expandable_end.props.spec.insert("header_align".into(), "End".into());
        expandable_end.children = vec![text(72031, "Body")];
        // Every ⚙ (the header, the switches, the colours, the icons and their size, the size).
        let mut expandable_bound = numbered(Kind::Expandable, 7204);
        for (key, name, ty) in [("text", "name", "String"), ("initial", "flag", "Boolean"), ("has_icon", "flag", "Boolean"), ("background", "tint", "Color"), ("icon_color", "tint", "Color"),
            ("collapsed_icon", "name", "String"), ("expanded_icon", "name", "String"), ("icon_size", "value", "Double"), ("tap_expand", "flag", "Boolean"), ("width", "value", "Double")] {
            bind_var(&mut expandable_bound.props, key, name, ty);
        }

        // StickyHeader: new (a header and three tiles).
        let sticky = numbered(Kind::StickyHeader, 7301);
        // Header Overlap, a hidden child, Additional Flutter Properties.
        let mut overlap = numbered(Kind::StickyHeader, 7302);
        overlap.props.spec.insert("overlap".into(), "true".into());
        overlap.children[2].props.visible_if = "flag".into();
        overlap.inspector.additional_properties = "reverse: true,".into();
        // No child; only a header; Allow Header Overlap from a variable.
        let mut no_child = numbered(Kind::StickyHeader, 7303);
        no_child.children.clear();
        let mut header_only = numbered(Kind::StickyHeader, 7304);
        header_only.children.truncate(1);
        let mut sticky_bound = numbered(Kind::StickyHeader, 7305);
        bind_var(&mut sticky_bound.props, "overlap", "flag", "Boolean");

        p.pages[0].root.children = vec![plain, options, styled, empty_swipe, bound, sized, no_pages, generated_pages, carousel, carousel_options, auto_play, replay,
            carousel_bound, carousel_generated, carousel_empty, expandable, expandable_options, expandable_end, expandable_bound, sticky, overlap, no_child, header_only, sticky_bound];
        let mut root = Node::new(Kind::Column);
        root.id = 7401;
        root.children = vec![numbered(Kind::PageView, 7402), numbered(Kind::Carousel, 7403)];
        p.components.push(Component { id: 7400, name: "PagesCard".into(), root });
        p
    }

    /// PageViews, Carousels, Expandables and StickyHeaders in their main states, the whole page file, a component,
    /// flutter_flow_widgets.dart and pubspec.yaml, as the generator wrote them before the four moved to the registry.
    #[test]
    fn navigation_widgets_export_as_before() {
        let p = navigation_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "navigation.dart");
        golden_eq!(component, "navigation_component.dart");
        golden_eq!(widgets, "navigation_widgets.dart");
        golden_eq!(pubspec, "navigation_pubspec.yaml");
    }

    /// `FlowApp::issues()` for PageViews, Carousels, Expandables and StickyHeaders, as they came before the four moved
    /// to the registry (none of them has a rule of its own): the checks around them (an unknown Visibility variable,
    /// an action without a page, the semantic label warning, nested dynamic children below a Column) on each kind.
    #[test]
    fn navigation_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, Trigger};
        let mut p = navigation_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::PageView, Kind::Carousel, Kind::Expandable, Kind::StickyHeader].into_iter().enumerate() {
            let mut n = numbered(kind, 7501 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            kids.push(n);
        }
        // Nested generated children: a Column of PageView pages of Carousels…
        let mut column = numbered(Kind::Column, 7510);
        column.inspector.dynamic = Some(Default::default());
        let mut pages = numbered(Kind::PageView, 7511);
        pages.inspector.dynamic = Some(Default::default());
        let mut carousel = numbered(Kind::Carousel, 7512);
        carousel.inspector.dynamic = Some(Default::default());
        let mut inner = numbered(Kind::Column, 7513);
        inner.inspector.dynamic = Some(Default::default());
        carousel.children[0].children.push(inner);
        pages.children[0].children.push(carousel);
        column.children.push(pages);
        kids.push(column);
        p.pages[0].root.id = 7500;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
            "2 HomePage › Column #7510: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › PageView #7511: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Carousel #7512: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "2 HomePage › Column #7513: choose a list, a valid variable name and a child template for Generate Dynamic Children. None",
            "1 Column has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues. Some(7500)",
            "2 Navigate To has no page selected Some(7501)",
            "1 Visibility uses an unknown variable \"missing\" Some(7501)",
            "1 PageViewOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(7501)",
            "2 Navigate To has no page selected Some(7502)",
            "1 Visibility uses an unknown variable \"missing\" Some(7502)",
            "1 CarouselOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(7502)",
            "2 Navigate To has no page selected Some(7503)",
            "1 Visibility uses an unknown variable \"missing\" Some(7503)",
            "1 ExpandableOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(7503)",
            "2 Navigate To has no page selected Some(7504)",
            "1 Visibility uses an unknown variable \"missing\" Some(7504)",
            "1 StickyHeaderOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(7504)",
            "1 Column has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues. Some(7510)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `specialised_a_widgets_export_as_before`: ProgressBars, Timers, Tooltips, AspectRatios, Blurs and
    /// Transforms in their main states, and a component holding a ProgressBar, a Timer and a Tooltip on focus.
    fn specialised_a_project() -> Project {
        use crate::model::{Action, ActionFlow, ColorRef, Component, SizeMode, Trigger, VarType};
        let mut p = Project::blank("Specialised");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let text = |id: u64, t: &str| { let mut n = Node::new(Kind::Text); n.id = id; *n.props.text_mut() = t.into(); n };
        let styled = |p: &mut WidgetProps| {
            *p.style_mut() = "Title Medium".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 700;
            *p.italic_mut() = true;
            *p.underline_mut() = true;
            p.button_mut().strikethrough = true;
            *p.font_size_mut() = 18.0;
            *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
            p.button_mut().line_height = 1.4;
            p.button_mut().letter_spacing = 0.5;
            *p.text_align_mut() = crate::model::TextAlignment::Center;
            p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
            *p.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        };

        // ProgressBar: new (circular, "50%").
        let progress = numbered(Kind::ProgressBar, 8001);
        // Linear, a fixed width, another value, thickness and colours, no animation, Additional Flutter Properties.
        let mut linear = numbered(Kind::ProgressBar, 8002);
        *linear.props.circular_mut() = false;
        linear.props.width_mode = SizeMode::Fixed;
        linear.props.width = 200.0;
        linear.props.height = 8.0;
        *linear.props.value_mut() = 0.3;
        linear.props.form_mut().animate = false;
        *linear.props.color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        *linear.props.fill_mut() = ColorRef::theme("Secondary");
        linear.inspector.additional_properties = "isRTL: true,".into();
        // A diameter in %, a start angle, the text block styled (its colour is the progress colour), a bold text.
        let mut percent = numbered(Kind::ProgressBar, 8003);
        percent.props.form_mut().diameter = 40.0;
        percent.props.spec.insert("diameter_unit".into(), "%".into());
        percent.props.form_mut().start_angle = Some(90.0);
        styled(&mut percent.props);
        let mut bold = numbered(Kind::ProgressBar, 8004);
        *bold.props.bold_mut() = true;
        bold.props.style_mut().clear();
        bold.props.form_mut().diameter = 64.0;
        // No text, no animation.
        let mut no_text = numbered(Kind::ProgressBar, 8005);
        no_text.props.text_mut().clear();
        no_text.props.form_mut().animate = false;
        // Every ⚙, circular then linear (the text from an Integer).
        let mut progress_bound = numbered(Kind::ProgressBar, 8006);
        for (key, name, ty) in [("value", "value", "Double"), ("diameter", "value", "Double"), ("height", "value", "Double"), ("start_angle", "value", "Double"), ("animate", "flag", "Boolean"),
            ("color", "tint", "Color"), ("fill", "tint", "Color"), ("text", "name", "String"), ("font_size", "value", "Double"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double")] {
            bind_var(&mut progress_bound.props, key, name, ty);
        }
        let mut linear_bound = numbered(Kind::ProgressBar, 8007);
        *linear_bound.props.circular_mut() = false;
        linear_bound.props.text_mut().clear();
        for (key, name, ty) in [("value", "value", "Double"), ("height", "value", "Double"), ("animate", "flag", "Boolean"), ("color", "tint", "Color"), ("fill", "tint", "Color"), ("text", "count", "Integer")] {
            bind_var(&mut linear_bound.props, key, name, ty);
        }

        // Timer: new (a minute, counting down).
        let timer = numbered(Kind::Timer, 8101);
        // Counting up in HH:mm:ss from 90.5 s, every 10 ms (16 at least), the text block styled.
        let mut timer_up = numbered(Kind::Timer, 8102);
        timer_up.props.form_mut().count_up = true;
        timer_up.props.form_mut().timer_format = "HH:mm:ss".into();
        *timer_up.props.value_mut() = 90.5;
        timer_up.props.form_mut().update_interval_ms = 10.0;
        styled(&mut timer_up.props);
        // No style (Headline Small), no colour, the ⚙ of the text block, weight 0.
        let mut timer_bound = numbered(Kind::Timer, 8103);
        timer_bound.props.style_mut().clear();
        *timer_bound.props.color_mut() = ColorRef::None;
        timer_bound.props.button_mut().font_weight = 0;
        timer_bound.props.form_mut().timer_format = "ss".into();
        for (key, name, ty) in [("color", "tint", "Color"), ("font_size", "value", "Double"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double")] {
            bind_var(&mut timer_bound.props, key, name, ty);
        }
        // A button starting the first timer.
        let mut start = numbered(Kind::Button, 8104);
        let mut call = crate::actions::new_call(crate::actions::def("timer").unwrap());
        call.params.insert("widget".into(), "8101".into());
        start.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });

        // Tooltip: new around a Text; without a child.
        let mut tooltip = numbered(Kind::Tooltip, 8201);
        tooltip.children = vec![text(82011, "Hover me")];
        let tooltip_empty = numbered(Kind::Tooltip, 8202);
        // Long Press, Above, every spec row, Additional Flutter Properties.
        let mut tooltip_options = numbered(Kind::Tooltip, 8203);
        *tooltip_options.props.text_mut() = "It's here".into();
        tooltip_options.props.form_mut().tooltip_trigger = "Long Press".into();
        tooltip_options.props.form_mut().prefer_above = true;
        for (key, value) in [("tail_w", "30"), ("tail_l", "10"), ("background", "#123456ff"), ("offset", "6"), ("radius", "4"), ("elevation", "2"), ("wait", "200"), ("show", "3000")] {
            tooltip_options.props.spec.insert(key.into(), value.into());
        }
        tooltip_options.children = vec![text(82031, "Press")];
        tooltip_options.inspector.additional_properties = "enableFeedback: true,".into();
        // Manual, on focus, the text block styled, no background (Unset).
        let mut tooltip_focus = numbered(Kind::Tooltip, 8204);
        tooltip_focus.props.form_mut().tooltip_trigger = "Manual".into();
        tooltip_focus.props.spec.insert("focus".into(), "true".into());
        tooltip_focus.props.spec.insert("background".into(), "".into());
        styled(&mut tooltip_focus.props);
        tooltip_focus.children = vec![numbered(Kind::TextField, 82041)];
        // Every ⚙ (the durations' aren't exported); the message from an Integer.
        let mut tooltip_bound = numbered(Kind::Tooltip, 8205);
        for (key, name, ty) in [("text", "name", "String"), ("color", "tint", "Color"), ("font_size", "value", "Double"), ("tail_w", "value", "Double"), ("tail_l", "value", "Double"),
            ("background", "tint", "Color"), ("offset", "value", "Double"), ("radius", "value", "Double"), ("elevation", "value", "Double"), ("wait", "value", "Double"), ("show", "value", "Double")] {
            bind_var(&mut tooltip_bound.props, key, name, ty);
        }
        tooltip_bound.children = vec![text(82051, "Bound")];
        let mut tooltip_count = numbered(Kind::Tooltip, 8206);
        bind_var(&mut tooltip_count.props, "text", "count", "Integer");
        // A focus border and an action on the tooltip itself.
        let mut tooltip_tap = numbered(Kind::Tooltip, 8207);
        tooltip_tap.children = vec![text(82071, "Tap")];
        tooltip_tap.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        tooltip_tap.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });

        // AspectRatio: new around a Container; without a child; a preset; from a variable.
        let mut ratio = numbered(Kind::AspectRatio, 8301);
        ratio.children = vec![numbered(Kind::Container, 83011)];
        let ratio_empty = numbered(Kind::AspectRatio, 8302);
        let mut ratio_wide = numbered(Kind::AspectRatio, 8303);
        ratio_wide.props.spec.insert("ratio".into(), "16:9".into());
        *ratio_wide.props.aspect_mut() = 16.0 / 9.0;
        ratio_wide.children = vec![text(83031, "Wide")];
        let mut ratio_bound = numbered(Kind::AspectRatio, 8304);
        bind_var(&mut ratio_bound.props, "aspect", "value", "Double");

        // Blur: new (no backdrop: the child blurred); without Should Apply Blur; a backdrop with its colour and corners;
        // Sigma Y apart; every value from a variable; without a child.
        let mut blur = numbered(Kind::Blur, 8401);
        blur.children = vec![text(84011, "Blurred")];
        let mut no_blur = numbered(Kind::Blur, 8402);
        no_blur.props.form_mut().apply_blur = false;
        no_blur.children = vec![text(84021, "Clear")];
        let mut backdrop = numbered(Kind::Blur, 8403);
        backdrop.props.form_mut().backdrop = true;
        backdrop.props.form_mut().sigma_y = Some(2.5);
        *backdrop.props.value_mut() = 10.0;
        backdrop.children = vec![text(84031, "Frosted")];
        let mut backdrop_theme = numbered(Kind::Blur, 8404);
        backdrop_theme.props.form_mut().backdrop = true;
        *backdrop_theme.props.fill_mut() = ColorRef::theme("Primary");
        *backdrop_theme.props.radius_mut() = 0.0;
        let mut blur_bound = numbered(Kind::Blur, 8405);
        blur_bound.props.form_mut().backdrop = true;
        for (key, name, ty) in [("value", "value", "Double"), ("radius", "value", "Double"), ("fill", "tint", "Color")] {
            bind_var(&mut blur_bound.props, key, name, ty);
        }
        let mut blur_sigma = numbered(Kind::Blur, 8406);
        blur_sigma.props.form_mut().sigma_y = Some(0.5);
        bind_var(&mut blur_sigma.props, "value", "value", "Double");

        // Transform: new (Rotate 0) around a Text; a rotation with its origin, animated or not; Scale, animated with an
        // origin or not; Translate (its origin isn't written); old Scale slider values (2.0, 0.0); ⚙; no child.
        let transform = |id: u64, entries: &[(&str, &str)], f: &dyn Fn(&mut Node)| {
            let mut n = numbered(Kind::Transform, id);
            for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
            n.children = vec![text(id * 10 + 1, "Moved")];
            f(&mut n);
            n
        };
        let transforms = vec![
            transform(8501, &[], &|_| {}),
            transform(8502, &[("rotate", "45"), ("origin", "Top Left"), ("animate", "true")], &|_| {}),
            transform(8503, &[("rotate", "-30"), ("origin", "Bottom Right")], &|_| {}),
            transform(8504, &[("type", "Scale"), ("scale", "1.5"), ("origin", "Center Left"), ("animate", "true")], &|_| {}),
            transform(8505, &[("type", "Scale"), ("scale", "0.75")], &|_| {}),
            transform(8506, &[("type", "Translate"), ("dx", "12"), ("dy", "-4"), ("origin", "Top Right")], &|_| {}),
            transform(8507, &[], &|n| *n.props.value_mut() = 2.0),
            transform(8508, &[], &|n| *n.props.value_mut() = 0.0),
            transform(8509, &[("type", "Translate")], &|n| { for key in ["dx", "dy", "rotate", "scale"] { bind_var(&mut n.props, key, "value", "Double"); } }),
            transform(8510, &[("type", "Scale")], &|n| { *n.props.value_mut() = 3.0; n.children.clear(); }),
        ];

        let mut kids = vec![progress, linear, percent, bold, no_text, progress_bound, linear_bound, timer, timer_up, timer_bound, start, tooltip, tooltip_empty, tooltip_options,
            tooltip_focus, tooltip_bound, tooltip_count, tooltip_tap, ratio, ratio_empty, ratio_wide, ratio_bound, blur, no_blur, backdrop, backdrop_theme, blur_bound, blur_sigma];
        kids.extend(transforms);
        p.pages[0].root.children = kids;
        let mut root = Node::new(Kind::Column);
        root.id = 8601;
        let mut focus = numbered(Kind::Tooltip, 8604);
        focus.props.spec.insert("focus".into(), "true".into());
        root.children = vec![numbered(Kind::ProgressBar, 8602), numbered(Kind::Timer, 8603), focus, numbered(Kind::Blur, 8605), numbered(Kind::Transform, 8606), numbered(Kind::AspectRatio, 8607)];
        p.components.push(Component { id: 8600, name: "SpecialCard".into(), root });
        p
    }

    /// ProgressBars, Timers, Tooltips, AspectRatios, Blurs and Transforms in their main states, the whole page file, a
    /// component, flutter_flow_widgets.dart and pubspec.yaml, as the generator wrote them before the six moved to the
    /// registry.
    #[test]
    fn specialised_a_widgets_export_as_before() {
        let p = specialised_a_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "specialised_a.dart");
        golden_eq!(component, "specialised_a_component.dart");
        golden_eq!(widgets, "specialised_a_widgets.dart");
        golden_eq!(pubspec, "specialised_a_pubspec.yaml");
    }

    /// `FlowApp::issues()` for ProgressBars, Timers, Tooltips, AspectRatios, Blurs and Transforms, as they came before
    /// the six moved to the registry (none of them has a rule of its own): the checks around them (an unknown
    /// Visibility variable, an action without a page, the semantic label warning, a focus border without width or
    /// colour, a Timer action without its Timer) on each kind.
    #[test]
    fn specialised_a_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let mut p = specialised_a_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::ProgressBar, Kind::Timer, Kind::Tooltip, Kind::AspectRatio, Kind::Blur, Kind::Transform].into_iter().enumerate() {
            let mut n = numbered(kind, 8701 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        let mut start = numbered(Kind::Button, 8710);
        start.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(crate::actions::new_call(crate::actions::def("timer").unwrap()))] });
        kids.push(start);
        p.pages[0].root.id = 8700;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
            "2 Navigate To has no page selected Some(8701)",
            "1 Visibility uses an unknown variable \"missing\" Some(8701)",
            "2 Focus border width is not set Some(8701)",
            "2 Focus border color is not set Some(8701)",
            "1 ProgressBarOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(8701)",
            "2 Navigate To has no page selected Some(8702)",
            "1 Visibility uses an unknown variable \"missing\" Some(8702)",
            "2 Focus border width is not set Some(8702)",
            "2 Focus border color is not set Some(8702)",
            "1 TimerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(8702)",
            "2 Navigate To has no page selected Some(8703)",
            "1 Visibility uses an unknown variable \"missing\" Some(8703)",
            "2 Focus border width is not set Some(8703)",
            "2 Focus border color is not set Some(8703)",
            "1 TooltipOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(8703)",
            "2 Navigate To has no page selected Some(8704)",
            "1 Visibility uses an unknown variable \"missing\" Some(8704)",
            "2 Focus border width is not set Some(8704)",
            "2 Focus border color is not set Some(8704)",
            "1 AspectRatioOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(8704)",
            "2 Navigate To has no page selected Some(8705)",
            "1 Visibility uses an unknown variable \"missing\" Some(8705)",
            "2 Focus border width is not set Some(8705)",
            "2 Focus border color is not set Some(8705)",
            "1 BlurOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(8705)",
            "2 Navigate To has no page selected Some(8706)",
            "1 Visibility uses an unknown variable \"missing\" Some(8706)",
            "2 Focus border width is not set Some(8706)",
            "2 Focus border color is not set Some(8706)",
            "1 TransformOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(8706)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `specialised_b_widgets_export_as_before`: Forms, ConditionalBuilders, MouseRegions, Draggables,
    /// DragTargets, SwipeableStacks and FlippableCards in their main states, buttons with their actions (Validate Form,
    /// Swipeable Stack, Flippable Card), and a component holding a Form, a MouseRegion, a Draggable and a
    /// ConditionalBuilder.
    fn specialised_b_project() -> Project {
        use crate::model::{Action, ActionFlow, ColorRef, Component, Trigger, VarType};
        let mut p = Project::blank("SpecialisedB");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("ready", VarType::Boolean, "false"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let mut names = crate::model::Variable::new("names", VarType::String, "[\"A\",\"B\"]");
        names.is_list = true;
        p.app_state.push(names);
        p.pages[0].state.push(crate::model::Variable::new("pageOpen", VarType::Boolean, "false"));
        let text = |id: u64, t: &str| { let mut n = Node::new(Kind::Text); n.id = id; *n.props.text_mut() = t.into(); n };
        let spec = |n: &mut Node, entries: &[(&str, &str)]| { for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); } };
        let call = |kind: &str, params: &[(&str, &str)]| {
            let mut c = crate::actions::new_call(crate::actions::def(kind).unwrap());
            for (key, value) in params { c.params.insert((*key).into(), (*value).into()); }
            Action::Do(c)
        };

        // Form: new (two TextFields and a Button, Spacing 12); no spacing; Spacing from a variable; no children.
        let form = numbered(Kind::Form, 9001);
        let mut form_tight = numbered(Kind::Form, 9002);
        *form_tight.props.spacing_mut() = 0.0;
        let mut form_bound = numbered(Kind::Form, 9003);
        *form_bound.props.spacing_mut() = 0.0;
        bind_var(&mut form_bound.props, "spacing", "value", "Double");
        let mut form_empty = numbered(Kind::Form, 9004);
        form_empty.children.clear();
        *form_empty.props.spacing_mut() = 7.5;
        let mut validate = numbered(Kind::Button, 9005);
        validate.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![call("validate_form", &[("widget", "9001")])] });

        // ConditionalBuilder: new (no condition, two empty slots); a condition with its branches; two Else If, one
        // without a condition, a branch missing; a page state condition; no children.
        let builder = numbered(Kind::ConditionalBuilder, 9101);
        let mut builder_flag = numbered(Kind::ConditionalBuilder, 9102);
        *builder_flag.props.label_mut() = "flag".into();
        builder_flag.children = vec![text(91021, "Yes"), text(91022, "No")];
        let mut builder_else = numbered(Kind::ConditionalBuilder, 9103);
        *builder_else.props.label_mut() = "flag".into();
        spec(&mut builder_else, &[("else_if", "ready\n"), ("cb_branches", "4"), ("cb_show", "1")]);
        builder_else.children = vec![text(91031, "First"), text(91032, "Second")];
        let mut builder_page = numbered(Kind::ConditionalBuilder, 9104);
        *builder_page.props.label_mut() = "pageOpen".into();
        builder_page.children = vec![text(91041, "Open"), numbered(Kind::Container, 91042)];
        let mut builder_empty = numbered(Kind::ConditionalBuilder, 9105);
        builder_empty.children.clear();

        // MouseRegion: new around a Text; Opaque and Grab; Click, None; no child; Opaque from a variable.
        let mouse = |id: u64, entries: &[(&str, &str)], child: bool| {
            let mut n = numbered(Kind::MouseRegion, id);
            spec(&mut n, entries);
            if child { n.children = vec![text(id * 10 + 1, "Hover")]; }
            n
        };
        let mut mouse_bound = mouse(9205, &[], true);
        bind_var(&mut mouse_bound.props, "opaque", "flag", "Boolean");
        let mice = vec![mouse(9201, &[], true), mouse(9202, &[("opaque", "true"), ("cursor", "Grab")], true), mouse(9203, &[("cursor", "Click")], true),
            mouse(9204, &[("cursor", "None"), ("opaque", "false")], false), mouse_bound];

        // Draggable: new (a String, no child); each type with a value and a child; Child When Dragging; Custom Feedback
        // with and without its third child; the value from a variable (not exported); a quote in the value.
        let drag = |id: u64, entries: &[(&str, &str)], kids: usize| {
            let mut n = numbered(Kind::Draggable, id);
            spec(&mut n, entries);
            n.children = (0..kids).map(|i| text(id * 10 + 1 + i as u64, ["Card", "Ghost", "Dragged"][i])).collect();
            n
        };
        let mut drag_bound = drag(9208, &[("value", "fixed")], 1);
        bind_var(&mut drag_bound.props, "value", "name", "String");
        let drags = vec![drag(9301, &[], 0), drag(9302, &[("type", "Integer"), ("value", "7")], 1), drag(9303, &[("type", "Double"), ("value", "2.5")], 1),
            drag(9304, &[("type", "Boolean"), ("value", "true")], 1), drag(9305, &[("value", "card"), ("child_when_dragging", "true")], 2),
            drag(9306, &[("value", "card"), ("child_when_dragging", "true"), ("custom_feedback", "true")], 3), drag(9307, &[("custom_feedback", "true"), ("type", "Integer"), ("value", "x")], 1),
            drag_bound, drag(9309, &[("value", "it's")], 1)];

        // DragTarget: new (no child: its outlined box); a child; no colour; colour, height and radius from variables.
        let target = numbered(Kind::DragTarget, 9401);
        let mut target_child = numbered(Kind::DragTarget, 9402);
        target_child.children = vec![text(94021, "Drop")];
        *target_child.props.border_color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        let mut target_none = numbered(Kind::DragTarget, 9403);
        *target_none.props.border_color_mut() = ColorRef::None;
        *target_none.props.radius_mut() = 0.0;
        let mut target_bound = numbered(Kind::DragTarget, 9404);
        for (key, name, ty) in [("border_color", "tint", "Color"), ("height", "value", "Double"), ("radius", "value", "Double")] {
            bind_var(&mut target_bound.props, key, name, ty);
        }

        // SwipeableStack: new (three cards); Loop and Vertical; every number and the card padding; every ⚙; cards
        // generated from a list; no cards.
        let stack = numbered(Kind::SwipeableStack, 9501);
        let mut stack_loop = numbered(Kind::SwipeableStack, 9502);
        spec(&mut stack_loop, &[("loop", "true"), ("direction", "Vertical"), ("active_page", "1")]);
        let mut stack_numbers = numbered(Kind::SwipeableStack, 9503);
        spec(&mut stack_numbers, &[("count", "5"), ("scale", "0.8"), ("threshold", "0.3"), ("max_angle", "20"), ("offset_x", "4"), ("offset_y", "-8"), ("card_pad", "4,8,4,8")]);
        stack_numbers.props.height = 320.0;
        let mut stack_bound = numbered(Kind::SwipeableStack, 9504);
        bind_var(&mut stack_bound.props, "loop", "flag", "Boolean");
        bind_var(&mut stack_bound.props, "direction", "name", "String");
        bind_var(&mut stack_bound.props, "count", "count", "Integer");
        for key in ["scale", "threshold", "max_angle", "offset_x", "offset_y", "height"] {
            bind_var(&mut stack_bound.props, key, "value", "Double");
        }
        let mut stack_generated = numbered(Kind::SwipeableStack, 9505);
        stack_generated.children = vec![text(95051, "Card")];
        let mut list = crate::bindings::Binding::new(crate::bindings::Source::AppState, "names");
        list.ty = Some(VarType::String);
        stack_generated.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "name".into(), value: Some(list), max_items: 2 });
        let mut stack_empty = numbered(Kind::SwipeableStack, 9506);
        stack_empty.children.clear();
        spec(&mut stack_empty, &[("count", "0")]);

        // FlippableCard: new (front and back); every option; one side only; no sides; Flip on Tap and the duration from
        // variables (not exported).
        let flip = numbered(Kind::FlippableCard, 9601);
        let mut flip_options = numbered(Kind::FlippableCard, 9602);
        spec(&mut flip_options, &[("back", "true"), ("flip_tap", "false"), ("direction", "Vertical"), ("duration", "800")]);
        let mut flip_one = numbered(Kind::FlippableCard, 9603);
        flip_one.children.truncate(1);
        let mut flip_none = numbered(Kind::FlippableCard, 9604);
        flip_none.children.clear();
        let mut flip_bound = numbered(Kind::FlippableCard, 9605);
        bind_var(&mut flip_bound.props, "flip_tap", "flag", "Boolean");
        bind_var(&mut flip_bound.props, "duration", "count", "Integer");

        // Buttons acting on the stack and the card.
        let mut swipe = numbered(Kind::Button, 9701);
        swipe.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![call("swipeable_stack", &[("widget", "9501"), ("action", "Swipe Right")]), call("clear_swipeable_stack", &[("widget", "9502")])] });
        let mut flip_it = numbered(Kind::Button, 9702);
        flip_it.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![call("flippable_card", &[("widget", "9601")])] });

        let mut kids = vec![form, form_tight, form_bound, form_empty, validate, builder, builder_flag, builder_else, builder_page, builder_empty];
        kids.extend(mice);
        kids.extend(drags);
        kids.extend([target, target_child, target_none, target_bound, stack, stack_loop, stack_numbers, stack_bound, stack_generated, stack_empty, flip, flip_options, flip_one,
            flip_none, flip_bound, swipe, flip_it]);
        p.pages[0].root.children = kids;
        let mut root = Node::new(Kind::Column);
        root.id = 9801;
        let mut inner_builder = numbered(Kind::ConditionalBuilder, 9805);
        *inner_builder.props.label_mut() = "ready".into();
        root.children = vec![numbered(Kind::Form, 9802), mouse(9803, &[("cursor", "Help")], true), drag(9804, &[("type", "Double"), ("value", "1")], 1), inner_builder,
            numbered(Kind::DragTarget, 9806), numbered(Kind::SwipeableStack, 9807), numbered(Kind::FlippableCard, 9808)];
        p.components.push(Component { id: 9800, name: "SpecialB".into(), root });
        p
    }

    /// Forms, ConditionalBuilders, MouseRegions, Draggables, DragTargets, SwipeableStacks and FlippableCards in their
    /// main states, the whole page file, a component, flutter_flow_widgets.dart and pubspec.yaml, as the generator
    /// wrote them before the seven moved to the registry.
    #[test]
    fn specialised_b_widgets_export_as_before() {
        let p = specialised_b_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "specialised_b.dart");
        golden_eq!(component, "specialised_b_component.dart");
        golden_eq!(widgets, "specialised_b_widgets.dart");
        golden_eq!(pubspec, "specialised_b_pubspec.yaml");
    }

    /// `FlowApp::issues()` for Forms, ConditionalBuilders, MouseRegions, Draggables, DragTargets, SwipeableStacks and
    /// FlippableCards, as they came before the seven moved to the registry (none of them has a rule of its own): the
    /// checks around them (an unknown Visibility variable, an action without a page, the semantic label warning, a
    /// focus border without width or colour, actions on them without their widget) on each kind.
    #[test]
    fn specialised_b_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let mut p = specialised_b_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::Form, Kind::ConditionalBuilder, Kind::MouseRegion, Kind::Draggable, Kind::DragTarget, Kind::SwipeableStack, Kind::FlippableCard].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        let mut act = numbered(Kind::Button, 9910);
        act.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: ["validate_form", "swipeable_stack", "clear_swipeable_stack", "flippable_card"].iter()
            .map(|kind| Action::Do(crate::actions::new_call(crate::actions::def(kind).unwrap()))).collect() });
        kids.push(act);
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 FormOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "0 Button on HomePage has no action Some(99012)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 ConditionalBuilderOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        "2 Navigate To has no page selected Some(9903)",
        "1 Visibility uses an unknown variable \"missing\" Some(9903)",
        "2 Focus border width is not set Some(9903)",
        "2 Focus border color is not set Some(9903)",
        "1 MouseRegionOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9903)",
        "2 Navigate To has no page selected Some(9904)",
        "1 Visibility uses an unknown variable \"missing\" Some(9904)",
        "2 Focus border width is not set Some(9904)",
        "2 Focus border color is not set Some(9904)",
        "1 DraggableOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9904)",
        "2 Navigate To has no page selected Some(9905)",
        "1 Visibility uses an unknown variable \"missing\" Some(9905)",
        "2 Focus border width is not set Some(9905)",
        "2 Focus border color is not set Some(9905)",
        "1 DragTargetOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9905)",
        "2 Navigate To has no page selected Some(9906)",
        "1 Visibility uses an unknown variable \"missing\" Some(9906)",
        "2 Focus border width is not set Some(9906)",
        "2 Focus border color is not set Some(9906)",
        "1 SwipeableStackOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9906)",
        "2 Navigate To has no page selected Some(9907)",
        "1 Visibility uses an unknown variable \"missing\" Some(9907)",
        "2 Focus border width is not set Some(9907)",
        "2 Focus border color is not set Some(9907)",
        "1 FlippableCardOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9907)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `specialised_c_widgets_export_as_before`: Markdowns, HtmlViews, Barcodes, LottieAnimations and
    /// RiveAnimations in their main states, buttons with their actions (Lottie Animation, Rive Animation), and a
    /// component holding one of each.
    fn specialised_c_project() -> Project {
        use crate::model::{Action, ActionFlow, Component, Trigger, VarType};
        let mut p = Project::blank("SpecialisedC");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let spec = |n: &mut Node, entries: &[(&str, &str)]| { for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); } };
        let with = |kind: Kind, id: u64, entries: &[(&str, &str)]| { let mut n = numbered(kind, id); spec(&mut n, entries); n };
        let call = |kind: &str, params: &[(&str, &str)]| {
            let mut c = crate::actions::new_call(crate::actions::def(kind).unwrap());
            for (key, value) in params { c.params.insert((*key).into(), (*value).into()); }
            Action::Do(c)
        };
        let mut kids = vec![];

        // Markdown: new; a text with a quote and lines, not selectable; the text from a String and from an Integer
        // variable; Selectable from a variable (not exported); no text.
        kids.push(numbered(Kind::Markdown, 9001));
        let mut md = numbered(Kind::Markdown, 9002);
        *md.props.text_mut() = "It's *here*\n- one\n- two".into();
        md.props.form_mut().selectable = false;
        kids.push(md);
        let mut md = numbered(Kind::Markdown, 9003);
        bind_var(&mut md.props, "text", "name", "String");
        kids.push(md);
        let mut md = numbered(Kind::Markdown, 9004);
        bind_var(&mut md.props, "text", "count", "Integer");
        kids.push(md);
        let mut md = numbered(Kind::Markdown, 9005);
        bind_var(&mut md.props, "selectable", "flag", "Boolean");
        kids.push(md);
        let mut md = numbered(Kind::Markdown, 9006);
        md.props.text_mut().clear();
        kids.push(md);

        // HtmlView: new; HTML with a quote; the HTML from a variable; none.
        kids.push(numbered(Kind::HtmlView, 9011));
        let mut html = numbered(Kind::HtmlView, 9012);
        *html.props.text_mut() = "<p class='x'>It's</p>".into();
        kids.push(html);
        let mut html = numbered(Kind::HtmlView, 9013);
        bind_var(&mut html.props, "text", "name", "String");
        kids.push(html);
        let mut html = numbered(Kind::HtmlView, 9014);
        html.props.text_mut().clear();
        kids.push(html);

        // Barcode: new (its stored text, not the panel's value); each 2D and 1D type with a value; an unknown type;
        // the value from a variable; a value ⚙ without a typed value (the stored text then); the stored text from a
        // variable; no text nor value (the row's default); sizes in %, ∞ and emptied; sizes from variables (not
        // exported); colours custom, Unset and from variables; Show Text off and from a variable.
        kids.push(numbered(Kind::Barcode, 9021));
        for (i, ty) in ["Data Matrix", "PDF417", "Aztec", "QR-Code"].iter().enumerate() {
            kids.push(with(Kind::Barcode, 9022 + i as u64, &[("type", ty), ("value", "2D-42")]));
        }
        for (i, ty) in ["Code 128", "Code 39", "Code 93", "EAN-13", "EAN-8", "UPC-A", "ITF"].iter().enumerate() {
            kids.push(with(Kind::Barcode, 9026 + i as u64, &[("dims", "1D Barcode"), ("type1", ty), ("value", "123456789012"), ("show_text", if i % 2 == 0 { "false" } else { "true" })]));
        }
        kids.push(with(Kind::Barcode, 9033, &[("type", "Bogus"), ("type1", "EAN-8")]));
        let mut bc = with(Kind::Barcode, 9034, &[("value", "typed")]);
        bind_var(&mut bc.props, "value", "name", "String");
        kids.push(bc);
        let mut bc = numbered(Kind::Barcode, 9035);
        bind_var(&mut bc.props, "value", "name", "String");
        kids.push(bc);
        let mut bc = numbered(Kind::Barcode, 9036);
        bind_var(&mut bc.props, "text", "count", "Integer");
        kids.push(bc);
        let mut bc = numbered(Kind::Barcode, 9037);
        bc.props.text_mut().clear();
        kids.push(bc);
        kids.push(with(Kind::Barcode, 9038, &[("w", "50"), ("w_unit", "%"), ("h", "inf")]));
        kids.push(with(Kind::Barcode, 9039, &[("w", ""), ("h", "25"), ("h_unit", "%")]));
        let mut bc = numbered(Kind::Barcode, 9040);
        bind_var(&mut bc.props, "w", "value", "Double");
        bind_var(&mut bc.props, "h", "value", "Double");
        kids.push(bc);
        kids.push(with(Kind::Barcode, 9041, &[("fg", "#123456ff"), ("bg", "Primary"), ("value", "it's")]));
        kids.push(with(Kind::Barcode, 9042, &[("fg", ""), ("bg", "")]));
        let mut bc = numbered(Kind::Barcode, 9043);
        bind_var(&mut bc.props, "fg", "tint", "Color");
        bind_var(&mut bc.props, "bg", "tint", "Color");
        bind_var(&mut bc.props, "show_text", "flag", "Boolean");
        kids.push(bc);

        // LottieAnimation: new; an asset; Once, a frame rate and Cover; Auto Animate off and from a variable; the path
        // from a variable (not exported); an old project's path (label); sizes in % and ∞; an emptied frame rate and
        // path; the other fits.
        kids.push(numbered(Kind::LottieAnimation, 9051));
        kids.push(with(Kind::LottieAnimation, 9052, &[("source", "Asset"), ("path", "assets/lottie/hello.json")]));
        kids.push(with(Kind::LottieAnimation, 9053, &[("type", "Once"), ("frame_rate", "30"), ("fit", "Cover")]));
        kids.push(with(Kind::LottieAnimation, 9054, &[("auto", "false"), ("frame_rate", "24.5")]));
        let mut lottie = numbered(Kind::LottieAnimation, 9055);
        bind_var(&mut lottie.props, "auto", "flag", "Boolean");
        bind_var(&mut lottie.props, "path", "name", "String");
        kids.push(lottie);
        let mut lottie = numbered(Kind::LottieAnimation, 9056);
        *lottie.props.label_mut() = "https://example.com/old.json".into();
        kids.push(lottie);
        kids.push(with(Kind::LottieAnimation, 9057, &[("w", "40"), ("w_unit", "%"), ("h", "inf")]));
        kids.push(with(Kind::LottieAnimation, 9058, &[("frame_rate", ""), ("path", ""), ("w", "")]));
        for (i, fit) in ["Fill", "Fit Width", "Fit Height", "None", "Scale Down"].iter().enumerate() {
            kids.push(with(Kind::LottieAnimation, 9059 + i as u64, &[("fit", fit), ("type", "Loop")]));
        }

        // RiveAnimation: new; an asset with an artboard and animations; no artboard nor animations; an artboard with
        // spaces and an animation with a quote; an old project's path (label); sizes in % and ∞; Animation Type, Auto
        // Animate and the preview (not exported); the path, size and Auto Animate from variables; the other fits.
        kids.push(numbered(Kind::RiveAnimation, 9071));
        kids.push(with(Kind::RiveAnimation, 9072, &[("source", "Asset"), ("path", "assets/rive/hero.riv"), ("artboard", "Second"), ("animations", "Intro, Main Loop")]));
        kids.push(with(Kind::RiveAnimation, 9073, &[("artboard", ""), ("animations", "")]));
        kids.push(with(Kind::RiveAnimation, 9074, &[("artboard", "  Board 2 "), ("animations", "It's on,, ,Idle")]));
        let mut rive = numbered(Kind::RiveAnimation, 9075);
        *rive.props.label_mut() = "https://example.com/old.riv".into();
        kids.push(rive);
        kids.push(with(Kind::RiveAnimation, 9076, &[("w", "60"), ("w_unit", "%"), ("h", "inf")]));
        kids.push(with(Kind::RiveAnimation, 9077, &[("type", "Loop"), ("auto", "false"), ("preview", "true")]));
        let mut rive = numbered(Kind::RiveAnimation, 9078);
        for (key, name, ty) in [("path", "name", "String"), ("w", "value", "Double"), ("h", "value", "Double"), ("auto", "flag", "Boolean")] {
            bind_var(&mut rive.props, key, name, ty);
        }
        kids.push(rive);
        for (i, fit) in ["Fill", "Contain", "Fit Width", "Fit Height", "None", "Scale Down"].iter().enumerate() {
            kids.push(with(Kind::RiveAnimation, 9079 + i as u64, &[("fit", fit)]));
        }

        // Buttons playing, pausing and stopping the animations.
        let mut play = numbered(Kind::Button, 9091);
        play.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![call("lottie_animation", &[("widget", "9051"), ("action", "Play")]),
            call("lottie_animation", &[("widget", "9052"), ("action", "Pause")]), call("lottie_animation", &[("widget", "9053"), ("action", "Stop")])] });
        kids.push(play);
        let mut rive_play = numbered(Kind::Button, 9092);
        rive_play.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![call("rive_animation", &[("widget", "9071"), ("action", "Play")]),
            call("rive_animation", &[("widget", "9072"), ("action", "Pause")])] });
        kids.push(rive_play);
        p.pages[0].root.children = kids;

        let mut root = Node::new(Kind::Column);
        root.id = 9801;
        let mut md = numbered(Kind::Markdown, 9802);
        bind_var(&mut md.props, "text", "name", "String");
        root.children = vec![md, numbered(Kind::HtmlView, 9803), with(Kind::Barcode, 9804, &[("value", "component")]), with(Kind::LottieAnimation, 9805, &[("type", "Once")]),
            with(Kind::RiveAnimation, 9806, &[("animations", "Idle")])];
        p.components.push(Component { id: 9800, name: "SpecialC".into(), root });
        p
    }

    /// Markdowns, HtmlViews, Barcodes, LottieAnimations and RiveAnimations in their main states, the whole page file, a
    /// component, flutter_flow_widgets.dart and pubspec.yaml, as the generator wrote them before the five moved to the
    /// registry.
    #[test]
    fn specialised_c_widgets_export_as_before() {
        let p = specialised_c_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "specialised_c.dart");
        golden_eq!(component, "specialised_c_component.dart");
        golden_eq!(widgets, "specialised_c_widgets.dart");
        golden_eq!(pubspec, "specialised_c_pubspec.yaml");
    }

    /// `FlowApp::issues()` for Markdowns, HtmlViews, Barcodes, LottieAnimations and RiveAnimations, as they came before
    /// the five moved to the registry (none of them has a rule of its own): the checks around them (an unknown
    /// Visibility variable, an action without a page, the semantic label warning, a focus border without width or
    /// colour, actions on them without their widget) on each kind.
    #[test]
    fn specialised_c_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let mut p = specialised_c_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::Markdown, Kind::HtmlView, Kind::Barcode, Kind::LottieAnimation, Kind::RiveAnimation].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        let mut act = numbered(Kind::Button, 9910);
        act.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: ["lottie_animation", "rive_animation"].iter()
            .map(|kind| Action::Do(crate::actions::new_call(crate::actions::def(kind).unwrap()))).collect() });
        kids.push(act);
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 MarkdownOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 HtmlViewOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        "2 Navigate To has no page selected Some(9903)",
        "1 Visibility uses an unknown variable \"missing\" Some(9903)",
        "2 Focus border width is not set Some(9903)",
        "2 Focus border color is not set Some(9903)",
        "1 BarcodeOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9903)",
        "2 Navigate To has no page selected Some(9904)",
        "1 Visibility uses an unknown variable \"missing\" Some(9904)",
        "2 Focus border width is not set Some(9904)",
        "2 Focus border color is not set Some(9904)",
        "1 LottieAnimationOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9904)",
        "2 Navigate To has no page selected Some(9905)",
        "1 Visibility uses an unknown variable \"missing\" Some(9905)",
        "2 Focus border width is not set Some(9905)",
        "2 Focus border color is not set Some(9905)",
        "1 RiveAnimationOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9905)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `specialised_d_widgets_export_as_before`: VideoPlayers, AudioPlayers, YoutubePlayers,
    /// MediaDisplays, WebViews and PdfViewers in their main states, and a component holding one of each.
    fn specialised_d_project() -> Project {
        use crate::model::{Component, SizeMode, VarType};
        let mut p = Project::blank("SpecialisedD");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(crate::model::Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        let spec = |n: &mut Node, entries: &[(&str, &str)]| { for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); } };
        let with = |kind: Kind, id: u64, entries: &[(&str, &str)]| { let mut n = numbered(kind, id); spec(&mut n, entries); n };
        // The widget's own Width and Height as the size pair stores them (None: unset, ∞: Fill), in % when `percent`.
        let sized = |n: &mut Node, width: Option<f32>, height: Option<f32>, percent: bool| {
            let mode = |v: Option<f32>| match v { None => SizeMode::Auto, Some(x) if x.is_infinite() => SizeMode::Fill, Some(_) => SizeMode::Fixed };
            n.props.width_mode = mode(width);
            n.props.height_mode = mode(height);
            if let Some(w) = width.filter(|w| w.is_finite()) { n.props.width = w; }
            if let Some(h) = height.filter(|h| h.is_finite()) { n.props.height = h; }
            if percent {
                n.props.spec.insert("width_unit".into(), "%".into());
                n.props.spec.insert("height_unit".into(), "%".into());
            }
        };
        let mut kids = vec![];

        // VideoPlayer: new; every option changed (an asset path with a quote); a fixed width and an infinite height;
        // sizes in %; an emptied path and aspect ratio; another aspect ratio; every ⚙ (Load on Page Load and Pause on
        // Forward Navigation aren't exported).
        kids.push(numbered(Kind::VideoPlayer, 9101));
        kids.push(with(Kind::VideoPlayer, 9102, &[("aspect", "1.78"), ("source", "Asset"), ("path", "assets/videos/it's.mp4"), ("autoplay", "true"), ("loop", "false"),
            ("controls", "false"), ("fullscreen", "false"), ("speed", "true"), ("preload", "false"), ("pause_nav", "false")]));
        let mut video = numbered(Kind::VideoPlayer, 9103);
        sized(&mut video, Some(320.0), Some(f32::INFINITY), false);
        kids.push(video);
        let mut video = numbered(Kind::VideoPlayer, 9104);
        sized(&mut video, Some(80.0), Some(40.0), true);
        kids.push(video);
        kids.push(with(Kind::VideoPlayer, 9105, &[("path", ""), ("aspect", "")]));
        kids.push(with(Kind::VideoPlayer, 9106, &[("aspect", "0.5625")]));
        let mut video = numbered(Kind::VideoPlayer, 9107);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "count", "Integer"), ("path", "name", "String"), ("autoplay", "flag", "Boolean"), ("loop", "flag", "Boolean"),
            ("controls", "flag", "Boolean"), ("fullscreen", "flag", "Boolean"), ("speed", "flag", "Boolean"), ("preload", "flag", "Boolean"), ("pause_nav", "flag", "Boolean")] {
            bind_var(&mut video.props, key, name, ty);
        }
        kids.push(video);

        // AudioPlayer: new; every option changed (a title with a quote, an asset, colours, an elevation; Pause on Forward
        // Navigation and Play in Background aren't exported); the Title Text Style changed; no theme style; the
        // Playback Duration Text Style changed; emptied colours, size, title and path; every ⚙.
        kids.push(numbered(Kind::AudioPlayer, 9111));
        kids.push(with(Kind::AudioPlayer, 9112, &[("title", "It's on"), ("source", "Asset"), ("path", "assets/audios/morning.mp3"), ("pause_nav", "false"), ("background", "Enabled"),
            ("fill", "#123456ff"), ("button", "Secondary"), ("active", "Tertiary"), ("inactive", "#00ff0080"), ("elevation", "4")]));
        let mut audio = numbered(Kind::AudioPlayer, 9113);
        {
            let p = &mut audio.props;
            *p.style_mut() = "Title Medium".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 700;
            *p.italic_mut() = true;
            *p.underline_mut() = true;
            p.button_mut().strikethrough = true;
            *p.font_size_mut() = 18.0;
            *p.color_mut() = crate::model::ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
            p.button_mut().line_height = 1.4;
            p.button_mut().letter_spacing = 0.5;
            *p.text_align_mut() = crate::model::TextAlignment::Center;
            p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
            *p.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        }
        kids.push(audio);
        let mut audio = numbered(Kind::AudioPlayer, 9114);
        audio.props.style_mut().clear();
        *audio.props.color_mut() = crate::model::ColorRef::None;
        *audio.props.bold_mut() = true;
        kids.push(audio);
        kids.push(with(Kind::AudioPlayer, 9115, &[("duration.style", "Body Small"), ("duration.size", "13"), ("duration.color", "Primary")]));
        kids.push(with(Kind::AudioPlayer, 9116, &[("fill", ""), ("button", ""), ("active", ""), ("inactive", ""), ("duration.size", ""), ("title", ""), ("path", "")]));
        let mut audio = numbered(Kind::AudioPlayer, 9117);
        for (key, name, ty) in [("title", "name", "String"), ("path", "name", "String"), ("pause_nav", "flag", "Boolean"), ("fill", "tint", "Color"), ("button", "tint", "Color"),
            ("active", "tint", "Color"), ("inactive", "tint", "Color"), ("elevation", "value", "Double"), ("font_size", "value", "Double"), ("color", "tint", "Color"),
            ("line_height", "value", "Double"), ("letter_spacing", "value", "Double"), ("duration.size", "value", "Double"), ("duration.color", "tint", "Color")] {
            bind_var(&mut audio.props, key, name, ty);
        }
        kids.push(audio);

        // YoutubePlayer: new; every option changed (Pause on Forward Navigation isn't exported); an infinite width and a
        // fixed height; sizes in %; an emptied URL; every ⚙.
        kids.push(numbered(Kind::YoutubePlayer, 9121));
        kids.push(with(Kind::YoutubePlayer, 9122, &[("url", "https://youtu.be/it's"), ("mute", "true"), ("controls", "false"), ("fullscreen", "false"), ("pause_nav", "false"),
            ("strict", "false")]));
        let mut youtube = numbered(Kind::YoutubePlayer, 9123);
        sized(&mut youtube, Some(f32::INFINITY), Some(220.0), false);
        kids.push(youtube);
        let mut youtube = numbered(Kind::YoutubePlayer, 9124);
        sized(&mut youtube, Some(90.0), Some(30.0), true);
        kids.push(youtube);
        kids.push(with(Kind::YoutubePlayer, 9125, &[("url", "")]));
        let mut youtube = numbered(Kind::YoutubePlayer, 9126);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "value", "Double"), ("url", "name", "String"), ("mute", "flag", "Boolean"), ("controls", "flag", "Boolean"),
            ("fullscreen", "flag", "Boolean"), ("pause_nav", "flag", "Boolean"), ("strict", "flag", "Boolean")] {
            bind_var(&mut youtube.props, key, name, ty);
        }
        kids.push(youtube);

        // MediaDisplay: new (no path: the sample photo); a picture with a quote, a size, a radius, Contain and Cached
        // (not exported); the other fits; a path of spaces; videos (.mp4 with the video options, .MOV with a query,
        // .webm, .m3u8) as FFVideoPlayer; an emptied radius and aspect ratio; sizes in % and ∞ of a picture and of a
        // video; the path, size and radius from variables (the path's ⚙ is exported only for a video); the switches'
        // ⚙ of a video.
        kids.push(numbered(Kind::MediaDisplay, 9131));
        let mut media = with(Kind::MediaDisplay, 9132, &[("path", "https://example.com/it's.jpg"), ("radius", "16"), ("fit", "Contain"), ("cached", "true")]);
        sized(&mut media, Some(240.0), Some(180.0), false);
        kids.push(media);
        for (i, fit) in ["Fill", "Cover", "Fit Width", "Fit Height", "None", "Scale Down"].iter().enumerate() {
            kids.push(with(Kind::MediaDisplay, 9133 + i as u64, &[("fit", fit), ("path", "assets/images/photo.png")]));
        }
        kids.push(with(Kind::MediaDisplay, 9139, &[("path", "   ")]));
        kids.push(with(Kind::MediaDisplay, 9140, &[("path", "https://example.com/clip.mp4"), ("view", "Video"), ("aspect", "1.5"), ("autoplay", "true"), ("loop", "false"),
            ("controls", "false"), ("fullscreen", "false"), ("speed", "true"), ("pause_nav", "false")]));
        kids.push(with(Kind::MediaDisplay, 9141, &[("path", "https://example.com/Clip.MOV?token=1")]));
        kids.push(with(Kind::MediaDisplay, 9142, &[("path", "assets/videos/loop.webm")]));
        kids.push(with(Kind::MediaDisplay, 9143, &[("path", "https://example.com/live.m3u8"), ("view", "Image")]));
        kids.push(with(Kind::MediaDisplay, 9144, &[("radius", ""), ("aspect", "")]));
        let mut media = numbered(Kind::MediaDisplay, 9145);
        sized(&mut media, Some(50.0), Some(f32::INFINITY), true);
        kids.push(media);
        let mut media = with(Kind::MediaDisplay, 9146, &[("path", "https://example.com/clip.mp4")]);
        sized(&mut media, Some(50.0), Some(25.0), true);
        kids.push(media);
        let mut media = numbered(Kind::MediaDisplay, 9147);
        for (key, name, ty) in [("path", "name", "String"), ("width", "value", "Double"), ("height", "count", "Integer"), ("radius", "value", "Double")] {
            bind_var(&mut media.props, key, name, ty);
        }
        kids.push(media);
        let mut media = with(Kind::MediaDisplay, 9148, &[("path", "https://example.com/clip.mp4")]);
        for (key, name, ty) in [("path", "name", "String"), ("width", "value", "Double"), ("height", "value", "Double"), ("autoplay", "flag", "Boolean"), ("loop", "flag", "Boolean"),
            ("controls", "flag", "Boolean"), ("fullscreen", "flag", "Boolean"), ("speed", "flag", "Boolean"), ("pause_nav", "flag", "Boolean")] {
            bind_var(&mut media.props, key, name, ty);
        }
        kids.push(media);

        // WebView: new; content from HTML (with a quote); HTML from a variable; HTML typed but switched off; every other
        // option changed (Bypass Domain Restrictions isn't exported); a fixed width and no height (500); sizes in %; an
        // emptied URL; every ⚙.
        kids.push(numbered(Kind::WebView, 9151));
        kids.push(with(Kind::WebView, 9152, &[("html_on", "true"), ("html", "<h1>Hello</h1>\n<p>It's here</p>")]));
        let mut web = with(Kind::WebView, 9153, &[("html_on", "true")]);
        bind_var(&mut web.props, "html", "name", "String");
        kids.push(web);
        kids.push(with(Kind::WebView, 9154, &[("html_on", "false"), ("html", "<p>off</p>")]));
        kids.push(with(Kind::WebView, 9155, &[("url", "https://example.com/it's"), ("bypass", "true"), ("vertical", "true"), ("horizontal", "true")]));
        let mut web = numbered(Kind::WebView, 9156);
        sized(&mut web, Some(360.0), None, false);
        kids.push(web);
        let mut web = numbered(Kind::WebView, 9157);
        sized(&mut web, Some(100.0), Some(60.0), true);
        kids.push(web);
        kids.push(with(Kind::WebView, 9158, &[("url", "")]));
        let mut web = numbered(Kind::WebView, 9159);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "value", "Double"), ("url", "name", "String"), ("bypass", "flag", "Boolean"), ("vertical", "flag", "Boolean"),
            ("horizontal", "flag", "Boolean")] {
            bind_var(&mut web.props, key, name, ty);
        }
        kids.push(web);

        // PdfViewer: new (the region's proxy); an asset scrolled horizontally without proxy (Use Proxy isn't exported);
        // a custom proxy URL (trimmed); a custom proxy without its URL; a URL typed but not custom; sizes; an emptied
        // path; every ⚙ (the proxy URL's isn't exported).
        kids.push(numbered(Kind::PdfViewer, 9171));
        kids.push(with(Kind::PdfViewer, 9172, &[("source", "Asset"), ("path", "assets/pdfs/it's.pdf"), ("horizontal", "true"), ("proxy", "false")]));
        kids.push(with(Kind::PdfViewer, 9173, &[("custom_proxy", "true"), ("proxy_url", "  https://proxy.example/?url=  ")]));
        kids.push(with(Kind::PdfViewer, 9174, &[("custom_proxy", "true"), ("proxy_url", "   ")]));
        kids.push(with(Kind::PdfViewer, 9175, &[("custom_proxy", "false"), ("proxy_url", "https://proxy.example/?url=")]));
        let mut pdf = numbered(Kind::PdfViewer, 9176);
        sized(&mut pdf, Some(f32::INFINITY), Some(70.0), true);
        kids.push(pdf);
        kids.push(with(Kind::PdfViewer, 9177, &[("path", "")]));
        let mut pdf = with(Kind::PdfViewer, 9178, &[("custom_proxy", "true"), ("proxy_url", "https://proxy.example/?url=")]);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "value", "Double"), ("path", "name", "String"), ("horizontal", "flag", "Boolean"), ("proxy", "flag", "Boolean"),
            ("proxy_url", "name", "String")] {
            bind_var(&mut pdf.props, key, name, ty);
        }
        kids.push(pdf);
        // A new MediaDisplay's sample photo (its stored label, the canvas' and the export's) is picked at random: the same
        // one for all here.
        for n in kids.iter_mut().filter(|n| n.kind == Kind::MediaDisplay) { *n.props.label_mut() = "https://picsum.photos/seed/7/600".into(); }
        p.pages[0].root.children = kids;

        let mut root = Node::new(Kind::Column);
        root.id = 9801;
        let mut video = numbered(Kind::VideoPlayer, 9802);
        bind_var(&mut video.props, "path", "name", "String");
        root.children = vec![video, with(Kind::AudioPlayer, 9803, &[("title", "component")]), numbered(Kind::YoutubePlayer, 9804),
            with(Kind::MediaDisplay, 9805, &[("path", "https://example.com/clip.mp4")]), numbered(Kind::WebView, 9806), with(Kind::PdfViewer, 9807, &[("horizontal", "true")])];
        p.components.push(Component { id: 9800, name: "SpecialD".into(), root });
        p
    }

    /// A page with a PdfViewer names the proxy of the computer's region (codegen::proxy_region): the same text
    /// whatever the region.
    fn any_proxy_region(code: &str) -> String {
        crate::codegen::FF_CORS_PROXIES.iter().fold(code.to_string(), |code, (_, url)| code.replace(url, "<region proxy>"))
    }

    /// VideoPlayers, AudioPlayers, YoutubePlayers, MediaDisplays, WebViews and PdfViewers in their main states, the
    /// whole page file, a component, flutter_flow_widgets.dart (their helper classes) and pubspec.yaml, as the
    /// generator wrote them before the six moved to the registry.
    #[test]
    fn specialised_d_widgets_export_as_before() {
        let p = specialised_d_project();
        let got = any_proxy_region(&crate::codegen::page_file(&p, &p.pages[0]).text);
        let component = any_proxy_region(&crate::codegen::component_file(&p, &p.components[0]).text);
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "specialised_d.dart");
        golden_eq!(component, "specialised_d_component.dart");
        golden_eq!(widgets, "specialised_d_widgets.dart");
        golden_eq!(pubspec, "specialised_d_pubspec.yaml");
    }

    /// `FlowApp::issues()` for VideoPlayers, AudioPlayers, YoutubePlayers, MediaDisplays, WebViews and PdfViewers, as
    /// they came before the six moved to the registry (none of them has a rule of its own): the checks around them (an
    /// unknown Visibility variable, an action without a page, the semantic label warning, a focus border without width
    /// or colour) on each kind.
    #[test]
    fn specialised_d_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let mut p = specialised_d_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::VideoPlayer, Kind::AudioPlayer, Kind::YoutubePlayer, Kind::MediaDisplay, Kind::WebView, Kind::PdfViewer].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 VideoPlayerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 AudioPlayerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        "2 Navigate To has no page selected Some(9903)",
        "1 Visibility uses an unknown variable \"missing\" Some(9903)",
        "2 Focus border width is not set Some(9903)",
        "2 Focus border color is not set Some(9903)",
        "1 YoutubePlayerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9903)",
        "2 Navigate To has no page selected Some(9904)",
        "1 Visibility uses an unknown variable \"missing\" Some(9904)",
        "2 Focus border width is not set Some(9904)",
        "2 Focus border color is not set Some(9904)",
        "1 MediaDisplayOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9904)",
        "2 Navigate To has no page selected Some(9905)",
        "1 Visibility uses an unknown variable \"missing\" Some(9905)",
        "2 Focus border width is not set Some(9905)",
        "2 Focus border color is not set Some(9905)",
        "1 WebViewOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9905)",
        "2 Navigate To has no page selected Some(9906)",
        "1 Visibility uses an unknown variable \"missing\" Some(9906)",
        "2 Focus border width is not set Some(9906)",
        "2 Focus border color is not set Some(9906)",
        "1 PdfViewerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9906)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `specialised_e_widgets_export_as_before`: GoogleMaps, StaticMaps, PlacePickers, LanguageSelectors
    /// and Calendars in their main states, and a component holding one of each.
    fn specialised_e_project() -> Project {
        use crate::model::{Component, DataType, SizeMode, VarType, Variable};
        let mut p = Project::blank("SpecialisedE");
        p.app_state.push(Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(Variable::new("tint", VarType::Color, "#FF5722"));
        // Marker sources: a LatLng, a list of them, data types with and without a LatLng field.
        p.data_types.push(DataType { name: "Place".into(), fields: vec![Variable::new("title", VarType::String, ""), Variable::new("location", VarType::LatLng, "")], folder: String::new() });
        p.data_types.push(DataType { name: "Thing".into(), fields: vec![Variable::new("title", VarType::String, "")], folder: String::new() });
        p.app_state.push(Variable::new("spot", VarType::LatLng, "13.1, -59.6"));
        let list = |mut v: Variable| { v.is_list = true; v };
        p.app_state.push(list(Variable::new("spots", VarType::LatLng, "")));
        let typed = |name: &str, ty: &str| { let mut v = Variable::new(name, VarType::DataType, ""); v.data_type = ty.into(); v };
        p.app_state.push(typed("place", "Place"));
        p.app_state.push(list(typed("places", "Place")));
        p.app_state.push(typed("thing", "Thing"));
        let spec = |n: &mut Node, entries: &[(&str, &str)]| { for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); } };
        let with = |kind: Kind, id: u64, entries: &[(&str, &str)]| { let mut n = numbered(kind, id); spec(&mut n, entries); n };
        // The widget's own Width and Height as the size pair stores them (None: unset, ∞: Fill), in % when `percent`.
        let sized = |n: &mut Node, width: Option<f32>, height: Option<f32>, percent: bool| {
            let mode = |v: Option<f32>| match v { None => SizeMode::Auto, Some(x) if x.is_infinite() => SizeMode::Fill, Some(_) => SizeMode::Fixed };
            n.props.width_mode = mode(width);
            n.props.height_mode = mode(height);
            if let Some(w) = width.filter(|w| w.is_finite()) { n.props.width = w; }
            if let Some(h) = height.filter(|h| h.is_finite()) { n.props.height = h; }
            if percent {
                n.props.spec.insert("width_unit".into(), "%".into());
                n.props.spec.insert("height_unit".into(), "%".into());
            }
        };
        let styled = |n: &mut Node| {
            let p = &mut n.props;
            *p.style_mut() = "Title Medium".into();
            p.button_mut().font_family = "Inter".into();
            p.button_mut().font_weight = 700;
            *p.italic_mut() = true;
            *p.underline_mut() = true;
            p.button_mut().strikethrough = true;
            *p.font_size_mut() = 18.0;
            *p.color_mut() = crate::model::ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
            p.button_mut().line_height = 1.4;
            p.button_mut().letter_spacing = 0.5;
            *p.text_align_mut() = crate::model::TextAlignment::Center;
            p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
            *p.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        };
        let mut kids = vec![];

        // GoogleMap: new; a single typed LatLng; a single one typed on two lines (the first kept); several typed (a bad
        // line and one out of range left out); Document markers (none), single and multiple; a LatLng variable, a list
        // of them; a data type variable and a list of them (their LatLng field); a data type without a LatLng field; a
        // variable of another type (the typed text then); None with LatLngs typed; every other option changed; the
        // other map types and styles; each marker colour; an emptied and a wrong centre and zoom; sizes, in %, ∞; every
        // ⚙ (the centre's, zoom's, Show Compass's and Allow Interacting's aren't exported).
        kids.push(numbered(Kind::GoogleMap, 9201));
        kids.push(with(Kind::GoogleMap, 9202, &[("markers", "Single"), ("marker_type", "LatLng"), ("marker_latlng", "13.1, -59.6")]));
        kids.push(with(Kind::GoogleMap, 9203, &[("markers", "Single"), ("marker_type", "LatLng"), ("marker_latlng", "13.1, -59.6\n13.2, -59.7")]));
        kids.push(with(Kind::GoogleMap, 9204, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6\nbad\n91, 0\n -12.5 ,130 ")]));
        kids.push(with(Kind::GoogleMap, 9205, &[("markers", "Single"), ("marker_document", "places/one")]));
        kids.push(with(Kind::GoogleMap, 9206, &[("markers", "Multiple"), ("marker_documents", "a\nb")]));
        kids.push(with(Kind::GoogleMap, 9207, &[("markers", "Single"), ("marker_type", "LatLng"), ("marker_latlng", " spot ")]));
        kids.push(with(Kind::GoogleMap, 9208, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "spots")]));
        kids.push(with(Kind::GoogleMap, 9209, &[("markers", "Single"), ("marker_type", "Data Type"), ("marker_data", "place")]));
        kids.push(with(Kind::GoogleMap, 9210, &[("markers", "Multiple"), ("marker_type", "Data Type"), ("marker_datas", "places")]));
        kids.push(with(Kind::GoogleMap, 9211, &[("markers", "Single"), ("marker_type", "Data Type"), ("marker_data", "thing")]));
        kids.push(with(Kind::GoogleMap, 9212, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "name")]));
        kids.push(with(Kind::GoogleMap, 9213, &[("markers", "None"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6")]));
        kids.push(with(Kind::GoogleMap, 9214, &[("marker_icon", "Asset"), ("marker_color", "Azure"), ("map_type", "Hybrid"), ("map_style", "Night"), ("lat", " 48.8566 "),
            ("lng", "2.3522"), ("zoom", "11.5"), ("interact", "false"), ("zooming", "false"), ("zoom_buttons", "false"), ("gestures", "true"), ("user_location", "true"),
            ("compass", "true"), ("toolbar", "true"), ("traffic", "true"), ("center_tap", "false"), ("update_move", "true")]));
        kids.push(with(Kind::GoogleMap, 9215, &[("map_type", "Satellite"), ("map_style", "Silver")]));
        kids.push(with(Kind::GoogleMap, 9216, &[("map_type", "Terrain"), ("map_style", "It's mine")]));
        kids.push(with(Kind::GoogleMap, 9217, &[("map_type", "Roadmap"), ("map_style", "")]));
        for (i, colour) in ["Violet", "Red", "Orange", "Yellow", "Green", "Cyan", "Blue", "Magenta", "Rose", "Grey"].iter().enumerate() {
            kids.push(with(Kind::GoogleMap, 9218 + i as u64, &[("marker_color", colour)]));
        }
        kids.push(with(Kind::GoogleMap, 9228, &[("lat", ""), ("lng", "abc"), ("zoom", "")]));
        let mut map = numbered(Kind::GoogleMap, 9229);
        sized(&mut map, Some(320.0), Some(200.0), false);
        kids.push(map);
        let mut map = numbered(Kind::GoogleMap, 9230);
        sized(&mut map, Some(100.0), Some(40.0), true);
        kids.push(map);
        let mut map = numbered(Kind::GoogleMap, 9231);
        sized(&mut map, Some(f32::INFINITY), None, false);
        kids.push(map);
        let mut map = with(Kind::GoogleMap, 9232, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6")]);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "count", "Integer"), ("marker_latlngs", "name", "String"), ("lat", "value", "Double"), ("lng", "value", "Double"),
            ("zoom", "value", "Double"), ("interact", "flag", "Boolean"), ("zooming", "flag", "Boolean"), ("zoom_buttons", "flag", "Boolean"), ("gestures", "flag", "Boolean"),
            ("user_location", "flag", "Boolean"), ("compass", "flag", "Boolean"), ("toolbar", "flag", "Boolean"), ("traffic", "flag", "Boolean"), ("center_tap", "flag", "Boolean")] {
            bind_var(&mut map.props, key, name, ty);
        }
        kids.push(map);

        // StaticMap: new (no key); every option changed (a key and centre with spaces, a radius, a fit; Cached isn't
        // exported); the other styles; a marker URL with spaces and a quote (percent-encoded, before the colour); a
        // theme marker colour; an Unset one; sizes clamped to 1…1280, in % and ∞ (the stored numbers); an emptied
        // centre and zoom; every ⚙ (the numbers' variables land in the URL text).
        kids.push(numbered(Kind::StaticMap, 9241));
        kids.push(with(Kind::StaticMap, 9242, &[("key", " pk.test "), ("lat", " 48.8566 "), ("lng", "2.3522"), ("style", "Dark"), ("zoom", "14"), ("tilt", "30"), ("rotation", "45"),
            ("marker_color", "#ff0000ff"), ("radius", "12"), ("cached", "true"), ("fit", "Contain")]));
        for (i, style) in ["Streets", "Outdoors", "Satellite", "Light", "Other"].iter().enumerate() {
            kids.push(with(Kind::StaticMap, 9243 + i as u64, &[("style", style)]));
        }
        kids.push(with(Kind::StaticMap, 9248, &[("marker_url", " https://example.com/pin it's.png?x=1&y=2 "), ("marker_color", "#00ff00ff")]));
        kids.push(with(Kind::StaticMap, 9249, &[("marker_color", "Primary")]));
        kids.push(with(Kind::StaticMap, 9250, &[("marker_color", "")]));
        let mut map = numbered(Kind::StaticMap, 9251);
        sized(&mut map, Some(2000.0), Some(0.0), false);
        kids.push(map);
        let mut map = numbered(Kind::StaticMap, 9252);
        sized(&mut map, Some(80.0), Some(30.0), true);
        kids.push(map);
        let mut map = numbered(Kind::StaticMap, 9253);
        sized(&mut map, Some(f32::INFINITY), None, false);
        kids.push(map);
        kids.push(with(Kind::StaticMap, 9254, &[("lat", ""), ("zoom", ""), ("radius", "")]));
        let mut map = with(Kind::StaticMap, 9255, &[("marker_color", "Primary")]);
        for (key, name, ty) in [("key", "name", "String"), ("lat", "value", "Double"), ("lng", "value", "Double"), ("zoom", "count", "Integer"), ("tilt", "value", "Double"),
            ("rotation", "value", "Double"), ("marker_color", "tint", "Color"), ("marker_url", "name", "String"), ("width", "value", "Double"), ("height", "value", "Double"),
            ("radius", "value", "Double")] {
            bind_var(&mut map.props, key, name, ty);
        }
        kids.push(map);

        // PlacePicker: new; every option changed (a size, colours, elevation, border, radius, a text with a quote, the
        // icon's size, colour and padding); the text block changed with Max Lines; Max Lines 0 (none); no icon; no theme
        // style; an infinite width and a height in %; emptied colours and size; every ⚙ (the size's aren't exported; an
        // icon from a String variable keeps the icon set).
        kids.push(numbered(Kind::PlacePicker, 9261));
        let mut picker = with(Kind::PlacePicker, 9262, &[("w", "250"), ("h", "48"), ("fill", "#123456ff"), ("elevation", "2"), ("border", "Primary"), ("border_w", "2"),
            ("radius", "12"), ("icon", "map"), ("icon_size", "20"), ("icon_color", "Secondary"), ("btn_pad", "4,0,8,0")]);
        *picker.props.text_mut() = "It's here".into();
        kids.push(picker);
        let mut picker = with(Kind::PlacePicker, 9263, &[("max_lines", "2")]);
        styled(&mut picker);
        kids.push(picker);
        kids.push(with(Kind::PlacePicker, 9264, &[("max_lines", "0")]));
        kids.push(with(Kind::PlacePicker, 9265, &[("icon", "")]));
        let mut picker = numbered(Kind::PlacePicker, 9266);
        picker.props.style_mut().clear();
        *picker.props.color_mut() = crate::model::ColorRef::None;
        *picker.props.bold_mut() = true;
        kids.push(picker);
        kids.push(with(Kind::PlacePicker, 9267, &[("w", "inf"), ("h", "30"), ("h_unit", "%")]));
        kids.push(with(Kind::PlacePicker, 9268, &[("fill", ""), ("border", ""), ("w", ""), ("h", ""), ("icon_color", "")]));
        let mut picker = numbered(Kind::PlacePicker, 9269);
        for (key, name, ty) in [("w", "value", "Double"), ("h", "value", "Double"), ("fill", "tint", "Color"), ("elevation", "value", "Double"), ("border", "tint", "Color"),
            ("border_w", "value", "Double"), ("radius", "value", "Double"), ("icon", "name", "String"), ("icon_size", "value", "Double"), ("icon_color", "tint", "Color"),
            ("font_size", "value", "Double"), ("color", "tint", "Color"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double"), ("max_lines", "count", "Integer"),
            ("text", "name", "String")] {
            bind_var(&mut picker.props, key, name, ty);
        }
        kids.push(picker);

        // LanguageSelector: new (flags hidden); every option changed (colours, a radius, a flag size and gap, flags
        // shown); flags shown with the default gap; the text block changed; no theme style; a fixed width and an
        // infinite height; sizes in %; emptied colours and numbers; every ⚙ (the gap's isn't exported).
        kids.push(numbered(Kind::LanguageSelector, 9281));
        kids.push(with(Kind::LanguageSelector, 9282, &[("background", "#123456ff"), ("radius", "12"), ("border", "Primary"), ("items", "Secondary Background"), ("icon", "Tertiary"),
            ("flag", "28"), ("gap", "6"), ("hide_flags", "false")]));
        kids.push(with(Kind::LanguageSelector, 9283, &[("hide_flags", "false")]));
        let mut selector = numbered(Kind::LanguageSelector, 9284);
        styled(&mut selector);
        kids.push(selector);
        let mut selector = numbered(Kind::LanguageSelector, 9285);
        selector.props.style_mut().clear();
        *selector.props.bold_mut() = true;
        kids.push(selector);
        let mut selector = numbered(Kind::LanguageSelector, 9286);
        sized(&mut selector, Some(240.0), Some(f32::INFINITY), false);
        kids.push(selector);
        let mut selector = numbered(Kind::LanguageSelector, 9287);
        sized(&mut selector, Some(60.0), Some(10.0), true);
        kids.push(selector);
        kids.push(with(Kind::LanguageSelector, 9288, &[("background", ""), ("border", ""), ("radius", ""), ("flag", ""), ("gap", ""), ("hide_flags", "false")]));
        let mut selector = with(Kind::LanguageSelector, 9289, &[("hide_flags", "false")]);
        for (key, name, ty) in [("width", "value", "Double"), ("height", "count", "Integer"), ("background", "tint", "Color"), ("radius", "value", "Double"), ("border", "tint", "Color"),
            ("items", "tint", "Color"), ("icon", "tint", "Color"), ("flag", "value", "Double"), ("gap", "value", "Double"), ("hide_flags", "flag", "Boolean"),
            ("font_size", "value", "Double"), ("color", "tint", "Color"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double")] {
            bind_var(&mut selector.props, key, name, ty);
        }
        kids.push(selector);

        // Calendar: new; every option changed (Classic, a date range, an initial date and booked dates with spaces and a
        // quote, colours, every switch, a row height, the header hidden, two months, a cell radius); every style
        // changed; emptied colours, initial date and numbers (months: at least 1); months rounded, a selection and a
        // style of another form; every ⚙ (the initial and booked dates' aren't exported); an On Changed action (not
        // exported).
        kids.push(numbered(Kind::Calendar, 9301));
        kids.push(with(Kind::Calendar, 9302, &[("style", "Classic"), ("selection", "Date Range"), ("initial", "  2026-11-13  "), ("color", "#123456ff"), ("icon_color", "Tertiary"),
            ("week", "true"), ("monday", "true"), ("row_h", "48"), ("header", "Hidden"), ("months", "2"), ("cell_radius", "4.5"), ("outside", "false"), ("fixed", "true"),
            ("week_numbers", "true"), ("nav", "false"), ("booked", "2026-11-20, 2026-11-21\n it's \n")]));
        kids.push(with(Kind::Calendar, 9303, &[("title_style", "Headline Small"), ("dow_style", "Label Small"), ("date_style", "Body Large"), ("selected_style", "Title Large"),
            ("today_style", "Body Small"), ("booked_style", "Label Large"), ("inactive_style", "Body Small")]));
        kids.push(with(Kind::Calendar, 9304, &[("color", ""), ("icon_color", ""), ("initial", ""), ("row_h", ""), ("months", ""), ("cell_radius", "")]));
        kids.push(with(Kind::Calendar, 9305, &[("months", "2.6"), ("selection", "Sometimes"), ("style", "Fancy"), ("header", "Label")]));
        let mut calendar = numbered(Kind::Calendar, 9306);
        for (key, name, ty) in [("initial", "name", "String"), ("color", "tint", "Color"), ("icon_color", "tint", "Color"), ("week", "flag", "Boolean"), ("monday", "flag", "Boolean"),
            ("row_h", "value", "Double"), ("months", "count", "Integer"), ("cell_radius", "value", "Double"), ("outside", "flag", "Boolean"), ("fixed", "flag", "Boolean"),
            ("week_numbers", "flag", "Boolean"), ("nav", "flag", "Boolean"), ("booked", "name", "String")] {
            bind_var(&mut calendar.props, key, name, ty);
        }
        kids.push(calendar);
        let mut calendar = numbered(Kind::Calendar, 9307);
        calendar.flows.push(crate::model::ActionFlow { trigger: crate::model::Trigger::OnChanged, actions: vec![crate::model::Action::NavigateTo { page: 999 }] });
        kids.push(calendar);
        p.pages[0].root.children = kids;

        let mut root = Node::new(Kind::Column);
        root.id = 9801;
        let mut picker = numbered(Kind::PlacePicker, 9804);
        bind_var(&mut picker.props, "fill", "tint", "Color");
        root.children = vec![with(Kind::GoogleMap, 9802, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "spots")]),
            with(Kind::StaticMap, 9803, &[("key", "pk.component")]), picker, with(Kind::LanguageSelector, 9805, &[("hide_flags", "false")]),
            with(Kind::Calendar, 9806, &[("selection", "Date Range")])];
        p.components.push(Component { id: 9800, name: "SpecialE".into(), root });
        p
    }

    /// GoogleMaps, StaticMaps, PlacePickers, LanguageSelectors and Calendars in their main states, the whole page file,
    /// a component, flutter_flow_widgets.dart (FFGoogleMap with the map styles, FFCalendar), pubspec.yaml and
    /// lat_lng.dart, as the generator wrote them before the five moved to the registry. Nothing here depends on the
    /// date or the machine (the Calendar's days are chosen by the app, at run time).
    #[test]
    fn specialised_e_widgets_export_as_before() {
        let p = specialised_e_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        let lat_lng = crate::codegen::all_files(&p).into_iter().find(|f| f.path == "lib/flutter_flow/lat_lng.dart").map(|f| f.text).unwrap_or_default();
        golden_eq!(got, "specialised_e.dart");
        golden_eq!(component, "specialised_e_component.dart");
        golden_eq!(widgets, "specialised_e_widgets.dart");
        golden_eq!(pubspec, "specialised_e_pubspec.yaml");
        golden_eq!(lat_lng, "specialised_e_lat_lng.dart");
    }

    /// `FlowApp::issues()` for GoogleMaps, StaticMaps, PlacePickers, LanguageSelectors and Calendars, as they came before
    /// the five moved to the registry (a StaticMap without an API key has a warning of its own since; since 17/11, Document
    /// markers unset an error, a PlacePicker without a Google Maps API key a warning): the checks around them (an unknown
    /// Visibility variable, an action without a page, the semantic label warning, a focus border without width or
    /// colour) on each kind, and the project above (its data types and marker sources).
    #[test]
    fn specialised_e_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let full = specialised_e_project();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(full, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        // Document markers unset (17/11: a variable only, "Unset" in red as the original's): an error each
        // (crate::widgets::google_map's rule).
        let mut expected: Vec<String> = vec![
            "2 Google Map's Marker Document is unset: set it from a Firestore document (a Backend Query, a Document variable). Some(9205)".into(),
            "2 Google Map's Marker Documents is unset: set it from a list of Firestore documents (a Backend Query, a Document variable). Some(9206)".into(),
        ];
        // A static map without a Mapbox API Key (nor its ⚙): a warning each (crate::widgets::static_map's rule).
        expected.extend([9241, 9243, 9244, 9245, 9246, 9247, 9248, 9249, 9250, 9251, 9252, 9253, 9254].iter()
            .map(|id| format!("1 Static Map has no Mapbox API Key: please enter a valid API Key. Some({id})")));
        // A place picker without a Google Maps API Key (17/11): a warning each (crate::widgets::place_picker's rule).
        expected.extend((9261..=9269).map(|id| format!("1 Place Picker has no Google Maps API Key: add one in Settings › Google Maps to search places. Some({id})")));
        expected.push("2 Navigate To has no page selected Some(9307)".into());
        assert_eq!(got, expected, "\n{got:#?}");
        let mut p = specialised_e_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::GoogleMap, Kind::StaticMap, Kind::PlacePicker, Kind::LanguageSelector, Kind::Calendar].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 GoogleMapOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 StaticMapOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        "1 Static Map has no Mapbox API Key: please enter a valid API Key. Some(9902)",
        "2 Navigate To has no page selected Some(9903)",
        "1 Visibility uses an unknown variable \"missing\" Some(9903)",
        "2 Focus border width is not set Some(9903)",
        "2 Focus border color is not set Some(9903)",
        "1 PlacePickerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9903)",
        "1 Place Picker has no Google Maps API Key: add one in Settings › Google Maps to search places. Some(9903)",
        "2 Navigate To has no page selected Some(9904)",
        "1 Visibility uses an unknown variable \"missing\" Some(9904)",
        "2 Focus border width is not set Some(9904)",
        "2 Focus border color is not set Some(9904)",
        "1 LanguageSelectorOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9904)",
        "2 Navigate To has no page selected Some(9905)",
        "1 Visibility uses an unknown variable \"missing\" Some(9905)",
        "2 Focus border width is not set Some(9905)",
        "2 Focus border color is not set Some(9905)",
        "1 CalendarOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9905)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `chart_widgets_export_as_before`: Charts in their main states (each type, series, data sources,
    /// legend, axes, bounds, sizes, variables), and a component holding two.
    fn chart_project() -> Project {
        use crate::model::{Component, VarType, Variable};
        let mut p = Project::blank("Charts");
        p.app_state.push(Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(Variable::new("tint", VarType::Color, "#FF5722"));
        let list = |mut v: Variable| { v.is_list = true; v };
        p.app_state.push(list(Variable::new("points", VarType::Double, "")));
        p.app_state.push(list(Variable::new("counts", VarType::Integer, "")));
        let spec = |n: &mut Node, entries: &[(&str, &str)]| { for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); } };
        let with = |id: u64, entries: &[(&str, &str)]| { let mut n = numbered(Kind::Chart, id); spec(&mut n, entries); n };
        let axes_all: &[(&str, &str)] = &[("x_title", "Month's"), ("x_title_style", "Title Small"), ("x_title_family", "Primary Family"), ("x_title_weight", "700 - Bold"),
            ("x_title_size", "16"), ("x_title_color", "Primary"), ("x_title_align", "Center"), ("x_title_shadows", "2,2,4;1,1,0"), ("x_title_overflow", "Ellipsis"),
            ("x_labels", "true"), ("x_interval", "5"), ("x_reserved", "40"), ("x_label_style", "Label Small"), ("x_label_family", "Primary Family"),
            ("x_label_weight", "300 - Light"), ("x_label_size", "10"), ("x_label_color", "#ff0000ff"), ("x_label_align", "Right"), ("x_label_shadows", "1,1,2"),
            ("x_label_overflow", "Clip"), ("y_title", " Sales "), ("y_title_style", "Body Small"), ("y_title_weight", "900 - Black"), ("y_title_size", "12"),
            ("y_title_color", "Secondary"), ("y_title_align", "Justify"), ("y_title_overflow", "Fade"), ("y_labels", "true"), ("y_interval", "20"), ("y_reserved", "44"),
            ("y_label_size", "9"), ("y_label_color", "Tertiary"), ("y_label_align", "Center"), ("y_label_overflow", "Visible")];
        let mut kids = vec![];

        // Line: new (the sample points); an old chart whose type is its hint (Bar, Pie, an unknown one) and points its
        // options; the type set over the hint; every line and chart setting changed (curved off, overshooting, dashed,
        // dots, no fill, thickness, colours, grid, border, tooltip, the four bounds); emptied numbers and colours; bad
        // bounds; typed values with junk; a Double and an Integer list variable; sizes ∞ and in %.
        kids.push(numbered(Kind::Chart, 9401));
        for (i, hint) in ["Bar", "Pie", "Area"].iter().enumerate() {
            let mut old = numbered(Kind::Chart, 9402 + i as u64);
            *old.props.hint_mut() = (*hint).into();
            *old.props.options_mut() = vec!["1".into(), "2.5".into(), "x".into(), "4".into()];
            kids.push(old);
        }
        let mut old = with(9405, &[("type", "Line")]);
        *old.props.hint_mut() = "Bar".into();
        kids.push(old);
        kids.push(with(9406, &[("color", "#123456ff"), ("thickness", "3"), ("curved", "false"), ("overshoot", "true"), ("dashed", "true"), ("dots", "true"),
            ("fill_below", "false"), ("fill", "Tertiary"), ("background", "#ffffffff"), ("grid", "true"), ("border", "true"), ("tooltip", "true"), ("min_x", "0"),
            ("min_y", "-1.5"), ("max_x", "10"), ("max_y", "100")]));
        kids.push(with(9407, &[("overshoot", "true"), ("fill", "Tertiary"), ("legend", "Sales")]));
        kids.push(with(9408, &[("color", ""), ("thickness", ""), ("fill", ""), ("background", ""), ("min_x", ""), ("max_y", "abc"), ("w", ""), ("h", "")]));
        kids.push(with(9409, &[("values", " 3, 7,x, 4 ,, 1e1")]));
        let mut line = numbered(Kind::Chart, 9410);
        bind_var(&mut line.props, "values", "points", "Double");
        kids.push(line);
        let mut line = numbered(Kind::Chart, 9411);
        bind_var(&mut line.props, "values", "counts", "Integer");
        kids.push(line);
        kids.push(with(9412, &[("w", "inf"), ("h", "50"), ("h_unit", "%")]));
        kids.push(with(9413, &[("w", "80"), ("w_unit", "%"), ("h", "inf")]));

        // Series: two (the second typed, its own settings); two, the second Unset (the first's points); three, the
        // second from a variable, the third with its own colour and fill; a series count of 0 and one unreadable; a
        // stale series beyond the count (not drawn).
        kids.push(with(9421, &[("series", "2"), ("values", "1, 2, 3"), ("values@1", "3, 2, 1"), ("color@1", "Secondary"), ("thickness@1", "4"), ("curved@1", "false"),
            ("overshoot@1", "true"), ("dashed@1", "true"), ("dots@1", "true"), ("fill_below@1", "false"), ("fill@1", "Alternate")]));
        kids.push(with(9422, &[("series", "2"), ("values", "5, 6")]));
        let mut three = with(9423, &[("series", "3"), ("color@2", "#00ff00ff"), ("thickness@2", "5"), ("fill@2", "Alternate"), ("values@2", "9, 8")]);
        bind_var(&mut three.props, "values@1", "points", "Double");
        kids.push(three);
        kids.push(with(9424, &[("series", "0")]));
        kids.push(with(9425, &[("series", "abc"), ("values@1", "1, 1")]));
        kids.push(with(9426, &[("series", "1"), ("values@1", "2, 2"), ("color@1", "Primary")]));

        // Legend: one series (a name with a quote and spaces), two series (the second's colour), Bar and Pie.
        kids.push(with(9431, &[("legend_on", "true"), ("legend", " It's ")]));
        kids.push(with(9432, &[("legend_on", "true"), ("series", "2"), ("legend", "A"), ("legend@1", "B"), ("color@1", "#00ff00ff")]));
        kids.push(with(9433, &[("legend_on", "true"), ("type", "Bar"), ("legend", "Bars")]));
        kids.push(with(9434, &[("legend_on", "true"), ("type", "Pie"), ("legend", "Slices"), ("background", "Primary")]));

        // Bar: new; typed values, colour, thickness (×6, at least 4), background, grid, border, bounds (not written); a
        // list variable; thin bars.
        kids.push(with(9441, &[("type", "Bar")]));
        kids.push(with(9442, &[("type", "Bar"), ("values", "2, 4, 6"), ("color", "Secondary"), ("thickness", "3"), ("background", "#eeeeeeff"), ("grid", "true"),
            ("border", "true"), ("min_y", "0"), ("tooltip", "true")]));
        let mut bar = with(9443, &[("type", "Bar")]);
        bind_var(&mut bar.props, "values", "counts", "Integer");
        kids.push(bar);
        kids.push(with(9444, &[("type", "Bar"), ("thickness", "0.5")]));

        // Pie: new (no box colour: Secondary Background); typed values (labels empty), more than eight slices (the
        // alpha stops at 55); a list variable; an Unset background; axes set (not drawn).
        kids.push(with(9451, &[("type", "Pie")]));
        kids.push(with(9452, &[("type", "Pie"), ("values", "1,2,3,4,5,6,7,8,9,10"), ("color", "#ff0000ff")]));
        let mut pie = with(9453, &[("type", "Pie")]);
        bind_var(&mut pie.props, "values", "points", "Double");
        kids.push(pie);
        kids.push(with(9454, &[("type", "Pie"), ("background", ""), ("x_title", "Ignored"), ("x_labels", "true")]));

        // Axes: every setting of both (line and bar); a title only (no size: the theme style's + 12); labels only; a
        // blank title with labels; a weight of 400 and an odd one, bad shadows, unknown align and overflow.
        let mut axes = numbered(Kind::Chart, 9461);
        spec(&mut axes, axes_all);
        kids.push(axes);
        let mut axes = with(9462, &[("type", "Bar")]);
        spec(&mut axes, axes_all);
        kids.push(axes);
        kids.push(with(9463, &[("x_title", "Days"), ("x_title_style", "Headline Small")]));
        kids.push(with(9464, &[("y_labels", "true")]));
        kids.push(with(9465, &[("x_title", "  "), ("x_labels", "true"), ("x_interval", ""), ("x_reserved", "")]));
        kids.push(with(9466, &[("y_title", "Y"), ("y_title_weight", "400 - Normal"), ("y_title_shadows", "1,2;a,b,c;3,3,3"), ("y_title_align", "Middle"),
            ("y_title_overflow", "Wrap"), ("y_labels", "true"), ("y_label_weight", "Bold")]));

        // Variables: on the colours (exported), on the rest (Width, Height, thickness, switches, names, sizes:
        // not exported); a Data Source variable that isn't a list.
        let mut bound = with(9471, &[("series", "2"), ("legend_on", "true"), ("x_title", "X"), ("x_labels", "true"), ("y_title", "Y"), ("overshoot", "true")]);
        for (key, name, ty) in [("color", "tint", "Color"), ("fill", "tint", "Color"), ("background", "tint", "Color"), ("x_title_color", "tint", "Color"),
            ("x_label_color", "tint", "Color"), ("y_title_color", "tint", "Color"), ("color@1", "tint", "Color"), ("fill@1", "tint", "Color"), ("legend", "name", "String"),
            ("thickness", "value", "Double"), ("overshoot", "flag", "Boolean"), ("grid", "flag", "Boolean"), ("w", "value", "Double"), ("h", "value", "Double"),
            ("x_title", "name", "String"), ("x_title_size", "value", "Double"), ("x_interval", "value", "Double"), ("x_reserved", "value", "Double"),
            ("legend@1", "name", "String"), ("thickness@1", "value", "Double")] {
            bind_var(&mut bound.props, key, name, ty);
        }
        kids.push(bound);
        let mut bound = with(9472, &[("type", "Pie")]);
        bind_var(&mut bound.props, "values", "value", "Double");
        bind_var(&mut bound.props, "background", "tint", "Color");
        kids.push(bound);
        let mut bound = with(9473, &[("type", "Bar")]);
        bind_var(&mut bound.props, "values", "value", "Double");
        bind_var(&mut bound.props, "color", "tint", "Color");
        kids.push(bound);
        p.pages[0].root.children = kids;

        let mut root = Node::new(Kind::Column);
        root.id = 9811;
        let mut line = with(9812, &[("series", "2"), ("legend_on", "true"), ("legend", "Mine"), ("x_labels", "true")]);
        bind_var(&mut line.props, "values@1", "points", "Double");
        root.children = vec![line, with(9813, &[("type", "Pie"), ("values", "1, 2")])];
        p.components.push(Component { id: 9810, name: "Charts".into(), root });
        p
    }

    /// Charts in their main states, the whole page file, a component, flutter_flow_widgets.dart (no chart class:
    /// the page draws fl_chart) and pubspec.yaml (fl_chart), as the generator wrote them before Chart moved to the registry.
    #[test]
    fn chart_widgets_export_as_before() {
        let p = chart_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "chart.dart");
        golden_eq!(component, "chart_component.dart");
        golden_eq!(widgets, "chart_widgets.dart");
        golden_eq!(pubspec, "chart_pubspec.yaml");
    }

    /// `FlowApp::issues()` for Charts, as they came before Chart moved to the registry (it has no rule of its own): the
    /// checks around it (an unknown Visibility variable, an action without a page, the semantic label warning, a focus
    /// border without width or colour), and the project above.
    #[test]
    fn chart_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let full = chart_project();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(full, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        assert_eq!(got, [] as [String; 0], "\n{got:#?}");
        let mut p = chart_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut n = numbered(Kind::Chart, 9901);
        n.name = "ChartOne".into();
        n.props.visible_if = "missing".into();
        n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
        n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = vec![n];
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 ChartOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `specialised_g_widgets_export_as_before`: MuxBroadcasts, AdBanners, ChatPages, GenUIChats and
    /// ChatPreviews in their main states (MuxBroadcast a stand-in, FFEmbed; the chats FFChat; the banners
    /// FlutterFlowAdBanner), and a component holding one of each.
    fn specialised_g_project() -> Project {
        use crate::model::{ColorRef, Component, SizeMode, VarType, Variable};
        let mut p = Project::blank("SpecialisedG");
        p.app_state.push(Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(Variable::new("count", VarType::Integer, "1"));
        p.app_state.push(Variable::new("tint", VarType::Color, "#FF5722"));
        // AdMob and Mux set up in the settings (the export reads AdMob's: Show Test Ads, unset here, is on).
        for (key, value) in [("admob.enabled", "true"), ("admob.android_app", "ca-app-pub-1~1"), ("admob.ios_app", "ca-app-pub-1~2"), ("mux.enabled", "true")] {
            p.settings.insert(key.into(), value.into());
        }
        let mut kids = vec![];

        // MuxBroadcast: new; another height; a height from a variable; an unset height (fill).
        kids.push(numbered(Kind::MuxBroadcast, 9001));
        let mut mux = numbered(Kind::MuxBroadcast, 9002);
        mux.props.height = 320.5;
        kids.push(mux);
        let mut mux = numbered(Kind::MuxBroadcast, 9003);
        bind_var(&mut mux.props, "height", "value", "Double");
        kids.push(mux);
        let mut mux = numbered(Kind::MuxBroadcast, 9004);
        mux.props.height_mode = SizeMode::Fill;
        kids.push(mux);

        // AdBanner: new; another height and a width.
        kids.push(numbered(Kind::AdBanner, 9011));
        let mut ad = numbered(Kind::AdBanner, 9012);
        ad.props.height = 90.0;
        ad.props.width_mode = SizeMode::Fixed;
        ad.props.width = 320.0;
        kids.push(ad);

        // ChatPage: new; another hint, bubble colour and height; the hint and colour from variables.
        kids.push(numbered(Kind::ChatPage, 9021));
        let mut chat = numbered(Kind::ChatPage, 9022);
        *chat.props.hint_mut() = "Say hi".into();
        *chat.props.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        chat.props.height = 600.0;
        kids.push(chat);
        let mut chat = numbered(Kind::ChatPage, 9023);
        bind_var(&mut chat.props, "hint", "name", "String");
        bind_var(&mut chat.props, "fill", "tint", "Color");
        kids.push(chat);

        // GenUIChat: new; another hint, colour and height.
        kids.push(numbered(Kind::GenUIChat, 9031));
        let mut genui = numbered(Kind::GenUIChat, 9032);
        *genui.props.hint_mut() = "Ask the agent".into();
        *genui.props.fill_mut() = ColorRef::None;
        genui.props.height = 250.0;
        kids.push(genui);

        // ChatPreview: new; a name and message with quotes and a non-ASCII initial; emptied (no initial); the name,
        // message and tile colour from variables; no tile colour; a custom colour; a name with a variable in it.
        kids.push(numbered(Kind::ChatPreview, 9041));
        let mut preview = numbered(Kind::ChatPreview, 9042);
        *preview.props.text_mut() = "Élise O'Neil".into();
        *preview.props.label_mut() = "It's $5, see you".into();
        *preview.props.fill_mut() = ColorRef::theme("Primary");
        kids.push(preview);
        let mut preview = numbered(Kind::ChatPreview, 9043);
        preview.props.text_mut().clear();
        preview.props.label_mut().clear();
        kids.push(preview);
        let mut preview = numbered(Kind::ChatPreview, 9044);
        bind_var(&mut preview.props, "text", "name", "String");
        bind_var(&mut preview.props, "label", "count", "Integer");
        bind_var(&mut preview.props, "fill", "tint", "Color");
        kids.push(preview);
        let mut preview = numbered(Kind::ChatPreview, 9045);
        *preview.props.fill_mut() = ColorRef::None;
        kids.push(preview);
        let mut preview = numbered(Kind::ChatPreview, 9046);
        *preview.props.fill_mut() = ColorRef::Custom([0xAB, 0xCD, 0xEF, 0x80]);
        *preview.props.text_mut() = "Hi {{name}}".into();
        kids.push(preview);
        p.pages[0].root.children = kids;

        let mut root = Node::new(Kind::Column);
        root.id = 9801;
        let mut preview = numbered(Kind::ChatPreview, 9806);
        bind_var(&mut preview.props, "text", "name", "String");
        root.children = vec![numbered(Kind::MuxBroadcast, 9802), numbered(Kind::AdBanner, 9803), numbered(Kind::ChatPage, 9804), numbered(Kind::GenUIChat, 9805), preview];
        p.components.push(Component { id: 9800, name: "SpecialG".into(), root });
        p
    }

    /// MuxBroadcasts, AdBanners, ChatPages, GenUIChats and ChatPreviews in their main states, the whole page file (and
    /// again with two languages: the ChatPreview's texts translated), a component, flutter_flow_widgets.dart (FFEmbed, FFChat,
    /// FlutterFlowAdBanner) and pubspec.yaml (google_mobile_ads), as the generator wrote them since the chats and the
    /// banner carry their settings (bugs of PLAN_MIGRATION.md, 17/11).
    #[test]
    fn specialised_g_widgets_export_as_before() {
        let mut p = specialised_g_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "specialised_g.dart");
        golden_eq!(component, "specialised_g_component.dart");
        golden_eq!(widgets, "specialised_g_widgets.dart");
        golden_eq!(pubspec, "specialised_g_pubspec.yaml");
        crate::settings::set_rows(&mut p, "lang.list", &[vec!["en".into()], vec!["fr".into()]]);
        let translated = crate::codegen::page_file(&p, &p.pages[0]).text;
        golden_eq!(translated, "specialised_g_translated.dart");
    }

    /// `FlowApp::issues()` for MuxBroadcasts, AdBanners, ChatPages, GenUIChats and ChatPreviews, as they came before the
    /// five moved to the registry (none of them has a rule of its own): the project above, then the checks around them
    /// (an unknown Visibility variable, an action without a page, the semantic label warning, a focus border without
    /// width or colour) on each kind.
    #[test]
    fn specialised_g_widget_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(specialised_g_project(), None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        assert_eq!(got, [] as [String; 0], "\n{got:#?}");
        let mut p = specialised_g_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::MuxBroadcast, Kind::AdBanner, Kind::ChatPage, Kind::GenUIChat, Kind::ChatPreview].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 MuxBroadcastOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 AdBannerOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        "2 Navigate To has no page selected Some(9903)",
        "1 Visibility uses an unknown variable \"missing\" Some(9903)",
        "2 Focus border width is not set Some(9903)",
        "2 Focus border color is not set Some(9903)",
        "1 ChatPageOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9903)",
        "2 Navigate To has no page selected Some(9904)",
        "1 Visibility uses an unknown variable \"missing\" Some(9904)",
        "2 Focus border width is not set Some(9904)",
        "2 Focus border color is not set Some(9904)",
        "1 GenUIChatOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9904)",
        "2 Navigate To has no page selected Some(9905)",
        "1 Visibility uses an unknown variable \"missing\" Some(9905)",
        "2 Focus border width is not set Some(9905)",
        "2 Focus border color is not set Some(9905)",
        "1 ChatPreviewOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9905)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The project of `shaders_export_as_before`: ShaderWrappers and ShaderFills in their main states (presets of each kind,
    /// tap and background-colour presets, changed parameters, Implicit / Explicit, Cache, custom shaders, an empty wrapper,
    /// a preset of the other kind, an unknown one, sizes the fill ignores), two of them driven by Shader Animation actions,
    /// and a component holding one of each.
    fn shaders_project() -> Project {
        use crate::model::{Action, ActionFlow, ColorRef, Component, SizeMode, Trigger, VarType, Variable};
        use crate::shaders::{set_preset, AnimationMode, TapAnimation};
        let mut p = Project::blank("Shaders");
        p.app_state.push(Variable::new("value", VarType::Double, "0.4"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        let child = |id: u64, text: &str| {
            let mut t = numbered(Kind::Text, id);
            *t.props.text_mut() = text.into();
            t
        };
        let tapped = |s: &mut crate::shaders::ShaderSettings| {
            s.interactive = Some(false);
            s.persist_taps = Some(true);
            s.tap = TapAnimation { curve: Some("Ease In Out".into()), duration_ms: Some(800.0), delay_ms: Some(120.5), reverse: Some(true), invert: Some(false),
                range_start: Some(0.2), range_end: Some(0.9) };
        };
        let explicit = |s: &mut crate::shaders::ShaderSettings| {
            s.animation_mode = AnimationMode::Explicit;
            s.curve = Some("Bounce Out".into());
            s.duration_ms = Some(1500.0);
            s.delay_ms = Some(250.0);
            s.looping = true;
            s.reverse = true;
            s.invert = true;
            s.range_start = Some(0.1);
            s.range_end = Some(0.825);
        };
        let mut kids = vec![];

        // ShaderWrapper: new around a Text (driven by a Shader Animation action); empty (child: Container()).
        let mut w = numbered(Kind::ShaderWrapper, 9001);
        w.children.push(child(9101, "Shaded"));
        kids.push(w);
        kids.push(numbered(Kind::ShaderWrapper, 9002));
        // Burn (no background colour) with its parameters and colour changed.
        let mut w = numbered(Kind::ShaderWrapper, 9003);
        set_preset(w.props.shader_mut(), "BURN");
        w.props.shader_mut().values[0].1 = 2.75;
        w.props.shader_mut().values[1].1 = 0.0;
        w.props.shader_mut().colors[0].1 = ColorRef::theme("Primary");
        w.children.push(child(9103, "Burnt"));
        kids.push(w);
        // Clickable Ripple (taps and a background colour): Interactive, Persist Taps and the Tap Animation set, Explicit set.
        let mut w = numbered(Kind::ShaderWrapper, 9004);
        set_preset(w.props.shader_mut(), "CLICKABLE_RIPPLE");
        tapped(w.props.shader_mut());
        explicit(w.props.shader_mut());
        w.children.push(numbered(Kind::Image, 9104));
        kids.push(w);
        // Tappable Burn set by hand (Ripple's parameters kept), Implicit, only some tap fields.
        let mut w = numbered(Kind::ShaderWrapper, 9005);
        w.props.shader_mut().preset = "TAPPABLE_BURN".into();
        w.props.shader_mut().interactive = Some(true);
        w.props.shader_mut().animation_mode = AnimationMode::Implicit;
        w.props.shader_mut().time = 0.5;
        w.props.shader_mut().tap.range_end = Some(0.5);
        kids.push(w);
        // Pixel Dissolve (no colours), Cache on; interactive / persist set on a preset without taps (not written).
        let mut w = numbered(Kind::ShaderWrapper, 9006);
        set_preset(w.props.shader_mut(), "PIXEL_DISSOLVE");
        w.props.shader_mut().cache = Some(true);
        w.props.shader_mut().interactive = Some(false);
        w.props.shader_mut().persist_taps = Some(true);
        kids.push(w);
        // An unknown preset; a fill's preset on a wrapper; Explicit unset; Cache off.
        let mut w = numbered(Kind::ShaderWrapper, 9007);
        set_preset(w.props.shader_mut(), "");
        kids.push(w);
        let mut w = numbered(Kind::ShaderWrapper, 9008);
        set_preset(w.props.shader_mut(), "GRITTY_GRADIENT");
        kids.push(w);
        let mut w = numbered(Kind::ShaderWrapper, 9009);
        set_preset(w.props.shader_mut(), "KUWAHARA");
        w.props.shader_mut().animation_mode = AnimationMode::Explicit;
        w.props.shader_mut().cache = Some(false);
        kids.push(w);
        // Custom shaders: a file and two uniforms, Explicit and Cache, around a Text (driven by an action); a file without
        // uniforms; no file (exported as its preset).
        let mut w = numbered(Kind::ShaderWrapper, 9010);
        w.props.shader_mut().custom = true;
        w.props.shader_mut().asset = "/flowcraft-missing/glow.frag".into();
        w.props.shader_mut().uniforms = vec![0.5, 2.0];
        explicit(w.props.shader_mut());
        w.props.shader_mut().cache = Some(true);
        w.children.push(child(9110, "Glowing"));
        kids.push(w);
        let mut w = numbered(Kind::ShaderWrapper, 9011);
        w.props.shader_mut().custom = true;
        w.props.shader_mut().asset = " /flowcraft-missing/Wave Lines.frag ".into();
        kids.push(w);
        let mut w = numbered(Kind::ShaderWrapper, 9012);
        w.props.shader_mut().custom = true;
        set_preset(w.props.shader_mut(), "SMOKE");
        kids.push(w);
        // A wrapper with ⚙ bindings (not exported) and padding.
        let mut w = numbered(Kind::ShaderWrapper, 9013);
        set_preset(w.props.shader_mut(), "TURBULENCE_WRAP");
        bind_var(&mut w.props, "time", "value", "Double");
        bind_var(&mut w.props, "cache", "flag", "Boolean");
        w.props.padding = [8.0, 4.0, 8.0, 4.0];
        kids.push(w);

        // ShaderFill: new (driven by a Shader Animation action); a fixed width and a filled height; Fur (taps and a
        // background colour) with the tap settings, Implicit; Metal Smoke with colours none and translucent, Cache off;
        // Perlin, Cache unset; a wrapper's preset on a fill.
        kids.push(numbered(Kind::ShaderFill, 9021));
        let mut f = numbered(Kind::ShaderFill, 9022);
        f.props.width_mode = SizeMode::Fixed;
        f.props.width = 320.5;
        f.props.height_mode = SizeMode::Fill;
        kids.push(f);
        let mut f = numbered(Kind::ShaderFill, 9023);
        set_preset(f.props.shader_mut(), "FUR_PLANAR");
        tapped(f.props.shader_mut());
        f.props.shader_mut().animation_mode = AnimationMode::Implicit;
        f.props.shader_mut().time = 7.125;
        kids.push(f);
        let mut f = numbered(Kind::ShaderFill, 9024);
        set_preset(f.props.shader_mut(), "METAL_SMOKE");
        f.props.shader_mut().values[0].1 = 0.25;
        f.props.shader_mut().colors[0].1 = ColorRef::None;
        f.props.shader_mut().colors[1].1 = ColorRef::Custom([0x12, 0x34, 0x56, 0x80]);
        f.props.shader_mut().cache = Some(false);
        kids.push(f);
        let mut f = numbered(Kind::ShaderFill, 9025);
        set_preset(f.props.shader_mut(), "PERLIN_GRADIENT");
        f.props.shader_mut().cache = None;
        explicit(f.props.shader_mut());
        kids.push(f);
        let mut f = numbered(Kind::ShaderFill, 9026);
        set_preset(f.props.shader_mut(), "RIPPLE");
        kids.push(f);
        // Custom fills: a file and a uniform, a fixed height; a file without uniforms; a size bound to a variable and in %
        // (the fill reads neither).
        let mut f = numbered(Kind::ShaderFill, 9027);
        f.props.shader_mut().custom = true;
        f.props.shader_mut().asset = "/flowcraft-missing/glow.frag".into();
        f.props.shader_mut().uniforms = vec![1.5];
        f.props.height_mode = SizeMode::Fixed;
        f.props.height = 90.0;
        kids.push(f);
        let mut f = numbered(Kind::ShaderFill, 9028);
        f.props.shader_mut().custom = true;
        f.props.shader_mut().asset = "/flowcraft-missing/noise.frag".into();
        f.props.shader_mut().animation_mode = AnimationMode::Implicit;
        f.props.shader_mut().time = 3.0;
        kids.push(f);
        let mut f = numbered(Kind::ShaderFill, 9029);
        set_preset(f.props.shader_mut(), "LIQUID_PATINA");
        f.props.width_mode = SizeMode::Fixed;
        f.props.width = 50.0;
        f.props.spec.insert("width_unit".into(), "%".into());
        bind_var(&mut f.props, "height", "value", "Double");
        kids.push(f);

        // The buttons driving three shaders (Start, Stop, Reset).
        for (i, (target, action)) in [(9001, "Start Shader Animation"), (9021, "Stop Shader Animation"), (9010, "Reset Shader Animation")].into_iter().enumerate() {
            let mut b = numbered(Kind::Button, 9041 + i as u64);
            let mut call = crate::actions::new_call(crate::actions::def("shader_animation").unwrap());
            call.params.insert("widget".into(), target.to_string());
            call.params.insert("action".into(), action.into());
            b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
            kids.push(b);
        }
        p.pages[0].root.children = kids;

        let mut root = Node::new(Kind::Column);
        root.id = 9801;
        let mut w = numbered(Kind::ShaderWrapper, 9802);
        set_preset(w.props.shader_mut(), "IRIDESCENT_LIQUID");
        w.children.push(child(9902, "In a component"));
        let mut f = numbered(Kind::ShaderFill, 9803);
        set_preset(f.props.shader_mut(), "VORONOI_GRADIENT");
        root.children = vec![w, f];
        p.components.push(Component { id: 9800, name: "Shaded".into(), root });
        p
    }

    /// ShaderWrappers and ShaderFills in their main states, the whole page file, a component, flutter_flow_widgets.dart
    /// and pubspec.yaml (material_palette, the custom shaders under `shaders:`), as the generator wrote them before the two
    /// moved to the registry.
    #[test]
    fn shaders_export_as_before() {
        let p = shaders_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let component = crate::codegen::component_file(&p, &p.components[0]).text;
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "shaders.dart");
        golden_eq!(component, "shaders_component.dart");
        golden_eq!(widgets, "shaders_widgets.dart");
        golden_eq!(pubspec, "shaders_pubspec.yaml");
    }

    /// `FlowApp::issues()` for ShaderWrappers and ShaderFills, as they came before the two moved to the registry (neither
    /// has a rule of its own): the project above, then the checks around them (an unknown Visibility variable, an action
    /// without a page, the semantic label warning, a focus border without width or colour) on each kind.
    #[test]
    fn shader_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(shaders_project(), None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        // The custom shaders' files are missing (a check of the project's media, not of the shaders).
        let expected = [
        "2 Wave Lines.frag: Shader unavailable (no file at /flowcraft-missing/Wave Lines.frag) None",
        "2 glow.frag: Shader unavailable (no file at /flowcraft-missing/glow.frag) None",
        "2 noise.frag: Shader unavailable (no file at /flowcraft-missing/noise.frag) None",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
        let mut p = shaders_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::ShaderWrapper, Kind::ShaderFill].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.clear();
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        let expected = [
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 ShaderWrapperOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 ShaderFillOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The custom code widgets of `components_project`: RatingCard with parameters of each kind (a text, numbers, a
    /// switch, a nullable text, a list, two callbacks), Blank without any, Hidden left out of compilation.
    fn component_custom_widgets() -> Vec<crate::sources::SourceFile> {
        use crate::custom::Parameter;
        let file = |name: &str, parameters: Vec<Parameter>, exclude: bool| {
            let mut f = crate::sources::SourceFile { name: name.into(), category: "Widgets".into(), parameters, exclude, ..Default::default() };
            f.source.clear();
            crate::custom::update_signature(&mut f);
            f
        };
        let param = |name: &str, ty: &str, is_list: bool, nullable: bool| Parameter { name: name.into(), ty: ty.into(), is_list, nullable };
        vec![
            file("RatingCard", vec![param("caption", "String", false, false), param("stars", "int", false, false), param("ratio", "double", false, false),
                param("enabled", "bool", false, false), param("note", "String", false, true), param("labels", "String", true, false),
                param("onRate", "Action", false, false), param("onClear", "Action", false, true)], false),
            file("Blank", vec![], false),
            file("Hidden", vec![param("caption", "String", false, false)], true),
        ]
    }

    /// The project of `components_export_as_before`: Custom Widgets (every kind of value, callbacks connected or not, an
    /// On Tap callback and an On Tap flow, Enforce Width and Height on and off, sizes in % and from a variable, a
    /// definition left out of compilation, a missing one), component instances (no value, a value of each kind, from
    /// variables, from an import's `custom_args`, a Child Widget filled and empty, a deleted component, a component
    /// without parameters, a slot whose parameter is gone), the page slots of a PageView, a TabBar, a Carousel and a
    /// ConditionalBuilder, PlaceholderWidgets on their own, and components holding ChildSlots (one orphaned), an
    /// instance and a custom widget.
    fn components_project() -> Project {
        use crate::bindings::Input;
        use crate::model::{Action, ActionFlow, Component, SizeMode, Trigger, VarType, Variable};
        let mut p = Project::blank("Components");
        p.app_state.push(Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(Variable::new("count", VarType::Integer, "2"));
        p.app_state.push(Variable::new("value", VarType::Double, "0.4"));
        p.custom_code.extend(component_custom_widgets());
        let text = |id: u64, s: &str| {
            let mut t = numbered(Kind::Text, id);
            *t.props.text_mut() = s.into();
            t
        };
        let snack = |trigger: Trigger, message: &str| ActionFlow { trigger, actions: vec![Action::ShowSnackBar { message: message.into(), millis: 4000 }] };
        let custom = |id: u64, name: &str, args: &[(&str, &str)]| {
            let mut w = numbered(Kind::CustomWidget, id);
            *w.props.custom_name_mut() = name.into();
            w.props.width_mode = SizeMode::Fixed;
            w.props.width = 220.0;
            w.props.height_mode = SizeMode::Fixed;
            w.props.height = 100.0;
            for (k, v) in args {
                w.props.custom_args_mut().insert((*k).into(), (*v).into());
            }
            w
        };
        let mut kids = vec![];

        // Custom Widgets: every value, onRate connected to On Tap (its flow is the callback, no gesture), onClear not.
        let mut w = custom(9201, "RatingCard", &[("caption", "Rate us"), ("stars", "4"), ("ratio", "0.75"), ("enabled", "true"), ("note", ""), ("labels", "[\"a\",\"b\"]"),
            ("onRate", "On Tap"), ("onClear", "")]);
        w.flows.push(snack(Trigger::OnTap, "Rated"));
        kids.push(w);
        // onClear on Long Press with its flow; an On Tap flow while no callback takes it (a gesture around); a variable,
        // values left empty (a nullable one is null).
        let mut w = custom(9202, "RatingCard", &[("caption", "{{name}}"), ("stars", "{{count}}"), ("onClear", "On Long Press")]);
        w.flows.push(snack(Trigger::OnLongPress, "Cleared"));
        w.flows.push(snack(Trigger::OnTap, "Tapped"));
        kids.push(w);
        // No parameters: enforced (a Container around), not enforced, a width in % and a height from a variable, an
        // automatic height; padding around.
        kids.push(custom(9203, "Blank", &[]));
        let mut w = custom(9204, "Blank", &[]);
        *w.props.enforce_custom_widget_dimensions_mut() = false;
        kids.push(w);
        let mut w = custom(9205, "Blank", &[]);
        w.props.width = 50.0;
        w.props.spec.insert("width_unit".into(), "%".into());
        bind_var(&mut w.props, "height", "value", "Double");
        w.props.padding = [8.0, 4.0, 8.0, 4.0];
        kids.push(w);
        let mut w = custom(9206, "Blank", &[]);
        w.props.height_mode = SizeMode::Auto;
        *w.props.enforce_custom_widget_dimensions_mut() = false;
        kids.push(w);
        // Left out of compilation; no definition.
        kids.push(custom(9207, "Hidden", &[("caption", "Hi")]));
        kids.push(custom(9208, "Gone", &[]));
        // No name, enforced without a size.
        let mut w = numbered(Kind::CustomWidget, 9209);
        w.name = "Unnamed".into();
        kids.push(w);

        // Component instances: no value (the defaults, the Child Widget empty).
        let mut i = numbered(Kind::ComponentRef, 9301);
        *i.props.component_mut() = 9700;
        kids.push(i);
        // A value of each kind (literals, a variable, a list, a callback), one from an import's custom_args, the slot
        // filled with a Text, a slot whose parameter is gone.
        let mut i = numbered(Kind::ComponentRef, 9302);
        *i.props.component_mut() = 9700;
        let args = &mut i.inspector.component_arguments;
        args.insert("title".into(), Input::literal(VarType::String, "Lamp"));
        args.insert("price".into(), Input::literal(VarType::Double, "24.9"));
        let mut count = Input::literal(VarType::Integer, "");
        count.variable = Some(Box::new(serde_json::from_value(json!({ "source": "AppState", "name": "count", "ty": "Integer" })).unwrap()));
        args.insert("count".into(), count);
        args.insert("tags".into(), Input::literal(VarType::String, "[\"sale\",\"lamp\"]"));
        args.insert("tint".into(), Input::literal(VarType::Color, "#123456"));
        args.insert("onBuy".into(), Input::literal(VarType::Action, ""));
        i.props.custom_args_mut().insert("featured".into(), "true".into());
        i.props.custom_args_mut().insert("title".into(), "Not this one".into());
        let mut slot = numbered(Kind::PlaceholderWidget, 9311);
        slot.name = "content".into();
        slot.children.push(text(9312, "Inside"));
        let mut gone = numbered(Kind::PlaceholderWidget, 9313);
        gone.name = "gone".into();
        gone.children.push(text(9314, "Orphan"));
        i.children = vec![slot, gone];
        i.props.padding = [4.0; 4];
        kids.push(i);
        // A deleted component; a component without parameters; an empty slot.
        let mut i = numbered(Kind::ComponentRef, 9303);
        *i.props.component_mut() = 9999;
        kids.push(i);
        let mut i = numbered(Kind::ComponentRef, 9304);
        *i.props.component_mut() = 9710;
        kids.push(i);
        let mut i = numbered(Kind::ComponentRef, 9305);
        *i.props.component_mut() = 9700;
        let mut slot = numbered(Kind::PlaceholderWidget, 9315);
        slot.name = "content".into();
        i.children = vec![slot];
        kids.push(i);

        // Page slots: a PageView's, a TabBar's, a Carousel's, a ConditionalBuilder's (empty), and PlaceholderWidgets on
        // their own, empty and holding a Text.
        kids.push(numbered(Kind::PageView, 9401));
        kids.push(numbered(Kind::TabBar, 9402));
        kids.push(numbered(Kind::Carousel, 9403));
        kids.push(numbered(Kind::ConditionalBuilder, 9404));
        kids.push(numbered(Kind::PlaceholderWidget, 9405));
        let mut slot = numbered(Kind::PlaceholderWidget, 9406);
        slot.children.push(text(9407, "In a slot"));
        slot.props.padding = [2.0; 4];
        kids.push(slot);
        p.pages[0].root.children = kids;

        // ProductCard: a parameter of each kind, its Child Widget shown by a ChildSlot, a ChildSlot whose parameter is
        // gone, an EmptyBadge instance.
        let mut card = Node::new(Kind::Column);
        card.id = 9701;
        let mut tags = Variable::new("tags", VarType::String, "[\"new\"]");
        tags.is_list = true;
        let mut on_buy = Variable::new("onBuy", VarType::Action, "");
        on_buy.required = false;
        card.inspector.component_parameters = vec![
            Variable::new("title", VarType::String, "Product"), Variable::new("price", VarType::Double, "9.5"), Variable::new("count", VarType::Integer, "1"),
            Variable::new("featured", VarType::Boolean, "false"), tags, Variable::new("tint", VarType::Color, "#FF5722"), Variable::new("content", VarType::ChildWidget, ""), on_buy,
        ];
        let mut slot = numbered(Kind::ChildSlot, 9702);
        *slot.props.label_mut() = "content".into();
        let mut orphan = numbered(Kind::ChildSlot, 9703);
        *orphan.props.label_mut() = "old footer".into();
        let mut badge = numbered(Kind::ComponentRef, 9704);
        *badge.props.component_mut() = 9710;
        card.children = vec![text(9705, "Card"), slot, orphan, badge];
        p.components.push(Component { id: 9700, name: "ProductCard".into(), root: card });
        let mut badge = numbered(Kind::Container, 9711);
        badge.props.width = 24.0;
        p.components.push(Component { id: 9710, name: "EmptyBadge".into(), root: badge });
        // Shell: a ProductCard with its slot filled and a custom widget.
        let mut shell = Node::new(Kind::Column);
        shell.id = 9721;
        let mut i = numbered(Kind::ComponentRef, 9722);
        *i.props.component_mut() = 9700;
        let mut slot = numbered(Kind::PlaceholderWidget, 9723);
        slot.name = "content".into();
        slot.children.push(numbered(Kind::Button, 9724));
        i.children = vec![slot];
        shell.children = vec![i, custom(9725, "RatingCard", &[("caption", "Shell"), ("onRate", "On Double Tap")])];
        p.components.push(Component { id: 9720, name: "Shell".into(), root: shell });
        p
    }

    /// Custom Widgets, component instances, ChildSlots and PlaceholderWidgets in their main states, the whole page file,
    /// the three components, flutter_flow_widgets.dart and pubspec.yaml, as the generator wrote them before the four
    /// moved to the registry.
    #[test]
    fn components_export_as_before() {
        let p = components_project();
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        let components: Vec<String> = p.components.iter().map(|c| crate::codegen::component_file(&p, c).text).collect();
        let widgets = crate::codegen::widgets_file(&p).text;
        let pubspec = crate::codegen::pubspec(&p).text;
        golden_eq!(got, "components.dart");
        golden_eq!(components[0], "components_product_card.dart");
        golden_eq!(components[1], "components_empty_badge.dart");
        golden_eq!(components[2], "components_shell.dart");
        golden_eq!(widgets, "components_widgets.dart");
        golden_eq!(pubspec, "components_pubspec.yaml");
    }

    /// `FlowApp::issues()` for Custom Widgets, component instances, ChildSlots and PlaceholderWidgets, as they came before
    /// the four moved to the registry: the project above (an orphaned ChildSlot, a deleted component, an instance slot
    /// whose parameter is gone, custom widgets without a definition or a size), then the checks around them (an
    /// unknown Visibility variable, an action without a page, the semantic label warning, a focus border without width
    /// or colour) on each kind.
    #[test]
    fn component_issues_come_as_before() {
        use crate::model::{Action, ActionFlow, ColorRef, Trigger};
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(components_project(), None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        // A custom widget without a definition or a size (crate::custom's checks, sorted), the orphaned ChildSlot, the
        // instance's slot whose parameter is gone, the deleted component.
        let expected = [
        "2 HomePage › Custom Widget #9208: Custom widget 'Gone' has no definition None",
        "2 HomePage › Unnamed #9209: Custom widget has no definition selected: choose one of the project's custom widgets None",
        "2 HomePage › Unnamed #9209: Dimensions not specified for custom code widget. Set a width and height, or uncheck 'Enforce Width and Height'. None",
        "2 Child Widget \"old footer\" references a parameter that no longer exists. Delete this node or re-add the parameter. None",
        "1 Custom widget 'Hidden' is excluded from compilation: the export leaves an empty space. Some(9207)",
        "2 Component \"ProductCard\" on HomePage references child widget slot \"gone\" that no longer exists. Some(9313)",
        "2 A component instance points to a deleted component Some(9303)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
        let mut p = components_project();
        p.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        let mut kids = vec![];
        for (i, kind) in [Kind::CustomWidget, Kind::ComponentRef, Kind::ChildSlot, Kind::PlaceholderWidget].into_iter().enumerate() {
            let mut n = numbered(kind, 9901 + i as u64);
            n.name = format!("{kind:?}One");
            n.props.visible_if = "missing".into();
            *n.props.component_mut() = 9710;
            *n.props.custom_name_mut() = "Blank".into();
            n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateTo { page: 999 }] });
            n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: None, color: ColorRef::None, ..Default::default() });
            kids.push(n);
        }
        p.pages[0].root.id = 9900;
        p.pages[0].root.children = kids;
        p.components.retain(|c| c.id == 9710);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        // The registry's issues; the exact engine's « Layout: » warnings are checked with the canvas (canvas.rs).
        let got: Vec<String> = app.issues().iter().filter(|(_, message, _)| !message.starts_with("Layout: ")).map(|(severity, message, at)| format!("{severity} {message} {:?}", at.map(|(_, w)| w))).collect();
        // A new custom widget has no size (crate::custom's check, first), then the same checks on each kind.
        let expected = [
        "2 HomePage › CustomWidgetOne #9901: Dimensions not specified for custom code widget. Set a width and height, or uncheck 'Enforce Width and Height'. None",
        "2 Navigate To has no page selected Some(9901)",
        "1 Visibility uses an unknown variable \"missing\" Some(9901)",
        "2 Focus border width is not set Some(9901)",
        "2 Focus border color is not set Some(9901)",
        "1 CustomWidgetOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9901)",
        "2 Navigate To has no page selected Some(9902)",
        "1 Visibility uses an unknown variable \"missing\" Some(9902)",
        "2 Focus border width is not set Some(9902)",
        "2 Focus border color is not set Some(9902)",
        "1 ComponentRefOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9902)",
        "2 Navigate To has no page selected Some(9903)",
        "1 Visibility uses an unknown variable \"missing\" Some(9903)",
        "2 Focus border width is not set Some(9903)",
        "2 Focus border color is not set Some(9903)",
        "1 ChildSlotOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9903)",
        "2 Navigate To has no page selected Some(9904)",
        "1 Visibility uses an unknown variable \"missing\" Some(9904)",
        "2 Focus border width is not set Some(9904)",
        "2 Focus border color is not set Some(9904)",
        "1 PlaceholderWidgetOne has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget. Some(9904)",
        ];
        assert_eq!(got, expected, "\n{got:#?}");
    }

    /// The named arguments written twice in one call of `code` (`color: …, color: …`), which Dart refuses.
    fn repeated_arguments(code: &str) -> Vec<String> {
        // Each open bracket starts a call; its depth-1 names are gathered until it closes.
        let mut stack: Vec<Vec<String>> = vec![vec![]];
        let mut found = vec![];
        let bytes: Vec<char> = code.chars().collect();
        let (mut i, mut in_str) = (0, None::<char>);
        while i < bytes.len() {
            let c = bytes[i];
            if let Some(q) = in_str {
                if c == '\\' { i += 2; continue; }
                if c == q { in_str = None; }
                i += 1;
                continue;
            }
            match c {
                '\'' | '"' => in_str = Some(c),
                '(' | '[' | '{' => stack.push(vec![]),
                ')' | ']' | '}' => { stack.pop(); if stack.is_empty() { stack.push(vec![]); } }
                _ if c.is_alphabetic() && (i == 0 || !(bytes[i - 1].is_alphanumeric() || bytes[i - 1] == '_' || bytes[i - 1] == '.')) => {
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_alphanumeric() || bytes[i] == '_') { i += 1; }
                    let name: String = bytes[start..i].iter().collect();
                    let mut j = i;
                    while j < bytes.len() && bytes[j] == ' ' { j += 1; }
                    // `name:` but not `a ? b : c` nor `name::`.
                    let before = bytes[..start].iter().rev().find(|c| !c.is_whitespace()).copied();
                    if j < bytes.len() && bytes[j] == ':' && bytes.get(j + 1) != Some(&':') && matches!(before, Some('(' | ',' | '{') | None) {
                        let names = stack.last_mut().unwrap();
                        if names.contains(&name) { found.push(name.clone()); }
                        names.push(name);
                    }
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        found
    }

    fn bind_var(p: &mut WidgetProps, key: &str, name: &str, ty: &str) {
        p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    fn bug_project() -> Project {
        use crate::model::VarType;
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(crate::model::Variable::new("name", VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", VarType::Color, "#FF5722"));
        p
    }

    /// A list tile's Title / Subtitle with a variable on its font size, colour, line height and letter spacing: each
    /// variable replaces the style's own value (ListTile, CheckboxListTile and SwitchListTile share the code).
    #[test]
    fn a_list_tile_text_variable_replaces_the_style_value() {
        use crate::model::ColorRef;
        let mut p = bug_project();
        let mut kids = vec![];
        for (i, kind) in [Kind::ListTile, Kind::CheckboxListTile, Kind::SwitchListTile].into_iter().enumerate() {
            let mut n = Node::new(kind);
            n.id = 9500 + i as u64;
            let tile = n.props.list_tile_mut();
            for look in [&mut tile.title, &mut tile.subtitle] {
                look.size = 14.0;
                look.color = ColorRef::theme("Primary");
                look.line_height = 1.5;
                look.letter_spacing = 0.5;
            }
            for prefix in ["title", "subtitle"] {
                for (key, var, ty) in [("font_size", "value", "Double"), ("text_color", "tint", "Color"), ("line_height", "value", "Double"), ("letter_spacing", "value", "Double")] {
                    bind_var(&mut n.props, &format!("{prefix}_{key}"), var, ty);
                }
            }
            kids.push(n);
        }
        p.pages[0].root.children = kids;
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert_eq!(repeated_arguments(&got), Vec::<String>::new(), "\n{got}");
        assert_eq!(got.matches("titleLarge.override(fontSize: FFAppState().value, color: FFAppState().tint, lineHeight: FFAppState().value, letterSpacing: FFAppState().value)").count(), 3, "\n{got}");
        assert!(!got.contains("fontSize: 14.0") && !got.contains("lineHeight: 1.50") && !got.contains("letterSpacing: 0.5"), "\n{got}");
    }

    /// A TextField with a Mask and a Filter: one inputFormatters, the filter then the mask.
    #[test]
    fn a_text_field_with_mask_and_filter_writes_one_input_formatters() {
        use crate::bindings::Input;
        use crate::model::VarType;
        let mut p = bug_project();
        let mut n = Node::new(Kind::TextField);
        n.id = 9510;
        n.inspector.widget_fields.insert("mask".into(), Input::literal(VarType::String, "(###) ###-####"));
        n.inspector.widget_fields.insert("filter".into(), Input::literal(VarType::String, "[0-9]"));
        p.pages[0].root.children = vec![n];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert_eq!(repeated_arguments(&got), Vec::<String>::new(), "\n{got}");
        assert!(got.contains("\ninputFormatters: [FilteringTextInputFormatter.allow(RegExp('[0-9]')), MaskTextInputFormatter(mask: '(###) ###-####')],\n"), "\n{got}");
    }

    /// A TextField's Additional Properties and Additional Flutter Properties go into its TextFormField, also when
    /// it sits in the Focus of On Focus Change whose actions write a `Text(` (a SnackBar).
    #[test]
    fn a_text_field_additional_properties_go_into_its_text_form_field() {
        use crate::bindings::Input;
        use crate::model::{Action, ActionFlow, Trigger, VarType};
        let mut p = bug_project();
        let mut focused = Node::new(Kind::TextField);
        focused.id = 9511;
        focused.flows.push(ActionFlow { trigger: Trigger::OnFocusChange, actions: vec![Action::ShowSnackBar { message: "Focus".into(), millis: 4000 }] });
        focused.flows.push(ActionFlow { trigger: Trigger::OnSubmit, actions: vec![Action::ShowSnackBar { message: "Sent".into(), millis: 4000 }] });
        focused.inspector.widget_fields.insert("maxLength".into(), Input::literal(VarType::Integer, "10"));
        focused.inspector.additional_properties = "enableSuggestions: false,".into();
        let mut plain = Node::new(Kind::TextField);
        plain.id = 9512;
        plain.inspector.additional_properties = "enableSuggestions: false,".into();
        p.pages[0].root.children = vec![focused, plain];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert_eq!(repeated_arguments(&got), Vec::<String>::new(), "\n{got}");
        assert!(got.contains("SnackBar(content: Text('Focus'), duration") && got.contains("SnackBar(content: Text('Sent'), duration"), "\n{got}");
        assert!(got.contains("child:             TextFormField(onFieldSubmitted: (value) async {"), "\n{got}");
        assert_eq!(got.matches("TextFormField(").count(), 2, "\n{got}");
        // Each field's arguments end with its own Additional Properties.
        for (id, tail) in [(9511, "\nmaxLength: 10,\n\nenableSuggestions: false,\n)"), (9512, "\nenableSuggestions: false,\n)")] {
            let start = got.find(&format!("focusNode: _ffFocus['{id}']")).unwrap();
            let end = start + got[start..].find("\n)").unwrap() + 2;
            let field = &got[..end];
            assert!(field.ends_with(tail), "{id}:\n{got}");
        }
    }

    /// The page code of `nodes` on the bug project with a photo variable.
    fn bug_page(nodes: Vec<Node>) -> String {
        let mut p = bug_project();
        p.app_state.push(crate::model::Variable::new("photo", crate::model::VarType::ImagePath, "https://example.com/v.png"));
        p.pages[0].root.children = nodes;
        crate::codegen::page_file(&p, &p.pages[0]).text
    }

    fn cached_image(id: u64) -> Node {
        let mut n = Node::new(Kind::Image);
        n.id = id;
        *n.props.image_path_mut() = "https://example.com/b.png".into();
        n.props.form_mut().cached = true;
        n
    }

    /// A Cached image's Mem Width / Height are CachedNetworkImage's memCacheWidth / memCacheHeight.
    #[test]
    fn a_cached_image_writes_mem_cache_width_and_height() {
        let mut n = cached_image(9520);
        n.props.spec.insert("mem_w".into(), "300".into());
        n.props.spec.insert("mem_h".into(), "200".into());
        let got = bug_page(vec![n]);
        assert!(got.contains("CachedNetworkImage(fadeInDuration: Duration.zero, fadeOutDuration: Duration.zero, imageUrl: 'https://example.com/b.png', memCacheWidth: 300, memCacheHeight: 200,\n"), "\n{got}");
        assert!(!got.contains(" cacheWidth:") && !got.contains(" cacheHeight:"), "\n{got}");
    }

    /// A Cached image whose path is a variable is an Image: its error image is errorBuilder.
    #[test]
    fn a_cached_image_from_a_variable_writes_error_builder() {
        let mut n = cached_image(9521);
        n.props.form_mut().error_image = true;
        bind_var(&mut n.props, "image_path", "photo", "ImagePath");
        let got = bug_page(vec![n]);
        assert!(got.contains("child: Image(image: (FFAppState().photo)"), "\n{got}");
        assert!(got.contains("\n              errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),\n"), "\n{got}");
        assert!(!got.contains("errorWidget"), "\n{got}");
    }

    /// A Cached image with Show Error Image from a variable: CachedNetworkImage's errorWidget.
    #[test]
    fn a_cached_image_with_a_bound_error_image_writes_error_widget() {
        let mut n = cached_image(9522);
        bind_var(&mut n.props, "error_image", "flag", "Boolean");
        let got = bug_page(vec![n]);
        assert!(got.contains("child: CachedNetworkImage("), "\n{got}");
        assert!(got.contains("\n              errorWidget: (FFAppState().flag) ? (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)) : null,\n"), "\n{got}");
        assert!(!got.contains("errorBuilder"), "\n{got}");
    }

    /// A ToggleIcon's off icon bound to a String variable keeps the icon set on it (a String isn't IconData), as the
    /// on icon does.
    #[test]
    fn a_toggle_icon_off_icon_from_a_string_keeps_the_chosen_icon() {
        let mut n = Node::new(Kind::ToggleIcon);
        n.id = 9530;
        *n.props.icon_mut() = "favorite".into();
        n.props.form_mut().off_icon = "favorite_border".into();
        bind_var(&mut n.props, "icon", "name", "String");
        bind_var(&mut n.props, "off_icon", "name", "String");
        let got = bug_page(vec![n]);
        assert!(got.contains("onIcon: Icon(Icons.favorite, ") && got.contains("offIcon: Icon(Icons.favorite_border, "), "\n{got}");
        assert!(!got.contains("Icon(FFAppState().name"), "\n{got}");
    }

    /// A CountController's Decrement / Increment Icon bound to a String variable keeps the icon set on it.
    #[test]
    fn a_count_controller_icon_from_a_string_keeps_the_chosen_icon() {
        let mut n = Node::new(Kind::CountController);
        n.id = 9531;
        n.props.form_mut().decrement_icon = "arrow_back".into();
        n.props.form_mut().increment_icon = "arrow_forward".into();
        bind_var(&mut n.props, "decrement_icon", "name", "String");
        bind_var(&mut n.props, "increment_icon", "name", "String");
        let got = bug_page(vec![n]);
        assert!(got.contains("decrementIcon: Icons.arrow_back, incrementIcon: Icons.arrow_forward, "), "\n{got}");
        assert!(!got.contains("FFAppState().name"), "\n{got}");
    }

    /// A ListTile's leading icon bound to a String variable keeps the icon set on it; without one it has no leading.
    #[test]
    fn a_list_tile_leading_icon_from_a_string_keeps_the_chosen_icon() {
        let mut chosen = Node::new(Kind::ListTile);
        chosen.id = 9532;
        chosen.props.spec.insert("leading_icon".into(), "home".into());
        bind_var(&mut chosen.props, "leading_icon", "name", "String");
        let mut none = Node::new(Kind::ListTile);
        none.id = 9533;
        none.props.spec.remove("leading_icon");
        bind_var(&mut none.props, "leading_icon", "name", "String");
        let got = bug_page(vec![chosen, none]);
        assert_eq!(got.matches("leading: ").count(), 1, "\n{got}");
        assert!(got.contains("leading: Icon(Icons.home),"), "\n{got}");
        assert!(!got.contains("FFAppState().name"), "\n{got}");
    }

    /// The page code of `n` with an Integer variable `count` on its Start and End Spacing.
    fn integer_start_end_spacing(mut n: Node) -> String {
        let mut p = bug_project();
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "3"));
        bind_var(&mut n.props, "start_spacing", "count", "Integer");
        bind_var(&mut n.props, "end_spacing", "count", "Integer");
        p.pages[0].root.children = vec![n];
        crate::codegen::page_file(&p, &p.pages[0]).text
    }

    /// A ListView's Start / End Spacing from an Integer variable is a double in EdgeInsets, as Items Spacing.
    #[test]
    fn a_list_view_integer_start_end_spacing_is_a_double() {
        let got = integer_start_end_spacing(list_view(9534));
        assert!(got.contains("padding: EdgeInsets.fromLTRB(0, (FFAppState().count).toDouble(), 0, (FFAppState().count).toDouble()),"), "\n{got}");
    }

    /// A GridView's (and a ListView's) Axis, Shrink Wrap, Primary and Scroll Physics set, by value or from a variable,
    /// are each written once: the GridView writes them, its Additional Properties fields don't add them again.
    #[test]
    fn grid_and_list_scroll_fields_are_written_once() {
        use crate::bindings::Input;
        use crate::model::VarType;
        let flag = || { let mut input = Input::literal(VarType::Boolean, "true"); input.variable = Some(Box::new(serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap())); input };
        let mut nodes = vec![];
        for (i, kind) in [Kind::GridView, Kind::ListView].into_iter().enumerate() {
            let id = 9536 + 3 * i as u64;
            let mut literal = grid(kind, id);
            for (key, ty, value) in [("scrollDirection", VarType::String, "horizontal"), ("shrinkWrap", VarType::Boolean, "false"), ("primary", VarType::Boolean, "true"),
                ("reverse", VarType::Boolean, "true"), ("physics", VarType::String, "BouncingScrollPhysics")] {
                literal.inspector.widget_fields.insert(key.into(), Input::literal(ty, value));
            }
            let mut bound = grid(kind, id + 1);
            bound.inspector.widget_fields.insert("scrollDirection".into(), Input::literal(VarType::String, "horizontal"));
            bind_var(&mut bound.props, "scroll_horizontal", "flag", "Boolean");
            for key in ["shrinkWrap", "primary"] { bound.inspector.widget_fields.insert(key.into(), flag()); }
            nodes.extend([literal, bound]);
        }
        let got = bug_page(nodes);
        assert_eq!(repeated_arguments(&got), Vec::<String>::new(), "\n{got}");
        // Each value is still written, once.
        let grids: Vec<&str> = got.split("GridView(").skip(1).map(|g| g.split("ListView(").next().unwrap()).collect();
        assert_eq!(grids.len(), 2, "\n{got}");
        for arg in ["scrollDirection: Axis.horizontal,", "shrinkWrap: false,", "primary: true,", "physics: const BouncingScrollPhysics(),"] {
            assert_eq!(grids[0].matches(arg).count(), 1, "{arg}\n{got}");
        }
        for arg in ["scrollDirection: (FFAppState().flag) ? Axis.horizontal : Axis.vertical,", "shrinkWrap: FFAppState().flag,", "primary: FFAppState().flag,"] {
            assert_eq!(grids[1].matches(arg).count(), 1, "{arg}\n{got}");
        }
    }

    /// A GridView's Start / End Spacing from an Integer variable is a double in EdgeInsets, as ListView's.
    #[test]
    fn a_grid_view_integer_start_end_spacing_is_a_double() {
        let mut n = Node::new(Kind::GridView);
        n.id = 9535;
        let got = integer_start_end_spacing(n);
        assert!(got.contains("padding: EdgeInsets.fromLTRB(0, (FFAppState().count).toDouble(), 0, (FFAppState().count).toDouble()),"), "\n{got}");
    }

    /// A font weight of 0 (the style's, from the agent or an import) writes no fontWeight, on every widget: a Button
    /// and a Text wrote `FontWeight.w0`.
    #[test]
    fn a_zero_font_weight_writes_no_font_weight() {
        let kinds: Vec<Kind> = crate::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
        let mut nodes = vec![];
        for (i, kind) in kinds.iter().enumerate() {
            let mut n = Node::new(*kind);
            n.id = 9600 + i as u64;
            n.props.button_mut().font_weight = 0;
            *n.props.bold_mut() = false;
            n.props.list_tile_mut().title.weight = 0;
            n.props.list_tile_mut().subtitle.weight = 0;
            nodes.push(n);
        }
        assert!(kinds.contains(&Kind::Button) && kinds.contains(&Kind::Text) && kinds.contains(&Kind::RichText));
        let got = bug_page(nodes);
        assert!(!got.contains("FontWeight.w0"), "\n{got}");
    }

    /// A Blur without Should Apply Blur writes its child as it is (no `Builder(builder: (context) => child:`).
    #[test]
    fn a_blur_without_apply_blur_writes_its_child() {
        let mut n = Node::new(Kind::Blur);
        n.id = 9540;
        n.props.form_mut().apply_blur = false;
        let mut text = Node::new(Kind::Text);
        text.id = 9541;
        *text.props.text_mut() = "Clear".into();
        n.children.push(text);
        let mut empty = Node::new(Kind::Blur);
        empty.id = 9542;
        empty.props.form_mut().apply_blur = false;
        let got = bug_page(vec![n, empty]);
        assert!(!got.contains("Builder(builder: (context) =>"), "\n{got}");
        assert!(got.contains("            [\n              Text('Clear',\n"), "\n{got}");
        assert!(got.contains("            [\n              const SizedBox(),\n            ][0],\n"), "\n{got}");
    }

    /// A Transform's Translate X / Y from a variable aren't in a `const Offset(…)`; written values keep `const`.
    #[test]
    fn a_translate_from_a_variable_is_not_const() {
        let translate = |id: u64| {
            let mut n = Node::new(Kind::Transform);
            n.id = id;
            n.props.spec.insert("type".into(), "Translate".into());
            n.props.spec.insert("dx".into(), "12".into());
            n.props.spec.insert("dy".into(), "-4".into());
            n
        };
        let mut x = translate(9550);
        bind_var(&mut x.props, "dx", "value", "Double");
        let mut y = translate(9551);
        bind_var(&mut y.props, "dy", "value", "Double");
        let got = bug_page(vec![x, y, translate(9552)]);
        assert!(got.contains("Transform.translate(offset: Offset((FFAppState().value).toDouble(), -4.0),\n"), "\n{got}");
        assert!(got.contains("Transform.translate(offset: Offset(12.0, (FFAppState().value).toDouble()),\n"), "\n{got}");
        assert!(got.contains("Transform.translate(offset: const Offset(12.0, -4.0),\n"), "\n{got}");
        assert!(!got.contains("const Offset((FFAppState()") && !got.contains("const Offset(12.0, (FFAppState()"), "\n{got}");
    }

    /// A ConditionalBuilder's conditions read each variable where it lives: the app state and the constants in
    /// FFAppState, the page state in the page, the environment values in FFDevEnvironmentValues (the panel offers the
    /// four).
    #[test]
    fn a_conditional_builder_condition_reads_its_variable_source() {
        use crate::model::{VarType, Variable};
        let mut p = bug_project();
        p.constants.push(Variable::new("isBeta", VarType::Boolean, "false"));
        p.pages[0].state.push(Variable::new("pageOpen", VarType::Boolean, "false"));
        p.env_values.push(crate::schema::EnvValue { name: "debugMode".into(), ty: VarType::Boolean, ..Default::default() });
        let mut n = Node::new(Kind::ConditionalBuilder);
        n.id = 9560;
        *n.props.label_mut() = "pageOpen".into();
        n.props.spec.insert("else_if".into(), "flag\nisBeta\nenv.debugMode".into());
        p.pages[0].root.children = vec![n];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(got.contains("][pageOpen ? 0 : FFAppState().flag ? 1 : FFAppState().isBeta ? 2 : FFDevEnvironmentValues().debugMode ? 3 : 4],\n"), "\n{got}");
    }

    /// A PlacePicker's icon bound to a String variable keeps the icon set on it (none when it is cleared).
    #[test]
    fn a_place_picker_icon_from_a_string_keeps_the_chosen_icon() {
        let mut n = Node::new(Kind::PlacePicker);
        n.id = 9570;
        n.props.spec.insert("icon".into(), "map".into());
        bind_var(&mut n.props, "icon", "name", "String");
        let mut cleared = Node::new(Kind::PlacePicker);
        cleared.id = 9571;
        cleared.props.spec.insert("icon".into(), "".into());
        bind_var(&mut cleared.props, "icon", "name", "String");
        let got = bug_page(vec![n, cleared]);
        assert!(got.contains("icon: Icon(Icons.map, color: "), "\n{got}");
        assert!(got.contains("icon: null, buttonOptions: "), "\n{got}");
        assert!(!got.contains("Icon(FFAppState().name"), "\n{got}");
    }

    /// "inf", "infinity" and "NaN" typed in a chart's Data Source aren't numbers: skipped, as an unreadable entry.
    #[test]
    fn a_chart_skips_values_that_are_not_finite() {
        let chart = |id: u64, ty: &str, values: &str| {
            let mut n = Node::new(Kind::Chart);
            n.id = id;
            n.props.spec.insert("type".into(), ty.into());
            n.props.spec.insert("values".into(), values.into());
            n
        };
        let mut line = chart(9580, "Line", "1, inf, 2");
        line.props.spec.insert("series".into(), "2".into());
        line.props.spec.insert("values@1".into(), "NaN, 5, -infinity".into());
        let got = bug_page(vec![line, chart(9581, "Bar", "NaN, 3"), chart(9582, "Pie", "Infinity, 4")]);
        for bad in ["inf", "NaN", "Infinity"] {
            for arg in ["FlSpot(1, ", "FlSpot(0, ", "FlSpot(2, ", "toY: ", "value: "] {
                assert!(!got.contains(&format!("{arg}{bad}")) && !got.contains(&format!("{arg}-{bad}")), "{arg}{bad}\n{got}");
            }
        }
        assert!(got.contains("spots: [FlSpot(0, 1.00), FlSpot(1, 2.00)]"), "\n{got}");
        assert!(got.contains("spots: [FlSpot(0, 5.00)]"), "\n{got}");
        assert!(got.contains("barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 3.00, "), "\n{got}");
        assert!(got.contains("sections: [PieChartSectionData(value: 4.00, "), "\n{got}");
    }

    /// A chart's Data Source bound to a variable that isn't a list keeps its typed points, as if unbound; a list
    /// variable still feeds it.
    #[test]
    fn a_chart_data_source_from_a_variable_that_is_not_a_list_keeps_its_points() {
        let mut p = bug_project();
        let mut points = crate::model::Variable::new("points", crate::model::VarType::Double, "");
        points.is_list = true;
        p.app_state.push(points);
        let chart = |id: u64, ty: &str| {
            let mut n = Node::new(Kind::Chart);
            n.id = id;
            n.props.spec.insert("type".into(), ty.into());
            n.props.spec.insert("values".into(), "1, 2".into());
            bind_var(&mut n.props, "values", "value", "Double");
            n
        };
        let mut line = chart(9590, "Line");
        line.props.spec.insert("series".into(), "2".into());
        line.props.spec.insert("values@1".into(), "3".into());
        bind_var(&mut line.props, "values@1", "flag", "Boolean");
        let mut listed = chart(9593, "Line");
        bind_var(&mut listed.props, "values", "points", "Double");
        p.pages[0].root.children = vec![line, chart(9591, "Bar"), chart(9592, "Pie"), listed];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(!got.contains("(FFAppState().value).length") && !got.contains("(FFAppState().flag).length"), "\n{got}");
        assert!(got.contains("spots: [FlSpot(0, 1.00), FlSpot(1, 2.00)]"), "\n{got}");
        assert!(got.contains("spots: [FlSpot(0, 3.00)]"), "\n{got}");
        assert!(got.contains("barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 1.00, "), "\n{got}");
        assert!(got.contains("sections: [PieChartSectionData(value: 1.00, "), "\n{got}");
        assert!(got.contains("spots: [...List.generate((FFAppState().points).length, (i) => FlSpot(i.toDouble(), (FFAppState().points)[i].toDouble()))]"), "\n{got}");
    }

    /// A ChildSlot whose Child Widget parameter is gone writes what it shows without a value (`const
    /// SizedBox.shrink()`), not `widget.<name> ?? …`, a field the class no longer has; the project still lists the error.
    #[test]
    fn a_child_slot_without_its_parameter_writes_its_fallback() {
        use crate::model::{Component, VarType, Variable};
        let mut p = bug_project();
        let mut root = Node::new(Kind::Column);
        root.id = 9600;
        root.inspector.component_parameters.push(Variable::new("content", VarType::ChildWidget, ""));
        let slot = |id: u64, name: &str| { let mut n = Node::new(Kind::ChildSlot); n.id = id; *n.props.label_mut() = name.into(); n };
        root.children = vec![slot(9601, "content"), slot(9602, "oldFooter")];
        p.components.push(Component { id: 9603, name: "Card".into(), root });
        let got = crate::codegen::component_file(&p, &p.components[0]).text;
        assert!(got.contains("        widget.content ?? const SizedBox.shrink(),\n        const SizedBox.shrink(),\n"), "\n{got}");
        assert!(!got.contains("oldFooter"), "\n{got}");
        assert_eq!(crate::widgets::child_slot::orphaned(&p.components[0]).len(), 1);
    }

    /// An instance of a deleted component writes a placeholder that compiles, `const SizedBox.shrink()` with a comment
    /// naming the component, not `MissingWidget()`; the project still lists the error. In a slot of another instance
    /// it stays one expression.
    #[test]
    fn an_instance_of_a_deleted_component_writes_a_placeholder() {
        use crate::model::{Component, VarType, Variable};
        let mut p = bug_project();
        let mut root = Node::new(Kind::Column);
        root.id = 9610;
        root.inspector.component_parameters.push(Variable::new("content", VarType::ChildWidget, ""));
        let mut slot = Node::new(Kind::ChildSlot);
        slot.id = 9611;
        *slot.props.label_mut() = "content".into();
        root.children = vec![slot];
        p.components.push(Component { id: 9612, name: "Shell".into(), root });
        let instance = |id: u64, component: u64| { let mut n = Node::new(Kind::ComponentRef); n.id = id; *n.props.component_mut() = component; n };
        let mut shell = instance(9613, 9612);
        let mut filled = Node::new(Kind::PlaceholderWidget);
        filled.id = 9614;
        filled.name = "content".into();
        filled.children = vec![instance(9615, 9699)];
        shell.children = vec![filled];
        p.pages[0].root.children = vec![instance(9616, 9699), shell];
        let got = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(!got.contains("MissingWidget"), "\n{got}");
        assert!(got.contains("            const SizedBox.shrink() /* Missing component 9699 */,\n"), "\n{got}");
        assert!(got.contains("ShellWidget(content: const SizedBox.shrink() /* Missing component 9699 */),\n"), "\n{got}");
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(p, None);
        assert!(app.issues().iter().any(|i| i.1 == "A component instance points to a deleted component"), "{:?}", app.issues());
    }

    /// Each kind is in the registry once.
    #[test]
    fn each_kind_has_one_spec() {
        for s in ALL.iter() {
            assert_eq!(ALL.iter().filter(|o| o.kind == s.kind).count(), 1, "{:?}", s.kind);
        }
    }

    /// A registry name that is also a stored field must be that same field: the agent's project.json carries stored
    /// fields, and the registry would read a field of another meaning as the prop (`width` on VerticalDivider).
    #[test]
    fn a_prop_name_never_shadows_another_stored_field() {
        let stored: Vec<String> = serde_json::to_value(WidgetProps::default()).unwrap().as_object().unwrap().keys().cloned().collect();
        let kinds: Vec<Kind> = crate::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).chain([Kind::VerticalDivider, Kind::Spacer, Kind::RichTextSpan, Kind::SlidableActionWidget, Kind::DataTableHeader, Kind::DataTable, Kind::Tab, Kind::HtmlView, Kind::ChatPage, Kind::ChatPreview, Kind::ComponentRef, Kind::CustomWidget, Kind::ChildSlot, Kind::PlaceholderWidget]).collect();
        for kind in kinds {
            let Some(spec) = spec(kind) else { continue };
            for prop in spec.props {
                if stored.iter().any(|s| s == prop.name) {
                    assert!(prop.fields.contains(&prop.name), "{kind:?}: \"{}\" is also the stored field \"{}\", which the prop doesn't store", prop.name, prop.name);
                }
            }
        }
    }
}
