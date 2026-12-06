pub mod content_a;
pub mod content_b;
pub mod content_c;
pub mod animation;
pub mod aspect_ratio;
pub mod audio_player;
pub mod badge;
pub mod barcode;
pub mod blur;
pub mod button;
pub mod calendar;
pub mod card;
pub mod carousel;
pub mod chart;
pub mod chat;
pub mod checkbox;
pub mod checkbox_group;
pub mod child_slot;
pub mod choice_chips;
pub mod component_ref;
pub mod conditional_builder;
pub mod container;
pub mod count_controller;
pub mod credit_card_form;
pub mod custom_widget;
pub mod data_table;
pub mod divider;
pub mod drag_target;
pub mod draggable;
pub mod drop_down;
pub mod embed;
pub mod expandable;
pub mod ff_rows;
pub mod fine;
pub mod flex;
pub mod flex_panel;
pub mod flippable_card;
pub mod form;
pub mod form_b;
pub mod genui_chat;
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
pub mod mux_panel;
pub mod native_paywall;
pub mod options;
pub mod page_view;
pub mod panel;
pub mod pdf_viewer;
pub mod pin_code;
pub mod place_picker;
pub mod placeholder_widget;
pub mod platform_paint;
pub mod progress_bar;
pub mod radio_button;
pub mod rating_bar;
pub mod rich_text;
pub mod shader;
pub mod signature;
pub mod slidable_list_tile;
pub mod slider;
pub mod spacer;
pub mod stack;
pub mod staggered_view;
pub mod static_map;
pub mod sticky_header;
pub mod strip;
pub mod swipeable_stack;
pub mod switch;
pub mod tab_bar;
pub mod text;
pub mod text_field;
pub mod text_rows;
pub mod timer;
pub mod toggle;
pub mod toggle_icon;
pub mod tooltip;
pub mod transform;
pub mod vertical_divider;
pub mod video_player;
pub mod web_view;
pub mod wrap;
pub mod youtube_player;
#[cfg(test)]
mod drawing_tests;

use crate::core::model::{Kind, Node};

pub struct WidgetUi {
    pub kind: Kind,
    pub panel: &'static [panel::Row],
    pub sections: &'static [panel::Section],
    pub build: Option<crate::render::layout::BuildFn>,
}

static EMPTY: WidgetUi = WidgetUi { kind: Kind::Text, panel: &[], sections: &[], build: None };

pub static ALL: [&WidgetUi; 92] = [&text::SPEC, &divider::SPEC, &vertical_divider::SPEC, &spacer::SPEC, &wrap::SPEC, &stack::SPEC, &container::SPEC, &flex::ROW, &flex::COLUMN, &flex::FLEX, &icon::SPEC, &icon_button::SPEC, &toggle_icon::SPEC, &badge::SPEC, &image::SPEC, &image::CIRCLE, &button::SPEC, &card::SPEC, &rich_text::SPEC, &rich_text::SPAN, &checkbox::SPEC, &checkbox::LIST_TILE, &switch::SPEC, &switch::LIST_TILE,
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
    &shader::WRAPPER, &shader::FILL, &component_ref::SPEC, &custom_widget::SPEC, &child_slot::SPEC, &placeholder_widget::SPEC,];

pub fn ui(kind: Kind) -> &'static WidgetUi {
    static BY_KIND: std::sync::OnceLock<Vec<Option<&'static WidgetUi>>> = std::sync::OnceLock::new();
    let table = BY_KIND.get_or_init(|| {
        let mut v = vec![None; ALL.iter().map(|s| s.kind as usize + 1).max().unwrap_or(0)];
        for s in ALL { v[s.kind as usize] = Some(s); }
        v
    });
    table.get(kind as usize).copied().flatten().unwrap_or(&EMPTY)
}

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
        | Kind::ShaderFill | Kind::YoutubePlayer | Kind::VideoPlayer | Kind::WebView | Kind::PdfViewer | Kind::GoogleMap | Kind::StaticMap
        | Kind::RiveAnimation => {
            platform_paint::paint(r, n, part, rect)
        }
        _ => {}
    }
}
