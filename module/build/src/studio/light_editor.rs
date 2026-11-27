//! The builder's light look ("Light Mode" in the search bar, round13/light-editor.png). The
//! editor is drawn with its dark colours, then everything painted outside the app's screen is
//! recoloured: the neutral greys of the dark builder go to the light builder's, read off the two
//! captures of the same screen (round13/resize-dragged.png dark, light-editor.png light; sRGB from
//! the captures' display profile): window #111215 → #F2F4F7, panels #14191D → #FFFFFF, header
//! strips #1C2126 → #F6F8FA, lines #333C44 → #EAECEF, field edges #38454D → #E1E3E8, muted text
//! #9BA6AE → #59626B, text #F4F6F8 → #070E13, selected row → #ECECFD, errors → #D2302E. Coloured
//! accents (purple, green, the user's theme colours) and white stay as they are.

use egui::epaint::{ClippedShape, ColorMode, Shape};
use egui::{Color32, Rect};

/// The app screen of the canvas or the preview this frame, which keeps its own colours.
pub const KEEP_RECT: &str = "light_editor_keep_rect";

pub use fullapp_ui::chrome::recolour;

pub fn recolour_shape(shape: &mut Shape) {
    match shape {
        Shape::Vec(shapes) => shapes.iter_mut().for_each(recolour_shape),
        Shape::Rect(r) => { r.fill = recolour(r.fill); r.stroke.color = recolour(r.stroke.color); }
        Shape::Circle(c) => { c.fill = recolour(c.fill); c.stroke.color = recolour(c.stroke.color); }
        Shape::Ellipse(e) => { e.fill = recolour(e.fill); e.stroke.color = recolour(e.stroke.color); }
        Shape::LineSegment { stroke, .. } => stroke.color = recolour(stroke.color),
        Shape::Path(p) => {
            p.fill = recolour(p.fill);
            if let ColorMode::Solid(c) = &mut p.stroke.color { *c = recolour(*c); }
        }
        Shape::QuadraticBezier(q) => { q.fill = recolour(q.fill); if let ColorMode::Solid(c) = &mut q.stroke.color { *c = recolour(*c); } }
        Shape::CubicBezier(q) => { q.fill = recolour(q.fill); if let ColorMode::Solid(c) = &mut q.stroke.color { *c = recolour(*c); } }
        Shape::Text(t) => {
            t.fallback_color = recolour(t.fallback_color);
            if let Some(c) = t.override_text_color {
                t.override_text_color = Some(recolour(c));
            } else {
                // One colour for the whole text: recolour it; several (icon + label): leave them.
                let sections = &t.galley.job.sections;
                if let Some(first) = sections.first().map(|s| s.format.color) {
                    if sections.iter().all(|s| s.format.color == first) && first != Color32::PLACEHOLDER {
                        let next = recolour(first);
                        if next != first { t.override_text_color = Some(next); }
                    }
                }
            }
            t.underline.color = recolour(t.underline.color);
        }
        Shape::Mesh(mesh) if mesh.texture_id == egui::TextureId::default() => {
            let mesh = std::sync::Arc::make_mut(mesh);
            for v in &mut mesh.vertices { v.color = recolour(v.color); }
        }
        _ => {}
    }
}

/// White text is the dark builder's strong text unless it sits on a coloured fill (a purple
/// button, a tag): on the light builder it becomes the text colour.
const LIGHT_TEXT: Color32 = Color32::from_rgb(0x07, 0x0E, 0x13);

fn saturated(c: Color32) -> bool {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    a > 0 && r.max(g).max(b) - r.min(g).min(b) > 26
}

/// Recolour this frame's painting, leaving the app's own screen (`keep`) as drawn. Texts of
/// several colours (a name and its chevron) are laid out again with their sections recoloured.
pub fn apply(ctx: &egui::Context, keep: Option<Rect>) {
    let layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
    let exempt = fullapp_ui::theme::exempt(ctx);
    let mut relayout: Vec<(egui::LayerId, usize, egui::text::LayoutJob)> = Vec::new();
    ctx.graphics_mut(|graphics| {
        for layer in layers {
            let Some(list) = graphics.get_mut(layer) else { continue };
            let count = list.next_idx().0;
            // Coloured fills painted so far in this layer, to keep white text on them white.
            let mut coloured: Vec<Rect> = Vec::new();
            for i in 0..count {
                if exempt.covers(layer, i) { continue; }
                list.mutate_shape(egui::layers::ShapeIdx(i), |clipped: &mut ClippedShape| {
                    if let Some(keep) = keep {
                        let bounds = clipped.shape.visual_bounding_rect();
                        if keep.expand(1.0).contains_rect(bounds) || keep.expand(1.0).contains_rect(clipped.clip_rect) { return; }
                    }
                    match &mut clipped.shape {
                        Shape::Rect(r) if saturated(r.fill) => { coloured.push(r.rect); }
                        Shape::Circle(c) if saturated(c.fill) => { coloured.push(Rect::from_center_size(c.center, egui::Vec2::splat(c.radius * 2.0))); }
                        Shape::Text(t) => {
                            let bounds = t.visual_bounding_rect();
                            let on_colour = coloured.iter().rev().take(48).any(|r| r.expand(2.0).contains_rect(bounds));
                            let white_to_text = |c: Color32| if !on_colour && c.r() >= 0xF6 && c.g() >= 0xF6 && c.b() >= 0xF6 && c.a() > 0 { LIGHT_TEXT } else { recolour(c) };
                            if let Some(c) = t.override_text_color {
                                t.override_text_color = Some(white_to_text(c));
                                return;
                            }
                            let sections = &t.galley.job.sections;
                            let colours: Vec<Color32> = sections.iter().map(|s| s.format.color).collect();
                            if colours.iter().all(|c| *c == colours[0]) {
                                if let Some(first) = colours.first().copied().filter(|c| *c != Color32::PLACEHOLDER) {
                                    let next = white_to_text(first);
                                    if next != first { t.override_text_color = Some(next); }
                                }
                            } else if colours.iter().any(|c| white_to_text(*c) != *c) {
                                let mut job = (*t.galley.job).clone();
                                for s in &mut job.sections { s.format.color = white_to_text(s.format.color); }
                                relayout.push((layer, i, job));
                            }
                            return;
                        }
                        _ => {}
                    }
                    recolour_shape(&mut clipped.shape);
                });
            }
        }
    });
    if relayout.is_empty() { return; }
    let galleys: Vec<_> = relayout.into_iter().map(|(layer, i, job)| (layer, i, ctx.fonts_mut(|f| f.layout_job(job)))).collect();
    ctx.graphics_mut(|graphics| {
        for (layer, i, galley) in galleys {
            let Some(list) = graphics.get_mut(layer) else { continue };
            list.mutate_shape(egui::layers::ShapeIdx(i), |clipped| {
                if let Shape::Text(t) = &mut clipped.shape { t.galley = galley; }
            });
        }
    });
}

