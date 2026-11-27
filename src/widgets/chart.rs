//! Chart in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): an fl_chart LineChart, BarChart or PieChart in a
//! Container of the chart's Width and Height. A line chart draws one line per Chart Data block (Add Data: series i keeps its
//! settings under "key@i", `SERIES`), each from typed points or a list variable (its Data Source, "Unset" until chosen: the
//! first series' points then); a bar chart draws a rod per series at each point, a pie chart (one data set) the first
//! series, each slice labelled with its value. The axes (X: bottomTitles, Y: leftTitles) have a name and labels, each with
//! its text look; the legend is a box over the top-right corner, as large as its entries (FlutterFlowChartLegendWidget's
//! look: a swatch and the Legend Name per series drawn). Every ⚙ of the rows is exported; an emptied Width or Height is the
//! row's default, an emptied font size the style's own, an emptied Label Interval or Reserved Size fl_chart's own. The
//! package (fl_chart) is named in its registry entry (`packages`). Its rows are spec rows (`ROWS`), drawn by `series_panel`: the rows
//! before Chart Data, a framed block per series, Add Data, then the rest; deleting a series moves the later ones' settings
//! and variables up. An old chart keeps its type in the stored `hint` (widget_specs::raw reads it, the panel and the export
//! alike) and its points in the stored `options` (a new chart's sample points), read while `chartType` / `values` are
//! unset; the stored `color`, `fill` and `radius` of a new chart have no row and are never exported, nor its stored
//! `width` / `height`.

