//! Calendar in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FullCalendar, a home-made month grid (a helper
//! class of widgets.dart, no table_calendar package offline) with the panel's settings: Modern or Classic,
//! one date or a range, week view, Monday first, week numbers, outside days, fixed weeks, navigation, booked (reserved)
//! dates struck through, the months shown, the row height, the cells' radius, the colours and the seven text styles.
//! The page keeps the dates picked (`_values`, its Widget State value, crate::variable_sources). The helper class is
//! always in widgets.dart (crate::widgets::support::body). Its rows are spec rows (`ROWS`); the stored
//! `color`, `fill` and `radius` of a new calendar have no row and are never exported. Today's date is the app's, at run
//! time (the export doesn't depend on it).
//!
//! The ⚙ of Initial Date, Booked Dates and Months Shown are exported; a booked date Dart can't read is left out; On
//! Change actions (the agent's, an old project's: the panel offers none) run after the dates are kept.

use super::panel::{Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, style, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps, Trigger, VarType};
use crate::widget_specs::{h, r, F, R};
use serde_json::{json, Value};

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f5fe}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::DateTime, initial: None, focus: false }),
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Fixed Weeks", "Show Navigation", "Show Outside Days", "Show Week Numbers", "Start week on Monday", "Week View"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest capture: no card of its own, seven 40 dp columns (280 across).
    p.width_mode = SizeMode::Auto;
    *p.color_mut() = ColorRef::theme("Primary");
    *p.fill_mut() = ColorRef::None;
    *p.radius_mut() = 12.0;
}

/// The Calendar rows (right/strips/calendar), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    // 34-calendar/15-style-liste: Modern, Material (stored « Classic » by older projects).
    r("Style", "style", F::Choice(&["Modern", "Material"], "Modern")),
    r("Selection", "selection", F::Choice(&["Single Date", "Date Range"], "Single Date")),
    r("Initial Date", "initial", F::Text("")),
    h("Color", "color", F::Color("Primary")), h("Icon Colors", "icon_color", F::Color("Secondary Text")),
    r("Week View", "week", F::Switch(false)),
    r("Start week on Monday", "monday", F::Switch(false)),
    r("Row Height", "row_h", F::Num(40.0)),
    // 14-header-liste: Label, Dropdown (« Hidden » of older projects hides it).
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

/// Style (label, the agent's name).
const STYLES: &[(&str, &str)] = &[("Modern", "modern"), ("Material", "classic")];

/// Material (« Classic » before): round marks and today filled.
pub fn classic(p: &WidgetProps) -> bool { matches!(crate::widget_specs::text(p, Kind::Calendar, "style").as_str(), "Material" | "Classic") }

