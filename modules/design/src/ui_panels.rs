//! Left panel (frames, components, layers), right panel (properties, theme, component
//! parameters and variants) and floating windows (settings, palette, history, comments).

use egui::{pos2, vec2, Align2, Color32, Context, FontId, Id, Key, RichText, Sense, Stroke, Ui};

use crate::app::{pal, Action, App, View};
use crate::icons::{self, Ic};
use crate::model::*;
use crate::render::ICONS;
use crate::storage;
use crate::theme::{self, to_hex, Theme, COLOR_TOKENS, SHADOWS, SPACING, TEXT_STYLES};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    FrameNode(u64, u64),
    CompBase(u64, u64),
    CompOverride(u64, usize, usize, u64),
}

fn small(ui: &mut Ui, t: &str, c: Color32) {
    ui.label(RichText::new(t).size(11.5).color(c));
}

impl App {
    // ============================================================ targets

    pub fn target(&self) -> Option<Target> {
        let n = self.sel_node?;
        if let Some(c) = self.studio {
            let d = self.design()?;
            let comp = d.component(c)?;
            if let Some((ai, oi)) = self.editing {
                if let Some(axis) = comp.axes.get(ai) {
                    if oi != axis.default {
                        return Some(Target::CompOverride(c, ai, oi, n));
                    }
                }
            }
            return Some(Target::CompBase(c, n));
        }
        Some(Target::FrameNode(self.sel_frame?, n))
    }

    pub fn read_target(&self, t: Target) -> Option<Node> {
        let d = self.design()?;
        match t {
            Target::FrameNode(f, n) => d.frame(f)?.root.find(n).cloned(),
            Target::CompBase(c, n) => d.component(c)?.root.find(n).cloned(),
            Target::CompOverride(c, ai, oi, n) => {
                let comp = d.component(c)?;
                let mut node = comp.root.find(n)?.clone();
                if let Some(o) = comp.overrides.iter().find(|o| o.axis == ai && o.option == oi && o.node == n) {
                    node.props = o.props.clone();
                }
                Some(node)
            }
        }
    }

    pub fn write_target(&mut self, t: Target, node: &Node) {
        let Some(d) = self.design_mut() else { return };
        match t {
            Target::FrameNode(f, n) => {
                if let Some(x) = d.frame_mut(f).and_then(|fr| fr.root.find_mut(n)) {
                    x.props = node.props.clone();
                    x.name = node.name.clone();
                }
            }
            Target::CompBase(c, n) => {
                if let Some(x) = d.component_mut(c).and_then(|cp| cp.root.find_mut(n)) {
                    x.props = node.props.clone();
                    x.name = node.name.clone();
                }
            }
            Target::CompOverride(c, ai, oi, n) => {
                if let Some(cp) = d.component_mut(c) {
                    if let Some(o) = cp.overrides.iter_mut().find(|o| o.axis == ai && o.option == oi && o.node == n) {
                        o.props = node.props.clone();
                    } else {
                        cp.overrides.push(Override { axis: ai, option: oi, node: n, props: node.props.clone() });
                    }
                    if let Some(x) = cp.root.find_mut(n) {
                        x.name = node.name.clone();
                    }
                }
            }
        }
    }

    /// Sizing freeze rules (MECHANICS.md §4) applied to the base tree.
    pub fn apply_freeze(&mut self, node_id: u64, width: bool, new: Size) {
        let rects = self.last_rects.clone();
        let measured = |id: u64| rects.get(&id).map(|r| if width { r.width() } else { r.height() });
        let Some(root) = self.current_root().cloned() else { return };
        let set = |n: &mut Node, v: f32| {
            if width {
                n.props.width = Size::Fixed(v.round());
            } else {
                n.props.height = Size::Fixed(v.round());
            }
        };
        match new {
            Size::Fill => {
                // a hugging parent freezes to its measured size first
                if let Some(pid) = root.parent_of(node_id) {
                    if pid == root.id {
                        return; // screen body: Fill allowed directly
                    }
                    if let Some(parent) = root.find(pid) {
                        let ps = if width { parent.props.width } else { parent.props.height };
                        if ps == Size::Hug {
                            if let Some(m) = measured(pid) {
                                if let Some(pn) = self.current_root_mut().and_then(|r| r.find_mut(pid)) {
                                    set(pn, m);
                                }
                            }
                        }
                    }
                }
            }
            Size::Hug => {
                // Fill children freeze first
                if let Some(n) = root.find(node_id) {
                    let kids: Vec<u64> = n
                        .children
                        .iter()
                        .filter(|c| (if width { c.props.width } else { c.props.height }) == Size::Fill)
                        .map(|c| c.id)
                        .collect();
                    for k in kids {
                        if let Some(m) = measured(k) {
                            if let Some(kn) = self.current_root_mut().and_then(|r| r.find_mut(k)) {
                                set(kn, m);
                            }
                        }
                    }
                }
            }
            Size::Fixed(_) => {}
        }
    }

    // ============================================================ left panel

