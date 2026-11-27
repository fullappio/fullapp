//! Storyboard: every page (and, when shown, every component) as a live card on a board you can pan and zoom,
//! with arrows for the navigation between them. Follows the original's Storyboard V2 (StoryboardPageV2,
//! StoryboardPageCard, StoryboardEdge, StoryboardMiniMap, StoryboardLegendV2; see MECHANICS.md).

use crate::widget_icons::IconPaint;
use crate::app::*;
use crate::model::*;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Width of a card's screen on the board at 100 % zoom (estimated).
pub const CARD_W: f32 = 240.0;
// computeStoryboardLayout 0x1ed6eb8: PP 0x10d5a0 = 160, PP 0x20ad8 = 120.
const GAP_X: f32 = 160.0;
const GAP_Y: f32 = 120.0;
const HEADER: f32 = 30.0;
/// View › Descriptions (panels/04-storyboard/01-view-menu).
const DESCRIPTIONS: &str = "storyboard_descriptions";
// StoryboardController::ctor 0x22dc658 and InfiniteCanvasController zoom helpers.
use crate::verified::STORYBOARD_ZOOM_MIN as ZOOM_MIN;
const ZOOM_MAX: f32 = 2.0;
const ZOOM_IN: f32 = 1.25; // 0x1edb64c
const ZOOM_OUT: f32 = 0.8; // 0x1edb568, PP 0x59208
const FIT_PADDING: f32 = 48.0; // 0x1edb788, PP 0xdbe00 (viewport pixels)
const FOCUS_PADDING: f32 = 96.0; // focusPage 0x1edeea8, PP 0x174b90
// storyboardEdgeHiddenAtOverview 0x1117800 and storyboardEdgeTierColor 0x1115e78.
const EDGE_OVERVIEW_ZOOM: f32 = 0.25;
const EDGE_OVERVIEW_SPAN: f32 = 3200.0;
const EDGE_FADED_ALPHA: f32 = 0.25;
// _StoryboardEdgePainter::paint 0x1113e28..0x1113eb4 uses view-space widths.
const EDGE_WIDTH: f32 = 2.5;
const EDGE_HIGHLIGHT_WIDTH: f32 = 3.0;
// _dashPath 0x1114e7c and _LegendLinePainter::paint 0x1127dd4.
const EDGE_DASH_LENGTH: f32 = 9.0;
// _orthogonalPath 0x1115b78..0x1115c5c: min(12, min(lengths) / 2), curve iff >= 1.
const EDGE_CORNER_RADIUS: f32 = 12.0;
const EDGE_MIN_CORNER_RADIUS: f32 = 1.0;
// _paintArrowHead 0x1115394: PP 0x16d7e8 = IEEE-754 0x4015999999999999.
use crate::verified::STORYBOARD_ARROW_HALF_WIDTH as EDGE_ARROW_HALF_WIDTH;
// _StoryboardMiniMap layout 0x27be4e8, PP 0x121dd0.
const MINIMAP_SIZE: Vec2 = vec2(190.0, 132.0);
/// Id of the Navigation Bar hub chip (StoryboardSceneHubChipGroup).
const NAV_HUB: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeKind {
    Navigate,
    NavBar,
    Dialog,
    BottomSheet,
}

impl EdgeKind {
    pub fn label(self) -> &'static str {
        match self {
            EdgeKind::Navigate => "Navigate To",
            EdgeKind::NavBar => "Navigation Bar",
            EdgeKind::Dialog => "Dialog",
            EdgeKind::BottomSheet => "Bottom Sheet",
        }
    }
    /// Neutral connections visible in the original 200_storyboard capture.
    pub fn color(self) -> Color32 {
        Color32::from_rgb(0x34, 0x38, 0x3D)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    /// Source page or component (NAV_HUB for the navigation bar).
    pub from: u64,
    /// The widget whose action navigates (the arrow starts there); None for page-load actions.
    pub anchor: Option<u64>,
    pub anchor_name: String,
    pub to: u64,
    pub kind: EdgeKind,
    pub trigger: Option<Trigger>,
    pub action: Option<crate::actions::Sel>,
}

pub struct StoryUi {
    pub pan: Vec2,
    pub zoom: f32,
    pub fitted: bool,
    viewport_size: Vec2,
    pub show_nav: bool,
    pub show_components: bool,
    pub show_legend: bool,
    pub show_minimap: bool,
    pub show_unconnected: bool,
    pub focus_flow: bool,
    pub search: String,
    search_open: bool,
    pub selected: HashSet<u64>,
    pub edge: Option<Edge>,
    pub marquee: Option<(Pos2, Pos2)>,
    /// Card the context menu was opened on.
    menu_card: Option<u64>,
    /// Card being dragged and where it was grabbed.
    drag: Option<u64>,
}

impl Default for StoryUi {
    fn default() -> Self {
        StoryUi { pan: Vec2::ZERO, zoom: 1.0, fitted: false, viewport_size: Vec2::ZERO, show_nav: true, show_components: false, show_legend: true, show_minimap: true, show_unconnected: false, focus_flow: false, search: String::new(), search_open: false, selected: HashSet::new(), edge: None, marquee: None, menu_card: None, drag: None }
    }
}

impl StoryUi {
    fn connects_selection(&self, edge: &Edge) -> bool {
        self.selected.contains(&edge.from) || self.selected.contains(&edge.to)
    }

    // focusNeighborhood 0x1118150: selected keys plus their incoming/outgoing neighbours.
    fn focus_neighborhood(&self, edges: &[Edge]) -> HashSet<u64> {
        if !self.focus_flow || self.selected.is_empty() {
            return HashSet::new();
        }
        let mut focus = self.selected.clone();
        for edge in edges {
            if self.selected.contains(&edge.from) { focus.insert(edge.to); }
            if self.selected.contains(&edge.to) { focus.insert(edge.from); }
        }
        focus
    }

    fn shows_edge(&self, edge: &Edge, focus: &HashSet<u64>) -> bool {
        // computeStoryboardEdgeScene 0x1116950..0x1116984 tests either endpoint.
        self.show_nav && (focus.is_empty() || focus.contains(&edge.from) || focus.contains(&edge.to))
    }