static PROPS: [PropSpec; 23] = [
    // Not `style`: the stored one is a text style.
    spec_prop!("calendarStyle", "Style", PropType::Choice(&["modern", "classic"]), SpecValue::Choice(STYLES), "style", None,
        "classic: round marks and today filled («calendar»'s classic); null: modern"),
    PropSpec { name: "rangeSelection", label: "Selection", ty: PropType::Bool, optional: true, help: "picks a date range (Date Range); false: one date (Single Date); null: false",
        binding: None, fields: &["spec.selection"], get: |p| choice_bool(p, "selection", "Date Range", "Single Date"),
        set: |p, v| set_choice_bool(p, "selection", "Date Range", "Single Date", "rangeSelection", v), ff: None, dart: None },
    spec_prop!("initialDate", "Initial Date", PropType::Text, SpecValue::Text, "initial", Some("initial"),
        "the month shown first, a date as DateTime.tryParse reads it (2026-11-13); null or empty: today; its ⚙: a date, or a text read as one"),
    // Not `color`: the stored one is a text colour.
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

/// The Calendar section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(calendar_panel))];

/// The style sections, folded (34-calendar/05-panneau-bas), and what each shows open (06, 07): the text rows; Selected
/// Date Style also its Border Radius ⚙.
const STYLE_SECTIONS: [(&str, &str); 7] = [("Title Style", "title_style"), ("Day of Week Style", "dow_style"), ("Date Style", "date_style"),
    ("Selected Date Style", "selected_style"), ("Today Date Style", "today_style"), ("Booked Date Style", "booked_style"), ("Inactive Date Style", "inactive_style")];

/// The Calendar section (34-calendar/03 … 07): Style, Selection, Initial Date ⚙ (a date box, « Unset »), Color ⚙ |
/// Icon Colors ⚙, Week View ⚙, Start week on Monday ⚙, Row Height ⚙ (a half), Header, Months Shown ⚙ | Cell Radius ⚙,
/// Show Outside Days ⚙, Fixed Weeks ⚙, Show Week Numbers ⚙, Show Navigation ⚙, Booked Dates (« Unset »), then the seven
/// style sections, folded.
fn calendar_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    use crate::widget_specs as ws;
    let id = ctx.id;
    let k = Kind::Calendar;
    let rows = ws::rows(k);
    let pick = |keys: &[&str]| -> Vec<R> { keys.iter().filter_map(|key| rows.iter().find(|r| r.key == *key).cloned()).collect() };
    let mut f = Form::begin(ui);
    fr::rows_in(ui, ctx, &mut f, &pick(&["style", "selection"]));
    // Initial Date ⚙: a date box, its calendar and « Unset » in italic while unset.
    let date_box = |ui: &mut egui::Ui, r: egui::Rect, text: &str, dim: bool| {
        ui.painter().rect_stroke(r, 8, egui::Stroke::new(1.0, egui::Color32::from_rgb(0x23, 0x27, 0x2C)), egui::StrokeKind::Inside);
        ui.painter().text(egui::pos2(r.left() + 17.0, r.center().y), egui::Align2::CENTER_CENTER, crate::render::icon_glyph("calendar_month"), crate::nav_icons::font(15.0), fr::MUTED);
        // Initial Date's « Unset » in italic (34-calendar/03), Booked Dates' upright.
        // Booked Dates' dimmer (34-calendar/05).
        let color = if text != "Unset" { fr::TEXT } else if dim { egui::Color32::from_rgb(0x5D, 0x63, 0x6A) } else { fr::MUTED };
        let mut job = egui::text::LayoutJob::default();
        job.append(text, 0.0, egui::TextFormat { font_id: fr::font(13.0), color, italics: text == "Unset" && !dim, ..Default::default() });
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        ui.painter().galley(egui::pos2(r.left() + 33.0, r.center().y - galley.size().y / 2.0), galley, color);
    };
    let cap = f.line();
    fr::label_var(ui, f.x, cap, "Initial Date", Some(("initial", VarType::DateTime)), id, ctx.bindings, ctx.choices);
    let cell = f.full(cap + 19.0);
    if !fr::bound_chip(ui, cell, "initial", VarType::DateTime, ctx.bindings) {
        let mut text = ws::text(ctx.props, k, "initial");
        let edit = egui::Id::new(("calendar-initial", id));
        if text.trim().is_empty() && !ui.memory(|m| m.has_focus(edit)) {
            date_box(ui, cell, "Unset", false);
            if ui.interact(cell, edit.with("click"), egui::Sense::click()).clicked() { ui.memory_mut(|m| m.request_focus(edit)); }
        } else if fr::text_field(ui, cell, edit, &mut text, "", 0.0).changed() {
            ctx.props.spec.insert("initial".into(), text);
        }
    }
    // Color ⚙ | Icon Colors ⚙, their names in regular (34-calendar/03).
    let cap = f.line();
    for (c, (label, key)) in [("Color", "color"), ("Icon Colors", "icon_color")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        fr::label_var(ui, x, cap, label, Some((key, VarType::Color)), id, ctx.bindings, ctx.choices);
        let cell = if c == 0 { f.left(cap + 19.0) } else { f.right(cap + 19.0) };
        if fr::bound_chip(ui, cell, key, VarType::Color, ctx.bindings) { continue; }
        let mut color = ws::color(ctx.props, k, key);
        if super::fine::color(ui, cell, egui::Id::new(("calendar-color", id, key)), &mut color, ctx.theme, crate::model::ColorRef::None, true) {
            ctx.props.spec.insert(key.into(), ws::encode_color(&color));
        }
    }
    fr::rows_in(ui, ctx, &mut f, &pick(&["week", "monday"]));
    // Row Height ⚙, a half.
    let cap = f.line();
    fr::label_var(ui, f.x, cap, "Row Height", Some(("row_h", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "row_h", VarType::Double, ctx.bindings) {
        let shown = fr::decimal(ws::num(ctx.props, k, "row_h") as f64);
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("calendar-row-h", id)), &shown, 0.0) { ctx.props.spec.insert("row_h".into(), t); }
    }
    fr::rows_in(ui, ctx, &mut f, &pick(&["header", "months", "cell_radius", "outside", "fixed", "week_numbers", "nav"]));
    // Booked Dates: its box (a list of dates only a variable sets), dimmer.
    let cap = f.custom(12.0, 19.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Booked Dates", fr::MUTED);
    let cell = f.full(cap + 19.0);
    if !fr::bound_chip(ui, cell, "booked", VarType::DateTime, ctx.bindings) {
        date_box(ui, cell, "Unset", true);
    }
    for (title, key) in STYLE_SECTIONS {
        let hid = egui::Id::new(("ff-head", id, title));
        if ui.data(|d| d.get_temp::<bool>(hid)).is_none() { ui.data_mut(|d| d.insert_temp(hid, false)); }
        // The heads 53 apart (34-calendar/05-panneau-bas).
        f.end -= 1.0;
        if !fr::head(ui, &mut f, id, title) { continue; }
        f.end -= 6.0 - 5.0;
        let t = f.end + 12.0 + 19.0;
        let mut q = crate::widget_specs::spec_style(ctx.props, k, key);
        *q.style_mut() = ws::text(ctx.props, k, key);
        let before = q.clone();
        let selected = key == "selected_style";
        let color = if selected { "White" } else if key == "dow_style" { "Secondary Text" } else { "Primary Text" };
        // Font Size ⚙, Text Color ⚙, Line Height ⚙, Letter Spacing ⚙ (06, 07), each the style's own variable.
        macro_rules! keys { ($($k:literal),*) => { match key { $($k => [Some(concat!($k, ".size")), Some(concat!($k, ".color")), Some(concat!($k, ".line_height")), Some(concat!($k, ".letter_spacing")), None],)* _ => [None; 5] } } }
        let keys = keys!("title_style", "dow_style", "date_style", "selected_style", "today_style", "booked_style", "inactive_style");
        let rows = super::text_rows::Rows { styling: false, align: !selected, max_lines: false, shadows: !selected, overflow: !selected, color, keys };
        let salt = 10 + STYLE_SECTIONS.iter().position(|(_, k2)| *k2 == key).unwrap_or(0) as u64;
        let mut bottom = super::text_rows::draw(ui, f.x, f.w, t, id, salt, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows);
        if selected {
            // Border Radius ⚙ (a half), then Text Align.
            let rcap = bottom + 12.0;
            fr::label_var(ui, f.x, rcap, "Border Radius", Some(("selected_radius", VarType::Double)), id, ctx.bindings, ctx.choices);
            let cell = f.left(rcap + 19.0);
            if !fr::bound_chip(ui, cell, "selected_radius", VarType::Double, ctx.bindings) {
                let shown = ctx.props.spec.get("selected_radius").cloned().unwrap_or_default();
                if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("calendar-selected-radius", id)), &shown, 0.0) {
                    if t.is_empty() { ctx.props.spec.remove("selected_radius"); } else { ctx.props.spec.insert("selected_radius".into(), t); }
                }
            }
            let acap = cell.bottom() + 12.0;
            fr::label(ui, f.x, acap, "Text Align", fr::MUTED);
            crate::text_panel::text_align(ui, egui::Rect::from_min_size(egui::pos2(f.x, acap + 19.0), egui::vec2(super::ff_rows::HALF, FIELD)), super::text_rows::block_id(id, salt), &mut q);
            bottom = acap + 19.0 + FIELD;
        }
        if q.style() != before.style() { ctx.props.spec.insert(key.into(), q.style().clone()); }
        let mut b2 = before.clone();
        *b2.style_mut() = q.style().clone();
        crate::form_kit::store_spec_style(ctx.props, key, &b2, &q);
        f.end = bottom;
    }
    f.finish(ui);
}

