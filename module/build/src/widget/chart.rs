use crate::export::codegen::{Gen, dart_str, style};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, VarType, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use serde_json::{Map, Value};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, set_spec_value, spec_prop, spec_size_prop, spec_value};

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
    rules: |_, n| if chart_unsourced(n) { vec![(2, "Widget Configuration: Chart data source is not set.".into())] } else { vec![] },
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e97a}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Prevent overshooting", "Show Grid"],
    plain_half: &["x_interval", "x_reserved", "y_interval", "y_reserved"],
    plain_icon_titles: false,
    unwritten: super::chart::unwritten,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 370.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 230.0;
    *p.options_mut() = ["2", "3.6", "0", "4.1", "6.1", "6.6", "9.2", "10", "7.1", "3.4"].iter().map(|v| v.to_string()).collect();
    *p.color_mut() = ColorRef::theme("Primary");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.radius_mut() = 12.0;
}

const WEIGHT_LABELS: &[&str] = &["100 - Thin", "200 - Extra Light", "300 - Light", "400 - Normal", "500 - Medium", "600 - Semi Bold", "700 - Bold", "800 - Extra Bold", "900 - Black"];

const OVERFLOW_LABELS: &[&str] = &["Unspecified", "Clip", "Ellipsis", "Fade", "Visible"];

const ALIGN4: &[(char, &str)] = &[('\u{e185}', "Left"), ('\u{e182}', "Center"), ('\u{e183}', "Right"), ('\u{e184}', "Justify")];

const FAMILY_LABELS: &[&str] = &["Secondary Family", "Primary Family"];

const fn q(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 4, when: "" } }

pub(crate) static ROWS: &[R] = &[
    r("Chart Type", "type", F::Choice(&["Line", "Bar", "Pie"], "Line")),
    head("Chart Data"),
    r("Data Source", "values", F::Text("")),
    r("Legend Name", "legend", F::Text("")),
    head("Line Properties"),
    h("Line Color", "color", F::Color("Primary")), h("Line Thickness", "thickness", F::Num(2.0)),
    r("Curved Lines", "curved", F::Switch(true)),
    r("Prevent overshooting", "overshoot", F::Switch(false)).when("curved"),
    r("Dashed Line", "dashed", F::Switch(false)),
    r("Show Dots", "dots", F::Switch(false)),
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
    h("Border Color", "border_color", F::Color("Secondary Text")).when("border"), h("Border Width", "border_width", F::Num(1.0)).when("border"),
    r("Enable Tooltip", "tooltip", F::Switch(false)),
    R { cols: 1, ..h("Tooltip Background Color", "tooltip_color", F::Color("")) }.when("tooltip"),
    r("Axis Bounds", "", F::Note),
    q("Min X", "min_x", F::Opt), q("Min Y", "min_y", F::Opt), q("Max X", "max_x", F::Opt), q("Max Y", "max_y", F::Opt),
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
    head("Legend Properties"),
    h("Width", "legend_w", F::Num(100.0)), h("Height", "legend_h", F::Num(50.0)),
    h("X", "legend_x", F::Num(1.0)), h("Y", "legend_y", F::Num(1.0)),
    R { cols: 1, ..h("Background Color", "legend_bg", F::Color("")) },
    h("Border Color", "legend_border", F::Color("#000000ff")), h("Border Width", "legend_border_w", F::Num(1.0)),
    r("Border Radius", "legend_radius", F::Num(0.0)),
    r("Top Left", "legend_radius_tl", F::Opt), r("Top Right", "legend_radius_tr", F::Opt),
    r("Bottom Left", "legend_radius_bl", F::Opt), r("Bottom Right", "legend_radius_br", F::Opt),
    r("Padding", "legend_padding", F::Pad(5.0, 0.0, 5.0, 0.0)),
    head("Legend Text Properties"),
    r("Theme Text Style", "legend_text_style", F::Style("Body Medium")),
    h("Font Size", "legend_text_size", F::Opt), h("Text Color", "legend_text_color", F::Color("")),
];

const TYPES: &[(&str, &str)] = &[("Line", "line"), ("Bar", "bar"), ("Pie", "pie")];

