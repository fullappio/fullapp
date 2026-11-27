//! The multi-child render boxes of Material's form widgets (conception § 3.4, step 6): `_RenderListTile`
//! (material/list_tile.dart:1252), `_RenderDecoration` (material/input_decorator.dart:717, the InputDecorator of a
//! TextField, a DropdownButtonFormField…) and `_RenderChip` (material/chip.dart, a ChoiceChip). Each is ported from
//! its `_computeSizes` / `_layout`, one function for the real and the dry layout (`ChildLayoutHelper`), the children
//! in the order of their slots.

use super::{actual_baseline, dry_baseline, intrinsic, layout, Intrinsic};
use crate::render::layout::geom::{Constraints, Edges, Offset, Size, TextBaseline};
use crate::render::layout::tree::{BoxId, BoxTree};

/// `ChildLayoutHelper.layoutChild` / `dryLayoutChild`.
fn lay(t: &mut BoxTree, c: BoxId, cons: Constraints, dry: bool) -> Size {
    layout(t, c, cons, dry)
}

/// `ChildLayoutHelper.getBaseline` / `getDryBaseline` (alphabetic).
fn base(t: &mut BoxTree, c: BoxId, cons: Constraints, dry: bool) -> Option<f64> {
    if dry {
        dry_baseline(t, c, cons, TextBaseline::Alphabetic)
    } else {
        actual_baseline(t, c, TextBaseline::Alphabetic)
    }
}

fn place(t: &mut BoxTree, c: BoxId, at: Offset, dry: bool) {
    if !dry {
        t.nodes[c.index()].offset = at;
    }
}

fn children(t: &BoxTree, id: BoxId) -> Vec<BoxId> {
    t.nodes[id.index()].children.clone()
}

// ---------------------------------------------------------------------------------------------------------------
// ListTile

/// `_ListTile`'s settings (the children are `[leading?, title, subtitle?, trailing?]`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ListTileSpec {
    pub leading: bool,
    pub subtitle: bool,
    pub trailing: bool,
    pub dense: bool,
    pub three_line: bool,
    /// `visualDensity` (horizontal, vertical).
    pub density: (f64, f64),
    pub horizontal_title_gap: f64,
    pub min_vertical_padding: f64,
    pub min_leading_width: f64,
    pub min_tile_height: Option<f64>,
}

impl ListTileSpec {
    /// The Material 3 defaults (`_LisTileDefaultsM3`, `ListTile.build`).
    pub fn m3(leading: bool, subtitle: bool, trailing: bool, dense: bool, density: (f64, f64)) -> ListTileSpec {
        ListTileSpec {
            leading,
            subtitle,
            trailing,
            dense,
            three_line: false,
            density,
            horizontal_title_gap: 16.0,
            min_vertical_padding: 8.0,
            min_leading_width: 24.0,
            min_tile_height: None,
        }
    }
    fn gap(&self) -> f64 {
        self.horizontal_title_gap + self.density.0 * 2.0
    }
    fn base_dy(&self) -> f64 {
        self.density.1 * 4.0
    }
    fn target_height(&self) -> f64 {
        self.min_tile_height.unwrap_or_else(|| {
            self.base_dy()
                + match (self.three_line, self.subtitle) {
                    (true, _) => if self.dense { 76.0 } else { 88.0 },
                    (false, true) => if self.dense { 64.0 } else { 72.0 },
                    (false, false) => if self.dense { 48.0 } else { 56.0 },
                }
        })
    }
    /// `[leading, title, subtitle, trailing]` from the children.
    fn slots(&self, kids: &[BoxId]) -> [Option<BoxId>; 4] {
        let mut it = kids.iter().copied();
        let leading = if self.leading { it.next() } else { None };
        let title = it.next();
        let subtitle = if self.subtitle { it.next() } else { None };
        let trailing = if self.trailing { it.next() } else { None };
        [leading, title, subtitle, trailing]
    }
    /// `ListTileTitleAlignment.threeLine._yOffsetFor` (the Material 3 default).
    fn y_for(&self, child_h: f64, tile_h: f64) -> f64 {
        if self.three_line { self.min_vertical_padding } else { (tile_h - child_h) / 2.0 }
    }
}

