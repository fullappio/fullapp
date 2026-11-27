use crate::export::codegen::{Gen, dart_str, style};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Trigger, VarType, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, r};
use serde_json::{Value, json};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Calendar,
    label: "Calendar",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Calendar"),
    packages: &[],
    stored: &[],
    description: "A month calendar («calendar», a grid of its own) to pick a date or a range: its look (modern or classic), week view, first weekday, week numbers, \
        outside days, booked dates, months shown, sizes, colours and text styles. The page keeps the dates picked.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{f5fe}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::DateTime, initial: None, focus: false }),
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Fixed Weeks", "Show Navigation", "Show Outside Days", "Show Week Numbers", "Start week on Monday", "Week View"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Auto;
    *p.color_mut() = ColorRef::theme("Primary");
    *p.fill_mut() = ColorRef::None;
    *p.radius_mut() = 12.0;
}

pub(crate) static ROWS: &[R] = &[
    r("Style", "style", F::Choice(&["Modern", "Material"], "Modern")),
    r("Selection", "selection", F::Choice(&["Single Date", "Date Range"], "Single Date")),
    r("Initial Date", "initial", F::Text("")),
    h("Color", "color", F::Color("Primary")), h("Icon Colors", "icon_color", F::Color("Secondary Text")),
    r("Week View", "week", F::Switch(false)),
    r("Start week on Monday", "monday", F::Switch(false)),
    r("Row Height", "row_h", F::Num(40.0)),
    r("Header", "header", F::Choice(&["Label", "Dropdown"], "Label")),
    h("Months Shown", "months", F::Int(1)), h("Cell Radius", "cell_radius", F::Num(8.0)),
    r("Show Outside Days", "outside", F::Switch(true)),
    r("Fixed Weeks", "fixed", F::Switch(false)),
    r("Show Week Numbers", "week_numbers", F::Switch(false)),
    r("Show Navigation", "nav", F::Switch(true)),
    r("Booked Dates", "booked", F::Text("")),
    r("Title Style", "title_style", F::Style("Title Large")),
    r("Day of Week Style", "dow_style", F::Style("Label Medium")),
    r("Date Style", "date_style", F::Style("Body Medium")),
    r("Selected Date Style", "selected_style", F::Style("Body Large")),
    r("Today Date Style", "today_style", F::Style("Body Medium")),
    r("Booked Date Style", "booked_style", F::Style("Body Medium")),
    r("Inactive Date Style", "inactive_style", F::Style("Body Medium")),
];

const STYLES: &[(&str, &str)] = &[("Modern", "modern"), ("Material", "classic")];

pub fn classic(p: &WidgetProps) -> bool { matches!(crate::editor::property::widget_specs::text(p, Kind::Calendar, "style").as_str(), "Material" | "Classic") }

