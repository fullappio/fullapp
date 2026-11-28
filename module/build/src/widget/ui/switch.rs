pub(crate) use crate::widget::switch::*;
use crate::export::codegen::Gen;
use crate::editor::property::form_kit as kit;
use crate::core::model::{ColorRef, Kind, Node};
use super::panel::{Editor, Row, Section};
use super::{list_tile, toggle};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Switch, panel: &PANEL, sections: &SECTIONS, build: Some(build) };
pub(crate) static LIST_TILE: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::SwitchListTile, panel: &TILE_PANEL, sections: &list_tile::SECTIONS, build: Some(tile_build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 1] = [Section::Always(&[Row::Editor(Editor::Custom(|ui, ctx| toggle::disable_section(ui, ctx, toggle::SWITCH_DISABLE)))])];
fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    let first = kit::FIRST + 29.0 + 34.0;
    kit::body(ui, first + 3.0 * kit::PITCH + kit::UNDER + kit::FIELD + 10.0, |ui, x, _w, top| {
        toggle::initial_rows(ui, ctx, x, top + kit::FIRST, &ff("Switch Initial Value"));
        for (i, (name, prop, key)) in [("Active Color", "activeColor", "color"), ("Active Track Color", "activeTrackColor", "active_track"),
            ("Inactive Track Color", "inactiveTrackColor", "inactive_track"), ("Inactive Thumb Color", "inactiveThumbColor", "inactive_thumb")].into_iter().enumerate() {
            toggle::color_row(ui, ctx, x, top + first + i as f32 * kit::PITCH, &ff(name), prop, key);
        }
    });
}
static TILE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| toggle::tile_panel(ui, ctx, &ff("Switch Initial Value"), &[(0, 0, "Active Thumb Color", "activeThumbColor", "color"), (0, 1, "Track Color", "activeTrackColor", "active_track"), (1, 0, "Inactive Thumb Color", "inactiveThumbColor", "inactive_thumb"), (1, 1, "Inactive Track Color", "inactiveTrackColor", "inactive_track")], false, false, toggle::SWITCH_TILE_DISABLE)))];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms as f;
    let d = f::Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let padded = d.get("materialTapTargetSize") != Some("MaterialTapTargetSize.shrinkWrap") && f::tap_target_padded(cx);
    f::painted_leaf(cx, n, f::switch_size(padded), 0, "Switch")
}
pub fn tile_build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms as f;
    let d = f::Dart::parse(&tile_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let name = if d.name == "Material" { d.child().map(|c| c.name).unwrap_or_default() } else { d.name.clone() };
    let control = f::painted_leaf(cx, n, f::switch_size(false), 0, "Switch");
    list_tile::tile_build(cx, n, &d, &name, Some(control))
}
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let p = &n.props;
    if part != 0 {
        return list_tile::paint(r, n, part, rect);
    }
    let s = r.s;
    let on = r.rt(n.id).and_then(|v| v.on).unwrap_or(p.checked());
    let track = egui::Rect::from_center_size(rect.center(), egui::vec2(52.0 * s, 32.0 * s).min(rect.size()));
    let f = p.form();
    let disabled = r.preview_disabled(p, 1);
    if on && n.kind == Kind::Switch && !f.platform_android && disabled.is_none() && state_colors(f, "").is_none() {
        let mut plain = f.clone();
        plain.active_track_color = ColorRef::None;
        let track_color = if f.active_track_color == ColorRef::None { r.color(p.color()) } else { r.color(&f.active_track_color) };
        return r.draw_switch_with(track, on, track_color, Some(&plain));
    }
    r.draw_switch_with(track, on, disabled.unwrap_or_else(|| r.color(p.color())), Some(f));
}