/// The same recolouring for shapes already taken out of a context (the headless state renderer):
/// the app's own screen (`keep`) is left as drawn, white text on a coloured fill stays white.
pub fn apply_to_shapes(shapes: &mut [egui::epaint::ClippedShape], keep: Option<Rect>, exempt: &fullapp_ui::theme::Exempt) {
    let mut coloured: Vec<Rect> = Vec::new();
    let mut fills: Vec<(Rect, Color32)> = Vec::new();
    for clipped in shapes.iter_mut() {
        if !exempt.is_empty() && exempt.covers_rect(clipped.shape.visual_bounding_rect()) { continue; }
        apply_shape(&mut clipped.shape, keep, &mut coloured, &mut fills);
    }
}

fn apply_shape(shape: &mut Shape, keep: Option<Rect>, coloured: &mut Vec<Rect>, fills: &mut Vec<(Rect, Color32)>) {
    if let Shape::Vec(shapes) = shape {
        for s in shapes { apply_shape(s, keep, coloured, fills); }
        return;
    }
    if let Some(keep) = keep {
        let bounds = shape.visual_bounding_rect();
        if keep.expand(1.0).contains_rect(bounds) { return; }
    }
    match shape {
        Shape::Rect(r) => {
            fills.push((r.rect, r.fill));
            if saturated(r.fill) { coloured.push(r.rect); }
        }
        Shape::Circle(c) => {
            let r = Rect::from_center_size(c.center, egui::Vec2::splat(c.radius * 2.0));
            fills.push((r, c.fill));
            if saturated(c.fill) { coloured.push(r); }
        }
        Shape::Text(t) => {
            let bounds = t.visual_bounding_rect();
            // A surface already drawn light (the user menu's white panel while the builder is light) keeps its
            // dark text: recolouring it again would turn it white.
            let light_surface = fills.iter().rev().take(48)
                .find(|(r, _)| r.expand(2.0).contains_rect(bounds))
                .is_some_and(|(_, c)| c.a() > 0 && c.r() > 200 && c.g() > 200 && c.b() > 200);
            if light_surface { return; }
            let on_colour = coloured.iter().rev().take(48).any(|r| r.expand(2.0).contains_rect(bounds));
            let white_to_text = |c: Color32| if !on_colour && c.r() >= 0xF6 && c.g() >= 0xF6 && c.b() >= 0xF6 && c.a() > 0 { LIGHT_TEXT } else { recolour(c) };
            if let Some(c) = t.override_text_color {
                t.override_text_color = Some(white_to_text(c));
                return;
            }
            let first = t.galley.job.sections.first().map(|s| s.format.color).unwrap_or(Color32::PLACEHOLDER);
            if first != Color32::PLACEHOLDER {
                let next = white_to_text(first);
                if next != first { t.override_text_color = Some(next); }
            }
            return;
        }
        _ => {}
    }
    recolour_shape(shape);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_builder_greys_become_the_captured_light_ones() {
        let hex = |c: Color32| format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
        // Panels white, text near black, muted grey; accents and white untouched.
        assert_eq!(hex(recolour(crate::studio::PANEL)), "#FFFFFF");
        let text = recolour(crate::studio::TEXT);
        assert!(text.r() < 0x20 && text.g() < 0x20, "{}", hex(text));
        let muted = recolour(crate::studio::MUTED);
        assert!((0x55..0x6A).contains(&muted.g()), "{}", hex(muted));
        assert_eq!(recolour(crate::studio::ACCENT), crate::studio::ACCENT);
        assert_eq!(recolour(Color32::WHITE), Color32::WHITE);
        assert_eq!(hex(recolour(Color32::from_rgb(0x1E, 0x1E, 0x40))), "#ECECFD");
    }
}
