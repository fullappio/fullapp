//! Box layout: Hug / Fixed / Fill sizing for Row, Column, Stack and leaves
//! (rules in MECHANICS.md §4). Works in design pixels; the canvas scales afterwards.

use egui::{pos2, text::LayoutJob, vec2, Align, Color32, FontId, Painter, Rect, Vec2};

use crate::model::{Component, CrossAlign, Kind, MainAlign, Node, Size, TextAlign};
use crate::theme::Theme;

pub struct Cx<'a> {
    pub painter: &'a Painter,
    pub theme: &'a Theme,
}

pub struct Laid<'a> {
    pub node: &'a Node,
    pub rect: Rect,
    #[allow(dead_code)]
    pub depth: usize,
    /// The node a click selects (instances keep their own id; their insides are 0).
    pub pick: u64,
}

/// Replace component instances by their resolved trees (inner ids zeroed).
pub fn expand(root: &Node, comps: &[Component]) -> Node {
    let mut n = root.clone();
    expand_in(&mut n, comps, 0);
    n
}

fn expand_in(n: &mut Node, comps: &[Component], guard: usize) {
    if n.kind == Kind::Instance {
        // children of an instance are the content of the component's slot ("$slot")
        let mut slot_content = std::mem::take(&mut n.children);
        for c in slot_content.iter_mut() {
            expand_in(c, comps, guard);
        }
        if guard < 4 {
            if let Some(c) = comps.iter().find(|c| c.id == n.props.component) {
                let mut inner = c.resolve(&n.props.variant, &n.props.params);
                expand_in(&mut inner, comps, guard + 1);
                inner.walk_mut(&mut |x| x.id = 0);
                fill_slot(&mut inner, &mut slot_content);
                n.children.push(inner);
            }
        }
        return;
    }
    for c in n.children.iter_mut() {
        expand_in(c, comps, guard);
    }
}

/// Put an instance's own children where the component has its "$slot" node.
fn fill_slot(n: &mut Node, content: &mut Vec<Node>) -> bool {
    if let Some(i) = n.children.iter().position(|c| c.name == "$slot") {
        let items = std::mem::take(content);
        n.children.splice(i..=i, items);
        return true;
    }
    n.children.iter_mut().any(|c| fill_slot(c, content))
}

/// Font size, line height and weight (100-900) of a text-bearing node.
pub fn text_size(n: &Node, theme: &Theme) -> (f32, f32, f32) {
    let ts = theme.text_style(&n.props.text_style);
    let size = if n.props.font_size > 0.0 && !matches!(n.kind, Kind::Icon | Kind::Avatar) {
        n.props.font_size
    } else {
        ts.size
    };
    let lh = if n.props.line_height > 0.0 { n.props.line_height } else { ts.height };
    let weight = if n.props.weight > 0.0 {
        n.props.weight
    } else if n.props.bold {
        (ts.weight as f32).max(700.0)
    } else {
        ts.weight as f32
    };
    (size, lh, weight)
}

/// The font family a text-bearing node is drawn with: its own "primary" / "secondary" /
/// "mono" choice, else its text style's, named by the theme ("Source Sans 3").
pub fn text_family<'a>(n: &Node, theme: &'a Theme) -> &'a str {
    let role = match n.props.font.as_str() {
        "secondary" => crate::theme::FontRole::Secondary,
        "mono" => crate::theme::FontRole::Mono,
        "primary" => crate::theme::FontRole::Primary,
        _ => theme.text_style(&n.props.text_style).font,
    };
    theme.font_for(role)
}

/// The design font for a family and weight: the theme's Google font once it is loaded
/// (gfonts), else the bundled Inter cut nearest to the weight (see setup_fonts).
pub fn design_font(ctx: &egui::Context, size: f32, weight: f32, family: &str) -> FontId {
    if let Some(name) = crate::gfonts::family_for(ctx, family, weight) {
        return FontId::new(size.max(1.0), egui::FontFamily::Name(name.into()));
    }
    let name = if weight >= 650.0 {
        "design:design-700"
    } else if weight >= 550.0 {
        "design:design-600"
    } else if weight >= 450.0 {
        "design:design-500"
    } else {
        "design:design-400"
    };
    FontId::new(size.max(1.0), egui::FontFamily::Name(name.into()))
}

