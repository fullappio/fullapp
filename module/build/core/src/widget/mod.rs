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
pub mod mux_panel;
pub mod expandable;
#[cfg(test)]
pub mod divers_tests;
pub mod genui_chat;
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
pub mod native_paywall;
pub mod options;
pub mod pdf_viewer;
pub mod page_view;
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
pub mod field;
#[cfg(test)]
pub mod prop_roundtrip_tests;
#[cfg(test)]
pub mod declared_tests;

use crate::core::model::{ColorRef, Kind, Node, Project, WidgetProps};
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropType {
    Text,
    Number,
    Integer,
    Bool,
    Color,
    Choice(&'static [&'static str]),
    Object,
}

pub struct PropSpec {
    pub name: &'static str,
    pub label: &'static str,
    pub ty: PropType,
    pub optional: bool,
    pub help: &'static str,
    pub binding: Option<&'static str>,
    pub fields: &'static [&'static str],
    pub get: fn(&WidgetProps) -> Value,
    pub set: fn(&mut WidgetProps, Value) -> Result<(), String>,
    pub ff: Option<&'static str>,
    pub dart: Option<&'static str>,
}

impl PropSpec {
    pub const fn with_ff(self, path: &'static str) -> Self {
        PropSpec { ff: Some(path), ..self }
    }

    pub const fn with_dart(self, argument: &'static str) -> Self {
        PropSpec { dart: Some(argument), ..self }
    }
}

pub fn prop_at_dart(kind: Kind, argument: &str) -> Option<&'static PropSpec> {
    spec(kind)?.props.iter().find(|p| p.dart.is_some_and(|d| d.split('|').any(|a| a == argument)))
}

pub enum Code {
    Call(crate::core::dart::Call),
    Line(String),
    Written,
}

pub type CodeFn = fn(&mut crate::export::codegen::Gen, &Node, usize) -> Code;

pub struct WidgetSpec {
    pub kind: Kind,
    pub label: &'static str,
    pub new: fn(&mut WidgetProps),
    pub children: fn() -> Vec<Node>,
    pub dropped: fn(&mut Node),
    pub code: CodeFn,
    pub rows: &'static [crate::editor::property::widget_specs::R],
    pub title: Option<&'static str>,
    pub packages: &'static [&'static str],
    pub stored: &'static [&'static str],
    pub description: &'static str,
    pub props: &'static [PropSpec],
    pub rules: fn(&Project, &Node) -> Vec<(u8, String)>,
    pub icon: WidgetIcon,
    pub value: Option<WidgetValue>,
    pub triggers: &'static [Trigger],
    pub advanced: &'static [Field],
    pub bound_switches: &'static [&'static str],
    pub plain_half: &'static [&'static str],
    pub plain_icon_titles: bool,
    pub unwritten: fn(&Node, &str) -> Option<&'static str>,
    pub dart_new: &'static [(&'static str, &'static str)],
}

pub use crate::core::model::icon::WidgetIcon;
use crate::core::model::{Trigger, VarType};

pub use field::Field;

#[derive(Clone, Copy)]
pub struct WidgetValue {
    pub ty: VarType,
    pub initial: Option<fn(&Node) -> String>,
    pub focus: bool,
}

pub const TAPS: &[Trigger] = &[Trigger::OnTap, Trigger::OnDoubleTap, Trigger::OnLongPress];

pub fn empty_value(_: &Node) -> String {
    "''".into()
}

pub fn checked_value(n: &Node) -> String {
    n.props.checked().to_string()
}

pub fn number_value(n: &Node) -> String {
    n.props.value().to_string()
}

pub fn always_written(_: &Node, _: &str) -> Option<&'static str> {
    None
}

pub fn value(kind: Kind) -> Option<WidgetValue> {
    spec(kind).and_then(|s| s.value)
}

pub static ALL: [&WidgetSpec; 92] = [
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
    &embed::MUX, &embed::AD_BANNER, &chat::CHAT_PAGE, &genui_chat::SPEC, &native_paywall::SPEC, &chat::PREVIEW,
    &shader::WRAPPER, &shader::FILL, &component_ref::SPEC, &custom_widget::SPEC, &child_slot::SPEC, &placeholder_widget::SPEC,
];

