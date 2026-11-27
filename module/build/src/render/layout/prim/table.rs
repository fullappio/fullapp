use super::{intrinsic, layout, Intrinsic};
use crate::render::layout::geom::{Constraints, Offset, Size, PRECISION_ERROR_TOLERANCE};
use crate::render::layout::tree::{BoxId, BoxTree};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum ColumnWidth {
    Fixed(f64),
    Intrinsic { flex: Option<f64> },
    Shared(Rc<RefCell<Vec<f64>>>, usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CellAlign {
    #[default]
    Top,
    Middle,
    Bottom,
    Fill,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableGeometry {
    pub row_tops: Vec<f64>,
    pub column_lefts: Vec<f64>,
    pub width: f64,
}

#[derive(Clone, Debug)]
pub struct TableSpec {
    pub rows: usize,
    pub columns: usize,
    pub widths: Vec<ColumnWidth>,
    pub align: Vec<CellAlign>,
    pub decorated: bool,
    pub overlay: bool,
    pub geometry: Rc<RefCell<TableGeometry>>,
}

impl TableSpec {
    pub fn new(rows: usize, columns: usize, widths: Vec<ColumnWidth>, align: Vec<CellAlign>) -> TableSpec {
        TableSpec { rows, columns, widths, align, decorated: false, overlay: false, geometry: Rc::default() }
    }
    fn cell_offset(&self) -> usize {
        if self.decorated { self.rows } else { 0 }
    }
}

fn parts(t: &BoxTree, id: BoxId, s: &TableSpec) -> (Vec<BoxId>, Vec<BoxId>, Option<BoxId>) {
    let kids = &t.nodes[id.index()].children;
    let start = s.cell_offset();
    let end = (start + s.rows * s.columns).min(kids.len());
    let decorations = kids[..start.min(kids.len())].to_vec();
    let cells = kids[start.min(kids.len())..end].to_vec();
    let overlay = if s.overlay { kids.get(end).copied() } else { None };
    (decorations, cells, overlay)
}

fn column_cells(s: &TableSpec, cells: &[BoxId], x: usize) -> Vec<BoxId> {
    (0..s.rows).filter_map(|y| cells.get(x + y * s.columns).copied()).collect()
}

fn column_intrinsic(t: &mut BoxTree, s: &TableSpec, cells: &[BoxId], x: usize, dim: Intrinsic) -> f64 {
    match &s.widths[x] {
        ColumnWidth::Fixed(v) => *v,
        ColumnWidth::Shared(w, i) => w.borrow().get(*i).copied().unwrap_or(0.0),
        ColumnWidth::Intrinsic { .. } => column_cells(s, cells, x).into_iter().map(|c| intrinsic(t, c, dim, f64::INFINITY)).fold(0.0, f64::max),
    }
}

fn column_flex(s: &TableSpec, x: usize) -> Option<f64> {
    match &s.widths[x] {
        ColumnWidth::Intrinsic { flex } => *flex,
        _ => None,
    }
}

fn column_widths(t: &mut BoxTree, s: &TableSpec, cells: &[BoxId], c: Constraints) -> Vec<f64> {
    let n = s.columns;
    let mut widths = vec![0.0; n];
    let mut min_widths = vec![0.0; n];
    let mut flexes: Vec<Option<f64>> = vec![None; n];
    let (mut table_width, mut unflexed_table_width, mut total_flex) = (0.0, 0.0, 0.0);
    for x in 0..n {
        let max = column_intrinsic(t, s, cells, x, Intrinsic::MaxWidth);
        widths[x] = max;
        table_width += max;
        let min = column_intrinsic(t, s, cells, x, Intrinsic::MinWidth);
        min_widths[x] = min;
        match column_flex(s, x) {
            Some(f) => {
                flexes[x] = Some(f);
                total_flex += f;
            }
            None => unflexed_table_width += max,
        }
    }
    let (max_w, min_w) = (c.max_w, c.min_w);
    if total_flex > 0.0 {
        let target = if max_w.is_finite() { max_w } else { min_w };
        if table_width < target {
            let remaining = target - unflexed_table_width;
            for x in 0..n {
                if let Some(f) = flexes[x] {
                    let flexed = remaining * f / total_flex;
                    if widths[x] < flexed {
                        table_width += flexed - widths[x];
                        widths[x] = flexed;
                    }
                }
            }
        }
    } else if table_width < min_w {
        let delta = (min_w - table_width) / n as f64;
        for w in widths.iter_mut() {
            *w += delta;
        }
        table_width = min_w;
    }
    if table_width > max_w {
        let mut deficit = table_width - max_w;
        let mut available = n as i64;
        while deficit > PRECISION_ERROR_TOLERANCE && total_flex > PRECISION_ERROR_TOLERANCE {
            let mut new_total = 0.0;
            for x in 0..n {
                if let Some(f) = flexes[x] {
                    let new_width = widths[x] - deficit * f / total_flex;
                    if new_width <= min_widths[x] {
                        deficit -= widths[x] - min_widths[x];
                        widths[x] = min_widths[x];
                        flexes[x] = None;
                        available -= 1;
                    } else {
                        deficit -= widths[x] - new_width;
                        widths[x] = new_width;
                        new_total += f;
                    }
                }
            }
            total_flex = new_total;
        }
        while deficit > PRECISION_ERROR_TOLERANCE && available > 0 {
            let delta = deficit / available as f64;
            let mut new_available = 0;
            for x in 0..n {
                let room = widths[x] - min_widths[x];
                if room > 0.0 {
                    if room <= delta {
                        deficit -= room;
                        widths[x] = min_widths[x];
                    } else {
                        deficit -= delta;
                        widths[x] -= delta;
                        new_available += 1;
                    }
                }
            }
            available = new_available;
        }
    }
    widths
}

pub(super) fn perform(t: &mut BoxTree, id: BoxId, s: &TableSpec, c: Constraints, dry: bool) -> Size {
    let (decorations, cells, overlay) = parts(t, id, s);
    if s.rows * s.columns == 0 || cells.len() < s.rows * s.columns {
        let size = c.constrain(Size::ZERO);
        if !dry {
            *s.geometry.borrow_mut() = TableGeometry::default();
        }
        return size;
    }
    let widths = column_widths(t, s, &cells, c);
    let mut lefts = vec![0.0; s.columns];
    for x in 1..s.columns {
        lefts[x] = lefts[x - 1] + widths[x - 1];
    }
    let table_width = lefts[s.columns - 1] + widths[s.columns - 1];
    let mut tops = Vec::with_capacity(s.rows + 1);
    let mut top = 0.0;
    for y in 0..s.rows {
        tops.push(top);
        let mut row_height: f64 = 0.0;
        let mut sizes = vec![Size::ZERO; s.columns];
        for x in 0..s.columns {
            let i = x + y * s.columns;
            if s.align.get(i).copied().unwrap_or_default() != CellAlign::Fill {
                sizes[x] = layout(t, cells[i], Constraints::tight_for(Some(widths[x]), None), dry);
                row_height = row_height.max(sizes[x].h);
            }
        }
        if !dry {
            for x in 0..s.columns {
                let i = x + y * s.columns;
                let dy = match s.align.get(i).copied().unwrap_or_default() {
                    CellAlign::Top => 0.0,
                    CellAlign::Middle => (row_height - sizes[x].h) / 2.0,
                    CellAlign::Bottom => row_height - sizes[x].h,
                    CellAlign::Fill => {
                        layout(t, cells[i], Constraints::tight(Size::new(widths[x], row_height)), false);
                        0.0
                    }
                };
                t.nodes[cells[i].index()].offset = Offset::new(lefts[x], top + dy);
            }
        }
        top += row_height;
    }
    tops.push(top);
    let size = c.constrain(Size::new(table_width, top));
    if !dry {
        for (y, d) in decorations.iter().enumerate() {
            let h = tops.get(y + 1).copied().unwrap_or(top) - tops.get(y).copied().unwrap_or(top);
            layout(t, *d, Constraints::tight(Size::new(size.w, h.max(0.0))), false);
            t.nodes[d.index()].offset = Offset::new(0.0, tops.get(y).copied().unwrap_or(top));
        }
        if let Some(o) = overlay {
            layout(t, o, Constraints::tight(size), false);
            t.nodes[o.index()].offset = Offset::ZERO;
        }
        *s.geometry.borrow_mut() = TableGeometry { row_tops: tops, column_lefts: lefts, width: table_width };
    }
    size
}

pub(super) fn intrinsic_size(t: &mut BoxTree, id: BoxId, s: &TableSpec, dim: Intrinsic, extent: f64) -> f64 {
    let (_, cells, _) = parts(t, id, s);
    if cells.len() < s.rows * s.columns {
        return 0.0;
    }
    match dim {
        Intrinsic::MinWidth | Intrinsic::MaxWidth => (0..s.columns).map(|x| column_intrinsic(t, s, &cells, x, dim)).sum(),
        Intrinsic::MinHeight | Intrinsic::MaxHeight => {
            if s.rows * s.columns == 0 {
                return 0.0;
            }
            let widths = column_widths(t, s, &cells, Constraints::tight_for_finite(extent, f64::INFINITY));
            let mut total = 0.0;
            for y in 0..s.rows {
                let mut h: f64 = 0.0;
                for x in 0..s.columns {
                    h = h.max(intrinsic(t, cells[x + y * s.columns], Intrinsic::MaxHeight, widths[x]));
                }
                total += h;
            }
            total
        }
    }
}

pub trait LayoutHook {
    fn name(&self) -> &'static str {
        "_RenderLayoutBuilder"
    }
    fn constraints(&self, c: Constraints);
    fn build(&self, _t: &mut BoxTree, _c: Constraints) {}
}

impl std::fmt::Debug for dyn LayoutHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

pub(super) fn layout_builder(t: &mut BoxTree, id: BoxId, hook: &Rc<dyn LayoutHook>, c: Constraints, dry: bool) -> Size {
    if dry {
        return Size::ZERO;
    }
    hook.constraints(c);
    hook.build(t, c);
    match t.nodes[id.index()].children.first().copied() {
        Some(child) => {
            let s = layout(t, child, c, false);
            t.nodes[child.index()].offset = Offset::ZERO;
            c.constrain(s)
        }
        None => c.smallest(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::layout::prim::{layout_root, LeafRule, Prim};
    use crate::render::layout::compose;

    fn leaf(t: &mut BoxTree, w: f64, h: f64) -> BoxId {
        compose::leaf(t, LeafRule::Fixed(Size::new(w, h)))
    }

    #[test]
    fn intrinsic_columns_and_middle_cells() {
        let mut t = BoxTree::new();
        let cells: Vec<BoxId> = [(40.0, 10.0), (60.0, 20.0), (30.0, 30.0), (20.0, 10.0)].iter().map(|(w, h)| leaf(&mut t, *w, *h)).collect();
        let spec = TableSpec::new(2, 2, vec![ColumnWidth::Intrinsic { flex: None }; 2], vec![CellAlign::Middle; 4]);
        let geometry = spec.geometry.clone();
        let table = compose::multi(&mut t, Prim::Table(Rc::new(spec)), &cells, "Table");
        let size = layout_root(&mut t, table, Constraints::loose(Size::new(500.0, 500.0)));
        assert_eq!(size, Size::new(100.0, 50.0));
        assert_eq!(t.nodes[cells[1].index()].offset, Offset::new(40.0, 0.0));
        assert_eq!(t.nodes[cells[0].index()].offset, Offset::new(0.0, 5.0));
        assert_eq!(t.nodes[cells[3].index()].offset, Offset::new(40.0, 30.0));
        assert_eq!(geometry.borrow().row_tops, vec![0.0, 20.0, 50.0]);
    }

    #[test]
    fn flex_and_minimum_width() {
        let mut t = BoxTree::new();
        let cells: Vec<BoxId> = [(40.0, 10.0), (60.0, 20.0)].iter().map(|(w, h)| leaf(&mut t, *w, *h)).collect();
        let spec = TableSpec::new(1, 2, vec![ColumnWidth::Intrinsic { flex: None }, ColumnWidth::Intrinsic { flex: Some(1.0) }], vec![CellAlign::Top; 2]);
        let table = compose::multi(&mut t, Prim::Table(Rc::new(spec)), &cells, "Table");
        assert_eq!(layout_root(&mut t, table, Constraints::loose(Size::new(300.0, 100.0))).w, 300.0);
        let mut t = BoxTree::new();
        let cells: Vec<BoxId> = [(40.0, 10.0), (60.0, 20.0)].iter().map(|(w, h)| leaf(&mut t, *w, *h)).collect();
        let spec = TableSpec::new(1, 2, vec![ColumnWidth::Fixed(40.0), ColumnWidth::Fixed(60.0)], vec![CellAlign::Top; 2]);
        let table = compose::multi(&mut t, Prim::Table(Rc::new(spec)), &cells, "Table");
        layout_root(&mut t, table, Constraints { min_w: 200.0, max_w: 200.0, min_h: 0.0, max_h: 100.0 });
        assert_eq!(t.nodes[cells[1].index()].offset, Offset::new(90.0, 0.0));
    }
}