pub fn text_job(
    ctx: &egui::Context,
    text: &str,
    size: f32,
    line_height: f32,
    color: Color32,
    wrap: f32,
    align: TextAlign,
    weight: f32,
    family: &str,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut fmt = egui::TextFormat::simple(design_font(ctx, size, weight, family), color);
    fmt.line_height = Some(size * line_height.max(0.8));
    job.append(text, 0.0, fmt);
    job.wrap.max_width = if wrap.is_finite() && wrap > 0.0 { wrap } else { f32::INFINITY };
    job.halign = match align {
        TextAlign::Left => Align::LEFT,
        TextAlign::Center => Align::Center,
        TextAlign::Right => Align::RIGHT,
        TextAlign::Justify => Align::LEFT,
    };
    job.justify = align == TextAlign::Justify;
    job
}

fn measure_text(cx: &Cx, n: &Node, text: &str, wrap: f32) -> Vec2 {
    let (size, lh, weight) = text_size(n, cx.theme);
    let t = if text.is_empty() { " " } else { text };
    let mut job = text_job(cx.painter.ctx(), t, size, lh, Color32::WHITE, wrap, TextAlign::Left, weight, text_family(n, cx.theme));
    if n.props.max_lines > 0 {
        job.wrap.max_rows = n.props.max_lines as usize;
    }
    let g = cx.painter.layout_job(job);
    // galley size is a little loose on the last line; keep it as the box size
    vec2(g.size().x.ceil(), g.size().y.ceil())
}

fn pad_h(n: &Node) -> f32 {
    n.props.padding[0] + n.props.padding[2]
}
fn pad_v(n: &Node) -> f32 {
    n.props.padding[1] + n.props.padding[3]
}

