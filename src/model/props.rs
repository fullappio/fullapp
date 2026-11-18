//! A widget's props (`Node::props`).

use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Props {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bindings: crate::bindings::Bindings,
    /// Named shared widget style; zero means independent styling.
    #[serde(default)]
    pub widget_theme: u64,
    pub text: String,
    pub style: String,
    pub color: ColorRef,
    pub fill: ColorRef,
    pub border_color: ColorRef,
    pub border_width: f32,
    pub radius: f32,
    pub elevation: f32,
    pub gradient: bool,
    pub gradient_to: ColorRef,
    pub width_mode: SizeMode,
    pub width: f32,
    pub height_mode: SizeMode,
    pub height: f32,
    pub padding: [f32; 4],
    pub main_axis: MainAxis,
    pub cross_axis: CrossAxis,
    pub spacing: f32,
    pub align: Align9,
    pub text_align: TextAlignment,
    pub font_size: f32,
    pub bold: bool,
    pub icon: String,
    pub icon_size: f32,
    pub image_seed: u32,
    /// Empty keeps the existing sample placeholder. Otherwise a local asset or HTTP(S) URL.
    #[serde(default)]
    pub image_path: String,
    #[serde(default)]
    pub image_fit: ImageFit,
    pub hint: String,
    pub label: String,
    pub options: Vec<String>,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub checked: bool,
    pub obscure: bool,
    pub columns: u32,
    pub aspect: f32,
    pub flex: u32,
    /// Flexible instead of Expanded when the widget takes a share of its row or column.
    #[serde(default)]
    pub flexible: bool,
    /// The Button's text and style settings beyond the shared ones.
    #[serde(default)]
    pub button: Own<ButtonExtras>,
    /// The Container's settings beyond the shared ones.
    #[serde(default)]
    pub container: Own<ContainerExtras>,
    pub max_lines: u32,
    pub visible: bool,
    pub visible_if: String,
    #[serde(default)]
    pub responsive_visibility: crate::responsive::Visibility,
    #[serde(default)]
    pub opacity: crate::opacity::Opacity,
    #[serde(default = "super::enforce_custom_widget_dimensions")]
    pub show_in_builder: bool,
    pub circular: bool,
    pub component: u64,
    #[serde(default)]
    pub custom_name: String,
    /// Original custom widget inspector defaults to an explicit size wrapper.
    #[serde(default = "super::enforce_custom_widget_dimensions")]
    pub enforce_custom_widget_dimensions: bool,
    #[serde(default)]
    pub custom_args: BTreeMap<String, String>,
    /// Count controller: amount added or removed per tap (template default stepSize = 1).
    #[serde(default = "super::one")]
    pub step: f32,
    /// Count controller: stop at min/max (the template's optional minimum/maximum).
    #[serde(default)]
    pub limit: bool,
    /// Flex "Is Horizontal"; the default proto (FFFlex(), 0xee5540) is vertical.
    #[serde(default)]
    pub flex_horizontal: bool,
    /// Signature "Pen Stroke Width"; zero or less draws at 2.0 (FFSignatureClass 0xb8ca74).
    #[serde(default)]
    pub pen_stroke_width: f32,
    /// Signature "Export Background Color"; the default proto uses white (0xeead3c).
    #[serde(default = "super::white_color")]
    pub export_background: ColorRef,
    /// Text style "italic" (_createFFText 0xeea46c sets it on the RichText span "italics").
    #[serde(default)]
    pub italic: bool,
    /// Text style "underline" (_createFFText 0xeea46c sets it on the RichText span "underline").
    #[serde(default)]
    pub underline: bool,
    /// TabBar settings (FFTabBar); only TabBar nodes use them.
    #[serde(default)]
    pub tab_bar: Own<TabBarSettings>,
    /// Tab "Align Horizontally": the icon sits left of the label instead of above it (0xe23714).
    #[serde(default)]
    pub icon_inline: bool,
    /// Paginated Data Table settings (FFPaginatedDataTable); only those nodes use them.
    #[serde(default)]
    pub data_table: Own<DataTableSettings>,
    /// Shader Wrapper / Shader Fill settings (FFShaderProperties); only those nodes use them.
    #[serde(default)]
    pub shader: Own<crate::shaders::ShaderSettings>,
    /// DataTableHeader "Sortable" (FFDataTableHeaderClass 0xd07194).
    #[serde(default)]
    pub sortable: bool,
    /// Text "Selectable" (FFTextClass.internalPropertyEditors 0xe28730).
    #[serde(default)]
    pub selectable: bool,
    /// Text "Animate Changes" (FFTextStyleAnimation): duration in ms (600 when switched on,
    /// 0xe29fb8) and the curve, unset by default.
    #[serde(default)]
    pub text_animation: Option<TextAnimation>,
    /// Text "Gradient" (FFTextGradient) and "Auto Size" with "Min Font Size" (TextProperties 0x24bb58c).
    #[serde(default)]
    pub text_gradient: Option<TextGradient>,
    #[serde(default)]
    pub auto_size: bool,
    #[serde(default)]
    pub min_font_size: Option<f32>,
    /// "Text Overflow Replacement" (FFText_OverflowReplacement); None is Unset.
    #[serde(default)]
    pub text_overflow: Option<TextOverflowMode>,
    /// Text Field "Toggle Hide Password Icon": the eye icon that shows or hides a password.
    #[serde(default)]
    pub password_toggle: bool,
    /// Its "Allow Keyboard Traversal" (FFTextField.passwordIconAllowKeyboardTraversal 0x480dfc);
    /// unset counts as on (0x480ca4).
    #[serde(default = "super::enforce_custom_widget_dimensions")]
    pub password_icon_traversal: bool,
    /// Slidable List Tile subtitle text style (LABEL_MEDIUM in its default proto 0xee7280).
    #[serde(default = "super::label_medium")]
    pub subtitle_style: String,
    /// PageView settings (FFPageView); only PageView nodes use them.
    #[serde(default)]
    pub page_view: Own<PageViewSettings>,
    /// Carousel settings (FFCarousel); only Carousel nodes use them.
    #[serde(default)]
    pub carousel: CarouselSettings,
    /// Column / Row / Flex scrolling (FFColumn scrollable, primary, scrollPhysics).
    #[serde(default)]
    pub scroll: ScrollSettings,
    /// ListView reordering and Start at End (FFListView); only ListView nodes use them.
    #[serde(default)]
    pub list_view: Own<ListViewSettings>,
    #[serde(default)]
    pub text_field: Own<TextFieldExtras>,
    #[serde(default)]
    pub chips: Own<ChipsExtras>,
    #[serde(default)]
    pub form: Own<FormExtras>,
    /// Switch / Checkbox list tiles (round13/swlt, checkboxlisttile).
    #[serde(default)]
    pub list_tile: Own<ListTileExtras>,
    /// The specialised widgets' settings (widget_specs.rs), as text by key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub spec: BTreeMap<String, String>,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            bindings: BTreeMap::new(),
            widget_theme: 0,
            text: String::new(),
            style: "Body Medium".into(),
            color: ColorRef::None,
            fill: ColorRef::None,
            border_color: ColorRef::None,
            border_width: 0.0,
            radius: 0.0,
            elevation: 0.0,
            gradient: false,
            gradient_to: ColorRef::theme("Secondary"),
            width_mode: SizeMode::Auto,
            width: 100.0,
            height_mode: SizeMode::Auto,
            height: 100.0,
            padding: [0.0; 4],
            main_axis: MainAxis::Start,
            cross_axis: CrossAxis::Center,
            spacing: 0.0,
            align: Align9::CENTER,
            text_align: TextAlignment::Start,
            font_size: 0.0,
            bold: false,
            icon: "star".into(),
            icon_size: 24.0,
            image_seed: 1,
            image_path: String::new(),
            image_fit: ImageFit::Cover,
            hint: String::new(),
            label: String::new(),
            options: vec![],
            value: 0.0,
            min: 0.0,
            max: 1.0,
            checked: false,
            obscure: false,
            password_toggle: false,
            password_icon_traversal: true,
            columns: 2,
            aspect: 1.0,
            flex: 0,
            flexible: false,
            button: Own::default(),
            container: Own::default(),
            max_lines: 0,
            visible: true,
            visible_if: String::new(),
            responsive_visibility: Default::default(),
            opacity: Default::default(),
            show_in_builder: true,
            circular: false,
            component: 0,
            custom_name: String::new(),
            enforce_custom_widget_dimensions: true,
            custom_args: BTreeMap::new(),
            step: 1.0,
            limit: false,
            flex_horizontal: false,
            pen_stroke_width: 0.0,
            export_background: white_color(),
            italic: false,
            underline: false,
            tab_bar: Own::default(),
            icon_inline: false,
            data_table: Own::default(),
            shader: Own::default(),
            sortable: false,
            selectable: false,
            text_animation: None,
            text_gradient: None,
            auto_size: false,
            min_font_size: None,
            text_overflow: None,
            subtitle_style: label_medium(),
            page_view: Own::default(),
            carousel: CarouselSettings::default(),
            scroll: ScrollSettings::default(),
            list_view: Own::default(),
            text_field: Own::default(),
            chips: Own::default(),
            form: Own::default(),
            list_tile: Own::default(),
            spec: BTreeMap::new(),
        }
    }
}

