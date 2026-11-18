//! Calendar in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FFCalendar, a home-made month grid (a helper
//! class of flutter_flow_widgets.dart, no table_calendar package offline) with the panel's settings: Modern or Classic,
//! one date or a range, week view, Monday first, week numbers, outside days, fixed weeks, navigation, booked (reserved)
//! dates struck through, the months shown, the row height, the cells' radius, the colours and the seven text styles.
//! The page keeps the dates picked (`_ffValues`, its Widget State value, crate::variable_sources). The helper class is
//! always in flutter_flow_widgets.dart (crate::widgets::support::body). Its rows are spec rows (`ROWS`); the stored
//! `color`, `fill` and `radius` of a new calendar have no row and are never exported. Today's date is the app's, at run
//! time (the export doesn't depend on it).
//!
//! The ⚙ of Initial Date, Booked Dates and Months Shown are exported; a booked date Dart can't read is left out; On
//! Change actions (the agent's, an old project's: the panel offers none) run after the dates are kept.

use super::panel::{spec_rows, Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, style, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Props, Trigger, VarType};
use crate::widget_specs::{h, r, F, R};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Calendar,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Calendar"),
    packages: &[],
    description: "A month calendar (FFCalendar, a grid of its own) to pick a date or a range: its look (modern or classic), week view, first weekday, week numbers, \
        outside days, booked dates, months shown, sizes, colours and text styles. The page keeps the dates picked.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The Calendar rows (right/strips/calendar), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Style", "style", F::Choice(&["Modern", "Classic"], "Modern")),
    r("Selection", "selection", F::Choice(&["Single Date", "Date Range"], "Single Date")),
    r("Initial Date", "initial", F::Text("")),
    h("Color", "color", F::Color("Primary")), h("Icon Colors", "icon_color", F::Color("Secondary Text")),
    r("Week View", "week", F::Switch(false)),
    r("Start week on Monday", "monday", F::Switch(false)),
    r("Row Height", "row_h", F::Num(40.0)),
    r("Header", "header", F::Choice(&["Label", "Hidden"], "Label")),
    h("Months Shown", "months", F::Int(1)), h("Cell Radius", "cell_radius", F::Num(8.0)),
    r("Show Outside Days", "outside", F::Switch(true)),
    r("Fixed Weeks", "fixed", F::Switch(false)),
    r("Show Week Numbers", "week_numbers", F::Switch(false)),
    r("Show Navigation", "nav", F::Switch(true)),
    r("Booked Dates", "booked", F::Text("")),
    r("Title Style", "title_style", F::Style("Title Medium")),
    r("Day of Week Style", "dow_style", F::Style("Label Medium")),
    r("Date Style", "date_style", F::Style("Body Medium")),
    r("Selected Date Style", "selected_style", F::Style("Title Small")),
    r("Today Date Style", "today_style", F::Style("Body Medium")),
    r("Booked Date Style", "booked_style", F::Style("Body Medium")),
    r("Inactive Date Style", "inactive_style", F::Style("Body Medium")),
];

/// Style (label, the agent's name).
const STYLES: &[(&str, &str)] = &[("Modern", "modern"), ("Classic", "classic")];

