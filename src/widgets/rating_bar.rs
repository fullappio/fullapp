//! RatingBar in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): flutter_rating_bar's RatingBar.builder
//! (round19/code/RatingBar.dart), its rating kept in `_ffValues` (crate::widgets::value): an icon repeated itemCount
//! times, rated / unrated colours (the glow is the rated colour), no half ratings, ignoreGestures only when not
//! interactive.

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{color_from, color_value, from, value, PropSpec, PropType, WidgetSpec};
use crate::codegen::{edge, icon, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use crate::right::{number_box, switch_line};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RatingBar,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["flutter_rating_bar"],
    stored: &[],
    description: "A row (or column) of icons to rate with; the page keeps the rating and its On Selected actions run on each rating. initialRating can come from a Double variable (binding \"value\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

const DIRECTIONS: &[&str] = &["horizontal", "vertical"];

static PROPS: [PropSpec; 9] = [
    // Not `value`: Flutter's name for the starting rating.
    PropSpec { name: "initialRating", label: "Initial Rating", ty: PropType::Number, optional: false,
        help: "the rating at the start (and in the editor) when it has no variable; the page then keeps the person's rating",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("initialRating", v)?; Ok(()) } },
    PropSpec { name: "ignoreGestures", label: "Interactive", ty: PropType::Bool, optional: false, help: "the panel's Interactive turned off: the rating can't be changed",
        binding: None, fields: &["form.interactive"], get: |p| json!(!p.form().interactive), set: |p, v| { p.form_mut().interactive = !from::<bool>("ignoreGestures", v)?; Ok(()) } },
    // Not `max`: the stored `max` holds the icon count here.
    PropSpec { name: "itemCount", label: "Icon Count", ty: PropType::Integer, optional: false, help: "how many icons", binding: Some("max"), fields: &["max"],
        get: |p| value::whole(p.max()), set: |p, v| { *p.max_mut() = from("itemCount", v)?; Ok(()) } },
    PropSpec { name: "itemSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "each icon's size", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("itemSize", v)?; Ok(()) } },
    PropSpec { name: "icon", label: "Icon Selector", ty: PropType::Text, optional: false, help: "empty for star_rounded; else as an Icon's icon: a Material icon's name (\"arrow_back\"), \"fa:<name>\" for Font Awesome, or a project icon as the icon picker writes it",
        binding: None, fields: &["icon"], get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) } },
    // Not `color`: the stored `color` is this widget's rated colour.
    PropSpec { name: "ratedColor", label: "Rated Color", ty: PropType::Color, optional: true, help: "the rated icons (and the glow)", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("ratedColor", v)?; Ok(()) } },
    PropSpec { name: "unratedColor", label: "Unrated Color", ty: PropType::Color, optional: true, help: "", binding: Some("unrated_color"), fields: &["form.unrated_color"],
        get: |p| color_value(&p.form().unrated_color), set: |p, v| { p.form_mut().unrated_color = color_from("unratedColor", v)?; Ok(()) } },
    // Not `padding`: the stored `padding` is around the widget.
    PropSpec { name: "itemPadding", label: "Icon Padding", ty: PropType::Object, optional: false, help: "around each icon: [start, top, end, bottom]", binding: None, fields: &["form.icon_padding"],
        get: |p| json!(p.form().icon_padding), set: |p, v| { p.form_mut().icon_padding = from("itemPadding", v)?; Ok(()) } },
    PropSpec { name: "direction", label: "Axis", ty: PropType::Choice(DIRECTIONS), optional: false, help: "", binding: None, fields: &["form.vertical"],
        get: |p| json!(DIRECTIONS[usize::from(p.form().vertical)]),
        set: |p, v| {
            let s: String = from("direction", v)?;
            p.form_mut().vertical = match s.as_str() { "horizontal" => false, "vertical" => true, _ => return Err(format!("\"direction\" is one of {}", DIRECTIONS.join(", "))) };
            Ok(())
        } },
];