    pub fn insert_popup(&mut self, button: &egui::Response, snap: &Design) {
        egui::Popup::menu(button).show(|ui| {
            ui.set_min_width(220.0);
            ui.add(egui::TextEdit::singleline(&mut self.insert_query).hint_text("Search node or component..."));
            let q = self.insert_query.to_lowercase();
            ui.label(RichText::new("Standard Components").small().weak());
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for k in INSERTABLE {
                    if !q.is_empty() && !k.name().to_lowercase().contains(&q) {
                        continue;
                    }
                    if ui.button(k.name()).clicked() {
                        self.want.push(Action::Insert(*k));
                        ui.close();
                    }
                }
                if !snap.components.is_empty() {
                    ui.label(RichText::new("Project Components").small().weak());
                    for c in &snap.components {
                        if Some(c.id) == self.studio {
                            continue;
                        }
                        if !q.is_empty() && !c.name.to_lowercase().contains(&q) {
                            continue;
                        }
                        if ui.button(format!("◇  {}", c.name)).clicked() {
                            self.want.push(Action::InsertComponent(c.id));
                            ui.close();
                        }
                    }
                }
            });
        });
    }

    pub fn reorder_frame(&mut self, id: u64, dir: i32) {
        if let Some(d) = self.design_mut() {
            if let Some(i) = d.frames.iter().position(|f| f.id == id) {
                let j = i as i32 + dir;
                if j >= 0 && (j as usize) < d.frames.len() {
                    let j = j as usize;
                    let (ax, ay) = (d.frames[i].x, d.frames[i].y);
                    let (bx, by) = (d.frames[j].x, d.frames[j].y);
                    d.frames[i].x = bx;
                    d.frames[i].y = by;
                    d.frames[j].x = ax;
                    d.frames[j].y = ay;
                    d.frames.swap(i, j);
                }
            }
        }
    }

    pub fn studio_left(&mut self, ui: &mut Ui, snap: &Design, cid: u64) {
        let p = pal(self.settings.dark_ui);
        let Some(comp) = snap.component(cid) else { return };
        ui.label(RichText::new(comp.name.clone()).strong().size(13.5));
        ui.add_space(6.0);
        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new("←  Back to Main Canvas")).clicked() {
            self.want.push(Action::BackToCanvas);
        }
        ui.add_space(8.0);
        ui.separator();
        ui.label(RichText::new("Currently Editing").strong().size(12.5));
        let current = match self.editing {
            Some((ai, oi)) => comp
                .axes
                .get(ai)
                .map(|a| format!("{}: {}", a.name, a.options.get(oi).cloned().unwrap_or_default()))
                .unwrap_or_else(|| "Base".into()),
            None => "Base".into(),
        };
        egui::ComboBox::from_id_salt("editing_combo")
            .width(ui.available_width() - 4.0)
            .selected_text(current)
            .show_ui(ui, |ui| {
                if comp.axes.is_empty() {
                    ui.label("No variants yet");
                }
                for (ai, a) in comp.axes.iter().enumerate() {
                    for (oi, o) in a.options.iter().enumerate() {
                        let label = format!("{}: {}{}", a.name, o, if oi == a.default { "  (default)" } else { "" });
                        if ui.selectable_label(self.editing == Some((ai, oi)), label).clicked() {
                            self.editing = Some((ai, oi));
                        }
                    }
                }
            });
        small(ui, "Edits on a default option change the base component.", p.weak);
    }

    pub fn layer_menu(&mut self, ui: &mut Ui) {
        ui.set_min_width(180.0);
        for (label, a) in [
            ("Duplicate   ⌘D", Action::Duplicate),
            ("Delete", Action::Delete),
            ("Wrap in Row", Action::WrapIn(Kind::Row)),
            ("Wrap in Column", Action::WrapIn(Kind::Column)),
            ("Move Up", Action::MoveSibling(-1)),
            ("Move Down", Action::MoveSibling(1)),
            ("Copy Node DSL", Action::CopyDsl),
        ] {
            if ui.button(label).clicked() {
                self.want.push(a);
                ui.close();
            }
        }
        if self.studio.is_none() && ui.button("Create Component").clicked() {
            self.want.push(Action::CreateComponent);
            ui.close();
        }
    }

    // ============================================================ right panel

    /// Properties of a selected layer, laid out as the original's panel (captures
    /// shots/original/panels/o_node_tdb*.png for a Text, o_row_*.png for a Row): Create
    /// Component, Positioning, Content, Layout, Typography, Appearance, then the Fill, Border
    /// and Shadow bands that open with their "+".
    pub fn node_props_ui(&mut self, ui: &mut Ui, t: Target, node: Node, snap: &Design) {
        let mut n = node.clone();
        let kind = n.kind;
        let th = &snap.theme;
        let dark = snap.dark;
        let w = ui.available_width();
        let measured = self.last_rects.get(&n.id).map(|r| r.size()).unwrap_or(vec2(100.0, 40.0));
        let mut size_req: Option<(bool, Size)> = None;
        let is_root = self.current_root().map(|r| r.id) == Some(n.id);
        let texty = matches!(kind, Kind::Text | Kind::Button | Kind::Chip | Kind::Badge | Kind::TextField | Kind::Avatar);
        let flex = matches!(kind, Kind::Row | Kind::Column | Kind::Wrap);
        let boxy = matches!(kind, Kind::Container | Kind::Stack);

        // Create Component: 30 px outlined button, 10 px under the header and above the bands
        ui.add_space(10.0);
        if ff_button(ui, "Create Component", w).clicked() && !is_root {
            self.want.push(Action::CreateComponent);
        }
        ui.add_space(11.0);
        node_section(ui, "Positioning", |ui| {
            ff_label(ui, "Align", None);
            let parent_align = self.current_root().and_then(|r| r.parent_of(n.id)).and_then(|pid| self.current_root().and_then(|r| r.find(pid))).filter(|pn| matches!(pn.kind, Kind::Container | Kind::Stack)).map(|pn| (pn.id, pn.props.align_x, pn.props.align_y));
            let label = parent_align.map(|(_, x, y)| align_name(x, y).to_string());
            let resp = ff_dropdown(ui, "align", label.as_deref().unwrap_or("Select alignment"), label.is_none(), None, true, w);
            if let Some((pid, _, _)) = parent_align {
                egui::Popup::menu(&resp).show(|ui| {
                    for (x, y) in ALIGN_9 {
                        if ui.selectable_label(false, align_name(x, y)).clicked() {
                            if let Some(pn) = self.current_root_mut().and_then(|r| r.find_mut(pid)) {
                                pn.props.align_x = x;
                                pn.props.align_y = y;
                            }
                            ui.close();
                        }
                    }
                });
            }
        });
        if texty {
            node_section(ui, "Content", |ui| {
                ff_text_area(ui, "content", &mut n.props.text, w, 80.0);
            });
        }
        node_section(ui, "Layout", |ui| {
            let any_fixed = matches!(n.props.width, Size::Fixed(_)) || matches!(n.props.height, Size::Fixed(_));
            let _ = any_fixed;
            ff_label(ui, "Dimensions", Some(LabelExtra::Dot));
            ui.horizontal(|ui| {
                let half = (w - 8.0) / 2.0;
                for (is_w, prefix) in [(true, "W"), (false, "H")] {
                    let cur = if is_w { n.props.width } else { n.props.height };
                    let text = match cur {
                        Size::Fixed(v) => format!("{:.0}", v),
                        other => other.label().to_string(),
                    };
                    let resp = ff_dropdown(ui, prefix, &text, false, Some(prefix), false, half);
                    egui::Popup::menu(&resp).show(|ui| {
                        for c in ["Hug", "Fill", "Fixed"] {
                            if ui.selectable_label(cur.label() == c, c).clicked() {
                                let m = if is_w { measured.x } else { measured.y };
                                size_req = Some((is_w, match c {
                                    "Hug" => Size::Hug,
                                    "Fill" => Size::Fill,
                                    _ => Size::Fixed(m.round().max(1.0)),
                                }));
                                ui.close();
                            }
                        }
                        if let Size::Fixed(mut v) = cur {
                            if ui.add(egui::DragValue::new(&mut v).range(0.0..=4000.0).suffix(" px")).changed() {
                                size_req = Some((is_w, Size::Fixed(v)));
                            }
                        }
                    });
                    if is_w {
                        ui.add_space(8.0);
                    }
                }
            });
            ui.add_space(12.0);
            if flex || boxy {
                let half = (w - 8.0) / 2.0;
                ui.horizontal(|ui| {
                    ff_label_w(ui, "Alignment", half);
                    ui.add_space(8.0);
                    if flex {
                        ff_label_w(ui, "Gap", half);
                    }
                });
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(half);
                        align_box(ui, &mut n, half);
                    });
                    ui.add_space(8.0);
                    if flex {
                        ui.vertical(|ui| {
                            ui.set_width(half);
                            let mut mode = if n.props.main_align == MainAlign::SpaceBetween { 1 } else { 0 };
                            if ff_seg_icons(ui, "gapmode", &mut mode, &["shrink", "expand"], half) {
                                n.props.main_align = if mode == 1 { MainAlign::SpaceBetween } else { MainAlign::Start };
                            }
                            ui.add_space(6.0);
                            ff_num_field(ui, "gap", &mut n.props.gap, Some("move-horizontal"), "", half, 0.0, 400.0);
                        });
                    }
                });
                ui.add_space(12.0);
            }
            let options = |ui: &mut Ui, n: &mut Node| {
                ff_label(ui, "Options", None);
                if flex {
                    let half = (w - 8.0) / 2.0;
                    ui.horizontal(|ui| {
                        ff_check(ui, "Clipped", &mut n.props.clip, half);
                        ui.add_space(8.0);
                        ff_check(ui, "Scroll", &mut n.props.scroll, half);
                    });
                    ui.add_space(6.0);
                    let mut stretch = n.props.cross_align == CrossAlign::Stretch;
                    if ff_check(ui, "Stretch Cross Axis", &mut stretch, w) {
                        n.props.cross_align = if stretch { CrossAlign::Stretch } else { CrossAlign::Start };
                    }
                } else {
                    ff_check(ui, "Clip", &mut n.props.clip, w);
                }
            };
            if flex {
                options(ui, &mut n);
                ui.add_space(12.0);
            }
            ff_label(ui, "Padding", Some(LabelExtra::Icon("stretch-horizontal")));
            ff_slider_field(ui, "pad", &mut n.props.padding, 0.0, 100.0, w);
            ui.add_space(18.0);
            ff_label(ui, "Margin", Some(LabelExtra::Icon("stretch-horizontal")));
            ff_slider_field(ui, "margin", &mut n.props.margin, 0.0, 100.0, w);
            if !flex {
                ui.add_space(8.0);
                options(ui, &mut n);
            }
        });
        if kind == Kind::Text || kind == Kind::Button || kind == Kind::Chip || kind == Kind::Badge {
            node_section(ui, "Typography", |ui| {
                ff_label(ui, "Style", None);
                let resp = ff_dropdown(ui, "style", &title_case(&n.props.text_style), false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for st in TEXT_STYLES {
                        if ui.selectable_label(n.props.text_style == *st, title_case(st)).clicked() {
                            n.props.text_style = st.to_string();
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ff_label(ui, "Font", None);
                let resp = ff_dropdown(ui, "font", &title_case(&n.props.font), false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for f in ["primary", "secondary"] {
                        if ui.selectable_label(n.props.font == f, title_case(f)).clicked() {
                            n.props.font = f.to_string();
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ff_label(ui, "Font Size", None);
                ff_num_field(ui, "fsize", &mut n.props.font_size, None, "", w, 0.0, 400.0);
                ui.add_space(8.0);
                ff_label(ui, "Font Weight", None);
                let wname = weight_name(n.props.weight);
                let resp = ff_dropdown(ui, "fweight", wname.unwrap_or("Select..."), wname.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (v, l) in WEIGHTS {
                        if ui.selectable_label(n.props.weight == v, l).clicked() {
                            n.props.weight = v;
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ff_label(ui, "Font Style", None);
                let mut it = if n.props.italic { 1 } else { 0 };
                if ff_seg_icons(ui, "fstyle", &mut it, &["type", "italic"], w) {
                    n.props.italic = it == 1;
                }
                ui.add_space(8.0);
                ff_label(ui, "Line Height", None);
                ff_num_field(ui, "lh", &mut n.props.line_height, None, "", w, 0.0, 4.0);
                ui.add_space(8.0);
                ff_label(ui, "Text Align", None);
                let mut ta = match n.props.text_align {
                    TextAlign::Left => 0,
                    TextAlign::Center => 1,
                    TextAlign::Right => 2,
                    TextAlign::Justify => 3,
                };
                if ff_seg_icons(ui, "talign", &mut ta, &["text-align-start", "text-align-center", "text-align-end", "text-align-justify"], w) {
                    n.props.text_align = [TextAlign::Left, TextAlign::Center, TextAlign::Right, TextAlign::Justify][ta];
                }
                ui.add_space(8.0);
                ff_label(ui, "Max Lines", None);
                let mut ml = n.props.max_lines as f32;
                if ff_num_field(ui, "maxl", &mut ml, None, "", w, 0.0, 99.0) {
                    n.props.max_lines = ml.round() as u32;
                }
                ui.add_space(8.0);
                ff_label(ui, "Overflow", None);
                let ov = match n.props.overflow.as_str() {
                    "clip" => Some("Clip"),
                    "ellipsis" => Some("Ellipsis"),
                    "fade" => Some("Fade"),
                    _ => None,
                };
                let resp = ff_dropdown(ui, "overflow", ov.unwrap_or("Select..."), ov.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (v, l) in [("clip", "Clip"), ("ellipsis", "Ellipsis"), ("fade", "Fade")] {
                        if ui.selectable_label(n.props.overflow == v, l).clicked() {
                            n.props.overflow = v.to_string();
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ff_label(ui, "Color", None);
                ff_color(ui, "tcolor", &mut n.props.color, th, dark, w);
                ui.add_space(8.0);
                ff_label(ui, "Decoration", None);
                let dec = if n.props.underline { Some("Underline") } else if n.props.strike { Some("Line Through") } else { None };
                let resp = ff_dropdown(ui, "deco", dec.unwrap_or("Select..."), dec.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (i, l) in ["None", "Underline", "Line Through"].iter().enumerate() {
                        if ui.selectable_label(false, *l).clicked() {
                            n.props.underline = i == 1;
                            n.props.strike = i == 2;
                            ui.close();
                        }
                    }
                });
                ui.add_space(8.0);
                ff_label(ui, "Weight", None);
                let resp = ff_dropdown(ui, "weight2", wname.unwrap_or("Select weight..."), wname.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (v, l) in WEIGHTS {
                        if ui.selectable_label(n.props.weight == v, l).clicked() {
                            n.props.weight = v;
                            ui.close();
                        }
                    }
                });
            });
        }
        if kind == Kind::Icon {
            node_section(ui, "Icon", |ui| {
                ff_label(ui, "Name", None);
                let resp = ff_dropdown(ui, "iname", &n.props.icon, false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for (name, _) in crate::render::MATERIAL_ICONS.iter().chain(ICONS.iter()) {
                            if ui.selectable_label(n.props.icon.trim_end_matches("_rounded") == *name, *name).clicked() {
                                n.props.icon = name.to_string();
                                ui.close();
                            }
                        }
                    });
                });
                ui.add_space(8.0);
                ff_label(ui, "Size", None);
                ff_num_field(ui, "isize", &mut n.props.font_size, None, "", w, 0.0, 400.0);
                ui.add_space(8.0);
                ff_label(ui, "Color", None);
                ff_color(ui, "icolor", &mut n.props.color, th, dark, w);
            });
        }
        if matches!(kind, Kind::LineChart | Kind::BarChart) {
            node_section(ui, "Data", |ui| {
                ff_label(ui, "Values", None);
                let mut sv = n.props.values.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(", ");
                if ff_text_area(ui, "values", &mut sv, w, 30.0) {
                    n.props.values = parse_values(&sv);
                }
                ui.add_space(8.0);
                ff_label(ui, "Color", None);
                ff_color(ui, "ccolor", &mut n.props.color, th, dark, w);
            });
        }
        if matches!(kind, Kind::Switch | Kind::Checkbox | Kind::Slider | Kind::Progress) {
            node_section(ui, "State", |ui| {
                if matches!(kind, Kind::Switch | Kind::Checkbox) {
                    ff_label(ui, "Checked", None);
                    bool_seg(ui, &mut n.props.checked);
                } else {
                    ff_label(ui, "Value", None);
                    let mut v = n.props.value * 100.0;
                    if ff_slider_num(ui, "sval", &mut v, 0.0, 100.0, "%", w) {
                        n.props.value = v / 100.0;
                    }
                }
            });
        }
        node_section(ui, "Appearance", |ui| {
            ff_label(ui, "Visible", None);
            bool_seg(ui, &mut n.props.visible);
            ui.add_space(8.0);
            ff_label(ui, "Opacity", None);
            let mut pct = (n.props.opacity * 100.0).round();
            if ff_slider_num(ui, "opacity", &mut pct, 0.0, 100.0, "%", w) {
                n.props.opacity = pct / 100.0;
            }
            ui.add_space(8.0);
            ff_label(ui, "Corner Radius", Some(LabelExtra::Icon("scan")));
            ff_slider_num(ui, "radius", &mut n.props.radius, 0.0, 100.0, "", w);
        });
        // Fill / Border / Shadow: bands with "+" that open their fields (and "−" to remove)
        let has_fill = !n.props.fill.is_empty();
        if band_toggle(ui, "Fill", has_fill, "Add fill") {
            n.props.fill = if has_fill { String::new() } else { "surface".into() };
        }
        if !n.props.fill.is_empty() {
            ff_pad(ui, |ui| ff_color(ui, "fill", &mut n.props.fill, th, dark, w));
        }
        let has_border = n.props.border_width > 0.0;
        if band_toggle(ui, "Border", has_border, "Add border") {
            if has_border {
                n.props.border_width = 0.0;
            } else {
                n.props.border_width = 1.0;
                n.props.border_color = "outline".into();
            }
        }
        if n.props.border_width > 0.0 {
            ff_pad(ui, |ui| {
                ff_label(ui, "Width", None);
                ff_num_field(ui, "bw", &mut n.props.border_width, None, "", w, 0.0, 40.0);
                ui.add_space(8.0);
                ff_label(ui, "Color", None);
                ff_color(ui, "bcolor", &mut n.props.border_color, th, dark, w);
            });
        }
        let has_shadow = !n.props.shadow.is_empty() && n.props.shadow != "none";
        if band_toggle(ui, "Shadow", has_shadow, "Add shadow") {
            n.props.shadow = if has_shadow { "none".into() } else { "md".into() };
        }
        if has_shadow || (!n.props.shadow.is_empty() && n.props.shadow != "none") {
            ff_pad(ui, |ui| {
                let resp = ff_dropdown(ui, "shadow", &title_case(&n.props.shadow), false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for sh in SHADOWS.iter().filter(|s| **s != "none") {
                        if ui.selectable_label(n.props.shadow == *sh, title_case(sh)).clicked() {
                            n.props.shadow = sh.to_string();
                            ui.close();
                        }
                    }
                });
            });
        }

        if n != node {
            self.write_target(t, &n);
        }
        if let Some((is_w, s)) = size_req {
            if let Some(mut cur) = self.read_target(t) {
                if !matches!(t, Target::CompOverride(..)) {
                    self.apply_freeze(cur.id, is_w, s);
                }
                if is_w {
                    cur.props.width = s;
                } else {
                    cur.props.height = s;
                }
                self.write_target(t, &cur);
            }
        }
    }

    /// Properties of a selected frame, laid out like the original's panel (capture
    /// shots/original/views/reopened3.png): Frame Size, Fill (Type, Background) and Export.
    pub fn frame_props_ui(&mut self, ui: &mut Ui, snap: &Design, fid: u64) {
        let p = pal(self.settings.dark_ui);
        let Some(f0) = snap.frame(fid) else { return };
        let mut f = f0.clone();
        let field_w = ui.available_width();
        section(ui, "Frame Size", |ui| {
            // a preset shows its name only, a custom size its numbers (original)
            let label = match device(&f.device).filter(|d| d.w == f.w && d.h == f.h) {
                Some(d) => d.label.to_string(),
                None => format!("Custom ({:.0}×{:.0})", f.w, f.h),
            };
            let resp = drop_box(ui, "frame_size", &label, field_w);
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_min_width(field_w - 10.0);
                for d in DEVICES {
                    if ui.selectable_label(f.device == d.id, format!("{}  ({:.0}×{:.0})", d.label, d.w, d.h)).clicked() {
                        f.device = d.id.to_string();
                        f.w = d.w;
                        f.h = d.h;
                        ui.close();
                    }
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Custom");
                    if ui.add(egui::DragValue::new(&mut f.w).range(120.0..=4000.0).prefix("W ")).changed() {
                        f.device = "custom".into();
                    }
                    if ui.add(egui::DragValue::new(&mut f.h).range(120.0..=6000.0).prefix("H ")).changed() {
                        f.device = "custom".into();
                    }
                });
            });
        });
        section_with(ui, "Fill", Some("minus"), |ui| {
            field_label(ui, "Type");
            let resp = drop_box(ui, "fill_type", "Color", field_w);
            egui::Popup::menu(&resp).show(|ui| {
                let _ = ui.selectable_label(true, "Color");
            });
            ui.add_space(8.0);
            field_label(ui, "Background");
            // swatch + token name + opacity + clear, as in the original: 30 px, #E1E2E2
            // border, 18 px white swatch 6 px in, Geist Mono name, "100%" #AEAEAE, × at -16
            let (r, resp) = ui.allocate_exact_size(vec2(field_w, 30.0), Sense::click());
            let border = if self.settings.dark_ui { p.field_border } else { Color32::from_rgb(0xE1, 0xE2, 0xE2) };
            ui.painter().rect_filled(r, 8, p.panel);
            ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
            let sw = egui::Rect::from_min_size(pos2(r.min.x + 6.0, r.center().y - 9.0), vec2(18.0, 18.0));
            let c = snap.theme.color(&f.root.props.fill, snap.dark).unwrap_or(Color32::TRANSPARENT);
            ui.painter().rect_filled(sw, 4, c);
            ui.painter().rect_stroke(sw, 4, Stroke::new(1.0, Color32::from_rgb(0xD6, 0xD6, 0xDF)), egui::StrokeKind::Inside);
            let name = if f.root.props.fill.is_empty() { "none".to_string() } else { f.root.props.fill.clone() };
            let tc = if self.settings.dark_ui { p.text } else { crate::ui_left::C_TEXT };
            ui.painter().text(pos2(sw.max.x + 8.0, r.center().y), Align2::LEFT_CENTER, &name, FontId::monospace(11.0), tc);
            let pct = format!("{:.0}%", f.root.props.opacity.clamp(0.0, 1.0) * 100.0);
            ui.painter().text(pos2(r.max.x - 32.0, r.center().y), Align2::RIGHT_CENTER, pct, icons::ui_font(10.5, 400), Color32::from_rgb(0xAE, 0xAE, 0xAE));
            let xr = egui::Rect::from_center_size(pos2(r.max.x - 16.0, r.center().y), vec2(16.0, 16.0));
            let xresp = ui.interact(xr, ui.id().with("clear_fill"), Sense::click());
            icons::lucide(ui.painter(), xr.center(), 13.0, "x", Color32::from_rgb(0x5A, 0x5A, 0x5B));
            if xresp.clicked() {
                f.root.props.fill.clear();
            } else {
                egui::Popup::menu(&resp).show(|ui| {
                    ui.set_min_width(220.0);
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for t in crate::theme::COLOR_TOKENS {
                            let col = snap.theme.color(t, snap.dark).unwrap_or(Color32::TRANSPARENT);
                            ui.horizontal(|ui| {
                                let (sr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                                ui.painter().rect_filled(sr, 3, col);
                                if ui.selectable_label(f.root.props.fill == *t, *t).clicked() {
                                    f.root.props.fill = t.to_string();
                                    ui.close();
                                }
                            });
                        }
                    });
                });
            }
        });
        section(ui, "Export", |ui| {
            export_buttons(
                ui,
                field_w,
                &mut self.want,
                &[
                    ("image", "Export as PNG", "Downloads a PNG screenshot for the selected frame.", Action::ExportPng(false)),
                    ("file-text", "Export Agent Prompt", "Downloads an agent-ready prompt as a markdown file for the selected frames.", Action::ExportPrompt),
                    ("copy", "Copy Frame", "Copies the selected frame to the clipboard, to paste it into another design. Cmd+C does the same.", Action::Copy),
                ],
            );
        });
        if &f != f0 {
            if let Some(x) = self.design_mut().and_then(|d| d.frame_mut(fid)) {
                *x = f;
            }
        }
    }

    /// Several frames selected (selection rectangle): Frame Size, Alignment, Distribution and
    /// Export, as the original shows for "2 frames" (capture m_after).
    pub fn frames_multi_ui(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let ids = self.selected_frames();
        let field_w = ui.available_width();
        let frames: Vec<Frame> = ids.iter().filter_map(|id| snap.frame(*id).cloned()).collect();
        if frames.is_empty() {
            return;
        }
        section(ui, "Frame Size", |ui| {
            let first = &frames[0];
            let same = frames.iter().all(|f| f.w == first.w && f.h == first.h);
            let label = if !same {
                "Mixed".to_string()
            } else {
                match device(&first.device) {
                    Some(d) => format!("{} ({:.0}×{:.0})", d.label, first.w, first.h),
                    None => format!("Custom ({:.0}×{:.0})", first.w, first.h),
                }
            };
            let resp = drop_box(ui, "multi_size", &label, field_w);
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_min_width(field_w - 10.0);
                for d in DEVICES {
                    if ui.selectable_label(false, format!("{}  ({:.0}×{:.0})", d.label, d.w, d.h)).clicked() {
                        if let Some(dd) = self.design_mut() {
                            for f in dd.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
                                f.device = d.id.to_string();
                                f.w = d.w;
                                f.h = d.h;
                            }
                        }
                        ui.close();
                    }
                }
            });
        });
        let mut op: Option<u8> = None;
        section(ui, "Alignment", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let gw = (field_w - 8.0) / 2.0;
                for (g, base) in [(0, 0u8), (1, 3u8)] {
                    let (r, _) = ui.allocate_exact_size(vec2(gw, 30.0), Sense::hover());
                    ui.painter().rect_filled(r, 8, p.track);
                    let cw = r.width() / 3.0;
                    for k in 0..3u8 {
                        let cell = egui::Rect::from_min_size(pos2(r.min.x + cw * k as f32, r.min.y), vec2(cw, 30.0));
                        let resp = ui.interact(cell, ui.id().with(("align", g, k)), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(cell.shrink(2.0), 6, p.field);
                        }
                        align_glyph(ui.painter(), cell.center(), base + k, p.text);
                        let tips = ["Align left", "Align horizontal centers", "Align right", "Align top", "Align vertical centers", "Align bottom"];
                        if resp.on_hover_text(tips[(base + k) as usize]).clicked() {
                            op = Some(base + k);
                        }
                    }
                    if g == 0 {
                        ui.add_space(8.0);
                    }
                }
            });
        });
        section(ui, "Distribution", |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(field_w, 30.0), Sense::hover());
            ui.painter().rect_filled(r, 8, p.track);
            let cw = r.width() / 3.0;
            for k in 0..3u8 {
                let cell = egui::Rect::from_min_size(pos2(r.min.x + cw * k as f32, r.min.y), vec2(cw, 30.0));
                let resp = ui.interact(cell, ui.id().with(("dist", k)), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(cell.shrink(2.0), 6, p.field);
                }
                align_glyph(ui.painter(), cell.center(), 6 + k, p.text);
                let tips = ["Distribute horizontally", "Distribute vertically", "Tidy up in a row"];
                if resp.on_hover_text(tips[k as usize]).clicked() {
                    op = Some(6 + k);
                }
            }
        });
        if let Some(op) = op {
            if let Some(dd) = self.design_mut() {
                let mut fs: Vec<&mut Frame> = dd.frames.iter_mut().filter(|f| ids.contains(&f.id)).collect();
                arrange_frames(&mut fs, op);
            }
        }
        section(ui, "Export", |ui| {
            export_buttons(
                ui,
                field_w,
                &mut self.want,
                &[
                    ("image", "Export as PNGs", "Downloads PNG screenshots for the selected frames.", Action::ExportPng(false)),
                    ("file-text", "Export Agent Prompt", "Downloads an agent-ready prompt as a markdown file for the selected frames.", Action::ExportPrompt),
                ],
            );
        });
    }

    pub fn component_props_ui(&mut self, ui: &mut Ui, snap: &Design, cid: u64) {
        let p = pal(self.settings.dark_ui);
        let Some(c0) = snap.component(cid) else { return };
        let mut c = c0.clone();
        let mut reset_editing = false;
        ui.horizontal(|ui| {
            small(ui, "Name", p.weak);
            ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(f32::INFINITY));
        });
        section(ui, &format!("Parameters ({})", c.params.len()), |ui| {
            small(ui, "Write {name} in a text to show a parameter.", p.weak);
            let mut remove = None;
            for (i, prm) in c.params.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("T").color(p.weak));
                    ui.add(egui::TextEdit::singleline(&mut prm.name).desired_width(120.0));
                    if ui.small_button("✖").clicked() {
                        remove = Some(i);
                    }
                });
                small(ui, "Preview value", p.weak);
                ui.add(egui::TextEdit::singleline(&mut prm.preview).desired_width(f32::INFINITY));
                ui.add_space(4.0);
            }
            if let Some(i) = remove {
                c.params.remove(i);
            }
            if ui.button("+  Add Parameter").clicked() {
                c.params.push(Param { name: format!("param{}", c.params.len() + 1), preview: "Value".into() });
            }
        });
        section(ui, &format!("Variants & Toggles ({})", c.axes.len()), |ui| {
            let mut remove_axis = None;
            for (ai, a) in c.axes.iter_mut().enumerate() {
                egui::Frame::new().fill(p.hover).corner_radius(6).inner_margin(6).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(if a.toggle { "◐" } else { "▤" });
                        ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(130.0));
                        if ui.small_button("✖").on_hover_text("Delete").clicked() {
                            remove_axis = Some(ai);
                        }
                    });
                    let mut remove_opt = None;
                    for oi in 0..a.options.len() {
                        ui.horizontal(|ui| {
                            let is_def = a.default == oi;
                            if ui.radio(is_def, "").on_hover_text("Default option").clicked() {
                                a.default = oi;
                            }
                            if a.toggle {
                                ui.label(a.options[oi].as_str());
                            } else {
                                ui.add(egui::TextEdit::singleline(&mut a.options[oi]).desired_width(110.0));
                                if ui.small_button("✖").clicked() {
                                    remove_opt = Some(oi);
                                }
                            }
                        });
                    }
                    if let Some(oi) = remove_opt {
                        if a.options.len() > 1 {
                            a.options.remove(oi);
                            a.default = a.default.min(a.options.len() - 1);
                        }
                    }
                    if !a.toggle && ui.small_button("+  Add option").clicked() {
                        a.options.push(format!("option {}", a.options.len() + 1));
                    }
                });
                ui.add_space(4.0);
            }
            if let Some(ai) = remove_axis {
                c.axes.remove(ai);
                c.overrides.retain(|o| o.axis != ai);
                for o in c.overrides.iter_mut() {
                    if o.axis > ai {
                        o.axis -= 1;
                    }
                }
                reset_editing = true;
            }
            ui.horizontal(|ui| {
                if ui.button("+  Variant").clicked() {
                    c.axes.push(Axis { name: format!("Variant {}", c.axes.len() + 1), options: vec!["default".into(), "alt".into()], default: 0, toggle: false });
                }
                if ui.button("+  Toggle").clicked() {
                    c.axes.push(Axis { name: format!("Toggle {}", c.axes.len() + 1), options: vec!["false".into(), "true".into()], default: 1, toggle: true });
                }
            });
        });
        let axes = c.axes.clone();
        c.overrides.retain(|o| axes.get(o.axis).map(|a| o.option < a.options.len()).unwrap_or(false));
        if reset_editing {
            self.editing = None;
        }
        if &c != c0 {
            if let Some(x) = self.design_mut().and_then(|d| d.component_mut(cid)) {
                *x = c;
            }
        }
    }

    // ============================================================ floating windows

    pub fn overlays(&mut self, ctx: &Context) {
        let p = pal(self.settings.dark_ui);
        // settings
        if self.show_settings {
            let mut open = true;
            let mut save = false;
            egui::Window::new("Settings").open(&mut open).collapsible(false).resizable(false).default_width(380.0).show(ctx, |ui| {
                ui.label(RichText::new("AI generation (optional)").strong());
                ui.label(RichText::new("Without a key, prompts use the built-in offline templates. With an Anthropic API key, prompts are sent to that service to design screens.").size(12.0).color(p.weak));
                ui.horizontal(|ui| {
                    ui.label("API key");
                    ui.add(egui::TextEdit::singleline(&mut self.settings.ai_key).password(true).desired_width(240.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Model");
                    ui.add(egui::TextEdit::singleline(&mut self.settings.ai_model).hint_text(crate::ai::DEFAULT_MODEL).desired_width(240.0));
                });
                ui.separator();
                ui.label(RichText::new("Free photos (Pixabay)").strong());
                ui.label(
                    RichText::new("Image layers get a free photo of what they show. Only those few words are sent to Pixabay; photos are kept on this computer. A free key comes from pixabay.com/api/docs once signed in.")
                        .size(12.0)
                        .color(p.weak),
                );
                ui.horizontal(|ui| {
                    ui.label("Pixabay key");
                    ui.add(egui::TextEdit::singleline(&mut self.settings.pixabay_key).password(true).desired_width(240.0));
                });
                // where the key stands, so a refused or missing key is seen at once
                let st = crate::images::status();
                let col = if st.starts_with("Refused") { egui::Color32::from_rgb(0xC0, 0x3A, 0x2B) } else if st.starts_with("Working") { egui::Color32::from_rgb(0x1E, 0x8E, 0x3E) } else { p.weak };
                ui.label(RichText::new(st).size(12.0).color(col));
                ui.hyperlink_to(RichText::new("Get a free key (pixabay.com/api/docs)").size(12.0), "https://pixabay.com/api/docs/");
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Interface");
                    let mut d = self.settings.dark_ui;
                    ui.selectable_value(&mut d, false, "Light");
                    ui.selectable_value(&mut d, true, "Dark");
                    if d != self.settings.dark_ui {
                        self.want.push(Action::ToggleAppDark);
                    }
                });
                ui.label(RichText::new(format!("Designs are saved in {}", storage::data_dir().display())).size(11.0).color(p.weak));
                ui.add_space(6.0);
                if ui.button("Save").clicked() {
                    save = true;
                }
            });
            if save || !open {
                if self.screenshot.is_none() {
                    storage::save_settings(&self.settings);
                }
                self.show_settings = false;
            }
        }

        // command palette
        if self.palette.is_some() {
            self.palette_ui(ctx);
        }

        // prompt history
        if self.history_open && self.view == View::Editor {
            let prompts = self.design().map(|d| d.prompts.clone()).unwrap_or_default();
            let pos = pos2(self.canvas_rect.max.x - 330.0, self.canvas_rect.min.y + 6.0);
            let mut open = true;
            let mut pick: Option<String> = None;
            egui::Window::new("Prompt history").open(&mut open).fixed_pos(pos).collapsible(false).resizable(false).default_width(300.0).show(ctx, |ui| {
                if prompts.is_empty() {
                    ui.label(RichText::new("No prompts yet.").color(p.weak));
                }
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for pr in &prompts {
                        if ui.add(egui::Button::new(RichText::new(pr.as_str()).size(12.0)).frame(false).wrap()).on_hover_text("Use this prompt again").clicked() {
                            pick = Some(pr.clone());
                        }
                        ui.separator();
                    }
                });
            });
            if let Some(pr) = pick {
                self.prompt = pr;
                self.history_open = false;
            }
            if !open {
                self.history_open = false;
            }
        }

        // comment editor
        if let Some(cid) = self.open_comment {
            let c = self.design().and_then(|d| d.comments.iter().find(|c| c.id == cid).cloned());
            match c {
                None => self.open_comment = None,
                Some(mut c) => {
                    let sp = self.canvas_rect.min + self.pan + vec2(c.x, c.y) * self.zoom + vec2(18.0, -10.0);
                    let mut open = true;
                    let mut delete = false;
                    let mut done = false;
                    egui::Window::new("Comment").id(Id::new(("comment", cid))).open(&mut open).fixed_pos(sp).collapsible(false).resizable(false).default_width(240.0).show(ctx, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut c.text).hint_text("Add a comment").desired_rows(3).desired_width(220.0));
                        ui.horizontal(|ui| {
                            if ui.button("Done").clicked() {
                                done = true;
                            }
                            if ui.button("Delete comment").clicked() {
                                delete = true;
                            }
                        });
                    });
                    if let Some(d) = self.design_mut() {
                        if delete {
                            d.comments.retain(|x| x.id != cid);
                        } else if let Some(x) = d.comments.iter_mut().find(|x| x.id == cid) {
                            if x.text != c.text {
                                x.text = c.text;
                            }
                        }
                    }
                    if !open || delete || done {
                        self.open_comment = None;
                    }
                }
            }
        }

        // inline text edit on the canvas
        if let Some((nid, mut text, r)) = self.inline_edit.clone() {
            let mut done = false;
            egui::Area::new(Id::new("inline_edit")).fixed_pos(r.min).order(egui::Order::Foreground).show(ctx, |ui| {
                let te = egui::TextEdit::multiline(&mut text).desired_width(r.width().max(120.0)).desired_rows(1);
                let resp = ui.add(te);
                resp.request_focus();
                if ui.input(|i| (i.key_pressed(Key::Enter) && !i.modifiers.shift) || i.key_pressed(Key::Escape)) {
                    done = true;
                }
                if resp.clicked_elsewhere() {
                    done = true;
                }
            });
            let clean = text.trim_end_matches('\n').to_string();
            if let Some(t) = self.target() {
                if let Some(mut n) = self.read_target(t) {
                    if n.id == nid && n.props.text != clean {
                        n.props.text = clean.clone();
                        self.write_target(t, &n);
                    }
                }
            }
            self.inline_edit = if done { None } else { Some((nid, clean, r)) };
        }

        // toast
        let now = ctx.input(|i| i.time);
        if let Some((msg, until)) = self.toast.clone() {
            if self.export.is_some() {
                // hidden while a picture is being taken
            } else if now > until {
                self.toast = None;
            } else {
                let pos = if self.view == View::Editor {
                    pos2(self.canvas_rect.center().x, self.canvas_rect.max.y - 136.0)
                } else {
                    pos2(ctx.content_rect().center().x, ctx.content_rect().max.y - 60.0)
                };
                egui::Area::new(Id::new("toast")).pivot(Align2::CENTER_BOTTOM).fixed_pos(pos).order(egui::Order::Tooltip).show(ctx, |ui| {
                    egui::Frame::new().fill(p.dark_button).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_max_width(460.0);
                        ui.label(RichText::new(msg).color(p.dark_button_text).size(12.5));
                    });
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
    }

    fn palette_ui(&mut self, ctx: &Context) {
        let p = pal(self.settings.dark_ui);
        let mut q = self.palette.clone().unwrap_or_default();
        let mut items: Vec<(String, Action)> = vec![
            ("New Blank Frame".into(), Action::NewBlankFrame),
            ("Zoom In".into(), Action::ZoomIn),
            ("Zoom Out".into(), Action::ZoomOut),
            ("Fit All Frames".into(), Action::FitAll),
            ("Fit to Screen".into(), Action::FitSelection),
            ("Toggle Canvas Theme Brightness".into(), Action::ToggleCanvasDark),
            ("Toggle Theme Brightness (interface)".into(), Action::ToggleAppDark),
            ("Toggle Left Panel".into(), Action::ToggleLeft),
            ("Toggle Right Panel".into(), Action::ToggleRight),
            ("Toggle Comments".into(), Action::ToggleComments),
            ("Export as PNG".into(), Action::ExportPng(false)),
            ("Export Frames as PNGs".into(), Action::ExportPng(true)),
            ("Copy DSL".into(), Action::CopyDsl),
            ("Copy Theme".into(), Action::CopyTheme),
            ("Undo".into(), Action::Undo),
            ("Redo".into(), Action::Redo),
            ("Settings".into(), Action::OpenSettings),
            ("Go to Home".into(), Action::GoHome),
        ];
        if let Some(d) = self.design() {
            for f in &d.frames {
                items.push((format!("Go to frame: {}", f.name), Action::SelectFrame(f.id)));
            }
            for c in &d.components {
                items.push((format!("Open component: {}", c.name), Action::OpenStudio(c.id)));
            }
        }
        let ql = q.to_lowercase();
        let filtered: Vec<(String, Action)> = items.into_iter().filter(|(l, _)| ql.is_empty() || l.to_lowercase().contains(&ql)).collect();
        let mut chosen: Option<Action> = None;
        let mut close = false;
        let screen = ctx.content_rect();
        egui::Area::new(Id::new("palette")).pivot(Align2::CENTER_TOP).fixed_pos(pos2(screen.center().x, screen.min.y + 90.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(12)
                .inner_margin(10)
                .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(40) })
                .show(ui, |ui| {
                    ui.set_width(480.0);
                    let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text("Search for actions, frames, projects, settings...").desired_width(f32::INFINITY));
                    r.request_focus();
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        chosen = filtered.first().map(|x| x.1.clone());
                    }
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        close = true;
                    }
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for (l, a) in &filtered {
                            if ui.add(egui::Button::new(l.as_str()).frame(false).min_size(vec2(460.0, 24.0))).clicked() {
                                chosen = Some(a.clone());
                            }
                        }
                    });
                });
        });
        if let Some(a) = chosen {
            self.want.push(a);
            close = true;
        }
        self.palette = if close { None } else { Some(q) };
    }
}