static PROPS: [PropSpec; 23] = [
    // Not `style`: the stored one is a text style.
    spec_prop!("calendarStyle", "Style", PropType::Choice(&["modern", "classic"]), SpecValue::Choice(STYLES), "style", None,
        "classic: round marks and today filled (FFCalendar's classic); null: modern"),
    PropSpec { name: "rangeSelection", label: "Selection", ty: PropType::Bool, optional: true, help: "picks a date range (Date Range); false: one date (Single Date); null: false",
        binding: None, fields: &["spec.selection"], get: |p| choice_bool(p, "selection", "Date Range", "Single Date"),
        set: |p, v| set_choice_bool(p, "selection", "Date Range", "Single Date", "rangeSelection", v) },
    spec_prop!("initialDate", "Initial Date", PropType::Text, SpecValue::Text, "initial", Some("initial"),
        "the month shown first, a date as DateTime.tryParse reads it (2026-11-13); null or empty: today; its ⚙: a date, or a text read as one"),
    // Not `color`: the stored one is a text colour.
    spec_prop!("calendarColor", "Color", PropType::Color, SpecValue::Color, "color", Some("color"),
        "the picked days' fill and today's mark (FFCalendar's color); null: Primary; \"\": the helper's own"),
    spec_prop!("iconColor", "Icon Colors", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "the arrows' colour; null: Secondary Text; \"\": Flutter's own"),
    spec_prop!("weekView", "Week View", PropType::Bool, SpecValue::Bool, "week", Some("week"), "one week instead of the month; null: off"),
    spec_prop!("startOnMonday", "Start week on Monday", PropType::Bool, SpecValue::Bool, "monday", Some("monday"), "null: off (Sunday first)"),
    spec_prop!("rowHeight", "Row Height", PropType::Number, SpecValue::Number, "row_h", Some("row_h"), "null: 40; \"\": 0"),
    PropSpec { name: "showHeader", label: "Header", ty: PropType::Bool, optional: true, help: "the month's title above the days (Label); false: Hidden; null: true",
        binding: None, fields: &["spec.header"], get: |p| choice_bool(p, "header", "Label", "Hidden"), set: |p, v| set_choice_bool(p, "header", "Label", "Hidden", "showHeader", v) },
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

/// The Calendar section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// A two-choice row (Selection, Header: spec `key`) as FFCalendar's switch: true for `on`, false for `off`, null while
/// unset, else the stored text.
fn choice_bool(p: &Props, key: &str, on: &str, off: &str) -> Value {
    match p.spec.get(key).map(String::as_str) {
        None => Value::Null,
        Some(s) if s == on => json!(true),
        Some(s) if s == off => json!(false),
        Some(other) => json!(other),
    }
}

fn set_choice_bool(p: &mut Props, key: &str, on: &str, off: &str, name: &str, v: Value) -> Result<(), String> {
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

/// `FFCalendar(rangeSelection: …, …, inactiveDateStyle: …, color: …, iconColor: …, initialDate: …, classic: true,
/// onChange: …)` on one line: the colours while set, the initial date when typed, classic when Classic, onChange keeping
/// the dates picked.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let initial = ws::text(p, k, "initial");
    // A variable's type as declared (else as the binding knows it).
    let var_type = |key: &str| p.bindings.get(key).map(|b| crate::bindings::declared(g.project, b).map(|v| (v.ty, v.is_list)).unwrap_or((b.ty.unwrap_or(VarType::String), false)));
    // Booked Dates: a plain date (2026-11-20) as DateTime.parse; another text as DateTime.tryParse, those it can't read
    // left out (DateTime.parse would throw when the page is shown). From a variable (⚙): a list of dates (or texts), a
    // date, or a text of dates separated by commas or lines.
    let plain = |d: &str| d.len() == 10 && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    let booked_text = ws::text(p, k, "booked");
    let dates: Vec<&str> = booked_text.split(['\n', ',']).map(str::trim).filter(|d| !d.is_empty()).collect();
    let booked = match (crate::bindings::dart_value(g.project, p, "booked"), var_type("booked")) {
        (Some(v), Some((_, true))) => format!("(({v}) as List? ?? const []).map((e) => e is DateTime ? e : DateTime.tryParse(e.toString())).whereType<DateTime>().toList()"),
        (Some(v), Some((VarType::DateTime, false))) => format!("[{v}].whereType<DateTime>().toList()"),
        (Some(v), _) => format!("({v}).toString().split(RegExp(r'[,\\n]')).map((d) => DateTime.tryParse(d.trim())).whereType<DateTime>().toList()"),
        (None, _) if dates.iter().all(|d| plain(d)) => format!("[{}]", dates.iter().map(|d| format!("DateTime.parse({})", dart_str(d))).collect::<Vec<_>>().join(", ")),
        (None, _) => format!("[{}].whereType<DateTime>().toList()", dates.iter().map(|d| if plain(d) { format!("DateTime.parse({})", dart_str(d)) } else { format!("DateTime.tryParse({})", dart_str(d)) }).collect::<Vec<_>>().join(", ")),
    };
    let mut c = Call::new("FFCalendar")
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
        .arg("titleStyle", style(&ws::text(p, k, "title_style")))
        .arg("dayOfWeekStyle", style(&ws::text(p, k, "dow_style")))
        .arg("dateStyle", style(&ws::text(p, k, "date_style")))
        .arg("selectedDateStyle", format!("{}.override(color: Colors.white)", style(&ws::text(p, k, "selected_style"))))
        .arg("todayDateStyle", style(&ws::text(p, k, "today_style")))
        .arg("bookedDateStyle", style(&ws::text(p, k, "booked_style")))
        .arg("inactiveDateStyle", style(&ws::text(p, k, "inactive_style")));
    if let Some(color) = g.spec_color(p, k, "color") { c = c.arg("color", color); }
    if let Some(color) = g.spec_color(p, k, "icon_color") { c = c.arg("iconColor", color); }
    // Initial Date, or its variable (⚙): a date as it is, another value read as text.
    match (crate::bindings::dart_value(g.project, p, "initial"), var_type("initial")) {
        (Some(v), Some((VarType::DateTime, false))) => c = c.arg("initialDate", v),
        (Some(v), _) => c = c.arg("initialDate", format!("DateTime.tryParse(({v}).toString())")),
        (None, _) if !initial.trim().is_empty() => c = c.arg("initialDate", format!("DateTime.tryParse({})", dart_str(initial.trim()))),
        _ => {}
    }
    if ws::text(p, k, "style") == "Classic" { c = c.arg("classic", "true"); }
    // On Change (the agent's, an old project's): its actions after the dates are kept.
    if n.flows.iter().any(|f| f.trigger == Trigger::OnChanged && !f.actions.is_empty()) {
        let body = g.callback_body(n, &[Trigger::OnChanged], "range");
        return c.arg("onChange", format!("(range) async {{\n{body}}}"));
    }
    c.arg("onChange", format!("(range) => safeSetState(() {{ _ffValues['{}'] = range; }})", n.id))
}

/// Days from 1970-01-01 to a civil date (Howard Hinnant's `days_from_civil`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// The civil date of a day count from 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m)
}

