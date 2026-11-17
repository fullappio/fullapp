//! The old canvas' measure of the reserved content whose size it still decides (`layout::reserved::measured`:
//! Markdown, HtmlView, DataTable, CustomWidget), in screen points: what `Renderer::size` and `content_size` did for
//! these kinds before step 8. The padding, opacity and animations of the node are already the exact engine's
//! wrappers (`reserved::content_node` removed them).

use crate::model::{Kind, Node, SizeMode};
use crate::render::Renderer;
use egui::{vec2, Vec2};

/// Size of a node given the most width and height it may take (height may be infinite).
pub fn size(r: &mut Renderer, n: &Node, max_w: f32, max_h: f32) -> Vec2 {
    if let Some(expanded) = crate::inspector::expand_dynamic(n, r.project, r.rt) {
        return size(r, &expanded, max_w, max_h);
    }
    if !n.props.bindings.is_empty() {
        let mut resolved = n.clone();
        resolved.props = crate::bindings::resolve_in(&n.props, Some(r.project), r.rt, r.viewport, r.dark);
        return size(r, &resolved, max_w, max_h);
    }
    if !r.is_visible(n) {
        return Vec2::ZERO;
    }
    let s = r.s;
    let p = &n.props;
    let pct = |key: &str| p.spec.get(key).is_some_and(|u| u == "%");
    let fixed_w = match p.width_mode {
        // A percentage is of the screen (MediaQuery, as the generated code writes it), never
        // wider than the room the parent gives.
        SizeMode::Fixed if pct("width_unit") => Some((r.viewport.x * s * p.width / 100.0).min(max_w)),
        SizeMode::Fixed => Some((p.width * s).min(max_w)),
        SizeMode::Fill if max_w.is_finite() => Some(max_w),
        _ => None,
    };
    let fixed_h = match p.height_mode {
        SizeMode::Fixed if pct("height_unit") => Some((r.viewport.y * s * p.height / 100.0).min(max_h)),
        // A fixed height never goes past the room the parent gives (Flutter's constraints).
        SizeMode::Fixed => Some((p.height * s).min(max_h)),
        SizeMode::Fill if max_h.is_finite() => Some(max_h),
        _ => None,
    };
    let inner_w = fixed_w.unwrap_or(max_w);
    let content = content_size(r, n, inner_w.max(0.0));
    let w = fixed_w.unwrap_or_else(|| content.x.min(max_w));
    // Never taller than the room the parent gives (Flutter's constraints); what's inside may overflow.
    let h = fixed_h.unwrap_or(content.y.min(max_h));
    vec2(w, h)
}

fn content_size(r: &mut Renderer, n: &Node, w: f32) -> Vec2 {
    let s = r.s;
    let p = &n.props;
    let wf = if w.is_finite() { w } else { 300.0 * s };
    match n.kind {
        Kind::Markdown | Kind::HtmlView => {
            let job = super::paint::text_job(r, n, wf);
            r.painter.layout_job(job).size()
        }
        Kind::DataTable => vec2(wf, (48.0 + 48.0 * p.columns.max(1) as f32) * s),
        Kind::CustomWidget => vec2(220.0 * s, 100.0 * s),
        _ => vec2(100.0 * s, 40.0 * s),
    }
}