#[allow(dead_code)]
pub fn row_item(ui: &mut Ui, ic: Ic, label: &str, selected: bool, p: &crate::app::Palette) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 5, p.accent);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 5, p.hover);
    }
    let tc = if selected { Color32::WHITE } else { p.text };
    let ir = egui::Rect::from_center_size(pos2(rect.min.x + 16.0, rect.center().y), vec2(14.0, 14.0));
    icons::paint(ui.painter(), ir, ic, tc.gamma_multiply(0.8));
    ui.painter().text(pos2(rect.min.x + 30.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(12.5), tc);
    resp
}

pub fn bool_seg(ui: &mut Ui, v: &mut bool) {
    let mut i = if *v { 0 } else { 1 };
    seg(ui, &mut i, &["True", "False"]);
    *v = i == 0;
}

/// Segmented control as in the original: grey track, white selected segment, 30 px high.
pub fn seg(ui: &mut Ui, sel: &mut usize, labels: &[&str]) -> bool {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    let p = crate::app::pal(ui.visuals().dark_mode);
    ui.painter().rect_filled(r, 8, p.track);
    let n = labels.len().max(1) as f32;
    let cw = (r.width() - 4.0) / n;
    let mut changed = false;
    for (i, l) in labels.iter().enumerate() {
        let cell = egui::Rect::from_min_size(pos2(r.min.x + 2.0 + i as f32 * cw, r.min.y + 2.0), vec2(cw, 26.0));
        let resp = ui.interact(cell, ui.id().with(("seg", r.min.x as i32, r.min.y as i32, i)), Sense::click());
        if i == *sel {
            ui.painter().rect_filled(cell, 6, p.field);
            ui.painter().rect_stroke(cell, 6, Stroke::new(1.0, p.field_border), egui::StrokeKind::Inside);
        }
        let c = if i == *sel { p.text } else { p.weak };
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, *l, FontId::proportional(13.0), c);
        if resp.clicked() && *sel != i {
            *sel = i;
            changed = true;
        }
    }
    changed
}