/// Natural (Hug) size of a node with `max_w` available.
pub fn intrinsic(n: &Node, max_w: f32, cx: &Cx) -> Vec2 {
    let max_w = match n.props.width {
        Size::Fixed(v) => v,
        _ => max_w,
    };
    let inner_max = (max_w - pad_h(n)).max(0.0);
    let p = &n.props;
    let mut s = match n.kind {
        Kind::Text => measure_text(cx, n, &p.text, inner_max),
        Kind::Button | Kind::Badge | Kind::Chip => {
            let t = measure_text(cx, n, &p.text, f32::INFINITY);
            vec2(t.x.min(inner_max) + pad_h(n), t.y + pad_v(n))
        }
        Kind::Icon => {
            let s = if p.font_size > 0.0 { p.font_size } else { 24.0 };
            vec2(s, s)
        }
        Kind::Avatar => {
            let s = if p.font_size > 0.0 { p.font_size } else { 40.0 };
            vec2(s, s)
        }
        Kind::Image => vec2(max_w.min(160.0), 120.0),
        Kind::TextField => vec2(max_w.min(240.0), 48.0),
        Kind::Switch => vec2(52.0, 32.0),
        Kind::Checkbox => vec2(22.0, 22.0),
        Kind::Slider => vec2(max_w.min(200.0), 24.0),
        Kind::Divider => vec2(max_w.min(100.0), 1.0),
        Kind::Spacer => vec2(16.0, 16.0),
        Kind::LineChart | Kind::BarChart => vec2(max_w.min(200.0), 100.0),
        Kind::Progress => vec2(max_w.min(200.0), 8.0),
        Kind::Row => {
            let kids: Vec<&Node> = n.children.iter().filter(|c| c.props.visible).collect();
            let gaps = if kids.len() > 1 { p.gap * (kids.len() - 1) as f32 } else { 0.0 };
            // widths as the row will lay them out: fixed and hugging children first, then
            // the Fill children share what is left (so a grid beside an avatar is measured
            // at its real width, not the whole row's)
            let mut widths: Vec<Option<f32>> = kids
                .iter()
                .map(|c| match c.props.width {
                    Size::Fixed(v) => Some(v),
                    Size::Hug => Some(intrinsic(c, inner_max, cx).x.min(inner_max.max(0.0))),
                    Size::Fill => None,
                })
                .collect();
            let fixed: f32 = widths.iter().flatten().sum();
            let n_fill = widths.iter().filter(|w| w.is_none()).count();
            let mut w = fixed + gaps;
            if n_fill > 0 {
                let each = ((inner_max - fixed - gaps) / n_fill as f32).max(0.0);
                for (i, c) in kids.iter().enumerate() {
                    if widths[i].is_none() {
                        let natural = intrinsic(c, each.max(1.0), cx).x;
                        // when measured for a hugging parent, a Fill child counts at its natural width
                        let cw = if inner_max.is_finite() { each } else { natural };
                        widths[i] = Some(cw);
                        w += natural.min(cw);
                    }
                }
            }
            let mut h = 0.0f32;
            for (i, c) in kids.iter().enumerate() {
                let cw = widths[i].unwrap_or(0.0);
                let ch = match c.props.height {
                    Size::Fixed(v) => v,
                    _ => intrinsic(c, cw.max(1.0), cx).y,
                };
                h = h.max(ch);
            }
            vec2(w + pad_h(n), h + pad_v(n))
        }
        Kind::Column => {
            let kids: Vec<&Node> = n.children.iter().filter(|c| c.props.visible).collect();
            let mut w = 0.0f32;
            let mut h = 0.0f32;
            for c in &kids {
                let cw = match c.props.width {
                    Size::Fixed(v) => v,
                    _ => intrinsic(c, inner_max, cx).x.min(inner_max),
                };
                let ch = match c.props.height {
                    Size::Fixed(v) => v,
                    _ => intrinsic(c, cw.max(1.0), cx).y,
                };
                w = w.max(cw);
                h += ch;
            }
            if kids.len() > 1 {
                h += p.gap * (kids.len() - 1) as f32;
            }
            vec2(w + pad_h(n), h + pad_v(n))
        }
        Kind::Wrap => {
            let (_, size) = wrap_runs(n, inner_max, cx);
            vec2(size.x + pad_h(n), size.y + pad_v(n))
        }
        Kind::Container | Kind::Stack | Kind::Instance => {
            let mut w = 0.0f32;
            let mut h = 0.0f32;
            for c in n.children.iter().filter(|c| c.props.visible) {
                let cs = intrinsic(c, inner_max, cx);
                let cw = match c.props.width {
                    Size::Fixed(v) => v,
                    _ => cs.x,
                };
                let ch = match c.props.height {
                    Size::Fixed(v) => v,
                    _ => cs.y,
                };
                w = w.max(cw);
                h = h.max(ch);
            }
            vec2(w + pad_h(n), h + pad_v(n))
        }
    };
    if let Size::Fixed(v) = n.props.width {
        s.x = v;
    }
    if let Size::Fixed(v) = n.props.height {
        s.y = v;
    }
    let m = n.props.margin;
    s + vec2(m[0] + m[2], m[1] + m[3])
}

/// Lay out `root` filling `size` (a frame); rects are relative to the frame's top-left.
pub fn layout<'a>(root: &'a Node, size: Vec2, cx: &Cx) -> Vec<Laid<'a>> {
    let mut out = Vec::new();
    let rect = Rect::from_min_size(pos2(0.0, 0.0), size);
    place(root, rect, 0, root.id, cx, &mut out);
    out
}

/// Lay out a free-standing tree (component cell) at its natural size.
pub fn layout_hug<'a>(root: &'a Node, max_w: f32, cx: &Cx) -> (Vec<Laid<'a>>, Vec2) {
    let mut s = intrinsic(root, max_w, cx);
    if root.props.width == Size::Fill {
        s.x = max_w;
    }
    let mut out = Vec::new();
    place(root, Rect::from_min_size(pos2(0.0, 0.0), s), 0, root.id, cx, &mut out);
    (out, s)
}

