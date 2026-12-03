use fullapp_i18n::t;
use egui::{pos2, vec2, Align2, Color32, Context, Id, Key, RichText, Sense, Stroke, Ui};
use fullapp_theme::{color, Role};

use crate::design::app::{Action, App, View};
use fullapp_ui as kit;
use crate::design::icons;
use crate::design::model::*;
use crate::design::render::ICONS;
use crate::design::storage;
use crate::design::theme::{self, to_hex, Theme, COLOR_TOKENS, SHADOWS, SPACING, TEXT_STYLES};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    FrameNode(u64, u64),
    CompBase(u64, u64),
    CompOverride(u64, usize, usize, u64),
}

fn small(ui: &mut Ui, t: &str, c: Color32) {
    ui.label(RichText::new(t).size(kit::SMALL_SIZE).color(c));
}

impl App {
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
                if let Some(pid) = root.parent_of(node_id) {
                    if pid == root.id {
                        return;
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

    pub fn insert_popup(&mut self, button: &egui::Response, snap: &Design) {
        egui::Popup::menu(button).show(|ui| {
            ui.set_min_width(220.0);
            kit::search_box(ui, &mut self.insert_query, &t!("design-search-node-or-component"));
            let q = self.insert_query.to_lowercase();
            ui.label(RichText::new(&t!("design-standard-components")).small().weak());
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
                    ui.label(RichText::new(&t!("design-project-components")).small().weak());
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
        let dark_ui = self.settings.dark_ui;
        let Some(comp) = snap.component(cid) else { return };
        ui.spacing_mut().item_spacing.y = 6.0;
        kit::heading(ui, &comp.name);
        let back = (icons::lucide_char("arrow-left"), egui::FontFamily::Name("design:lucide".into()));
        if kit::outline_button(ui, Some(back), &t!("design-back-to-main-canvas")).clicked() {
            self.want.push(Action::BackToCanvas);
        }
        kit::separator(ui);
        kit::field_label(ui, &t!("design-currently-editing"));
        let current = match self.editing {
            Some((ai, oi)) => comp
                .axes
                .get(ai)
                .map(|a| format!("{}: {}", a.name, a.options.get(oi).cloned().unwrap_or_default()))
                .unwrap_or_else(|| t!("design-base")),
            None => t!("design-base"),
        };
        kit::dropdown(ui, &current, |ui| {
            if comp.axes.is_empty() {
                ui.label(&t!("design-no-variants-yet"));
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
        small(ui, &t!("design-edits-on-a-default-option-change"), color(&dark_ui, Role::TextMuted));
    }

    pub fn layer_menu(&mut self, ui: &mut Ui) {
        ui.set_min_width(180.0);
        for (label, a) in [
            (&t!("design-duplicate-short-shortcut"), Action::Duplicate),
            (&t!("delete"), Action::Delete),
            (&t!("design-wrap-in-row"), Action::WrapIn(Kind::Row)),
            (&t!("design-wrap-in-column"), Action::WrapIn(Kind::Column)),
            (&t!("design-move-up"), Action::MoveSibling(-1)),
            (&t!("design-move-down"), Action::MoveSibling(1)),
            (&t!("design-copy-node-dsl"), Action::CopyDsl),
        ] {
            if ui.button(label).clicked() {
                self.want.push(a);
                ui.close();
            }
        }
        if self.studio.is_none() && ui.button(&t!("design-create-component")).clicked() {
            self.want.push(Action::CreateComponent);
            ui.close();
        }
    }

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

        if ff_button(ui, &t!("design-create-component"), w).clicked() && !is_root {
            self.want.push(Action::CreateComponent);
        }
        node_section(ui, &t!("design-positioning"), |ui| {
            ff_label(ui, &t!("design-align"), None);
            let parent_align = self.current_root().and_then(|r| r.parent_of(n.id)).and_then(|pid| self.current_root().and_then(|r| r.find(pid))).filter(|pn| matches!(pn.kind, Kind::Container | Kind::Stack)).map(|pn| (pn.id, pn.props.align_x, pn.props.align_y));
            let label = parent_align.map(|(_, x, y)| align_name(x, y));
            let resp = ff_dropdown(ui, "align", label.as_deref().unwrap_or(&t!("design-select-alignment")), label.is_none(), None, true, w);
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
            node_section(ui, &t!("design-content"), |ui| {
                ff_text_area(ui, "content", &mut n.props.text, w, 80.0);
            });
        }
        node_section(ui, &t!("design-layout"), |ui| {
            let any_fixed = matches!(n.props.width, Size::Fixed(_)) || matches!(n.props.height, Size::Fixed(_));
            let _ = any_fixed;
            ff_label(ui, &t!("design-dimensions"), Some(LabelExtra::Dot));
            ui.horizontal(|ui| {
                let half = (w - 8.0) / 2.0;
                for (is_w, prefix) in [(true, "W"), (false, "H")] {
                    let cur = if is_w { n.props.width } else { n.props.height };
                    let text = match cur {
                        Size::Fixed(v) => format!("{:.0}", v),
                        other => size_label(other.label()),
                    };
                    let resp = ff_dropdown(ui, prefix, &text, false, Some(prefix), false, half);
                    egui::Popup::menu(&resp).show(|ui| {
                        for c in ["Hug", "Fill", "Fixed"] {
                            if ui.selectable_label(cur.label() == c, size_label(c)).clicked() {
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
            if flex || boxy {
                let half = (w - 8.0) / 2.0;
                ui.horizontal(|ui| {
                    ff_label_w(ui, &t!("design-alignment"), half);
                    ui.add_space(8.0);
                    if flex {
                        ff_label_w(ui, &t!("design-gap"), half);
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
            }
            let options = |ui: &mut Ui, n: &mut Node| {
                ff_label(ui, &t!("design-options"), None);
                if flex {
                    let half = (w - 8.0) / 2.0;
                    ui.horizontal(|ui| {
                        ff_check(ui, &t!("design-clipped"), &mut n.props.clip, half);
                        ui.add_space(8.0);
                        ff_check(ui, &t!("design-scroll"), &mut n.props.scroll, half);
                    });
                    ui.add_space(6.0);
                    let mut stretch = n.props.cross_align == CrossAlign::Stretch;
                    if ff_check(ui, &t!("design-stretch-cross-axis"), &mut stretch, w) {
                        n.props.cross_align = if stretch { CrossAlign::Stretch } else { CrossAlign::Start };
                    }
                } else {
                    ff_check(ui, &t!("design-clip"), &mut n.props.clip, w);
                }
            };
            if flex {
                options(ui, &mut n);
            }
            ff_label(ui, &t!("design-padding"), Some(LabelExtra::Icon("stretch-horizontal")));
            ff_slider_field(ui, "pad", &mut n.props.padding, 0.0, 100.0, w);
            ff_label(ui, &t!("design-margin"), Some(LabelExtra::Icon("stretch-horizontal")));
            ff_slider_field(ui, "margin", &mut n.props.margin, 0.0, 100.0, w);
            if !flex {
                options(ui, &mut n);
            }
        });
        if kind == Kind::Text || kind == Kind::Button || kind == Kind::Chip || kind == Kind::Badge {
            node_section(ui, &t!("design-typography"), |ui| {
                ff_label(ui, &t!("design-style"), None);
                let resp = ff_dropdown(ui, "style", &title_case(&n.props.text_style), false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for st in TEXT_STYLES {
                        if ui.selectable_label(n.props.text_style == *st, title_case(st)).clicked() {
                            n.props.text_style = st.to_string();
                            ui.close();
                        }
                    }
                });
                ff_label(ui, &t!("design-font"), None);
                let resp = ff_dropdown(ui, "font", &title_case(&n.props.font), false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for f in ["primary", "secondary"] {
                        if ui.selectable_label(n.props.font == f, title_case(f)).clicked() {
                            n.props.font = f.to_string();
                            ui.close();
                        }
                    }
                });
                ff_label(ui, &t!("design-font-size"), None);
                ff_num_field(ui, "fsize", &mut n.props.font_size, None, "", w, 0.0, 400.0);
                ff_label(ui, &t!("design-font-weight"), None);
                let wname = weight_name(n.props.weight);
                let resp = ff_dropdown(ui, "fweight", wname.as_deref().unwrap_or(&t!("design-select")), wname.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (v, l) in WEIGHTS {
                        if ui.selectable_label(n.props.weight == v, crate::design::tr(l)).clicked() {
                            n.props.weight = v;
                            ui.close();
                        }
                    }
                });
                ff_label(ui, &t!("design-font-style"), None);
                let mut it = if n.props.italic { 1 } else { 0 };
                if ff_seg_icons(ui, "fstyle", &mut it, &["type", "italic"], w) {
                    n.props.italic = it == 1;
                }
                ff_label(ui, &t!("design-line-height"), None);
                ff_num_field(ui, "lh", &mut n.props.line_height, None, "", w, 0.0, 4.0);
                ff_label(ui, &t!("design-text-align"), None);
                let mut ta = match n.props.text_align {
                    TextAlign::Left => 0,
                    TextAlign::Center => 1,
                    TextAlign::Right => 2,
                    TextAlign::Justify => 3,
                };
                if ff_seg_icons(ui, "talign", &mut ta, &["text-align-start", "text-align-center", "text-align-end", "text-align-justify"], w) {
                    n.props.text_align = [TextAlign::Left, TextAlign::Center, TextAlign::Right, TextAlign::Justify][ta];
                }
                ff_label(ui, &t!("design-max-lines"), None);
                let mut ml = n.props.max_lines as f32;
                if ff_num_field(ui, "maxl", &mut ml, None, "", w, 0.0, 99.0) {
                    n.props.max_lines = ml.round() as u32;
                }
                ff_label(ui, &t!("design-overflow"), None);
                let ov = match n.props.overflow.as_str() {
                    "clip" => Some(&t!("design-clip")),
                    "ellipsis" => Some(&t!("design-ellipsis")),
                    "fade" => Some(&t!("design-fade")),
                    _ => None,
                };
                let resp = ff_dropdown(ui, "overflow", ov.unwrap_or(&t!("design-select")), ov.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (v, l) in [("clip", &t!("design-clip")), ("ellipsis", &t!("design-ellipsis")), ("fade", &t!("design-fade"))] {
                        if ui.selectable_label(n.props.overflow == v, l).clicked() {
                            n.props.overflow = v.to_string();
                            ui.close();
                        }
                    }
                });
                ff_label(ui, &t!("design-color"), None);
                ff_color(ui, "tcolor", &mut n.props.color, th, dark, w);
                ff_label(ui, &t!("design-decoration"), None);
                let dec = if n.props.underline { Some(&t!("design-underline")) } else if n.props.strike { Some(&t!("design-line-through")) } else { None };
                let resp = ff_dropdown(ui, "deco", dec.unwrap_or(&t!("design-select")), dec.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (i, l) in [&t!("design-none"), &t!("design-underline"), &t!("design-line-through")].iter().enumerate() {
                        if ui.selectable_label(false, *l).clicked() {
                            n.props.underline = i == 1;
                            n.props.strike = i == 2;
                            ui.close();
                        }
                    }
                });
                ff_label(ui, &t!("design-weight"), None);
                let resp = ff_dropdown(ui, "weight2", wname.as_deref().unwrap_or(&t!("design-select-weight")), wname.is_none(), None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    for (v, l) in WEIGHTS {
                        if ui.selectable_label(n.props.weight == v, crate::design::tr(l)).clicked() {
                            n.props.weight = v;
                            ui.close();
                        }
                    }
                });
            });
        }
        if kind == Kind::Icon {
            node_section(ui, &t!("design-icon"), |ui| {
                ff_label(ui, &t!("design-name"), None);
                let resp = ff_dropdown(ui, "iname", &n.props.icon, false, None, false, w);
                egui::Popup::menu(&resp).show(|ui| {
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        let current = n.props.icon.trim_end_matches("_rounded").to_string();
                        for (name, _) in crate::design::render::MATERIAL_ICONS.iter().chain(ICONS.iter()) {
                            if ui.selectable_label(current == *name, *name).clicked() {
                                n.props.icon = name.to_string();
                                ui.close();
                            }
                        }
                    });
                });
                ff_label(ui, &t!("design-size"), None);
                ff_num_field(ui, "isize", &mut n.props.font_size, None, "", w, 0.0, 400.0);
                ff_label(ui, &t!("design-color"), None);
                ff_color(ui, "icolor", &mut n.props.color, th, dark, w);
            });
        }
        if matches!(kind, Kind::LineChart | Kind::BarChart) {
            node_section(ui, &t!("design-data"), |ui| {
                ff_label(ui, &t!("design-values"), None);
                let mut sv = n.props.values.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(", ");
                if ff_text_area(ui, "values", &mut sv, w, 30.0) {
                    n.props.values = parse_values(&sv);
                }
                ff_label(ui, &t!("design-color"), None);
                ff_color(ui, "ccolor", &mut n.props.color, th, dark, w);
            });
        }
        if matches!(kind, Kind::Switch | Kind::Checkbox | Kind::Slider | Kind::Progress) {
            node_section(ui, &t!("design-state"), |ui| {
                if matches!(kind, Kind::Switch | Kind::Checkbox) {
                    bool_switch(ui, &t!("design-checked"), &mut n.props.checked);
                } else {
                    ff_label(ui, &t!("design-value"), None);
                    let mut v = n.props.value * 100.0;
                    if ff_slider_num(ui, "sval", &mut v, 0.0, 100.0, "%", w) {
                        n.props.value = v / 100.0;
                    }
                }
            });
        }
        node_section(ui, &t!("design-appearance"), |ui| {
            bool_switch(ui, &t!("design-visible"), &mut n.props.visible);
            ff_label(ui, &t!("design-opacity"), None);
            let mut pct = (n.props.opacity * 100.0).round();
            if ff_slider_num(ui, "opacity", &mut pct, 0.0, 100.0, "%", w) {
                n.props.opacity = pct / 100.0;
            }
            ff_label(ui, &t!("design-corner-radius"), Some(LabelExtra::Icon("scan")));
            ff_slider_num(ui, "radius", &mut n.props.radius, 0.0, 100.0, "", w);
        });
        let has_fill = !n.props.fill.is_empty();
        if band_toggle(ui, &t!("design-fill"), has_fill, &t!("design-add-fill")) {
            n.props.fill = if has_fill { String::new() } else { "surface".into() };
        }
        if !n.props.fill.is_empty() {
            ff_pad(ui, |ui| ff_color(ui, "fill", &mut n.props.fill, th, dark, w));
        }
        let has_border = n.props.border_width > 0.0;
        if band_toggle(ui, &t!("design-border"), has_border, &t!("design-add-border")) {
            if has_border {
                n.props.border_width = 0.0;
            } else {
                n.props.border_width = 1.0;
                n.props.border_color = "outline".into();
            }
        }
        if n.props.border_width > 0.0 {
            ff_pad(ui, |ui| {
                ff_label(ui, &t!("design-width"), None);
                ff_num_field(ui, "bw", &mut n.props.border_width, None, "", w, 0.0, 40.0);
                ff_label(ui, &t!("design-color"), None);
                ff_color(ui, "bcolor", &mut n.props.border_color, th, dark, w);
            });
        }
        let has_shadow = !n.props.shadow.is_empty() && n.props.shadow != "none";
        if band_toggle(ui, &t!("design-shadow"), has_shadow, &t!("design-add-shadow")) {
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

    pub fn frame_props_ui(&mut self, ui: &mut Ui, snap: &Design, fid: u64) {
        let dark_ui = self.settings.dark_ui;
        let Some(f0) = snap.frame(fid) else { return };
        let mut f = f0.clone();
        let field_w = ui.available_width();
        panel_section(ui, &t!("design-frame-size"), |ui| {
            let label = match device(&f.device).filter(|d| d.w == f.w && d.h == f.h) {
                Some(d) => d.label.to_string(),
                None => t!("design-custom-size", width = format!("{:.0}", f.w), height = format!("{:.0}", f.h)),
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
                    ui.label(&t!("design-custom"));
                    if ui.add(egui::DragValue::new(&mut f.w).range(120.0..=4000.0).prefix("W ")).changed() {
                        f.device = "custom".into();
                    }
                    if ui.add(egui::DragValue::new(&mut f.h).range(120.0..=6000.0).prefix("H ")).changed() {
                        f.device = "custom".into();
                    }
                });
            });
        });
        panel_section(ui, &t!("design-fill"), |ui| {
            field_label(ui, &t!("design-type"));
            let resp = drop_box(ui, "fill_type", &t!("design-color"), field_w);
            egui::Popup::menu(&resp).show(|ui| {
                let _ = ui.selectable_label(true, &t!("design-color"));
            });
            field_label(ui, &t!("design-background"));
            let (r, resp) = ui.allocate_exact_size(vec2(field_w, 30.0), Sense::click());
            kit::field_frame(ui, r, resp.hovered());
            let sw = egui::Rect::from_min_size(pos2(r.min.x + 6.0, r.center().y - 9.0), vec2(18.0, 18.0));
            let c = snap.theme.color(&f.root.props.fill, snap.dark).unwrap_or(Color32::TRANSPARENT);
            ui.painter().rect_filled(sw, 4, c);
            ui.painter().rect_stroke(sw, 4, Stroke::new(1.0, color(ui, Role::FieldEdgeHover)), egui::StrokeKind::Inside);
            let name = if f.root.props.fill.is_empty() { "none".to_string() } else { f.root.props.fill.clone() };
            ui.painter().text(pos2(sw.max.x + 8.0, r.center().y), Align2::LEFT_CENTER, &name, kit::body(kit::BODY_SIZE), color(&dark_ui, Role::Text));
            let pct = format!("{:.0}%", f.root.props.opacity.clamp(0.0, 1.0) * 100.0);
            ui.painter().text(pos2(r.max.x - 32.0, r.center().y), Align2::RIGHT_CENTER, pct, kit::body(kit::LABEL_SIZE), color(&dark_ui, Role::TextMuted));
            let xr = egui::Rect::from_center_size(pos2(r.max.x - 16.0, r.center().y), vec2(18.0, 18.0));
            let xresp = ui.interact(xr, ui.id().with("clear_fill"), Sense::click());
            icons::lucide(ui.painter(), xr.center(), 14.0, "x", if xresp.hovered() { color(&dark_ui, Role::Text) } else { color(&dark_ui, Role::TextMuted) });
            if xresp.clicked() {
                f.root.props.fill.clear();
            } else {
                egui::Popup::menu(&resp).show(|ui| {
                    ui.set_min_width(220.0);
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for t in crate::design::theme::COLOR_TOKENS {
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
        panel_section(ui, &t!("design-export"), |ui| {
            export_buttons(
                ui,
                field_w,
                &mut self.want,
                &[
                    ("image", &t!("design-export-as-png"), &t!("design-downloads-a-png-screenshot-for-the"), Action::ExportPng(false)),
                    ("file-text", &t!("design-export-agent-prompt"), &t!("design-downloads-an-agent-ready-prompt-as"), Action::ExportPrompt),
                    ("copy", &t!("design-copy-frame"), &t!("design-copies-the-selected-frame-to-the"), Action::Copy),
                ],
            );
        });
        if &f != f0 {
            if let Some(x) = self.design_mut().and_then(|d| d.frame_mut(fid)) {
                *x = f;
            }
        }
    }

    pub fn frames_multi_ui(&mut self, ui: &mut Ui, snap: &Design) {
        let dark_ui = self.settings.dark_ui;
        let ids = self.selected_frames();
        let field_w = ui.available_width();
        let frames: Vec<Frame> = ids.iter().filter_map(|id| snap.frame(*id).cloned()).collect();
        if frames.is_empty() {
            return;
        }
        panel_section(ui, &t!("design-frame-size"), |ui| {
            let first = &frames[0];
            let same = frames.iter().all(|f| f.w == first.w && f.h == first.h);
            let label = if !same {
                t!("design-mixed")
            } else {
                match device(&first.device) {
                    Some(d) => format!("{} ({:.0}×{:.0})", d.label, first.w, first.h),
                    None => t!("design-custom-size", width = format!("{:.0}", first.w), height = format!("{:.0}", first.h)),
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
        panel_section(ui, &t!("design-alignment"), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let gw = (field_w - 8.0) / 2.0;
                for (g, base) in [(0, 0u8), (1, 3u8)] {
                    let (r, _) = ui.allocate_exact_size(vec2(gw, kit::FIELD_HEIGHT), Sense::hover());
                    well(ui, r);
                    let cw = (r.width() - 6.0) / 3.0;
                    for k in 0..3u8 {
                        let cell = egui::Rect::from_min_size(pos2(r.min.x + 3.0 + cw * k as f32, r.min.y + 3.0), vec2(cw, 26.0));
                        let resp = ui.interact(cell, ui.id().with(("align", g, k)), Sense::click());
                        well_cell(ui, cell, resp.hovered());
                        align_glyph(ui.painter(), cell.center(), base + k, if resp.hovered() { color(&dark_ui, Role::Text) } else { color(&dark_ui, Role::TextMuted) });
                        let tips = [&t!("design-align-left"), &t!("design-align-horizontal-centers"), &t!("design-align-right"), &t!("design-align-top"), &t!("design-align-vertical-centers"), &t!("design-align-bottom")];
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
        panel_section(ui, &t!("design-distribution"), |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(field_w, kit::FIELD_HEIGHT), Sense::hover());
            well(ui, r);
            let cw = (r.width() - 6.0) / 3.0;
            for k in 0..3u8 {
                let cell = egui::Rect::from_min_size(pos2(r.min.x + 3.0 + cw * k as f32, r.min.y + 3.0), vec2(cw, 26.0));
                let resp = ui.interact(cell, ui.id().with(("dist", k)), Sense::click());
                well_cell(ui, cell, resp.hovered());
                align_glyph(ui.painter(), cell.center(), 6 + k, if resp.hovered() { color(&dark_ui, Role::Text) } else { color(&dark_ui, Role::TextMuted) });
                let tips = [&t!("design-distribute-horizontally"), &t!("design-distribute-vertically"), &t!("design-tidy-up-in-a-row")];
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
        panel_section(ui, &t!("design-export"), |ui| {
            export_buttons(
                ui,
                field_w,
                &mut self.want,
                &[
                    ("image", &t!("design-export-as-pngs"), &t!("design-downloads-png-screenshots-for-the-selected"), Action::ExportPng(false)),
                    ("file-text", &t!("design-export-agent-prompt"), &t!("design-downloads-an-agent-ready-prompt-as"), Action::ExportPrompt),
                ],
            );
        });
    }

    pub fn component_props_ui(&mut self, ui: &mut Ui, snap: &Design, cid: u64) {
        let dark_ui = self.settings.dark_ui;
        let Some(c0) = snap.component(cid) else { return };
        let mut c = c0.clone();
        let mut reset_editing = false;
        ui.spacing_mut().item_spacing.y = 6.0;
        kit::field_label(ui, &t!("design-name"));
        kit::text_field(ui, &mut c.name);
        panel_section(ui, &t!("design-parameters-count", count = c.params.len()), |ui| {
            small(ui, &t!("design-parameter-hint"), color(&dark_ui, Role::TextMuted));
            let mut remove = None;
            for (i, prm) in c.params.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("T").color(color(&dark_ui, Role::TextMuted)));
                    ui.add(egui::TextEdit::singleline(&mut prm.name).desired_width(120.0));
                    if remove_button(ui, &t!("design-remove-parameter")).clicked() {
                        remove = Some(i);
                    }
                });
                kit::field_label(ui, &t!("design-preview-value"));
                kit::text_field(ui, &mut prm.preview);
            }
            if let Some(i) = remove {
                c.params.remove(i);
            }
            if kit::outline_button(ui, Some(plus_glyph()), &t!("design-add-parameter")).clicked() {
                c.params.push(Param { name: format!("param{}", c.params.len() + 1), preview: "Value".into() });
            }
        });
        panel_section(ui, &t!("design-variants-toggles-count", count = c.axes.len()), |ui| {
            let mut remove_axis = None;
            for (ai, a) in c.axes.iter_mut().enumerate() {
                egui::Frame::new().fill(color(&dark_ui, Role::SurfaceRaised)).corner_radius(kit::FIELD_RADIUS).inner_margin(8).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(if a.toggle { "◐" } else { "▤" });
                        ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(130.0));
                        if remove_button(ui, &t!("delete")).clicked() {
                            remove_axis = Some(ai);
                        }
                    });
                    let mut remove_opt = None;
                    for oi in 0..a.options.len() {
                        ui.horizontal(|ui| {
                            let is_def = a.default == oi;
                            if ui.radio(is_def, "").on_hover_text(&t!("design-default-option")).clicked() {
                                a.default = oi;
                            }
                            if a.toggle {
                                ui.label(a.options[oi].as_str());
                            } else {
                                ui.add(egui::TextEdit::singleline(&mut a.options[oi]).desired_width(110.0));
                                if remove_button(ui, &t!("design-remove-option")).clicked() {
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
                    if !a.toggle && kit::outline_button(ui, Some(plus_glyph()), &t!("design-add-option")).clicked() {
                        a.options.push(format!("option {}", a.options.len() + 1));
                    }
                });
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
                let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                if ui.allocate_ui(vec2(half, 34.0), |ui| kit::outline_button(ui, Some(plus_glyph()), &t!("design-variant"))).inner.clicked() {
                    c.axes.push(Axis { name: format!("Variant {}", c.axes.len() + 1), options: vec!["default".into(), "alt".into()], default: 0, toggle: false });
                }
                if ui.allocate_ui(vec2(half, 34.0), |ui| kit::outline_button(ui, Some(plus_glyph()), &t!("design-toggle"))).inner.clicked() {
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

    pub fn settings_ui(&mut self, ui: &mut Ui) {
        let dark_ui = self.settings.dark_ui;
        ui.label(RichText::new(&t!("design-ai-generation")).font(kit::bold(kit::SECTION_SIZE)));
        ui.label(RichText::new(&t!("design-use-an-anthropic-api-key-to")).size(kit::LABEL_SIZE).color(color(&dark_ui, Role::TextMuted)));
        ui.horizontal(|ui| {
            ui.label(&t!("design-api-key"));
            ui.add(egui::TextEdit::singleline(&mut self.settings.ai_key).password(true).desired_width(240.0));
        });
        ui.horizontal(|ui| {
            ui.label(&t!("design-model"));
            ui.add(egui::TextEdit::singleline(&mut self.settings.ai_model).hint_text(crate::design::ai::DEFAULT_MODEL).desired_width(240.0));
        });
        ui.separator();
        ui.label(RichText::new(&t!("design-free-photos-pixabay")).font(kit::bold(kit::SECTION_SIZE)));
        ui.label(RichText::new(&t!("design-image-layers-can-fetch-stock-photos")).size(kit::LABEL_SIZE).color(color(&dark_ui, Role::TextMuted)));
        ui.horizontal(|ui| {
            ui.label(&t!("design-pixabay-key"));
            ui.add(egui::TextEdit::singleline(&mut self.settings.pixabay_key).password(true).desired_width(240.0));
        });
        let status = self.photos.status();
        let color = if status.starts_with("Refused") {
            ui.visuals().error_fg_color
        } else {
            color(&dark_ui, Role::TextMuted)
        };
        ui.label(RichText::new(status).size(kit::LABEL_SIZE).color(color));
        ui.hyperlink_to(&t!("design-get-a-free-key"), "https://pixabay.com/api/docs/");
        if let Some(dir) = &self.project_dir {
            ui.label(RichText::new(t!("design-folder", path = dir.display().to_string())).size(kit::SMALL_SIZE).color(fullapp_theme::color(&dark_ui, Role::TextMuted)));
        }
        if ui.button(&t!("design-save-design-preferences")).clicked() {
            self.settings_status = Some(storage::save_settings(&self.settings));
        }
        match &self.settings_status {
            Some(Ok(())) => { ui.label(&t!("design-design-preferences-saved")); }
            Some(Err(error)) => { ui.colored_label(ui.visuals().error_fg_color, error); }
            None => {}
        }
    }

    pub fn overlays(&mut self, ctx: &Context) {
        let dark_ui = self.settings.dark_ui;
        if self.palette.is_some() {
            self.palette_ui(ctx);
        }

        if self.history_open && self.view == View::Editor {
            let prompts = self.design().map(|d| d.prompts.clone()).unwrap_or_default();
            let pos = pos2(self.canvas_rect.max.x - 330.0, self.canvas_rect.min.y + 6.0);
            let mut open = true;
            let mut pick: Option<String> = None;
            egui::Window::new(&t!("design-prompt-history")).id(Id::new("design_prompt_history")).frame(egui::Frame::window(&self.ui_style())).open(&mut open).fixed_pos(pos).collapsible(false).resizable(false).default_width(300.0).show(ctx, |ui| {
                ui.set_style(self.ui_style());
                if prompts.is_empty() {
                    ui.label(RichText::new(&t!("design-no-prompts-yet")).color(color(&dark_ui, Role::TextMuted)));
                }
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for pr in &prompts {
                        if ui.add(egui::Button::new(RichText::new(pr.as_str()).size(kit::BODY_SIZE)).frame(false).wrap()).on_hover_text(&t!("design-use-this-prompt-again")).clicked() {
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

        if let Some(cid) = self.open_comment {
            let c = self.design().and_then(|d| d.comments.iter().find(|c| c.id == cid).cloned());
            match c {
                None => self.open_comment = None,
                Some(mut c) => {
                    let sp = self.canvas_rect.min + self.pan + vec2(c.x, c.y) * self.zoom + vec2(18.0, -10.0);
                    let mut open = true;
                    let mut delete = false;
                    let mut done = false;
                    egui::Window::new(&t!("design-comment")).id(Id::new(("design_comment", cid))).frame(egui::Frame::window(&self.ui_style())).open(&mut open).fixed_pos(sp).collapsible(false).resizable(false).default_width(240.0).show(ctx, |ui| {
                        ui.set_style(self.ui_style());
                        ui.add(egui::TextEdit::multiline(&mut c.text).hint_text(&t!("design-add-a-comment")).desired_rows(3).desired_width(220.0));
                        ui.horizontal(|ui| {
                            if ui.button(&t!("done")).clicked() {
                                done = true;
                            }
                            if ui.button(&t!("design-delete-comment")).clicked() {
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

        if let Some((nid, mut text, r)) = self.inline_edit.clone() {
            let mut done = false;
            egui::Area::new(Id::new("design_inline_edit")).fixed_pos(r.min).order(egui::Order::Foreground).show(ctx, |ui| {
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

        let now = ctx.input(|i| i.time);
        if let Some((msg, until)) = self.toast.clone() {
            if now > until {
                self.toast = None;
            } else {
                let pos = if self.view == View::Editor {
                    pos2(self.canvas_rect.center().x, self.canvas_rect.max.y - 136.0)
                } else {
                    pos2(ctx.content_rect().center().x, ctx.content_rect().max.y - 60.0)
                };
                egui::Area::new(Id::new("design_toast")).pivot(Align2::CENTER_BOTTOM).fixed_pos(pos).order(egui::Order::Tooltip).show(ctx, |ui| {
                    egui::Frame::new().fill(color(&dark_ui, Role::Accent)).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_max_width(460.0);
                        ui.label(RichText::new(msg).color(color(&dark_ui, Role::AccentText)).size(kit::LABEL_SIZE));
                    });
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
    }

    fn palette_ui(&mut self, ctx: &Context) {
        let dark_ui = self.settings.dark_ui;
        let mut q = self.palette.clone().unwrap_or_default();
        let mut items: Vec<(String, Action)> = vec![
            (t!("design-new-blank-frame"), Action::NewBlankFrame),
            (t!("design-zoom-in"), Action::ZoomIn),
            (t!("design-zoom-out"), Action::ZoomOut),
            (t!("design-fit-all-frames"), Action::FitAll),
            (t!("design-fit-to-screen"), Action::FitSelection),
            (t!("design-toggle-canvas-theme-brightness"), Action::ToggleCanvasDark),
            (t!("design-toggle-left-panel"), Action::ToggleLeft),
            (t!("design-toggle-right-panel"), Action::ToggleRight),
            (t!("design-toggle-comments"), Action::ToggleComments),
            (t!("design-export-as-png"), Action::ExportPng(false)),
            (t!("design-export-frames-as-pngs"), Action::ExportPng(true)),
            (t!("design-copy-dsl"), Action::CopyDsl),
            (t!("design-copy-theme"), Action::CopyTheme),
            (t!("design-undo"), Action::Undo),
            (t!("design-redo"), Action::Redo),
            (t!("design-settings-action"), Action::OpenSettings),
            (t!("design-import-design"), Action::ImportLegacy),
            (t!("design-send-to-screen"), Action::SendToScreen),
        ];
        if let Some(d) = self.design() {
            for f in &d.frames {
                items.push((t!("design-go-to-frame", name = f.name.as_str()), Action::SelectFrame(f.id)));
            }
            for c in &d.components {
                items.push((t!("design-open-component", name = c.name.as_str()), Action::OpenStudio(c.id)));
            }
        }
        let ql = q.to_lowercase();
        let filtered: Vec<(String, Action)> = items.into_iter().filter(|(l, _)| ql.is_empty() || l.to_lowercase().contains(&ql)).collect();
        let mut chosen: Option<Action> = None;
        let mut close = false;
        let screen = ctx.content_rect();
        egui::Area::new(Id::new("design_palette")).pivot(Align2::CENTER_TOP).fixed_pos(pos2(screen.center().x, screen.min.y + 90.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            ui.set_style(self.ui_style());
            egui::Frame::new()
                .fill(color(&dark_ui, Role::SurfacePanel))
                .stroke(Stroke::new(1.0, color(&dark_ui, Role::Line)))
                .corner_radius(12)
                .inner_margin(10)
                .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: color(&dark_ui, Role::DesignShadow) })
                .show(ui, |ui| {
                    ui.set_width(480.0);
                    let r = kit::search_box(ui, &mut q, &t!("design-search-for-actions-frames-components-settings")).inner;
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

pub fn bool_switch(ui: &mut Ui, label: &str, v: &mut bool) {
    kit::switch_line(ui, label, false, v);
}

pub fn seg(ui: &mut Ui, sel: &mut usize, labels: &[&str]) -> bool {
    let options: Vec<(Option<(char, egui::FontFamily)>, &str)> = labels.iter().map(|l| (None, *l)).collect();
    let id = ("design-seg", labels.join("|"), ui.next_auto_id());
    let picked = kit::segmented(ui, id, &options, *sel);
    let changed = picked != *sel;
    *sel = picked;
    changed
}

pub fn drop_box(ui: &mut Ui, _id: &str, label: &str, w: f32) -> egui::Response {
    ui.allocate_ui(vec2(w, kit::FIELD_HEIGHT), |ui| kit::dropdown_button(ui, label).1).inner
}

pub fn panel_section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    kit::section(ui, title, true, add);
}

pub fn field_label(ui: &mut Ui, t: &str) {
    kit::field_label(ui, t);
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
        ui.selectable_value(&mut mode, 0, &t!("design-all"));
        ui.selectable_value(&mut mode, 1, "V / H");
        ui.selectable_value(&mut mode, 2, &t!("design-each"));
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

#[allow(dead_code)]
fn color_field(ui: &mut Ui, id: &str, value: &mut String, th: &Theme, dark: bool, allow_none: bool) {
    ui.horizontal(|ui| {
        let cur = th.color(value, dark);
        let label = if value.is_empty() { t!("design-no-colour") } else { value.clone() };
        egui::ComboBox::from_id_salt(format!("color_{}", id)).width(150.0).selected_text(label).show_ui(ui, |ui| {
            if allow_none && ui.selectable_label(value.is_empty(), t!("design-no-colour")).clicked() {
                value.clear();
            }
            for tok in COLOR_TOKENS {
                let c = th.color(tok, dark).unwrap_or(Color32::GRAY);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(r, 3, c);
                    if ui.selectable_label(value == tok, *tok).clicked() {
                        *value = tok.to_string();
                    }
                });
            }
        });
        let mut c = cur.unwrap_or(Color32::TRANSPARENT);
        if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::OnlyBlend).on_hover_text(&t!("design-custom-colour")).changed() {
            *value = to_hex(c);
        }
    });
}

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

fn plus_glyph() -> (char, egui::FontFamily) {
    (icons::lucide_char("plus"), egui::FontFamily::Name("design:lucide".into()))
}

fn remove_button(ui: &mut Ui, tip: &str) -> egui::Response {
    kit::icon_button(ui, icons::lucide_char("x"), egui::FontId::new(14.0, egui::FontFamily::Name("design:lucide".into())), tip)
}

fn well(ui: &Ui, r: egui::Rect) {
    ui.painter().rect(r, kit::FIELD_RADIUS, color(ui, Role::SegmentWell), Stroke::new(1.0, color(ui, Role::SegmentEdge)), egui::StrokeKind::Inside);
}

fn well_cell(ui: &Ui, cell: egui::Rect, hovered: bool) {
    if hovered {
        ui.painter().rect(cell, fullapp_ui::chrome::CONTROL_RADIUS, color(ui, Role::SegmentChip), Stroke::new(1.0, color(ui, Role::SegmentChipEdge)), egui::StrokeKind::Inside);
    }
}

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

fn export_buttons(ui: &mut Ui, w: f32, want: &mut Vec<Action>, items: &[(&str, &str, &str, Action)]) {
    for (ic, label, desc, action) in items.iter() {
        let glyph = (icons::lucide_char(ic), egui::FontFamily::Name("design:lucide".into()));
        let resp = ui.allocate_ui(vec2(w, 34.0), |ui| kit::outline_button(ui, Some(glyph), label)).inner;
        if resp.clicked() {
            want.push(action.clone());
        }
        ui.label(RichText::new(*desc).size(kit::SMALL_SIZE).color(color(ui, Role::TextMuted)));
    }
}

fn ff_colors(ui: &Ui) -> (Color32, Color32, Color32) {
    (color(ui, Role::FieldEdge), color(ui, Role::Text), color(ui, Role::TextMuted))
}

pub fn node_section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    panel_section(ui, title, add);
}

fn ff_pad(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        add(ui);
    });
    ui.add_space(2.0);
    kit::separator(ui);
}

fn band_toggle(ui: &mut Ui, title: &str, open: bool, tip: &str) -> bool {
    ui.add_space(6.0);
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    ui.painter().text(head.left_center(), Align2::LEFT_CENTER, title, kit::bold(kit::SECTION_SIZE), color(ui, Role::Text));
    let br = egui::Rect::from_center_size(head.right_center() - vec2(8.0, 0.0), vec2(24.0, 24.0));
    let resp = ui.interact(br, ui.id().with(("band", title)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(br, fullapp_ui::chrome::CONTROL_RADIUS, color(ui, Role::SurfaceRaised));
    }
    let colour = color(ui, if resp.hovered() { Role::Text } else { Role::TextMuted });
    icons::lucide(ui.painter(), br.center(), 15.0, if open { "minus" } else { "plus" }, colour);
    let clicked = resp.on_hover_text(if open { t!("remove") } else { tip.to_string() }).clicked();
    if open {
        ui.add_space(6.0);
    } else {
        ui.add_space(2.0);
        kit::separator(ui);
    }
    clicked
}

pub enum LabelExtra {
    Dot,
    Icon(&'static str),
}

fn ff_label(ui: &mut Ui, t: &str, extra: Option<LabelExtra>) {
    let r = kit::field_label(ui, t).rect;
    let right = ui.max_rect().right();
    let muted = color(ui, Role::TextMuted);
    match extra {
        Some(LabelExtra::Dot) => {
            ui.painter().circle_filled(pos2(right - 4.0, r.center().y), 3.5, muted);
        }
        Some(LabelExtra::Icon(name)) => {
            icons::lucide(ui.painter(), pos2(right - 10.5, r.center().y), 14.0, name, muted);
        }
        None => {}
    }
}

fn ff_label_w(ui: &mut Ui, t: &str, w: f32) {
    ui.allocate_ui(vec2(w, 18.0), |ui| {
        ui.set_width(w);
        kit::field_label(ui, t);
    });
}

fn ff_button(ui: &mut Ui, label: &str, w: f32) -> egui::Response {
    ui.allocate_ui(vec2(w, 34.0), |ui| kit::outline_button(ui, None, label)).inner
}

fn ff_dropdown(ui: &mut Ui, id: &str, text: &str, placeholder: bool, prefix: Option<&str>, grid: bool, w: f32) -> egui::Response {
    let (r, _) = ui.allocate_exact_size(vec2(w, kit::FIELD_HEIGHT), Sense::hover());
    let resp = ui.interact(r, ui.id().with(("ffdrop", id)), Sense::click());
    let edge = if resp.hovered() { Role::FieldEdgeHover } else { Role::FieldEdge };
    ui.painter().rect(r, kit::FIELD_RADIUS, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, edge)), egui::StrokeKind::Inside);
    let (_, tc, hint) = ff_colors(ui);
    let mut x = r.min.x + 10.0;
    if let Some(pre) = prefix {
        ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, pre, kit::body(kit::LABEL_SIZE), hint);
        x += 17.0;
    }
    if grid {
        for gy in 0..3 {
            for gx in 0..3 {
                ui.painter().circle_filled(pos2(r.min.x + 11.0 + gx as f32 * 6.0, r.center().y - 6.0 + gy as f32 * 6.0), 1.3, hint);
            }
        }
        x = r.min.x + 34.0;
    }
    let clip = egui::Rect::from_min_max(r.min, pos2(r.right() - 28.0, r.bottom()));
    ui.painter().with_clip_rect(clip).text(pos2(x, r.center().y), Align2::LEFT_CENTER, text, egui::FontId::proportional(kit::SECTION_SIZE), if placeholder { hint } else { tc });
    ui.painter().text(r.right_center() - vec2(16.0, 0.0), Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), hint);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, text));
    resp
}

fn ff_text_area(ui: &mut Ui, id: &str, value: &mut String, w: f32, h: f32) -> bool {
    let (_, tc, _) = ff_colors(ui);
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    kit::field_frame(ui, r, false);
    let inner = r.shrink2(vec2(9.0, 7.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    let edit = egui::TextEdit::multiline(value)
        .id(ui.id().with(("ffarea", id)))
        .frame(false)
        .font(kit::body(kit::BODY_SIZE))
        .text_color(tc)
        .desired_width(inner.width())
        .desired_rows(((h - 14.0) / 16.0).max(1.0) as usize)
        .margin(vec2(0.0, 0.0));
    child.add(edit).changed()
}

#[allow(clippy::too_many_arguments)]
fn ff_num_field(ui: &mut Ui, id: &str, v: &mut f32, icon: Option<&str>, unit: &str, w: f32, min: f32, max: f32) -> bool {
    let (_, tc, hint) = ff_colors(ui);
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    kit::field_frame(ui, r, false);
    let key = ui.id().with(("ffnum", id));
    let dash = icon.is_none() && unit.is_empty();
    let mut text: String = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| if *v == 0.0 && dash { String::new() } else { trim_num(*v) });
    let right_pad = if icon.is_some() { 30.0 } else if !unit.is_empty() { 26.0 } else { 10.0 };
    let inner = egui::Rect::from_min_max(pos2(r.min.x + 9.0, r.min.y + 1.0), pos2(r.max.x - right_pad, r.max.y - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add(
        egui::TextEdit::singleline(&mut text)
            .id(key.with("edit"))
            .frame(false)
            .font(kit::body(kit::BODY_SIZE))
            .text_color(if *v == 0.0 || icon.is_some() { hint } else { tc })
            .hint_text(RichText::new("-").color(hint).font(kit::body(kit::BODY_SIZE)))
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
        ui.painter().text(pos2(r.max.x - 12.0, r.center().y), Align2::RIGHT_CENTER, unit, kit::body(kit::LABEL_SIZE), hint);
    }
    if let Some(name) = icon {
        icons::lucide(ui.painter(), pos2(r.max.x - 16.0, r.center().y), 14.0, name, hint);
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
    kit::paint_slider(ui, r, (*v - min) / (max - min));
    changed
}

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

fn ff_check(ui: &mut Ui, label: &str, v: &mut bool, w: f32) -> bool {
    ui.allocate_ui(vec2(w, 34.0), |ui| {
        ui.set_width(w);
        kit::switch_line(ui, label, false, v).changed()
    })
    .inner
}

fn ff_seg_icons(ui: &mut Ui, id: &str, sel: &mut usize, names: &[&str], w: f32) -> bool {
    let tip = |name: &str| match name {
        "shrink" => t!("design-packed"),
        "expand" => t!("design-space-between"),
        "type" => t!("design-regular"),
        "italic" => t!("design-italic"),
        "text-align-start" => t!("design-left"),
        "text-align-center" => t!("design-center"),
        "text-align-end" => t!("design-right"),
        "text-align-justify" => t!("design-justify"),
        _ => String::new(),
    };
    let font = egui::FontId::new(14.0, egui::FontFamily::Name("design:lucide".into()));
    let tips: Vec<String> = names.iter().map(|n| tip(n)).collect();
    let options: Vec<(char, egui::FontId, &str)> = names.iter().zip(&tips).map(|(n, tip)| (icons::lucide_char(n), font.clone(), tip.as_str())).collect();
    let picked = ui
        .allocate_ui(vec2(w, kit::FIELD_HEIGHT), |ui| {
            ui.set_width(w);
            kit::segmented_icons(ui, ("ffseg", id), &options, *sel)
        })
        .inner;
    match picked {
        Some(i) if i != *sel => {
            *sel = i;
            true
        }
        _ => false,
    }
}

fn ff_color(ui: &mut Ui, id: &str, value: &mut String, th: &Theme, dark: bool, w: f32) {
    let (_, tc, hint) = ff_colors(ui);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    kit::field_frame(ui, r, resp.hovered());
    let sw = egui::Rect::from_min_size(pos2(r.min.x + 6.0, r.center().y - 9.0), vec2(18.0, 18.0));
    let c = th.color(value, dark).unwrap_or(Color32::TRANSPARENT);
    ui.painter().rect_filled(sw, 4, c);
    ui.painter().rect_stroke(sw, 4, Stroke::new(1.0, color(ui, Role::FieldEdgeHover)), egui::StrokeKind::Inside);
    let name = if value.is_empty() { t!("design-select") } else { value.split('/').next().unwrap_or("").to_string() };
    ui.painter().text(pos2(sw.max.x + 8.0, r.center().y), Align2::LEFT_CENTER, &name, kit::body(kit::BODY_SIZE), if value.is_empty() { hint } else { tc });
    let pct = value.split_once('/').map(|(_, p)| format!("{}%", p)).unwrap_or_else(|| "100%".into());
    ui.painter().text(pos2(r.max.x - 32.0, r.center().y), Align2::RIGHT_CENTER, pct, kit::body(kit::LABEL_SIZE), hint);
    let xr = egui::Rect::from_center_size(pos2(r.max.x - 16.0, r.center().y), vec2(18.0, 18.0));
    let xresp = ui.interact(xr, ui.id().with(("ffcolx", id)), Sense::click());
    icons::lucide(ui.painter(), xr.center(), 14.0, "x", if xresp.hovered() { tc } else { hint });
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
                    if ui.selectable_label(value == tok, *tok).clicked() {
                        *value = tok.to_string();
                        ui.close();
                    }
                });
            }
            ui.separator();
            let mut cc = c;
            if egui::color_picker::color_edit_button_srgba(ui, &mut cc, egui::color_picker::Alpha::OnlyBlend).on_hover_text(&t!("design-custom-colour")).changed() {
                *value = to_hex(cc);
            }
        });
    });
}

const ALIGN_9: [(f32, f32); 9] = [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)];

fn align_name(x: f32, y: f32) -> String {
    let i = ALIGN_9.iter().position(|(ax, ay)| (ax - x).abs() < 0.01 && (ay - y).abs() < 0.01).unwrap_or(0);
    match i {
        0 => t!("design-top-left"),
        1 => t!("design-top-center"),
        2 => t!("design-top-right"),
        3 => t!("design-center-left"),
        4 => t!("design-center"),
        5 => t!("design-center-right"),
        6 => t!("design-bottom-left"),
        7 => t!("design-bottom-center"),
        _ => t!("design-bottom-right"),
    }
}

pub fn size_label(label: &str) -> String {
    match label {
        "Hug" => t!("design-hug"),
        "Fill" => t!("design-fill"),
        "Fixed" => t!("design-fixed"),
        other => other.to_string(),
    }
}

fn align_box(ui: &mut Ui, n: &mut Node, w: f32) {
    let (_, _, hint) = ff_colors(ui);
    let (r, _) = ui.allocate_exact_size(vec2(w, 66.0), Sense::hover());
    kit::field_frame(ui, r, false);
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
    let accent = color(ui, Role::AccentHover);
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
                ui.painter().circle_filled(cell.center(), 1.5, hint);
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

const WEIGHTS: [(f32, &str); 9] = [(100.0, "design-thin"), (200.0, "design-extra-light"), (300.0, "design-light"), (400.0, "design-regular"), (500.0, "design-medium"), (600.0, "design-semi-bold"), (700.0, "design-bold"), (800.0, "design-extra-bold"), (900.0, "design-black")];

fn weight_name(v: f32) -> Option<String> {
    WEIGHTS.iter().find(|(w, _)| (*w - v).abs() < 1.0).map(|(_, l)| crate::design::tr(l))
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