pub fn dart_template(kind: Kind) -> Node {
    let mut n = template(kind);
    let Some(s) = spec(kind).filter(|s| !s.dart_new.is_empty()) else { return n };
    let mut given: Map<String, Value> = s.dart_new.iter().filter_map(|(k, v)| serde_json::from_str(v).ok().map(|v| (k.to_string(), v))).collect();
    let _ = set_agent_props(kind, &mut n.props, &mut given);
    if !given.is_empty() {
        let mut v = serde_json::to_value(&n.props).unwrap_or_default();
        for (k, x) in given { v[k.as_str()] = x; }
        if let Ok(p) = serde_json::from_value(v) { n.props = p; }
    }
    n
}

pub fn palette_defaults(node: &mut crate::core::model::Node) {
    if let Some(s) = spec(node.kind) { (s.dropped)(node) }
}

pub fn spec(kind: Kind) -> Option<&'static WidgetSpec> {
    static BY_KIND: std::sync::OnceLock<Vec<Option<&'static WidgetSpec>>> = std::sync::OnceLock::new();
    let table = BY_KIND.get_or_init(|| {
        let mut v = vec![None; ALL.iter().map(|s| s.kind as usize + 1).max().unwrap_or(0)];
        for s in ALL { v[s.kind as usize] = Some(s); }
        v
    });
    table.get(kind as usize).copied().flatten()
}

impl Node {
    pub fn new(kind: Kind) -> Node {
        let s = spec(kind).unwrap_or_else(|| panic!("{kind:?} has no declaration in the registry"));
        let mut props = WidgetProps::default();
        (s.new)(&mut props);
        props.compact();
        let children = (s.children)();
        Node { id: crate::core::model::new_id(), kind, name: String::new(), props, children, flows: vec![], animations: vec![], inspector: Default::default() }
    }
}

impl Kind {
    pub fn label(self) -> &'static str {
        spec(self).map_or("Widget", |s| s.label)
    }

    pub fn icon(self) -> WidgetIcon {
        spec(self).map_or(crate::core::model::icon::PLACEHOLDER, |s| s.icon)
    }
}

pub fn sample_text(t: &str, style: &str) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = t.into();
        *p.style_mut() = style.into();
        *p.color_mut() = ColorRef::theme(crate::core::model::Theme::style_default_color(style));
    })
}

pub fn upgrade_project(project: &mut Project) {
    rich_text::upgrade_spans(project);
    tab_bar::upgrade_tab_bars(project);
    data_table::upgrade_data_tables(project);
    slidable_list_tile::upgrade_slidable_tiles(project);
    child_slot::sync_child_slots(project);
}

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

pub const TEMPLATE_PHOTO: &str = "https://picsum.photos/seed/0/600";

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

pub const COMMON_FIELDS: &[&str] = &["bindings", "widget_theme", "width_mode", "width", "height_mode", "height", "padding", "flex", "flexible",
    "visible", "visible_if", "responsive_visibility", "opacity", "show_in_builder"];

pub const COMMON_SPEC: &[&str] = &["align_self", "width_unit", "height_unit",
    "generator", "image_unset", "weight_regular", "fill_child", "header_padding", "initial_label", "conditional_visibility",
    "generator_query", "shortcut", crate::editor::data::variable_sources::STATE_READ_OUTSIDE];

pub struct OwnFields {
    pub top: std::collections::BTreeSet<String>,
    pub spec: std::collections::BTreeSet<String>,
}

impl OwnFields {
    pub fn has(&self, field: &str) -> bool {
        self.top.contains(field)
    }
    pub fn has_spec(&self, key: &str) -> bool {
        key.starts_with("builder_") || key.starts_with("sem_") || self.spec.contains(key) || self.spec.contains(key.split('@').next().unwrap_or(key))
    }
}

pub const COMMON_BINDINGS: &[&str] = &["visible", "width", "height", "flex", "semantic_label", "focus_order", "exclude_focus"];

