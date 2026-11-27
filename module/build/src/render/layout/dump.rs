use super::build::BuildCx;
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: u64,
    pub kind: &'static str,
    pub role: &'static str,
    pub rect: [f64; 4],
}

impl Row {
    pub fn json(&self) -> Value {
        json!({ "id": self.id, "kind": self.kind, "role": self.role, "rect": self.rect })
    }
}

pub fn rows(cx: &BuildCx, offset: (f64, f64)) -> Vec<Row> {
    let mut out = Vec::new();
    for n in &cx.nodes {
        for (role, b) in [("outer", n.outer), ("own", n.own)] {
            let r = cx.tree.global_rect(b);
            out.push(Row { id: n.id, kind: n.kind.label(), role, rect: [offset.0 + r.x, offset.1 + r.y, r.w, r.h] });
        }
    }
    out
}

pub fn overflows(list: &super::paint::DisplayList) -> Vec<String> {
    let pixels = |v: f64| if v > 10.0 { format!("{v:.0}") } else if v > 1.0 { format!("{v:.1}") } else {
        let decimals = (2 - v.log10().floor() as i32).max(0) as usize;
        format!("{v:.decimals$}")
    };
    list.ops.iter().filter_map(|op| match op {
        super::paint::Op::OverflowBand { axis, amount, .. } => {
            let side = if *axis == super::geom::Axis::Horizontal { "right" } else { "bottom" };
            Some(format!("A RenderFlex overflowed by {} pixels on the {side}.", pixels(*amount)))
        }
        _ => None,
    }).collect()
}

pub fn to_json(rows: &[Row]) -> String {
    serde_json::to_string_pretty(&Value::Array(rows.iter().map(Row::json).collect())).unwrap_or_default()
}

pub fn page(project: &crate::core::model::Project, page: &str, device: &str) -> Result<Vec<Row>, String> {
    let page = project.pages.iter().find(|p| p.name == page || p.id.to_string() == page).ok_or_else(|| format!("no page « {page} »"))?;
    let device = *crate::editor::canvas::screen::DEVICES.iter().find(|d| d.name == device).ok_or_else(|| format!("no device « {device} »"))?;
    page_on(project, page, &device)
}

pub fn page_on(project: &crate::core::model::Project, page: &crate::core::model::Page, device: &crate::editor::canvas::screen::Device) -> Result<Vec<Row>, String> {
    use crate::editor::canvas::screen::{ScreenArgs, ScreenChrome};
    let size = crate::editor::canvas::screen::device_size(device, false);
    let ctx = egui::Context::default();
    crate::setup_style(&ctx);
    let mut rt = crate::editor::canvas::editor_runtime(project);
    rt.text_scale = Some(1.0);
    crate::render::text_engine::fonts::set_blocking(true);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let mut rows = None;
    for _ in 0..3 {
        let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(1.0);
        let _ = ctx.run(input, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let out = crate::editor::canvas::screen::draw_screen(&painter, screen, &ScreenArgs {
                chrome: Some(ScreenChrome { frame: false, status_bar: false, safe_area: true }),
                project, root: &page.root, page: Some(page), rt: &rt, dark: false, preview: true, time: 0.0, anim_t0: 0.0,
                s: 1.0, viewport: size, scroll: 0.0, can_go_back: false, device,
            });
            rows = Some(out.rows);
        });
    }
    rows.ok_or_else(|| "the exact canvas drew nothing".to_string())
}