/// `_RenderListTile._computeSizes` (+ positions in the real layout).
pub fn list_tile_perform(t: &mut BoxTree, id: BoxId, s: &ListTileSpec, c: Constraints, dry: bool) -> Size {
    let kids = children(t, id);
    let [leading, title, subtitle, trailing] = s.slots(&kids);
    let loose = c.loosen();
    let tile_w = loose.max_w;
    let icon_c = loose.enforce(Constraints::new(0.0, f64::INFINITY, 0.0, if s.dense { 48.0 } else { 56.0 } + s.base_dy()));
    let leading_size = leading.map(|b| lay(t, b, icon_c, dry));
    let trailing_size = trailing.map(|b| lay(t, b, icon_c, dry));
    let title_start = leading_size.map_or(0.0, |l| s.min_leading_width.max(l.w) + s.gap());
    let adjusted_trailing = trailing_size.map_or(0.0, |tr| (tr.w + s.gap()).max(32.0));
    let text_c = loose.tighten(Some(tile_w - title_start - adjusted_trailing), None);
    let title_h = title.map_or(0.0, |b| lay(t, b, text_c, dry).h);
    let (title_y, tile_h);
    match subtitle {
        None => {
            tile_h = s.target_height().max(title_h + 2.0 * s.min_vertical_padding);
            title_y = (tile_h - title_h) / 2.0;
        }
        Some(sub) => {
            let sub_h = lay(t, sub, text_c, dry).h;
            let title_base = title.and_then(|b| base(t, b, text_c, dry)).unwrap_or(title_h);
            let sub_base = base(t, sub, text_c, dry).unwrap_or(sub_h);
            let target_title_y = (if s.three_line { if s.dense { 22.0 } else { 28.0 } } else if s.dense { 28.0 } else { 32.0 }) - title_base;
            let target_sub_y = (if s.three_line { if s.dense { 42.0 } else { 48.0 } } else if s.dense { 48.0 } else { 52.0 }) + s.density.1 * 2.0 - sub_base;
            let half_overlap = (target_title_y + title_h - target_sub_y).max(0.0) / 2.0;
            let ideal_title_y = target_title_y - half_overlap;
            let ideal_sub_y = target_sub_y + half_overlap;
            let compact = ideal_title_y < s.min_vertical_padding || ideal_sub_y + sub_h + s.min_vertical_padding > s.target_height();
            place(t, sub, Offset::new(title_start, if compact { s.min_vertical_padding + title_h } else { ideal_sub_y }), dry);
            tile_h = if compact { 2.0 * s.min_vertical_padding + title_h + sub_h } else { s.target_height() };
            title_y = if compact { s.min_vertical_padding } else { ideal_title_y };
        }
    }
    if let Some(b) = title {
        place(t, b, Offset::new(title_start, title_y), dry);
    }
    if let (Some(b), Some(ls)) = (leading, leading_size) {
        place(t, b, Offset::new(0.0, s.y_for(ls.h, tile_h)), dry);
    }
    if let (Some(b), Some(ts)) = (trailing, trailing_size) {
        place(t, b, Offset::new(tile_w - ts.w, s.y_for(ts.h, tile_h)), dry);
    }
    c.constrain(Size::new(tile_w, tile_h))
}

pub fn list_tile_intrinsic(t: &mut BoxTree, id: BoxId, s: &ListTileSpec, dim: Intrinsic, extent: f64) -> f64 {
    let kids = children(t, id);
    let [leading, title, subtitle, trailing] = s.slots(&kids);
    let mut w = |b: Option<BoxId>, d: Intrinsic| b.map_or(0.0, |b| intrinsic(t, b, d, extent));
    match dim {
        Intrinsic::MinWidth | Intrinsic::MaxWidth => {
            let lead = if leading.is_some() { w(leading, dim).max(s.min_leading_width) + s.gap() } else { 0.0 };
            lead + w(title, dim).max(w(subtitle, dim)) + w(trailing, Intrinsic::MaxWidth)
        }
        Intrinsic::MinHeight | Intrinsic::MaxHeight => {
            s.target_height().max(w(title, Intrinsic::MinHeight) + w(subtitle, Intrinsic::MinHeight))
        }
    }
}