/// A dropdown field as in the original: 30 px, 1 px #E7E8E8 border, radius 8, on the panel
/// colour; text Geist 400 11.5 px 11 px in; Lucide chevron 14 px centred 16 px from the right.
pub fn drop_box(ui: &mut Ui, id: &str, label: &str, w: f32) -> egui::Response {
    let p = crate::app::pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    let resp = ui.interact(r, ui.id().with(("drop", id)), Sense::click());
    let border = if ui.visuals().dark_mode { p.field_border } else { Color32::from_rgb(0xE7, 0xE8, 0xE8) };
    ui.painter().rect_filled(r, 8, if resp.hovered() { p.hover } else { p.panel });
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let tc = if ui.visuals().dark_mode { p.text } else { crate::ui_left::C_TEXT };
    ui.painter().text(pos2(r.min.x + 11.0, r.center().y - 1.0), Align2::LEFT_CENTER, label, icons::ui_font(11.5, 400), tc);
    icons::lucide(ui.painter(), pos2(r.max.x - 16.0, r.center().y), 12.0, "chevron-down", Color32::from_rgb(0xAF, 0xAF, 0xAF));
    resp
}

/// A grey title band across the whole panel, then the content (original, 1:1 capture):
/// 34 px — a #DBDBDC line, 32 px of #F4F4F4, a #DBDBDC line; the first band under the
/// header has no top line (its fill starts right under the header line). Title Geist 500
/// 11.5 px 11 px in; content starts 10 px under the band and ends 10 px above the next.
pub fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    section_with(ui, title, None, add);
}