const FAMILIES: &[(&str, &str)] = &[("Secondary Family", "secondary"), ("Primary Family", "primary")];

const FAMILY_NAMES: &[&str] = &["secondary", "primary"];

const WEIGHTS: &[(&str, &str)] = &[("100 - Thin", "w100"), ("200 - Extra Light", "w200"), ("300 - Light", "w300"), ("400 - Normal", "w400"), ("500 - Medium", "w500"),
    ("600 - Semi Bold", "w600"), ("700 - Bold", "w700"), ("800 - Extra Bold", "w800"), ("900 - Black", "w900")];

const WEIGHT_NAMES: &[&str] = &["w100", "w200", "w300", "w400", "w500", "w600", "w700", "w800", "w900"];

const ALIGNS: &[(&str, &str)] = &[("Left", "start"), ("Center", "center"), ("Right", "end"), ("Justify", "justify")];

const ALIGN_NAMES: &[&str] = &["start", "center", "end", "justify"];

const OVERFLOWS: &[(&str, &str)] = &[("Unspecified", "unspecified"), ("Clip", "clip"), ("Ellipsis", "ellipsis"), ("Fade", "fade"), ("Visible", "visible")];

const OVERFLOW_NAMES: &[&str] = &["unspecified", "clip", "ellipsis", "fade", "visible"];

const SERIES: &[(&str, &str, SpecValue)] = &[("values", "values", SpecValue::Text), ("legend", "legendName", SpecValue::Text), ("color", "lineColor", SpecValue::Color),
    ("thickness", "barWidth", SpecValue::Number), ("curved", "isCurved", SpecValue::Bool), ("overshoot", "preventCurveOverShooting", SpecValue::Bool),
    ("dashed", "dashed", SpecValue::Bool), ("dots", "showDots", SpecValue::Bool), ("dot_size", "dotSize", SpecValue::Number), ("fill_below", "fillBelowLine", SpecValue::Bool), ("fill", "belowBarColor", SpecValue::Color)];