    fn edge_tier(&self, edge: &Edge) -> EdgeTier {
        // tierFor 0x111807c: an active edge identity takes precedence over page selection.
        if let Some(active) = &self.edge {
            if active == edge { EdgeTier::Highlighted } else { EdgeTier::Faded }
        } else if self.selected.is_empty() {
            EdgeTier::Normal
        } else if self.connects_selection(edge) {
            EdgeTier::Highlighted
        } else {
            EdgeTier::Faded
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeTier { Normal, Highlighted, Faded }

impl EdgeTier {
    fn width(self) -> f32 {
        match self {
            Self::Highlighted => EDGE_HIGHLIGHT_WIDTH,
            Self::Normal | Self::Faded => EDGE_WIDTH,
        }
    }

    fn color(self, base: Color32) -> Color32 {
        match self {
            Self::Normal => base,
            // Highlight RGB remains a reconstruction choice; the original receives it from its theme.
            Self::Highlighted => Color32::from_rgb(0x4B, 0x9B, 0xFF),
            Self::Faded => {
                let [r, g, b, alpha] = base.to_srgba_unmultiplied();
                Color32::from_rgba_unmultiplied(r, g, b, (f32::from(alpha) * EDGE_FADED_ALPHA).round() as u8)
            }
        }
    }
}

fn edge_hidden_at_overview(tier: EdgeTier, zoom: f32, screen_points: &[Pos2]) -> bool {
    if tier == EdgeTier::Highlighted || zoom >= EDGE_OVERVIEW_ZOOM || screen_points.is_empty() {
        return false;
    }
    let bounds = Rect::from_points(screen_points);
    bounds.width().max(bounds.height()) / zoom > EDGE_OVERVIEW_SPAN
}

fn call_of(a: &Action) -> Option<ActionCall> {
    match a {
        Action::Do(c) => Some(c.clone()),
        other => crate::actions::to_call(other),
    }
}

/// Keep the action's branch path so an arrow opens the exact source action.
fn navigation_actions(actions: &[Action]) -> Vec<(ActionCall, crate::actions::Sel)> {
    let mut found = Vec::new();
    for (idx, action) in actions.iter().enumerate() {
        if let Some(call) = call_of(action).filter(|call| !call.disabled
            && matches!(call.kind.as_str(), "navigate_to" | "bottom_sheet" | "custom_dialog")) {
            found.push((call, crate::actions::Sel { path: vec![], idx }));
        }
        for (branch, actions) in action.branches().iter().enumerate() {
            for (call, mut selection) in navigation_actions(actions) {
                selection.path.insert(0, (idx, branch));
                found.push((call, selection));
            }
        }
    }
    found
}

/// The arrows of the storyboard (the original's computeStoryboardEdgeScene): Navigate To actions, the
/// navigation bar, and the components opened as a dialog or bottom sheet.
pub fn edges(p: &Project, show_nav: bool, show_components: bool) -> Vec<Edge> {
    let mut out = vec![];
    let add_from = |from: u64, anchor: Option<u64>, name: &str, trigger: Option<Trigger>, acts: &[Action], out: &mut Vec<Edge>| {
        for (c, action) in navigation_actions(acts) {
            let target = |k: &str| c.params.get(k).and_then(|v| v.parse::<u64>().ok());
            let (kind, to) = match c.kind.as_str() {
                "navigate_to" => (EdgeKind::Navigate, target("page")),
                "bottom_sheet" if show_components => (EdgeKind::BottomSheet, target("component")),
                "custom_dialog" if show_components => (EdgeKind::Dialog, target("component")),
                _ => continue,
            };
            let to = to.filter(|id| match kind {
                EdgeKind::Navigate => p.page(*id).is_some(),
                EdgeKind::Dialog | EdgeKind::BottomSheet => p.component(*id).is_some() && p.storyboard_components.contains(id),
                EdgeKind::NavBar => false,
            });
            if let Some(to) = to {
                out.push(Edge { from, anchor, anchor_name: name.to_string(), to, kind, trigger, action: Some(action) });
            }
        }
    };
    for pg in &p.pages {
        add_from(pg.id, None, "On Page Load", None, &pg.on_load, &mut out);
        pg.root.walk(&mut |n| {
            for f in &n.flows {
                add_from(pg.id, Some(n.id), &n.display_name(), Some(f.trigger), &f.actions, &mut out);
            }
        });
    }
    if show_components {
        for c in p.components.iter().filter(|c| p.storyboard_components.contains(&c.id)) {
            c.root.walk(&mut |n| {
                for f in &n.flows {
                    add_from(c.id, Some(n.id), &n.display_name(), Some(f.trigger), &f.actions, &mut out);
                }
            });
        }
    }
    if show_nav && p.show_nav_bar {
        for pg in p.pages.iter().filter(|pg| pg.nav_item.is_some()) {
            out.push(Edge { from: NAV_HUB, anchor: None, anchor_name: pg.nav_item.as_ref().map(|n| n.label.clone()).unwrap_or_default(), to: pg.id, kind: EdgeKind::NavBar, trigger: None, action: None });
        }
    }
    let ids: HashSet<u64> = p.pages.iter().map(|x| x.id).chain(p.storyboard_components.iter().copied()).chain([NAV_HUB]).collect();
    out.retain(|e| ids.contains(&e.to) && ids.contains(&e.from));
    out
}

/// Original three-pass row ordering, recovered from 0x1ed84e4..0x1ed9304.
fn reduce_crossings(columns: &mut BTreeMap<usize, Vec<u64>>, depth: &HashMap<u64, usize>, edges: &[Edge], entry: u64) {
    if columns.len() < 2 {
        return;
    }
    let mut neighbors: HashMap<u64, Vec<u64>> = HashMap::new();
    for edge in edges {
        neighbors.entry(edge.from).or_default().push(edge.to);
        neighbors.entry(edge.to).or_default().push(edge.from);
    }
    let mut indices: HashMap<u64, usize> = columns.values().flat_map(|rows|
        rows.iter().enumerate().map(|(index, id)| (*id, index))).collect();
    // Original keys are strings. Use the reconstruction's persistent IDs as decimal strings.
    let keys: HashMap<u64, String> = indices.keys().map(|id| (*id, id.to_string())).collect();
    let order: Vec<usize> = columns.keys().copied().collect();
    // Ascending with earlier-column neighbors, descending with later neighbors, then ascending again.
    for forward in [true, false, true] {
        let mut sweep = order.clone();
        if !forward {
            sweep.reverse();
        }
        for column in sweep {
            let rows = columns.get_mut(&column).unwrap();
            if rows.len() < 2 {
                continue;
            }
            let mut scores = HashMap::new();
            for id in rows.iter() {
                let mut sum = 0.0;
                let mut count = 0;
                for neighbor in neighbors.get(id).into_iter().flatten() {
                    let Some(&neighbor_column) = depth.get(neighbor) else { continue };
                    if neighbor_column == column || (neighbor_column < column) != forward {
                        continue;
                    }
                    sum += indices[neighbor] as f64;
                    count += 1;
                }
                let score = if count == 0 { indices[id] as f64 } else { sum / count as f64 };
                scores.insert(*id, score);
            }
            rows.sort_by(|a, b| scores[a].total_cmp(&scores[b]).then_with(|| keys[a].cmp(&keys[b])));
            if let Some(index) = rows.iter().position(|id| *id == entry) {
                // 0x1ed8e40..0x1ed8eb4 removes the entry and inserts it at index zero.
                rows[..=index].rotate_right(1);
            }
            indices.extend(rows.iter().enumerate().map(|(index, id)| (*id, index)));
        }
    }
}

/// Automatic layout uses recovered row sweeps and 160/120 spacing. Column assignment
/// follows the reconstruction's breadth-first traversal; component placement is local.
pub fn auto_layout(p: &Project, card: Vec2) -> BTreeMap<u64, [f32; 2]> {
    let es = edges(p, true, false);
    let mut depth: HashMap<u64, usize> = HashMap::new();
    let entry = if p.page(p.initial_page).is_some() { p.initial_page } else { p.pages.first().map(|x| x.id).unwrap_or(0) };
    let mut queue = std::collections::VecDeque::new();
    depth.insert(entry, 0);
    queue.push_back(entry);
    // nav bar pages sit in the first column, next to the entry page
    for e in es.iter().filter(|e| e.kind == EdgeKind::NavBar) {
        if !depth.contains_key(&e.to) {
            depth.insert(e.to, 0);
            queue.push_back(e.to);
        }
    }
    while let Some(id) = queue.pop_front() {
        let d = depth[&id];
        for e in es.iter().filter(|e| e.from == id) {
            if !depth.contains_key(&e.to) {
                depth.insert(e.to, d + 1);
                queue.push_back(e.to);
            }
        }
    }
    let last = depth.values().copied().max().unwrap_or(0) + 1;
    let mut columns: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
    for page in &p.pages {
        let column = *depth.entry(page.id).or_insert(last);
        columns.entry(column).or_default().push(page.id);
    }
    reduce_crossings(&mut columns, &depth, &es, entry);
    let mut pos = BTreeMap::new();
    let step = vec2(card.x + GAP_X, card.y + HEADER + GAP_Y);
    for (column, rows) in &columns {
        // Original 0x1ed7b4c starts at -120 before summing height+120,
        // then 0x1ed7c4c..50 starts the column at -total_height / 2.
        let total_height = rows.len() as f32 * step.y - GAP_Y;
        for (row, id) in rows.iter().enumerate() {
            pos.insert(*id, [*column as f32 * step.x, row as f32 * step.y - total_height / 2.0]);
        }
    }
    let max_row = columns.values().map(Vec::len).max().unwrap_or(1) as f32;
    for (i, c) in p.components.iter().filter(|c| p.storyboard_components.contains(&c.id)).enumerate() {
        pos.insert(c.id, [i as f32 * step.x, max_row * step.y]);
    }
    pos
}

fn card_size(app: &FlowApp) -> (Vec2, crate::screen::Device) {
    let dev = app.current_device();
    let k = CARD_W / 402.0;
    (vec2(dev.w * k, dev.h * k), dev)
}

/// Card positions: saved ones (FFStoryboard.Position) and, for cards never moved, the automatic layout.
fn positions(app: &FlowApp, card: Vec2) -> BTreeMap<u64, [f32; 2]> {
    let auto = auto_layout(&app.project, card);
    let mut out = BTreeMap::new();
    for (id, p) in auto {
        let saved = app.project.storyboard.get(&id).copied()
            .filter(|saved| saved.iter().all(|value| value.is_finite()));
        out.insert(id, saved.unwrap_or(p));
    }
    out
}

/// Orthogonal routes with rounded corners, as seen in capture 200_storyboard.
/// Lane spacing remains a renderer choice; rounding follows the original painter below.
fn route(a: Pos2, b: Pos2, z: f32) -> Vec<Pos2> {
    let lane = 60.0 * z;
    if b.x >= a.x {
        let middle = (a.x + b.x) * 0.5;
        vec![a, pos2(middle, a.y), pos2(middle, b.y), b]
    } else {
        let bottom = a.y.max(b.y) + 120.0 * z;
        vec![a, a + vec2(lane, 0.0), pos2(a.x + lane, bottom),
            pos2(b.x - lane, bottom), b - vec2(lane, 0.0), b]
    }
}

/// Original _orthogonalPath works on transformed view coordinates, not world units.
fn polyline(waypoints: &[Pos2]) -> Vec<Pos2> {
    let Some(&first) = waypoints.first() else { return vec![]; };
    let mut points = vec![first];
    for corner in waypoints.windows(3) {
        let incoming = corner[1] - corner[0];
        let outgoing = corner[2] - corner[1];
        let rounding = EDGE_CORNER_RADIUS.min(incoming.length().min(outgoing.length()) * 0.5);
        if rounding < EDGE_MIN_CORNER_RADIUS {
            points.push(corner[1]);
            continue;
        }
        let start = corner[1] - incoming.normalized() * rounding;
        let end = corner[1] + outgoing.normalized() * rounding;
        points.push(start);
        for sample in 1..=8 {
            let t = sample as f32 / 8.0;
            let u = 1.0 - t;
            points.push(start * (u * u) + corner[1].to_vec2() * (2.0 * u * t) + end.to_vec2() * (t * t));
        }
    }
    points.push(*waypoints.last().unwrap());
    points
}

fn arrow_head(waypoints: &[Pos2], zoom: f32) -> Option<[Pos2; 3]> {
    let (end, previous) = (*waypoints.last()?, *waypoints.get(waypoints.len().checked_sub(2)?)?);
    // Original 0x1115278..0x11152b4 normalizes the final segment and uses (1,0) for zero length.
    let delta = end - previous;
    let direction = if delta.length_sq() == 0.0 { Vec2::X } else { delta.normalized() };
    let normal = vec2(-direction.y, direction.x);
    // Longitudinal placement remains the local adapter: original boxed PP0x11cd90 is unresolved.
    let length = (10.0 * zoom.sqrt()).clamp(5.0, 12.0);
    let base = end - direction * length;
    Some([end, base + normal * EDGE_ARROW_HALF_WIDTH, base - normal * EDGE_ARROW_HALF_WIDTH])
}

fn dist_to(points: &[Pos2], q: Pos2) -> f32 {
    points.windows(2).map(|w| {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let t = ((q - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
        (a + ab * t - q).length()
    }).fold(f32::MAX, f32::min)
}

fn name_of(p: &Project, id: u64) -> String {
    if id == NAV_HUB {
        return "Navigation Bar".into();
    }
    p.page(id).map(|x| x.name.clone()).or_else(|| p.components.iter().find(|c| c.id == id).map(|c| c.name.clone())).unwrap_or_default()
}

fn zoom_at(story: &mut StoryUi, zoom: f32, anchor: Pos2) {
    let world = (anchor.to_vec2() - story.pan) / story.zoom;
    story.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    story.pan = anchor.to_vec2() - world * story.zoom;
}

/// InfiniteCanvasController::_fitPose (0x1edb8d4). Padding is removed from
/// the viewport before computing the scale; it does not expand world bounds.
fn fit_pose(bounds: Rect, viewport: Rect, padding: f32) -> Option<(f32, Vec2)> {
    let available = viewport.size() - Vec2::splat(2.0 * padding);
    if !bounds.is_finite() || !viewport.is_finite() || !bounds.is_positive()
        || available.x <= 0.0 || available.y <= 0.0 {
        return None;
    }
    let zoom = (available.x / bounds.width()).min(available.y / bounds.height())
        .clamp(ZOOM_MIN, ZOOM_MAX);
    Some((zoom, viewport.center().to_vec2() - bounds.center().to_vec2() * zoom))
}

fn toolbar_icon(ui: &mut Ui, glyph: char, label: &str, enabled: bool) -> egui::Response {
    let text = egui::RichText::new(glyph.to_string())
        .family(egui::FontFamily::Name("material".into()))
        .size(17.0);
    let response = ui.add_enabled(enabled, egui::Button::new(text).frame(false));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    response.on_hover_text(label)
}

/// The board, drawn where the canvas usually is.
pub fn board(app: &mut FlowApp, ui: &mut Ui) {
    ui.style_mut().override_font_id = Some(FontId::new(13.0, egui::FontFamily::Name("storyboard".into())));
    let full = ui.available_rect_before_wrap();
    let (card, dev) = card_size(app);
    let painter = ui.painter_at(full);
    painter.rect_filled(full, CornerRadius::ZERO, BG);

    // toolbar
    let bar = Rect::from_min_size(full.min + vec2(20.0, 6.0), vec2(full.width() - 36.0, 38.0));
    let mut fit_now = false;
    let mut rearrange = false;
    let mut requested_zoom = None;
    ui.scope_builder(egui::UiBuilder::new().max_rect(bar), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.allocate_ui_with_layout(vec2(bar.width(), 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new("Storyboard").family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
            if app.story.show_legend && !app.story.search_open && app.story.search.is_empty() && full.width() >= 1000.0 {
                ui.add_space(16.0);
                for (label, dashed) in [("Navigate", false), ("Bottom Sheet / Custom Dialog", true)] {
                    if dashed { ui.add_space(8.0); }
                    let (line, _) = ui.allocate_exact_size(vec2(25.0, 20.0), Sense::hover());
                    let y = line.center().y;
                    if dashed {
                        ui.painter().extend(Shape::dashed_line(
                            &[pos2(line.left(), y), pos2(line.right(), y)],
                            Stroke::new(1.0, MUTED), EDGE_DASH_LENGTH, EDGE_DASH_LENGTH));
                    } else {
                        ui.painter().line_segment([pos2(line.left(), y), pos2(line.right(), y)], Stroke::new(1.0, MUTED));
                    }
                    ui.label(egui::RichText::new(label).color(MUTED).size(13.0));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let pill = || egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(18).inner_margin(egui::Margin::symmetric(11, 3));
                // panels/04-storyboard/hover-*: three pills, right to left.
                pill().show(ui, |ui| {
                    if toolbar_icon(ui, '\u{e514}', "Rebuild the storyboard from the current project", true).clicked() {
                        app.story.fitted = false;
                        fit_now = true;
                    }
                    if toolbar_icon(ui, '\u{e68c}', "Undo the last page move", app.project.can_undo()).clicked() {
                        app.do_undo();
                        app.story.fitted = false;
                    }
                    if ui.add(egui::Button::new("Auto-arrange").frame(false))
                        .on_hover_text("Discard the manual arrangement and lay every page out\nagain as a left-to-right flow").clicked() {
                        rearrange = true;
                    }
                    ui.label(egui::RichText::new("\u{e0bb}").family(egui::FontFamily::Name("material".into())).size(17.0));
                });
                pill().show(ui, |ui| {
                    if toolbar_icon(ui, '\u{e2cb}', "Zoom to fit all pages and components", true).clicked() {
                        fit_now = true;
                    }
                    ui.separator();
                    if ui.add(egui::Button::new("+").frame(false)).clicked() { requested_zoom = Some(app.story.zoom * ZOOM_IN); }
                    ui.add_sized([45.0, 24.0], egui::Label::new(
                        egui::RichText::new(format!("{:.0}%", app.story.zoom * 100.0)).size(13.0)));
                    if ui.add(egui::Button::new("−").frame(false)).clicked() { requested_zoom = Some(app.story.zoom * ZOOM_OUT); }
                });
                pill().show(ui, |ui| {
                    let r = ui.add(egui::Button::new("View").frame(false));
                    egui::Popup::menu(&r).show(|ui| {
                        // Components, Unused components (n), Unused pages (n), Descriptions (n) (panels/04-storyboard/01-view-menu).
                        let used: HashSet<u64> = app.project.pages.iter().flat_map(|p| { let mut v = vec![]; p.root.walk(&mut |n| if n.kind == Kind::ComponentRef { v.push(n.props.component()); }); v }).collect();
                        let unused_components = app.project.components.iter().filter(|c| !used.contains(&c.id)).count();
                        let linked = edges(&app.project, true, false);
                        let unused_pages = app.project.pages.iter().filter(|p| p.id != app.project.initial_page && !linked.iter().any(|e| e.from == p.id || e.to == p.id)).count();
                        let described = app.project.pages.iter().filter(|p| !p.description.trim().is_empty()).count();
                        ui.add_enabled_ui(!used.is_empty(), |ui| { fit_now |= ui.checkbox(&mut app.story.show_components, "Components").changed(); });
                        let unused: Vec<u64> = app.project.components.iter().filter(|c| !used.contains(&c.id)).map(|c| c.id).collect();
                        let mut unused_on = !unused.is_empty() && app.story.show_components && unused.iter().all(|id| app.project.storyboard_components.contains(id));
                        if ui.add_enabled(!unused.is_empty(), egui::Checkbox::new(&mut unused_on, format!("Unused components ({unused_components})"))).changed() {
                            if unused_on {
                                app.story.show_components = true;
                                for id in &unused { if !app.project.storyboard_components.contains(id) { app.project.scope().storyboard_components.push(*id); } }
                            } else {
                                app.project.scope().storyboard_components.retain(|id| !unused.contains(id));
                            }
                            fit_now = true;
                        }
                        if ui.checkbox(&mut app.story.show_unconnected, format!("Unused pages ({unused_pages})")).changed() { fit_now = true; }
                        let descriptions = egui::Id::new(DESCRIPTIONS);
                        let mut on = ui.ctx().data(|d| d.get_temp::<bool>(descriptions).unwrap_or(false));
                        if ui.checkbox(&mut on, format!("Descriptions ({described})")).changed() { ui.ctx().data_mut(|d| d.insert_temp(descriptions, on)); }
                    });
                    ui.label(egui::RichText::new("\u{f4a1}").family(egui::FontFamily::Name("material".into())).size(16.0));
                    let search = toolbar_icon(ui, crate::nav_icons::glyph("search"), "Search pages and components", true);
                    // "Search pages..." over the page list (panels/04-storyboard/03-search).
                    egui::Popup::menu(&search).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        ui.set_width(250.0);
                        let r = ui.add(egui::TextEdit::singleline(&mut app.story.search).hint_text("Search pages...").desired_width(f32::INFINITY));
                        if r.changed() { fit_now = true; app.story.edge = None; }
                        let query = app.story.search.to_lowercase();
                        let mut names: Vec<(u64, String)> = app.project.pages.iter().filter(|p| p.name.to_lowercase().contains(&query)).map(|p| (p.id, p.name.clone())).collect();
                        names.sort_by_key(|(_, n)| n.to_lowercase());
                        for (id, name) in names {
                            if ui.add(egui::Button::new(crate::widget_icons::PAGE.text(&name, 13.0, TEXT)).frame(false)).clicked() {
                                app.story.selected = [id].into_iter().collect();
                                app.story.fitted = false;
                                ui.close();
                            }
                        }
                    });
                });
            });
        });
    });
    if rearrange {
        app.project.scope().storyboard.clear();
        fit_now = true;
    }
    let area = Rect::from_min_max(pos2(full.left(), bar.bottom() + 6.0), full.max);
    let painter = painter.with_clip_rect(area);
    fit_now |= app.story.viewport_size != area.size();
    app.story.viewport_size = area.size();
    let pos = positions(app, card);

    if app.project.pages.is_empty() {
        painter.text(area.center(), Align2::CENTER_CENTER, "No pages yet", FontId::proportional(18.0), MUTED);
        return;
    }
    // what is shown
    let mut cards: Vec<(u64, bool)> = app.project.pages.iter().map(|p| (p.id, false)).collect();
    if app.story.show_components {
        cards.extend(app.project.components.iter().filter(|c| app.project.storyboard_components.contains(&c.id)).map(|c| (c.id, true)));
    }
    let all_edges = edges(&app.project, true, app.story.show_components);
    let entry = app.project.page(app.project.initial_page).or(app.project.pages.first()).map(|page| page.id);
    let logged_in = app.project.settings.get("app.logged_in_page").and_then(|id| id.parse::<u64>().ok())
        .filter(|_| app.project.settings.get("auth.enabled").is_some_and(|value| value == "true"));
    let total_cards = cards.len();
    if !app.story.show_unconnected {
        cards.retain(|(id, _)| Some(*id) == entry || Some(*id) == logged_in
            || all_edges.iter().any(|edge| edge.from == *id || edge.to == *id)
            || (!app.story.search.is_empty() && name_of(&app.project, *id).to_lowercase().contains(&app.story.search.to_lowercase())));
    }
    let hidden_count = total_cards - cards.len();
    let visible: HashSet<u64> = cards.iter().map(|(id, _)| *id).collect();
    app.story.selected.retain(|id| visible.contains(id));
    let focus = app.story.focus_neighborhood(&all_edges);
    let es: Vec<Edge> = all_edges.into_iter().filter(|edge| app.story.shows_edge(edge, &focus)
        && (edge.from == NAV_HUB || visible.contains(&edge.from)) && visible.contains(&edge.to)).collect();
    if app.story.edge.as_ref().is_some_and(|edge| !es.contains(edge)) {
        app.story.edge = None;
    }
    let world_rect = |id: u64| -> Rect {
        let p = pos.get(&id).copied().unwrap_or([0.0, 0.0]);
        Rect::from_min_size(pos2(p[0], p[1]), vec2(card.x, card.y + HEADER))
    };
    let mut bounds = cards.iter().map(|(id, _)| world_rect(*id)).fold(Rect::NOTHING, |a, b| a.union(b));
    if es.iter().any(|edge| edge.from == NAV_HUB) {
        bounds.min.x -= 260.0;
    }
    let query = app.story.search.to_lowercase();
    let matches = cards.iter().filter(|(id, _)| !query.is_empty() && name_of(&app.project, *id).to_lowercase().contains(&query))
        .map(|(id, _)| world_rect(*id)).fold(Rect::NOTHING, |a, b| a.union(b));
    let fit_bounds = if matches.is_positive() { matches } else { bounds };

    // fit on first show and on request
    if !app.story.fitted || fit_now {
        if let Some((zoom, pan)) = fit_pose(fit_bounds, area, FIT_PADDING) {
            app.story.zoom = zoom;
            app.story.pan = pan;
            app.story.fitted = true;
        }
    }
    if let Some(zoom) = requested_zoom {
        zoom_at(&mut app.story, zoom, area.center());
    }

    // pan and zoom
    let resp = ui.interact(area, ui.id().with("story_board"), Sense::click_and_drag());
    let (scroll, zoom_d, hover, shift) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos(), i.modifiers.shift));
    if hover.map(|h| area.contains(h)).unwrap_or(false) {
        if zoom_d != 1.0 {
            let h = hover.unwrap_or(area.center());
            let zoom = app.story.zoom * zoom_d;
            zoom_at(&mut app.story, zoom, h);
        } else if scroll != Vec2::ZERO {
            app.story.pan += scroll;
        }
    }
    let z = app.story.zoom;
    let pan = app.story.pan;
    let to_screen = |p: Pos2| pos2(p.x * z + pan.x, p.y * z + pan.y);
    let to_world = |p: Pos2| pos2((p.x - pan.x) / z, (p.y - pan.y) / z);
    let screen_rect = |id: u64| -> Rect {
        let w = world_rect(id);
        Rect::from_min_max(to_screen(w.min), to_screen(w.max))
    };