/// A section band with a small icon at its right (the original's "−" on Fill).
pub fn section_with(ui: &mut Ui, title: &str, right_icon: Option<&str>, add: impl FnOnce(&mut Ui)) {
    let p = crate::app::pal(ui.visuals().dark_mode);
    let first = ui.min_rect().height() < 0.5;
    let full = ui.max_rect();
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let band = egui::Rect::from_min_max(pos2(full.min.x - 10.0, band.min.y), pos2(full.max.x + 10.0, band.max.y));
    let line = if ui.visuals().dark_mode { p.border } else { Color32::from_rgb(0xDB, 0xDB, 0xDC) };
    ui.painter().rect_filled(band, 0, p.band);
    if !first {
        ui.painter().line_segment([pos2(band.min.x, band.min.y + 0.5), pos2(band.max.x, band.min.y + 0.5)], Stroke::new(1.0, line));
    }
    ui.painter().line_segment([pos2(band.min.x, band.max.y - 0.5), pos2(band.max.x, band.max.y - 0.5)], Stroke::new(1.0, line));
    let tc = if ui.visuals().dark_mode { p.text } else { crate::ui_left::C_TEXT };
    let cy = band.center().y - 0.5;
    ui.painter().text(pos2(band.min.x + 10.0, cy), Align2::LEFT_CENTER, title, icons::ui_font(11.5, 500), tc);
    if let Some(ic) = right_icon {
        icons::lucide(ui.painter(), pos2(band.max.x - 16.0, cy), 11.2, ic, Color32::from_rgb(0x75, 0x75, 0x76));
    }
    ui.add_space(10.0);
    add(ui);
    ui.add_space(10.0);
}

/// A field label as in the original: Geist 400 11.5 px, #464646, 14 px high, 6 px above
/// its control.
pub fn field_label(ui: &mut Ui, t: &str) {
    let p = crate::app::pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
    ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, t, icons::ui_font(11.5, 400), p.weak);
    ui.add_space(6.0);
}