pub const OWN_BINDINGS: &[(Kind, &[&str])] = &[
    (Kind::Container, CORNERS), (Kind::Button, CORNERS), (Kind::Card, CORNERS), (Kind::Image, CORNERS), (Kind::Checkbox, CORNERS),
    (Kind::ListTile, TILE_TEXTS), (Kind::ListTile, CORNERS), (Kind::SlidableListTile, TILE_TEXTS), (Kind::SlidableListTile, CORNERS),
    (Kind::SwitchListTile, TILE_TEXTS), (Kind::SwitchListTile, CORNERS), (Kind::SwitchListTile, &["radius"]),
    (Kind::CheckboxListTile, TILE_TEXTS), (Kind::CheckboxListTile, CORNERS), (Kind::CheckboxListTile, &["radius"]),
    (Kind::Row, &["main_axis_size"]), (Kind::Column, &["main_axis_size"]), (Kind::Flex, &["main_axis_size"]),
    (Kind::Badge, &["fill"]),
    (Kind::DropDown, &["text_color", "option_<n>", "label.line_height", "label.letter_spacing"]), (Kind::RadioButton, &["option_<n>"]), (Kind::CheckboxGroup, &["option_<n>"]),
    (Kind::ChoiceChips, &["option_<n>", "chip_border", "chip_border_width", "chip_elevation", "chip_icon", "chip_icon_size",
        "chip_unsel_border", "chip_unsel_border_width", "chip_unsel_elevation", "chip_unsel_icon", "chip_unsel_icon_size", "chip_unselected"]),
    (Kind::CreditCardForm, &["dense"]),
    (Kind::GridView, &["scroll_horizontal", "primary", "shrinkWrap"]), (Kind::StaggeredView, &["spacing"]),
    (Kind::PaginatedDataTable, &["num_columns"]), (Kind::Barcode, &["text"]), (Kind::VideoPlayer, &["pause_nav"]),
    (Kind::RichText, &["text"]), (Kind::RichTextSpan, &["line_height", "letter_spacing"]),
    (Kind::ListTile, &["icon_size"]), (Kind::SlidableListTile, &["icon_size"]),
    (Kind::Button, &["disabled_color", "disabled_text_color", "hover_color", "hover_border_color", "hover_text_color", "hover_elevation"]),
    (Kind::IconButton, &["disabled_color", "disabled_icon_color", "hover_color", "hover_border_color", "hover_icon_color"]),
    (Kind::Image, &["hero_tag", "uploaded_file"]), (Kind::CircleImage, &["uploaded_file"]),
    (Kind::TextField, CORNERS),
    (Kind::TextField, &[crate::widget::text_field::OPTIONS_BINDING, "option.size", "option.color", "option.line_height", "option.letter_spacing",
        "substring.size", "substring.color", "substring.line_height", "substring.letter_spacing"]),
    (Kind::AudioPlayer, &["duration.line_height", "duration.letter_spacing"]),
    (Kind::Calendar, &["selected_radius", "title_style.size", "title_style.color", "title_style.line_height", "title_style.letter_spacing",
        "dow_style.size", "dow_style.color", "dow_style.line_height", "dow_style.letter_spacing", "date_style.size", "date_style.color", "date_style.line_height",
        "date_style.letter_spacing", "selected_style.size", "selected_style.color", "selected_style.line_height", "selected_style.letter_spacing",
        "today_style.size", "today_style.color", "today_style.line_height", "today_style.letter_spacing", "booked_style.size", "booked_style.color",
        "booked_style.line_height", "booked_style.letter_spacing", "inactive_style.size", "inactive_style.color", "inactive_style.line_height", "inactive_style.letter_spacing"]),
    (Kind::GoogleMap, &["zooming", "zoom_buttons", "gestures", "toolbar"]), (Kind::PinCode, &["autofill", "autofocus", "cursor"]),
    (Kind::CreditCardForm, &["border_type", "filled", "obscure_cvv"]), (Kind::Expandable, &["tap_collapse", "tap_header"]),
    (Kind::Badge, &["animate", "show_badge"]), (Kind::CheckboxGroup, &["initial"]), (Kind::ChoiceChips, &["radius"]),
    (Kind::CountController, &["border_width", "inc_icon_size", "radius"]),
    (Kind::Divider, &["indent", "end_indent", "line_width"]), (Kind::VerticalDivider, &["indent", "end_indent", "line_width"]),
    (Kind::PaginatedDataTable, &["add_bottom_divider", "add_horizontal_dividers", "add_vertical_dividers", "alternate_row_color", "column_spacing",
        "data_row_height", "heading_row_color", "heading_row_height", "hide_default_dividers", "hide_paginator", "horizontal_divider_color",
        "horizontal_divider_thickness", "min_width", "num_rows", "radius", "row_color", "show_first_last", "sort_icon_color", "table_height", "table_width"]),
    (Kind::RadioButton, &["allow_unselected", "initial_option", "selected.size", "selected.color", "selected.line_height", "selected.letter_spacing"]),
    (Kind::StaticMap, CORNERS), (Kind::MediaDisplay, CORNERS), (Kind::Timer, &["initial_time", "update_interval"]),
    (Kind::TextField, &["align_label_with_hint", "dense", "filled"]),
    (Kind::GenUIChat, &["auto_scroll", "avatars", "follow_ups", "header", "header_icon_on", "welcome", "welcome_icon_on"]),
];
pub const RADIUS_KEYS: [&str; 4] = ["radius_tl", "radius_tr", "radius_bl", "radius_br"];
pub const CORNERS: &[&str] = &RADIUS_KEYS;
pub const TILE_TEXTS: &[&str] = &["title_font_size", "title_text_color", "title_line_height", "title_letter_spacing",
    "subtitle_font_size", "subtitle_text_color", "subtitle_line_height", "subtitle_letter_spacing"];