    // dot grid
    // The reference keeps a sparse grid at overview zoom instead of dropping it.
    let step = (40.0 * z).max(28.0);
    {
        let ox = pan.x.rem_euclid(step);
        let oy = pan.y.rem_euclid(step);
        let mut x = area.left() + ox;
        while x < area.right() {
            let mut y = area.top() + oy;
            while y < area.bottom() {
                painter.circle_filled(pos2(x, y), 1.0, Color32::from_rgb(0x29, 0x2C, 0x30));
                y += step;
            }
            x += step;
        }
    }

    let q = app.story.search.to_lowercase();
    let dimmed = |id: u64| (!focus.is_empty() && !focus.contains(&id)) || (!q.is_empty() && !name_of(&app.project, id).to_lowercase().contains(&q));

    // cards
    let rt = crate::canvas::editor_runtime(&app.project);
    let mut anchors: HashMap<(u64, u64), Rect> = HashMap::new();
    let mut card_hits: Vec<(u64, Rect, Rect)> = vec![];
    for (id, is_comp) in &cards {
        let r = screen_rect(*id);
        if !r.intersects(area) {
            card_hits.push((*id, r, Rect::NOTHING));
            continue;
        }
        let head = Rect::from_min_size(r.min, vec2(r.width(), HEADER * z));
        let body = Rect::from_min_max(pos2(r.left(), head.bottom()), r.max);
        let sel = app.story.selected.contains(id);
        let fade = dimmed(*id);
        let entry = !is_comp && *id == app.project.initial_page;
        let title = name_of(&app.project, *id);
        let fs = (13.0 * z).clamp(7.0, 18.0);
        // View › Descriptions: each page's description under its card.
        if !is_comp && painter.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(DESCRIPTIONS)).unwrap_or(false)) {
            if let Some(page) = app.project.page(*id).filter(|p| !p.description.trim().is_empty()) {
                let galley = painter.layout(page.description.clone(), FontId::proportional((11.0 * z).clamp(6.0, 14.0)), MUTED, r.width());
                painter.galley(pos2(r.left(), r.bottom() + 6.0 * z), galley, MUTED);
            }
        }
        let tcol = if fade { Color32::from_gray(90) } else { TEXT };
        let mut tx = head.left() + 4.0;
        if entry {
            let badge = painter.text(pos2(tx, head.center().y), Align2::LEFT_CENTER, "Entry page", FontId::proportional((fs * 0.8).max(6.0)), Color32::from_rgb(0x10, 0x30, 0x20));
            painter.rect_filled(badge.expand2(vec2(4.0, 2.0)), CornerRadius::same(4), GREEN);
            painter.text(pos2(tx, head.center().y), Align2::LEFT_CENTER, "Entry page", FontId::proportional((fs * 0.8).max(6.0)), Color32::from_rgb(0x10, 0x30, 0x20));
            tx = badge.right() + 10.0;
        }
        if *is_comp {
            let badge = painter.text(pos2(tx, head.center().y), Align2::LEFT_CENTER, "Component", FontId::proportional((fs * 0.8).max(6.0)), Color32::WHITE);
            painter.rect_filled(badge.expand2(vec2(4.0, 2.0)), CornerRadius::same(4), Color32::from_rgb(0x8A, 0x4F, 0xD8));
            painter.text(pos2(tx, head.center().y), Align2::LEFT_CENTER, "Component", FontId::proportional((fs * 0.8).max(6.0)), Color32::WHITE);
            tx = badge.right() + 10.0;
        }
        painter.text(pos2(tx, head.center().y), Align2::LEFT_CENTER, &title, FontId::new(fs, crate::render::bold_family()), tcol);
        // Render the actual page at every zoom. The original uses snapshots for
        // distant cards; the shared screen renderer provides their content here.
        let rad = (14.0 * z).min(40.0) as u8;
        let page = app.project.page(*id);
        let root = page.map(|page| &page.root).or_else(|| app.project.component(*id).map(|component| &component.root));
        if let Some(root) = root {
            let args = crate::screen::ScreenArgs {
                chrome: None,
                project: &app.project,
                root,
                page,
                rt: &rt,
                dark: app.canvas_dark,
                preview: false,
                viewport: vec2(dev.w, dev.h),
                time: app.time,
                anim_t0: 0.0,
                s: body.width() / dev.w,
                scroll: 0.0,
                can_go_back: false,
                device: &dev,
            };
            let out = crate::screen::draw_screen(&painter, body, &args);
            for pl in &out.placed {
                anchors.insert((*id, pl.id), pl.rect);
            }
        }
        if fade {
            painter.rect_filled(body, CornerRadius::same(rad), Color32::from_black_alpha(150));
        }
        let border = if sel { ACCENT_HI } else { Color32::from_gray(60) };
        painter.rect_stroke(body, CornerRadius::same(rad), Stroke::new(if sel { 2.5 } else { 1.0 }, border), StrokeKind::Outside);
        card_hits.push((*id, r, head));
    }

    // nav bar hub chip, left of the entry page
    let hub_rect = if es.iter().any(|e| e.from == NAV_HUB) {
        // centred on the pages it leads to, left of them
        let targets: Vec<Rect> = es.iter().filter(|e| e.from == NAV_HUB).map(|e| screen_rect(e.to)).collect();
        let left = targets.iter().map(|r| r.left()).fold(f32::MAX, f32::min);
        let mid = targets.iter().map(|r| r.top() + HEADER * z * 0.5).sum::<f32>() / targets.len().max(1) as f32;
        let c = pos2(left - 120.0 * z - 50.0, mid);
        let galley = painter.layout_no_wrap("Navigation Bar".into(), FontId::proportional((12.0 * z).clamp(8.0, 14.0)), TEXT);
        let r = Rect::from_center_size(c, galley.size() + vec2(16.0, 10.0));
        painter.rect_filled(r, CornerRadius::same(12), EdgeKind::NavBar.color());
        painter.galley(r.center() - galley.size() / 2.0, galley, TEXT);
        Some(r)
    } else {
        None
    };

    // arrows
    let mut hit_edge: Option<(usize, f32)> = None;
    let pointer = hover;
    for (k, e) in es.iter().enumerate() {
        let from_r = if e.from == NAV_HUB { hub_rect.unwrap_or(Rect::NOTHING) } else { screen_rect(e.from) };
        let to_r = screen_rect(e.to);
        if from_r == Rect::NOTHING {
            continue;
        }
        let start = match e.anchor.and_then(|a| anchors.get(&(e.from, a))) {
            Some(a) => pos2(a.right(), a.center().y),
            None => pos2(from_r.right(), from_r.top() + HEADER * z * 0.5),
        };
        let end = pos2(to_r.left(), to_r.top() + HEADER * z * 0.5);
        let r = route(start, end, z);
        let pts = polyline(&r);
        let tier = app.story.edge_tier(e);
        if edge_hidden_at_overview(tier, z, &pts) { continue; }
        let on = app.story.edge.as_ref() == Some(e);
        let fade = tier == EdgeTier::Faded;
        let col = tier.color(e.kind.color());
        let w = tier.width();
        if matches!(e.kind, EdgeKind::NavBar | EdgeKind::Dialog | EdgeKind::BottomSheet) {
            painter.extend(Shape::dashed_line(&pts, Stroke::new(w, col), EDGE_DASH_LENGTH, EDGE_DASH_LENGTH));
        } else {
            painter.add(Shape::line(pts.clone(), Stroke::new(w, col)));
        }
        painter.circle_filled(start, (3.0 * z.sqrt()).max(2.0), col);
        if let Some(head) = arrow_head(&r, z) {
            painter.add(Shape::convex_polygon(head.to_vec(), col, Stroke::NONE));
        }
        if let Some(pp) = pointer {
            if area.contains(pp) && !card_hits.iter().any(|(_, rect, _)| rect.contains(pp)) {
                let d = dist_to(&pts, pp);
                if d < 7.0 && hit_edge.map(|h| d < h.1).unwrap_or(true) {
                    hit_edge = Some((k, d));
                }
            }
        }
        if (on || z >= 0.55) && !fade && e.from != NAV_HUB {
            let mid = pts[pts.len() / 2];
            let g = painter.layout_no_wrap(e.anchor_name.clone(), FontId::proportional(11.0), TEXT);
            let lr = Rect::from_center_size(mid, g.size() + vec2(10.0, 6.0));
            painter.rect(lr, CornerRadius::same(6), PANEL2, Stroke::new(1.0, col), StrokeKind::Inside);
            painter.galley(lr.center() - g.size() / 2.0, g, TEXT);
        }
    }

    // pointer: cards, arrows, marquee, panning
    let ctrl = ui.input(|i| i.modifiers.command);
    if resp.drag_started() {
        let p = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
        let on_card = card_hits.iter().rev().find(|(_, r, _)| r.contains(p)).map(|c| c.0);
        if shift && on_card.is_none() {
            app.story.marquee = Some((p, p));
        } else if let Some(id) = on_card {
            app.story.drag = Some(id);
            if !app.story.selected.contains(&id) {
                if !ctrl {
                    app.story.selected.clear();
                }
                app.story.selected.insert(id);
            }
        } else {
            app.story.drag = None;
        }
    }
    if resp.dragged() {
        let d = resp.drag_delta();
        if let Some((a, _)) = app.story.marquee {
            app.story.marquee = Some((a, resp.interact_pointer_pos().unwrap_or(a)));
        } else if app.story.drag.is_some() {
            // move every selected card (the original's marquee selection moves together)
            for id in app.story.selected.clone() {
                let cur = pos.get(&id).copied().unwrap_or([0.0, 0.0]);
                app.project.scope().storyboard.insert(id, [cur[0] + d.x / z, cur[1] + d.y / z]);
            }
        } else {
            app.story.pan += d;
        }
    }
    if let Some((a, b)) = app.story.marquee {
        let m = Rect::from_two_pos(a, b);
        painter.rect(m, CornerRadius::same(2), ACCENT.gamma_multiply(0.15), Stroke::new(1.0, ACCENT_HI), StrokeKind::Inside);
        if resp.drag_stopped() {
            app.story.selected = card_hits.iter().filter(|(_, r, _)| m.intersects(*r)).map(|c| c.0).collect();
            app.story.marquee = None;
        }
    }
    if resp.drag_stopped() {
        app.story.drag = None;
    }
    if resp.clicked() {
        let p = resp.interact_pointer_pos().unwrap_or_default();
        if let Some((k, _)) = hit_edge {
            app.story.edge = Some(es[k].clone());
        } else if let Some((id, _, _)) = card_hits.iter().rev().find(|(_, r, _)| r.contains(p)) {
            app.story.edge = None;
            if ctrl {
                if !app.story.selected.remove(id) {
                    app.story.selected.insert(*id);
                }
            } else {
                app.story.selected = [*id].into_iter().collect();
            }
        } else {
            app.story.selected.clear();
            app.story.edge = None;
        }
    }
    if resp.double_clicked() {
        let p = resp.interact_pointer_pos().unwrap_or_default();
        if let Some((id, _, _)) = card_hits.iter().rev().find(|(_, r, _)| r.contains(p)) {
            open_card(app, *id, None);
            return;
        }
    }
    if resp.secondary_clicked() {
        let p = resp.interact_pointer_pos().unwrap_or_default();
        app.story.menu_card = card_hits.iter().rev().find(|(_, r, _)| r.contains(p)).map(|c| c.0);
    }
    let mut menu_action: Option<(&str, u64)> = None;
    if let Some(id) = app.story.menu_card {
        let is_page = app.project.page(id).is_some();
        let entry = id == app.project.initial_page;
        // "Open in UI Builder" and "Focus flow" (panels/04-storyboard/02-rclick-page).
        let _ = (is_page, entry);
        resp.context_menu(|ui| {
            if ui.button("✎  Open in UI Builder").clicked() {
                menu_action = Some(("open", id));
                ui.close();
            }
            if ui.button("⛶  Focus flow").clicked() {
                app.story.focus_flow = true;
                app.story.selected = [id].into_iter().collect();
                ui.close();
            }
        });
    }
    match menu_action {
        Some(("open", id)) => {
            open_card(app, id, None);
            return;
        }
        Some(("entry", id)) => app.project.scope().initial_page = id,
        Some(("reset", id)) => {
            app.project.scope().storyboard.remove(&id);
        }
        Some(("remove", id)) => {
            app.project.scope().storyboard_components.retain(|c| *c != id);
            app.project.scope().storyboard.remove(&id);
            app.story.selected.remove(&id);
        }
        _ => {}
    }
    if hit_edge.is_some() || card_hits.iter().any(|(_, r, _)| hover.map(|h| r.contains(h)).unwrap_or(false)) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // selected arrow: where it comes from, and a jump to the widget (storyboard-edge-jump-to-widget)
    if let Some(e) = app.story.edge.clone() {
        let r = Rect::from_min_size(pos2(area.center().x - 200.0, area.top() + 8.0), vec2(400.0, 64.0));
        let mut jump = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
            egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, e.kind.color())).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width(380.0);
                ui.label(egui::RichText::new(format!("{}: {} → {}", e.kind.label(), name_of(&app.project, e.from), name_of(&app.project, e.to))).strong());
                ui.horizontal(|ui| {
                    if !e.anchor_name.is_empty() {
                        ui.label(egui::RichText::new(format!("from {}", e.anchor_name)).color(MUTED).size(12.0));
                    }
                    if let Some(trigger) = e.trigger {
                        ui.label(egui::RichText::new(trigger.label()).color(MUTED).size(12.0));
                    }
                    if e.action.is_some() && ui.button(if e.anchor.is_some() { "Jump to widget" } else { "Go to action" }).clicked() {
                        jump = true;
                    }
                    if ui.small_button("✕").clicked() {
                        app.story.edge = None;
                    }
                });
            });
        });
        if jump {
            open_action(app, &e);
            return;
        }
    }

    if hidden_count > 0 {
        let notice = Rect::from_min_size(area.min + vec2(12.0, 8.0), vec2(230.0, 36.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(notice), |ui| {
            egui::Frame::new().fill(PANEL).corner_radius(6).inner_margin(8).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("{hidden_count} hidden"));
                    if ui.button("Show all").clicked() {
                        app.story.show_unconnected = true;
                        app.story.fitted = false;
                    }
                });
            });
        });
    }

    // minimap (StoryboardMiniMap)
    if app.story.show_minimap {
        let mm = Rect::from_min_size(pos2(area.right() - MINIMAP_SIZE.x - 20.0, area.bottom() - MINIMAP_SIZE.y - 16.0), MINIMAP_SIZE);
        painter.rect(mm, CornerRadius::same(14), Color32::from_rgb(0x1A, 0x1B, 0x2D), Stroke::new(1.0, BORDER), StrokeKind::Inside);
        let map_painter = painter.with_clip_rect(mm.shrink(2.0));
        let inner = mm.shrink(8.0);
        let k = (inner.width() / bounds.width()).min(inner.height() / bounds.height());
        let off = inner.center() - bounds.center().to_vec2() * k;
        let map = |p: Pos2| pos2(p.x * k + off.x, p.y * k + off.y);
        for (id, _) in &cards {
            let w = world_rect(*id);
            let col = if app.story.selected.contains(id) { ACCENT_HI } else { Color32::from_rgb(0x27, 0x29, 0x3E) };
            map_painter.rect_filled(Rect::from_min_max(map(w.min), map(w.max)), CornerRadius::same(1), col);
        }
        let view = Rect::from_min_max(map(to_world(area.min)), map(to_world(area.max))).intersect(mm.shrink(3.0));
        map_painter.rect_stroke(view, CornerRadius::same(2), Stroke::new(1.0, ACCENT), StrokeKind::Inside);
        let mresp = ui.interact(mm, ui.id().with("story_minimap"), Sense::click_and_drag());
        if mresp.clicked() || mresp.dragged() {
            if let Some(p) = mresp.interact_pointer_pos() {
                let world = pos2((p.x - off.x) / k, (p.y - off.y) / k);
                app.story.pan = area.center().to_vec2() - world.to_vec2() * z;
            }
        }
    }
}