fn place<'a>(n: &'a Node, rect: Rect, depth: usize, pick: u64, cx: &Cx, out: &mut Vec<Laid<'a>>) {
    let pick = if n.id != 0 { n.id } else { pick };
    // the margin is room the box keeps around itself inside the space it was given
    let m = n.props.margin;
    let rect = if m == [0.0; 4] {
        rect
    } else {
        Rect::from_min_max(
            pos2(rect.min.x + m[0], rect.min.y + m[1]),
            pos2((rect.max.x - m[2]).max(rect.min.x + m[0]), (rect.max.y - m[3]).max(rect.min.y + m[1])),
        )
    };
    out.push(Laid { node: n, rect, depth, pick });
    if n.children.is_empty() {
        return;
    }
    let p = &n.props;
    let inner = Rect::from_min_max(
        pos2(rect.min.x + p.padding[0], rect.min.y + p.padding[1]),
        pos2(
            (rect.max.x - p.padding[2]).max(rect.min.x + p.padding[0]),
            (rect.max.y - p.padding[3]).max(rect.min.y + p.padding[1]),
        ),
    );
    let kids: Vec<&'a Node> = n.children.iter().filter(|c| c.props.visible).collect();
    if kids.is_empty() {
        return;
    }
    match n.kind {
        Kind::Wrap => {
            let (items, _) = wrap_runs(n, inner.width(), cx);
            for (c, r) in items {
                place(c, r.translate(inner.min.to_vec2()), depth + 1, pick, cx, out);
            }
        }
        Kind::Row | Kind::Column => {
            let horiz = n.kind == Kind::Row;
            let main_len = if horiz { inner.width() } else { inner.height() };
            let cross_len = if horiz { inner.height() } else { inner.width() };
            let parent_hug_main = if horiz {
                matches!(p.width, Size::Hug)
            } else {
                matches!(p.height, Size::Hug)
            };
            // first pass: cross sizes for columns (width) are needed before heights
            let mut mains = vec![0.0f32; kids.len()];
            let mut crosses = vec![0.0f32; kids.len()];
            let mut fills = Vec::new();
            for (i, c) in kids.iter().enumerate() {
                let (msize, csize) = if horiz {
                    (c.props.width, c.props.height)
                } else {
                    (c.props.height, c.props.width)
                };
                if horiz {
                    match msize {
                        Size::Fixed(v) => mains[i] = v,
                        Size::Hug => mains[i] = intrinsic(c, main_len, cx).x.min(main_len.max(0.0)),
                        Size::Fill => {
                            if parent_hug_main {
                                mains[i] = intrinsic(c, main_len, cx).x;
                            } else {
                                fills.push(i);
                            }
                        }
                    }
                } else {
                    // column: width first
                    let cw = match csize {
                        Size::Fixed(v) => v,
                        Size::Fill => cross_len,
                        Size::Hug => {
                            if p.cross_align == CrossAlign::Stretch {
                                cross_len
                            } else {
                                intrinsic(c, cross_len, cx).x.min(cross_len)
                            }
                        }
                    };
                    crosses[i] = cw;
                    match msize {
                        Size::Fixed(v) => mains[i] = v,
                        Size::Hug => mains[i] = intrinsic(c, cw.max(1.0), cx).y,
                        Size::Fill => {
                            if parent_hug_main {
                                mains[i] = intrinsic(c, cw.max(1.0), cx).y;
                            } else {
                                fills.push(i);
                            }
                        }
                    }
                }
            }
            let gaps = p.gap * (kids.len().saturating_sub(1)) as f32;
            let used: f32 = mains.iter().sum::<f32>() + gaps;
            if !fills.is_empty() {
                let each = ((main_len - used) / fills.len() as f32).max(0.0);
                for &i in &fills {
                    mains[i] = each;
                }
            }
            if horiz {
                for (i, c) in kids.iter().enumerate() {
                    crosses[i] = match c.props.height {
                        Size::Fixed(v) => v,
                        Size::Fill => cross_len,
                        Size::Hug => {
                            if p.cross_align == CrossAlign::Stretch {
                                cross_len
                            } else {
                                intrinsic(c, mains[i].max(1.0), cx).y
                            }
                        }
                    };
                }
            }
            let total: f32 = mains.iter().sum::<f32>() + gaps;
            let leftover = (main_len - total).max(0.0);
            let (mut cursor, extra_gap) = match p.main_align {
                MainAlign::Start => (0.0, 0.0),
                MainAlign::Center => (leftover / 2.0, 0.0),
                MainAlign::End => (leftover, 0.0),
                MainAlign::SpaceBetween => {
                    if kids.len() > 1 {
                        (0.0, leftover / (kids.len() - 1) as f32)
                    } else {
                        (0.0, 0.0)
                    }
                }
                MainAlign::SpaceAround => {
                    let each = leftover / kids.len() as f32;
                    (each / 2.0, each)
                }
                MainAlign::SpaceEvenly => {
                    let each = leftover / (kids.len() + 1) as f32;
                    (each, each)
                }
            };
            for (i, c) in kids.iter().enumerate() {
                let cross_off = match p.cross_align {
                    CrossAlign::Start | CrossAlign::Stretch => 0.0,
                    CrossAlign::Center => (cross_len - crosses[i]) / 2.0,
                    CrossAlign::End => cross_len - crosses[i],
                };
                let r = if horiz {
                    Rect::from_min_size(
                        pos2(inner.min.x + cursor, inner.min.y + cross_off),
                        vec2(mains[i], crosses[i]),
                    )
                } else {
                    Rect::from_min_size(
                        pos2(inner.min.x + cross_off, inner.min.y + cursor),
                        vec2(crosses[i], mains[i]),
                    )
                };
                place(c, r, depth + 1, pick, cx, out);
                cursor += mains[i] + p.gap + extra_gap;
            }
        }
        _ => {
            // Container / Stack / Instance: overlay, aligned
            for c in kids {
                let cs = intrinsic(c, inner.width(), cx);
                let w = match c.props.width {
                    Size::Fixed(v) => v,
                    Size::Fill => inner.width(),
                    Size::Hug => cs.x.min(inner.width().max(cs.x.min(1e9))),
                };
                let h = match c.props.height {
                    Size::Fixed(v) => v,
                    Size::Fill => inner.height(),
                    Size::Hug => intrinsic(c, w.max(1.0), cx).y,
                };
                let x = inner.min.x + (inner.width() - w) * (p.align_x + 1.0) / 2.0;
                let y = inner.min.y + (inner.height() - h) * (p.align_y + 1.0) / 2.0;
                place(c, Rect::from_min_size(pos2(x, y), vec2(w, h)), depth + 1, pick, cx, out);
            }
        }
    }
}