pub fn binding_keys(kind: Kind) -> &'static std::collections::BTreeSet<String> {
    use std::collections::{BTreeSet, HashMap};
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<Kind, &'static BTreeSet<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(found) = cache.lock().unwrap().get(&kind) {
        return found;
    }
    let mut keys: BTreeSet<String> = COMMON_BINDINGS.iter().map(|k| k.to_string()).collect();
    keys.extend(crate::editor::property::inspector::SEMANTIC_PROPERTIES.iter().map(|(name, _)| crate::editor::property::inspector::semantic_key(name)));
    if let Some(s) = spec(kind) {
        keys.extend(s.props.iter().filter_map(|p| p.binding).map(String::from));
        keys.extend(s.rows.iter().filter(|r| crate::editor::property::widget_specs::bindable(kind, r)).map(|r| r.key.to_string()));
        keys.extend(s.advanced.iter().map(|f| f.key.to_string()));
    }
    keys.extend(OWN_BINDINGS.iter().filter(|(k, _)| *k == kind).flat_map(|(_, own)| own.iter().map(|k| k.to_string())));
    let keys: &'static BTreeSet<String> = Box::leak(Box::new(keys));
    cache.lock().unwrap().insert(kind, keys);
    keys
}

pub fn has_binding(kind: Kind, key: &str) -> bool {
    let keys = binding_keys(kind);
    let key = match key.split_once('@') {
        Some((base, n)) if n.parse::<u32>().is_ok() => base,
        _ => key,
    };
    keys.contains(key) || key.strip_prefix("option_").is_some_and(|n| n.parse::<u32>().is_ok() && keys.contains("option_<n>"))
        || (matches!(kind, Kind::ShaderWrapper | Kind::ShaderFill) && crate::render::shaders::PRESETS.iter().any(|preset| {
            let (values, colors) = crate::render::shaders::default_params(preset.id);
            values.iter().any(|(k, _)| k == key) || colors.iter().any(|(k, _)| k == key)
        }))
}

pub fn binding_problem(kind: Kind, key: &str) -> Option<String> {
    if has_binding(kind, key) {
        return None;
    }
    fn plain(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }
    let keys: Vec<String> = binding_keys(kind).iter().cloned().collect();
    let own: Vec<&str> = keys.iter().map(String::as_str).filter(|k| !COMMON_BINDINGS.contains(k) && !k.starts_with("sem_")).collect();
    let listed = match own.is_empty() {
        true => format!("a {kind:?} binds only what every widget does: {}, sem_… (semantics)", COMMON_BINDINGS.join(", ")),
        false => format!("a {kind:?} binds {}, and what every widget does: {}, sem_… (semantics)", own.join(", "), COMMON_BINDINGS.join(", ")),
    };
    let prop = spec(kind).and_then(|s| s.props.iter().find(|p| plain(p.name) == plain(key) || plain(p.label) == plain(key)));
    let hint = match (prop, crate::ai::builder::closest(key, &keys)) {
        (Some(p), _) if p.binding.is_some_and(|b| plain(b) == plain(key)) => format!("did you mean '{}'?", p.binding.unwrap_or_default()),
        (Some(p), _) if p.binding.is_some() => format!("did you mean '{}'? ({} is bound under '{0}')", p.binding.unwrap_or_default(), p.name),
        (Some(p), _) => format!("{} can't come from a variable; {listed}", p.name),
        (None, Some(k)) => format!("did you mean '{k}'?"),
        (None, None) => listed,
    };
    Some(format!("bindings: a {kind:?} has no binding '{key}', it would do nothing; {hint}"))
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
        s.advanced.iter().for_each(|f| add(&format!("spec.{}", f.key)));
    }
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