#[allow(dead_code)]
fn token_number(ui: &mut Ui, id: &str, v: &mut f32, tokens: &[(&str, f32)], range: std::ops::RangeInclusive<f32>) {
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(v).range(range).speed(0.5));
        let cur = tokens.iter().find(|(_, x)| (*x - *v).abs() < 0.01).map(|(k, _)| *k).unwrap_or("custom");
        egui::ComboBox::from_id_salt(format!("tok_{}", id)).width(80.0).selected_text(cur).show_ui(ui, |ui| {
            for (k, x) in tokens {
                if ui.selectable_label(cur == *k, format!("{}  {:.0}", k, x)).clicked() {
                    *v = *x;
                }
            }
        });
    });
}

#[allow(dead_code)]
fn padding_editor(ui: &mut Ui, pad: &mut [f32; 4]) {
    let id = ui.id().with("pad_mode");
    let guess: u8 = if pad.iter().all(|x| (*x - pad[0]).abs() < 0.01) {
        0
    } else if pad[0] == pad[2] && pad[1] == pad[3] {
        1
    } else {
        2
    };
    let mut mode: u8 = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || guess));
    ui.horizontal(|ui| {
        ui.selectable_value(&mut mode, 0, "All");
        ui.selectable_value(&mut mode, 1, "V / H");
        ui.selectable_value(&mut mode, 2, "Each");
    });
    ui.data_mut(|d| d.insert_temp(id, mode));
    match mode {
        0 => {
            let mut v = pad[0];
            ui.horizontal(|ui| {
                if ui.add(egui::DragValue::new(&mut v).range(0.0..=400.0).prefix("all ")).changed() {
                    *pad = [v; 4];
                }
                egui::ComboBox::from_id_salt(ui.id().with("spchips")).width(70.0).selected_text(theme::spacing_token(v).unwrap_or("token")).show_ui(ui, |ui| {
                    for (k, x) in SPACING {
                        if ui.selectable_label(false, format!("{}  {:.0}", k, x)).clicked() {
                            *pad = [*x; 4];
                        }
                    }
                });
            });
        }
        1 => {
            let (mut vv, mut hh) = (pad[1], pad[0]);
            ui.horizontal(|ui| {
                let a = ui.add(egui::DragValue::new(&mut vv).range(0.0..=400.0).prefix("V ")).changed();
                let b = ui.add(egui::DragValue::new(&mut hh).range(0.0..=400.0).prefix("H ")).changed();
                if a || b {
                    *pad = [hh, vv, hh, vv];
                }
            });
        }
        _ => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut pad[0]).range(0.0..=400.0).prefix("L "));
                ui.add(egui::DragValue::new(&mut pad[1]).range(0.0..=400.0).prefix("T "));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut pad[2]).range(0.0..=400.0).prefix("R "));
                ui.add(egui::DragValue::new(&mut pad[3]).range(0.0..=400.0).prefix("B "));
            });
        }
    }
}

/// Colour token picker with swatches, plus a custom colour button.
#[allow(dead_code)]
fn color_field(ui: &mut Ui, id: &str, value: &mut String, th: &Theme, dark: bool, allow_none: bool) {
    ui.horizontal(|ui| {
        let cur = th.color(value, dark);
        let label = if value.is_empty() { "none".to_string() } else { value.clone() };
        egui::ComboBox::from_id_salt(format!("color_{}", id)).width(150.0).selected_text(RichText::new(label).monospace().size(11.0)).show_ui(ui, |ui| {
            if allow_none && ui.selectable_label(value.is_empty(), "none").clicked() {
                value.clear();
            }
            for tok in COLOR_TOKENS {
                let c = th.color(tok, dark).unwrap_or(Color32::GRAY);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(r, 3, c);
                    if ui.selectable_label(value == tok, RichText::new(*tok).monospace().size(11.0)).clicked() {
                        *value = tok.to_string();
                    }
                });
            }
        });
        let mut c = cur.unwrap_or(Color32::TRANSPARENT);
        if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::OnlyBlend).on_hover_text("Custom colour").changed() {
            *value = to_hex(c);
        }
    });
}


/// Align (0 left, 1 centre, 2 right, 3 top, 4 middle, 5 bottom) or distribute (6 across,
/// 7 down, 8 tidy in a row with the usual gap) a set of frames.
pub fn arrange_frames(fs: &mut [&mut Frame], op: u8) {
    if fs.len() < 2 {
        return;
    }
    let min_x = fs.iter().map(|f| f.x).fold(f32::MAX, f32::min);
    let max_x = fs.iter().map(|f| f.x + f.w).fold(f32::MIN, f32::max);
    let min_y = fs.iter().map(|f| f.y).fold(f32::MAX, f32::min);
    let max_y = fs.iter().map(|f| f.y + f.h).fold(f32::MIN, f32::max);
    match op {
        0 => fs.iter_mut().for_each(|f| f.x = min_x),
        1 => fs.iter_mut().for_each(|f| f.x = ((min_x + max_x) / 2.0 - f.w / 2.0).round()),
        2 => fs.iter_mut().for_each(|f| f.x = max_x - f.w),
        3 => fs.iter_mut().for_each(|f| f.y = min_y),
        4 => fs.iter_mut().for_each(|f| f.y = ((min_y + max_y) / 2.0 - f.h / 2.0).round()),
        5 => fs.iter_mut().for_each(|f| f.y = max_y - f.h),
        6 | 7 => {
            let horiz = op == 6;
            fs.sort_by(|a, b| {
                let (ka, kb) = if horiz { (a.x, b.x) } else { (a.y, b.y) };
                ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal)
            });
            let span = if horiz { max_x - min_x } else { max_y - min_y };
            let sizes: f32 = fs.iter().map(|f| if horiz { f.w } else { f.h }).sum();
            let gap = (span - sizes) / (fs.len() - 1) as f32;
            let mut at = if horiz { min_x } else { min_y };
            for f in fs.iter_mut() {
                if horiz {
                    f.x = at.round();
                    at += f.w + gap;
                } else {
                    f.y = at.round();
                    at += f.h + gap;
                }
            }
        }
        _ => {
            fs.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
            let mut at = min_x;
            for f in fs.iter_mut() {
                f.x = at;
                f.y = min_y;
                at += f.w + FRAME_GAP;
            }
        }
    }
}

/// Little drawings for the alignment / distribution buttons.
fn align_glyph(p: &egui::Painter, c: egui::Pos2, k: u8, col: Color32) {
    let s = Stroke::new(1.5, col);
    let bar = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_filled(egui::Rect::from_min_max(pos2(c.x + x0, c.y + y0), pos2(c.x + x1, c.y + y1)), 1, col);
    };
    match k {
        0 => { p.line_segment([pos2(c.x - 6.0, c.y - 7.0), pos2(c.x - 6.0, c.y + 7.0)], s); bar(-4.0, -5.0, 5.0, -2.0); bar(-4.0, 2.0, 2.0, 5.0); }
        1 => { p.line_segment([pos2(c.x, c.y - 7.0), pos2(c.x, c.y + 7.0)], s); bar(-5.0, -5.0, 5.0, -2.0); bar(-3.0, 2.0, 3.0, 5.0); }
        2 => { p.line_segment([pos2(c.x + 6.0, c.y - 7.0), pos2(c.x + 6.0, c.y + 7.0)], s); bar(-5.0, -5.0, 4.0, -2.0); bar(-2.0, 2.0, 4.0, 5.0); }
        3 => { p.line_segment([pos2(c.x - 7.0, c.y - 6.0), pos2(c.x + 7.0, c.y - 6.0)], s); bar(-5.0, -4.0, -2.0, 5.0); bar(2.0, -4.0, 5.0, 2.0); }
        4 => { p.line_segment([pos2(c.x - 7.0, c.y), pos2(c.x + 7.0, c.y)], s); bar(-5.0, -5.0, -2.0, 5.0); bar(2.0, -3.0, 5.0, 3.0); }
        5 => { p.line_segment([pos2(c.x - 7.0, c.y + 6.0), pos2(c.x + 7.0, c.y + 6.0)], s); bar(-5.0, -5.0, -2.0, 4.0); bar(2.0, -2.0, 5.0, 4.0); }
        6 => { p.line_segment([pos2(c.x - 6.0, c.y - 6.0), pos2(c.x - 6.0, c.y + 6.0)], s); p.line_segment([pos2(c.x + 6.0, c.y - 6.0), pos2(c.x + 6.0, c.y + 6.0)], s); bar(-1.5, -4.0, 1.5, 4.0); }
        7 => { p.line_segment([pos2(c.x - 6.0, c.y - 6.0), pos2(c.x + 6.0, c.y - 6.0)], s); p.line_segment([pos2(c.x - 6.0, c.y + 6.0), pos2(c.x + 6.0, c.y + 6.0)], s); bar(-4.0, -1.5, 4.0, 1.5); }
        _ => { for (dx, dy) in [(-5.0, -5.0), (1.0, -5.0), (-5.0, 1.0), (1.0, 1.0)] { bar(dx, dy, dx + 4.0, dy + 4.0); } }
    }
}


/// The Export section's buttons as in the original: 32 px, #EFEFEF, radius 6, 16 px under the
/// band; icon + label (Geist 400 11.5, #464646) centred; a description under each (Geist 400
/// 10.5 px, 15 px lines, 7 px in) 4 px below, and 12 px to the next button.
fn export_buttons(ui: &mut Ui, w: f32, want: &mut Vec<Action>, items: &[(&str, &str, &str, Action)]) {
    let p = pal(ui.visuals().dark_mode);
    ui.add_space(6.0);
    for (i, (ic, label, desc, action)) in items.iter().enumerate() {
        if i > 0 {
            ui.add_space(12.0);
        }
        let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
        ui.painter().rect_filled(r, 6, if resp.hovered() { p.border } else { p.track });
        let g = ui.painter().layout_no_wrap(label.to_string(), icons::ui_font(11.5, 400), p.weak);
        let total = 13.0 + 6.0 + g.size().x;
        let x0 = r.center().x - total / 2.0;
        icons::lucide(ui.painter(), pos2(x0 + 6.5, r.center().y), 13.0, ic, p.weak);
        ui.painter().galley(pos2(x0 + 19.0, r.center().y - g.size().y / 2.0), g, p.weak);
        if resp.clicked() {
            want.push(action.clone());
        }
        ui.add_space(4.0);
        let job = {
            let mut j = egui::text::LayoutJob::single_section(
                desc.to_string(),
                egui::TextFormat { font_id: icons::ui_font(10.5, 400), color: p.weak, line_height: Some(15.0), ..Default::default() },
            );
            j.wrap.max_width = w - 12.0;
            j
        };
        let gal = ui.painter().layout_job(job);
        let (dr, _) = ui.allocate_exact_size(vec2(w, gal.size().y), Sense::hover());
        ui.painter().galley(dr.min + vec2(6.0, 0.0), gal, p.weak);
    }
}