/// The month FFCalendar opens on: the Initial Date's (`DateTime.tryParse`), else today's.
fn focused_month(initial: &str) -> (i64, i64) {
    let t = initial.trim();
    let parsed = (t.len() >= 10).then(|| (t[0..4].parse::<i64>().ok(), t[5..7].parse::<i64>().ok())).and_then(|(y, m)| Some((y?, m?)));
    match parsed.filter(|(_, m)| (1..=12).contains(m)) {
        Some(ym) => ym,
        None => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
            civil_from_days(now.div_euclid(86400))
        }
    }
}

/// The weeks `_FFCalendarState._month` lays out for a month: from the first day's column (Sunday or Monday first) to
/// the last day, 6 with Fixed Weeks, 1 in Week View.
fn weeks(year: i64, month: i64, monday: bool, fixed: bool, week_view: bool) -> i64 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let first = days_from_civil(year, month, 1);
    let count = days_from_civil(ny, nm, 1) - first;
    // Dart's weekday: Monday 1 … Sunday 7; 1970-01-01 was a Thursday.
    let weekday = (first + 3).rem_euclid(7) + 1;
    let offset = if monday { (weekday + 6) % 7 } else { weekday % 7 };
    if week_view {
        1
    } else if fixed {
        6
    } else {
        (offset + count + 6) / 7
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): FFCalendar (widgets/dart_helpers.rs) is a
/// `Column(min)` of months, each a `Column(min)` of the header `Row` (the title, between two `IconButton`s of 48 on
/// the first month), the days of the week (`Expanded(Center(Text))`) and a `Row` per week of `Container(height:
/// rowHeight, margin: all(2))`: as wide as the room (the rows are `Row`s), that high. The calendar is reserved.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved::{self, Dim};
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let row_h = ws::num(p, k, "row_h") as f64;
    let months = (ws::num(p, k, "months").round() as i64).max(1);
    let line = |cx: &crate::layout::BuildCx, key: &str| reserved::text_height(cx, &reserved::style_props(&ws::text(p, k, key)), "Mon 1".into(), f64::INFINITY);
    let (title, days) = (line(cx, "title_style"), line(cx, "dow_style"));
    let (year, month) = focused_month(&ws::text(p, k, "initial"));
    let mut height = 0.0;
    for m in 0..months {
        let total = month - 1 + m;
        let (y, mo) = (year + total.div_euclid(12), total.rem_euclid(12) + 1);
        if ws::text(p, k, "header") != "Hidden" {
            height += if ws::on(p, k, "nav") && m == 0 { title.max(48.0) } else { title };
        }
        height += days;
        height += weeks(y, mo, ws::on(p, k, "monday"), ws::on(p, k, "fixed"), ws::on(p, k, "week")) as f64 * (row_h + 4.0);
    }
    reserved::rule(cx, n, Dim::Max, Dim::Fixed(height))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Calendar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["rangeSelection"]["type"], &props["calendarStyle"]["choices"], &props["monthsShown"]["bindable"]),
            (&json!("boolean"), &json!(["modern", "classic"]), &json!("months")));
    }

    /// The agent's look, selection, switches, sizes, dates, colours and styles reach FFCalendar; null gives the rows'
    /// defaults back; a selection of another form reads back as its text.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Dates");
        let calendar = Node::new(Kind::Calendar);
        let id = calendar.id;
        p.pages[0].root.children.push(calendar);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "calendarStyle": "classic", "rangeSelection": true, "initialDate": "2026-11-13", "calendarColor": "#123456", "iconColor": "Tertiary",
            "weekView": true, "startOnMonday": true, "rowHeight": 48, "showHeader": false, "monthsShown": 2, "cellRadius": 4.5, "showOutsideDays": false, "fixedWeeks": true,
            "showWeekNumbers": true, "showNavigation": false, "bookedDates": "2026-11-20, 2026-11-21", "titleStyle": "Headline Small", "selectedDateStyle": "Title Large" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FFCalendar(rangeSelection: true, weekView: true, startOnMonday: true, rowHeight: 48.0, showHeader: false, monthsShown: 2, \
            cellRadius: 4.5, showOutsideDays: false, fixedWeeks: true, showNavigation: false, showWeekNumbers: true, bookedDates: [DateTime.parse('2026-11-20'), \
            DateTime.parse('2026-11-21')], titleStyle: FlutterFlowTheme.of(context).headlineSmall, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, \
            dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleLarge.override(color: Colors.white), \
            todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: \
            FlutterFlowTheme.of(context).bodyMedium, color: Color(0xFF123456), iconColor: FlutterFlowTheme.of(context).tertiary, initialDate: DateTime.tryParse('2026-11-13'), \
            classic: true, onChange: (range) => safeSetState(() {{ _ffValues['{id}'] = range; }})),")), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["rangeSelection"], &view["props"]["showHeader"], &view["props"]["calendarColor"]), (&json!(true), &json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "calendarStyle": null, "rangeSelection": null, "initialDate": null, "calendarColor": null, "iconColor": null, "weekView": null, "startOnMonday": null,
            "rowHeight": null, "showHeader": null, "monthsShown": null, "cellRadius": null, "showOutsideDays": null, "fixedWeeks": null, "showWeekNumbers": null,
            "showNavigation": null, "bookedDates": null, "titleStyle": null, "selectedDateStyle": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains(&format!("FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, \
            showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], \
            titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, \
            selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, \
            bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, \
            iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() {{ _ffValues['{id}'] = range; }})),")));
        set(&mut p, json!({ "rangeSelection": "Sometimes" })).unwrap();
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["rangeSelection"], json!("Sometimes"));
        let e = set(&mut p, json!({ "showHeader": 3 })).unwrap_err();
        assert!(e.contains("\"showHeader\" can't be 3"), "{e}");
    }

    /// The ⚙ of Initial Date, Booked Dates and Months Shown reach FFCalendar; a booked date Dart can't read is left out
    /// (not DateTime.parse, which throws); On Change actions run in onChange.
    #[test]
    fn variables_bad_dates_and_on_change_are_exported() {
        use crate::model::{Action, ActionFlow, Trigger, VarType, Variable};
        let mut p = Project::blank("Dates");
        p.app_state.push(Variable::new("day", VarType::DateTime, ""));
        p.app_state.push(Variable::new("count", VarType::Integer, "2"));
        let mut days = Variable::new("days", VarType::DateTime, "");
        days.is_list = true;
        p.app_state.push(days);
        let bind = |n: &mut Node, key: &str, name: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap()); };
        let mut bound = Node::new(Kind::Calendar);
        for (key, name) in [("initial", "day"), ("booked", "days"), ("months", "count")] { bind(&mut bound, key, name); }
        let mut typed = Node::new(Kind::Calendar);
        typed.props.spec.insert("booked".into(), "2026-11-20, it's".into());
        typed.flows.push(ActionFlow { trigger: Trigger::OnChanged, actions: vec![Action::ShowSnackBar { message: "Picked".into(), millis: 4000 }] });
        let id = typed.id;
        p.pages[0].root.children.extend([bound, typed]);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("monthsShown: (FFAppState().count).toInt(),") && code.contains("bookedDates: ((FFAppState().days) as List? ?? const []).map((e) => e is DateTime ? e : \
            DateTime.tryParse(e.toString())).whereType<DateTime>().toList(),") && code.contains("initialDate: FFAppState().day,"), "{code}");
        assert!(code.contains("bookedDates: [DateTime.parse('2026-11-20'), DateTime.tryParse('it\\'s')].whereType<DateTime>().toList(),"), "{code}");
        assert!(code.contains(&format!("onChange: (range) async {{\nsafeSetState(() {{ _ffValues['{id}'] = range; }});\n")) && code.contains("Picked"), "{code}");
    }
}