/// A style section's text style: its theme style, with what its rows changed (size, colour, family, weight, line
/// height, letter spacing, styling: crate::widget_specs::spec_style under `key`), else `extra` over it.
fn look(g: &Gen, p: &WidgetProps, key: &str, extra: &str) -> String {
    let name = crate::widget_specs::text(p, Kind::Calendar, key);
    let mut q = crate::widget_specs::spec_style(p, Kind::Calendar, key);
    *q.style_mut() = name.clone();
    let prefix = format!("{key}.");
    if !p.spec.keys().any(|k| k.starts_with(&prefix)) {
        return if extra.is_empty() { style(&name) } else { format!("{}.override({extra})", style(&name)) };
    }
    if *q.color() == crate::model::ColorRef::None && !extra.is_empty() { *q.color_mut() = crate::model::ColorRef::Custom([255, 255, 255, 255]); }
    g.text_style_code(&q, &name)
}

/// A two-choice row (Selection, Header: spec `key`) as FullCalendar's switch: true for `on`, false for `off`, null while
/// unset, else the stored text.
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

/// `FullCalendar(rangeSelection: …, …, inactiveDateStyle: …, color: …, iconColor: …, initialDate: …, classic: true,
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
    // Initial Date, or its variable (⚙): a date as it is, another value read as text.
    match (crate::bindings::dart_value(g.project, p, "initial"), var_type("initial")) {
        (Some(v), Some((VarType::DateTime, false))) => c = c.arg("initialDate", v),
        (Some(v), _) => c = c.arg("initialDate", format!("DateTime.tryParse(({v}).toString())")),
        (None, _) if !initial.trim().is_empty() => c = c.arg("initialDate", format!("DateTime.tryParse({})", dart_str(initial.trim()))),
        _ => {}
    }
    if classic(p) { c = c.arg("classic", "true"); }
    // On Change (the agent's, an old project's): its actions after the dates are kept.
    if n.flows.iter().any(|f| f.trigger == Trigger::OnChanged && !f.actions.is_empty()) {
        let body = g.callback_body(n, &[Trigger::OnChanged], "range");
        return c.arg("onChange", format!("(range) async {{\n{body}}}"));
    }
    c.arg("onChange", format!("(range) => safeSetState(() {{ _values['{}'] = range; }})", n.id))
}