// Typed accessors of the kind-specific props (transitional: backed by the fields until the store replaces them).
#[allow(dead_code)]
impl Props {
    #[inline] pub fn text(&self) -> &String { &self.text }
    #[inline] pub fn text_mut(&mut self) -> &mut String { &mut self.text }
    #[inline] pub fn style(&self) -> &String { &self.style }
    #[inline] pub fn style_mut(&mut self) -> &mut String { &mut self.style }
    #[inline] pub fn color(&self) -> &ColorRef { &self.color }
    #[inline] pub fn color_mut(&mut self) -> &mut ColorRef { &mut self.color }
    #[inline] pub fn fill(&self) -> &ColorRef { &self.fill }
    #[inline] pub fn fill_mut(&mut self) -> &mut ColorRef { &mut self.fill }
    #[inline] pub fn border_color(&self) -> &ColorRef { &self.border_color }
    #[inline] pub fn border_color_mut(&mut self) -> &mut ColorRef { &mut self.border_color }
    #[inline] pub fn border_width(&self) -> f32 { self.border_width }
    #[inline] pub fn border_width_mut(&mut self) -> &mut f32 { &mut self.border_width }
    #[inline] pub fn radius(&self) -> f32 { self.radius }
    #[inline] pub fn radius_mut(&mut self) -> &mut f32 { &mut self.radius }
    #[inline] pub fn elevation(&self) -> f32 { self.elevation }
    #[inline] pub fn elevation_mut(&mut self) -> &mut f32 { &mut self.elevation }
    #[inline] pub fn gradient(&self) -> bool { self.gradient }
    #[inline] pub fn gradient_mut(&mut self) -> &mut bool { &mut self.gradient }
    #[inline] pub fn gradient_to(&self) -> &ColorRef { &self.gradient_to }
    #[inline] pub fn gradient_to_mut(&mut self) -> &mut ColorRef { &mut self.gradient_to }
    #[inline] pub fn main_axis(&self) -> MainAxis { self.main_axis }
    #[inline] pub fn main_axis_mut(&mut self) -> &mut MainAxis { &mut self.main_axis }
    #[inline] pub fn cross_axis(&self) -> CrossAxis { self.cross_axis }
    #[inline] pub fn cross_axis_mut(&mut self) -> &mut CrossAxis { &mut self.cross_axis }
    #[inline] pub fn spacing(&self) -> f32 { self.spacing }
    #[inline] pub fn spacing_mut(&mut self) -> &mut f32 { &mut self.spacing }
    #[inline] pub fn align(&self) -> Align9 { self.align }
    #[inline] pub fn align_mut(&mut self) -> &mut Align9 { &mut self.align }
    #[inline] pub fn text_align(&self) -> TextAlignment { self.text_align }
    #[inline] pub fn text_align_mut(&mut self) -> &mut TextAlignment { &mut self.text_align }
    #[inline] pub fn font_size(&self) -> f32 { self.font_size }
    #[inline] pub fn font_size_mut(&mut self) -> &mut f32 { &mut self.font_size }
    #[inline] pub fn bold(&self) -> bool { self.bold }
    #[inline] pub fn bold_mut(&mut self) -> &mut bool { &mut self.bold }
    #[inline] pub fn icon(&self) -> &String { &self.icon }
    #[inline] pub fn icon_mut(&mut self) -> &mut String { &mut self.icon }
    #[inline] pub fn icon_size(&self) -> f32 { self.icon_size }
    #[inline] pub fn icon_size_mut(&mut self) -> &mut f32 { &mut self.icon_size }
    #[inline] pub fn image_seed(&self) -> u32 { self.image_seed }
    #[inline] pub fn image_seed_mut(&mut self) -> &mut u32 { &mut self.image_seed }
    #[inline] pub fn image_path(&self) -> &String { &self.image_path }
    #[inline] pub fn image_path_mut(&mut self) -> &mut String { &mut self.image_path }
    #[inline] pub fn image_fit(&self) -> ImageFit { self.image_fit }
    #[inline] pub fn image_fit_mut(&mut self) -> &mut ImageFit { &mut self.image_fit }
    #[inline] pub fn hint(&self) -> &String { &self.hint }
    #[inline] pub fn hint_mut(&mut self) -> &mut String { &mut self.hint }
    #[inline] pub fn label(&self) -> &String { &self.label }
    #[inline] pub fn label_mut(&mut self) -> &mut String { &mut self.label }
    #[inline] pub fn options(&self) -> &Vec<String> { &self.options }
    #[inline] pub fn options_mut(&mut self) -> &mut Vec<String> { &mut self.options }
    #[inline] pub fn value(&self) -> f32 { self.value }
    #[inline] pub fn value_mut(&mut self) -> &mut f32 { &mut self.value }
    #[inline] pub fn min(&self) -> f32 { self.min }
    #[inline] pub fn min_mut(&mut self) -> &mut f32 { &mut self.min }
    #[inline] pub fn max(&self) -> f32 { self.max }
    #[inline] pub fn max_mut(&mut self) -> &mut f32 { &mut self.max }
    #[inline] pub fn checked(&self) -> bool { self.checked }
    #[inline] pub fn checked_mut(&mut self) -> &mut bool { &mut self.checked }
    #[inline] pub fn obscure(&self) -> bool { self.obscure }
    #[inline] pub fn obscure_mut(&mut self) -> &mut bool { &mut self.obscure }
    #[inline] pub fn columns(&self) -> u32 { self.columns }
    #[inline] pub fn columns_mut(&mut self) -> &mut u32 { &mut self.columns }
    #[inline] pub fn aspect(&self) -> f32 { self.aspect }
    #[inline] pub fn aspect_mut(&mut self) -> &mut f32 { &mut self.aspect }
    #[inline] pub fn button(&self) -> &ButtonExtras { &self.button }
    #[inline] pub fn button_mut(&mut self) -> &mut ButtonExtras { &mut self.button }
    #[inline] pub fn container(&self) -> &ContainerExtras { &self.container }
    #[inline] pub fn container_mut(&mut self) -> &mut ContainerExtras { &mut self.container }
    #[inline] pub fn max_lines(&self) -> u32 { self.max_lines }
    #[inline] pub fn max_lines_mut(&mut self) -> &mut u32 { &mut self.max_lines }
    #[inline] pub fn circular(&self) -> bool { self.circular }
    #[inline] pub fn circular_mut(&mut self) -> &mut bool { &mut self.circular }
    #[inline] pub fn component(&self) -> u64 { self.component }
    #[inline] pub fn component_mut(&mut self) -> &mut u64 { &mut self.component }
    #[inline] pub fn custom_name(&self) -> &String { &self.custom_name }
    #[inline] pub fn custom_name_mut(&mut self) -> &mut String { &mut self.custom_name }
    #[inline] pub fn enforce_custom_widget_dimensions(&self) -> bool { self.enforce_custom_widget_dimensions }
    #[inline] pub fn enforce_custom_widget_dimensions_mut(&mut self) -> &mut bool { &mut self.enforce_custom_widget_dimensions }
    #[inline] pub fn custom_args(&self) -> &BTreeMap<String, String> { &self.custom_args }
    #[inline] pub fn custom_args_mut(&mut self) -> &mut BTreeMap<String, String> { &mut self.custom_args }
    #[inline] pub fn step(&self) -> f32 { self.step }
    #[inline] pub fn step_mut(&mut self) -> &mut f32 { &mut self.step }
    #[inline] pub fn limit(&self) -> bool { self.limit }
    #[inline] pub fn limit_mut(&mut self) -> &mut bool { &mut self.limit }
    #[inline] pub fn flex_horizontal(&self) -> bool { self.flex_horizontal }
    #[inline] pub fn flex_horizontal_mut(&mut self) -> &mut bool { &mut self.flex_horizontal }
    #[inline] pub fn pen_stroke_width(&self) -> f32 { self.pen_stroke_width }
    #[inline] pub fn pen_stroke_width_mut(&mut self) -> &mut f32 { &mut self.pen_stroke_width }
    #[inline] pub fn export_background(&self) -> &ColorRef { &self.export_background }
    #[inline] pub fn export_background_mut(&mut self) -> &mut ColorRef { &mut self.export_background }
    #[inline] pub fn italic(&self) -> bool { self.italic }
    #[inline] pub fn italic_mut(&mut self) -> &mut bool { &mut self.italic }
    #[inline] pub fn underline(&self) -> bool { self.underline }
    #[inline] pub fn underline_mut(&mut self) -> &mut bool { &mut self.underline }
    #[inline] pub fn tab_bar(&self) -> &TabBarSettings { &self.tab_bar }
    #[inline] pub fn tab_bar_mut(&mut self) -> &mut TabBarSettings { &mut self.tab_bar }
    #[inline] pub fn icon_inline(&self) -> bool { self.icon_inline }
    #[inline] pub fn icon_inline_mut(&mut self) -> &mut bool { &mut self.icon_inline }
    #[inline] pub fn data_table(&self) -> &DataTableSettings { &self.data_table }
    #[inline] pub fn data_table_mut(&mut self) -> &mut DataTableSettings { &mut self.data_table }
    #[inline] pub fn shader(&self) -> &crate::shaders::ShaderSettings { &self.shader }
    #[inline] pub fn shader_mut(&mut self) -> &mut crate::shaders::ShaderSettings { &mut self.shader }
    #[inline] pub fn sortable(&self) -> bool { self.sortable }
    #[inline] pub fn sortable_mut(&mut self) -> &mut bool { &mut self.sortable }
    #[inline] pub fn selectable(&self) -> bool { self.selectable }
    #[inline] pub fn selectable_mut(&mut self) -> &mut bool { &mut self.selectable }
    #[inline] pub fn text_animation(&self) -> &Option<TextAnimation> { &self.text_animation }
    #[inline] pub fn text_animation_mut(&mut self) -> &mut Option<TextAnimation> { &mut self.text_animation }
    #[inline] pub fn text_gradient(&self) -> &Option<TextGradient> { &self.text_gradient }
    #[inline] pub fn text_gradient_mut(&mut self) -> &mut Option<TextGradient> { &mut self.text_gradient }
    #[inline] pub fn auto_size(&self) -> bool { self.auto_size }
    #[inline] pub fn auto_size_mut(&mut self) -> &mut bool { &mut self.auto_size }
    #[inline] pub fn min_font_size(&self) -> Option<f32> { self.min_font_size }
    #[inline] pub fn min_font_size_mut(&mut self) -> &mut Option<f32> { &mut self.min_font_size }
    #[inline] pub fn text_overflow(&self) -> Option<TextOverflowMode> { self.text_overflow }
    #[inline] pub fn text_overflow_mut(&mut self) -> &mut Option<TextOverflowMode> { &mut self.text_overflow }
    #[inline] pub fn password_toggle(&self) -> bool { self.password_toggle }
    #[inline] pub fn password_toggle_mut(&mut self) -> &mut bool { &mut self.password_toggle }
    #[inline] pub fn password_icon_traversal(&self) -> bool { self.password_icon_traversal }
    #[inline] pub fn password_icon_traversal_mut(&mut self) -> &mut bool { &mut self.password_icon_traversal }
    #[inline] pub fn subtitle_style(&self) -> &String { &self.subtitle_style }
    #[inline] pub fn subtitle_style_mut(&mut self) -> &mut String { &mut self.subtitle_style }
    #[inline] pub fn page_view(&self) -> &PageViewSettings { &self.page_view }
    #[inline] pub fn page_view_mut(&mut self) -> &mut PageViewSettings { &mut self.page_view }
    #[inline] pub fn carousel(&self) -> &CarouselSettings { &self.carousel }
    #[inline] pub fn carousel_mut(&mut self) -> &mut CarouselSettings { &mut self.carousel }
    #[inline] pub fn scroll(&self) -> &ScrollSettings { &self.scroll }
    #[inline] pub fn scroll_mut(&mut self) -> &mut ScrollSettings { &mut self.scroll }
    #[inline] pub fn list_view(&self) -> &ListViewSettings { &self.list_view }
    #[inline] pub fn list_view_mut(&mut self) -> &mut ListViewSettings { &mut self.list_view }
    #[inline] pub fn text_field(&self) -> &TextFieldExtras { &self.text_field }
    #[inline] pub fn text_field_mut(&mut self) -> &mut TextFieldExtras { &mut self.text_field }
    #[inline] pub fn chips(&self) -> &ChipsExtras { &self.chips }
    #[inline] pub fn chips_mut(&mut self) -> &mut ChipsExtras { &mut self.chips }
    #[inline] pub fn form(&self) -> &FormExtras { &self.form }
    #[inline] pub fn form_mut(&mut self) -> &mut FormExtras { &mut self.form }
    #[inline] pub fn list_tile(&self) -> &ListTileExtras { &self.list_tile }
    #[inline] pub fn list_tile_mut(&mut self) -> &mut ListTileExtras { &mut self.list_tile }

    /// The names of the kind's values it keeps apart from the common ones (tests: only its kind's,
    /// `widgets::own_fields`): the groups allocated.
    #[cfg(test)]
    pub fn stored_names(&self) -> Vec<&'static str> {
        [("form", self.form.is_set()), ("chips", self.chips.is_set()), ("data_table", self.data_table.is_set()),
            ("tab_bar", self.tab_bar.is_set()), ("list_tile", self.list_tile.is_set()), ("shader", self.shader.is_set()),
            ("button", self.button.is_set()), ("text_field", self.text_field.is_set()), ("list_view", self.list_view.is_set()),
            ("page_view", self.page_view.is_set()), ("container", self.container.is_set())]
            .into_iter().filter(|(_, set)| *set).map(|(g, _)| g).collect()
    }
}