/// Open a page (or component) in the editor, optionally selecting a widget.
fn open_card(app: &mut FlowApp, id: u64, node: Option<u64>) {
    if app.project.page(id).is_some() {
        app.editing = Editing::Page(id);
    } else if app.project.components.iter().any(|c| c.id == id) {
        app.editing = Editing::Component(id);
    } else {
        return;
    }
    app.selected = node;
    app.left = LeftTab::Pages;
}

fn open_action(app: &mut FlowApp, edge: &Edge) {
    use crate::actions::{FlowEditor, FlowTarget};
    open_card(app, edge.from, edge.anchor);
    let target = edge.anchor.map(FlowTarget::Widget).unwrap_or(FlowTarget::PageLoad(edge.from));
    let mut editor = FlowEditor::new(target, edge.trigger.unwrap_or(Trigger::OnTap));
    editor.sel = edge.action.clone();
    app.flow_editor = Some(editor);
    app.right = RightTab::Actions;
}

/// Center the board on a card (storyboard-search-select).
pub fn focus_on(app: &mut FlowApp, id: u64, area_center: Pos2) {
    let (card, _) = card_size(app);
    let pos = positions(app, card);
    if let Some(p) = pos.get(&id) {
        let bounds = Rect::from_min_size(pos2(p[0], p[1]), vec2(card.x, card.y + HEADER));
        let viewport = Rect::from_center_size(area_center, app.story.viewport_size);
        if let Some((zoom, pan)) = fit_pose(bounds, viewport, FOCUS_PADDING) {
            app.story.zoom = zoom;
            app.story.pan = pan;
        }
        app.story.selected = [id].into_iter().collect();
    }
}