#[cfg(any(test, feature = "test-support"))]
pub fn own_only(n: &Node) -> Node {
    let mut v = serde_json::to_value(n).unwrap_or_default();
    fn walk(v: &mut Value) {
        crate::core::storage::strip_foreign_props(v);
        v.get_mut("children").and_then(|c| c.as_array_mut()).into_iter().flatten().for_each(walk);
    }
    walk(&mut v);
    serde_json::from_value(v).unwrap_or_else(|_| n.clone())
}

#[cfg(any(test, feature = "test-support"))]
pub fn node_diff(a: &Node, b: &Node) -> String {
    let (a, b) = (format!("{a:#?}"), format!("{b:#?}"));
    a.lines().zip(b.lines()).enumerate().filter(|(_, (x, y))| x != y).take(6).map(|(i, (x, y))| format!("{i}: {} | {}", x.trim(), y.trim())).collect::<Vec<_>>().join("\n")
}

#[cfg(any(test, feature = "test-support"))]
pub fn own_only_project(p: &Project) -> Project {
    let mut p = p.clone();
    for root in p.pages.iter_mut().map(|pg| &mut pg.root).chain(p.components.iter_mut().map(|c| &mut c.root)) {
        *root = own_only(root);
    }
    p
}

#[derive(Clone, Copy, Default)]
pub struct OwnWrappers {
    pub tap: bool,
    pub flex: bool,
    pub padding: bool,
    pub focus_border: bool,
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

pub fn outer_padding(n: &Node) -> Option<[f32; 4]> {
    let outer = n.props.spec.get("outer_padding").filter(|_| n.kind == Kind::Button)?;
    let v: Vec<f32> = outer.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
}

pub fn insert_additional(code: &str, n: &Node) -> String {
    if n.kind == Kind::TextField { text_field::insert_advanced(code, n.id, &n.inspector.additional_properties) }
    else { crate::editor::property::inspector::insert_additional(code, n.kind, &n.inspector.additional_properties) }
}

pub fn described_kinds() -> String {
    ALL.iter().map(|s| format!("{:?}", s.kind)).collect::<Vec<_>>().join(", ")
}

pub fn no_rules(_: &Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

pub fn from<T: serde::de::DeserializeOwned>(name: &str, v: Value) -> Result<T, String> {
    serde_json::from_value(v.clone()).map_err(|_| format!("\"{name}\" can't be {v}"))
}

pub fn choice_value(choices: &[(&str, &str)], label: &str) -> Value {
    json!(choices.iter().find(|(l, _)| *l == label).map_or(label, |(_, name)| *name))
}

pub fn choice_from(name: &str, choices: &[(&str, &'static str)], v: Value) -> Result<String, String> {
    let s: String = from(name, v)?;
    choices
        .iter()
        .find(|(label, flutter)| *label == s || *flutter == s)
        .map(|(label, _)| label.to_string())
        .ok_or_else(|| format!("\"{name}\" is one of {}", choices.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")))
}

pub fn width_value(p: &WidgetProps) -> Value {
    if p.spec.get("width_unit").is_some_and(|u| u == "%") { json!(format!("{}%", p.width)) } else { json!(p.width) }
}

pub fn set_width_value(p: &mut WidgetProps, name: &str, v: Value) -> Result<(), String> {
    let (value, percent) = match &v {
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"{name}\" can't be {v}"))?, true),
        _ => (from(name, v)?, false),
    };
    p.width = value;
    if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
    Ok(())
}

pub fn color_from(name: &str, v: Value) -> Result<ColorRef, String> {
    match &v {
        Value::Null => Ok(ColorRef::None),
        Value::String(s) if s == "None" => Ok(ColorRef::None),
        Value::String(s) if s.starts_with('#') => hex(s).ok_or(format!("\"{name}\": {s} isn't a colour; write #RRGGBB or #AARRGGBB")),
        Value::String(s) => Ok(ColorRef::Theme(s.clone())),
        Value::Object(o) if o.contains_key("Hex") => color_from(name, o["Hex"].clone()),
        _ => from(name, v),
    }
}

pub fn color_value(c: &ColorRef) -> Value {
    match c {
        ColorRef::Theme(n) => json!(n),
        ColorRef::Custom([r, g, b, 255]) => json!(format!("#{r:02X}{g:02X}{b:02X}")),
        ColorRef::Custom([r, g, b, a]) => json!(format!("#{a:02X}{r:02X}{g:02X}{b:02X}")),
        ColorRef::None => Value::Null,
    }
}

pub fn hex(s: &str) -> Option<ColorRef> {
    let h = s.trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, 255])),
        8 => Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, (n >> 24) as u8])),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub enum SpecValue {
    Bool,
    Number,
    Decimal,
    Color,
    Text,
    Padding,
    Choice(&'static [(&'static str, &'static str)]),
}

pub fn spec_value(p: &WidgetProps, key: &str, ty: SpecValue) -> Value {
    let Some(s) = p.spec.get(key) else { return Value::Null };
    let number = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite() && v.to_string() == s).and_then(|_| serde_json::from_str::<Value>(s).ok());
    let typed = match ty {
        SpecValue::Bool => match s.as_str() { "true" => Some(json!(true)), "false" => Some(json!(false)), _ => None },
        SpecValue::Number => number(s),
        SpecValue::Decimal => s.parse::<f64>().ok().filter(|v| v.is_finite() && v.to_string() == *s).and_then(|_| serde_json::from_str::<Value>(s).ok()),
        SpecValue::Color => (!s.is_empty()).then(|| color_value(&crate::editor::property::widget_specs::decode_color(s))),
        SpecValue::Text => Some(json!(s)),
        SpecValue::Padding => {
            let parts: Vec<&str> = s.split(',').collect();
            (parts.len() == 4).then(|| parts.iter().map(|x| number(x)).collect::<Option<Vec<Value>>>()).flatten().map(Value::Array)
        }
        SpecValue::Choice(choices) => choices.iter().find(|(label, _)| label == s).map(|(_, name)| json!(name)),
    };
    typed.unwrap_or_else(|| json!(s))
}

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
        (SpecValue::Color, v) => crate::editor::property::widget_specs::encode_color(&color_from(name, v)?),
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

