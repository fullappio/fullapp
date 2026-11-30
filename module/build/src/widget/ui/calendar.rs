pub(crate) use crate::widget::calendar::*;
use crate::core::model::{Kind, Node, VarType};
use crate::editor::property::widget_specs::R;
use super::panel::{Editor, Row};
use crate::editor::tone::ff;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Calendar, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(calendar_panel))];
fn calendar_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    use crate::editor::property::widget_specs as ws;
    let id = ctx.id;
    let k = Kind::Calendar;
    let rows = ws::rows(k);
    let pick = |keys: &[&str]| -> Vec<R> { keys.iter().filter_map(|key| rows.iter().find(|r| r.key == *key).cloned()).collect() };
    let mut f = Form::begin(ui);
    fr::rows_in(ui, ctx, &mut f, &pick(&["style", "selection"]));
    let date_box = |ui: &mut egui::Ui, r: egui::Rect, text: &str, dim: bool| {
        ui.painter().rect_stroke(r, 8, egui::Stroke::new(1.0, color(ui, Role::FormChipEdge)), egui::StrokeKind::Inside);
        ui.painter().text(egui::pos2(r.left() + 17.0, r.center().y), egui::Align2::CENTER_CENTER, crate::render::icon_glyph("calendar_month"), crate::render::nav_icons::font(15.0), color(ui, Role::FormTextMuted));
        let color = if text != "Unset" { color(ui, Role::FormText) } else if dim { color(ui, Role::BuildPanelCalendarDim) } else { color(ui, Role::FormTextMuted) };
        let shown = if text == "Unset" { ff(text) } else { text.to_string() };
        let mut job = egui::text::LayoutJob::default();
        job.append(&shown, 0.0, egui::TextFormat { font_id: fr::font(13.0), color, italics: text == "Unset" && !dim, ..Default::default() });
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        ui.painter().galley(egui::pos2(r.left() + 33.0, r.center().y - galley.size().y / 2.0), galley, color);
    };
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Initial Date"), Some(("initial", VarType::DateTime)), id, ctx.bindings, ctx.choices);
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
    let cap = f.line();
    for (c, (label, key)) in [("Color", "color"), ("Icon Colors", "icon_color")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        fr::label_var(ui, x, cap, &ff(label), Some((key, VarType::Color)), id, ctx.bindings, ctx.choices);
        let cell = if c == 0 { f.left(cap + 19.0) } else { f.right(cap + 19.0) };
        if fr::bound_chip(ui, cell, key, VarType::Color, ctx.bindings) { continue; }
        let mut color = ws::color(ctx.props, k, key);
        if super::fine::color(ui, cell, egui::Id::new(("calendar-color", id, key)), &mut color, ctx.theme, crate::core::model::ColorRef::None, true) {
            ctx.props.spec.insert(key.into(), ws::encode_color(&color));
        }
    }
    fr::rows_in(ui, ctx, &mut f, &pick(&["week", "monday"]));
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Row Height"), Some(("row_h", VarType::Double)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "row_h", VarType::Double, ctx.bindings) {
        let shown = fr::decimal(ws::num(ctx.props, k, "row_h") as f64);
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("calendar-row-h", id)), &shown, 0.0) { ctx.props.spec.insert("row_h".into(), t); }
    }
    fr::rows_in(ui, ctx, &mut f, &pick(&["header", "months", "cell_radius", "outside", "fixed", "week_numbers", "nav"]));
    let cap = f.custom(12.0, 19.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, &ff("Booked Dates"), color(ui, Role::FormTextMuted));
    let cell = f.full(cap + 19.0);
    if !fr::bound_chip(ui, cell, "booked", VarType::DateTime, ctx.bindings) {
        date_box(ui, cell, "Unset", true);
    }
    for (title, key) in STYLE_SECTIONS {
        let shown = ff(title);
        let hid = egui::Id::new(("ff-head", id, shown.as_str()));
        if ui.data(|d| d.get_temp::<bool>(hid)).is_none() { ui.data_mut(|d| d.insert_temp(hid, false)); }
        f.end -= 1.0;
        if !fr::head(ui, &mut f, id, &shown) { continue; }
        f.end -= 6.0 - 5.0;
        let t = f.end + 12.0 + 19.0;
        let mut q = crate::editor::property::widget_specs::spec_style(ctx.props, k, key);
        *q.style_mut() = ws::text(ctx.props, k, key);
        let before = q.clone();
        let selected = key == "selected_style";
        let color = if selected { "White" } else if key == "dow_style" { "Secondary Text" } else { "Primary Text" };
        macro_rules! keys { ($($k:literal),*) => { match key { $($k => [Some(concat!($k, ".size")), Some(concat!($k, ".color")), Some(concat!($k, ".line_height")), Some(concat!($k, ".letter_spacing")), None],)* _ => [None; 5] } } }
        let keys = keys!("title_style", "dow_style", "date_style", "selected_style", "today_style", "booked_style", "inactive_style");
        let rows = super::text_rows::Rows { styling: false, align: !selected, max_lines: false, shadows: !selected, overflow: !selected, color, keys };
        let salt = 10 + STYLE_SECTIONS.iter().position(|(_, k2)| *k2 == key).unwrap_or(0) as u64;
        let mut bottom = super::text_rows::draw(ui, f.x, f.w, t, id, salt, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows);
        if selected {
            let rcap = bottom + 12.0;
            fr::label_var(ui, f.x, rcap, &ff("Border Radius"), Some(("selected_radius", VarType::Double)), id, ctx.bindings, ctx.choices);
            let cell = f.left(rcap + 19.0);
            if !fr::bound_chip(ui, cell, "selected_radius", VarType::Double, ctx.bindings) {
                let shown = ctx.props.spec.get("selected_radius").cloned().unwrap_or_default();
                if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("calendar-selected-radius", id)), &shown, 0.0) {
                    if t.is_empty() { ctx.props.spec.remove("selected_radius"); } else { ctx.props.spec.insert("selected_radius".into(), t); }
                }
            }
            let acap = cell.bottom() + 12.0;
            fr::label(ui, f.x, acap, &ff("Text Align"), fullapp_theme::color(ui, Role::FormTextMuted));
            crate::editor::property::text_panel::text_align(ui, egui::Rect::from_min_size(egui::pos2(f.x, acap + 19.0), egui::vec2(super::ff_rows::HALF, FIELD)), super::text_rows::block_id(id, salt), &mut q);
            bottom = acap + 19.0 + FIELD;
        }
        if q.style() != before.style() { ctx.props.spec.insert(key.into(), q.style().clone()); }
        let mut b2 = before.clone();
        *b2.style_mut() = q.style().clone();
        crate::editor::property::form_kit::store_spec_style(ctx.props, key, &b2, &q);
        f.end = bottom;
    }
    f.finish(ui);
}
pub(crate) fn icon_button(cx: &mut crate::render::layout::BuildCx, icon: &str, color: u32, padding: f64) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    use crate::render::layout::geom::{Alignment, Edges, Size};
    use crate::render::layout::tree::Paint;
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
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::export::codegen::style;
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{FlexSpec, MainAxisSize};
    use crate::render::layout::reserved;
    use crate::render::layout::style::{dart_span, BODY_MEDIUM};
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::{BoxShape, Decoration, Paint};
    use crate::render::layout::{BoxId, BuildCx};
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let on = |key: &str| ws::on(p, k, key);
    let row_h = ws::num(p, k, "row_h") as f64;
    let months = (ws::num(p, k, "months").round() as i64).clamp(1, MAX_MONTHS_DRAWN);
    let cell_radius = ws::num(p, k, "cell_radius") as f64;
    let classic = classic(p);
    let (monday, fixed, week_view, outside, week_numbers) = (on("monday"), on("fixed"), on("week"), on("outside"), on("week_numbers"));
    let (show_header, navigation) = (ws::text(p, k, "header") != "Hidden", on("nav"));
    let range = ws::text(p, k, "selection") == "Date Range";
    let spec_color = |cx: &BuildCx, key: &str| match ws::color(p, k, key) {
        crate::core::model::ColorRef::None => None,
        c => Some(cx.color(&c)),
    };
    let color = spec_color(cx, "color");
    let tint = color.unwrap_or(0xFF21_96F3);
    let icon_color = spec_color(cx, "icon_color").unwrap_or(crate::render::layout::forms::ON_SURFACE_VARIANT);
    let text_style = |key: &str| style(&ws::text(p, k, key));
    let selected_style = format!("{}.override(color: Colors.white)", text_style("selected_style"));
    let booked: Vec<i64> = ws::text(p, k, "booked").split(['\n', ',']).filter_map(parse_date).collect();
    let initial = parse_date(&ws::text(p, k, "initial")).unwrap_or_else(today);
    let (iy, im, _) = civil_from_days(initial);
    let picked = |v: Option<i64>| v.filter(|d| *d >= 1).map(|d| days_from_civil(iy, im, d));
    let rt = crate::render::layout::forms::rt_val(cx, n);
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
    cx.tree.node_mut(b).origin.flutter = crate::export::codegen::Names::STANDARD.calendar;
    b
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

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
        assert_eq!(month_grid(2020, 2, false, false, false, 1), (6, 0, 5));
        assert_eq!(month_grid(2020, 2, true, true, false, 1), (5, 0, 6));
        assert_eq!(month_grid(2020, 2, false, false, true, 12), (6, 14, 1));
    }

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
        let device = crate::editor::canvas::screen::Device { name: "T", w: 300.0, h: 900.0, kind: crate::editor::canvas::screen::DeviceKind::Desktop, island: false, foldable: false };
        let rows = crate::render::layout::dump::page_on(&p, &p.pages[0], &device).unwrap();
        let rect = |id: u64| rows.iter().find(|r| r.id == id && r.role == "outer").unwrap().rect;
        let first = rect(ids[0]);
        assert_eq!((first[2], first[3]), (300.0, 272.0));
        let second = rect(ids[1]);
        assert_eq!(second[3], 272.0 - 48.0 - 4.0);
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Calendar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::calendar::SPEC.props.len());
        assert_eq!((&props["rangeSelection"]["type"], &props["calendarStyle"]["choices"], &props["monthsShown"]["bindable"]),
            (&json!("boolean"), &json!(["modern", "classic"]), &json!("months")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Dates");
        let calendar = Node::new(Kind::Calendar);
        let id = calendar.id;
        p.pages[0].root.children.push(calendar);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "calendarStyle": "classic", "rangeSelection": true, "initialDate": "2026-11-13", "calendarColor": "#123456", "iconColor": "Tertiary",
            "weekView": true, "startOnMonday": true, "rowHeight": 48, "showHeader": false, "monthsShown": 2, "cellRadius": 4.5, "showOutsideDays": false, "fixedWeeks": true,
            "showWeekNumbers": true, "showNavigation": false, "bookedDates": "2026-11-20, 2026-11-21", "titleStyle": "Headline Small", "selectedDateStyle": "Title Large" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullCalendar(rangeSelection: true, weekView: true, startOnMonday: true, rowHeight: 48.0, showHeader: false, monthsShown: 2, \
            cellRadius: 4.5, showOutsideDays: false, fixedWeeks: true, showNavigation: false, showWeekNumbers: true, bookedDates: [DateTime.parse('2026-11-20'), \
            DateTime.parse('2026-11-21')], titleStyle: context.appTextStyles.headlineSmall, dayOfWeekStyle: context.appTextStyles.labelMedium, \
            dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.titleLarge.override(color: Colors.white), \
            todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: \
            context.appTextStyles.bodyMedium, color: Color(0xFF123456), iconColor: context.appColors.tertiary, initialDate: DateTime.tryParse('2026-11-13'), \
            classic: true, onChange: (range) => safeSetState(() {{ _values['{id}'] = range; }})),")), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["rangeSelection"], &view["props"]["showHeader"], &view["props"]["calendarColor"]), (&json!(true), &json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "calendarStyle": null, "rangeSelection": null, "initialDate": null, "calendarColor": null, "iconColor": null, "weekView": null, "startOnMonday": null,
            "rowHeight": null, "showHeader": null, "monthsShown": null, "cellRadius": null, "showOutsideDays": null, "fixedWeeks": null, "showWeekNumbers": null,
            "showNavigation": null, "bookedDates": null, "titleStyle": null, "selectedDateStyle": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, \
            showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], \
            titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, \
            selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, \
            bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, \
            iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() {{ _values['{id}'] = range; }})),")), "{}", crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text);
        set(&mut p, json!({ "rangeSelection": "Sometimes" })).unwrap();
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["rangeSelection"], json!("Sometimes"));
        let e = set(&mut p, json!({ "showHeader": 3 })).unwrap_err();
        assert!(e.contains("\"showHeader\" can't be 3"), "{e}");
    }

    #[test]
    fn variables_bad_dates_and_on_change_are_exported() {
        use crate::core::model::{Action, ActionFlow, Trigger, VarType, Variable};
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
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("monthsShown: (count).toInt(),") && code.contains("bookedDates: ((days) as List? ?? const []).map((e) => e is DateTime ? e : \
            DateTime.tryParse(e.toString())).whereType<DateTime>().toList(),") && code.contains("initialDate: day,"), "{code}");
        assert!(code.contains("bookedDates: [DateTime.parse('2026-11-20'), DateTime.tryParse('it\\'s')].whereType<DateTime>().toList(),"), "{code}");
        assert!(code.contains(&format!("onChange: (range) async {{\nsafeSetState(() {{ _values['{id}'] = range; }});\n")) && code.contains("Picked"), "{code}");
    }

    #[test]
    fn day_cells_are_the_tap_regions() {
        use crate::render::layout::{BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
        let mut p = Project::blank("Calendar");
        let mut cal = Node::new(Kind::Calendar);
        for (k, v) in [("initial", "2020-02-01"), ("fixed", "true"), ("row_h", "30")] {
            cal.props.spec.insert(k.into(), v.into());
        }
        let id = cal.id;
        p.pages[0].root.children.push(cal);
        let rt = crate::editor::canvas::editor_runtime(&p);
        let engine = crate::render::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(300.0, 600.0), padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
        let root = crate::render::layout::wrap::node(&mut cx, &p.pages[0].root, false).unwrap();
        crate::render::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(300.0, 600.0)));
        let days: Vec<i64> = cx.hits.iter().filter(|h| h.0 == id).map(|h| h.1).collect();
        assert_eq!(&days[..29], &(1..=29).collect::<Vec<_>>()[..]);
        let cell = |d: i64| cx.tree.global_rect(cx.hits.iter().find(|h| h.0 == id && h.1 == d).unwrap().2);
        let (sat, sun, mon) = (cell(1), cell(2), cell(3));
        assert!((sat.x - 6.0 * 300.0 / 7.0).abs() < 0.01 && sun.x == 0.0 && (mon.x - 300.0 / 7.0).abs() < 0.01, "{sat:?} {sun:?} {mon:?}");
        assert!(sun.y > sat.y && sun.y == mon.y, "{sat:?} {sun:?}");
    }
}