// ============================================================ the original's panel widgets
// Sizes and colours measured on 1:1 captures of the original (shots/original/panels).

const FF_BORDER: Color32 = Color32::from_rgb(0xE1, 0xE2, 0xE2);
const FF_TEXT: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0E);
const FF_HINT: Color32 = Color32::from_rgb(0xAB, 0xAB, 0xAB);
const FF_PREFIX: Color32 = Color32::from_rgb(0x9D, 0x9D, 0x9D);
const FF_ICON: Color32 = Color32::from_rgb(0x69, 0x69, 0x6A);

fn ff_colors(ui: &Ui) -> (Color32, Color32, Color32) {
    let p = pal(ui.visuals().dark_mode);
    if ui.visuals().dark_mode {
        (p.field_border, p.text, p.faint)
    } else {
        (FF_BORDER, FF_TEXT, FF_HINT)
    }
}

/// A node-panel section: the same band as `section`, with 18 px under its content.
pub fn node_section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    section_with(ui, title, None, |ui| {
        add(ui);
        ui.add_space(8.0);
    });
}

/// Content under a band opened with "+": 10 px above and 18 px below.
fn ff_pad(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    add(ui);
    ui.add_space(18.0);
}

/// A band without content: "Fill +", "Border +", "Shadow +"; returns true when its +/− is clicked.
fn band_toggle(ui: &mut Ui, title: &str, open: bool, tip: &str) -> bool {
    let p = pal(ui.visuals().dark_mode);
    let first = ui.min_rect().height() < 0.5;
    let full = ui.max_rect();
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let band = egui::Rect::from_min_max(pos2(full.min.x - 10.0, band.min.y), pos2(full.max.x + 10.0, band.max.y));
    let line = if ui.visuals().dark_mode { p.border } else { Color32::from_rgb(0xDB, 0xDB, 0xDC) };
    ui.painter().rect_filled(band, 0, p.band);
    if !first {
        ui.painter().line_segment([pos2(band.min.x, band.min.y + 0.5), pos2(band.max.x, band.min.y + 0.5)], Stroke::new(1.0, line));
    }
    ui.painter().line_segment([pos2(band.min.x, band.max.y - 0.5), pos2(band.max.x, band.max.y - 0.5)], Stroke::new(1.0, line));
    let (_, tc, _) = ff_colors(ui);
    let cy = band.center().y - 0.5;
    ui.painter().text(pos2(band.min.x + 10.0, cy), Align2::LEFT_CENTER, title, icons::ui_font(11.5, 500), tc);
    let br = egui::Rect::from_center_size(pos2(band.max.x - 16.0, cy), vec2(22.0, 22.0));
    let resp = ui.interact(br, ui.id().with(("band", title)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(br, 5, p.hover);
    }
    icons::lucide(ui.painter(), br.center(), 11.2, if open { "minus" } else { "plus" }, Color32::from_rgb(0x75, 0x75, 0x76));
    resp.on_hover_text(if open { "Remove" } else { tip }).clicked()
}

pub enum LabelExtra {
    Dot,
    Icon(&'static str),
}

/// A field label (Geist 400 11.5 px, #464646, 14 px high, 6 px above its control), with an
/// optional dot or icon at the right (the original's "Dimensions ●", "Padding ☰").
fn ff_label(ui: &mut Ui, t: &str, extra: Option<LabelExtra>) {
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
    ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, t, icons::ui_font(11.5, 400), p.weak);
    match extra {
        Some(LabelExtra::Dot) => {
            ui.painter().circle_filled(pos2(r.max.x - 4.0, r.center().y), 4.0, Color32::from_rgb(0x46, 0x46, 0x46));
        }
        Some(LabelExtra::Icon(name)) => {
            icons::lucide(ui.painter(), pos2(r.max.x - 10.5, r.center().y + 1.0), 13.0, name, Color32::from_rgb(0xA5, 0xA5, 0xA5));
            // a label with an icon stands 2 px further from its control
            ui.add_space(2.0);
        }
        None => {}
    }
    ui.add_space(6.0);
}

fn ff_label_w(ui: &mut Ui, t: &str, w: f32) {
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
    ui.painter().text(pos2(r.min.x, r.min.y + 7.0), Align2::LEFT_CENTER, t, icons::ui_font(11.5, 400), p.weak);
}

/// The outlined 30 px button ("Create Component"): border #D7D8D8, radius 8, centred label.
fn ff_button(ui: &mut Ui, label: &str, w: f32) -> egui::Response {
    let p = pal(ui.visuals().dark_mode);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let r = r.shrink2(vec2(2.0, 0.0));
    ui.painter().rect_filled(r, 8, if resp.hovered() { p.hover } else { p.panel });
    let border = if ui.visuals().dark_mode { p.field_border } else { Color32::from_rgb(0xD7, 0xD8, 0xD8) };
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let (_, tc, _) = ff_colors(ui);
    ui.painter().text(r.center() - vec2(0.0, 1.0), Align2::CENTER_CENTER, label, icons::ui_font(11.5, 400), tc);
    resp
}

/// A 30 px dropdown: #E1E2E2 border, radius 8, text 11 px in (placeholder #ABABAB), optional
/// grey prefix ("W", "H") or a 3×3 dot grid before the text, chevron at the right.
fn ff_dropdown(ui: &mut Ui, id: &str, text: &str, placeholder: bool, prefix: Option<&str>, grid: bool, w: f32) -> egui::Response {
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    let resp = ui.interact(r, ui.id().with(("ffdrop", id)), Sense::click());
    let (border, tc, hint) = ff_colors(ui);
    ui.painter().rect_filled(r, 8, if resp.hovered() { p.hover } else { p.panel });
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let mut x = r.min.x + 11.0;
    if let Some(pre) = prefix {
        ui.painter().text(pos2(x, r.center().y - 1.0), Align2::LEFT_CENTER, pre, icons::ui_font(10.5, 400), FF_PREFIX);
        x += 17.0;
    }
    if grid {
        for gy in 0..3 {
            for gx in 0..3 {
                ui.painter().circle_filled(pos2(r.min.x + 9.0 + gx as f32 * 6.0, r.center().y - 6.0 + gy as f32 * 6.0), 1.3, Color32::from_rgb(0xE0, 0xE0, 0xE0));
            }
        }
        x = r.min.x + 32.0;
    }
    ui.painter().text(pos2(x, r.center().y - 1.0), Align2::LEFT_CENTER, text, icons::ui_font(11.5, 400), if placeholder { hint } else { tc });
    icons::lucide(ui.painter(), pos2(r.max.x - 16.0, r.center().y), 12.0, "chevron-down", Color32::from_rgb(0x8E, 0x8E, 0x90));
    resp
}

/// A bordered text box (Content: 80 px; a single line: 30 px). Returns true when edited.
fn ff_text_area(ui: &mut Ui, id: &str, value: &mut String, w: f32, h: f32) -> bool {
    let (border, tc, _) = ff_colors(ui);
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    ui.painter().rect_filled(r, 8, p.panel);
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let inner = r.shrink2(vec2(9.0, 7.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    let edit = egui::TextEdit::multiline(value)
        .id(ui.id().with(("ffarea", id)))
        .frame(false)
        .font(icons::ui_font(11.5, 400))
        .text_color(tc)
        .desired_width(inner.width())
        .desired_rows(((h - 14.0) / 15.0).max(1.0) as usize)
        .margin(vec2(0.0, 0.0));
    child.add(edit).changed()
}

/// A 30 px number box: value or a grey "-" when 0, an optional unit, an optional icon at the
/// right (#69696A). Returns true when changed.
#[allow(clippy::too_many_arguments)]
fn ff_num_field(ui: &mut Ui, id: &str, v: &mut f32, icon: Option<&str>, unit: &str, w: f32, min: f32, max: f32) -> bool {
    let (border, tc, hint) = ff_colors(ui);
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    ui.painter().rect_filled(r, 8, p.panel);
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let key = ui.id().with(("ffnum", id));
    // typography boxes show a grey "-" when unset; sliders' boxes show their value ("0")
    let dash = icon.is_none() && unit.is_empty();
    let mut text: String = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| if *v == 0.0 && dash { String::new() } else { trim_num(*v) });
    let right_pad = if icon.is_some() { 30.0 } else if !unit.is_empty() { 26.0 } else { 10.0 };
    let inner = egui::Rect::from_min_max(pos2(r.min.x + 9.0, r.min.y + 1.0), pos2(r.max.x - right_pad, r.max.y - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add(
        egui::TextEdit::singleline(&mut text)
            .id(key.with("edit"))
            .frame(false)
            .font(icons::ui_font(11.5, 400))
            .text_color(if *v == 0.0 || icon.is_some() { hint } else { tc })
            .hint_text(RichText::new("-").color(hint).font(icons::ui_font(11.5, 400)))
            .desired_width(inner.width())
            .margin(vec2(0.0, 0.0)),
    );
    let mut changed = false;
    if resp.changed() {
        let parsed = text.trim().replace(',', ".").parse::<f32>().unwrap_or(0.0).clamp(min, max);
        if parsed != *v {
            *v = parsed;
            changed = true;
        }
    }
    if resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(key, text));
    } else {
        ui.data_mut(|d| d.remove::<String>(key));
    }
    if !unit.is_empty() {
        ui.painter().text(pos2(r.max.x - 12.0, r.center().y - 1.0), Align2::RIGHT_CENTER, unit, icons::ui_font(10.5, 400), FF_PREFIX);
    }
    if let Some(name) = icon {
        icons::lucide(ui.painter(), pos2(r.max.x - 16.0, r.center().y), 13.0, name, FF_ICON);
    }
    changed
}

fn trim_num(v: f32) -> String {
    if (v - v.round()).abs() < 0.001 {
        format!("{:.0}", v)
    } else {
        format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// The original's slider: 6 px #E1E2E2 track, the filled part #2E2E30, a 16 px knob (light
/// #F4F4F4 with a 2 px #464646 ring).
fn ff_slider(ui: &mut Ui, v: &mut f32, min: f32, max: f32, w: f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click_and_drag());
    let x0 = r.min.x + 8.0;
    let x1 = r.max.x - 8.0;
    let mut changed = false;
    if let Some(pp) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            let t = ((pp.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            let nv = (min + t * (max - min)).round();
            if nv != *v {
                *v = nv;
                changed = true;
            }
        }
    }
    let t = ((*v - min) / (max - min)).clamp(0.0, 1.0);
    let kx = x0 + (x1 - x0) * t;
    let y = r.center().y;
    let track = egui::Rect::from_min_max(pos2(r.min.x + 1.0, y - 3.0), pos2(r.max.x, y + 3.0));
    ui.painter().rect_filled(track, 3, FF_BORDER);
    if t > 0.0 {
        ui.painter().rect_filled(egui::Rect::from_min_max(track.min, pos2(kx, track.max.y)), 3, Color32::from_rgb(0x2E, 0x2E, 0x30));
    }
    ui.painter().circle_filled(pos2(kx, y), 7.0, Color32::from_rgb(0xF4, 0xF4, 0xF4));
    ui.painter().circle_stroke(pos2(kx, y), 7.0, Stroke::new(2.0, Color32::from_rgb(0x46, 0x46, 0x46)));
    changed
}

/// Slider (x 0..145) + 96 px number box with an icon (Padding, Margin), all four sides at
/// once; a box with different sides shows the left one.
fn ff_slider_field(ui: &mut Ui, id: &str, sides: &mut [f32; 4], min: f32, max: f32, w: f32) -> bool {
    let mut v = sides[0];
    let mut changed = false;
    ui.horizontal(|ui| {
        let fw = 96.0;
        changed |= ff_slider(ui, &mut v, min, max, w - fw - 9.0);
        ui.add_space(9.0);
        changed |= ff_num_field(ui, id, &mut v, Some("circle-dot"), "", fw, min, max);
    });
    if changed {
        *sides = [v; 4];
    }
    changed
}

/// Slider + number box with a unit (Opacity "%", Corner Radius).
fn ff_slider_num(ui: &mut Ui, id: &str, v: &mut f32, min: f32, max: f32, unit: &str, w: f32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let fw = 96.0;
        changed |= ff_slider(ui, v, min, max, w - fw - 9.0);
        ui.add_space(9.0);
        let icon = if unit.is_empty() { Some("circle-dot") } else { None };
        changed |= ff_num_field(ui, id, v, icon, unit, fw, min, max);
    });
    changed
}

/// A 30 px bordered box with a checkbox and a grey label ("Clip", "Scroll"...).
fn ff_check(ui: &mut Ui, label: &str, v: &mut bool, w: f32) -> bool {
    let (border, tc, hint) = ff_colors(ui);
    let p = pal(ui.visuals().dark_mode);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    ui.painter().rect_filled(r, 8, if resp.hovered() { p.hover } else { p.panel });
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let b = egui::Rect::from_center_size(pos2(r.min.x + 15.5, r.center().y), vec2(11.0, 11.0));
    if *v {
        ui.painter().rect_filled(b, 2, tc);
        icons::lucide(ui.painter(), b.center(), 9.0, "check", Color32::WHITE);
    } else {
        ui.painter().rect_stroke(b, 2, Stroke::new(1.0, Color32::from_rgb(0xB7, 0xB7, 0xB7)), egui::StrokeKind::Inside);
    }
    ui.painter().text(pos2(r.min.x + 27.0, r.center().y - 1.0), Align2::LEFT_CENTER, label, icons::ui_font(11.5, 400), if *v { tc } else { hint });
    if resp.clicked() {
        *v = !*v;
        return true;
    }
    false
}

/// Segmented control with Lucide icons (Font Style, Text Align, Gap mode).
fn ff_seg_icons(ui: &mut Ui, id: &str, sel: &mut usize, names: &[&str], w: f32) -> bool {
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    ui.painter().rect_filled(r, 8, p.track);
    let cw = (r.width() - 4.0) / names.len() as f32;
    let (_, tc, _) = ff_colors(ui);
    let mut changed = false;
    for (i, name) in names.iter().enumerate() {
        let cell = egui::Rect::from_min_size(pos2(r.min.x + 2.0 + cw * i as f32, r.min.y + 2.0), vec2(cw, 26.0));
        let resp = ui.interact(cell, ui.id().with(("ffseg", id, i)), Sense::click());
        if *sel == i && names.len() <= 2 && id != "fstyle" {
            ui.painter().rect_filled(cell, 6, p.field);
        }
        icons::lucide(ui.painter(), cell.center(), 13.0, name, tc);
        if resp.clicked() && *sel != i {
            *sel = i;
            changed = true;
        }
    }
    changed
}

/// The colour field: 18 px swatch, Geist Mono token name, opacity %, × to clear; a click
/// lists the theme's colour tokens.
fn ff_color(ui: &mut Ui, id: &str, value: &mut String, th: &Theme, dark: bool, w: f32) {
    let (border, tc, _) = ff_colors(ui);
    let p = pal(ui.visuals().dark_mode);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    ui.painter().rect_filled(r, 8, p.panel);
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let sw = egui::Rect::from_min_size(pos2(r.min.x + 6.0, r.center().y - 9.0), vec2(18.0, 18.0));
    let c = th.color(value, dark).unwrap_or(Color32::TRANSPARENT);
    ui.painter().rect_filled(sw, 4, c);
    ui.painter().rect_stroke(sw, 4, Stroke::new(1.0, Color32::from_rgb(0xD6, 0xD6, 0xDF)), egui::StrokeKind::Inside);
    let name = if value.is_empty() { "Select...".to_string() } else { value.split('/').next().unwrap_or("").to_string() };
    ui.painter().text(pos2(sw.max.x + 8.0, r.center().y), Align2::LEFT_CENTER, &name, FontId::monospace(11.0), tc);
    let pct = value.split_once('/').map(|(_, p)| format!("{}%", p)).unwrap_or_else(|| "100%".into());
    ui.painter().text(pos2(r.max.x - 32.0, r.center().y), Align2::RIGHT_CENTER, pct, icons::ui_font(10.5, 400), Color32::from_rgb(0xAE, 0xAE, 0xAE));
    let xr = egui::Rect::from_center_size(pos2(r.max.x - 16.0, r.center().y), vec2(16.0, 16.0));
    let xresp = ui.interact(xr, ui.id().with(("ffcolx", id)), Sense::click());
    icons::lucide(ui.painter(), xr.center(), 13.0, "x", Color32::from_rgb(0x5A, 0x5A, 0x5B));
    if xresp.clicked() {
        value.clear();
        return;
    }
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(220.0);
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for tok in COLOR_TOKENS {
                let col = th.color(tok, dark).unwrap_or(Color32::TRANSPARENT);
                ui.horizontal(|ui| {
                    let (sr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(sr, 3, col);
                    if ui.selectable_label(value == tok, RichText::new(*tok).monospace().size(11.0)).clicked() {
                        *value = tok.to_string();
                        ui.close();
                    }
                });
            }
            ui.separator();
            let mut cc = c;
            if egui::color_picker::color_edit_button_srgba(ui, &mut cc, egui::color_picker::Alpha::OnlyBlend).on_hover_text("Custom colour").changed() {
                *value = to_hex(cc);
            }
        });
    });
}

