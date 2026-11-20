//! Small line icons drawn with the painter for the app's own chrome (no icon font needed).

use egui::{vec2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui};

use crate::model::Kind;

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Ic {
    Undo,
    Redo,
    Sun,
    Moon,
    Comment,
    History,
    PanelLeft,
    PanelRight,
    ChevronDown,
    ChevronRight,
    Eye,
    EyeOff,
    Plus,
    Frame,
    Component,
    Brand,
    Share,
    Image,
    ArrowUp,
    ArrowLeft,
    Home,
    Folder,
    Sparkle,
    Gear,
    Close,
    Theme,
    Info,
    Search,
    Phone,
    Desktop,
    Mic,
    Palette,
    Components,
    Trash,
    Regenerate,
    UpDown,
    Diamond,
}

fn line(p: &Painter, a: Pos2, b: Pos2, s: Stroke) {
    p.line_segment([a, b], s);
}

pub fn paint(p: &Painter, r: Rect, ic: Ic, color: Color32) {
    let s = Stroke::new(1.4, color);
    let c = r.center();
    let u = r.width().min(r.height()) / 16.0; // 16-unit grid
    let at = |x: f32, y: f32| c + vec2((x - 8.0) * u, (y - 8.0) * u);
    match ic {
        Ic::Undo | Ic::Redo => {
            let flip = if ic == Ic::Redo { -1.0 } else { 1.0 };
            let f = |x: f32, y: f32| c + vec2((x - 8.0) * u * flip, (y - 8.0) * u);
            let mut pts = Vec::new();
            for i in 0..=10 {
                let t = std::f32::consts::PI * (1.0 - i as f32 / 10.0);
                pts.push(f(8.5 + 4.5 * t.cos(), 9.5 - 4.5 * t.sin()));
            }
            p.add(Shape::line(pts, s));
            line(p, f(4.0, 9.5), f(4.0, 5.5), s);
            line(p, f(4.0, 9.5), f(7.8, 9.5), s);
        }
        Ic::Sun => {
            p.circle_stroke(c, 3.0 * u, s);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                line(p, c + d * 5.0 * u, c + d * 6.8 * u, s);
            }
        }
        Ic::Moon => {
            let mut pts = Vec::new();
            for i in 0..=18 {
                let a = (50.0 + 260.0 * i as f32 / 18.0).to_radians();
                pts.push(c + vec2(a.cos(), -a.sin()) * 5.6 * u);
            }
            let ic2 = c + vec2(2.6 * u, -1.6 * u);
            for i in 0..=18 {
                let a = (310.0 - 260.0 * i as f32 / 18.0).to_radians();
                let q = ic2 + vec2(a.cos(), -a.sin()) * 4.2 * u;
                if (q - c).length() <= 5.7 * u {
                    pts.push(q);
                }
            }
            p.add(Shape::line(pts, s));
        }
        Ic::Comment => {
            let b = Rect::from_min_max(at(2.5, 3.0), at(13.5, 11.0));
            p.rect_stroke(b, 2, s, egui::StrokeKind::Middle);
            p.add(Shape::line(vec![at(5.0, 11.0), at(4.5, 14.0), at(8.0, 11.0)], s));
        }
        Ic::History => {
            p.circle_stroke(c, 6.0 * u, s);
            line(p, c, at(8.0, 4.5), s);
            line(p, c, at(10.5, 9.5), s);
        }
        Ic::PanelLeft | Ic::PanelRight => {
            let b = Rect::from_min_max(at(2.0, 3.0), at(14.0, 13.0));
            p.rect_stroke(b, 2, s, egui::StrokeKind::Middle);
            let x = if ic == Ic::PanelLeft { 6.0 } else { 10.0 };
            line(p, at(x, 3.0), at(x, 13.0), s);
        }
        Ic::ChevronDown => {
            p.add(Shape::line(vec![at(4.5, 6.5), at(8.0, 10.0), at(11.5, 6.5)], s));
        }
        Ic::ChevronRight => {
            p.add(Shape::line(vec![at(6.5, 4.5), at(10.0, 8.0), at(6.5, 11.5)], s));
        }
        Ic::Eye | Ic::EyeOff => {
            let mut top = Vec::new();
            let mut bot = Vec::new();
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let x = 2.0 + 12.0 * t;
                let h = (t * std::f32::consts::PI).sin() * 4.0;
                top.push(at(x, 8.0 - h));
                bot.push(at(x, 8.0 + h));
            }
            p.add(Shape::line(top, s));
            p.add(Shape::line(bot, s));
            p.circle_stroke(c, 1.8 * u, s);
            if ic == Ic::EyeOff {
                line(p, at(3.0, 13.0), at(13.0, 3.0), s);
            }
        }
        Ic::Plus => {
            line(p, at(8.0, 3.0), at(8.0, 13.0), s);
            line(p, at(3.0, 8.0), at(13.0, 8.0), s);
        }
        Ic::Frame => {
            // the original's frame mark: a hash
            line(p, at(5.5, 2.5), at(5.5, 13.5), s);
            line(p, at(10.5, 2.5), at(10.5, 13.5), s);
            line(p, at(2.5, 5.5), at(13.5, 5.5), s);
            line(p, at(2.5, 10.5), at(13.5, 10.5), s);
        }
        Ic::Component => {
            let d = 2.6 * u;
            for (x, y) in [(8.0, 3.8), (3.8, 8.0), (12.2, 8.0), (8.0, 12.2)] {
                let cc = at(x, y);
                p.add(Shape::closed_line(vec![cc + vec2(0.0, -d), cc + vec2(d, 0.0), cc + vec2(0.0, d), cc + vec2(-d, 0.0)], s));
            }
        }
        Ic::Brand => {
            p.add(Shape::convex_polygon(vec![at(8.0, 1.5), at(14.0, 8.0), at(8.0, 14.5), at(2.0, 8.0)], color, Stroke::NONE));
            p.add(Shape::convex_polygon(
                vec![at(8.0, 5.0), at(11.0, 8.0), at(8.0, 11.0), at(5.0, 8.0)],
                Color32::from_white_alpha(200),
                Stroke::NONE,
            ));
        }
        Ic::Share => {
            line(p, at(8.0, 2.5), at(8.0, 10.0), s);
            p.add(Shape::line(vec![at(5.0, 5.5), at(8.0, 2.5), at(11.0, 5.5)], s));
            p.add(Shape::line(vec![at(4.0, 8.0), at(4.0, 13.5), at(12.0, 13.5), at(12.0, 8.0)], s));
        }
        Ic::Image => {
            p.rect_stroke(Rect::from_min_max(at(2.5, 3.0), at(13.5, 13.0)), 2, s, egui::StrokeKind::Middle);
            p.add(Shape::line(vec![at(2.5, 11.0), at(6.5, 7.5), at(9.5, 10.0), at(11.0, 8.5), at(13.5, 11.0)], s));
            p.circle_stroke(at(10.5, 5.8), 1.0 * u, s);
        }
        Ic::ArrowUp => {
            line(p, at(8.0, 13.0), at(8.0, 3.5), s);
            p.add(Shape::line(vec![at(4.0, 7.5), at(8.0, 3.5), at(12.0, 7.5)], s));
        }
        Ic::ArrowLeft => {
            line(p, at(13.0, 8.0), at(3.5, 8.0), s);
            p.add(Shape::line(vec![at(7.5, 4.0), at(3.5, 8.0), at(7.5, 12.0)], s));
        }
        Ic::Home => {
            p.add(Shape::line(vec![at(2.5, 8.0), at(8.0, 2.5), at(13.5, 8.0)], s));
            p.add(Shape::line(vec![at(4.0, 6.8), at(4.0, 13.5), at(12.0, 13.5), at(12.0, 6.8)], s));
        }
        Ic::Folder => {
            p.add(Shape::closed_line(vec![at(2.0, 4.0), at(6.5, 4.0), at(8.0, 5.5), at(14.0, 5.5), at(14.0, 13.0), at(2.0, 13.0)], s));
        }
        Ic::Sparkle => {
            p.add(Shape::closed_line(
                vec![at(8.0, 1.5), at(9.6, 6.4), at(14.5, 8.0), at(9.6, 9.6), at(8.0, 14.5), at(6.4, 9.6), at(1.5, 8.0), at(6.4, 6.4)],
                s,
            ));
        }
        Ic::Gear => {
            p.circle_stroke(c, 2.2 * u, s);
            p.circle_stroke(c, 5.0 * u, s);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                line(p, c + d * 5.0 * u, c + d * 6.8 * u, Stroke::new(2.2, color));
            }
        }
        Ic::Close => {
            line(p, at(4.0, 4.0), at(12.0, 12.0), s);
            line(p, at(12.0, 4.0), at(4.0, 12.0), s);
        }
        Ic::Theme => {
            p.circle_stroke(c, 6.0 * u, s);
            p.circle_filled(at(5.5, 6.5), 1.2 * u, color);
            p.circle_filled(at(9.0, 4.8), 1.2 * u, color);
            p.circle_filled(at(11.5, 8.0), 1.2 * u, color);
        }
        Ic::Info => {
            p.circle_stroke(c, 6.0 * u, s);
            line(p, at(8.0, 7.0), at(8.0, 11.5), s);
            p.circle_filled(at(8.0, 4.8), 0.9 * u, color);
        }
        Ic::Search => {
            p.circle_stroke(at(7.0, 7.0), 4.5 * u, s);
            line(p, at(10.3, 10.3), at(13.5, 13.5), s);
        }
        Ic::Phone => {
            p.rect_stroke(Rect::from_min_max(at(4.5, 2.0), at(11.5, 14.0)), 2, s, egui::StrokeKind::Middle);
            line(p, at(7.2, 12.0), at(8.8, 12.0), s);
        }
        Ic::Desktop => {
            p.rect_stroke(Rect::from_min_max(at(2.0, 3.0), at(14.0, 11.0)), 1, s, egui::StrokeKind::Middle);
            line(p, at(8.0, 11.0), at(8.0, 13.5), s);
            line(p, at(5.5, 13.5), at(10.5, 13.5), s);
        }
        Ic::Mic => {
            p.rect_stroke(Rect::from_min_max(at(6.0, 2.0), at(10.0, 10.0)), 2, s, egui::StrokeKind::Middle);
            let mut pts = Vec::new();
            for i in 0..=10 {
                let t = std::f32::consts::PI * i as f32 / 10.0;
                pts.push(at(8.0 + 4.0 * t.cos(), 8.0 + 3.5 * t.sin()));
            }
            p.add(Shape::line(pts, s));
            line(p, at(8.0, 11.5), at(8.0, 14.0), s);
        }
        Ic::Palette => {
            let mut pts = Vec::new();
            for i in 0..=20 {
                let a = (40.0 + 300.0 * i as f32 / 20.0).to_radians();
                pts.push(c + vec2(a.cos(), a.sin()) * 6.0 * u);
            }
            pts.push(at(10.5, 9.0));
            pts.push(at(13.0, 9.5));
            p.add(Shape::line(pts, s));
            for (x, y) in [(5.5, 6.0), (8.5, 4.5), (5.0, 9.5)] {
                p.circle_filled(at(x, y), 0.9 * u, color);
            }
        }
        Ic::Components => paint(p, r, Ic::Component, color),
        Ic::Trash => {
            line(p, at(3.0, 4.5), at(13.0, 4.5), s);
            p.add(Shape::line(vec![at(6.5, 4.5), at(6.5, 2.5), at(9.5, 2.5), at(9.5, 4.5)], s));
            p.add(Shape::line(vec![at(4.5, 4.5), at(5.2, 14.0), at(10.8, 14.0), at(11.5, 4.5)], s));
        }
        Ic::Regenerate => {
            let mut a1 = Vec::new();
            for i in 0..=10 {
                let t = (200.0 + 140.0 * i as f32 / 10.0).to_radians();
                a1.push(c + vec2(t.cos(), t.sin()) * 5.5 * u);
            }
            p.add(Shape::line(a1, s));
            let mut a2 = Vec::new();
            for i in 0..=10 {
                let t = (20.0 + 140.0 * i as f32 / 10.0).to_radians();
                a2.push(c + vec2(t.cos(), t.sin()) * 5.5 * u);
            }
            p.add(Shape::line(a2, s));
            p.add(Shape::line(vec![at(10.5, 2.0), at(12.8, 4.6), at(10.0, 5.5)], s));
            p.add(Shape::line(vec![at(5.5, 14.0), at(3.2, 11.4), at(6.0, 10.5)], s));
        }
        Ic::UpDown => {
            p.add(Shape::line(vec![at(5.0, 6.5), at(8.0, 3.5), at(11.0, 6.5)], s));
            p.add(Shape::line(vec![at(5.0, 9.5), at(8.0, 12.5), at(11.0, 9.5)], s));
        }
        Ic::Diamond => {
            p.add(Shape::closed_line(vec![at(8.0, 2.0), at(14.0, 8.0), at(8.0, 14.0), at(2.0, 8.0)], s));
        }
    }
}