use super::panel::{Editor, PanelCtx, Row};
use super::{from, spec_prop, spec_size_prop, spec_value, set_spec_value, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{dart_str, style, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps, VarType};
use crate::widget_specs::{h, head, r, F, R};
use egui::{FontId, RichText, Sense, Ui};
use serde_json::{Map, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Chart,
    label: "Chart",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Chart"),
    packages: &["fl_chart"],
    stored: &["hint"],
    description: "A chart (fl_chart): a line chart (one line per series), a bar chart or a pie chart, from typed points or a list variable of \
        numbers, with its line look, size, legend, background, grid, border, tooltip, axis bounds and both axes' names and labels.",
    props: &PROPS,
    // 53-chart/02: 1 error while a series has no data source (« Unset »).
    rules: |_, n| if chart_unsourced(n) { vec![(2, "Widget Configuration: Chart data source is not set.".into())] } else { vec![] },
    panel: &PANEL,
    sections: &[
        super::panel::Section::Titled("Chart Properties", "width height legend", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Chart Properties")))]),
        super::panel::Section::When(|p| crate::widget_specs::on(p, Kind::Chart, "legend_on"), &[super::panel::Section::Titled("Legend Properties", "legend alignment", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Legend Properties")))])]),
        super::panel::Section::Titled("Chart Styling Properties", "background grid border tooltip axis bounds", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Chart Styling Properties")))]),
        super::panel::Section::Titled("X Axis Properties", "folded x axis title labels", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "X Axis Properties")))]),
        super::panel::Section::Titled("Y Axis Properties", "folded y axis title labels", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Y Axis Properties")))]),
    ],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e97a}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Prevent overshooting", "Show Grid"],
    plain_half: &["x_interval", "x_reserved", "y_interval", "y_reserved"],
    plain_icon_titles: false,
    unwritten: super::chart::unwritten,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest capture: 370 x 230.
    p.width_mode = SizeMode::Fixed;
    p.width = 370.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 230.0;
    // Sample points drawn while the Data Source is Unset; the type is the panel's Chart Type
    // (Line), not the old "Bar" hint.
    // 53-chart/01: the original's sample line read on its capture (ten points, the lowest on the floor, the highest at the top).
    *p.options_mut() = ["2", "3.6", "0", "4.1", "6.1", "6.6", "9.2", "10", "7.1", "3.4"].iter().map(|v| v.to_string()).collect();
    *p.color_mut() = ColorRef::theme("Primary");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.radius_mut() = 12.0;
}

// The text look rows of the chart axes (right/live/chart-xaxis-open).
const WEIGHT_LABELS: &[&str] = &["100 - Thin", "200 - Extra Light", "300 - Light", "400 - Normal", "500 - Medium", "600 - Semi Bold", "700 - Bold", "800 - Extra Bold", "900 - Black"];
const OVERFLOW_LABELS: &[&str] = &["Unspecified", "Clip", "Ellipsis", "Fade", "Visible"];
const ALIGN4: &[(char, &str)] = &[('\u{e185}', "Left"), ('\u{e182}', "Center"), ('\u{e183}', "Right"), ('\u{e184}', "Justify")];
const FAMILY_LABELS: &[&str] = &["Secondary Family", "Primary Family"];

/// A quarter row: four side by side (the Axis Bounds).
const fn q(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 4, when: "" } }

/// The Chart rows (right/strips/chart), drawn by `series_panel`.
pub(crate) static ROWS: &[R] = &[
    r("Chart Type", "type", F::Choice(&["Line", "Bar", "Pie"], "Line")),
    head("Chart Data"),
    // right/strips/chart: "Data Source ⚙" ("Unset" until chosen; here a variable or typed
    // values, comma separated) and "Legend Name".
    r("Data Source", "values", F::Text("")),
    r("Legend Name", "legend", F::Text("")),
    head("Line Properties"),
    h("Line Color", "color", F::Color("Primary")), h("Line Thickness", "thickness", F::Num(2.0)),
    r("Curved Lines", "curved", F::Switch(true)),
    r("Prevent overshooting", "overshoot", F::Switch(false)).when("curved"),
    r("Dashed Line", "dashed", F::Switch(false)),
    r("Show Dots", "dots", F::Switch(false)),
    // 53-chart/16: Dot Size ⚙, half wide and empty, under Show Dots while on.
    R { cols: 1, ..h("Dot Size", "dot_size", F::Opt) }.when("dots"),
    r("Fill Below Line", "fill_below", F::Switch(true)),
    h("Fill Color", "fill", F::Color("Accent 1")).when("fill_below"),
    head("Chart Properties"),
    h("Width", "w", F::Num(370.0)), h("Height", "h", F::Num(230.0)),
    r("Show Legend", "legend_on", F::Switch(false)),
    head("Chart Styling Properties"),
    h("Background Color", "background", F::Color("Secondary Background")),
    r("Show Grid", "grid", F::Switch(false)),
    r("Show Border", "border", F::Switch(false)),
    // 53-chart/10: the border's colour and width under Show Border while on.
    h("Border Color", "border_color", F::Color("Secondary Text")).when("border"), h("Border Width", "border_width", F::Num(1.0)).when("border"),
    // right/strips/chart: off on a new chart.
    r("Enable Tooltip", "tooltip", F::Switch(false)),
    // 53-chart/11: the tooltip's colour, half wide, while on.
    R { cols: 1, ..h("Tooltip Background Color", "tooltip_color", F::Color("")) }.when("tooltip"),
    r("Axis Bounds", "", F::Note),
    // right/compare/R-chart: one line of four, Min X | Min Y | Max X | Max Y.
    q("Min X", "min_x", F::Opt), q("Min Y", "min_y", F::Opt), q("Max X", "max_x", F::Opt), q("Max Y", "max_y", F::Opt),
    // right/live/chart-xaxis-open: each axis has a title, Show Labels, Label Interval | Reserved
    // Size and the labels' text look (theme style, size, colour shown here).
    head("X Axis Properties"),
    head("Title Text Properties"),
    r("Text", "x_title", F::Text("")),
    r("Theme Text Style", "x_title_style", F::Style("Body Medium")),
    r("Font Family", "x_title_family", F::Choice(FAMILY_LABELS, "Secondary Family")),
    r("Font Weight", "x_title_weight", F::Choice(WEIGHT_LABELS, "400 - Normal")),
    h("Font Size", "x_title_size", F::Num(14.0)), h("Text Color", "x_title_color", F::Color("")),
    r("Text Align", "x_title_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "x_title_shadows", F::Shadows),
    r("Text Overflow Replacement", "x_title_overflow", F::Choice(OVERFLOW_LABELS, "Unspecified")),
    r("Show Labels", "x_labels", F::Switch(false)),
    // 53-chart/10: Label Interval and Reserved Size each on its line, half wide, without ⚙.
    R { cols: 1, ..h("Label Interval", "x_interval", F::Num(10.0)) }, R { cols: 1, ..h("Reserved Size", "x_reserved", F::Num(32.0)) },
    head("Label Text Properties"),
    r("Theme Text Style", "x_label_style", F::Style("Body Medium")),
    r("Font Family", "x_label_family", F::Choice(FAMILY_LABELS, "Secondary Family")),
    r("Font Weight", "x_label_weight", F::Choice(WEIGHT_LABELS, "400 - Normal")),
    h("Font Size", "x_label_size", F::Num(14.0)), h("Text Color", "x_label_color", F::Color("")),
    r("Text Align", "x_label_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "x_label_shadows", F::Shadows),
    r("Text Overflow Replacement", "x_label_overflow", F::Choice(OVERFLOW_LABELS, "Unspecified")),
    head("Y Axis Properties"),
    head("Title Text Properties"),
    r("Text", "y_title", F::Text("")),
    r("Theme Text Style", "y_title_style", F::Style("Body Medium")),
    r("Font Family", "y_title_family", F::Choice(FAMILY_LABELS, "Secondary Family")),
    r("Font Weight", "y_title_weight", F::Choice(WEIGHT_LABELS, "400 - Normal")),
    h("Font Size", "y_title_size", F::Num(14.0)), h("Text Color", "y_title_color", F::Color("")),
    r("Text Align", "y_title_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "y_title_shadows", F::Shadows),
    r("Text Overflow Replacement", "y_title_overflow", F::Choice(OVERFLOW_LABELS, "Unspecified")),
    r("Show Labels", "y_labels", F::Switch(false)),
    R { cols: 1, ..h("Label Interval", "y_interval", F::Num(10.0)) }, R { cols: 1, ..h("Reserved Size", "y_reserved", F::Num(32.0)) },
    head("Label Text Properties"),
    r("Theme Text Style", "y_label_style", F::Style("Body Medium")),
    r("Font Family", "y_label_family", F::Choice(FAMILY_LABELS, "Secondary Family")),
    r("Font Weight", "y_label_weight", F::Choice(WEIGHT_LABELS, "400 - Normal")),
    h("Font Size", "y_label_size", F::Num(14.0)), h("Text Color", "y_label_color", F::Color("")),
    r("Text Align", "y_label_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "y_label_shadows", F::Shadows),
    r("Text Overflow Replacement", "y_label_overflow", F::Choice(OVERFLOW_LABELS, "Unspecified")),
    // 53-chart/08: Legend Properties while Show Legend is on.
    head("Legend Properties"),
    h("Width", "legend_w", F::Num(100.0)), h("Height", "legend_h", F::Num(50.0)),
    // Legend Alignment: X ⚙ / Y ⚙ and the grid (crate::common_props::alignment), bottom right.
    h("X", "legend_x", F::Num(1.0)), h("Y", "legend_y", F::Num(1.0)),
    R { cols: 1, ..h("Background Color", "legend_bg", F::Color("")) },
    h("Border Color", "legend_border", F::Color("#000000ff")), h("Border Width", "legend_border_w", F::Num(1.0)),
    r("Border Radius", "legend_radius", F::Num(0.0)),
    // 53-chart/08: the four corners, each with its ⚙ (drawn by `legend_radius`; « legend_radius » is the four's while
    // none of them is set, as an older project keeps it).
    r("Top Left", "legend_radius_tl", F::Opt), r("Top Right", "legend_radius_tr", F::Opt),
    r("Bottom Left", "legend_radius_bl", F::Opt), r("Bottom Right", "legend_radius_br", F::Opt),
    r("Padding", "legend_padding", F::Pad(5.0, 0.0, 5.0, 0.0)),
    head("Legend Text Properties"),
    r("Theme Text Style", "legend_text_style", F::Style("Body Medium")),
    h("Font Size", "legend_text_size", F::Opt), h("Text Color", "legend_text_color", F::Color("")),
];

/// Chart Type (label, the agent's name).
const TYPES: &[(&str, &str)] = &[("Line", "line"), ("Bar", "bar"), ("Pie", "pie")];
const FAMILIES: &[(&str, &str)] = &[("Secondary Family", "secondary"), ("Primary Family", "primary")];
const FAMILY_NAMES: &[&str] = &["secondary", "primary"];
const WEIGHTS: &[(&str, &str)] = &[("100 - Thin", "w100"), ("200 - Extra Light", "w200"), ("300 - Light", "w300"), ("400 - Normal", "w400"), ("500 - Medium", "w500"),
    ("600 - Semi Bold", "w600"), ("700 - Bold", "w700"), ("800 - Extra Bold", "w800"), ("900 - Black", "w900")];
const WEIGHT_NAMES: &[&str] = &["w100", "w200", "w300", "w400", "w500", "w600", "w700", "w800", "w900"];
/// Text Align as TextAlign: Right is `end`.
const ALIGNS: &[(&str, &str)] = &[("Left", "start"), ("Center", "center"), ("Right", "end"), ("Justify", "justify")];
const ALIGN_NAMES: &[&str] = &["start", "center", "end", "justify"];
const OVERFLOWS: &[(&str, &str)] = &[("Unspecified", "unspecified"), ("Clip", "clip"), ("Ellipsis", "ellipsis"), ("Fade", "fade"), ("Visible", "visible")];
const OVERFLOW_NAMES: &[&str] = &["unspecified", "clip", "ellipsis", "fade", "visible"];

/// A series' settings: its spec key (series i ≥ 1 under "key@i"), the agent's name and how it reads.
const SERIES: &[(&str, &str, SpecValue)] = &[("values", "values", SpecValue::Text), ("legend", "legendName", SpecValue::Text), ("color", "lineColor", SpecValue::Color),
    ("thickness", "barWidth", SpecValue::Number), ("curved", "isCurved", SpecValue::Bool), ("overshoot", "preventCurveOverShooting", SpecValue::Bool),
    ("dashed", "dashed", SpecValue::Bool), ("dots", "showDots", SpecValue::Bool), ("dot_size", "dotSize", SpecValue::Number), ("fill_below", "fillBelowLine", SpecValue::Bool), ("fill", "belowBarColor", SpecValue::Color)];

static PROPS: [PropSpec; 65] = [
    spec_prop!("chartType", "Chart Type", PropType::Choice(&["line", "bar", "pie"]), SpecValue::Choice(TYPES), "type", None,
        "LineChart, BarChart or PieChart; null: line, or an old chart's type kept in the stored `hint` (Bar, Pie; another one is a line)"),
    // The first series (Chart Data 1).
    spec_prop!("values", "Data Source", PropType::Text, SpecValue::Text, "values", Some("values"),
        "the first series' points, typed and comma separated (3, 7, 4); null: Unset, the stored `options` then (a new chart's sample points); its variable (⚙ \
        \"values\", the Data Source list) is a list of numbers, one point each"),
    spec_prop!("legendName", "Legend Name", PropType::Text, SpecValue::Text, "legend", Some("legend"), "the first series' name in the legend; null: none"),
    // Not `color`: the stored one is a text colour.
    spec_prop!("lineColor", "Line Color", PropType::Color, SpecValue::Color, "color", Some("color"),
        "the first line's colour (LineChartBarData color), the bars' and the slices' too (lighter one after the other); null: Primary; \"\": Colors.indigo"),
    spec_prop!("barWidth", "Line Thickness", PropType::Number, SpecValue::Number, "thickness", Some("thickness"),
        "the first line's width (LineChartBarData barWidth); a bar is 6 times as wide, at least 4; null: 2; \"\": 0"),
    spec_prop!("isCurved", "Curved Lines", PropType::Bool, SpecValue::Bool, "curved", None, "null: on"),
    spec_prop!("preventCurveOverShooting", "Prevent overshooting", PropType::Bool, SpecValue::Bool, "overshoot", Some("overshoot"),
        "shown while the line is curved; null: off"),
    spec_prop!("dashed", "Dashed Line", PropType::Bool, SpecValue::Bool, "dashed", None, "a dashed line (dashArray [6, 4]); null: off"),
    spec_prop!("showDots", "Show Dots", PropType::Bool, SpecValue::Bool, "dots", None, "a dot on each point (FlDotData show); null: off"),
    spec_prop!("dotSize", "Dot Size", PropType::Number, SpecValue::Number, "dot_size", Some("dot_size"),
        "the dots' radius (FlDotCirclePainter radius), shown while Show Dots is on; null: fl_chart's 4"),
    spec_prop!("fillBelowLine", "Fill Below Line", PropType::Bool, SpecValue::Bool, "fill_below", None, "the area under the line filled (belowBarData show); null: on"),
    // Not `fill`: the stored one is a background colour.
    spec_prop!("belowBarColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"),
        "the area's colour (belowBarData color), shown while it's filled; null: Accent 1; \"\": Colors.transparent"),
    spec_prop!("seriesCount", "Chart Data", PropType::Integer, SpecValue::Number, "series", None,
        "the number of series (Chart Data blocks, Add Data), at least 1; a line chart draws one line each, the first from the props above, the others from \
        `moreSeries`; null: 1"),
    PropSpec { name: "moreSeries", label: "Add Data", ty: PropType::Object, optional: true,
        help: "series 2, 3… (Chart Data 2…), drawn while `seriesCount` counts them: a list of objects with the first series' names (values, legendName, \
            lineColor, barWidth, isCurved, preventCurveOverShooting, dashed, showDots, fillBelowLine, belowBarColor), each null or left out for the first \
            series' row default; a series without values reuses the first one's points; their variables are ⚙ \"values@1\", \"color@1\"…; null: none",
        binding: None,
        fields: &["spec.values@*", "spec.legend@*", "spec.color@*", "spec.thickness@*", "spec.curved@*", "spec.overshoot@*", "spec.dashed@*", "spec.dots@*", "spec.dot_size@*",
            "spec.fill_below@*", "spec.fill@*"],
        get: more_series, set: set_more_series, ff: None, dart: None },
    // Chart Properties.
    spec_size_prop!("chartWidth", "Width", "w", "the chart's width: a number, \"<n>%\" of the screen or \"inf\" (double.infinity); null or \"\": 370"),
    spec_size_prop!("chartHeight", "Height", "h", "the chart's height, as chartWidth; null or \"\": 230"),
    spec_prop!("showLegend", "Show Legend", PropType::Bool, SpecValue::Bool, "legend_on", None,
        "a box over the top-right corner, a swatch and the Legend Name per series; null: off").with_ff("chart.showLegendValue"),
    // Chart Styling Properties.
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"),
        "the plot area's colour (a pie's box); null: Secondary Background; \"\": none").with_ff("chart.backgroundColorValue"),
    spec_prop!("showGrid", "Show Grid", PropType::Bool, SpecValue::Bool, "grid", Some("grid"), "FlGridData show; null: off").with_ff("chart.showGridValue"),
    spec_prop!("showBorder", "Show Border", PropType::Bool, SpecValue::Bool, "border", None, "FlBorderData show; null: off").with_ff("chart.showBorderValue"),
    spec_prop!("enableTooltip", "Enable Tooltip", PropType::Bool, SpecValue::Bool, "tooltip", None, "a line chart's touch tooltip (lineTouchData); null: off"),
    spec_prop!("minX", "Min X", PropType::Number, SpecValue::Number, "min_x", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    spec_prop!("minY", "Min Y", PropType::Number, SpecValue::Number, "min_y", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    spec_prop!("maxX", "Max X", PropType::Number, SpecValue::Number, "max_x", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    spec_prop!("maxY", "Max Y", PropType::Number, SpecValue::Number, "max_y", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    // X Axis Properties (bottomTitles).
    spec_prop!("xAxisTitle", "Text", PropType::Text, SpecValue::Text, "x_title", Some("x_title"), "the axis name (bottomTitles' axisNameWidget, trimmed); null or blank: none"),
    spec_prop!("xAxisTitleStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "x_title_style", None, "the name's theme text style; null: Body Medium"),
    spec_prop!("xAxisTitleFontFamily", "Font Family", PropType::Choice(FAMILY_NAMES), SpecValue::Choice(FAMILIES), "x_title_family", None, "null: the style's own family; set: the theme's primary or secondary font (fontFamily)"),
    spec_prop!("xAxisTitleFontWeight", "Font Weight", PropType::Choice(WEIGHT_NAMES), SpecValue::Choice(WEIGHTS), "x_title_weight", None, "the name's FontWeight; null or w400: the style's own"),
    spec_prop!("xAxisTitleFontSize", "Font Size", PropType::Number, SpecValue::Number, "x_title_size", Some("x_title_size"), "the name's size, its band then this + 12 (axisNameSize); null: the style's own (its band: the theme style's size + 12)"),
    spec_prop!("xAxisTitleColor", "Text Color", PropType::Color, SpecValue::Color, "x_title_color", Some("x_title_color"), "the name's colour; null or \"\": the style's own"),
    spec_prop!("xAxisTitleTextAlign", "Text Align", PropType::Choice(ALIGN_NAMES), SpecValue::Choice(ALIGNS), "x_title_align", None, "the name's textAlign; null: start"),
    spec_prop!("xAxisTitleShadows", "Shadows", PropType::Text, SpecValue::Text, "x_title_shadows", None, "the name's shadows, \"x,y,blur\" each, separated by ';' (2,2,4;1,1,0), in Color(0x40000000); null: none"),
    spec_prop!("xAxisTitleOverflow", "Text Overflow Replacement", PropType::Choice(OVERFLOW_NAMES), SpecValue::Choice(OVERFLOWS), "x_title_overflow", None, "the name's overflow; null: unspecified"),
    spec_prop!("xAxisShowTitles", "Show Labels", PropType::Bool, SpecValue::Bool, "x_labels", None, "the values along the axis (SideTitles showTitles); null: off"),
    spec_prop!("xAxisInterval", "Label Interval", PropType::Number, SpecValue::Number, "x_interval", Some("x_interval"), "between two labels (SideTitles interval); null: 10; \"\": fl_chart's own"),
    spec_prop!("xAxisReservedSize", "Reserved Size", PropType::Number, SpecValue::Number, "x_reserved", Some("x_reserved"), "the labels' band (SideTitles reservedSize); null: 32; \"\": fl_chart's own"),
    spec_prop!("xAxisLabelStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "x_label_style", None, "the labels' theme text style; null: Body Medium"),
    spec_prop!("xAxisLabelFontFamily", "Font Family", PropType::Choice(FAMILY_NAMES), SpecValue::Choice(FAMILIES), "x_label_family", None, "null: the style's own family; set: the theme's primary or secondary font (fontFamily)"),
    spec_prop!("xAxisLabelFontWeight", "Font Weight", PropType::Choice(WEIGHT_NAMES), SpecValue::Choice(WEIGHTS), "x_label_weight", None, "the labels' FontWeight; null or w400: the style's own"),
    spec_prop!("xAxisLabelFontSize", "Font Size", PropType::Number, SpecValue::Number, "x_label_size", Some("x_label_size"), "the labels' size; null: the style's own"),
    spec_prop!("xAxisLabelColor", "Text Color", PropType::Color, SpecValue::Color, "x_label_color", Some("x_label_color"), "the labels' colour; null or \"\": the style's own"),
    spec_prop!("xAxisLabelTextAlign", "Text Align", PropType::Choice(ALIGN_NAMES), SpecValue::Choice(ALIGNS), "x_label_align", None, "the labels' textAlign; null: start"),
    spec_prop!("xAxisLabelShadows", "Shadows", PropType::Text, SpecValue::Text, "x_label_shadows", None, "the labels' shadows, as the name's"),
    spec_prop!("xAxisLabelOverflow", "Text Overflow Replacement", PropType::Choice(OVERFLOW_NAMES), SpecValue::Choice(OVERFLOWS), "x_label_overflow", None, "the labels' overflow; null: unspecified"),
    // Y Axis Properties (leftTitles).
    spec_prop!("yAxisTitle", "Text", PropType::Text, SpecValue::Text, "y_title", Some("y_title"), "the axis name (leftTitles' axisNameWidget, trimmed); null or blank: none"),
    spec_prop!("yAxisTitleStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "y_title_style", None, "the name's theme text style; null: Body Medium"),
    spec_prop!("yAxisTitleFontFamily", "Font Family", PropType::Choice(FAMILY_NAMES), SpecValue::Choice(FAMILIES), "y_title_family", None, "null: the style's own family; set: the theme's primary or secondary font (fontFamily)"),
    spec_prop!("yAxisTitleFontWeight", "Font Weight", PropType::Choice(WEIGHT_NAMES), SpecValue::Choice(WEIGHTS), "y_title_weight", None, "the name's FontWeight; null or w400: the style's own"),
    spec_prop!("yAxisTitleFontSize", "Font Size", PropType::Number, SpecValue::Number, "y_title_size", Some("y_title_size"), "the name's size, its band then this + 12 (axisNameSize); null: the style's own (its band: the theme style's size + 12)"),
    spec_prop!("yAxisTitleColor", "Text Color", PropType::Color, SpecValue::Color, "y_title_color", Some("y_title_color"), "the name's colour; null or \"\": the style's own"),
    spec_prop!("yAxisTitleTextAlign", "Text Align", PropType::Choice(ALIGN_NAMES), SpecValue::Choice(ALIGNS), "y_title_align", None, "the name's textAlign; null: start"),
    spec_prop!("yAxisTitleShadows", "Shadows", PropType::Text, SpecValue::Text, "y_title_shadows", None, "the name's shadows, \"x,y,blur\" each, separated by ';' (2,2,4;1,1,0), in Color(0x40000000); null: none"),
    spec_prop!("yAxisTitleOverflow", "Text Overflow Replacement", PropType::Choice(OVERFLOW_NAMES), SpecValue::Choice(OVERFLOWS), "y_title_overflow", None, "the name's overflow; null: unspecified"),
    spec_prop!("yAxisShowTitles", "Show Labels", PropType::Bool, SpecValue::Bool, "y_labels", None, "the values along the axis (SideTitles showTitles); null: off"),
    spec_prop!("yAxisInterval", "Label Interval", PropType::Number, SpecValue::Number, "y_interval", Some("y_interval"), "between two labels (SideTitles interval); null: 10; \"\": fl_chart's own"),
    spec_prop!("yAxisReservedSize", "Reserved Size", PropType::Number, SpecValue::Number, "y_reserved", Some("y_reserved"), "the labels' band (SideTitles reservedSize); null: 32; \"\": fl_chart's own"),
    spec_prop!("yAxisLabelStyle", "Theme Text Style", PropType::Text, SpecValue::Text, "y_label_style", None, "the labels' theme text style; null: Body Medium"),
    spec_prop!("yAxisLabelFontFamily", "Font Family", PropType::Choice(FAMILY_NAMES), SpecValue::Choice(FAMILIES), "y_label_family", None, "null: the style's own family; set: the theme's primary or secondary font (fontFamily)"),
    spec_prop!("yAxisLabelFontWeight", "Font Weight", PropType::Choice(WEIGHT_NAMES), SpecValue::Choice(WEIGHTS), "y_label_weight", None, "the labels' FontWeight; null or w400: the style's own"),
    spec_prop!("yAxisLabelFontSize", "Font Size", PropType::Number, SpecValue::Number, "y_label_size", Some("y_label_size"), "the labels' size; null: the style's own"),
    spec_prop!("yAxisLabelColor", "Text Color", PropType::Color, SpecValue::Color, "y_label_color", Some("y_label_color"), "the labels' colour; null or \"\": the style's own"),
    spec_prop!("yAxisLabelTextAlign", "Text Align", PropType::Choice(ALIGN_NAMES), SpecValue::Choice(ALIGNS), "y_label_align", None, "the labels' textAlign; null: start"),
    spec_prop!("yAxisLabelShadows", "Shadows", PropType::Text, SpecValue::Text, "y_label_shadows", None, "the labels' shadows, as the name's"),
    spec_prop!("yAxisLabelOverflow", "Text Overflow Replacement", PropType::Choice(OVERFLOW_NAMES), SpecValue::Choice(OVERFLOWS), "y_label_overflow", None, "the labels' overflow; null: unspecified"),
];

/// The Chart section: its rows, a block per series (`series_panel`).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(series_panel))];

/// The index of a series key ("values@2" for "values": 2): a whole number from 1, written without leading zeros (the
/// panel's keys); `None` for any other key.
fn series_index(key: &str, base: &str) -> Option<usize> {
    let n = key.strip_prefix(base)?.strip_prefix('@')?;
    n.parse::<usize>().ok().filter(|i| *i >= 1 && i.to_string() == n)
}

/// `moreSeries` as the agent reads it: one object per series from the second to the last one stored (an object for a
/// series with nothing stored is empty), each with the entries stored, or null while none is.
fn more_series(p: &WidgetProps) -> Value {
    let last = p.spec.keys().filter_map(|key| SERIES.iter().find_map(|(base, _, _)| series_index(key, base))).max();
    let Some(last) = last else { return Value::Null };
    Value::Array((1..=last).map(|i| {
        let mut o = Map::new();
        for (base, name, ty) in SERIES {
            let key = format!("{base}@{i}");
            if p.spec.contains_key(&key) {
                o.insert(name.to_string(), spec_value(p, &key, *ty));
            }
        }
        Value::Object(o)
    }).collect())
}

/// `moreSeries` from the agent: every stored entry of series 2… replaced by the list's (null: none).
fn set_more_series(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    let list: Option<Vec<Map<String, Value>>> = from("moreSeries", v)?;
    let mut next = p.spec.clone();
    next.retain(|key, _| !SERIES.iter().any(|(base, _, _)| series_index(key, base).is_some()));
    let mut q = WidgetProps::default();
    q.spec = next;
    for (i, series) in list.unwrap_or_default().into_iter().enumerate() {
        for (name, value) in series {
            let (base, _, ty) = SERIES.iter().find(|(_, n, _)| *n == name).ok_or_else(|| format!("\"moreSeries\" has no \"{name}\" (series {})", i + 2))?;
            set_spec_value(&mut q, &format!("{base}@{}", i + 1), *ty, &format!("moreSeries[{i}].{name}"), value)?;
        }
    }
    p.spec = q.spec;
    Ok(())
}

/// Whether a row is a series' Data Source ("values", "values@1"…), whose variables are in its own list (no ⚙).
/// A series without its data source (Data Source « Unset »: no values typed nor variable on it).
fn chart_unsourced(n: &Node) -> bool {
    let p = &n.props;
    let empty = |key: &str| p.spec.get(key).is_none_or(|v| v.trim().is_empty()) && !p.bindings.contains_key(key);
    std::iter::once("values".to_string()).chain(p.spec.keys().filter(|k| k.starts_with("values@")).cloned()).any(|k| empty(&k))
}

pub(crate) fn is_data_source(kind: Kind, key: &str) -> bool {
    kind == Kind::Chart && (key == "values" || key.starts_with("values@"))
}

/// right/strips/chart: "Data Source" reads "Unset" until it's chosen: a list variable of numbers from the dropdown, or
/// typed values (comma separated), shown under it (right::spec_cell's cell for `is_data_source`).
pub(crate) fn data_source(ui: &mut Ui, p: &mut WidgetProps, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice], row: &R, salt: (&str, u64, &str)) {
    use crate::widget_specs as ws;
    let (k, key) = (Kind::Chart, row.key);
    ui.label(RichText::new(row.label).color(MUTED).size(12.5));
    let current = ws::text(p, k, key);
    let bound = bindings.get(key).map(|b| b.name.clone());
    let typed = bound.is_none() && !current.trim().is_empty();
    let shown = bound.clone().unwrap_or_else(|| if typed { "Values".into() } else { "Unset".into() });
    let lists: Vec<&crate::bindings::Choice> = choices.iter().filter(|c| c.is_list && matches!(c.ty, VarType::Double | VarType::Integer)).collect();
    crate::right::dropdown(ui, &shown, |ui| {
        if ui.selectable_label(!typed && bound.is_none(), "Unset").clicked() { p.spec.remove(key); bindings.remove(key); ui.close(); }
        for c in &lists {
            if ui.selectable_label(bound.as_deref() == Some(c.binding.name.as_str()), &c.label).on_hover_text(c.binding.source.label()).clicked() {
                bindings.insert(key.into(), c.binding.clone());
                ui.close();
            }
        }
        if ui.selectable_label(typed, "Values").on_hover_text("Type the values, comma separated").clicked() {
            bindings.remove(key);
            if !typed { p.spec.insert(key.into(), if p.options().is_empty() { "3, 7, 4, 9, 6".into() } else { p.options().join(", ") }); }
            ui.close();
        }
    });
    if typed {
        let mut s = current;
        if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut s).vertical_align(egui::Align::Center).id_salt(salt)).changed() {
            p.spec.insert(key.into(), s);
        }
    }
}

/// A spec key for a chart's series i ("values", "values@1"...), kept for the program's life.
fn series_key(base: &'static str, i: usize) -> &'static str {
    if i == 0 { return base; }
    intern(format!("{base}@{i}"))
}

/// One leaked copy per distinct string (the series keys and their conditions), never per frame.
fn intern(name: String) -> &'static str {
    static KEYS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, &'static str>>> = std::sync::OnceLock::new();
    let mut keys = KEYS.get_or_init(Default::default).lock().unwrap();
    *keys.entry(name.clone()).or_insert_with(|| Box::leak(name.into_boxed_str()))
}

/// The Chart's rows after Value Key, without a title (53-chart/02, 03): Chart Type, then « Chart Data » folding one card
/// per series — « [Line] Chart Data N ⋮ », Data Source, Legend Name ⚙, Line Properties (orange) — and « Add Data »;
/// Chart Properties, Legend Properties (Show Legend on), Chart Styling Properties, X and Y Axis Properties are sections
/// after it (`SECTIONS`). At the original's measures (crate::widgets::fine). Series i keeps its rows under "key@i".
fn series_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, Lay};
    use crate::widget_specs as ws;
    use egui::{pos2, vec2, Id, Rect};
    let rows = ws::rows(Kind::Chart);
    let head_at = |label: &str| rows.iter().position(|r| matches!(r.f, F::Head) && r.label == label).unwrap_or(rows.len());
    let (data_at, props_at) = (head_at("Chart Data"), head_at("Chart Properties"));
    let id = ctx.id;
    let mut remove = None;
    let count = series_count(ctx.props);
    let series_rows: Vec<&R> = rows[data_at + 1..props_at].iter().collect();
    let base_keys: Vec<&'static str> = series_rows.iter().map(|r| r.key).filter(|k| !k.is_empty()).collect();
    fine::body(ui, |ui, lay| {
        // Chart Type 49 under Value Key's title, the first card 41 under Chart Data's (53-chart/02, 03).
        lay.y += 2.0;
        fine::spec_rows(ui, lay, ctx, &rows[..data_at]);
        if !fine::sub_head(ui, lay, Id::new(("chart-data", id)), "Chart Data", fine::TEXT, true) { return; }
        lay.y -= 3.0;
        let kind_name = ws::text(ctx.props, Kind::Chart, "type");
        for i in 0..count {
            // The series' card: 13 in, its title like a sub-head with ⋮ before the chevron (53-chart/03).
            let top = lay.y;
            let mut inner = Lay { x: lay.x + 13.0, w: lay.w - 26.0, y: top + 7.0, ..Lay::new(ui) };
            inner.first = false;
            let open = fine::sub_head(ui, &mut inner, Id::new(("chart-series", id, i)), &format!("[{kind_name}] Chart Data {}", i + 1), fine::ORANGE, true);
            inner.y -= 1.0;
            let menu = Rect::from_center_size(pos2(lay.x + lay.w - 42.0, top + 19.0), vec2(20.0, 20.0));
            ui.painter().text(menu.center(), egui::Align2::CENTER_CENTER, '\u{e0b7}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fine::MUTED);
            let resp = ui.interact(menu, Id::new(("chart-series-menu", id, i)), Sense::click());
            egui::Popup::menu(&resp).show(|ui| { if ui.add_enabled(count > 1, egui::Button::new("Delete")).clicked() { remove = Some(i); ui.close(); } });
            if open {
                let rows: Vec<R> = series_rows.iter().map(|row| {
                    let mut r = **row;
                    if !r.key.is_empty() { r.key = series_key(r.key, i); }
                    if !r.when.is_empty() {
                        let (cond, value) = r.when.split_once('=').map(|(c, v)| (c, Some(v))).unwrap_or((r.when, None));
                        let key = series_key(cond, i);
                        r.when = match value { Some(v) => intern(format!("{key}={v}")), None => key };
                    }
                    r
                }).collect();
                // Data Source: « Unset » until a list variable or typed values (`data_source`), then the rest.
                let source = &rows[0];
                crate::text_panel::label(ui, inner.x, inner.y, source.label);
                let field = Rect::from_min_size(pos2(inner.x, inner.y + fine::UNDER), vec2(inner.w, fine::FIELD));
                data_source_box(ui, field, ctx, source.key, i);
                inner.next(fine::ROW);
                let mut j = 1;
                while j < rows.len() {
                    if matches!(rows[j].f, F::Head) {
                        // « Line Properties » in orange, 4 closer than a sub-head of the panel.
                        inner.y -= 4.0;
                        let open = fine::sub_head(ui, &mut inner, Id::new(("chart-series-sub", id, i, rows[j].label)), rows[j].label, fine::ORANGE, true);
                        let end = rows[j + 1..].iter().position(|r| matches!(r.f, F::Head)).map_or(rows.len(), |e| j + 1 + e);
                        if open { fine::spec_rows(ui, &mut inner, ctx, &rows[j + 1..end]); }
                        j = end;
                    } else {
                        fine::spec_rows(ui, &mut inner, ctx, std::slice::from_ref(&rows[j]));
                        j += 1;
                    }
                }
            }
            let bottom = inner.end() + 13.0;
            ui.painter().rect_stroke(Rect::from_min_max(pos2(lay.x, top), pos2(lay.x + lay.w, bottom)), 8, egui::Stroke::new(1.0, fine::EDGE), egui::StrokeKind::Inside);
            lay.y = bottom + 9.0;
        }
        // « Add Data » in orange (53-chart/03).
        let add = ui.painter().text(pos2(lay.x + 8.0, lay.y + 5.0), egui::Align2::LEFT_TOP, "Add Data", crate::setup_kit::semibold(13.5), fine::ORANGE);
        if ui.interact(add.expand(3.0), Id::new(("chart-add-data", id)), Sense::click()).clicked() { ctx.props.spec.insert("series".into(), (count + 1).to_string()); }
        lay.next(6.0);
    });
    if let Some(i) = remove { remove_series(ctx.props, ctx.bindings, &base_keys, i, count); }
}

/// A series' Data Source box: « Unset », its list variable or « Values » (then the typed values in a field under it).
fn data_source_box(ui: &mut Ui, field: egui::Rect, ctx: &mut PanelCtx, key: &'static str, i: usize) {
    use crate::widget_specs as ws;
    let current = ws::text(ctx.props, Kind::Chart, key);
    let bound = ctx.bindings.get(key).map(|b| b.name.clone());
    let typed = bound.is_none() && !current.trim().is_empty();
    let shown = bound.clone().unwrap_or_else(|| if typed { "Values".into() } else { "Unset".into() });
    let lists: Vec<crate::bindings::Choice> = ctx.choices.iter().filter(|c| c.is_list && matches!(c.ty, VarType::Double | VarType::Integer)).cloned().collect();
    let mut options: Vec<String> = vec!["Unset".into()];
    options.extend(lists.iter().map(|c| c.label.clone()));
    options.push("Values".into());
    let labels: Vec<&str> = options.iter().map(String::as_str).collect();
    if let Some(picked) = super::fine::select(ui, field, egui::Id::new(("chart-source", ctx.id, i)), &shown, &labels) {
        if picked == 0 { ctx.props.spec.remove(key); ctx.bindings.remove(key); }
        else if picked == options.len() - 1 {
            ctx.bindings.remove(key);
            if !typed { ctx.props.spec.insert(key.into(), if ctx.props.options().is_empty() { "3, 7, 4, 9, 6".into() } else { ctx.props.options().join(", ") }); }
        } else { ctx.bindings.insert(key.into(), lists[picked - 1].binding.clone()); }
    }
}

/// The legend's corners: `BorderRadius.circular(r)` while the four are one value, else `BorderRadius.only(…)` (each
/// corner's ⚙ read).
fn legend_radius_code(g: &Gen, p: &WidgetProps) -> String {
    let corners = legend_corners(p);
    let bound = CORNERS.iter().any(|key| p.bindings.contains_key(*key));
    if !bound && corners.iter().all(|c| *c == corners[0]) { return format!("BorderRadius.circular({:.1})", corners[0]); }
    let parts: Vec<String> = ["topLeft", "topRight", "bottomLeft", "bottomRight"].iter().zip(CORNERS).zip(corners)
        .map(|((name, key), v)| format!("{name}: Radius.circular({:.1})", g.number(p, key, v))).collect();
    format!("BorderRadius.only({})", parts.join(", "))
}

/// A legend entry's text: the theme's Body Medium, or Legend Text Properties' style, size and colour (53-chart/08).
fn legend_text(g: &Gen, p: &WidgetProps, text: Call) -> Call {
    use crate::widget_specs as ws;
    let k = Kind::Chart;
    let style = p.spec.get("legend_text_style").cloned();
    let size = ws::opt(p, k, "legend_text_size");
    let color = g.spec_color(p, k, "legend_text_color");
    let base = g.text_style_code(&WidgetProps::default(), style.as_deref().unwrap_or("Body Medium"));
    // Unset, the theme's Body Medium (53-chart/08: « Legend 1 » in Primary Text).
    if style.is_none() && size.is_none() && color.is_none() { return text.arg("style", base); }
    let mut over = vec![];
    if let Some(s) = size { over.push(format!("fontSize: {s:.1}")); }
    if let Some(c) = color { over.push(format!("color: {c}")); }
    text.arg("style", if over.is_empty() { base } else { format!("{base}.override({})", over.join(", ")) })
}

/// The chart's sections after its rows: Chart Properties, Legend Properties (Show Legend on), Chart Styling Properties,
/// X and Y Axis Properties (folded) — 53-chart/04…11.
fn chart_section(ui: &mut Ui, ctx: &mut PanelCtx, head: &str) {
    use crate::widget_specs as ws;
    let rows = ws::rows(Kind::Chart);
    let Some(at) = rows.iter().position(|r| matches!(r.f, F::Head) && r.label == head) else { return };
    // Its rows: up to the next section's head (the sub-heads of the axes stay in).
    let end = rows[at + 1..].iter().position(|r| matches!(r.f, F::Head) && SECTION_HEADS.contains(&r.label)).map_or(rows.len(), |e| at + 1 + e);
    let rows = &rows[at + 1..end];
    // An axis' Title Text Properties 47 under its title (53-chart/06, 10).
    if matches!(head, "X Axis Properties" | "Y Axis Properties") {
        return super::fine::body(ui, |ui, lay| { lay.y += 10.0; super::fine::spec_rows(ui, lay, ctx, rows) });
    }
    if head != "Legend Properties" { return super::fine::spec(ui, ctx, rows); }
    // Legend Properties (53-chart/08): Width | Height, « Legend Alignment » over X ⚙ / Y ⚙ and the grid, Background Color,
    // Border Color | Border Width, Border Radius (the corners), Padding, Legend Text Properties.
    let find = |key: &str| rows.iter().position(|r| r.key == key).unwrap_or(0);
    super::fine::body(ui, |ui, lay| {
        use egui::{pos2, vec2, Id, Rect};
        // Width | Height 42 under the title (53-chart/08).
        lay.y += 12.0;
        super::fine::spec_rows(ui, lay, ctx, &rows[..find("legend_x")]);
        // « Legend Alignment », X ⚙ and Y ⚙ fields 169 wide, the 3 × 3 grid beside them, ↻ (53-chart/08).
        let y0 = lay.y;
        crate::text_panel::label(ui, lay.x, y0, "Legend Alignment");
        let (lx, ly) = (ws::num(ctx.props, Kind::Chart, "legend_x"), ws::num(ctx.props, Kind::Chart, "legend_y"));
        for (i, (name, key, v)) in [("X", "legend_x", lx), ("Y", "legend_y", ly)].into_iter().enumerate() {
            let top = y0 + 23.0 + 63.0 * i as f32;
            super::fine::label(ui, ctx, lay.x, top, name, Some((key, VarType::Double)));
            let field = Rect::from_min_size(pos2(lay.x, top + super::fine::UNDER), vec2(169.0, super::fine::FIELD));
            if let Some(v) = super::fine::number_field(ui, field, Id::new(("chart-legend-align", ctx.id, i)), &super::fine::decimal(v)) {
                ctx.props.spec.insert(key.into(), v.unwrap_or(0.0).clamp(-1.0, 1.0).to_string());
            }
        }
        let reset = Rect::from_center_size(pos2(lay.x + lay.w - 11.0, y0 + 33.0), vec2(20.0, 20.0));
        ui.painter().text(reset.center(), egui::Align2::CENTER_CENTER, '\u{e149}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if ui.interact(reset, Id::new(("chart-legend-reset", ctx.id)), Sense::click()).clicked() { ctx.props.spec.remove("legend_x"); ctx.props.spec.remove("legend_y"); }
        let grid = Rect::from_min_max(pos2(lay.x + lay.w - 95.0, y0 + 44.0), pos2(lay.x + lay.w, y0 + 139.0));
        ui.painter().rect_filled(grid, 8, egui::Color32::from_rgb(0x23, 0x27, 0x2E));
        for r in 0..3 {
            for c in 0..3 {
                let at = pos2(grid.left() + grid.width() * (c as f32 + 0.5) / 3.0, grid.top() + grid.height() * (r as f32 + 0.5) / 3.0);
                let (vx, vy) = (c as f32 - 1.0, r as f32 - 1.0);
                if (vx - lx).abs() < 0.01 && (vy - ly).abs() < 0.01 {
                    ui.painter().rect_filled(Rect::from_center_size(at, vec2(12.0, 3.0)), 1, egui::Color32::from_rgb(0x4B, 0x39, 0xEF));
                } else {
                    ui.painter().circle_filled(at, 1.5, egui::Color32::from_rgb(0x5A, 0x60, 0x68));
                }
                if ui.interact(Rect::from_center_size(at, vec2(24.0, 24.0)), Id::new(("chart-legend-dot", ctx.id, r, c)), Sense::click()).clicked() {
                    ctx.props.spec.insert("legend_x".into(), vx.to_string());
                    ctx.props.spec.insert("legend_y".into(), vy.to_string());
                }
            }
        }
        lay.y = y0 + 148.0;
    });
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows[find("legend_bg")..find("legend_radius")]));
    super::fine::body(ui, |ui, lay| legend_radius(ui, lay, ctx));
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows[find("legend_padding")..]));
}

/// The legend's corners' keys: top left, top right, bottom left, bottom right (the panel's order).
const CORNERS: [&str; 4] = ["legend_radius_tl", "legend_radius_tr", "legend_radius_bl", "legend_radius_br"];

/// The legend's corners: each one's value, else the four's (« legend_radius », an older project's); 0 unset.
fn legend_corners(p: &WidgetProps) -> [f32; 4] {
    use crate::widget_specs as ws;
    let all = ws::num(p, Kind::Chart, "legend_radius");
    CORNERS.map(|key| ws::opt(p, Kind::Chart, key).unwrap_or(all))
}

/// Legend Properties › Border Radius (53-chart/08): the label 3 under the row's top; on its row the locks on an 80 × 24
/// well (unlocked: the first lit), the design token and reset; under it the four corners' fields 106 wide, each with its
/// ⚙ (empty while 0), 40 apart, the corners' sign between them. Locked, a value typed goes to the four.
fn legend_radius(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx) {
    use super::fine::{self, FIELD};
    use crate::setup_kit::{icon, lucide};
    use egui::{pos2, vec2, Align2, Color32, Id, Rect, Stroke};
    let (x, w, id) = (lay.x, lay.w, ctx.id);
    let right = x + w;
    let top = lay.y + 3.0;
    crate::text_panel::label(ui, x, top, "Border Radius");
    let cy = top + 8.0;
    let lock_id = Id::new(("chart-legend-lock", id));
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(false);
    let well = Rect::from_min_size(pos2(right - 145.0, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(well, 6, fine::WELL);
    let seg = |i: usize| Rect::from_min_size(well.min + vec2(2.0 + 40.0 * i as f32, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(seg(usize::from(locked)), 5, crate::left::CARD_FILL);
    for (i, glyph) in [icon::LOCK_OPEN, icon::LOCK].into_iter().enumerate() {
        let r = seg(i);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if (i == 1) == locked { fine::TEXT } else { fine::MUTED });
        if ui.interact(r, lock_id.with(i), Sense::click()).clicked() { locked = i == 1; ui.data_mut(|d| d.insert_temp(lock_id, locked)); }
    }
    let rid = Id::new(("chart-legend-radius", id));
    crate::common_props::icon_button(ui, pos2(right - 46.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), "Set from radius design token");
    let reset = crate::common_props::icon_button(ui, pos2(right - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), "Reset").clicked();
    let corners = legend_corners(ctx.props);
    let mut typed: Option<(usize, Option<f32>)> = None;
    for (i, key) in CORNERS.into_iter().enumerate() {
        let (col, row) = (i % 2, i / 2);
        let fx = if col == 0 { x } else { right - 106.0 };
        let fr = Rect::from_min_size(pos2(fx, top + 23.0 + 40.0 * row as f32), vec2(106.0, FIELD));
        if crate::text_panel::bound_chip(ui, fr, (id, key), ctx.bindings, key) { continue; }
        let shown = if corners[i] > 0.0 { fine::decimal(corners[i]) } else { String::new() };
        if let (_, Some(text)) = crate::common_props::value_field(ui, fr, rid.with(i), &shown, "", false) {
            let t = text.trim();
            if t.is_empty() { typed = Some((i, None)); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { typed = Some((i, Some(v.max(0.0)))); } }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::bindings::variable_button_at(ui, at, "Border Radius", id, key, VarType::Double, ctx.bindings, ctx.choices);
    }
    // The corners' sign: four L's between the fields.
    let (gx0, gx1, gy0, gy1) = (x + 113.0, right - 114.0, top + 34.0, top + 83.0);
    let ink = Stroke::new(2.0, Color32::from_rgb(0x8B, 0x91, 0x99));
    for (cx, cy, dx, dy) in [(gx0, gy0, 1.0, 1.0), (gx1, gy0, -1.0, 1.0), (gx0, gy1, 1.0, -1.0), (gx1, gy1, -1.0, -1.0)] {
        ui.painter().line_segment([pos2(cx, cy), pos2(cx + 17.0 * dx, cy)], ink);
        ui.painter().line_segment([pos2(cx, cy), pos2(cx, cy + 20.0 * dy)], ink);
    }
    let p = &mut *ctx.props;
    if reset {
        p.spec.remove("legend_radius");
        for key in CORNERS { p.spec.remove(key); }
    } else if let Some((i, v)) = typed {
        // The four's value becomes each corner's, then the corner typed (all four while locked).
        for (j, key) in CORNERS.into_iter().enumerate() { if corners[j] > 0.0 { p.spec.insert(key.into(), corners[j].to_string()); } }
        p.spec.remove("legend_radius");
        for (j, key) in CORNERS.into_iter().enumerate() {
            if locked || j == i { match v { Some(v) => { p.spec.insert(key.into(), v.to_string()); } None => { p.spec.remove(key); } } }
        }
    }
    lay.y = top + 23.0 + 40.0 + FIELD + 7.0;
    lay.first = false;
}

const SECTION_HEADS: [&str; 6] = ["Chart Properties", "Chart Styling Properties", "X Axis Properties", "Y Axis Properties", "Legend Properties", "Chart Data"];

/// Series i deleted (⋮ › Delete) out of `count`: the later series move up one place, their settings and their variables
/// (⚙ "values@2", "color@2"…) alike; the last place is emptied.
fn remove_series(p: &mut WidgetProps, bindings: &mut crate::bindings::Bindings, base_keys: &[&'static str], i: usize, count: usize) {
    for j in i..count - 1 {
        for base in base_keys {
            let (to, from) = (series_key(base, j), series_key(base, j + 1));
            match p.spec.get(from).cloned() { Some(v) => { p.spec.insert(to.into(), v); } None => { p.spec.remove(to); } }
            match bindings.get(from).cloned() { Some(b) => { bindings.insert(to.into(), b); } None => { bindings.remove(to); } }
        }
    }
    for base in base_keys {
        p.spec.remove(series_key(base, count - 1));
        bindings.remove(series_key(base, count - 1));
    }
    p.spec.insert("series".into(), (count - 1).to_string());
}

/// The number of series ("series", at least 1).
fn series_count(p: &WidgetProps) -> usize {
    p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1)
}

/// Series i's spec key ("values", "values@1"…).
fn skey(base: &str, i: usize) -> String {
    if i == 0 { base.to_string() } else { format!("{base}@{i}") }
}

/// An axis ("x": bottomTitles, "y": leftTitles) as AxisTitles: the name (axisNameWidget, its band axisNameSize: the font
/// size + 12, as flutterflow_charts.dart) while it isn't blank or comes from a variable, then the labels (SideTitles) or
/// none. A value set from a variable (⚙: the name, the font sizes, Label Interval, Reserved Size) is exported as it; an
/// emptied number is left to the style (a font size) or to fl_chart (Label Interval, Reserved Size).
fn axis_code(g: &Gen, p: &WidgetProps, a: &str) -> Call {
    use crate::widget_specs as ws;
    let k = Kind::Chart;
    let key = |s: &str| format!("{a}_{s}");
    // A number row: its variable as a double, the number typed, None while unset or emptied.
    let number = |name: &str| crate::bindings::dart_value(g.project, p, &key(name)).map(|v| format!("({v}).toDouble()"))
        .or_else(|| p.spec.get(&key(name)).filter(|s| !s.trim().is_empty()).map(|_| format!("{:.1}", ws::num(p, k, &key(name)))));
    let look = |prefix: &str| {
        // The Font Size row shows 14 until edited; a theme style alone keeps its own size.
        let mut extra = vec![];
        if let Some(size) = number(&format!("{prefix}_size")) { extra.push(format!("fontSize: {size}")); }
        if let Some(c) = g.spec_color(p, k, &key(&format!("{prefix}_color"))) { extra.push(format!("color: {c}")); }
        let weight = ws::text(p, k, &key(&format!("{prefix}_weight")));
        if let Some(w) = weight.split(' ').next().filter(|w| *w != "400" && w.len() == 3) { extra.push(format!("fontWeight: FontWeight.w{w}")); }
        // Font Family once chosen (the theme's primary or secondary font); the theme style's own until then.
        if let Some(family) = p.spec.get(&key(&format!("{prefix}_family"))) {
            let font = if family == "Primary Family" { &g.project.theme.heading_font } else { &g.project.theme.body_font };
            if !font.trim().is_empty() { extra.push(format!("fontFamily: {}", dart_str(font.trim()))); }
        }
        // Shadows ("x,y,blur;...": right/live/chart-xaxis-open).
        let shadows: Vec<String> = ws::text(p, k, &key(&format!("{prefix}_shadows"))).split(';').filter_map(|s| {
            let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (v.len() == 3).then(|| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", v[0], v[1], v[2]))
        }).collect();
        if !shadows.is_empty() { extra.push(format!("shadows: [{}]", shadows.join(", "))); }
        format!("{}.override({})", style(&ws::text(p, k, &key(&format!("{prefix}_style")))), extra.join(", "))
    };
    let overflow = |prefix: &str| match ws::text(p, k, &key(&format!("{prefix}_overflow"))).as_str() {
        "Clip" => Some("TextOverflow.clip"), "Ellipsis" => Some("TextOverflow.ellipsis"), "Fade" => Some("TextOverflow.fade"), "Visible" => Some("TextOverflow.visible"), _ => None,
    };
    let align = |prefix: &str| match ws::text(p, k, &key(&format!("{prefix}_align"))).as_str() {
        "Center" => Some("TextAlign.center"), "Right" => Some("TextAlign.end"), "Justify" => Some("TextAlign.justify"), _ => None,
    };
    let title = ws::text(p, k, &key("title"));
    let mut c = Call::new("AxisTitles");
    if !title.trim().is_empty() || p.bindings.contains_key(&key("title")) {
        let text = if p.bindings.contains_key(&key("title")) { g.bound_text(p, &key("title"), "") } else { dart_str(title.trim()) };
        let mut name = Call::new("Text").inline(text).arg("style", look("title"));
        if let Some(align) = align("title") { name = name.arg("textAlign", align); }
        if let Some(o) = overflow("title") { name = name.arg("overflow", o); }
        let size = match number("title_size") {
            Some(size) if p.bindings.contains_key(&key("title_size")) => format!("{size} + 12.0"),
            Some(_) => format!("{:.1}", ws::num(p, k, &key("title_size")) + 12.0),
            None => format!("{:.1}", g.project.theme.style(&ws::text(p, k, &key("title_style"))).size + 12.0),
        };
        c = c.arg("axisNameWidget", name.flat()).arg("axisNameSize", size);
    }
    if ws::on(p, k, &key("labels")) {
        let mut label = Call::new("Text").inline("meta.formattedValue").arg("style", look("label"));
        if let Some(align) = align("label") { label = label.arg("textAlign", align); }
        if let Some(o) = overflow("label") { label = label.arg("overflow", o); }
        // Label Interval and Reserved Size: their defaults (10, 32) while unset; fl_chart's own once emptied.
        let row = |name: &str| if p.spec.contains_key(&key(name)) || p.bindings.contains_key(&key(name)) { number(name) } else { Some(format!("{:.1}", ws::num(p, k, &key(name)))) };
        let mut side = Call::new("SideTitles").arg("showTitles", "true");
        if let Some(v) = row("interval") { side = side.arg("interval", v); }
        if let Some(v) = row("reserved") { side = side.arg("reservedSize", v); }
        c.arg("sideTitles", side.arg("getTitlesWidget", format!("(value, meta) => {}", label.flat())).flat())
    } else {
        c.arg("sideTitles", "const SideTitles(showTitles: false)")
    }
}

/// The numbers of typed values (comma separated): an entry that isn't one is skipped, "inf", "infinity" and "NaN"
/// included (Rust reads them as numbers, Dart has no such literal).
fn points(raw: &str) -> Vec<f64> {
    raw.split(',').filter_map(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).collect()
}

/// The list variable a series' Data Source (`key`) is set to, as Dart. Only a list can feed a chart (the panel offers
/// only lists): a variable known not to be one (agent, project.json) leaves the series with its typed points, as if
/// unbound. A variable this can't look up (another source, a missing one) is written as before.
fn bound_list(g: &Gen, p: &WidgetProps, key: &str) -> Option<String> {
    use crate::bindings::Source;
    let b = p.bindings.get(key)?;
    let project = g.project;
    let is_list = match b.source {
        // An environment value is never a list.
        Source::Environment => Some(false),
        _ => crate::bindings::declared(project, b).map(|v| v.is_list),
    };
    if is_list == Some(false) { return None; }
    let list = crate::bindings::dart_value(project, p, key)?;
    // A list of numbers as it is; any other (texts, an expression's values: « AI Fitness »'s listViewChart) read as numbers.
    let numbers = crate::bindings::declared(project, b).is_some_and(|v| matches!(v.ty, VarType::Integer | VarType::Double));
    Some(if numbers { list } else { format!("(({list}) as List? ?? const []).map((e) => num.tryParse(e.toString()) ?? 0).toList()") })
}

/// `Container(width: …, height: …, color: …, child: …)` on one line: the chart (LineChart, BarChart or PieChart), in a
/// Stack with the legend's box while Show Legend is on; the Container takes a pie's Background Color.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    // An old chart's type (its hint, read by widget_specs::raw as the panel shows it) and points (its options), while the
    // rows are unset.
    let kind = ws::text(p, k, "type");
    let raw_values = if p.spec.contains_key("values") || p.options().is_empty() { ws::text(p, k, "values") } else { p.options().join(",") };
    let values = points(&raw_values);
    let line_color = g.spec_color(p, k, "color").unwrap_or_else(|| "Colors.indigo".into());
    let grid = format!("FlGridData(show: {})", g.spec_on(p, k, "grid"));
    // Show Border with its colour and width (53-chart/10).
    let border = if ws::on(p, k, "border") {
        format!("FlBorderData(show: true, border: Border.all(color: {}, width: {:.1}))", g.spec_color(p, k, "border_color").unwrap_or_else(|| "Colors.black".into()), g.number(p, "border_width", ws::num(p, k, "border_width")))
    } else if p.spec.contains_key("border_color") || p.spec.contains_key("border_width") || p.bindings.contains_key("border_width") {
        // Hidden, its colour and width kept as FlutterFlow's ChartStylingInfo keeps them (borderColor, borderWidth).
        format!("FlBorderData(show: false, border: Border.all(color: {}, width: {:.1}))", g.spec_color(p, k, "border_color").unwrap_or_else(|| "Colors.black".into()), g.number(p, "border_width", ws::num(p, k, "border_width")))
    } else { "FlBorderData(show: false)".to_string() };
    let background = g.spec_color(p, k, "background");
    // Series i: its colour, its typed points (a series whose Data Source is Unset reuses the first series' points), its
    // list variable.
    let colour = |i: usize| if i == 0 { line_color.clone() } else { g.spec_color(p, k, &skey("color", i)).unwrap_or_else(|| "Colors.indigo".into()) };
    let series_points = |i: usize| {
        let typed: Vec<f64> = if i == 0 { vec![] } else { points(&ws::text(p, k, &skey("values", i))) };
        if i == 0 || typed.is_empty() { values.clone() } else { typed }
    };
    // The series a chart draws: every one, but a pie's (one data set: the first series).
    let drawn = if kind == "Pie" { 1 } else { series_count(p) };
    let bound_title = |a: &str| p.bindings.contains_key(&format!("{a}_title"));
    // X / Y Axis Properties (right/live/chart-xaxis-open): titles and labels.
    let titles = if ws::text(p, k, "x_title").trim().is_empty() && ws::text(p, k, "y_title").trim().is_empty() && !bound_title("x") && !bound_title("y")
        && !ws::on(p, k, "x_labels") && !ws::on(p, k, "y_labels") {
        "const FlTitlesData(show: false)".to_string()
    } else {
        Call::new("FlTitlesData").arg("bottomTitles", axis_code(g, p, "x").flat()).arg("leftTitles", axis_code(g, p, "y").flat())
            .arg("topTitles", "const AxisTitles(sideTitles: SideTitles(showTitles: false))").arg("rightTitles", "const AxisTitles(sideTitles: SideTitles(showTitles: false))").flat()
    };
    let list = bound_list(g, p, "values");
    let chart = match kind.as_str() {
        "Bar" => {
            // A bar is 6 times the line's thickness (or its variable's), at least 4, for each series.
            let width = |i: usize| match crate::bindings::dart_value(g.project, p, &skey("thickness", i)) {
                Some(v) => format!("(({v}).toDouble() * 6.0).clamp(4.0, double.infinity).toDouble()"),
                None => format!("{:.1}", (ws::num(p, k, &skey("thickness", i)) * 6.0).max(4.0)),
            };
            let rod = |i: usize, y: &str| format!("BarChartRodData(toY: {y}, color: {}, width: {})", colour(i), width(i));
            let lists: Vec<Option<String>> = (0..drawn).map(|i| bound_list(g, p, &skey("values", i))).collect();
            // A group per point, a rod per series that has one there: written out for typed points, generated at run
            // time when a series reads a list variable.
            let groups = if drawn == 1 {
                match list {
                    Some(list) => format!("...List.generate(({list}).length, (i) => BarChartGroupData(x: i, barRods: [{}]))", rod(0, &format!("({list})[i].toDouble()"))),
                    None => values.iter().enumerate().map(|(i, v)| format!("BarChartGroupData(x: {i}, barRods: [{}])", rod(0, &format!("{v:.2}")))).collect::<Vec<_>>().join(", "),
                }
            } else if lists.iter().all(Option::is_none) {
                let all: Vec<Vec<f64>> = (0..drawn).map(series_points).collect();
                let longest = all.iter().map(Vec::len).max().unwrap_or(0);
                (0..longest).map(|x| {
                    let rods: Vec<String> = all.iter().enumerate().filter_map(|(i, v)| v.get(x).map(|y| rod(i, &format!("{y:.2}")))).collect();
                    format!("BarChartGroupData(x: {x}, barRods: [{}])", rods.join(", "))
                }).collect::<Vec<_>>().join(", ")
            } else {
                let sources: Vec<String> = lists.iter().enumerate().map(|(i, l)| match l {
                    Some(list) => format!("({list})"),
                    None => format!("const <double>[{}]", series_points(i).iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(", ")),
                }).collect();
                let longest = format!("[{}].reduce((a, b) => a > b ? a : b)", sources.iter().map(|s| format!("{s}.length")).collect::<Vec<_>>().join(", "));
                let rods: Vec<String> = sources.iter().enumerate().map(|(i, s)| format!("if (i < {s}.length) {}", rod(i, &format!("{s}[i].toDouble()")))).collect();
                format!("...List.generate({longest}, (i) => BarChartGroupData(x: i, barRods: [{}]))", rods.join(", "))
            };
            let mut data = Call::new("BarChartData");
            // Axis Bounds (a bar chart's are its values': Min Y, Max Y) and Enable Tooltip (right/strips/chart).
            for (key, arg) in [("min_y", "minY"), ("max_y", "maxY")] {
                if let Some(v) = ws::opt(p, k, key) { data = data.arg(arg, format!("{v:.1}")); }
            }
            if !ws::on(p, k, "tooltip") { data = data.arg("barTouchData", "BarTouchData(enabled: false)"); }
            if let Some(c) = &background { data = data.arg("backgroundColor", c.clone()); }
            Call::new("BarChart").inline(data.arg("gridData", grid).arg("borderData", border).arg("titlesData", titles).arg("barGroups", format!("[{groups}]")).flat())
        }
        "Pie" => {
            // The first series' slices, each labelled with its value; a pie has no axes (no bounds).
            let sections = match list {
                Some(list) => format!("...List.generate(({list}).length, (i) => PieChartSectionData(value: ({list})[i].toDouble(), color: {line_color}.withAlpha(255 - (i * 30).clamp(0, 200)), title: ({list})[i].toString()))"),
                None => values.iter().enumerate().map(|(i, v)| format!("PieChartSectionData(value: {v:.2}, color: {line_color}.withAlpha({}), title: '{v}')", 255 - (i as i64 * 30).min(200))).collect::<Vec<_>>().join(", "),
            };
            let mut data = Call::new("PieChartData");
            if !ws::on(p, k, "tooltip") { data = data.arg("pieTouchData", "PieTouchData(enabled: false)"); }
            Call::new("PieChart").inline(data.arg("sections", format!("[{sections}]")).flat())
        }
        _ => {
            // Every series of "Chart Data" (Add Data): series i keeps its settings under "key@i".
            let bars: Vec<String> = (0..series_count(p)).map(|i| {
                let vals = series_points(i);
                // A Data Source set to a list variable: one spot per item.
                let spots = match bound_list(g, p, &skey("values", i)) {
                    Some(list) => format!("...List.generate(({list}).length, (i) => FlSpot(i.toDouble(), ({list})[i].toDouble()))"),
                    None => vals.iter().enumerate().map(|(x, v)| format!("FlSpot({x}, {v:.2})")).collect::<Vec<_>>().join(", "),
                };
                let fill = g.spec_color(p, k, &skey("fill", i)).unwrap_or_else(|| "Colors.transparent".into());
                Call::new("LineChartBarData").arg("spots", format!("[{spots}]")).arg("isCurved", ws::on(p, k, &skey("curved", i)).to_string())
                    .arg("preventCurveOverShooting", g.spec_on(p, k, &skey("overshoot", i))).arg("color", colour(i))
                    .arg("barWidth", format!("{:.1}", g.number(p, &skey("thickness", i), ws::num(p, k, &skey("thickness", i)))))
                    .arg("dashArray", if ws::on(p, k, &skey("dashed", i)) { "[6, 4]" } else { "null" })
                    .arg("dotData", {
                        // Dot Size set (or its ⚙): the dots' radius in the line's colour.
                        let key = skey("dot_size", i);
                        let set = ws::opt(p, k, &key);
                        if set.is_some() || p.bindings.contains_key(&key) {
                            format!("FlDotData(show: {}, getDotPainter: (spot, percent, barData, index) => FlDotCirclePainter(radius: {:.1}, color: {}, strokeWidth: 0.0))",
                                ws::on(p, k, &skey("dots", i)), g.number(p, &key, set.unwrap_or(4.0)), colour(i))
                        } else { format!("FlDotData(show: {})", ws::on(p, k, &skey("dots", i))) }
                    })
                    .arg("belowBarData", format!("BarAreaData(show: {}, color: {fill})", ws::on(p, k, &skey("fill_below", i)))).flat()
            }).collect();
            let mut data = Call::new("LineChartData");
            // Axis Bounds and Enable Tooltip (right/strips/chart).
            for (key, arg) in [("min_x", "minX"), ("max_x", "maxX"), ("min_y", "minY"), ("max_y", "maxY")] {
                if let Some(v) = ws::opt(p, k, key) { data = data.arg(arg, format!("{v:.1}")); }
            }
            if !ws::on(p, k, "tooltip") { data = data.arg("lineTouchData", "const LineTouchData(enabled: false)"); }
            else if let Some(c) = g.spec_color(p, k, "tooltip_color") { data = data.arg("lineTouchData", format!("LineTouchData(touchTooltipData: LineTouchTooltipData(getTooltipColor: (_) => {c}))")); }
            if let Some(c) = &background { data = data.arg("backgroundColor", c.clone()); }
            Call::new("LineChart").inline(data.arg("gridData", grid).arg("borderData", border).arg("titlesData", titles).arg("lineBarsData", format!("[{}]", bars.join(", "))).flat())
        }
    };
    // Show Legend: FlutterFlowChartLegendWidget's look (black border, a 10 px swatch and the Legend Name, or its variable,
    // per series drawn) over the chart's top-right corner, the box as large as its entries.
    let body = if ws::on(p, k, "legend_on") {
        let entries: Vec<Call> = (0..drawn).map(|i| {
            let key = skey("legend", i);
            // Without a Legend Name the entry reads « Legend 1 », « Legend 2 »… (53-chart/08).
            let typed = ws::text(p, k, &key).trim().to_string();
            let name = if p.bindings.contains_key(&key) { g.bound_text(p, &key, "") } else if typed.is_empty() { dart_str(&format!("Legend {}", i + 1)) } else { dart_str(&typed) };
            Call::new("Row").arg("mainAxisSize", "MainAxisSize.min").arg_list("children", vec![
                Call::new("Container").arg("width", "10.0").arg("height", "10.0").arg("color", colour(i)),
                Call::new("Padding").arg("padding", "const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0)").child_inline(legend_text(g, p, Call::new("Text").inline(name))),
            ])
        }).collect();
        let column = Call::new("Column").arg("mainAxisSize", "MainAxisSize.min").arg("crossAxisAlignment", "CrossAxisAlignment.start").arg_list("children", entries);
        // Legend Properties (53-chart/08): its size, place, background, border and padding.
        let bg = g.spec_color(p, k, "legend_bg").map(|c| format!("color: {c}, ")).unwrap_or_default();
        let mut legend = Call::new("Container");
        for (key, arg) in [("legend_w", "width"), ("legend_h", "height")] {
            if let Some(v) = ws::opt(p, k, key) { legend = legend.arg(arg, format!("{v:.1}")); }
        }
        let legend = legend.arg("padding", crate::codegen::edge(&ws::pad(p, k, "legend_padding")))
            .arg("decoration", format!("BoxDecoration({bg}borderRadius: {}, border: Border.all(color: {}, width: {:.1}))", legend_radius_code(g, p), g.spec_color(p, k, "legend_border").unwrap_or_else(|| "Colors.black".into()), ws::num(p, k, "legend_border_w")))
            .child_inline(column);
        let at = format!("const AlignmentDirectional({:.1}, {:.1})", ws::num(p, k, "legend_x"), ws::num(p, k, "legend_y"));
        Call::new("Stack").arg_list("children", vec![chart, Call::new("Align").arg("alignment", at).child_inline(legend)])
    } else {
        chart
    };
    // The Background Color fills the plot area (fl_chart's backgroundColor); a pie has none, so its box takes it.
    let box_colour = if kind == "Pie" { background.unwrap_or_else(|| "null".into()) } else { "null".into() };
    let size = |key: &str| super::place_picker::spec_dim(g, p, k, key);
    Call::new("Container").one_line().arg("width", size("w")).arg("height", size("h")).arg("color", box_colour).child_inline(body)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `Container(width:, height:, color:)`
/// (its sheet's size, always written) › fl_chart 1.0.0's chart as `code()` writes it, at rest (no animation, no
/// touch), with a legend `Stack` over it. A line or bar chart is `AxisChartScaffoldWidget` (axis_chart_scaffold_widget
/// .dart:199-323): a `Stack` of `Container(margin: titles' padding, decoration: BoxDecoration(border:
/// Border.all()))` › the chart's render box (the room left), and the side titles (`SideTitlesWidget`: the axis name in
/// its band, the labels at each interval); painted as `LineChartPainter` / `BarChartPainter` do (`drawBackground`,
/// `drawGrid`: blue-grey 0.4 lines dashed [8, 4] every `getEfficientInterval`, then the area below each line, the line
/// — cubic with `curveSmoothness` 0.35 when curved, dashed [6, 4] — and its dots, radius 4; the bars as rounded rects
/// spread evenly). A pie is `PieChartPainter`'s: sections of radius 40 from 3 o'clock, 2 apart, around the free
/// centre, each titled with its value in the `DefaultTextStyle`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Alignment, Axis, Edges, Offset, Rect};
    use crate::layout::paint::Op;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, LeafRule, MainAxisSize, StackSpec};
    use crate::layout::sketch::{self, Cap, Path, SketchPaint};
    use crate::layout::text::{ParagraphSpec, ShapedText, TextAlign};
    use crate::layout::tree::{Border, Decoration};
    use crate::layout::{build::Special, compose, reserved, style};
    use crate::widget_specs as ws;
    use std::rc::Rc;
    use std::sync::Arc;
    let p = &n.props;
    let k = n.kind;
    let (width, height) = (reserved::sheet_dim_or_default(cx, p, k, "w"), reserved::sheet_dim_or_default(cx, p, k, "h"));
    let kind = ws::text(p, k, "type");
    let color_or = |c: crate::model::ColorRef, unset: u32| if c == crate::model::ColorRef::None { unset } else { cx.color(&c) };
    const INDIGO: u32 = 0xFF3F_51B5;
    // A series' points: a list variable's values, its typed points, or the first series'.
    let list_points = |key: &str| -> Option<Vec<f64>> {
        let b = p.bindings.get(key)?;
        let v = crate::variable_sources::evaluate(b, Some(cx.project), cx.rt, cx.viewport(), cx.dark)?;
        Some(points(v.trim_start_matches('[').trim_end_matches(']')))
    };
    let raw_values = if p.spec.contains_key("values") || p.options().is_empty() { ws::text(p, k, "values") } else { p.options().join(",") };
    let first = list_points("values").unwrap_or_else(|| points(&raw_values));
    let series = |i: usize| -> Vec<f64> {
        if i == 0 {
            return first.clone();
        }
        let typed = list_points(&skey("values", i)).unwrap_or_else(|| points(&ws::text(p, k, &skey("values", i))));
        if typed.is_empty() { first.clone() } else { typed }
    };
    let colour = |i: usize| color_or(ws::color(p, k, &skey("color", i)), INDIGO);
    let drawn = if kind == "Pie" { 1 } else { series_count(p) };
    let colours: Vec<u32> = (0..drawn).map(colour).collect();
    let background = color_or(ws::color(p, k, "background"), 0);
    let bound = |key: &str| ws::opt(p, k, key).map(|v| v as f64);
    let body = if kind == "Pie" {
        // PieChartPainter: sections from 0° clockwise, `sectionsSpace` 2 cut along each edge, titles at mid-radius.
        let values = first.clone();
        let line = colour(0);
        let base = style::material_span(String::new(), style::BODY_MEDIUM, None, 400, None);
        let titles: Vec<Arc<dyn ShapedText>> = values.iter().map(|v| {
            let mut spec = ParagraphSpec::new(vec![crate::layout::text::Span { text: format!("{v}"), ..base.clone() }]);
            spec.align = TextAlign::Center;
            spec.text_scale = cx.media.text_scale;
            cx.text.shape(&spec)
        }).collect();
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let mut ops = Vec::new();
            let total: f64 = values.iter().sum();
            if values.is_empty() || total <= 0.0 {
                return ops;
            }
            let radius = 40.0;
            let center_radius = (rect.w.min(rect.h) - radius * 2.0) / 2.0;
            let c = Offset::new(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
            let space = 2.0;
            let mut start = 0.0f64;
            for (i, v) in values.iter().enumerate() {
                let sweep = v / total * 360.0;
                let colour = (line & 0x00FF_FFFF) | ((255 - (i as u32 * 30).min(200)) << 24);
                let (outer, inner) = (center_radius + radius, center_radius.max(0.0));
                let mut path = Path::new();
                let (a0, a1) = (start.to_radians(), (start + sweep).to_radians());
                if values.len() == 1 || sweep >= 360.0 {
                    path.add_circle(c, outer);
                    if inner > 0.0 {
                        path.add_circle(c, inner);
                        path.even_odd = true;
                    }
                } else {
                    // The wedge less a strip `space` wide along each of its two edges.
                    let d = space / 2.0;
                    let shift = |r: f64| if r > d { (d / r).asin() } else { std::f64::consts::FRAC_PI_2 };
                    let oval = |r: f64| Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r);
                    let (o0, o1) = (a0 + shift(outer), a1 - shift(outer));
                    if o1 > o0 {
                        path.arc_to(oval(outer), o0, o1 - o0, true);
                        if inner > d {
                            let (i0, i1) = (a0 + shift(inner), a1 - shift(inner));
                            if i1 > i0 {
                                path.arc_to(oval(inner), i1, -(i1 - i0), false);
                            } else {
                                let m = (a0 + a1) / 2.0;
                                let r = d / ((a1 - a0) / 2.0).sin();
                                path.line_to(c.x + r * m.cos(), c.y + r * m.sin());
                            }
                        } else {
                            let m = (a0 + a1) / 2.0;
                            let r = d / ((a1 - a0) / 2.0).sin().max(1e-9);
                            path.line_to(c.x + r * m.cos(), c.y + r * m.sin());
                        }
                        path.close();
                    }
                }
                ops.push(sketch::path(path, SketchPaint::fill(colour)));
                start += sweep;
            }
            // Titles over every section, at `centerRadius + radius × 0.5` along each section's middle.
            let mut start = 0.0f64;
            for (i, v) in values.iter().enumerate() {
                let sweep = v / total * 360.0;
                let m = (start + sweep / 2.0).to_radians();
                let at = Offset::new(c.x + (center_radius + radius * 0.5) * m.cos(), c.y + (center_radius + radius * 0.5) * m.sin());
                // TextPainter.layout(): the title's own width.
                let lines = titles[i].layout(titles[i].max_intrinsic_width());
                ops.push(Op::Text { origin: Offset::new(at.x - lines.longest_line() / 2.0, at.y - lines.height() / 2.0), lines });
                start += sweep;
            }
            ops
        });
        let pie = compose::leaf(&mut cx.tree, LeafRule::Biggest);
        cx.special.insert(pie, Special::Sketch(painter));
        pie
    } else {
        let bar = kind == "Bar";
        let all: Vec<Vec<f64>> = (0..drawn).map(series).collect();
        // The axes' extent: a line's spots (x the index), a bar's rods from 0; Axis Bounds when set.
        let ys = all.iter().flatten().copied();
        let (mut min_y, mut max_y) = ys.clone().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        if bar {
            min_y = min_y.min(0.0);
            max_y = max_y.max(0.0);
        }
        if !min_y.is_finite() {
            (min_y, max_y) = (0.0, 0.0);
        }
        let longest = all.iter().map(Vec::len).max().unwrap_or(0);
        let (mut min_x, mut max_x) = (0.0, (longest.max(1) - 1) as f64);
        if !bar {
            min_x = bound("min_x").unwrap_or(min_x);
            max_x = bound("max_x").unwrap_or(max_x);
        }
        min_y = bound("min_y").unwrap_or(min_y);
        max_y = bound("max_y").unwrap_or(max_y);
        let grid = ws::on(p, k, "grid");
        struct Line {
            spots: Vec<f64>,
            colour: u32,
            width: f64,
            curved: bool,
            overshoot: bool,
            dashed: bool,
            dots: bool,
            dot: f64,
            below: Option<u32>,
        }
        let lines: Vec<Line> = (0..drawn).map(|i| Line {
            spots: all[i].clone(),
            colour: colour(i),
            width: ws::num(p, k, &skey("thickness", i)) as f64,
            curved: ws::on(p, k, &skey("curved", i)),
            overshoot: ws::on(p, k, &skey("overshoot", i)),
            dashed: ws::on(p, k, &skey("dashed", i)),
            dots: ws::on(p, k, &skey("dots", i)),
            dot: ws::opt(p, k, &skey("dot_size", i)).map(f64::from).unwrap_or(4.0),
            below: ws::on(p, k, &skey("fill_below", i)).then(|| color_or(ws::color(p, k, &skey("fill", i)), 0)),
        }).collect();
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let mut ops = Vec::new();
            if background >> 24 != 0 {
                ops.push(sketch::rect(rect, background));
            }
            let px = |x: f64| if max_x - min_x == 0.0 { rect.x } else { rect.x + (x - min_x) / (max_x - min_x) * rect.w };
            let py = |y: f64| if max_y - min_y == 0.0 { rect.y + rect.h } else { rect.y + rect.h - (y - min_y) / (max_y - min_y) * rect.h };
            if grid {
                let grid_paint = || SketchPaint::stroke(0xFF60_7D8B, 0.4, Cap::Butt).with_dash(Some(vec![8.0, 4.0]));
                if !bar {
                    for x in axis_values(min_x, max_x, efficient_interval(rect.w, max_x - min_x), false) {
                        ops.push(sketch::line(Offset::new(px(x), rect.y), Offset::new(px(x), rect.y + rect.h), grid_paint()));
                    }
                }
                for y in axis_values(min_y, max_y, efficient_interval(rect.h, max_y - min_y), false) {
                    ops.push(sketch::line(Offset::new(rect.x, py(y)), Offset::new(rect.x + rect.w, py(y)), grid_paint()));
                }
            }
            if bar {
                // calculateGroupsX (spaceEvenly) and drawBars: rods 2 apart in a group, rounded by half their width.
                let widths: Vec<f64> = lines.iter().map(|l| (l.width * 6.0).max(4.0)).collect();
                let groups: Vec<Vec<usize>> = (0..longest).map(|x| (0..lines.len()).filter(|i| lines[*i].spots.get(x).is_some()).collect()).collect();
                let group_w = |g: &[usize]| g.iter().map(|i| widths[*i]).sum::<f64>() + 2.0 * (g.len().max(1) - 1) as f64;
                let sum: f64 = groups.iter().map(|g| group_w(g)).sum();
                let each = (rect.w - sum) / (groups.len() + 1) as f64;
                let mut x = 0.0;
                for (gx, g) in groups.iter().enumerate() {
                    let gw = group_w(g);
                    x += each;
                    let mut left = rect.x + x;
                    for &i in g {
                        let w = widths[i];
                        let v = lines[i].spots[gx];
                        let r = w / 2.0;
                        let (top, bottom) = if v >= 0.0 {
                            let bottom = py(min_y.max(0.0));
                            ((py(v)).min(bottom - 2.0 * r), bottom)
                        } else {
                            let top = py(max_y.min(0.0));
                            (top, py(v).max(top + 2.0 * r))
                        };
                        let mut path = Path::new();
                        path.add_rrect(Rect::new(left, top, w, bottom - top), [r; 4]);
                        if v != 0.0 {
                            ops.push(sketch::path(path, SketchPaint::fill(lines[i].colour)));
                        }
                        left += w + 2.0;
                    }
                    x += gw;
                }
                return ops;
            }
            for l in &lines {
                if l.spots.is_empty() {
                    continue;
                }
                // generateNormalBarPath.
                let pts: Vec<Offset> = l.spots.iter().enumerate().map(|(x, y)| Offset::new(px(x as f64), py(*y))).collect();
                let mut path = Path::new();
                path.move_to(pts[0].x, pts[0].y);
                if pts.len() == 1 {
                    path.line_to(pts[0].x, pts[0].y);
                }
                let mut temp = Offset::ZERO;
                for i in 1..pts.len() {
                    let (current, previous, next) = (pts[i], pts[i - 1], pts[(i + 1).min(pts.len() - 1)]);
                    let c1 = previous.plus(temp);
                    let smooth = if l.curved { 0.35 } else { 0.0 };
                    temp = Offset::new((next.x - previous.x) / 2.0 * smooth, (next.y - previous.y) / 2.0 * smooth);
                    if l.overshoot {
                        if next.y - current.y <= 10.0 || current.y - previous.y <= 10.0 {
                            temp = Offset::new(temp.x, 0.0);
                        }
                        if next.x - current.x <= 10.0 || current.x - previous.x <= 10.0 {
                            temp = Offset::new(0.0, temp.y);
                        }
                    }
                    let c2 = Offset::new(current.x - temp.x, current.y - temp.y);
                    path.cubic_to(c1.x, c1.y, c2.x, c2.y, current.x, current.y);
                }
                if let Some(fill) = l.below {
                    let mut area = path.clone();
                    let last = pts[pts.len() - 1];
                    area.line_to(last.x, rect.y + rect.h).line_to(pts[0].x, rect.y + rect.h).line_to(pts[0].x, pts[0].y).close();
                    ops.push(sketch::path(area, SketchPaint::fill(fill)));
                }
                if l.width > 0.0 {
                    let dash = l.dashed.then(|| vec![6.0, 4.0]);
                    ops.push(sketch::path(path, SketchPaint::stroke(l.colour, l.width, Cap::Butt).with_dash(dash)));
                }
                if l.dots {
                    for p in &pts {
                        let mut dot = Path::new();
                        dot.add_circle(*p, l.dot);
                        ops.push(sketch::path(dot, SketchPaint::fill(l.colour)));
                    }
                }
            }
            ops
        });
        let chart = compose::leaf(&mut cx.tree, LeafRule::Biggest);
        cx.special.insert(chart, Special::Sketch(painter));
        // The titles: each side shown (`SideTitlesWidget`) is `Align(centerLeft | bottomCenter) › Flex(min)` of its axis
        // name (`SizedBox(axisNameSize across the whole side) › Center › RotatedBox(3 on the left)`) and its labels
        // (`Container(reservedSize, margin: the other bands)` › `SideTitlesFlex`: `meta.formattedValue` centred on each
        // value of the interval); the chart keeps the room left (`Container(margin: allSidesPadding)`).
        struct Side {
            name: Option<(crate::layout::BoxId, f64)>,
            labels: Option<(f64, f64)>,
        }
        let g = crate::codegen::Gen::new(cx.project);
        let side = |cx: &mut crate::layout::BuildCx, a: &str| -> Side {
            let key = |s: &str| format!("{a}_{s}");
            let call = crate::layout::forms::Dart::parse(&axis_code(&g, p, a).flat()).unwrap_or_default();
            let name = call.get("axisNameWidget").and_then(crate::layout::forms::Dart::parse).map(|t| {
                let span = style::dart_span(cx, t.get("style").unwrap_or(""), ws::text(p, k, &key("title")).trim().to_string(), style::BODY_MEDIUM);
                let text = reserved::span_text(cx, span, TextAlign::Start, None);
                (text, call.num("axisNameSize").unwrap_or(16.0))
            });
            let labels = call.call("sideTitles").filter(|t| t.flag("showTitles") == Some(true)).map(|t| (t.num("reservedSize").unwrap_or(22.0), t.num("interval").unwrap_or(0.0)));
            Side { name, labels }
        };
        let (bottom, left) = (side(cx, "x"), side(cx, "y"));
        let band = |s: &Side| s.name.map_or(0.0, |n| n.1) + s.labels.map_or(0.0, |l| l.0);
        let (bottom_band, left_band) = (band(&bottom), band(&left));
        let border = ws::on(p, k, "border");
        let decoration = border.then(|| Decoration { border: Some(Border::all(1.0, 0xFF00_0000)), ..Decoration::default() });
        let framed = compose::container(&mut cx.tree, compose::ContainerSpec {
            margin: Some(Edges::ltrb(left_band, 0.0, 0.0, bottom_band)),
            decoration,
            child: Some(chart),
            ..Default::default()
        });
        let mut layers = vec![framed];
        let inset = if border { 1.0 } else { 0.0 };
        let label_style = |cx: &crate::layout::BuildCx, a: &str| {
            let call = crate::layout::forms::Dart::parse(&axis_code(&g, p, a).flat()).unwrap_or_default();
            let text = call.call("sideTitles").and_then(|t| t.get("getTitlesWidget").map(str::to_string)).unwrap_or_default();
            let style_code = text.split_once("=> ").and_then(|(_, t)| crate::layout::forms::Dart::parse(t)).and_then(|t| t.get("style").map(str::to_string)).unwrap_or_default();
            style::dart_span(cx, &style_code, String::new(), style::BODY_MEDIUM)
        };
        for (a, s, horizontal) in [("x", &bottom, true), ("y", &left, false)] {
            if s.name.is_none() && s.labels.is_none() {
                continue;
            }
            let mut kids = Vec::new();
            if let Some((reserved_size, interval)) = s.labels {
                // The values from the axis's minimum to its maximum, both included, the formatted text of each.
                let (min, max) = if horizontal { (min_x, max_x) } else { (min_y, max_y) };
                let view = if horizontal { width - left_band } else { height - bottom_band };
                let interval = if interval > 0.0 { interval } else { efficient_interval(view, max - min) };
                let base = label_style(cx, a);
                let values: Vec<(f64, Arc<dyn ShapedText>)> = axis_values(min, max, interval, true).into_iter().map(|v| {
                    let mut spec = ParagraphSpec::new(vec![crate::layout::text::Span { text: format_number(min, max, v), ..base.clone() }]);
                    spec.text_scale = cx.media.text_scale;
                    (v, cx.text.shape(&spec))
                }).collect();
                let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
                    let mut ops = Vec::new();
                    for (v, shaped) in &values {
                        let lines = shaped.layout(f64::INFINITY);
                        let (w, h) = (lines.max_intrinsic_line_extent(), lines.height());
                        let at = if horizontal {
                            let x = if max - min == 0.0 { rect.x + inset } else { rect.x + inset + (v - min) / (max - min) * (rect.w - 2.0 * inset) };
                            Offset::new(x - w / 2.0, rect.y)
                        } else {
                            let y = if max - min == 0.0 { rect.bottom() - inset } else { rect.bottom() - inset - (v - min) / (max - min) * (rect.h - 2.0 * inset) };
                            Offset::new(rect.x, y - h / 2.0)
                        };
                        ops.push(Op::Text { origin: at, lines });
                    }
                    ops
                });
                let strip = compose::leaf(&mut cx.tree, LeafRule::Biggest);
                cx.special.insert(strip, Special::Sketch(painter));
                let margin = if horizontal { Edges::ltrb(left_band, 0.0, 0.0, 0.0) } else { Edges::ltrb(0.0, 0.0, 0.0, bottom_band) };
                let (w, h) = if horizontal { (Some(f64::INFINITY), Some(reserved_size)) } else { (Some(reserved_size), Some(f64::INFINITY)) };
                kids.push(compose::container(&mut cx.tree, compose::ContainerSpec { width: w, height: h, margin: Some(margin), child: Some(strip), ..Default::default() }));
            }
            if let Some((text, size)) = s.name {
                let turned = if horizontal { text } else { compose::rotated_box(&mut cx.tree, 3, Some(text)) };
                let centered = compose::center(&mut cx.tree, Some(turned));
                let (w, h) = if horizontal { (Some(f64::INFINITY), Some(size)) } else { (Some(size), Some(f64::INFINITY)) };
                let name = compose::sized_box(&mut cx.tree, w, h, Some(centered));
                // The left side's name comes first, the bottom side's last.
                if horizontal { kids.push(name) } else { kids.insert(0, name) }
            }
            let flex = FlexSpec { direction: if horizontal { Axis::Vertical } else { Axis::Horizontal }, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
            let flex = compose::flex(&mut cx.tree, flex, &kids);
            layers.push(compose::align(&mut cx.tree, if horizontal { Alignment::BOTTOM_CENTER } else { Alignment::CENTER_LEFT }, Some(flex)));
        }
        compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &layers)
    };
    // Show Legend, as the export writes it: `Align(Legend Alignment) › Container(Width, Height, Padding, its background,
    // radius and border) › Column(min, start)` of the series' rows (53-chart/08: 100 × 50 at the bottom right).
    let body = if ws::on(p, k, "legend_on") {
        let g = crate::codegen::Gen::new(cx.project);
        let mut rows = Vec::new();
        for i in 0..drawn {
            let swatch = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(10.0), height: Some(10.0), color: Some(colours[i]), ..Default::default() });
            let name = ws::text(p, k, &skey("legend", i)).trim().to_string();
            let name = if name.is_empty() { format!("Legend {}", i + 1) } else { name };
            // In its style as the export writes it (the theme's Body Medium unset).
            let code = legend_text(&g, p, Call::new("Text").inline("''".to_string())).flat();
            let style_code = crate::layout::forms::Dart::parse(&code).and_then(|t| t.get("style").map(str::to_string)).unwrap_or_default();
            let span = style::dart_span(cx, &style_code, name, style::BODY_MEDIUM);
            let text = reserved::span_text(cx, span, TextAlign::Start, None);
            let text = compose::padding(&mut cx.tree, Edges::ltrb(5.0, 0.0, 0.0, 0.0), Some(text));
            rows.push(compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, &[swatch, text]));
        }
        let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::default() }, &rows);
        let fill = ws::color(p, k, "legend_bg");
        let fill = (fill != crate::model::ColorRef::None).then(|| cx.color(&fill));
        let edge = ws::color(p, k, "legend_border");
        let edge = if edge == crate::model::ColorRef::None { 0xFF00_0000 } else { cx.color(&edge) };
        // Top left, top right, bottom right, bottom left (the panel's corners: tl, tr, bl, br).
        let c = legend_corners(p).map(f64::from);
        let pad = ws::pad(p, k, "legend_padding");
        let frame = Decoration { color: fill, border: Some(Border::all(ws::num(p, k, "legend_border_w") as f64, edge)), border_radius: c.iter().any(|v| *v > 0.0).then_some([c[0], c[1], c[3], c[2]]), ..Decoration::default() };
        let side = |key: &str| ws::opt(p, k, key).map(f64::from);
        let legend = compose::container(&mut cx.tree, compose::ContainerSpec { width: side("legend_w"), height: side("legend_h"),
            padding: Some(Edges::ltrb(pad[0] as f64, pad[1] as f64, pad[2] as f64, pad[3] as f64)), decoration: Some(frame), child: Some(column), ..Default::default() });
        let at = Alignment { x: ws::num(p, k, "legend_x") as f64, y: ws::num(p, k, "legend_y") as f64 };
        let legend = compose::align(&mut cx.tree, at, Some(legend));
        compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &[body, legend])
    } else {
        body
    };
    let box_colour = if kind == "Pie" && background >> 24 != 0 { Some(background) } else { None };
    compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(width), height: Some(height), color: box_colour, child: Some(body), ..Default::default() })
}