/// The title's baseline (`computeDistanceToActualBaseline`).
pub fn list_tile_baseline(t: &mut BoxTree, id: BoxId, s: &ListTileSpec, which: TextBaseline) -> Option<f64> {
    let kids = children(t, id);
    let title = s.slots(&kids)[1]?;
    actual_baseline(t, title, which).map(|b| b + t.nodes[title.index()].offset.y)
}

// ---------------------------------------------------------------------------------------------------------------
// InputDecorator

/// `_Decoration`'s settings for the layout (the children are `[container, input?, label?, hint?, prefixIcon?,
/// suffixIcon?, helperError?]`; no icon, prefix / suffix text, helper or counter yet — the export writes none of them
/// on the canvas's fields; the error is the message of a field that failed Validate Form in the preview).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DecoratorSpec {
    /// Start, top, end, bottom (LTR).
    pub content_padding: Edges,
    pub input_gap: f64,
    pub floating_label_height: f64,
    pub outline: bool,
    pub is_dense: bool,
    pub is_collapsed: bool,
    pub is_empty: bool,
    pub maintain_hint_size: bool,
    /// `visualDensity.baseSizeAdjustment.dy`.
    pub density_dy: f64,
    pub floating_label_progress: f64,
    /// The border's width: an outline's floating label sits across its top (`floatingY`).
    pub border_weight: f64,
    pub align_label_with_hint: bool,
    pub expands: bool,
    pub input: bool,
    pub label: bool,
    pub hint: bool,
    pub prefix_icon: bool,
    pub suffix_icon: bool,
    /// `_HelperError` with an error text (its `Text`).
    pub helper_error: bool,
}

impl DecoratorSpec {
    fn slots(&self, kids: &[BoxId]) -> [Option<BoxId>; 7] {
        let mut it = kids.iter().copied();
        let container = it.next();
        let input = if self.input { it.next() } else { None };
        let label = if self.label { it.next() } else { None };
        let hint = if self.hint { it.next() } else { None };
        let prefix = if self.prefix_icon { it.next() } else { None };
        let suffix = if self.suffix_icon { it.next() } else { None };
        let helper_error = if self.helper_error { it.next() } else { None };
        [container, input, label, hint, prefix, suffix, helper_error]
    }
    /// `TextAlignVertical.center` for an outline, `top` otherwise (`_defaultTextAlignVertical`), as -1..1.
    fn text_align_vertical(&self) -> f64 {
        if self.is_outline_aligned() { 0.0 } else { -1.0 }
    }
    fn is_outline_aligned(&self) -> bool {
        !self.is_collapsed && self.outline
    }
}

/// `_InputDecoratorState` positions the label (and the border's gap) after layout; what the paint step needs.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct DecoratorLayout {
    pub container_height: f64,
    pub baseline: f64,
}

/// The `prefixToInputGap` / `inputToSuffixGap` of Material 3.
const ICON_GAP: f64 = 4.0;
/// `kMinInteractiveDimension`.
const MIN_INTERACTIVE: f64 = 48.0;
/// `_RenderDecoration.subtextGap` (Material 3).
const SUBTEXT_GAP: f64 = 4.0;