macro_rules! spec_prop {
    ($name:literal, $label:literal, $ty:expr, $value:expr, $key:literal, $binding:expr, $help:literal) => {
        $crate::widget::PropSpec { name: $name, label: $label, ty: $ty, optional: true, help: $help, binding: $binding, fields: &[concat!("spec.", $key)],
            get: |p| $crate::widget::spec_value(p, $key, $value), set: |p, v| $crate::widget::set_spec_value(p, $key, $value, $name, v), ff: None, dart: None }
    };
}
pub(crate) use spec_prop;

pub fn spec_size_value(p: &WidgetProps, key: &str) -> Value {
    if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
        return json!(format!("{}%", p.spec.get(key).map_or("", String::as_str)));
    }
    spec_value(p, key, SpecValue::Number)
}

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

macro_rules! spec_size_prop {
    ($name:literal, $label:literal, $key:literal, $help:literal) => {
        $crate::widget::PropSpec { name: $name, label: $label, ty: $crate::widget::PropType::Number, optional: true, help: $help, binding: Some($key),
            fields: &[concat!("spec.", $key), concat!("spec.", $key, "_unit")], get: |p| $crate::widget::spec_size_value(p, $key),
            set: |p, v| $crate::widget::set_spec_size_value(p, $key, $name, v), ff: None, dart: None }
    };
}
pub(crate) use spec_size_prop;

pub fn spec_lines(p: &WidgetProps, key: &str) -> Value {
    p.spec.get(key).map_or(Value::Null, |s| json!(s.split('\n').collect::<Vec<_>>()))
}

pub fn set_spec_lines(p: &mut WidgetProps, key: &str, name: &str, v: Value) -> Result<(), String> {
    match from::<Option<Vec<String>>>(name, v)? {
        Some(lines) => { p.spec.insert(key.into(), lines.join("\n")); }
        None => { p.spec.remove(key); }
    }
    Ok(())
}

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

pub fn field_covers(field: &str, path: &str) -> bool {
    match field.strip_suffix('*').filter(|prefix| prefix.ends_with('@')) {
        Some(prefix) => path.strip_prefix(prefix).is_some_and(|n| n.parse::<usize>().is_ok_and(|i| i >= 1 && i.to_string() == n)),
        None => field == path,
    }
}