/// `Utils.formatNumber(axisMin, axisMax, axisValue)` (`meta.formattedValue`): K, M, B past a thousand, else the
/// fraction digits of the axis's span, without a trailing `.0`.
fn format_number(min: f64, max: f64, value: f64) -> String {
    let negative = value < 0.0;
    let v = value.abs();
    let (mut s, symbol) = if v >= 1e9 {
        (format!("{:.1}", v / 1e9), "B")
    } else if v >= 1e6 {
        (format!("{:.1}", v / 1e6), "M")
    } else if v >= 1e3 {
        (format!("{:.1}", v / 1e3), "K")
    } else {
        let diff = (min - max).abs();
        let digits = if diff >= 1.0 { 1 } else { (1..=10).find(|d| diff >= 10f64.powi(-*d)).map_or(1, |d| d as usize + 1) };
        (format!("{v:.digits$}"), "")
    };
    if s.ends_with(".0") {
        s.truncate(s.len() - 2);
    }
    format!("{}{s}{symbol}", if negative { "-" } else { "" })
}

/// `Utils.getEfficientInterval(axisViewSize, diffInAxis)` (40 px a step, rounded to 1, 2, 5 or 10 × 10ⁿ).
fn efficient_interval(view: f64, diff: f64) -> f64 {
    let allowed = ((view / 40.0).floor() as i64).max(1);
    if diff == 0.0 {
        return 1.0;
    }
    let accurate = diff / allowed as f64;
    if allowed <= 2 {
        return accurate;
    }
    round_interval(accurate)
}