const ALIGN_9: [(f32, f32); 9] = [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)];

fn align_name(x: f32, y: f32) -> &'static str {
    let i = ALIGN_9.iter().position(|(ax, ay)| (ax - x).abs() < 0.01 && (ay - y).abs() < 0.01).unwrap_or(0);
    ["Top Left", "Top Center", "Top Right", "Center Left", "Center", "Center Right", "Bottom Left", "Bottom Center", "Bottom Right"][i]
}

/// The original's alignment box (66 px): 3×3 cells, dots where nothing sits and indigo bars
/// for where the children go. Rows/columns set main/cross alignment; boxes set the child's.
fn align_box(ui: &mut Ui, n: &mut Node, w: f32) {
    let p = pal(ui.visuals().dark_mode);
    let (border, _, _) = ff_colors(ui);
    let (r, _) = ui.allocate_exact_size(vec2(w, 66.0), Sense::hover());
    ui.painter().rect_filled(r, 8, p.panel);
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let horiz = n.kind == Kind::Row || n.kind == Kind::Wrap;
    let flex = matches!(n.kind, Kind::Row | Kind::Column | Kind::Wrap);
    let idx = |v: f32| ((v + 1.0).round() as usize).min(2);
    let (cur_x, cur_y) = if flex {
        let main = match n.props.main_align {
            MainAlign::Start => 0,
            MainAlign::Center => 1,
            MainAlign::End => 2,
            _ => 0,
        };
        let cross = match n.props.cross_align {
            CrossAlign::Center => 1,
            CrossAlign::End => 2,
            _ => 0,
        };
        if horiz { (main, cross) } else { (cross, main) }
    } else {
        (idx(n.props.align_x), idx(n.props.align_y))
    };
    let cw = r.width() / 3.0;
    let ch = r.height() / 3.0;
    let accent = Color32::from_rgb(0x44, 0x49, 0xC5);
    for gy in 0..3 {
        for gx in 0..3 {
            let cell = egui::Rect::from_min_size(pos2(r.min.x + cw * gx as f32, r.min.y + ch * gy as f32), vec2(cw, ch));
            let resp = ui.interact(cell, ui.id().with(("align9", gx, gy)), Sense::click());
            let on = if flex { if horiz { gy == cur_y } else { gx == cur_x } } else { gx == cur_x && gy == cur_y };
            if on {
                let c = cell.center();
                if horiz || !flex {
                    ui.painter().line_segment([c - vec2(8.0, 0.0), c + vec2(8.0, 0.0)], Stroke::new(1.5, accent));
                } else {
                    ui.painter().line_segment([c - vec2(0.0, 6.0), c + vec2(0.0, 6.0)], Stroke::new(1.5, accent));
                }
            } else {
                ui.painter().circle_filled(cell.center(), 1.5, Color32::from_rgb(0xA0, 0xA0, 0xA0));
            }
            if resp.clicked() {
                if flex {
                    let (main, cross) = if horiz { (gx, gy) } else { (gy, gx) };
                    n.props.main_align = [MainAlign::Start, MainAlign::Center, MainAlign::End][main];
                    if n.props.cross_align != CrossAlign::Stretch {
                        n.props.cross_align = [CrossAlign::Start, CrossAlign::Center, CrossAlign::End][cross];
                    }
                } else {
                    n.props.align_x = gx as f32 - 1.0;
                    n.props.align_y = gy as f32 - 1.0;
                }
            }
        }
    }
}

const WEIGHTS: [(f32, &str); 9] = [(100.0, "Thin"), (200.0, "Extra Light"), (300.0, "Light"), (400.0, "Regular"), (500.0, "Medium"), (600.0, "Semi Bold"), (700.0, "Bold"), (800.0, "Extra Bold"), (900.0, "Black")];

fn weight_name(v: f32) -> Option<&'static str> {
    WEIGHTS.iter().find(|(w, _)| (*w - v).abs() < 1.0).map(|(_, l)| *l)
}

fn title_case(s: &str) -> String {
    s.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