/// A frameless icon button.
pub fn button(ui: &mut Ui, ic: Ic, tip: &str, color: Color32, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 5, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let col = if enabled { color } else { color.gamma_multiply(0.35) };
    paint(ui.painter(), rect.shrink(5.0), ic, col);
    if tip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tip)
    }
}

/// Icon for a node kind (layers list, insert menu, panel header).
pub fn paint_kind(p: &Painter, r: Rect, kind: Kind, color: Color32) {
    let s = Stroke::new(1.2, color);
    let c = r.center();
    let u = r.width().min(r.height()) / 16.0;
    let at = |x: f32, y: f32| c + vec2((x - 8.0) * u, (y - 8.0) * u);
    let rr = |a: Pos2, b: Pos2| Rect::from_min_max(a, b);
    let k = egui::StrokeKind::Middle;
    match kind {
        Kind::Container => {
            p.rect_stroke(rr(at(2.5, 2.5), at(13.5, 13.5)), 2, s, k);
        }
        // the original draws a Column as two vertical pillars and a Row as two stacked bars
        Kind::Column => {
            p.rect_stroke(rr(at(3.0, 2.5), at(7.0, 13.5)), 2, s, k);
            p.rect_stroke(rr(at(9.0, 2.5), at(13.0, 13.5)), 2, s, k);
        }
        Kind::Row => {
            p.rect_stroke(rr(at(2.5, 3.0), at(13.5, 7.0)), 2, s, k);
            p.rect_stroke(rr(at(2.5, 9.0), at(13.5, 13.0)), 2, s, k);
        }
        Kind::Wrap => {
            for (x, y) in [(2.5, 2.5), (9.0, 2.5), (2.5, 9.0), (9.0, 9.0)] {
                p.rect_stroke(rr(at(x, y), at(x + 4.5, y + 4.5)), 1, s, k);
            }
        }
        Kind::Stack => {
            p.rect_stroke(rr(at(2.0, 5.0), at(11.0, 14.0)), 2, s, k);
            p.rect_stroke(rr(at(5.0, 2.0), at(14.0, 11.0)), 2, s, k);
        }
        Kind::Text => {
            line(p, at(3.5, 3.0), at(12.5, 3.0), s);
            line(p, at(3.5, 3.0), at(3.5, 4.8), s);
            line(p, at(12.5, 3.0), at(12.5, 4.8), s);
            line(p, at(8.0, 3.0), at(8.0, 13.5), s);
            line(p, at(6.3, 13.5), at(9.7, 13.5), s);
        }
        Kind::Button => {
            p.rect_stroke(rr(at(1.5, 4.5), at(14.5, 11.5)), 3, s, k);
        }
        Kind::Icon => {
            p.circle_stroke(c, 6.0 * u, s);
            p.circle_filled(at(6.0, 6.8), 0.8 * u, color);
            p.circle_filled(at(10.0, 6.8), 0.8 * u, color);
            let mut pts = Vec::new();
            for i in 0..=8 {
                let t = (20.0 + 140.0 * i as f32 / 8.0).to_radians();
                pts.push(at(8.0, 8.5) + vec2(t.cos(), t.sin()) * 3.0 * u);
            }
            p.add(Shape::line(pts, s));
        }
        Kind::Image => paint(p, r, Ic::Image, color),
        Kind::TextField => {
            p.rect_stroke(rr(at(1.5, 4.0), at(14.5, 12.0)), 2, s, k);
            line(p, at(5.0, 6.0), at(5.0, 10.0), s);
        }
        Kind::Switch => {
            p.rect_stroke(rr(at(1.5, 4.5), at(14.5, 11.5)), 4, s, k);
            p.circle_filled(at(10.8, 8.0), 2.2 * u, color);
        }
        Kind::Checkbox => {
            p.rect_stroke(rr(at(2.5, 2.5), at(13.5, 13.5)), 2, s, k);
            p.add(Shape::line(vec![at(5.0, 8.0), at(7.2, 10.5), at(11.0, 5.5)], s));
        }
        Kind::Slider => {
            line(p, at(1.5, 8.0), at(14.5, 8.0), s);
            p.circle_filled(at(6.0, 8.0), 2.2 * u, color);
        }
        Kind::Divider => {
            line(p, at(1.5, 8.0), at(14.5, 8.0), Stroke::new(1.6, color));
        }
        Kind::Spacer => {
            line(p, at(2.0, 8.0), at(14.0, 8.0), s);
            p.add(Shape::line(vec![at(4.5, 5.5), at(2.0, 8.0), at(4.5, 10.5)], s));
            p.add(Shape::line(vec![at(11.5, 5.5), at(14.0, 8.0), at(11.5, 10.5)], s));
        }
        Kind::Avatar => {
            p.circle_stroke(c, 6.0 * u, s);
            p.circle_stroke(at(8.0, 6.5), 2.0 * u, s);
        }
        Kind::Badge => {
            p.rect_stroke(rr(at(2.0, 5.0), at(14.0, 11.0)), 3, s, k);
        }
        Kind::Chip => {
            // tag
            p.add(Shape::closed_line(vec![at(2.5, 2.5), at(8.5, 2.5), at(14.0, 8.0), at(8.0, 14.0), at(2.5, 8.5)], s));
            p.circle_filled(at(5.5, 5.5), 0.9 * u, color);
        }
        Kind::LineChart => {
            p.add(Shape::line(vec![at(1.5, 12.0), at(5.5, 7.0), at(9.0, 9.5), at(14.5, 3.5)], s));
        }
        Kind::BarChart => {
            for (x, h) in [(3.5, 6.0), (7.0, 10.0), (10.5, 4.0), (13.5, 8.0)] {
                line(p, at(x, 14.0), at(x, 14.0 - h), Stroke::new(1.8, color));
            }
        }
        Kind::Progress => {
            p.rect_stroke(rr(at(1.5, 6.5), at(14.5, 9.5)), 2, s, k);
            p.rect_filled(rr(at(1.5, 6.5), at(9.0, 9.5)), 2, color);
        }
        Kind::Instance => paint(p, r, Ic::Diamond, color),
    }
}