/// Days from 1970-01-01 to a civil date (Howard Hinnant's `days_from_civil`). Like Dart's `DateTime(y, m, d)`, a
/// month or a day out of range rolls over (`DateTime(2020, 13, 0)` is 2020-12-31).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468 + d - 1
}

/// The civil date (year, month, day) of a day count from 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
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

/// Dart's `weekday` of a day count: Monday 1 … Sunday 7 (1970-01-01 was a Thursday).
fn weekday(days: i64) -> i64 {
    (days + 3).rem_euclid(7) + 1
}

/// Today, as a day count (`DateTime.now()`: the system clock's date).
fn today() -> i64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    now.div_euclid(86400)
}

/// `DateTime.tryParse` of a date as the panel or the agent types it (`2026-11-13`, optionally followed by a time):
/// its day count, `None` for anything else.
fn parse_date(t: &str) -> Option<i64> {
    let t = t.trim();
    let b = t.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' || (b.len() > 10 && !matches!(b[10], b'T' | b't' | b' ')) {
        return None;
    }
    let (y, m, d) = (t[0..4].parse::<i64>().ok()?, t[5..7].parse::<i64>().ok()?, t[8..10].parse::<i64>().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
}

/// `_FFCalendarState._week`: the ISO 8601 week of a day.
fn iso_week(days: i64) -> i64 {
    let thursday = days + 4 - weekday(days);
    let (y, _, _) = civil_from_days(thursday);
    let first = days_from_civil(y, 1, 4);
    1 + (thursday - (first + 4 - weekday(first))) / 7
}

/// The cells FullCalendar lays out for month `(year, month)` (`_FFCalendarState._month`): `(offset, start cell,
/// weeks)`, the first day's column (Sunday or Monday first), the first cell shown (Week View: the focused day's
/// week) and the weeks (6 with Fixed Weeks, 1 in Week View).
fn month_grid(year: i64, month: i64, monday: bool, fixed: bool, week_view: bool, focused_day: i64) -> (i64, i64, i64) {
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

/// Material 3's `IconButton(icon: Icon(icon, color:), padding:)` (icon_button.dart `_IconButtonM3`, a
/// `ButtonStyleButton`): `_InputPadding(48 × 48 on a phone)` › `ConstrainedBox(min 40 × 40)` › `Material(transparent)`
/// › `InkWell` › `Padding(padding)` › `Align(center, widthFactor: 1, heightFactor: 1)` › the 24 dp icon.
pub(super) fn icon_button(cx: &mut crate::layout::BuildCx, icon: &str, color: u32, padding: f64) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    use crate::layout::geom::{Alignment, Edges, Size};
    use crate::layout::tree::Paint;
    let icon = super::icon::icon_box(cx, icon, 24.0, color);
    let align = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(icon));
    let padded = compose::padding(&mut cx.tree, Edges::all(padding), Some(align));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(padded), "InkWell");
    let material = compose::material(&mut cx.tree, MaterialSpec::default(), Some(ink));
    let constrained = compose::constrained_box(&mut cx.tree, cx.platform.button_constraints(Size::new(40.0, 40.0)), Some(material));
    let b = compose::input_padding(&mut cx.tree, cx.platform.tap_target(), Some(constrained));
    cx.tree.node_mut(b).origin.flutter = "IconButton";
    b
}

/// `Color.withOpacity`: the alpha replaced by `opacity` (on 8 bits).
pub(super) fn with_opacity(c: u32, opacity: f64) -> u32 {
    ((255.0 * opacity).round() as u32) << 24 | (c & 0x00FF_FFFF)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.18): FullCalendar as widgets/dart_helpers.rs writes it