pub fn agent_props(n: &Node, stored: &mut Map<String, Value>) {
    agent_props_with(n, &template(n.kind), stored)
}

pub fn agent_props_with(n: &Node, fresh: &Node, stored: &mut Map<String, Value>) {
    let Some(spec) = spec(n.kind) else { return };
    for prop in spec.props {
        for field in prop.fields {
            stored.remove(field.split('.').next().unwrap_or(field));
        }
    }
    let covered: Vec<&str> = spec.props.iter().flat_map(|p| p.fields.iter().copied()).collect();
    let full = serde_json::to_value(&n.props).unwrap_or_default();
    let fresh_full = serde_json::to_value(&fresh.props).unwrap_or_default();
    for parent in covered.iter().filter_map(|f| f.split_once('.').map(|(p, _)| p)).collect::<std::collections::BTreeSet<_>>() {
        let empty = Map::new();
        let Some(cur) = full.get(parent).and_then(|v| v.as_object()) else { continue };
        let new = fresh_full.get(parent).and_then(|v| v.as_object()).unwrap_or(&empty);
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

pub fn field_json(f: &Field, value: &str) -> Value {
    match f.ty {
        VarType::Boolean if value == "true" || value == "false" => json!(value == "true"),
        VarType::Integer => value.parse::<i64>().map(Value::from).unwrap_or_else(|_| json!(value)),
        VarType::Double => value.parse::<f64>().ok().filter(|v| v.is_finite()).map(Value::from).unwrap_or_else(|| json!(value)),
        _ => json!(value),
    }
}

pub fn field_text(f: &Field, v: Value) -> Result<String, String> {
    match v {
        Value::String(s) if f.options.is_empty() || f.values().any(|o| o == s) => Ok(s),
        Value::String(s) => Err(format!("{}: \"{s}\" isn't one of {}", f.key, f.values().collect::<Vec<_>>().join(", "))),
        Value::Bool(b) if f.ty == VarType::Boolean => Ok(b.to_string()),
        Value::Number(n) if matches!(f.ty, VarType::Integer | VarType::Double) => Ok(n.to_string()),
        Value::Null => Ok(f.default.to_string()),
        other => Err(format!("{}: {other} isn't a {:?}", f.key, f.ty)),
    }
}

pub fn set_agent_props(kind: Kind, props: &mut WidgetProps, patch: &mut Map<String, Value>) -> Result<(), String> {
    let Some(spec) = spec(kind) else { return Ok(()) };
    for prop in spec.props {
        if let Some(v) = patch.remove(prop.name) {
            (prop.set)(props, v)?;
        }
    }
    for f in spec.advanced {
        if let Some(v) = patch.remove(f.key) {
            let text = field_text(f, v)?;
            props.spec.insert(f.key.to_string(), text);
        }
    }
    Ok(())
}

pub fn agent_names(kind: Kind) -> Vec<String> {
    spec(kind).map(|s| s.props.iter().map(|p| p.name.to_string()).collect()).unwrap_or_default()
}

pub fn schema(names: &crate::export::codegen::Names, kind: Kind) -> Option<Value> {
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
            if !p.help.is_empty() { o["help"] = json!(names.apply(p.help)); }
            if let Some(b) = p.binding { o["bindable"] = json!(b); }
            (p.name.to_string(), o)
        })
        .collect();
    let fields: Map<String, Value> = spec.advanced.iter().map(|f| {
        let ty = match f.ty {
            _ if !f.options.is_empty() => "choice",
            VarType::Boolean => "boolean",
            VarType::Integer => "integer",
            VarType::Double => "number",
            _ => "string",
        };
        let mut o = json!({ "type": ty, "label": f.label, "default": field_json(f, f.default), "bindable": f.key });
        if !f.options.is_empty() { o["choices"] = json!(f.values().collect::<Vec<_>>()); }
        (f.key.to_string(), o)
    }).collect();
    let mut schema = json!({ "kind": format!("{:?}", spec.kind), "description": names.apply(spec.description), "props": props,
        "colors": "a theme colour name (\"Primary\", \"Primary Text\"…), \"#RRGGBB\" or \"#AARRGGBB\", or null",
        "common": "padding, alignment, visibility and the other props every widget has keep their stored names (see get_page)" });
    if !fields.is_empty() { schema["fields"] = Value::Object(fields); }
    Some(schema)
}