// ---------------------------------------------------------------- Lucide

/// Lucide icons the interface uses (name → codepoint in assets/fonts/lucide.ttf), the icon
/// set the original ships (packages/lucide_icons_flutter).
pub const LUCIDE: &[(&str, u32)] = &[
    ("panel-left", 0xe12a),
    // home sidebar (codepoints read from the bundled lucide.ttf's names)
    ("puzzle", 0xe29c),
    ("file", 0xe0c0),
    ("pin", 0xe259),
    ("log-out", 0xe10e),
    ("panel-right", 0xe431),
    ("search", 0xe151),
    ("chevrons-up-down", 0xe211),
    ("smartphone", 0xe163),
    ("component", 0xe2ad),
    ("palette", 0xe1dd),
    ("chevron-down", 0xe06d),
    ("chevron-right", 0xe06f),
    ("chevron-up", 0xe070),
    ("chevron-left", 0xe06e),
    ("plus", 0xe13d),
    ("minus", 0xe11c),
    ("trash-2", 0xe18e),
    ("eye", 0xe0ba),
    ("eye-off", 0xe0bb),
    ("frame", 0xe291),
    ("hash", 0xe0ef),
    ("type", 0xe198),
    ("square", 0xe167),
    ("diamond", 0xe2d2),
    ("layout-grid", 0xe0ff),
    ("grid-2x2", 0xe4ff),
    ("circle-dot", 0xe345),
    ("smile", 0xe164),
    ("rows-2", 0xe439),
    ("columns-2", 0xe098),
    ("pause", 0xe12e),
    ("image", 0xe0f6),
    ("x", 0xe1b2),
    ("monitor", 0xe11d),
    ("tag", 0xe17f),
    ("layers", 0xe529),
    ("separator-horizontal", 0xe1c8),
    ("move-horizontal", 0xe1c6),
    ("scan", 0xe257),
    ("align-center-horizontal", 0xe26c),
    ("chart-line", 0xe2a5),
    ("loader", 0xe109),
    ("circle", 0xe076),
    ("rectangle-horizontal", 0xe376),
    ("text-cursor-input", 0xe265),
    ("toggle-right", 0xe18c),
    ("square-check", 0xe559),
    ("sliders-horizontal", 0xe29a),
    ("user", 0xe19f),
    ("badge", 0xe474),
    ("gallery-vertical", 0xe4d1),
    ("gallery-horizontal", 0xe4ce),
    ("stretch-horizontal", 0xe27c),
    ("stretch-vertical", 0xe27d),
    ("space", 0xe3dd),
    ("expand", 0xe21a),
    ("maximize", 0xe112),
    ("sun", 0xe178),
    ("moon", 0xe11e),
    ("undo-2", 0xe2a1),
    ("redo-2", 0xe2a0),
    ("share", 0xe155),
    ("message-square", 0xe117),
    ("mic", 0xe118),
    ("arrow-up", 0xe04a),
    ("image-down", 0xe53c),
    ("refresh-cw", 0xe145),
    ("file-text", 0xe0cc),
    ("copy", 0xe09e),
    ("sparkles", 0xe412),
    ("lock", 0xe10b),
    ("chart-column", 0xe2a3),
    ("circle-user", 0xe461),
    ("move-vertical", 0xe1c7),
    ("grip-vertical", 0xe0eb),
    ("ellipsis", 0xe0b6),
    ("settings", 0xe154),
    ("folder", 0xe0d7),
    ("house", 0xe0f5),
    ("info", 0xe0f9),
    ("arrow-left", 0xe048),
    ("check", 0xe06c),
    ("italic", 0xe0fb),
    ("shrink", 0xe220),
    ("text-align-start", 0xe185),
    ("text-align-center", 0xe182),
    ("text-align-end", 0xe183),
    ("text-align-justify", 0xe184),
    ("minimize-2", 0xe11b),
    ("locate", 0xe1da),
    ("square-dashed", 0xe1cb),
("terminal", 0xe181),
    ("key-round", 0xe4a3),
    ("wifi-off", 0xe1af),
    ("bot", 0xe1bb),
    ("log-in", 0xe10d),
    ("plug", 0xe37f),
    ("circle-stop", 0xe083),
    ("loader-circle", 0xe10a),
    ("circle-check", 0xe226),
    ("circle-alert", 0xe077),
];