static PROPS: [PropSpec; 23] = [
    spec_prop!("calendarStyle", "Style", PropType::Choice(&["modern", "classic"]), SpecValue::Choice(STYLES), "style", None,
        "classic: round marks and today filled («calendar»'s classic); null: modern"),
    PropSpec { name: "rangeSelection", label: "Selection", ty: PropType::Bool, optional: true, help: "picks a date range (Date Range); false: one date (Single Date); null: false",
        binding: None, fields: &["spec.selection"], get: |p| choice_bool(p, "selection", "Date Range", "Single Date"),
        set: |p, v| set_choice_bool(p, "selection", "Date Range", "Single Date", "rangeSelection", v), ff: None, dart: None },
    spec_prop!("initialDate", "Initial Date", PropType::Text, SpecValue::Text, "initial", Some("initial"),
        "the month shown first, a date as DateTime.tryParse reads it (2026-11-13); null or empty: today; its ⚙: a date, or a text read as one"),
    spec_prop!("calendarColor", "Color", PropType::Color, SpecValue::Color, "color", Some("color"),
        "the picked days' fill and today's mark («calendar»'s color); null: Primary; \"\": the helper's own").with_ff("calendar.colorValue"),
    spec_prop!("iconColor", "Icon Colors", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "the arrows' colour; null: Secondary Text; \"\": Flutter's own").with_ff("calendar.iconColorValue"),
    spec_prop!("weekView", "Week View", PropType::Bool, SpecValue::Bool, "week", Some("week"), "one week instead of the month; null: off").with_ff("calendar.weekFormatValue"),
    spec_prop!("startOnMonday", "Start week on Monday", PropType::Bool, SpecValue::Bool, "monday", Some("monday"), "null: off (Sunday first)").with_ff("calendar.weekStartsMondayValue"),
    spec_prop!("rowHeight", "Row Height", PropType::Number, SpecValue::Number, "row_h", Some("row_h"), "null: 40; \"\": 0").with_ff("calendar.rowHeightValue"),
    PropSpec { name: "showHeader", label: "Header", ty: PropType::Bool, optional: true, help: "the month's title above the days (Label); false: Hidden; null: true",
        binding: None, fields: &["spec.header"], get: |p| choice_bool(p, "header", "Label", "Hidden"), set: |p, v| set_choice_bool(p, "header", "Label", "Hidden", "showHeader", v), ff: None, dart: None },
    spec_prop!("monthsShown", "Months Shown", PropType::Integer, SpecValue::Number, "months", Some("months"),
        "months one under the other, at least 1 (rounded); null: 1; its ⚙: a number (toInt)"),
    spec_prop!("cellRadius", "Cell Radius", PropType::Number, SpecValue::Number, "cell_radius", Some("cell_radius"), "the day cells' corners (modern); null: 8; \"\": 0"),
    spec_prop!("showOutsideDays", "Show Outside Days", PropType::Bool, SpecValue::Bool, "outside", Some("outside"), "the other months' days in the grid; null: on"),
    spec_prop!("fixedWeeks", "Fixed Weeks", PropType::Bool, SpecValue::Bool, "fixed", Some("fixed"), "always six weeks; null: off"),
    spec_prop!("showWeekNumbers", "Show Week Numbers", PropType::Bool, SpecValue::Bool, "week_numbers", Some("week_numbers"), "ISO week numbers before each week; null: off"),
    spec_prop!("showNavigation", "Show Navigation", PropType::Bool, SpecValue::Bool, "nav", Some("nav"), "the previous / next month arrows; null: on"),
    spec_prop!("bookedDates", "Booked Dates", PropType::Text, SpecValue::Text, "booked", Some("booked"),
        "reserved dates, struck through and not pickable: dates (2026-11-20) separated by commas or lines; a text that isn't a date is left out; null: none; its ⚙: a list of dates, a date or such a text"),
    spec_prop!("titleStyle", "Title Style", PropType::Text, SpecValue::Text, "title_style", None, "the month title's theme text style; null: Title Medium"),
    spec_prop!("dayOfWeekStyle", "Day of Week Style", PropType::Text, SpecValue::Text, "dow_style", None, "the weekdays' (and week numbers') theme text style; null: Label Medium"),
    spec_prop!("dateStyle", "Date Style", PropType::Text, SpecValue::Text, "date_style", None, "the days' theme text style; null: Body Medium"),
    spec_prop!("selectedDateStyle", "Selected Date Style", PropType::Text, SpecValue::Text, "selected_style", None,
        "the picked days' theme text style, in white; null: Title Small"),
    spec_prop!("todayDateStyle", "Today Date Style", PropType::Text, SpecValue::Text, "today_style", None, "today's theme text style; null: Body Medium"),
    spec_prop!("bookedDateStyle", "Booked Date Style", PropType::Text, SpecValue::Text, "booked_style", None, "the booked days' theme text style; null: Body Medium"),
    spec_prop!("inactiveDateStyle", "Inactive Date Style", PropType::Text, SpecValue::Text, "inactive_style", None, "the outside days' theme text style; null: Body Medium"),
];