fn round_interval(input: f64) -> f64 {
    if input < 1.0 {
        if input < 0.000001 {
            return input;
        }
        // _roundIntervalBelowOne: two significant digits, then rounded as above one.
        let digits = (-input.log10()).floor() as i32 + 2;
        let pow = 10f64.powi(digits);
        return round_interval((input * pow).max(1.0)) / pow;
    }
    let decimals = (input.trunc() as i64).to_string().len() as i32 - 1;
    let mut v = input / 10f64.powi(decimals);
    if v >= 10.0 {
        v = v.round() / 10.0;
    }
    let p = 10f64.powi(decimals);
    if v >= 7.6 {
        10.0 * p
    } else if v >= 2.6 {
        5.0 * p
    } else if v >= 1.6 {
        2.0 * p
    } else {
        p
    }
}

/// `AxisChartHelper.iterateThroughAxis(min, max, minIncluded: included, maxIncluded: included, baseLine: 0, interval)`.
fn axis_values(min: f64, max: f64, interval: f64, included: bool) -> Vec<f64> {
    let mut out = Vec::new();
    if !(interval > 0.0) || !min.is_finite() || !max.is_finite() {
        return out;
    }
    let diff = -min;
    let m = diff.rem_euclid(interval);
    let initial = if (max - min).abs() <= m || m == 0.0 { min } else { min + m };
    let mut seek = initial;
    let first_is_min = seek == min;
    if !included && first_is_min {
        seek += interval;
    }
    let count = ((max - min) / interval).trunc();
    let last = initial + count * interval;
    let last_is_max = last == max;
    let end = if !included && last_is_max { max - interval } else { max };
    let epsilon = interval / 100000.0;
    if included && !first_is_min {
        out.push(min);
    }
    while seek <= end + epsilon && out.len() < 10_000 {
        out.push(seek);
        seek += interval;
    }
    if included && !last_is_max {
        out.push(max);
    }
    out
}