/// `_RenderDecoration._layout` then `performLayout`'s positions.
pub fn decorator_perform(t: &mut BoxTree, id: BoxId, s: &DecoratorSpec, c: Constraints, dry: bool) -> Size {
    let kids = children(t, id);
    let [container, input, label, hint, prefix_icon, suffix_icon, helper_error] = s.slots(&kids);
    let p = s.content_padding;
    let bc = c.loosen();
    let container_c = bc;
    let content_c = container_c.deflate(Edges::ltrb(p.left + s.input_gap, 0.0, p.right + s.input_gap, 0.0));
    // `_computeSubtextSizes`: the error under the container (no counter).
    let subtext = helper_error.and_then(|b| {
        let size = lay(t, b, content_c, dry);
        (size.h > 0.0).then(|| (base(t, b, content_c, dry).unwrap_or(size.h) + SUBTEXT_GAP, size.h + SUBTEXT_GAP))
    });
    let (subtext_ascent, subtext_h) = subtext.unwrap_or((0.0, 0.0));
    let prefix_size = prefix_icon.map_or(Size::ZERO, |b| lay(t, b, container_c, dry));
    let suffix_size = suffix_icon.map_or(Size::ZERO, |b| lay(t, b, container_c, dry));
    let start_inset = if prefix_icon.is_none() { p.left + s.input_gap } else { prefix_size.w + ICON_GAP };
    let end_inset = if suffix_icon.is_none() { p.right + s.input_gap } else { suffix_size.w + ICON_GAP };
    let input_w = (c.max_w - start_inset - end_inset).max(0.0);
    let top_height = match label {
        Some(l) => {
            let suffix_space = if s.outline { lerp(suffix_size.w, p.right, s.floating_label_progress) } else { suffix_size.w };
            let label_w = (c.max_w
                - (s.input_gap * 2.0
                    + if prefix_icon.is_none() { p.left } else { prefix_size.w }
                    + if suffix_icon.is_none() { p.right } else { suffix_space }))
                .max(0.0);
            let inverted = lerp(1.0, 1.0 / 0.75, s.floating_label_progress);
            let label_c = Constraints::new(bc.min_w, label_w * inverted, bc.min_h, bc.max_h);
            let ls = lay(t, l, label_c, dry);
            if s.outline {
                (s.floating_label_height - base(t, l, label_c, dry).unwrap_or(ls.h)).max(0.0)
            } else {
                s.floating_label_height
            }
        }
        None => 0.0,
    };
    let bottom_height = subtext_h;
    let input_c = bc.deflate(Edges::ltrb(0.0, p.top + p.bottom + top_height + bottom_height + s.density_dy, 0.0, 0.0)).tighten(Some(input_w), None);
    let hint_c = bc.tighten(Some(input_w), None);
    let input_size = input.map_or(Size::ZERO, |b| lay(t, b, input_c, dry));
    let hint_size = hint.map_or(Size::ZERO, |b| lay(t, b, hint_c, dry));
    let input_base = input.map_or(0.0, |b| base(t, b, input_c, dry).unwrap_or(input_size.h));
    let hint_base = hint.map_or(0.0, |b| base(t, b, hint_c, dry).unwrap_or(hint_size.h));
    let input_h = (if s.is_empty || s.maintain_hint_size { hint_size.h } else { 0.0 }).max(input_size.h);
    let internal_base = input_base.max(hint_base);
    let (fix_above, fix_below) = (0.0, 0.0);
    let fix_icon_h = prefix_size.h.max(suffix_size.h);
    let content_h = fix_icon_h.max(top_height + p.top + fix_above + input_h + fix_below + p.bottom + s.density_dy);
    let min_container = if s.is_dense || s.is_collapsed || s.expands { input_h } else { MIN_INTERACTIVE };
    let max_container = (bc.max_h - bottom_height).max(0.0);
    let container_h = if s.expands { max_container } else { content_h.max(min_container).min(max_container) };
    let interactive = if min_container > content_h { (min_container - content_h) / 2.0 } else { 0.0 };
    let overflow = (content_h - max_container).max(0.0);
    let tav = s.text_align_vertical();
    let tav_factor = (tav + 1.0) / 2.0;
    let baseline_adjustment = fix_above - overflow * (1.0 - tav_factor);
    let top_input_baseline = p.top + top_height + internal_base + baseline_adjustment + interactive + s.density_dy / 2.0;
    let max_content_h = container_h - p.top - p.bottom - top_height - s.density_dy;
    let alignable = fix_above + input_h + fix_below;
    let max_vertical_offset = max_content_h - alignable;
    let baseline = if s.is_outline_aligned() {
        let center = internal_base + baseline_adjustment / 2.0 + (container_h - input_h) / 2.0;
        let top = top_input_baseline;
        let bottom = top_input_baseline + max_vertical_offset;
        let basis = if tav <= 0.0 { (center - top).max(0.0) } else { (bottom - center).max(0.0) };
        center + basis * tav
    } else {
        top_input_baseline + max_vertical_offset * tav_factor
    };
    let size = c.constrain(Size::new(c.max_w, container_h + subtext_h));
    if dry {
        return size;
    }
    // performLayout: the container, then the children on the baseline or centred.
    if let Some(b) = container {
        lay(t, b, Constraints::tight(Size::new(size.w, container_h)), false);
        place(t, b, Offset::ZERO, false);
    }
    let center = |t: &mut BoxTree, b: BoxId, x: f64| {
        let h = t.nodes[b.index()].size.h;
        t.nodes[b.index()].offset = Offset::new(x, (container_h - h) / 2.0);
        t.nodes[b.index()].size.w
    };
    let on_baseline = |t: &mut BoxTree, b: BoxId, x: f64| {
        let d = super::distance_to_baseline(t, b, TextBaseline::Alphabetic, false).unwrap_or(0.0);
        t.nodes[b.index()].offset = Offset::new(x, baseline - d);
    };
    let mut start = p.left;
    let end = size.w - p.right;
    match prefix_icon {
        Some(b) => {
            start -= p.left;
            start += center(t, b, start);
            start += ICON_GAP;
        }
        None => start += s.input_gap,
    }
    if let Some(l) = label {
        if s.floating_label_progress >= 1.0 {
            // Floating (`_RenderDecoration.paint`'s `floatingY`): across an outline's top, else at the content's top; its
            // box keeps its size, scaled to 0.75 from its top left when painted (`layout::forms::input_decorator`).
            let h = t.nodes[l.index()].size.h;
            let y = if s.outline { -h * 0.75 / 2.0 + s.border_weight / 2.0 } else { p.top + s.density_dy / 2.0 };
            t.nodes[l.index()].offset = Offset::new(start, y);
        } else if s.align_label_with_hint {
            on_baseline(t, l, start);
        } else {
            center(t, l, start);
        }
    }
    if let Some(b) = input {
        on_baseline(t, b, start);
    }
    if let Some(b) = hint {
        on_baseline(t, b, start);
    }
    // The suffix icon against the end (the suffix text, not ported, would follow it).
    if let Some(b) = suffix_icon {
        let w = t.nodes[b.index()].size.w;
        center(t, b, end + p.right - w);
    }
    if let Some(b) = helper_error.filter(|_| subtext.is_some()) {
        let d = super::distance_to_baseline(t, b, TextBaseline::Alphabetic, false).unwrap_or(0.0);
        t.nodes[b.index()].offset = Offset::new(p.left + s.input_gap, container_h + subtext_ascent - d);
    }
    t.nodes[id.index()].scroll_extent = 0.0;
    size
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn decorator_intrinsic(t: &mut BoxTree, id: BoxId, s: &DecoratorSpec, dim: Intrinsic, extent: f64) -> f64 {
    let kids = children(t, id);
    let [_, input, label, hint, prefix_icon, suffix_icon, helper_error] = s.slots(&kids);
    let p = s.content_padding;
    let mut get = |b: Option<BoxId>, d: Intrinsic, e: f64| b.map_or(0.0, |b| intrinsic(t, b, d, e));
    match dim {
        Intrinsic::MinWidth | Intrinsic::MaxWidth => {
            let content = if s.is_empty || s.maintain_hint_size { get(hint, dim, extent) } else { 0.0 }.max(get(input, dim, extent));
            let content = content.max(get(label, dim, extent));
            get(prefix_icon, dim, extent)
                + if prefix_icon.is_some() { ICON_GAP } else { p.left + s.input_gap }
                + content
                + if suffix_icon.is_some() { ICON_GAP } else { p.right + s.input_gap }
                + get(suffix_icon, dim, extent)
        }
        Intrinsic::MinHeight | Intrinsic::MaxHeight => {
            let input_h = get(input, Intrinsic::MinHeight, extent).max(if s.is_empty || s.maintain_hint_size { get(hint, Intrinsic::MinHeight, extent) } else { 0.0 });
            let label_h = if label.is_some() { s.floating_label_height } else { 0.0 };
            let content = label_h + p.top + input_h + p.bottom + s.density_dy;
            let icons = get(prefix_icon, Intrinsic::MinHeight, extent).max(get(suffix_icon, Intrinsic::MinHeight, extent));
            let min = if s.is_dense || s.is_collapsed { 0.0 } else { MIN_INTERACTIVE };
            let width = (extent - p.left - p.right - 2.0 * s.input_gap).max(0.0);
            let error = get(helper_error, Intrinsic::MinHeight, width);
            content.max(icons).max(min) + if error > 0.0 { error + SUBTEXT_GAP } else { 0.0 }
        }
    }
}

/// The input's baseline (`computeDistanceToActualBaseline`).
pub fn decorator_baseline(t: &mut BoxTree, id: BoxId, s: &DecoratorSpec, which: TextBaseline) -> Option<f64> {
    let kids = children(t, id);
    let input = s.slots(&kids)[1]?;
    actual_baseline(t, input, which).map(|b| b + t.nodes[input.index()].offset.y)
}

// ---------------------------------------------------------------------------------------------------------------
// Chip

/// `_ChipRenderTheme`'s layout settings (the child is the label; no avatar, no delete icon, no checkmark: a
/// FlutterFlowChoiceChips chip without an icon).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ChipSpec {
    pub padding: Edges,
    pub label_padding: Edges,
    /// `visualDensity.baseSizeAdjustment.dy`.
    pub density_dy: f64,
}