/// right/ratingbar (right/strips/ratingbar): Initial Rating ⚙, Interactive, Icon Count ⚙ | Icon Size ⚙, Icon
/// Selector, Rated Color ⚙ | Unrated Color ⚙, Icon Padding, Axis.
static PANEL: [Row; 7] = [
    Row::Columns([Cell::bound("Initial Rating", "value", VarType::Double, Editor::Value("initialRating", "rb-value")), Cell::none()]),
    Row::Editor(Editor::Custom(interactive)),
    Row::Editor(Editor::Custom(count_size)),
    Row::Labeled("Icon Selector", "", Editor::Custom(icon_selector)),
    Row::Columns([
        Cell::bound("Rated Color", "color", VarType::Color, Editor::Color("ratedColor", "rc", "")),
        Cell::bound("Unrated Color", "unrated_color", VarType::Color, Editor::Color("unratedColor", "ruc", "")),
    ]),
    Row::Editor(Editor::Custom(|ui, ctx| crate::right::padding_editor_labeled(ui, Some("Icon\nPadding"), &mut ctx.props.form_mut().icon_padding, ctx.spacing_tokens))),
    Row::Labeled("Axis", "", Editor::Choice("direction", &[("Horizontal", "horizontal"), ("Vertical", "vertical")])),
];

fn interactive(ui: &mut Ui, ctx: &mut PanelCtx) {
    switch_line(ui, "Interactive", false, &mut ctx.props.form_mut().interactive);
}

/// Icon Count ⚙ (a whole number, at least 1) | Icon Size ⚙.
fn count_size(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    // Edited as copies (two of the kind's values at once), written back when changed.
    let (mut max, mut icon_size) = (p.max(), p.icon_size());
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Icon Count", id, "max", VarType::Integer, b, ch, |ui| {
            let mut count = max.round() as i64;
            if number_box(ui, ("rb-count", id), &mut count) { max = count.max(1) as f32; }
        });
        crate::bindings::row_keyed(&mut cols[1], "Icon Size", id, "icon_size", VarType::Double, b, ch, |ui| { number_box(ui, ("rb-size", id), &mut icon_size); });
    });
    if max != p.max() { *p.max_mut() = max; }
    if icon_size != p.icon_size() { *p.icon_size_mut() = icon_size; }
}

/// The icon picker, showing the star while no icon is chosen.
fn icon_selector(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut glyph = if p.icon().is_empty() { "star_rounded".to_string() } else { p.icon().clone() };
    if crate::icon_picker::button(ui, ("rating-icon", ctx.id), &mut glyph, ctx.custom_icons) { *p.icon_mut() = glyph; }
}