/// Left panel while the storyboard is open: pages to jump to, and what links where.
pub fn side_panel(app: &mut FlowApp, ui: &mut Ui) {
    ui.label(egui::RichText::new("Storyboard").strong().size(15.0).color(TEXT));
    ui.label(egui::RichText::new("Every page as a card. Arrows are the navigation: Navigate To actions, the navigation bar and, when shown, components opened as a dialog or bottom sheet.").color(MUTED).size(12.0));
    ui.add_space(6.0);
    crate::left::search_box(ui, &mut app.story.search, "Search pages…");
    ui.add_space(6.0);
    let all_edges = edges(&app.project, true, app.story.show_components);
    let focus = app.story.focus_neighborhood(&all_edges);
    let es: Vec<_> = all_edges.into_iter()
        .filter(|edge| app.story.shows_edge(edge, &focus)).collect();
    let q = app.story.search.to_lowercase();
    let pages: Vec<(u64, String)> = app.project.pages.iter().map(|p| (p.id, p.name.clone())).collect();
    let mut jump = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (id, name) in pages.iter().filter(|(_, n)| q.is_empty() || n.to_lowercase().contains(&q)) {
            let outs = es.iter().filter(|e| e.from == *id).count();
            let ins = es.iter().filter(|e| e.to == *id).count();
            let entry = *id == app.project.initial_page;
            let on = app.story.selected.contains(id);
            let label = format!("{}{}", if entry { "⌂ " } else { "" }, name);
            ui.horizontal(|ui| {
                if ui.selectable_label(on, egui::RichText::new(label).strong()).clicked() {
                    jump = Some(*id);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{ins} in · {outs} out")).color(MUTED).size(11.5));
                });
            });
            for e in es.iter().filter(|e| e.from == *id) {
                ui.label(egui::RichText::new(format!("    → {}  ({})", name_of(&app.project, e.to), if e.anchor_name.is_empty() { e.kind.label().to_string() } else { e.anchor_name.clone() })).color(e.kind.color()).size(12.0));
            }
        }
    });
    if let Some(id) = jump {
        let c = ui.ctx().content_rect().center();
        focus_on(app, id, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_routes_preserve_endpoints_and_finite_geometry() {
        for (start, end) in [(pos2(100.0, 100.0), pos2(500.0, 300.0)),
            (pos2(500.0, 300.0), pos2(100.0, 100.0)),
            (pos2(100.0, 100.0), pos2(500.0, 100.0)),
            (pos2(100.0, 100.0), pos2(100.0, 100.0))] {
            for zoom in [ZOOM_MIN, 1.0, ZOOM_MAX] {
                let waypoints = route(start, end, zoom);
                assert!(waypoints.windows(2).all(|segment|
                    segment[0].x == segment[1].x || segment[0].y == segment[1].y));
                let points = polyline(&waypoints);
                assert_eq!(points.first(), Some(&start));
                assert_eq!(points.last(), Some(&end));
                assert!(points.iter().all(|point| point.is_finite()));
            }
        }
    }

    #[test]
    fn original_view_space_rounding_preserves_short_corners_and_caps_large_ones() {
        assert!(polyline(&[]).is_empty());
        let short = [pos2(0.0, 0.0), pos2(1.99, 0.0), pos2(1.99, 20.0)];
        assert_eq!(polyline(&short), short, "Radius below one pixel must keep the corner as a straight vertex");
        let threshold = polyline(&[pos2(0.0, 0.0), pos2(2.0, 0.0), pos2(2.0, 20.0)]);
        assert_eq!(threshold[1], pos2(1.0, 0.0), "Radius exactly one pixel starts the quadratic bend");
        assert_eq!(threshold[9], pos2(2.0, 1.0));
        let large = polyline(&[pos2(0.0, 0.0), pos2(100.0, 0.0), pos2(100.0, 100.0)]);
        assert_eq!(large[1], pos2(88.0, 0.0));
        assert_eq!(large[9], pos2(100.0, 12.0));
        let duplicate = [pos2(0.0, 0.0), pos2(0.0, 0.0), pos2(100.0, 0.0)];
        assert_eq!(polyline(&duplicate), duplicate);
    }

    #[test]
    fn arrowheads_keep_view_space_width_and_handle_zero_length_final_segments() {
        for zoom in [ZOOM_MIN, 1.0, ZOOM_MAX] {
            for route in [[pos2(0.0, 0.0), pos2(100.0, 0.0)],
                [pos2(0.0, 0.0), pos2(0.0, 100.0)],
                [pos2(100.0, 100.0), pos2(100.0, 100.0)]] {
                let head = arrow_head(&route, zoom).unwrap();
                assert!(head.iter().all(|point| point.is_finite()));
                assert!(((head[1] - head[2]).length() - 10.8).abs() < 0.0001);
            }
        }
        let head = arrow_head(&[pos2(0.0, 0.0), pos2(0.0, 0.0)], 1.0).unwrap();
        assert_eq!(head[1], pos2(-10.0, 5.4));
        assert_eq!(head[2], pos2(-10.0, -5.4));
        assert!(arrow_head(&[], 1.0).is_none());
    }

    fn contains_text(output: &egui::FullOutput, text: &str) -> bool {
        fn visit(shape: &Shape, text: &str) -> bool {
            match shape {
                Shape::Text(shape) => shape.galley.job.text == text,
                Shape::Vec(shapes) => shapes.iter().any(|shape| visit(shape, text)),
                _ => false,
            }
        }
        output.shapes.iter().any(|shape| visit(&shape.shape, text))
    }

    fn navigation_paths(output: &egui::FullOutput) -> Vec<&egui::epaint::PathShape> {
        output.shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Path(path) if path.points.len() >= 2 && !path.closed => Some(path),
            _ => None,
        }).collect()
    }

    #[test]
    fn storyboard_navigation_view_controls_the_actual_arrows() {
        use crate::audit::ui_test::{click, frame};
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Connections");
            let destination = Page::new("Destination");
            project.pages[0].on_load = vec![Action::NavigateTo { page: destination.id }];
            project.pages.push(destination);
            app.open_project(project, None);
            app.left = LeftTab::Storyboard;
            app.story.show_legend = false;
            for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
            assert_eq!(navigation_paths(&frame(&ctx, &mut app, size, vec![])).len(), 1);
            app.story.edge = edges(&app.project, true, false).into_iter().next();
            // The original's View menu has no navigation switch; the state still hides the arrows.
            app.story.show_nav = false;
            frame(&ctx, &mut app, size, vec![]);
            if app.story.show_nav { app.story.edge = None; }
            let output = frame(&ctx, &mut app, size, vec![]);
            assert_eq!(navigation_paths(&output).len(), 0, "Hiding navigation must hide Navigate To arrows too");
            assert!(app.story.edge.is_none(), "A hidden arrow must lose its selection");
            assert!(contains_text(&output, "Destination"), "The navigation toggle must preserve the page cards");
            app.story.show_nav = true;
            assert_eq!(navigation_paths(&frame(&ctx, &mut app, size, vec![])).len(), 1);
        }
    }

    #[test]
    fn storyboard_page_selection_highlights_routes_and_focus_keeps_neighbor_routes() {
        use crate::audit::ui_test::{click, frame};
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Separate flows");
            project.pages.extend([Page::new("Destination"), Page::new("OtherSource"), Page::new("OtherDestination"), Page::new("Incoming"), Page::new("Next")]);
            let home = project.initial_page;
            project.pages[0].on_load = vec![Action::NavigateTo { page: project.pages[1].id }];
            project.pages[2].on_load = vec![Action::NavigateTo { page: project.pages[3].id }];
            project.pages[4].on_load = vec![Action::NavigateTo { page: home }];
            project.pages[1].on_load = vec![Action::NavigateTo { page: project.pages[5].id }];
            app.open_project(project, None);
            app.left = LeftTab::Storyboard;
            app.story.show_legend = false;
            for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
            let (card, _) = card_size(&app);
            let position = positions(&app, card)[&home];
            let center = pos2(position[0] + card.x / 2.0, position[1] + HEADER + card.y / 2.0)
                * app.story.zoom + app.story.pan;
            frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(center), egui::Event::PointerButton {
                pos: center, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
            }]);
            frame(&ctx, &mut app, size, vec![egui::Event::PointerButton {
                pos: center, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
            }]);
            assert_eq!(app.story.selected, HashSet::from([home]));
            let output = frame(&ctx, &mut app, size, vec![]);
            let paths = navigation_paths(&output);
            assert_eq!(paths.len(), 4);
            assert_eq!(paths[0].stroke.width, 3.0, "Page selection uses the original highlighted width");
            assert_eq!(paths[1].stroke.width, 2.5, "Faded paths preserve the original normal width");
            assert_ne!(paths[0].stroke.color, paths[1].stroke.color, "Selecting a page must distinguish its routes from unrelated connections");
            assert_eq!(paths[0].stroke.color, paths[3].stroke.color, "Incoming and outgoing routes must share the selection highlight");
            assert!(matches!(paths[1].stroke.color, egui::epaint::ColorMode::Solid(color) if color.a() == 64), "Unrelated routes use the recovered quarter alpha");
            app.story.edge = edges(&app.project, true, false).into_iter().next();
            let active_output = frame(&ctx, &mut app, size, vec![]);
            let active_paths = navigation_paths(&active_output);
            assert!(matches!(active_paths[3].stroke.color, egui::epaint::ColorMode::Solid(color) if color.a() == 64), "An active arrow overrides the incident page highlight");
            app.story.edge = None;
            // "Focus flow" now sits in a page's right-click menu (panels/04-storyboard/02-rclick-page).
            app.story.focus_flow = true;
            let output = frame(&ctx, &mut app, size, vec![]);
            assert_eq!(navigation_paths(&output).len(), 3, "Focus includes arrows touching an immediate neighbor, while hiding separate flows");
            app.story.selected.clear();
            assert_eq!(navigation_paths(&frame(&ctx, &mut app, size, vec![])).len(), 4, "An empty focus selection must keep all routes");
        }
    }

    #[test]
    fn overview_edges_use_recovered_strict_zoom_and_world_span_boundaries() {
        let points = |span: f32, zoom: f32| [pos2(0.0, 0.0), pos2(span * zoom, 0.0)];
        assert!(!edge_hidden_at_overview(EdgeTier::Normal, 0.25, &points(4000.0, 0.25)));
        assert!(!edge_hidden_at_overview(EdgeTier::Faded, 0.2, &points(3200.0, 0.2)));
        assert!(edge_hidden_at_overview(EdgeTier::Normal, 0.2, &points(3201.0, 0.2)));
        assert!(!edge_hidden_at_overview(EdgeTier::Highlighted, 0.2, &points(4000.0, 0.2)));
        assert!(edge_hidden_at_overview(EdgeTier::Faded, 0.1, &[pos2(5.0, -200.0), pos2(5.0, 200.0)]));
        assert!(!edge_hidden_at_overview(EdgeTier::Normal, 0.1, &[]));
    }

    #[test]
    fn storyboard_small_cards_render_the_actual_page_content() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Storyboard;
        let initial = app.project.initial_page;
        let page = app.project.setup().pages.iter_mut().find(|page| page.id != initial).unwrap();
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Real destination content".into();
        page.root.children = vec![text];
        let mut output = None;
        for _ in 0..4 { output = Some(crate::audit::ui_test::frame(&ctx, &mut app, [1100.0, 700.0], vec![])); }
        assert!(card_size(&app).0.x * app.story.zoom < 110.0);
        // The page's text is the canvas engine's (SkParagraph, painted as a texture).
        let _ = output;
        assert!(crate::layout::paint::painted_texts(&ctx).iter().any(|(t, _)| t == "Real destination content"), "Zoomed-out cards must show the project's actual screens");
    }

    #[test]
    fn storyboard_does_not_draw_disabled_or_mistyped_navigation() {
        let mut project = Project::blank("Navigation");
        let page = Page::new("Destination");
        let component = Component { id: new_id(), name: "Sheet".into(), root: Node::new(Kind::Column) };
        let mut disabled = crate::actions::new_call(crate::actions::def("navigate_to").unwrap());
        disabled.params.insert("page".into(), page.id.to_string());
        disabled.disabled = true;
        let mut wrong_page = disabled.clone();
        wrong_page.disabled = false;
        wrong_page.params.insert("page".into(), component.id.to_string());
        let mut wrong_component = crate::actions::new_call(crate::actions::def("bottom_sheet").unwrap());
        wrong_component.params.insert("component".into(), page.id.to_string());
        project.pages[0].on_load = vec![Action::Do(disabled), Action::Do(wrong_page), Action::Do(wrong_component)];
        project.pages.push(page);
        project.storyboard_components.push(component.id);
        project.components.push(component);
        assert!(edges(&project, false, true).is_empty(), "Only executable navigation to a valid target belongs on the board");
    }

    #[test]
    fn storyboard_arrow_opens_the_actual_action_flow() {
        use crate::audit::ui_test::{click, frame};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Storyboard;
        let edge = edges(&app.project, false, false).into_iter().find(|edge| edge.anchor.is_some()).unwrap();
        let widget = edge.anchor.unwrap();
        app.story.edge = Some(edge.clone());
        for _ in 0..4 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
        click(&ctx, &mut app, [1600.0, 1000.0], "Jump to widget");
        assert_eq!(app.selected, Some(widget));
        assert_eq!(app.editing, Editing::Page(edge.from));
        assert!(app.flow_editor.is_some(), "The arrow must open its action flow");
        assert_eq!(app.flow_editor.as_ref().unwrap().target, crate::actions::FlowTarget::Widget(widget));
    }

    #[test]
    fn storyboard_preserves_distinct_triggers_and_nested_action_paths() {
        let mut project = Project::blank("Flows");
        let destination = Page::new("Destination");
        let navigate = Action::NavigateTo { page: destination.id };
        let mut button = Node::new(Kind::Button);
        button.flows = vec![
            ActionFlow { trigger: Trigger::OnTap, actions: vec![navigate.clone()] },
            ActionFlow { trigger: Trigger::OnLongPress, actions: vec![Action::Conditional {
                condition: Condition::default(),
                then: vec![Action::Wait { millis: 1 }, navigate.clone()],
                else_ifs: vec![],
                otherwise: vec![navigate.clone()],
            }] },
        ];
        let widget = button.id;
        project.pages[0].root.children = vec![button];
        project.pages[0].on_load = vec![navigate];
        project.pages.push(destination);
        let arrows = edges(&project, false, false);
        assert_eq!(arrows.len(), 4, "Each real action retains its own trigger and branch");
        let expected = crate::actions::Sel { path: vec![(0, 0)], idx: 1 };
        let edge = arrows.iter().find(|edge| edge.trigger == Some(Trigger::OnLongPress) && edge.action.as_ref() == Some(&expected)).unwrap();
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(project, None);
        app.left = LeftTab::Storyboard;
        app.story.edge = Some(edge.clone());
        crate::audit::ui_test::click(&ctx, &mut app, [1600.0, 1000.0], "Jump to widget");
        let editor = app.flow_editor.as_ref().unwrap();
        assert_eq!(editor.target, crate::actions::FlowTarget::Widget(widget));
        assert_eq!(editor.trigger, Trigger::OnLongPress);
        assert_eq!(editor.sel, Some(expected));

        app.flow_editor = None;
        app.left = LeftTab::Storyboard;
        app.story.edge = arrows.iter().find(|edge| edge.anchor.is_none()).cloned();
        crate::audit::ui_test::click(&ctx, &mut app, [1600.0, 1000.0], "Go to action");
        let editor = app.flow_editor.as_ref().unwrap();
        assert_eq!(editor.target, crate::actions::FlowTarget::PageLoad(app.project.initial_page));
        assert_eq!(editor.sel, Some(crate::actions::Sel { path: vec![], idx: 0 }));
    }

    #[test]
    fn storyboard_keeps_authentication_roots_and_clears_removed_arrows() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Authentication");
        let logged_in = Page::new("SignedInPage");
        project.settings.insert("auth.enabled".into(), "true".into());
        project.settings.insert("app.logged_in_page".into(), logged_in.id.to_string());
        project.pages.push(logged_in);
        project.pages.push(Page::new("UnconnectedPage"));
        app.open_project(project, None);
        app.left = LeftTab::Storyboard;
        let size = [1600.0, 1000.0];
        let mut output = None;
        for _ in 0..4 { output = Some(crate::audit::ui_test::frame(&ctx, &mut app, size, vec![])); }
        let output = output.unwrap();
        assert!(contains_text(&output, "HomePage"));
        assert!(contains_text(&output, "SignedInPage"));
        assert!(!contains_text(&output, "UnconnectedPage"));
        let logged_in_id = app.project.pages[1].id;
        app.project.setup().pages[0].on_load.push(Action::NavigateTo { page: logged_in_id });
        app.story.edge = edges(&app.project, false, false).into_iter().next();
        app.project.setup().pages[0].on_load.clear();
        crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        assert!(app.story.edge.is_none());
    }

    #[test]
    fn recovered_camera_fit_reserves_viewport_pixels_and_respects_limits() {
        // A 400x200 scene in an 896x596 viewport leaves 800x500 after padding:
        // width limits zoom to 2, regardless of the world's origin.
        let viewport = Rect::from_min_size(pos2(56.0, 106.0), vec2(896.0, 596.0));
        let bounds = Rect::from_min_size(pos2(100.0, -200.0), vec2(400.0, 200.0));
        let (zoom, pan) = fit_pose(bounds, viewport, FIT_PADDING).unwrap();
        assert_eq!(zoom, 2.0);
        assert_eq!(bounds.min * zoom + pan, pos2(104.0, 204.0));
        assert_eq!(bounds.max * zoom + pan, pos2(904.0, 604.0));

        let large = Rect::from_min_size(Pos2::ZERO, vec2(32000.0, 10000.0));
        assert_eq!(fit_pose(large, viewport, FIT_PADDING).unwrap().0, 0.05);
        let small = Rect::from_min_size(Pos2::ZERO, vec2(10.0, 10.0));
        assert_eq!(fit_pose(small, viewport, FIT_PADDING).unwrap().0, 2.0);
        assert!(fit_pose(Rect::NOTHING, viewport, FIT_PADDING).is_none());
        assert!(fit_pose(bounds, Rect::from_min_size(Pos2::ZERO, vec2(96.0, 500.0)), FIT_PADDING).is_none());
        assert!(fit_pose(bounds, Rect::ZERO, FIT_PADDING).is_none());
    }

    #[test]
    fn page_focus_fits_the_card_with_original_96_pixel_padding() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.story.viewport_size = vec2(1000.0, 800.0);
        app.story.zoom = 0.05;
        let center = pos2(556.0, 506.0);
        let id = app.project.initial_page;
        let (card, _) = card_size(&app);
        focus_on(&mut app, id, center);
        let p = positions(&app, card)[&id];
        let top_left = pos2(p[0], p[1]) * app.story.zoom + app.story.pan;
        let bottom_right = pos2(p[0] + card.x, p[1] + card.y + HEADER) * app.story.zoom + app.story.pan;
        let visible = Rect::from_min_max(top_left, bottom_right);
        assert!((visible.center() - center).length() < 0.01);
        assert!((visible.height() - 608.0).abs() < 0.01);
        assert!((visible.top() - 202.0).abs() < 0.01);
        assert_eq!(app.story.selected, [id].into_iter().collect());
    }

    #[test]
    fn storyboard_drag_zoom_search_and_fit_use_real_controls() {
        use crate::audit::ui_test::{click, frame};
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            app.left = LeftTab::Storyboard;
            for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
            let (card, _) = card_size(&app);
            let id = app.project.initial_page;
            let original = positions(&app, card)[&id];
            let start = pos2(original[0] + card.x * 0.5, original[1] + card.y * 0.5) * app.story.zoom + app.story.pan;
            let delta = vec2(36.0, 24.0);
            frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), egui::Event::PointerButton {
                pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
            }]);
            frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start + delta)]);
            frame(&ctx, &mut app, size, vec![egui::Event::PointerButton {
                pos: start + delta, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
            }]);
            let moved = app.project.storyboard[&id];
            assert!((moved[0] - original[0] - delta.x / app.story.zoom).abs() < 0.01);
            assert!((moved[1] - original[1] - delta.y / app.story.zoom).abs() < 0.01);

            // The board starts under the 45 px top bar (58 px of the storyboard's own header).
            let center = pos2((56.0 + size[0] - 8.0) / 2.0, (103.0 + size[1] - 36.0) / 2.0);
            let world = (center.to_vec2() - app.story.pan) / app.story.zoom;
            let zoom = app.story.zoom;
            click(&ctx, &mut app, size, "+");
            assert!((app.story.zoom - (zoom * 1.25).min(2.0)).abs() < 0.00001);
            let after = (center.to_vec2() - app.story.pan) / app.story.zoom;
            assert!((after - world).length() < 0.1, "Zoom must retain the board centre");
            click(&ctx, &mut app, size, "−");
            assert!((app.story.zoom - zoom).abs() < 0.00001);
            click(&ctx, &mut app, size, "\u{e2cb}");
            assert!(app.story.pan.is_finite() && app.story.zoom.is_finite());

            app.add_page("NewUnconnectedPage", "Blank Page");
            frame(&ctx, &mut app, size, vec![]);
            assert!(app.story.fitted);
            click(&ctx, &mut app, size, "\u{e567}");
            click(&ctx, &mut app, size, "Search pages...");
            frame(&ctx, &mut app, size, vec![egui::Event::Text("NewUnconnectedPage".into())]);
            assert_eq!(app.story.search, "NewUnconnectedPage");
            let (card, _) = card_size(&app);
            let page = app.project.pages.last().unwrap();
            let p = positions(&app, card)[&page.id];
            let on_screen = pos2(p[0] + card.x / 2.0, p[1] + (card.y + HEADER) / 2.0) * app.story.zoom + app.story.pan;
            assert!((on_screen - center).length() < 0.1, "Search must centre its matching page");
        }
    }

    #[test]
    fn storyboard_recovers_legacy_positions_and_invalid_entry_page() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(Project::blank("Legacy"), None);
        let id = app.project.pages[0].id;
        app.project.setup().initial_page = 0;
        app.project.setup().storyboard.insert(id, [f32::NAN, f32::INFINITY]);
        app.story.show_unconnected = false;
        app.left = LeftTab::Storyboard;
        for _ in 0..4 { crate::audit::ui_test::frame(&ctx, &mut app, [1100.0, 700.0], vec![]); }
        assert!(app.story.pan.is_finite());
        assert!(app.story.zoom.is_finite());
        assert!(positions(&app, vec2(240.0, 520.0))[&id].iter().all(|value| value.is_finite()));
    }

    #[test]
    fn storyboard_reveals_unconnected_pages_and_resets_between_projects() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let page = Page::new("NewUnconnectedPage");
        app.project.setup().pages.push(page);
        app.left = LeftTab::Storyboard;
        let size = [1100.0, 700.0];
        let mut output = None;
        for _ in 0..4 {
            output = Some(crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]));
        }
        fn has_text(shape: &Shape, text: &str) -> bool {
            match shape {
                Shape::Text(t) => t.galley.job.text == text,
                Shape::Vec(shapes) => shapes.iter().any(|s| has_text(s, text)),
                _ => false,
            }
        }
        assert!(!output.unwrap().shapes.iter().any(|s| has_text(&s.shape, "NewUnconnectedPage")),
            "FlutterFlow hides unconnected pages until requested");
        crate::audit::ui_test::click(&ctx, &mut app, size, "Show all");
        let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        assert!(contains_text(&output, "NewUnconnectedPage"));
        app.story.pan = vec2(10000.0, 10000.0);
        app.story.search = "old project".into();
        app.open_project(Project::blank("Next Project"), None);
        assert!(!app.story.fitted);
        assert!(app.story.search.is_empty());
        assert_eq!(app.story.pan, Vec2::ZERO);
    }

    #[test]
    fn recovered_crossing_sweeps_reindex_and_pin_entry() {
        let navigation = |from, to| Edge {
            from, to, anchor: None, anchor_name: String::new(), kind: EdgeKind::Navigate,
            trigger: None, action: None,
        };
        let mut columns = BTreeMap::from([(0, vec![5, 1]), (1, vec![2, 3]), (2, vec![4, 6])]);
        let depth = columns.iter().flat_map(|(column, rows)|
            rows.iter().map(|id| (*id, *column))).collect();
        let edges = [navigation(5, 3), navigation(1, 2), navigation(2, 4),
            navigation(2, 3), navigation(4, 999)];
        reduce_crossings(&mut columns, &depth, &edges, 5);
        // The last ascending sweep is required. Two sweeps leave column 1 as [2, 3].
        assert_eq!(columns[&0], vec![5, 1]);
        assert_eq!(columns[&1], vec![3, 2]);
        assert_eq!(columns[&2], vec![4, 6]);

        let mut columns = BTreeMap::from([(0, vec![8, 7]), (1, vec![3, 20])]);
        let depth = columns.iter().flat_map(|(column, rows)|
            rows.iter().map(|id| (*id, *column))).collect();
        let edges = [navigation(7, 3), navigation(7, 20)];
        reduce_crossings(&mut columns, &depth, &edges, 8);
        // Equal scores use string-key order. The designated entry remains first.
        assert_eq!(columns[&0], vec![8, 7]);
        assert_eq!(columns[&1], vec![20, 3]);

        let mut single = BTreeMap::from([(0, vec![8, 7])]);
        reduce_crossings(&mut single, &HashMap::from([(8, 0), (7, 0)]), &[], 7);
        assert_eq!(single[&0], vec![8, 7]);
        reduce_crossings(&mut BTreeMap::new(), &HashMap::new(), &[], 0);
    }

    #[test]
    fn auto_arrange_orders_connected_rows_using_recovered_sweeps() {
        use crate::audit::ui_test::{click, frame};
        for (size, fixed_ids) in [[1100.0, 700.0], [1600.0, 1000.0]].into_iter().flat_map(|size|
            [[801, 811, 821, 831, 841], [80, 99, 100, 110, 120]].map(|ids| (size, ids))) {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Crossings");
            project.pages.extend([Page::new("Left"), Page::new("Right"),
                Page::new("Bottom"), Page::new("Top")]);
            // Original 0x1ed9114 uses StringBase.compareTo after equal scores.
            // Global IDs from other parallel tests can cross 99/100, so creation
            // order is not the expected tie order. Exercise both key shapes.
            for (page, id) in project.pages.iter_mut().zip(fixed_ids) { page.id = id; }
            project.initial_page = fixed_ids[0];
            let ids: Vec<_> = project.pages.iter().map(|page| page.id).collect();
            project.pages[0].on_load = vec![Action::NavigateTo { page: ids[1] },
                Action::NavigateTo { page: ids[2] }];
            project.pages[1].on_load = vec![Action::NavigateTo { page: ids[4] }];
            project.pages[2].on_load = vec![Action::NavigateTo { page: ids[3] }];
            project.storyboard.insert(ids[4], [5000.0, 5000.0]);
            app.open_project(project, None);
            app.left = LeftTab::Storyboard;
            for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
            click(&ctx, &mut app, size, "Auto-arrange");
            assert!(app.project.storyboard.is_empty());
            let (card, _) = card_size(&app);
            let layout = positions(&app, card);
            let left_first = ids[1].to_string() < ids[2].to_string();
            assert_eq!(layout[&ids[4]][1] < layout[&ids[3]][1], left_first);
            assert_eq!(layout[&ids[1]][1] < layout[&ids[2]][1], left_first);
            for _ in 0..32 { assert_eq!(positions(&app, card), layout); }
            assert_eq!(layout[&ids[4]][0], layout[&ids[3]][0]);
            assert!((layout[&ids[4]][1] + layout[&ids[3]][1] + card.y + HEADER).abs() < 0.01);
            click(&ctx, &mut app, size, "\u{e68c}");
            assert_eq!(app.project.storyboard.get(&ids[4]), Some(&[5000.0, 5000.0]));
            app.do_redo();
            assert!(app.project.storyboard.is_empty());
        }
    }

    #[test]
    fn edges_and_layout() {
        let mut p = project_from_template("Travel App", "x");
        // components only take part once they are added to the storyboard
        let comp = Component { id: new_id(), name: "Sheet".into(), root: Node::new(Kind::Column) };
        p.components.push(comp.clone());
        assert!(!auto_layout(&p, vec2(240.0, 520.0)).contains_key(&comp.id));
        p.storyboard_components.push(comp.id);
        assert!(auto_layout(&p, vec2(240.0, 520.0)).contains_key(&comp.id));
        p.storyboard_components.clear();
        p.components.pop();
        let es = edges(&p, true, false);
        assert!(es.iter().any(|e| e.kind == EdgeKind::Navigate && e.anchor.is_some()));
        assert!(es.iter().any(|e| e.kind == EdgeKind::NavBar));
        let lay = auto_layout(&p, vec2(240.0, 520.0));
        assert_eq!(lay.len(), p.pages.len() + p.storyboard_components.len());
        assert_eq!(lay[&p.initial_page][0], 0.0);
        // a page reached from the entry page sits to its right
        if let Some(e) = es.iter().find(|e| e.from == p.initial_page && e.kind == EdgeKind::Navigate) {
            assert!(lay[&e.to][0] > 0.0);
        }
        let r = route(pos2(0.0, 0.0), pos2(200.0, 50.0), 1.0);
        let points = polyline(&r);
        assert_eq!(points.first(), Some(&pos2(0.0, 0.0)));
        assert_eq!(points.last(), Some(&pos2(200.0, 50.0)));
    }
}