/// `_kChipHeight`.
const CHIP_HEIGHT: f64 = 32.0;

/// `_RenderChip._computeSizes` (+ the label's position).
pub fn chip_perform(t: &mut BoxTree, id: BoxId, s: &ChipSpec, c: Constraints, dry: bool) -> Size {
    let kids = children(t, id);
    let Some(label) = kids.first().copied() else { return c.smallest() };
    let content_c = c.loosen();
    let raw = super::dry_layout(t, label, content_c);
    let lp = s.label_padding;
    let content = (CHIP_HEIGHT - s.padding.vertical() + lp.vertical()).max(raw.h + lp.vertical());
    let free = content_c.max_w - lp.horizontal() - s.padding.horizontal();
    let max_label_w = free.max(0.0);
    let label_c = Constraints::new(0.0, if max_label_w.is_finite() { max_label_w } else { raw.w }, raw.h, content);
    let ls = lay(t, label, label_c, dry);
    let label_size = Size::new(ls.w + lp.horizontal(), ls.h + lp.vertical());
    let density = s.density_dy / 2.0;
    let overall = Size::new(label_size.w, content + density);
    let padded = Size::new(overall.w + s.padding.horizontal(), overall.h + s.padding.vertical());
    // The label, centred in the content's height (`performLayout`).
    let y = (content - label_size.h + density) / 2.0 + ((label_size.h - lp.vertical()) - ls.h) / 2.0;
    place(t, label, Offset::new(s.padding.left + lp.left, s.padding.top + y + lp.top), dry);
    c.constrain(padded)
}

pub fn chip_intrinsic(t: &mut BoxTree, id: BoxId, s: &ChipSpec, dim: Intrinsic, extent: f64) -> f64 {
    let kids = children(t, id);
    let label = kids.first().copied();
    let get = |t: &mut BoxTree, d| label.map_or(0.0, |b| intrinsic(t, b, d, extent));
    match dim {
        Intrinsic::MinWidth | Intrinsic::MaxWidth => s.padding.horizontal() + s.label_padding.horizontal() + get(t, dim),
        Intrinsic::MinHeight | Intrinsic::MaxHeight => {
            CHIP_HEIGHT.max(s.padding.vertical() + s.label_padding.vertical() + get(t, Intrinsic::MinHeight))
        }
    }
}
