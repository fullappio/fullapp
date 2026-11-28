pub(crate) use crate::widget::chart::*;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, VarType, WidgetProps};
use crate::editor::property::widget_specs::{F, R};
use egui::{FontId, RichText, Sense, Ui};
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Chart, panel: &PANEL, sections: &[
        super::panel::Section::Titled("Chart Properties", "width height legend", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Chart Properties")))]),
        super::panel::Section::When(|p| crate::editor::property::widget_specs::on(p, Kind::Chart, "legend_on"), &[super::panel::Section::Titled("Legend Properties", "legend alignment", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Legend Properties")))])]),
        super::panel::Section::Titled("Chart Styling Properties", "background grid border tooltip axis bounds", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Chart Styling Properties")))]),
        super::panel::Section::Titled("X Axis Properties", "folded x axis title labels", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "X Axis Properties")))]),
        super::panel::Section::Titled("Y Axis Properties", "folded y axis title labels", &[Row::Editor(Editor::Custom(|ui, ctx| chart_section(ui, ctx, "Y Axis Properties")))]),
    ], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(series_panel))];
pub(crate) fn data_source(ui: &mut Ui, p: &mut WidgetProps, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice], row: &R, salt: (&str, u64, &str)) {
    use crate::editor::property::widget_specs as ws;
    let (k, key) = (Kind::Chart, row.key);
    let tint = color(ui, Role::TextMuted);
    ui.label(RichText::new(ff(row.label)).color(tint).size(12.5));
    let current = ws::text(p, k, key);
    let bound = bindings.get(key).map(|b| b.name.clone());
    let typed = bound.is_none() && !current.trim().is_empty();
    let shown = bound.clone().unwrap_or_else(|| if typed { ff("Values") } else { ff("Unset") });
    let lists: Vec<&crate::core::bindings::Choice> = choices.iter().filter(|c| c.is_list && matches!(c.ty, VarType::Double | VarType::Integer)).collect();
    crate::editor::property::dropdown(ui, &shown, |ui| {
        if ui.selectable_label(!typed && bound.is_none(), ff("Unset")).clicked() { p.spec.remove(key); bindings.remove(key); ui.close(); }
        for c in &lists {
            if ui.selectable_label(bound.as_deref() == Some(c.binding.name.as_str()), &c.label).on_hover_text(ff(c.binding.source.label())).clicked() {
                bindings.insert(key.into(), c.binding.clone());
                ui.close();
            }
        }
        if ui.selectable_label(typed, ff("Values")).on_hover_text(t!("build-panel-chart-type-values")).clicked() {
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
fn series_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, Lay};
    use crate::editor::property::widget_specs as ws;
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
        lay.y += 2.0;
        fine::spec_rows(ui, lay, ctx, &rows[..data_at]);
        let ink = color(ui, Role::FormText);
        if !fine::sub_head(ui, lay, Id::new(("chart-data", id)), &ff("Chart Data"), ink, true) { return; }
        lay.y -= 3.0;
        let kind_name = ws::text(ctx.props, Kind::Chart, "type");
        for i in 0..count {
            let top = lay.y;
            let mut inner = Lay { x: lay.x + 13.0, w: lay.w - 26.0, y: top + 7.0, ..Lay::new(ui) };
            inner.first = false;
            let warm = color(ui, Role::BuildPanelWarm);
            let open = fine::sub_head(ui, &mut inner, Id::new(("chart-series", id, i)), &t!("build-panel-chart-series-title", kind = ff(&kind_name), number = (i + 1).to_string()), warm, true);
            inner.y -= 1.0;
            let menu = Rect::from_center_size(pos2(lay.x + lay.w - 42.0, top + 19.0), vec2(20.0, 20.0));
            ui.painter().text(menu.center(), egui::Align2::CENTER_CENTER, '\u{e0b7}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), color(ui, Role::FormTextMuted));
            let resp = ui.interact(menu, Id::new(("chart-series-menu", id, i)), Sense::click());
            egui::Popup::menu(&resp).show(|ui| { if ui.add_enabled(count > 1, egui::Button::new(t!("delete"))).clicked() { remove = Some(i); ui.close(); } });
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
                let source = &rows[0];
                crate::editor::property::text_panel::label(ui, inner.x, inner.y, &ff(source.label));
                let field = Rect::from_min_size(pos2(inner.x, inner.y + fine::UNDER), vec2(inner.w, fine::FIELD));
                data_source_box(ui, field, ctx, source.key, i);
                inner.next(fine::ROW);
                let mut j = 1;
                while j < rows.len() {
                    if matches!(rows[j].f, F::Head) {
                        inner.y -= 4.0;
                        let warm = color(ui, Role::BuildPanelWarm);
                        let open = fine::sub_head(ui, &mut inner, Id::new(("chart-series-sub", id, i, rows[j].label)), &ff(rows[j].label), warm, true);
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
            ui.painter().rect_stroke(Rect::from_min_max(pos2(lay.x, top), pos2(lay.x + lay.w, bottom)), 8, egui::Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
            lay.y = bottom + 9.0;
        }
        let add = ui.painter().text(pos2(lay.x + 8.0, lay.y + 5.0), egui::Align2::LEFT_TOP, ff("Add Data"), fullapp_ui::control::semibold(13.5), color(ui, Role::BuildPanelWarm));
        if ui.interact(add.expand(3.0), Id::new(("chart-add-data", id)), Sense::click()).clicked() { ctx.props.spec.insert("series".into(), (count + 1).to_string()); }
        lay.next(6.0);
    });
    if let Some(i) = remove { remove_series(ctx.props, ctx.bindings, &base_keys, i, count); }
}
fn data_source_box(ui: &mut Ui, field: egui::Rect, ctx: &mut PanelCtx, key: &'static str, i: usize) {
    use crate::editor::property::widget_specs as ws;
    let current = ws::text(ctx.props, Kind::Chart, key);
    let bound = ctx.bindings.get(key).map(|b| b.name.clone());
    let typed = bound.is_none() && !current.trim().is_empty();
    let shown = bound.clone().unwrap_or_else(|| if typed { ff("Values") } else { ff("Unset") });
    let lists: Vec<crate::core::bindings::Choice> = ctx.choices.iter().filter(|c| c.is_list && matches!(c.ty, VarType::Double | VarType::Integer)).cloned().collect();
    let mut options: Vec<String> = vec![ff("Unset")];
    options.extend(lists.iter().map(|c| c.label.clone()));
    options.push(ff("Values"));
    let labels: Vec<&str> = options.iter().map(String::as_str).collect();
    if let Some(picked) = super::fine::select(ui, field, egui::Id::new(("chart-source", ctx.id, i)), &shown, &labels) {
        if picked == 0 { ctx.props.spec.remove(key); ctx.bindings.remove(key); }
        else if picked == options.len() - 1 {
            ctx.bindings.remove(key);
            if !typed { ctx.props.spec.insert(key.into(), if ctx.props.options().is_empty() { "3, 7, 4, 9, 6".into() } else { ctx.props.options().join(", ") }); }
        } else { ctx.bindings.insert(key.into(), lists[picked - 1].binding.clone()); }
    }
}
fn chart_section(ui: &mut Ui, ctx: &mut PanelCtx, head: &str) {
    use crate::editor::property::widget_specs as ws;
    let rows = ws::rows(Kind::Chart);
    let Some(at) = rows.iter().position(|r| matches!(r.f, F::Head) && r.label == head) else { return };
    let end = rows[at + 1..].iter().position(|r| matches!(r.f, F::Head) && SECTION_HEADS.contains(&r.label)).map_or(rows.len(), |e| at + 1 + e);
    let rows = &rows[at + 1..end];
    if matches!(head, "X Axis Properties" | "Y Axis Properties") {
        return super::fine::body(ui, |ui, lay| { lay.y += 10.0; super::fine::spec_rows(ui, lay, ctx, rows) });
    }
    if head != "Legend Properties" { return super::fine::spec(ui, ctx, rows); }
    let find = |key: &str| rows.iter().position(|r| r.key == key).unwrap_or(0);
    super::fine::body(ui, |ui, lay| {
        use egui::{pos2, vec2, Id, Rect};
        lay.y += 12.0;
        super::fine::spec_rows(ui, lay, ctx, &rows[..find("legend_x")]);
        let y0 = lay.y;
        crate::editor::property::text_panel::label(ui, lay.x, y0, &ff("Legend Alignment"));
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
        ui.painter().text(reset.center(), egui::Align2::CENTER_CENTER, '\u{e149}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), color(ui, Role::TextMuted));
        if ui.interact(reset, Id::new(("chart-legend-reset", ctx.id)), Sense::click()).clicked() { ctx.props.spec.remove("legend_x"); ctx.props.spec.remove("legend_y"); }
        let grid = Rect::from_min_max(pos2(lay.x + lay.w - 95.0, y0 + 44.0), pos2(lay.x + lay.w, y0 + 139.0));
        ui.painter().rect_filled(grid, 8, color(ui, Role::BuildPanelWell));
        for r in 0..3 {
            for c in 0..3 {
                let at = pos2(grid.left() + grid.width() * (c as f32 + 0.5) / 3.0, grid.top() + grid.height() * (r as f32 + 0.5) / 3.0);
                let (vx, vy) = (c as f32 - 1.0, r as f32 - 1.0);
                if (vx - lx).abs() < 0.01 && (vy - ly).abs() < 0.01 {
                    ui.painter().rect_filled(Rect::from_center_size(at, vec2(12.0, 3.0)), 1, color(ui, Role::Accent));
                } else {
                    ui.painter().circle_filled(at, 1.5, color(ui, Role::BuildPanelGridDot));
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
fn legend_radius(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx) {
    use super::fine::{self, FIELD};
    use fullapp_ui::control::{icon, lucide};
    use egui::{pos2, vec2, Align2, Id, Rect, Stroke};
    let (x, w, id) = (lay.x, lay.w, ctx.id);
    let right = x + w;
    let top = lay.y + 3.0;
    let radius_name = ff("Border Radius");
    crate::editor::property::text_panel::label(ui, x, top, &radius_name);
    let cy = top + 8.0;
    let lock_id = Id::new(("chart-legend-lock", id));
    let mut locked = ui.data(|d| d.get_temp::<bool>(lock_id)).unwrap_or(false);
    let well = Rect::from_min_size(pos2(right - 145.0, cy - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(well, 6, color(ui, Role::BuildPanelFineWell));
    let seg = |i: usize| Rect::from_min_size(well.min + vec2(2.0 + 40.0 * i as f32, 2.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(seg(usize::from(locked)), 5, color(ui, Role::FormSurface));
    for (i, glyph) in [icon::LOCK_OPEN, icon::LOCK].into_iter().enumerate() {
        let r = seg(i);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), color(ui, if (i == 1) == locked { Role::FormText } else { Role::FormTextMuted }));
        if ui.interact(r, lock_id.with(i), Sense::click()).clicked() { locked = i == 1; ui.data_mut(|d| d.insert_temp(lock_id, locked)); }
    }
    let rid = Id::new(("chart-legend-radius", id));
    crate::editor::property::common_props::icon_button(ui, pos2(right - 46.0, cy), '\u{e0f3}', lucide(14.0), rid.with("token"), &t!("build-panel-ff-rows-radius-token"));
    let reset = crate::editor::property::common_props::icon_button(ui, pos2(right - 15.0, cy), '\u{e148}', lucide(14.0), rid.with("reset"), &t!("build-panel-ff-rows-reset")).clicked();
    let corners = legend_corners(ctx.props);
    let mut typed: Option<(usize, Option<f32>)> = None;
    for (i, key) in CORNERS.into_iter().enumerate() {
        let (col, row) = (i % 2, i / 2);
        let fx = if col == 0 { x } else { right - 106.0 };
        let fr = Rect::from_min_size(pos2(fx, top + 23.0 + 40.0 * row as f32), vec2(106.0, FIELD));
        if crate::editor::property::text_panel::bound_chip(ui, fr, (id, key), ctx.bindings, key) { continue; }
        let shown = if corners[i] > 0.0 { fine::decimal(corners[i]) } else { String::new() };
        if let (_, Some(text)) = crate::editor::property::common_props::value_field(ui, fr, rid.with(i), &shown, "", false) {
            let t = text.trim();
            if t.is_empty() { typed = Some((i, None)); } else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { typed = Some((i, Some(v.max(0.0)))); } }
        }
        let at = Rect::from_center_size(pos2(fr.right() - 16.0, fr.center().y), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(ui, at, &radius_name, id, key, VarType::Double, ctx.bindings, ctx.choices);
    }
    let (gx0, gx1, gy0, gy1) = (x + 113.0, right - 114.0, top + 34.0, top + 83.0);
    let ink = Stroke::new(2.0, color(ui, Role::BuildPanelCornerMarkAlt));
    for (cx, cy, dx, dy) in [(gx0, gy0, 1.0, 1.0), (gx1, gy0, -1.0, 1.0), (gx0, gy1, 1.0, -1.0), (gx1, gy1, -1.0, -1.0)] {
        ui.painter().line_segment([pos2(cx, cy), pos2(cx + 17.0 * dx, cy)], ink);
        ui.painter().line_segment([pos2(cx, cy), pos2(cx, cy + 20.0 * dy)], ink);
    }
    let p = &mut *ctx.props;
    if reset {
        p.spec.remove("legend_radius");
        for key in CORNERS { p.spec.remove(key); }
    } else if let Some((i, v)) = typed {
        for (j, key) in CORNERS.into_iter().enumerate() { if corners[j] > 0.0 { p.spec.insert(key.into(), corners[j].to_string()); } }
        p.spec.remove("legend_radius");
        for (j, key) in CORNERS.into_iter().enumerate() {
            if locked || j == i { match v { Some(v) => { p.spec.insert(key.into(), v.to_string()); } None => { p.spec.remove(key); } } }
        }
    }
    lay.y = top + 23.0 + 40.0 + FIELD + 7.0;
    lay.first = false;
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Alignment, Axis, Edges, Offset, Rect};
    use crate::render::layout::paint::Op;
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, LeafRule, MainAxisSize, StackSpec};
    use crate::render::layout::sketch::{self, Cap, Path, SketchPaint};
    use crate::render::layout::text::{ParagraphSpec, ShapedText, TextAlign};
    use crate::render::layout::tree::{Border, Decoration};
    use crate::render::layout::{build::Special, compose, reserved, style};
    use crate::editor::property::widget_specs as ws;
    use std::rc::Rc;
    use std::sync::Arc;
    let p = &n.props;
    let k = n.kind;
    let (width, height) = (reserved::sheet_dim_or_default(cx, p, k, "w"), reserved::sheet_dim_or_default(cx, p, k, "h"));
    let kind = ws::text(p, k, "type");
    let color_or = |c: crate::core::model::ColorRef, unset: u32| if c == crate::core::model::ColorRef::None { unset } else { cx.color(&c) };
    const INDIGO: u32 = 0xFF3F_51B5;
    let list_points = |key: &str| -> Option<Vec<f64>> {
        let b = p.bindings.get(key)?;
        let v = crate::editor::data::variable_sources::evaluate(b, Some(cx.project), cx.rt, cx.viewport(), cx.dark)?;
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
        let values = first.clone();
        let line = colour(0);
        let base = style::material_span(String::new(), style::BODY_MEDIUM, None, 400, None);
        let titles: Vec<Arc<dyn ShapedText>> = values.iter().map(|v| {
            let mut spec = ParagraphSpec::new(vec![crate::render::layout::text::Span { text: format!("{v}"), ..base.clone() }]);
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
            let mut start = 0.0f64;
            for (i, v) in values.iter().enumerate() {
                let sweep = v / total * 360.0;
                let m = (start + sweep / 2.0).to_radians();
                let at = Offset::new(c.x + (center_radius + radius * 0.5) * m.cos(), c.y + (center_radius + radius * 0.5) * m.sin());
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
        struct Side {
            name: Option<(crate::render::layout::BoxId, f64)>,
            labels: Option<(f64, f64)>,
        }
        let g = crate::export::codegen::Gen::new(cx.project);
        let side = |cx: &mut crate::render::layout::BuildCx, a: &str| -> Side {
            let key = |s: &str| format!("{a}_{s}");
            let call = crate::render::layout::forms::Dart::parse(&axis_code(&g, p, a).flat()).unwrap_or_default();
            let name = call.get("axisNameWidget").and_then(crate::render::layout::forms::Dart::parse).map(|t| {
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
        let label_style = |cx: &crate::render::layout::BuildCx, a: &str| {
            let call = crate::render::layout::forms::Dart::parse(&axis_code(&g, p, a).flat()).unwrap_or_default();
            let text = call.call("sideTitles").and_then(|t| t.get("getTitlesWidget").map(str::to_string)).unwrap_or_default();
            let style_code = text.split_once("=> ").and_then(|(_, t)| crate::render::layout::forms::Dart::parse(t)).and_then(|t| t.get("style").map(str::to_string)).unwrap_or_default();
            style::dart_span(cx, &style_code, String::new(), style::BODY_MEDIUM)
        };
        for (a, s, horizontal) in [("x", &bottom, true), ("y", &left, false)] {
            if s.name.is_none() && s.labels.is_none() {
                continue;
            }
            let mut kids = Vec::new();
            if let Some((reserved_size, interval)) = s.labels {
                let (min, max) = if horizontal { (min_x, max_x) } else { (min_y, max_y) };
                let view = if horizontal { width - left_band } else { height - bottom_band };
                let interval = if interval > 0.0 { interval } else { efficient_interval(view, max - min) };
                let base = label_style(cx, a);
                let values: Vec<(f64, Arc<dyn ShapedText>)> = axis_values(min, max, interval, true).into_iter().map(|v| {
                    let mut spec = ParagraphSpec::new(vec![crate::render::layout::text::Span { text: format_number(min, max, v), ..base.clone() }]);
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
                if horizontal { kids.push(name) } else { kids.insert(0, name) }
            }
            let flex = FlexSpec { direction: if horizontal { Axis::Vertical } else { Axis::Horizontal }, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
            let flex = compose::flex(&mut cx.tree, flex, &kids);
            layers.push(compose::align(&mut cx.tree, if horizontal { Alignment::BOTTOM_CENTER } else { Alignment::CENTER_LEFT }, Some(flex)));
        }
        compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &layers)
    };
    let body = if ws::on(p, k, "legend_on") {
        let g = crate::export::codegen::Gen::new(cx.project);
        let mut rows = Vec::new();
        for i in 0..drawn {
            let swatch = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(10.0), height: Some(10.0), color: Some(colours[i]), ..Default::default() });
            let name = ws::text(p, k, &skey("legend", i)).trim().to_string();
            let name = if name.is_empty() { format!("Legend {}", i + 1) } else { name };
            let code = legend_text(&g, p, Call::new("Text").inline("''".to_string())).flat();
            let style_code = crate::render::layout::forms::Dart::parse(&code).and_then(|t| t.get("style").map(str::to_string)).unwrap_or_default();
            let span = style::dart_span(cx, &style_code, name, style::BODY_MEDIUM);
            let text = reserved::span_text(cx, span, TextAlign::Start, None);
            let text = compose::padding(&mut cx.tree, Edges::ltrb(5.0, 0.0, 0.0, 0.0), Some(text));
            rows.push(compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, &[swatch, text]));
        }
        let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::default() }, &rows);
        let fill = ws::color(p, k, "legend_bg");
        let fill = (fill != crate::core::model::ColorRef::None).then(|| cx.color(&fill));
        let edge = ws::color(p, k, "legend_border");
        let edge = if edge == crate::core::model::ColorRef::None { 0xFF00_0000 } else { cx.color(&edge) };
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