/// (`CALENDAR_HELPER`), with the arguments `code()` writes. A `Column(min)` of the months shown (from the focused
/// month: the Initial Date's, else today's), each `_month` a `Column(min)` of
/// - the header `Row` (unless hidden): `IconButton(icon: Icon(Icons.chevron_left, color: iconColor))`,
///   `Expanded(Text('<Month> <year>', textAlign: center, style: titleStyle))`, the right `IconButton`; the buttons
///   on the first month only, with Show Navigation;
/// - the days of the week: `Row([SizedBox(width: 28) with week numbers, Expanded(Center(Text('S'…, style:
///   dayOfWeekStyle))) × 7])`, Monday first when set;
/// - a `Row` per week (6 with Fixed Weeks, the focused day's alone in Week View): the ISO week in `SizedBox(width:
///   28) › Center › Text`, then 7 `Expanded` cells, `Container(height: rowHeight, margin: all(2), decoration:
///   BoxDecoration(…)) › Center › Text(day)`, or `SizedBox(height: rowHeight)` for a day out of the month when the
///   outside days are hidden.
///
/// A cell's decoration and text style are the helper's: a picked range's ends filled with Color and their day in
/// the Selected Date Style (white), the days between on Color at 25 %, today framed by Color (Modern) or on Color at
/// 45 % (Classic: circles); out of the month the Inactive Date Style, a booked day the Booked Date Style, today the
/// Today Date Style. Today is the system's date (the app's `DateTime.now()`); the days picked are the preview's
/// (`RtVal.sel`, `.num`: days of the first month shown, as the canvas's taps keep them).
/// The months the canvas and the preview draw at most (`build`).
const MAX_MONTHS_DRAWN: i64 = 36;

pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::codegen::style;
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::{Axis, Edges};
    use crate::layout::prim::{FlexSpec, MainAxisSize};
    use crate::layout::reserved;
    use crate::layout::style::{dart_span, BODY_MEDIUM};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{Border, BoxShape, Decoration, Paint};
    use crate::layout::{BoxId, BuildCx};
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let on = |key: &str| ws::on(p, k, key);
    let row_h = ws::num(p, k, "row_h") as f64;
    // At most three years drawn (the export keeps the value typed): Months Shown 100000 built 100000 months of cells,
    // 20 GB, and the builder was killed. Three years are already far below the screen.
    let months = (ws::num(p, k, "months").round() as i64).clamp(1, MAX_MONTHS_DRAWN);
    let cell_radius = ws::num(p, k, "cell_radius") as f64;
    let classic = classic(p);
    let (monday, fixed, week_view, outside, week_numbers) = (on("monday"), on("fixed"), on("week"), on("outside"), on("week_numbers"));
    let (show_header, navigation) = (ws::text(p, k, "header") != "Hidden", on("nav"));
    let range = ws::text(p, k, "selection") == "Date Range";
    let spec_color = |cx: &BuildCx, key: &str| match ws::color(p, k, key) {
        crate::model::ColorRef::None => None,
        c => Some(cx.color(&c)),
    };
    // `widget.color`, `Colors.blue` where the helper falls back to it.
    let color = spec_color(cx, "color");
    let tint = color.unwrap_or(0xFF21_96F3);
    // `Icon(color: iconColor)`, else the IconButton's foreground (`_IconButtonDefaultsM3`: onSurfaceVariant).
    let icon_color = spec_color(cx, "icon_color").unwrap_or(crate::layout::forms::ON_SURFACE_VARIANT);
    let text_style = |key: &str| style(&ws::text(p, k, key));
    let selected_style = format!("{}.override(color: Colors.white)", text_style("selected_style"));
    let booked: Vec<i64> = ws::text(p, k, "booked").split(['\n', ',']).filter_map(parse_date).collect();
    // The focused day: the Initial Date (else today), then the last day picked (`_tap`: `focused = d`).
    let initial = parse_date(&ws::text(p, k, "initial")).unwrap_or_else(today);
    let (iy, im, _) = civil_from_days(initial);
    let picked = |v: Option<i64>| v.filter(|d| *d >= 1).map(|d| days_from_civil(iy, im, d));
    let rt = crate::layout::forms::rt_val(cx, n);
    let start = picked(rt.and_then(|v| v.sel).map(|d| d as i64));
    let end = if range { picked(rt.and_then(|v| v.num).map(|d| d as i64)).filter(|_| start.is_some()) } else { None };
    let (fy, fm, fd) = civil_from_days(end.or(start).unwrap_or(initial));
    let now = today();
    let column_min = |cx: &mut BuildCx, kids: &[BoxId]| {
        compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, kids)
    };
    let text = |cx: &mut BuildCx, style: &str, s: String, align: TextAlign| {
        let span = dart_span(cx, style, s, BODY_MEDIUM);
        reserved::span_text(cx, span, align, None)
    };
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    // 34-calendar/01-ajout: two letters a day.
    let labels: [&str; 7] = if monday { ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] } else { ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] };
    let mut blocks = Vec::new();
    for m in 0..months {
        let (year, month, _) = civil_from_days(days_from_civil(fy, fm + m, 1));
        let first = m == 0;
        let mut rows = Vec::new();
        if show_header {
            let mut kids = Vec::new();
            if navigation && first {
                kids.push(icon_button(cx, "chevron_left", icon_color, 8.0));
            }
            let title = text(cx, &text_style("title_style"), format!("{} {year}", MONTHS[(month - 1) as usize]), TextAlign::Center);
            kids.push(compose::expanded(&mut cx.tree, 1, title));
            if navigation && first {
                kids.push(icon_button(cx, "chevron_right", icon_color, 8.0));
            }
            rows.push(compose::flex(&mut cx.tree, FlexSpec::default(), &kids));
        }
        let mut kids = Vec::new();
        if week_numbers {
            kids.push(compose::sized_box(&mut cx.tree, Some(28.0), None, None));
        }
        for l in labels {
            let t = text(cx, &text_style("dow_style"), l.to_string(), TextAlign::Start);
            let c = compose::center(&mut cx.tree, Some(t));
            kids.push(compose::expanded(&mut cx.tree, 1, c));
        }
        rows.push(compose::flex(&mut cx.tree, FlexSpec::default(), &kids));
        let (offset, start_cell, weeks) = month_grid(year, month, monday, fixed, week_view, fd);
        let first_day = days_from_civil(year, month, 1);
        for w in 0..weeks {
            let mut kids = Vec::new();
            if week_numbers {
                let number = iso_week(first_day + start_cell + w * 7 - offset + 3);
                let t = text(cx, &text_style("dow_style"), number.to_string(), TextAlign::Start);
                let c = compose::center(&mut cx.tree, Some(t));
                kids.push(compose::sized_box(&mut cx.tree, Some(28.0), None, Some(c)));
            }
            for i in 0..7 {
                let day = first_day + start_cell + w * 7 + i - offset;
                let (_, day_month, day_of_month) = civil_from_days(day);
                let in_month = day_month == month;
                let cell = if !in_month && !outside {
                    compose::sized_box(&mut cx.tree, None, Some(row_h), None)
                } else {
                    let edge = start == Some(day) || end == Some(day);
                    let selected = edge || matches!((start, end), (Some(a), Some(b)) if day > a && day < b);
                    let is_today = day == now;
                    let is_booked = booked.contains(&day);
                    let fill = if edge {
                        color
                    } else if selected {
                        Some(with_opacity(tint, 0.25))
                    } else if is_today {
                        // Today filled lightly (Modern: a fifth of the colour, 01-ajout), Material darker.
                        Some(with_opacity(tint, if classic { 0.45 } else { 0.2 }))
                    } else {
                        None
                    };
                    let decoration = Decoration {
                        color: fill,
                        border: None,
                        shape: if classic { BoxShape::Circle } else { BoxShape::Rectangle },
                        border_radius: (!classic).then_some([cell_radius; 4]),
                        ..Decoration::default()
                    };
                    let style = if is_booked {
                        text_style("booked_style")
                    } else if edge {
                        selected_style.clone()
                    } else if !in_month {
                        text_style("inactive_style")
                    } else if is_today {
                        text_style("today_style")
                    } else {
                        text_style("date_style")
                    };
                    let t = text(cx, &style, day_of_month.to_string(), TextAlign::Start);
                    let c = compose::center(&mut cx.tree, Some(t));
                    let b = compose::container(&mut cx.tree, ContainerSpec {
                        height: Some(row_h),
                        margin: Some(Edges::all(2.0)),
                        decoration: Some(decoration),
                        child: Some(c),
                        ..ContainerSpec::default()
                    });
                    let tap = compose::proxy(&mut cx.tree, Paint::None, Some(b), "GestureDetector");
                    // A tap picks the day (`RtVal.sel` / `.num`: a day of the first month shown, as `picked` reads it).
                    let relative = day - days_from_civil(iy, im, 1) + 1;
                    if relative >= 1 {
                        cx.hits.push((n.id, relative, tap));
                    }
                    tap
                };
                kids.push(compose::expanded(&mut cx.tree, 1, cell));
            }
            rows.push(compose::flex(&mut cx.tree, FlexSpec::default(), &kids));
        }
        blocks.push(column_min(cx, &rows));
    }
    let b = column_min(cx, &blocks);
    cx.tree.node_mut(b).origin.flutter = crate::codegen::Names::STANDARD.calendar;
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    /// The dates FullCalendar computes with Dart's `DateTime`: rolled-over months and days, weekdays, ISO weeks (2021-01-01
    /// is in week 53 of 2020, 2020-12-31 too, 2021-01-04 in week 1), `DateTime.tryParse` of the panel's dates.
    #[test]
    fn dates_follow_dart() {
        use super::{civil_from_days, days_from_civil, iso_week, month_grid, parse_date, weekday};
        assert_eq!(civil_from_days(days_from_civil(2020, 13, 0)), (2020, 12, 31));
        assert_eq!(civil_from_days(days_from_civil(2020, 3, 0)), (2020, 2, 29));
        assert_eq!(weekday(days_from_civil(2020, 2, 1)), 6);
        assert_eq!([iso_week(days_from_civil(2021, 1, 1)), iso_week(days_from_civil(2020, 12, 31)), iso_week(days_from_civil(2021, 1, 4))], [53, 53, 1]);
        assert_eq!(iso_week(days_from_civil(2026, 7, 15)), 29);
        assert_eq!(parse_date(" 2026-11-20 "), Some(days_from_civil(2026, 11, 20)));
        assert_eq!(parse_date("2026-11-20T10:00:00"), Some(days_from_civil(2026, 11, 20)));
        assert_eq!((parse_date("it's"), parse_date("2026-13-01"), parse_date("2026-11-20x")), (None, None, None));
        // February 2020 starts on a Saturday: 6 cells before it (Sunday first), 5 (Monday first); 5 weeks, 6 fixed, the
        // 12th's week alone in Week View (cells 14 to 20).
        assert_eq!(month_grid(2020, 2, false, false, false, 1), (6, 0, 5));
        assert_eq!(month_grid(2020, 2, true, true, false, 1), (5, 0, 6));
        assert_eq!(month_grid(2020, 2, false, false, true, 12), (6, 14, 1));
    }

    /// The calendar's box (`Column(min)` of its months): the room's width; a month's header row as high as its
    /// IconButtons (48), the days of the week, each week `rowHeight + 4` (the cells' margin); the second month's header
    /// without buttons is the title's line; a week whose days are all hidden is `rowHeight` high.
    #[test]
    fn the_calendar_box_follows_ffcalendar() {
        let calendar = |pairs: &[(&str, &str)]| {
            let mut n = Node::new(Kind::Calendar);
            for (k, v) in pairs {
                n.props.spec.insert((*k).into(), (*v).into());
            }
            n
        };
        let mut p = Project::blank("Dates");
        let fixed = calendar(&[("initial", "2020-02-01"), ("fixed", "true"), ("row_h", "30")]);
        let hidden = calendar(&[("initial", "2020-02-01"), ("fixed", "true"), ("row_h", "30"), ("outside", "false"), ("header", "Hidden")]);
        let ids = [fixed.id, hidden.id];
        p.pages[0].root.children = vec![fixed, hidden];
        p.pages[0].app_bar = None;
        p.pages[0].safe_area = false;
        let device = crate::screen::Device { name: "T", w: 300.0, h: 900.0, kind: crate::screen::DeviceKind::Desktop, island: false };
        let rows = crate::layout::dump::page_on(&p, &p.pages[0], &device).unwrap();
        let rect = |id: u64| rows.iter().find(|r| r.id == id && r.role == "outer").unwrap().rect;
        let first = rect(ids[0]);
        // T6 calendar/fixed_weeks: 272 = 48 + the days of the week (Label Medium) + 6 × 34.
        assert_eq!((first[2], first[3]), (300.0, 272.0));
        let second = rect(ids[1]);
        // Without header: the days of the week, five weeks of 34 and the sixth (all in March, hidden) of 30.
        assert_eq!(second[3], 272.0 - 48.0 - 4.0);
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Calendar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["rangeSelection"]["type"], &props["calendarStyle"]["choices"], &props["monthsShown"]["bindable"]),
            (&json!("boolean"), &json!(["modern", "classic"]), &json!("months")));
    }

    /// The agent's look, selection, switches, sizes, dates, colours and styles reach FullCalendar; null gives the rows'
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullCalendar(rangeSelection: true, weekView: true, startOnMonday: true, rowHeight: 48.0, showHeader: false, monthsShown: 2, \
            cellRadius: 4.5, showOutsideDays: false, fixedWeeks: true, showNavigation: false, showWeekNumbers: true, bookedDates: [DateTime.parse('2026-11-20'), \
            DateTime.parse('2026-11-21')], titleStyle: context.appTextStyles.headlineSmall, dayOfWeekStyle: context.appTextStyles.labelMedium, \
            dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.titleLarge.override(color: Colors.white), \
            todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: \
            context.appTextStyles.bodyMedium, color: Color(0xFF123456), iconColor: context.appColors.tertiary, initialDate: DateTime.tryParse('2026-11-13'), \
            classic: true, onChange: (range) => safeSetState(() {{ _values['{id}'] = range; }})),")), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["rangeSelection"], &view["props"]["showHeader"], &view["props"]["calendarColor"]), (&json!(true), &json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "calendarStyle": null, "rangeSelection": null, "initialDate": null, "calendarColor": null, "iconColor": null, "weekView": null, "startOnMonday": null,
            "rowHeight": null, "showHeader": null, "monthsShown": null, "cellRadius": null, "showOutsideDays": null, "fixedWeeks": null, "showWeekNumbers": null,
            "showNavigation": null, "bookedDates": null, "titleStyle": null, "selectedDateStyle": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, \
            showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], \
            titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, \
            selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, \
            bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, \
            iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() {{ _values['{id}'] = range; }})),")), "{}", crate::codegen::widgets_page_file(&p, &p.pages[0]).text);
        set(&mut p, json!({ "rangeSelection": "Sometimes" })).unwrap();
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["rangeSelection"], json!("Sometimes"));
        let e = set(&mut p, json!({ "showHeader": 3 })).unwrap_err();
        assert!(e.contains("\"showHeader\" can't be 3"), "{e}");
    }

    /// The ⚙ of Initial Date, Booked Dates and Months Shown reach FullCalendar; a booked date Dart can't read is left out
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("monthsShown: (count).toInt(),") && code.contains("bookedDates: ((days) as List? ?? const []).map((e) => e is DateTime ? e : \
            DateTime.tryParse(e.toString())).whereType<DateTime>().toList(),") && code.contains("initialDate: day,"), "{code}");
        assert!(code.contains("bookedDates: [DateTime.parse('2026-11-20'), DateTime.tryParse('it\\'s')].whereType<DateTime>().toList(),"), "{code}");
        assert!(code.contains(&format!("onChange: (range) async {{\nsafeSetState(() {{ _values['{id}'] = range; }});\n")) && code.contains("Picked"), "{code}");
    }

    /// The day cells the new engine lays out are the preview's tap regions (`BuildCx::hits`, read by canvas.rs): one
    /// per day shown, in order, each the cell's box.
    #[test]
    fn day_cells_are_the_tap_regions() {
        use crate::layout::{BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
        let mut p = Project::blank("Calendar");
        let mut cal = Node::new(Kind::Calendar);
        for (k, v) in [("initial", "2020-02-01"), ("fixed", "true"), ("row_h", "30")] {
            cal.props.spec.insert(k.into(), v.into());
        }
        let id = cal.id;
        p.pages[0].root.children.push(cal);
        let rt = crate::canvas::editor_runtime(&p);
        let engine = crate::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(300.0, 600.0), padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
        let root = crate::layout::wrap::node(&mut cx, &p.pages[0].root, false).unwrap();
        crate::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(300.0, 600.0)));
        let days: Vec<i64> = cx.hits.iter().filter(|h| h.0 == id).map(|h| h.1).collect();
        // February 2020 (29 days) then the first days of March in the six weeks.
        assert_eq!(&days[..29], &(1..=29).collect::<Vec<_>>()[..]);
        // 2020-02-01 is a Saturday (the last column), the 2nd a Sunday (the first column of the next week), the 3rd a
        // Monday; each cell is `Container(height: 30, margin: 2)` in a seventh of the width.
        let cell = |d: i64| cx.tree.global_rect(cx.hits.iter().find(|h| h.0 == id && h.1 == d).unwrap().2);
        let (sat, sun, mon) = (cell(1), cell(2), cell(3));
        assert!((sat.x - 6.0 * 300.0 / 7.0).abs() < 0.01 && sun.x == 0.0 && (mon.x - 300.0 / 7.0).abs() < 0.01, "{sat:?} {sun:?} {mon:?}");
        assert!(sun.y > sat.y && sun.y == mon.y, "{sat:?} {sun:?}");
    }
}