static PROPS: [PropSpec; 65] = [
    spec_prop!("chartType", "Chart Type", PropType::Choice(&["line", "bar", "pie"]), SpecValue::Choice(TYPES), "type", None,
        "LineChart, BarChart or PieChart; null: line, or an old chart's type kept in the stored `hint` (Bar, Pie; another one is a line)"),
    spec_prop!("values", "Data Source", PropType::Text, SpecValue::Text, "values", Some("values"),
        "the first series' points, typed and comma separated (3, 7, 4); null: Unset, the stored `options` then (a new chart's sample points); its variable (⚙ \
        \"values\", the Data Source list) is a list of numbers, one point each"),
    spec_prop!("legendName", "Legend Name", PropType::Text, SpecValue::Text, "legend", Some("legend"), "the first series' name in the legend; null: none"),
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
    spec_size_prop!("chartWidth", "Width", "w", "the chart's width: a number, \"<n>%\" of the screen or \"inf\" (double.infinity); null or \"\": 370"),
    spec_size_prop!("chartHeight", "Height", "h", "the chart's height, as chartWidth; null or \"\": 230"),
    spec_prop!("showLegend", "Show Legend", PropType::Bool, SpecValue::Bool, "legend_on", None,
        "a box over the top-right corner, a swatch and the Legend Name per series; null: off").with_ff("chart.showLegendValue"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"),
        "the plot area's colour (a pie's box); null: Secondary Background; \"\": none").with_ff("chart.backgroundColorValue"),
    spec_prop!("showGrid", "Show Grid", PropType::Bool, SpecValue::Bool, "grid", Some("grid"), "FlGridData show; null: off").with_ff("chart.showGridValue"),
    spec_prop!("showBorder", "Show Border", PropType::Bool, SpecValue::Bool, "border", None, "FlBorderData show; null: off").with_ff("chart.showBorderValue"),
    spec_prop!("enableTooltip", "Enable Tooltip", PropType::Bool, SpecValue::Bool, "tooltip", None, "a line chart's touch tooltip (lineTouchData); null: off"),
    spec_prop!("minX", "Min X", PropType::Number, SpecValue::Number, "min_x", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    spec_prop!("minY", "Min Y", PropType::Number, SpecValue::Number, "min_y", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    spec_prop!("maxX", "Max X", PropType::Number, SpecValue::Number, "max_x", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
    spec_prop!("maxY", "Max Y", PropType::Number, SpecValue::Number, "max_y", None, "a line chart's axis bound; null or \"\": fl_chart's own"),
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

fn series_index(key: &str, base: &str) -> Option<usize> {
    let n = key.strip_prefix(base)?.strip_prefix('@')?;
    n.parse::<usize>().ok().filter(|i| *i >= 1 && i.to_string() == n)
}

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

fn chart_unsourced(n: &Node) -> bool {
    let p = &n.props;
    let empty = |key: &str| p.spec.get(key).is_none_or(|v| v.trim().is_empty()) && !p.bindings.contains_key(key);
    std::iter::once("values".to_string()).chain(p.spec.keys().filter(|k| k.starts_with("values@")).cloned()).any(|k| empty(&k))
}

pub(crate) fn is_data_source(kind: Kind, key: &str) -> bool {
    kind == Kind::Chart && (key == "values" || key.starts_with("values@"))
}

pub(crate) fn series_key(base: &'static str, i: usize) -> &'static str {
    if i == 0 { return base; }
    intern(format!("{base}@{i}"))
}

pub(crate) fn intern(name: String) -> &'static str {
    static KEYS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, &'static str>>> = std::sync::OnceLock::new();
    let mut keys = KEYS.get_or_init(Default::default).lock().unwrap();
    *keys.entry(name.clone()).or_insert_with(|| Box::leak(name.into_boxed_str()))
}

fn legend_radius_code(g: &Gen, p: &WidgetProps) -> String {
    let corners = legend_corners(p);
    let bound = CORNERS.iter().any(|key| p.bindings.contains_key(*key));
    if !bound && corners.iter().all(|c| *c == corners[0]) { return format!("BorderRadius.circular({:.1})", corners[0]); }
    let parts: Vec<String> = ["topLeft", "topRight", "bottomLeft", "bottomRight"].iter().zip(CORNERS).zip(corners)
        .map(|((name, key), v)| format!("{name}: Radius.circular({:.1})", g.number(p, key, v))).collect();
    format!("BorderRadius.only({})", parts.join(", "))
}

pub(crate) fn legend_text(g: &Gen, p: &WidgetProps, text: Call) -> Call {
    use crate::editor::property::widget_specs as ws;
    let k = Kind::Chart;
    let style = p.spec.get("legend_text_style").cloned();
    let size = ws::opt(p, k, "legend_text_size");
    let color = g.spec_color(p, k, "legend_text_color");
    let base = g.text_style_code(&WidgetProps::default(), style.as_deref().unwrap_or("Body Medium"));
    if style.is_none() && size.is_none() && color.is_none() { return text.arg("style", base); }
    let mut over = vec![];
    if let Some(s) = size { over.push(format!("fontSize: {s:.1}")); }
    if let Some(c) = color { over.push(format!("color: {c}")); }
    text.arg("style", if over.is_empty() { base } else { format!("{base}.override({})", over.join(", ")) })
}

pub(crate) const CORNERS: [&str; 4] = ["legend_radius_tl", "legend_radius_tr", "legend_radius_bl", "legend_radius_br"];

pub(crate) fn legend_corners(p: &WidgetProps) -> [f32; 4] {
    use crate::editor::property::widget_specs as ws;
    let all = ws::num(p, Kind::Chart, "legend_radius");
    CORNERS.map(|key| ws::opt(p, Kind::Chart, key).unwrap_or(all))
}

pub(crate) const SECTION_HEADS: [&str; 6] = ["Chart Properties", "Chart Styling Properties", "X Axis Properties", "Y Axis Properties", "Legend Properties", "Chart Data"];

pub(crate) fn remove_series(p: &mut WidgetProps, bindings: &mut crate::core::bindings::Bindings, base_keys: &[&'static str], i: usize, count: usize) {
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

pub(crate) fn series_count(p: &WidgetProps) -> usize {
    p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1)
}

pub(crate) fn skey(base: &str, i: usize) -> String {
    if i == 0 { base.to_string() } else { format!("{base}@{i}") }
}

pub(crate) fn axis_code(g: &Gen, p: &WidgetProps, a: &str) -> Call {
    use crate::editor::property::widget_specs as ws;
    let k = Kind::Chart;
    let key = |s: &str| format!("{a}_{s}");
    let number = |name: &str| crate::core::bindings::dart_value(g.project, p, &key(name)).map(|v| format!("({v}).toDouble()"))
        .or_else(|| p.spec.get(&key(name)).filter(|s| !s.trim().is_empty()).map(|_| format!("{:.1}", ws::num(p, k, &key(name)))));
    let look = |prefix: &str| {
        let mut extra = vec![];
        if let Some(size) = number(&format!("{prefix}_size")) { extra.push(format!("fontSize: {size}")); }
        if let Some(c) = g.spec_color(p, k, &key(&format!("{prefix}_color"))) { extra.push(format!("color: {c}")); }
        let weight = ws::text(p, k, &key(&format!("{prefix}_weight")));
        if let Some(w) = weight.split(' ').next().filter(|w| *w != "400" && w.len() == 3) { extra.push(format!("fontWeight: FontWeight.w{w}")); }
        if let Some(family) = p.spec.get(&key(&format!("{prefix}_family"))) {
            let font = if family == "Primary Family" { &g.project.theme.heading_font } else { &g.project.theme.body_font };
            if !font.trim().is_empty() { extra.push(format!("fontFamily: {}", dart_str(font.trim()))); }
        }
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
        let row = |name: &str| if p.spec.contains_key(&key(name)) || p.bindings.contains_key(&key(name)) { number(name) } else { Some(format!("{:.1}", ws::num(p, k, &key(name)))) };
        let mut side = Call::new("SideTitles").arg("showTitles", "true");
        if let Some(v) = row("interval") { side = side.arg("interval", v); }
        if let Some(v) = row("reserved") { side = side.arg("reservedSize", v); }
        c.arg("sideTitles", side.arg("getTitlesWidget", format!("(value, meta) => {}", label.flat())).flat())
    } else {
        c.arg("sideTitles", "const SideTitles(showTitles: false)")
    }
}

pub(crate) fn points(raw: &str) -> Vec<f64> {
    raw.split(',').filter_map(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).collect()
}

fn bound_list(g: &Gen, p: &WidgetProps, key: &str) -> Option<String> {
    use crate::core::bindings::Source;
    let b = p.bindings.get(key)?;
    let project = g.project;
    let is_list = match b.source {
        Source::Environment => Some(false),
        _ => crate::core::bindings::declared(project, b).map(|v| v.is_list),
    };
    if is_list == Some(false) { return None; }
    let list = crate::core::bindings::dart_value(project, p, key)?;
    let numbers = crate::core::bindings::declared(project, b).is_some_and(|v| matches!(v.ty, VarType::Integer | VarType::Double));
    Some(if numbers { list } else { format!("(({list}) as List? ?? const []).map((e) => num.tryParse(e.toString()) ?? 0).toList()") })
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let kind = ws::text(p, k, "type");
    let raw_values = if p.spec.contains_key("values") || p.options().is_empty() { ws::text(p, k, "values") } else { p.options().join(",") };
    let values = points(&raw_values);
    let line_color = g.spec_color(p, k, "color").unwrap_or_else(|| "Colors.indigo".into());
    let grid = format!("FlGridData(show: {})", g.spec_on(p, k, "grid"));
    let border = if ws::on(p, k, "border") {
        format!("FlBorderData(show: true, border: Border.all(color: {}, width: {:.1}))", g.spec_color(p, k, "border_color").unwrap_or_else(|| "Colors.black".into()), g.number(p, "border_width", ws::num(p, k, "border_width")))
    } else if p.spec.contains_key("border_color") || p.spec.contains_key("border_width") || p.bindings.contains_key("border_width") {
        format!("FlBorderData(show: false, border: Border.all(color: {}, width: {:.1}))", g.spec_color(p, k, "border_color").unwrap_or_else(|| "Colors.black".into()), g.number(p, "border_width", ws::num(p, k, "border_width")))
    } else { "FlBorderData(show: false)".to_string() };
    let background = g.spec_color(p, k, "background");
    let colour = |i: usize| if i == 0 { line_color.clone() } else { g.spec_color(p, k, &skey("color", i)).unwrap_or_else(|| "Colors.indigo".into()) };
    let series_points = |i: usize| {
        let typed: Vec<f64> = if i == 0 { vec![] } else { points(&ws::text(p, k, &skey("values", i))) };
        if i == 0 || typed.is_empty() { values.clone() } else { typed }
    };
    let drawn = if kind == "Pie" { 1 } else { series_count(p) };
    let bound_title = |a: &str| p.bindings.contains_key(&format!("{a}_title"));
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
            let width = |i: usize| match crate::core::bindings::dart_value(g.project, p, &skey("thickness", i)) {
                Some(v) => format!("(({v}).toDouble() * 6.0).clamp(4.0, double.infinity).toDouble()"),
                None => format!("{:.1}", (ws::num(p, k, &skey("thickness", i)) * 6.0).max(4.0)),
            };
            let rod = |i: usize, y: &str| format!("BarChartRodData(toY: {y}, color: {}, width: {})", colour(i), width(i));
            let lists: Vec<Option<String>> = (0..drawn).map(|i| bound_list(g, p, &skey("values", i))).collect();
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
            for (key, arg) in [("min_y", "minY"), ("max_y", "maxY")] {
                if let Some(v) = ws::opt(p, k, key) { data = data.arg(arg, format!("{v:.1}")); }
            }
            if !ws::on(p, k, "tooltip") { data = data.arg("barTouchData", "BarTouchData(enabled: false)"); }
            if let Some(c) = &background { data = data.arg("backgroundColor", c.clone()); }
            Call::new("BarChart").inline(data.arg("gridData", grid).arg("borderData", border).arg("titlesData", titles).arg("barGroups", format!("[{groups}]")).flat())
        }
        "Pie" => {
            let sections = match list {
                Some(list) => format!("...List.generate(({list}).length, (i) => PieChartSectionData(value: ({list})[i].toDouble(), color: {line_color}.withAlpha(255 - (i * 30).clamp(0, 200)), title: ({list})[i].toString()))"),
                None => values.iter().enumerate().map(|(i, v)| format!("PieChartSectionData(value: {v:.2}, color: {line_color}.withAlpha({}), title: '{v}')", 255 - (i as i64 * 30).min(200))).collect::<Vec<_>>().join(", "),
            };
            let mut data = Call::new("PieChartData");
            if !ws::on(p, k, "tooltip") { data = data.arg("pieTouchData", "PieTouchData(enabled: false)"); }
            Call::new("PieChart").inline(data.arg("sections", format!("[{sections}]")).flat())
        }
        _ => {
            let bars: Vec<String> = (0..series_count(p)).map(|i| {
                let vals = series_points(i);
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
            for (key, arg) in [("min_x", "minX"), ("max_x", "maxX"), ("min_y", "minY"), ("max_y", "maxY")] {
                if let Some(v) = ws::opt(p, k, key) { data = data.arg(arg, format!("{v:.1}")); }
            }
            if !ws::on(p, k, "tooltip") { data = data.arg("lineTouchData", "const LineTouchData(enabled: false)"); }
            else if let Some(c) = g.spec_color(p, k, "tooltip_color") { data = data.arg("lineTouchData", format!("LineTouchData(touchTooltipData: LineTouchTooltipData(getTooltipColor: (_) => {c}))")); }
            if let Some(c) = &background { data = data.arg("backgroundColor", c.clone()); }
            Call::new("LineChart").inline(data.arg("gridData", grid).arg("borderData", border).arg("titlesData", titles).arg("lineBarsData", format!("[{}]", bars.join(", "))).flat())
        }
    };
    let body = if ws::on(p, k, "legend_on") {
        let entries: Vec<Call> = (0..drawn).map(|i| {
            let key = skey("legend", i);
            let typed = ws::text(p, k, &key).trim().to_string();
            let name = if p.bindings.contains_key(&key) { g.bound_text(p, &key, "") } else if typed.is_empty() { dart_str(&format!("Legend {}", i + 1)) } else { dart_str(&typed) };
            Call::new("Row").arg("mainAxisSize", "MainAxisSize.min").arg_list("children", vec![
                Call::new("Container").arg("width", "10.0").arg("height", "10.0").arg("color", colour(i)),
                Call::new("Padding").arg("padding", "const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0)").child_inline(legend_text(g, p, Call::new("Text").inline(name))),
            ])
        }).collect();
        let column = Call::new("Column").arg("mainAxisSize", "MainAxisSize.min").arg("crossAxisAlignment", "CrossAxisAlignment.start").arg_list("children", entries);
        let bg = g.spec_color(p, k, "legend_bg").map(|c| format!("color: {c}, ")).unwrap_or_default();
        let mut legend = Call::new("Container");
        for (key, arg) in [("legend_w", "width"), ("legend_h", "height")] {
            if let Some(v) = ws::opt(p, k, key) { legend = legend.arg(arg, format!("{v:.1}")); }
        }
        let legend = legend.arg("padding", crate::export::codegen::edge(&ws::pad(p, k, "legend_padding")))
            .arg("decoration", format!("BoxDecoration({bg}borderRadius: {}, border: Border.all(color: {}, width: {:.1}))", legend_radius_code(g, p), g.spec_color(p, k, "legend_border").unwrap_or_else(|| "Colors.black".into()), ws::num(p, k, "legend_border_w")))
            .child_inline(column);
        let at = format!("const AlignmentDirectional({:.1}, {:.1})", ws::num(p, k, "legend_x"), ws::num(p, k, "legend_y"));
        Call::new("Stack").arg_list("children", vec![chart, Call::new("Align").arg("alignment", at).child_inline(legend)])
    } else {
        chart
    };
    let box_colour = if kind == "Pie" { background.unwrap_or_else(|| "null".into()) } else { "null".into() };
    let size = |key: &str| super::place_picker::spec_dim(g, p, k, key);
    Call::new("Container").one_line().arg("width", size("w")).arg("height", size("h")).arg("color", box_colour).child_inline(body)
}

pub(crate) fn format_number(min: f64, max: f64, value: f64) -> String {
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

pub(crate) fn efficient_interval(view: f64, diff: f64) -> f64 {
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

pub(crate) fn axis_values(min: f64, max: f64, interval: f64, included: bool) -> Vec<f64> {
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

pub fn unwritten(n: &crate::core::model::Node, setting: &str) -> Option<&'static str> {
    let kind = n.props.spec.get("type").map(String::as_str).unwrap_or("Line");
    let other = [("chart.lineChart.", "Line"), ("chart.barChart.", "Bar"), ("chart.pieChart.", "Pie")].iter()
        .any(|(prefix, k)| setting.starts_with(prefix) && *k != kind);
    other.then_some("the chart is of another type (chartType): this type's options aren't written")
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Chart).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["chartType"]["choices"], &props["moreSeries"]["type"], &props["values"]["bindable"], &props["chartWidth"]["bindable"], &props["xAxisTitleFontWeight"]["choices"][6]),
            (&json!(["line", "bar", "pie"]), &json!("object"), &json!("values"), &json!("w"), &json!("w700")));
    }

    fn chart_code(p: &Project) -> String {
        let page = crate::export::codegen::widgets_page_file(p, &p.pages[0]).text;
        page.lines().find(|l| l.trim_start().starts_with("Container(width:")).unwrap_or_default().trim().to_string()
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Charts");
        let chart = Node::new(Kind::Chart);
        let id = chart.id;
        p.pages[0].root.children.push(chart);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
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
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["moreSeries"], &view["props"]["chartWidth"], &view["props"]["seriesCount"]),
            (&json!([{ "values": "5, 6", "legendName": "B", "lineColor": "Secondary", "isCurved": false, "fillBelowLine": true, "belowBarColor": "#00FF00" }]), &json!("80%"), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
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

    #[test]
    fn variables_families_and_emptied_numbers_are_exported() {
        use crate::core::model::{VarType, Variable};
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
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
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
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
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
        assert_eq!(crate::editor::property::widget_specs::text(&old.props, Kind::Chart, "type"), "Pie");
        *old.props.hint_mut() = "Area".into();
        assert_eq!(crate::editor::property::widget_specs::text(&old.props, Kind::Chart, "type"), "Line");
    }
}