pub fn lucide_char(name: &str) -> char {
    LUCIDE
        .iter()
        .find(|(k, _)| *k == name)
        .and_then(|(_, c)| char::from_u32(*c))
        .unwrap_or('?')
}

/// Draw a Lucide icon centred on `c`; `size` is the icon's full box (24 grid units).
pub fn lucide(p: &Painter, c: Pos2, size: f32, name: &str, color: Color32) {
    p.text(c, egui::Align2::CENTER_CENTER, lucide_char(name), FontId::new(size, egui::FontFamily::Name("design:lucide".into())), color);
}

/// The interface font (Geist) at a weight: 400, 500 or 600.
pub fn ui_font(size: f32, weight: u16) -> FontId {
    let fam = match weight {
        0..=449 => "design:ui-400",
        450..=549 => "design:ui-500",
        _ => "design:ui-600",
    };
    FontId::new(size, egui::FontFamily::Name(fam.into()))
}

pub fn ui_mono(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("design:ui-mono".into()))
}

/// The Lucide icon the layers list shows for a kind of layer.
pub fn kind_icon(k: crate::model::Kind) -> &'static str {
    use crate::model::Kind::*;
    match k {
        Container => "square",
        Row => "stretch-horizontal",
        Column => "stretch-vertical",
        Stack => "layers",
        Text => "type",
        Button => "rectangle-horizontal",
        Icon => "smile",
        Image => "image",
        TextField => "text-cursor-input",
        Switch => "toggle-right",
        Checkbox => "square-check",
        Slider => "sliders-horizontal",
        Divider => "separator-horizontal",
        Spacer => "move-horizontal",
        Avatar => "circle-user",
        Badge => "badge",
        Chip => "tag",
        LineChart => "chart-line",
        BarChart => "chart-column",
        Progress => "loader",
        Wrap => "layout-grid",
        Instance => "diamond",
    }
}