/// RatingBar.builder on one line (right/ratingbar, round19/code/RatingBar.dart), a comma after its last argument as
/// the export has always written it.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let glyph = if p.icon().is_empty() { "Icons.star_rounded".to_string() } else { icon(p.icon()) };
    let rated = g.bound_color(p, "color", p.color());
    let (head, body) = value::on_changed(g, n, "v");
    Call::new("RatingBar.builder").one_line().trailing_comma()
        .arg_callback("onRatingUpdate", head, body)
        .arg("itemBuilder", format!("(context, index) => Icon({glyph}, color: {rated})"))
        .arg("direction", if f.vertical { "Axis.vertical" } else { "Axis.horizontal" })
        .arg("initialRating", value::double(g, n))
        .arg("unratedColor", g.bound_color(p, "unrated_color", &f.unrated_color))
        .arg("itemCount", g.integer(p, "max", p.max() as i32))
        .arg("itemSize", format!("{:.1}", g.number(p, "icon_size", p.icon_size())))
        .arg("glowColor", rated)
        .arg_if(!f.interactive, "ignoreGestures", || "true".into())
        .arg_if(f.icon_padding.iter().any(|v| *v > 0.0), "itemPadding", || edge(&f.icon_padding))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::RatingBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialRating"]["default"], json!(3.0));
        assert_eq!(props["itemCount"]["default"], json!(5));
        assert_eq!(props["itemCount"]["bindable"], json!("max"));
        assert_eq!(props["icon"]["default"], json!("star_rounded"));
        assert_eq!(props["ratedColor"]["default"], json!("Primary"));
        assert_eq!(props["ignoreGestures"]["default"], json!(false));
        assert_eq!(props["direction"]["default"], json!("horizontal"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("RatingBar");
        let rating = Node::new(Kind::RatingBar);
        let id = rating.id;
        p.pages[0].root.children.push(rating);
        let set = json!({ "initialRating": 2.5, "ignoreGestures": true, "itemCount": 7, "itemSize": 32, "icon": "favorite", "ratedColor": "#FF5722", "unratedColor": "Alternate",
            "itemPadding": [4, 0, 4, 0], "direction": "vertical" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.max(), n.props.form().interactive, n.props.form().vertical), (7.0, false, true));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("RatingBar.builder(onRatingUpdate: (v) async {{\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n}}, itemBuilder: (context, index) => Icon(Icons.favorite, color: Color(0xFFFF5722)), direction: Axis.vertical, initialRating: ((_ffValues['{id}'] as num?)?.toDouble() ?? 2.5), unratedColor: FlutterFlowTheme.of(context).alternate, itemCount: 7, itemSize: 32.0, glowColor: Color(0xFFFF5722), ignoreGestures: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0),),");
        assert!(code.contains(&expected), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "direction": "diagonal" }) }).is_err());
    }
}

/// `code()` lowered (conception § 3.5, step 6): flutter_rating_bar's RatingBar (a package widget: its outer box,
/// `itemCount` items of `itemSize` plus `itemPadding` along its direction), drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::geom::{Edges, Size};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let count = d.num("itemCount").unwrap_or(5.0).max(0.0);
    let size = d.num("itemSize").unwrap_or(40.0);
    let pad = d.get("itemPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let (w, h) = (size + pad.horizontal(), size + pad.vertical());
    let total = if d.get("direction") == Some("Axis.vertical") { Size::new(w, h * count) } else { Size::new(w * count, h) };
    let b = f::painted_leaf(cx, n, total, 0, "RatingBar");
    cx.part(n.id, b);
    b
}

/// The cells of a RatingBar in its box: `itemCount` equal ones along its direction (each `itemSize` plus
/// `itemPadding`), vertical or not.
pub fn cells(n: &Node, rect: egui::Rect) -> Vec<egui::Rect> {
    let count = n.props.max().max(1.0) as usize;
    let vertical = n.props.form().vertical;
    (0..count)
        .map(|i| {
            if vertical {
                let h = rect.height() / count as f32;
                egui::Rect::from_min_size(rect.min + egui::vec2(0.0, h * i as f32), egui::vec2(rect.width(), h))
            } else {
                let w = rect.width() / count as f32;
                egui::Rect::from_min_size(rect.min + egui::vec2(w * i as f32, 0.0), egui::vec2(w, rect.height()))
            }
        })
        .collect()
}

/// The RatingBar in its rectangle (moved from render.rs): its icon, rated in its colour, the rest in Accent 1.
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use egui::{pos2, Align2};
    let p = &n.props;
    let s = r.s;
    let v = r.rt(n.id).and_then(|v| v.num).unwrap_or(p.value());
    let name = if p.icon().is_empty() { "star_rounded" } else { p.icon().as_str() };
    // Each icon centred in its cell (its size plus the item padding), along the bar's direction.
    for (i, cell) in cells(n, rect).into_iter().enumerate() {
        let c = pos2(cell.center().x, cell.center().y);
        let on = (i as f32) < v;
        r.painter.text(c, Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::render::atlas_safe_font(r.painter.ctx(), crate::icon_picker::font(name, p.icon_size() * s)), if on { r.color(p.color()) } else { r.tc("Accent 1") });
    }
}