/// Flow children left to right, starting a new run when the width is used up.
fn wrap_runs<'a>(n: &'a Node, max_w: f32, cx: &Cx) -> (Vec<(&'a Node, Rect)>, Vec2) {
    let gap = n.props.gap;
    let mut out = Vec::new();
    if n.props.columns > 0 {
        // grid: square cells (Flutter's GridView.count, child aspect ratio 1)
        let cols = n.props.columns as usize;
        let cell = ((max_w - gap * (cols - 1) as f32) / cols as f32).max(1.0);
        let kids: Vec<&Node> = n.children.iter().filter(|c| c.props.visible).collect();
        for (i, c) in kids.iter().enumerate() {
            let (col, row) = (i % cols, i / cols);
            out.push((*c, Rect::from_min_size(pos2(col as f32 * (cell + gap), row as f32 * (cell + gap)), vec2(cell, cell))));
        }
        let rows = kids.len().div_ceil(cols);
        let h = if rows == 0 { 0.0 } else { rows as f32 * cell + (rows - 1) as f32 * gap };
        return (out, vec2(max_w, h));
    }
    let (mut x, mut y, mut run_h, mut used_w) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for c in n.children.iter().filter(|c| c.props.visible) {
        let s = intrinsic(c, max_w, cx);
        let w = s.x.min(max_w.max(1.0));
        if x > 0.0 && x + w > max_w + 0.5 {
            y += run_h + gap;
            x = 0.0;
            run_h = 0.0;
        }
        out.push((c, Rect::from_min_size(pos2(x, y), vec2(w, s.y))));
        x += w + gap;
        run_h = run_h.max(s.y);
        used_w = used_w.max(x - gap);
    }
    let h = if out.is_empty() { 0.0 } else { y + run_h };
    (out, vec2(used_w, h))
}