pub fn unwritten(n: &crate::model::Node, setting: &str) -> Option<&'static str> {
    let kind = n.props.spec.get("type").map(String::as_str).unwrap_or("Line");
    let other = [("chart.lineChart.", "Line"), ("chart.barChart.", "Bar"), ("chart.pieChart.", "Pie")].iter()
        .any(|(prefix, k)| setting.starts_with(prefix) && *k != kind);
    other.then_some("the chart is of another type (chartType): this type's options aren't written")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Chart).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["chartType"]["choices"], &props["moreSeries"]["type"], &props["values"]["bindable"], &props["chartWidth"]["bindable"], &props["xAxisTitleFontWeight"]["choices"][6]),
            (&json!(["line", "bar", "pie"]), &json!("object"), &json!("values"), &json!("w"), &json!("w700")));
    }

    fn chart_code(p: &Project) -> String {
        let page = crate::codegen::widgets_page_file(p, &p.pages[0]).text;
        page.lines().find(|l| l.trim_start().starts_with("Container(width:")).unwrap_or_default().trim().to_string()
    }

    /// The agent's type, series (the first one's props, `seriesCount` and `moreSeries`), size, legend, styling, bounds and
    /// axes reach the fl_chart code; null gives the rows' defaults back; a wrong series entry is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Charts");
        let chart = Node::new(Kind::Chart);
        let id = chart.id;
        p.pages[0].root.children.push(chart);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "values": "1, 2", "legendName": "A", "lineColor": "#123456", "barWidth": 3, "isCurved": false, "preventCurveOverShooting": true,
            "dashed": true, "showDots": true, "fillBelowLine": false, "belowBarColor": "Tertiary", "seriesCount": 2,
            "moreSeries": [{ "values": "5, 6", "legendName": "B", "lineColor": "Secondary", "isCurved": false, "fillBelowLine": true, "belowBarColor": "#00FF00" }],
            "chartWidth": "80%", "chartHeight": "inf", "showLegend": true, "backgroundColor": null, "showGrid": true, "showBorder": true, "enableTooltip": true,
            "minX": 0, "maxY": 10.5, "xAxisTitle": "Month", "xAxisTitleFontWeight": "w700", "xAxisTitleFontSize": 16, "xAxisTitleTextAlign": "end",
            "xAxisTitleOverflow": "ellipsis", "xAxisTitleShadows": "1,1,2", "yAxisShowTitles": true, "yAxisInterval": 5, "yAxisReservedSize": 40,
            "yAxisLabelColor": "Primary", "yAxisLabelStyle": "Label Small" })).unwrap();
        assert_eq!(chart_code(&p), "Container(width: MediaQuery.sizeOf(context).width * 0.80, height: double.infinity, color: null, child: Stack(children: [\
            LineChart(LineChartData(minX: 0.0, maxY: 10.5, backgroundColor: context.appColors.secondaryBackground, gridData: FlGridData(show: true), \
            borderData: FlBorderData(show: true, border: Border.all(color: context.appColors.secondaryText, width: 1.0)), titlesData: FlTitlesData(bottomTitles: AxisTitles(axisNameWidget: Text('Month', style: \
            context.appTextStyles.bodyMedium.override(fontSize: 16.0, fontWeight: FontWeight.w700, shadows: [Shadow(color: Color(0x40000000), offset: \
            Offset(1.0, 1.0), blurRadius: 2.0)]), textAlign: TextAlign.end, overflow: TextOverflow.ellipsis), axisNameSize: 28.0, sideTitles: const \
            SideTitles(showTitles: false)), leftTitles: AxisTitles(sideTitles: SideTitles(showTitles: true, interval: 5.0, reservedSize: 40.0, getTitlesWidget: \
            (value, meta) => Text(meta.formattedValue, style: context.appTextStyles.labelSmall.override(color: context.appColors.primary)))), \
            topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false))), \
            lineBarsData: [LineChartBarData(spots: [FlSpot(0, 1.00), FlSpot(1, 2.00)], isCurved: false, preventCurveOverShooting: true, color: Color(0xFF123456), \
            barWidth: 3.0, dashArray: [6, 4], dotData: FlDotData(show: true), belowBarData: BarAreaData(show: false, color: context.appColors.tertiary)), \
            LineChartBarData(spots: [FlSpot(0, 5.00), FlSpot(1, 6.00)], isCurved: false, preventCurveOverShooting: false, color: context.appColors.secondary, \
            barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: Color(0xFF00FF00)))])), \
            Align(alignment: const AlignmentDirectional(1.0, 1.0), child: Container(width: 100.0, height: 50.0, padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), \
            decoration: BoxDecoration(borderRadius: BorderRadius.circular(0.0), border: Border.all(color: Color(0xFF000000), width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: \
            CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: Color(0xFF123456)), Padding(padding: const \
            EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('A', style: context.appTextStyles.bodyMedium))]), Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: \
            context.appColors.secondary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('B', style: context.appTextStyles.bodyMedium))])])))])),");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["moreSeries"], &view["props"]["chartWidth"], &view["props"]["seriesCount"]),
            (&json!([{ "values": "5, 6", "legendName": "B", "lineColor": "Secondary", "isCurved": false, "fillBelowLine": true, "belowBarColor": "#00FF00" }]), &json!("80%"), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        // A bar chart from a pie's settings, then everything back to the rows' defaults.
        set(&mut p, json!({ "chartType": "bar", "showLegend": null, "chartWidth": 200, "chartHeight": null, "backgroundColor": "" })).unwrap();
        assert!(chart_code(&p).starts_with("Container(width: 200.0, height: 230.0, color: null, child: BarChart(BarChartData(maxY: 10.5, gridData: FlGridData(show: true), \
            borderData: FlBorderData(show: true, border: Border.all(color: context.appColors.secondaryText, width: 1.0)), titlesData: FlTitlesData(bottomTitles: AxisTitles(axisNameWidget: Text('Month',"), "{}", chart_code(&p));
        let names: serde_json::Map<String, Value> = super::SPEC.props.iter().map(|prop| (prop.name.to_string(), Value::Null)).collect();
        set(&mut p, Value::Object(names)).unwrap();
        assert!(p.pages[0].root.find(id).unwrap().props.spec.is_empty());
        assert_eq!(chart_code(&p), "Container(width: 370.0, height: 230.0, color: null, child: LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), \
            backgroundColor: context.appColors.secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const \
            FlTitlesData(show: false), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 2.00), FlSpot(1, 3.60), FlSpot(2, 0.00), FlSpot(3, 4.10), FlSpot(4, 6.10), \
            FlSpot(5, 6.60), FlSpot(6, 9.20), FlSpot(7, 10.00), FlSpot(8, 7.10), FlSpot(9, 3.40)], isCurved: true, preventCurveOverShooting: false, color: context.appColors.primary, barWidth: 2.0, dashArray: null, dotData: \
            FlDotData(show: false), belowBarData: BarAreaData(show: true, color: context.appColors.accent1))]))),");
        let e = set(&mut p, json!({ "moreSeries": [{ "color": "Primary" }] })).unwrap_err();
        assert!(e.contains("\"moreSeries\" has no \"color\" (series 2)"), "{e}");
        let e = set(&mut p, json!({ "moreSeries": [{ "isCurved": 3 }] })).unwrap_err();
        assert!(e.contains("\"moreSeries[0].isCurved\" can't be 3"), "{e}");
        let e = set(&mut p, json!({ "chartType": "area" })).unwrap_err();
        assert!(e.contains("\"chartType\" is one of line, bar, pie"), "{e}");
    }

    fn bind(n: &mut Node, key: &str, name: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap());
    }

    /// Every ⚙ of the rows reaches the chart (size, thickness, legend name, overshooting, grid, axis names, font sizes,
    /// interval, reserved size); Font Family and the labels' Text Align too; emptied numbers fall back (row default,
    /// style, fl_chart) instead of 0.
    #[test]
    fn variables_families_and_emptied_numbers_are_exported() {
        use crate::model::{VarType, Variable};
        let mut p = Project::blank("Charts");
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("name", VarType::String, "Sales"));
        let mut chart = Node::new(Kind::Chart);
        for (key, name) in [("w", "value"), ("thickness", "value"), ("legend", "name"), ("overshoot", "flag"), ("grid", "flag"), ("x_title", "name"), ("x_title_size", "value"),
            ("y_interval", "value"), ("y_reserved", "value"), ("y_label_size", "value")] { bind(&mut chart, key, name); }
        for (key, value) in [("h", ""), ("legend_on", "true"), ("y_labels", "true"), ("x_title_family", "Primary Family"), ("y_label_align", "Center")] {
            chart.props.spec.insert(key.into(), value.into());
        }
        let mut emptied = Node::new(Kind::Chart);
        for (key, value) in [("w", ""), ("x_title", "Month"), ("x_title_size", ""), ("x_labels", "true"), ("x_interval", ""), ("x_label_size", "")] {
            emptied.props.spec.insert(key.into(), value.into());
        }
        p.pages[0].root.children.extend([chart, emptied]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let heading = p.theme.heading_font.clone();
        assert!(code.contains("Container(width: (appValue).toDouble(), height: 230.0, color: null, child: Stack(children: [LineChart(LineChartData("), "{code}");
        assert!(code.contains("gridData: FlGridData(show: flag),") && code.contains("preventCurveOverShooting: flag,")
            && code.contains("barWidth: (appValue).toDouble(),") && code.contains("child: Text(name, style: context.appTextStyles.bodyMedium))"), "{code}");
        assert!(code.contains(&format!("axisNameWidget: Text(name, style: context.appTextStyles.bodyMedium.override(fontSize: (appValue).toDouble(), \
            fontFamily: '{heading}')), axisNameSize: (appValue).toDouble() + 12.0,")), "{code}");
        assert!(code.contains("SideTitles(showTitles: true, interval: (appValue).toDouble(), reservedSize: (appValue).toDouble(), getTitlesWidget: (value, meta) => \
            Text(meta.formattedValue, style: context.appTextStyles.bodyMedium.override(fontSize: (appValue).toDouble()), textAlign: TextAlign.center))"), "{code}");
        assert!(code.contains("Container(width: 370.0, height: 230.0, color: null, child: LineChart("), "{code}");
        let size = p.theme.style("Body Medium").size + 12.0;
        assert!(code.contains(&format!("axisNameWidget: Text('Month', style: context.appTextStyles.bodyMedium.override()), axisNameSize: {size:.1}, sideTitles: \
            SideTitles(showTitles: true, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: context.appTextStyles.bodyMedium.override()))),")), "{code}");
    }

    /// A bar chart draws a rod per series at each point, with its bounds and Enable Tooltip; a pie labels its slices and
    /// its legend names the series it draws; the legend's box fits its entries.
    #[test]
    fn bars_and_pies_draw_what_the_panel_shows() {
        let mut p = Project::blank("Charts");
        let mut bar = Node::new(Kind::Chart);
        for (key, value) in [("type", "Bar"), ("values", "1, 2"), ("series", "2"), ("values@1", "3, 4, 5"), ("color@1", "#00FF00"), ("max_y", "9"), ("tooltip", "true")] {
            bar.props.spec.insert(key.into(), value.into());
        }
        let mut pie = Node::new(Kind::Chart);
        for (key, value) in [("type", "Pie"), ("values", "1, 2.5"), ("series", "2"), ("legend_on", "true"), ("legend", "A"), ("legend@1", "B")] { pie.props.spec.insert(key.into(), value.into()); }
        p.pages[0].root.children.extend([bar, pie]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarChart(BarChartData(maxY: 9.0, backgroundColor: context.appColors.secondaryBackground, gridData: FlGridData(show: false), \
            borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 1.00, \
            color: context.appColors.primary, width: 12.0), BarChartRodData(toY: 3.00, color: Color(0xFF00FF00), width: 12.0)]), BarChartGroupData(x: 1, barRods: \
            [BarChartRodData(toY: 2.00, color: context.appColors.primary, width: 12.0), BarChartRodData(toY: 4.00, color: Color(0xFF00FF00), width: 12.0)]), \
            BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 5.00, color: Color(0xFF00FF00), width: 12.0)])]))"), "{code}");
        assert!(code.contains("PieChart(PieChartData(pieTouchData: PieTouchData(enabled: false), sections: [PieChartSectionData(value: 1.00, color: \
            context.appColors.primary.withAlpha(255), title: '1'), PieChartSectionData(value: 2.50, color: context.appColors.primary.withAlpha(225), \
            title: '2.5')])), Align(alignment: const AlignmentDirectional(1.0, 1.0), child: Container(width: 100.0, height: 50.0, padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), \
            decoration: BoxDecoration(borderRadius: BorderRadius.circular(0.0), border: Border.all(color: Color(0xFF000000), width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: \
            MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: context.appColors.primary), Padding(padding: const \
            EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('A', style: context.appTextStyles.bodyMedium))])])))])),"), "{code}");
    }

    /// Deleting a series moves the later series' variables up with their settings; an old chart's type (its hint) is the
    /// one the panel shows and the export draws.
    #[test]
    fn deleting_a_series_moves_its_variables_and_an_old_type_shows() {
        let mut chart = Node::new(Kind::Chart);
        chart.props.spec.insert("series".into(), "3".into());
        chart.props.spec.insert("legend@2".into(), "Third".into());
        bind(&mut chart, "values@1", "second");
        bind(&mut chart, "values@2", "third");
        bind(&mut chart, "color@2", "tint");
        let keys: Vec<&'static str> = super::SERIES.iter().map(|(base, _, _)| *base).collect();
        let mut bindings = std::mem::take(&mut chart.props.bindings);
        super::remove_series(&mut chart.props, &mut bindings, &keys, 1, 3);
        let names: Vec<(&str, &str)> = bindings.iter().map(|(k, b)| (k.as_str(), b.name.as_str())).collect();
        assert_eq!(names, [("color@1", "tint"), ("values@1", "third")]);
        assert_eq!((chart.props.spec.get("legend@1").map(String::as_str), chart.props.spec.get("series").map(String::as_str)), (Some("Third"), Some("2")));
        let mut old = Node::new(Kind::Chart);
        *old.props.hint_mut() = "Pie".into();
        assert_eq!(crate::widget_specs::text(&old.props, Kind::Chart, "type"), "Pie");
        *old.props.hint_mut() = "Area".into();
        assert_eq!(crate::widget_specs::text(&old.props, Kind::Chart, "type"), "Line");
    }
}