pub(crate) const STYLE_SECTIONS: [(&str, &str); 7] = [("Title Style", "title_style"), ("Day of Week Style", "dow_style"), ("Date Style", "date_style"),
    ("Selected Date Style", "selected_style"), ("Today Date Style", "today_style"), ("Booked Date Style", "booked_style"), ("Inactive Date Style", "inactive_style")];

fn look(g: &Gen, p: &WidgetProps, key: &str, extra: &str) -> String {
    let name = crate::editor::property::widget_specs::text(p, Kind::Calendar, key);
    let mut q = crate::editor::property::widget_specs::spec_style(p, Kind::Calendar, key);
    *q.style_mut() = name.clone();
    let prefix = format!("{key}.");
    if !p.spec.keys().any(|k| k.starts_with(&prefix)) {
        return if extra.is_empty() { style(&name) } else { format!("{}.override({extra})", style(&name)) };
    }
    if *q.color() == crate::core::model::ColorRef::None && !extra.is_empty() { *q.color_mut() = crate::core::model::ColorRef::Custom([255, 255, 255, 255]); }
    g.text_style_code(&q, &name)
}

fn choice_bool(p: &WidgetProps, key: &str, on: &str, off: &str) -> Value {
    match p.spec.get(key).map(String::as_str) {
        None => Value::Null,
        Some(s) if s == on => json!(true),
        Some(s) if s == off => json!(false),
        Some(other) => json!(other),
    }
}

fn set_choice_bool(p: &mut WidgetProps, key: &str, on: &str, off: &str, name: &str, v: Value) -> Result<(), String> {
    let text = match v {
        Value::Null => {
            p.spec.remove(key);
            return Ok(());
        }
        Value::Bool(true) => on.to_string(),
        Value::Bool(false) => off.to_string(),
        Value::String(s) => s,
        v => return Err(format!("\"{name}\" can't be {v}")),
    };
    p.spec.insert(key.into(), text);
    Ok(())
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let initial = ws::text(p, k, "initial");
    let var_type = |key: &str| p.bindings.get(key).map(|b| crate::core::bindings::declared(g.project, b).map(|v| (v.ty, v.is_list)).unwrap_or((b.ty.unwrap_or(VarType::String), false)));
    let plain = |d: &str| d.len() == 10 && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    let booked_text = ws::text(p, k, "booked");
    let dates: Vec<&str> = booked_text.split(['\n', ',']).map(str::trim).filter(|d| !d.is_empty()).collect();
    let booked = match (crate::core::bindings::dart_value(g.project, p, "booked"), var_type("booked")) {
        (Some(v), Some((_, true))) => format!("(({v}) as List? ?? const []).map((e) => e is DateTime ? e : DateTime.tryParse(e.toString())).whereType<DateTime>().toList()"),
        (Some(v), Some((VarType::DateTime, false))) => format!("[{v}].whereType<DateTime>().toList()"),
        (Some(v), _) => format!("({v}).toString().split(RegExp(r'[,\\n]')).map((d) => DateTime.tryParse(d.trim())).whereType<DateTime>().toList()"),
        (None, _) if dates.iter().all(|d| plain(d)) => format!("[{}]", dates.iter().map(|d| format!("DateTime.parse({})", dart_str(d))).collect::<Vec<_>>().join(", ")),
        (None, _) => format!("[{}].whereType<DateTime>().toList()", dates.iter().map(|d| if plain(d) { format!("DateTime.parse({})", dart_str(d)) } else { format!("DateTime.tryParse({})", dart_str(d)) }).collect::<Vec<_>>().join(", ")),
    };
    let mut c = Call::new(g.names.calendar)
        .one_line()
        .arg("rangeSelection", (ws::text(p, k, "selection") == "Date Range").to_string())
        .arg("weekView", g.spec_on(p, k, "week"))
        .arg("startOnMonday", g.spec_on(p, k, "monday"))
        .arg("rowHeight", format!("{:.1}", g.number(p, "row_h", ws::num(p, k, "row_h"))))
        .arg("showHeader", (ws::text(p, k, "header") != "Hidden").to_string())
        .arg("monthsShown", g.integer(p, "months", (ws::num(p, k, "months").round() as i64).max(1)))
        .arg("cellRadius", format!("{:.1}", g.number(p, "cell_radius", ws::num(p, k, "cell_radius"))))
        .arg("showOutsideDays", g.spec_on(p, k, "outside"))
        .arg("fixedWeeks", g.spec_on(p, k, "fixed"))
        .arg("showNavigation", g.spec_on(p, k, "nav"))
        .arg("showWeekNumbers", g.spec_on(p, k, "week_numbers"))
        .arg("bookedDates", booked)
        .arg("titleStyle", look(g, p, "title_style", ""))
        .arg("dayOfWeekStyle", look(g, p, "dow_style", ""))
        .arg("dateStyle", look(g, p, "date_style", ""))
        .arg("selectedDateStyle", look(g, p, "selected_style", "color: Colors.white"))
        .arg("todayDateStyle", look(g, p, "today_style", ""))
        .arg("bookedDateStyle", look(g, p, "booked_style", ""))
        .arg("inactiveDateStyle", look(g, p, "inactive_style", ""));
    if let Some(color) = g.spec_color(p, k, "color") { c = c.arg("color", color); }
    if let Some(color) = g.spec_color(p, k, "icon_color") { c = c.arg("iconColor", color); }
    match (crate::core::bindings::dart_value(g.project, p, "initial"), var_type("initial")) {
        (Some(v), Some((VarType::DateTime, false))) => c = c.arg("initialDate", v),
        (Some(v), _) => c = c.arg("initialDate", format!("DateTime.tryParse(({v}).toString())")),
        (None, _) if !initial.trim().is_empty() => c = c.arg("initialDate", format!("DateTime.tryParse({})", dart_str(initial.trim()))),
        _ => {}
    }
    if classic(p) { c = c.arg("classic", "true"); }
    if n.flows.iter().any(|f| f.trigger == Trigger::OnChanged && !f.actions.is_empty()) {
        let body = g.callback_body(n, &[Trigger::OnChanged], "range");
        return c.arg("onChange", format!("(range) async {{\n{body}}}"));
    }
    c.arg("onChange", format!("(range) => safeSetState(() {{ _values['{}'] = range; }})", n.id))
}

pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468 + d - 1
}

pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

pub(crate) fn weekday(days: i64) -> i64 {
    (days + 3).rem_euclid(7) + 1
}

pub(crate) fn today() -> i64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    now.div_euclid(86400)
}

pub(crate) fn parse_date(t: &str) -> Option<i64> {
    let t = t.trim();
    let b = t.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' || (b.len() > 10 && !matches!(b[10], b'T' | b't' | b' ')) {
        return None;
    }
    let (y, m, d) = (t[0..4].parse::<i64>().ok()?, t[5..7].parse::<i64>().ok()?, t[8..10].parse::<i64>().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
}

pub(crate) fn iso_week(days: i64) -> i64 {
    let thursday = days + 4 - weekday(days);
    let (y, _, _) = civil_from_days(thursday);
    let first = days_from_civil(y, 1, 4);
    1 + (thursday - (first + 4 - weekday(first))) / 7
}

pub(crate) fn month_grid(year: i64, month: i64, monday: bool, fixed: bool, week_view: bool, focused_day: i64) -> (i64, i64, i64) {
    let first = days_from_civil(year, month, 1);
    let count = days_from_civil(year, month + 1, 1) - first;
    let wd = weekday(first);
    let offset = if monday { (wd + 6) % 7 } else { wd % 7 };
    let mut weeks = (offset + count + 6) / 7;
    if fixed {
        weeks = 6;
    }
    let mut start_cell = 0;
    if week_view {
        start_cell = ((focused_day - 1 + offset) / 7) * 7;
        weeks = 1;
    }
    (offset, start_cell, weeks)
}

pub(crate) fn with_opacity(c: u32, opacity: f64) -> u32 {
    ((255.0 * opacity).round() as u32) << 24 | (c & 0x00FF_FFFF)
}

pub(crate) const MAX_MONTHS_DRAWN: i64 = 36;
