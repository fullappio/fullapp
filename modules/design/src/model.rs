//! Data model: designs, frames (screens), node trees, components and variants.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::theme::Theme;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub fn new_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// Make sure freshly created ids never collide with loaded ones.
pub fn bump_ids_past(max: u64) {
    let cur = NEXT_ID.load(Ordering::Relaxed);
    if max >= cur {
        NEXT_ID.store(max + 1, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------- sizing

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    Hug,
    Fill,
    Fixed(f32),
}

impl Size {
    pub fn label(&self) -> &'static str {
        match self {
            Size::Hug => "Hug",
            Size::Fill => "Fill",
            Size::Fixed(_) => "Fixed",
        }
    }
}

impl Serialize for Size {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Size::Hug => s.serialize_str("hug"),
            Size::Fill => s.serialize_str("fill"),
            Size::Fixed(v) => s.serialize_f32(*v),
        }
    }
}

impl<'de> Deserialize<'de> for Size {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        Ok(match v {
            serde_json::Value::Number(n) => Size::Fixed(n.as_f64().unwrap_or(0.0) as f32),
            serde_json::Value::String(s) => match s.trim().to_lowercase().as_str() {
                "fill" | "expanded" | "max" | "infinity" | "stretch" | "full" | "100%" | "match_parent" | "fill_parent" => Size::Fill,
                other => other.trim_end_matches("px").trim().parse::<f32>().map(Size::Fixed).unwrap_or(Size::Hug),
            },
            serde_json::Value::Object(m) => {
                let n = m
                    .get("Fixed")
                    .or_else(|| m.get("fixed"))
                    .and_then(|x| x.as_f64())
                    .unwrap_or(100.0);
                Size::Fixed(n as f32)
            }
            _ => Size::Hug,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MainAlign {
    #[serde(alias = "Start")]
    Start,
    #[serde(alias = "Center")]
    Center,
    #[serde(alias = "End")]
    End,
    #[serde(alias = "spaceBetween", alias = "SpaceBetween", alias = "space-between")]
    SpaceBetween,
    #[serde(alias = "spaceAround", alias = "SpaceAround")]
    SpaceAround,
    #[serde(alias = "spaceEvenly", alias = "SpaceEvenly")]
    SpaceEvenly,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrossAlign {
    #[serde(alias = "Start")]
    Start,
    #[serde(alias = "Center")]
    Center,
    #[serde(alias = "End")]
    End,
    #[serde(alias = "Stretch")]
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    #[serde(alias = "Left", alias = "start")]
    Left,
    #[serde(alias = "Center")]
    Center,
    #[serde(alias = "Right", alias = "end")]
    Right,
    #[serde(alias = "Justify")]
    Justify,
}

// ---------------------------------------------------------------- node kinds

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Container,
    Row,
    Column,
    Stack,
    Text,
    Button,
    Icon,
    Image,
    TextField,
    Switch,
    Checkbox,
    Slider,
    Divider,
    Spacer,
    Avatar,
    Badge,
    Chip,
    LineChart,
    BarChart,
    Progress,
    Wrap,
    Instance,
}

pub const INSERTABLE: &[Kind] = &[
    Kind::Container,
    Kind::Row,
    Kind::Column,
    Kind::Stack,
    Kind::Text,
    Kind::Button,
    Kind::Icon,
    Kind::Image,
    Kind::TextField,
    Kind::Switch,
    Kind::Checkbox,
    Kind::Slider,
    Kind::Divider,
    Kind::Spacer,
    Kind::Avatar,
    Kind::Badge,
    Kind::Chip,
    Kind::LineChart,
    Kind::BarChart,
    Kind::Progress,
    Kind::Wrap,
];

impl Kind {
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Container => "Container",
            Kind::Row => "Row",
            Kind::Column => "Column",
            Kind::Stack => "Stack",
            Kind::Text => "Text",
            Kind::Button => "Button",
            Kind::Icon => "Icon",
            Kind::Image => "Image",
            Kind::TextField => "TextField",
            Kind::Switch => "Switch",
            Kind::Checkbox => "Checkbox",
            Kind::Slider => "Slider",
            Kind::Divider => "Divider",
            Kind::Spacer => "Spacer",
            Kind::Avatar => "Avatar",
            Kind::Badge => "Badge",
            Kind::Chip => "Chip",
            Kind::LineChart => "LineChart",
            Kind::BarChart => "BarChart",
            Kind::Progress => "Progress",
            Kind::Wrap => "Wrap",
            Kind::Instance => "Component",
        }
    }

    pub fn from_name(s: &str) -> Kind {
        let l = s.to_lowercase().replace(['_', '-', ' '], "");
        match l.as_str() {
            "row" | "hstack" => Kind::Row,
            "column" | "col" | "vstack" | "listview" | "list" | "scaffold" | "body" => Kind::Column,
            "stack" | "zstack" => Kind::Stack,
            "text" | "label" | "richtext" | "heading" => Kind::Text,
            "button" | "iconbutton" | "elevatedbutton" | "textbutton" | "filledbutton" => Kind::Button,
            "icon" => Kind::Icon,
            "image" | "img" | "picture" | "photo" => Kind::Image,
            "textfield" | "input" | "textinput" | "searchbar" => Kind::TextField,
            "switch" | "toggle" => Kind::Switch,
            "checkbox" => Kind::Checkbox,
            "slider" => Kind::Slider,
            "divider" | "separator" => Kind::Divider,
            "spacer" | "sizedbox" => Kind::Spacer,
            "avatar" | "circleavatar" => Kind::Avatar,
            "badge" => Kind::Badge,
            "chip" | "tag" | "pill" => Kind::Chip,
            "linechart" | "chart" | "sparkline" => Kind::LineChart,
            "barchart" => Kind::BarChart,
            "progress" | "progressbar" | "linearprogress" => Kind::Progress,
            "wrap" | "flow" => Kind::Wrap,
            "instance" | "component" => Kind::Instance,
            _ => Kind::Container,
        }
    }

    pub fn is_layout(&self) -> bool {
        matches!(self, Kind::Container | Kind::Row | Kind::Column | Kind::Stack | Kind::Wrap)
    }

}

impl Serialize for Kind {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Kind {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(Kind::from_name(&s))
    }
}

// ---------------------------------------------------------------- properties

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Props {
    pub width: Size,
    pub height: Size,
    /// left, top, right, bottom
    pub padding: [f32; 4],
    pub gap: f32,
    pub main_align: MainAlign,
    pub cross_align: CrossAlign,
    /// child alignment inside Container / Stack, -1..1
    pub align_x: f32,
    pub align_y: f32,
    /// colour token name or #RRGGBB[AA]; empty = none
    pub fill: String,
    pub radius: f32,
    pub border_width: f32,
    pub border_color: String,
    /// shadow token name (none, sm, md, lg, xl, xxl)
    pub shadow: String,
    pub opacity: f32,
    pub text: String,
    pub text_style: String,
    pub color: String,
    pub font_size: f32,
    pub bold: bool,
    pub text_align: TextAlign,
    pub icon: String,
    pub values: Vec<f32>,
    pub value: f32,
    pub checked: bool,
    pub visible: bool,
    pub curved: bool,
    pub filled_chart: bool,
    pub component: u64,
    /// parameter values of a component instance
    pub params: Vec<(String, String)>,
    pub variant: Vec<usize>,
    /// which sides the border is drawn on (1 left, 2 top, 4 right, 8 bottom; 0 = all)
    pub border_sides: u8,
    /// most lines of text shown, ending with "…" (0 = no limit)
    pub max_lines: u32,
    pub underline: bool,
    /// a Wrap with columns > 0 is a grid of square cells
    pub columns: u32,
    /// font weight (0 = the text style's own)
    pub weight: f32,
    /// line height multiplier (0 = the text style's own)
    pub line_height: f32,
    /// space around the box: left, top, right, bottom
    pub margin: [f32; 4],
    pub clip: bool,
    pub scroll: bool,
    pub italic: bool,
    pub strike: bool,
    /// how text that doesn't fit ends: "", "clip", "ellipsis" or "fade"
    pub overflow: String,
    /// "primary" or "secondary" theme font
    pub font: String,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            width: Size::Hug,
            height: Size::Hug,
            padding: [0.0; 4],
            gap: 0.0,
            main_align: MainAlign::Start,
            cross_align: CrossAlign::Start,
            align_x: 0.0,
            align_y: 0.0,
            fill: String::new(),
            radius: 0.0,
            border_width: 0.0,
            border_color: "outline".into(),
            shadow: "none".into(),
            opacity: 1.0,
            text: String::new(),
            text_style: "body_medium".into(),
            color: String::new(),
            font_size: 0.0,
            bold: false,
            text_align: TextAlign::Left,
            icon: "star".into(),
            values: Vec::new(),
            value: 0.5,
            checked: false,
            visible: true,
            curved: true,
            filled_chart: false,
            component: 0,
            params: Vec::new(),
            variant: Vec::new(),
            border_sides: 0,
            max_lines: 0,
            underline: false,
            columns: 0,
            weight: 0.0,
            line_height: 0.0,
            margin: [0.0; 4],
            clip: false,
            scroll: false,
            italic: false,
            strike: false,
            overflow: String::new(),
            font: "primary".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    #[serde(default)]
    pub id: u64,
    #[serde(rename = "type", alias = "kind")]
    pub kind: Kind,
    #[serde(default)]
    pub name: String,
    #[serde(default, flatten)]
    pub props: Props,
    #[serde(default)]
    pub children: Vec<Node>,
}

impl Node {
    /// A new node with the defaults the original uses for each kind.
    pub fn new(kind: Kind) -> Node {
        let mut p = Props::default();
        match kind {
            Kind::Row => {
                p.width = Size::Fill; // rows default to Fill on the main axis
                p.cross_align = CrossAlign::Center;
                p.gap = 8.0;
            }
            Kind::Column => {
                p.width = Size::Fill;
                p.height = Size::Hug; // columns default to Hug on the main axis
                p.gap = 8.0;
            }
            Kind::Container => {
                p.width = Size::Fill;
                p.padding = [16.0; 4];
                p.fill = "surface".into();
                p.radius = 16.0;
                p.border_width = 1.0;
            }
            Kind::Stack => {
                p.width = Size::Fill;
                p.height = Size::Fixed(160.0);
            }
            Kind::Text => {
                p.text = "Text".into();
                p.color = "primary_text".into();
            }
            Kind::Button => {
                p.text = "Button".into();
                p.fill = "primary".into();
                p.color = "on_primary".into();
                p.radius = 10.0;
                p.padding = [20.0, 12.0, 20.0, 12.0];
                p.text_style = "label_large".into();
                p.bold = true;
            }
            Kind::Icon => {
                p.icon = "star".into();
                p.font_size = 24.0;
                p.color = "primary_text".into();
            }
            Kind::Image => {
                p.width = Size::Fill;
                p.height = Size::Fixed(180.0);
                p.radius = 16.0;
                p.icon = "landscape".into();
            }
            Kind::TextField => {
                p.width = Size::Fill;
                p.text = "Enter text...".into();
                p.fill = "surface_variant".into();
                p.radius = 10.0;
                p.color = "hint".into();
            }
            Kind::Switch => {
                p.checked = true;
            }
            Kind::Checkbox => {
                p.checked = true;
            }
            Kind::Slider => {
                p.width = Size::Fill;
                p.value = 0.45;
            }
            Kind::Divider => {
                p.width = Size::Fill;
                p.fill = "divider".into();
            }
            Kind::Spacer => {
                p.width = Size::Fixed(16.0);
                p.height = Size::Fixed(16.0);
            }
            Kind::Avatar => {
                p.text = "AB".into();
                p.fill = "primary_container".into();
                p.color = "on_primary_container".into();
                p.font_size = 40.0;
            }
            Kind::Badge => {
                p.text = "+12%".into();
                p.fill = "success".into();
                p.color = "on_success".into();
                p.radius = 6.0;
                p.padding = [8.0, 3.0, 8.0, 3.0];
                p.text_style = "label_medium".into();
                p.bold = true;
            }
            Kind::Chip => {
                p.text = "Chip".into();
                p.fill = "secondary_background".into();
                p.color = "primary_text".into();
                p.radius = 9999.0;
                p.padding = [14.0, 7.0, 14.0, 7.0];
                p.text_style = "label_medium".into();
            }
            Kind::LineChart => {
                p.width = Size::Fill;
                p.height = Size::Fixed(120.0);
                p.values = vec![10.0, 12.0, 11.0, 14.0, 13.0, 16.0, 15.0, 18.0];
                p.color = "primary".into();
            }
            Kind::BarChart => {
                p.width = Size::Fill;
                p.height = Size::Fixed(120.0);
                p.values = vec![6.0, 9.0, 5.0, 12.0, 8.0, 11.0, 14.0];
                p.color = "primary".into();
                p.radius = 4.0;
            }
            Kind::Wrap => {
                p.width = Size::Fill;
                p.gap = 8.0;
            }
            Kind::Progress => {
                p.width = Size::Fill;
                p.value = 0.6;
                p.color = "primary".into();
            }
            Kind::Instance => {}
        }
        Node {
            id: new_id(),
            kind,
            name: kind.name().to_string(),
            props: p,
            children: Vec::new(),
        }
    }

    pub fn with<F: FnOnce(&mut Props)>(mut self, f: F) -> Node {
        f(&mut self.props);
        self
    }

    pub fn child(mut self, c: Node) -> Node {
        self.children.push(c);
        self
    }

    pub fn children(mut self, cs: Vec<Node>) -> Node {
        self.children.extend(cs);
        self
    }

    pub fn named(mut self, n: &str) -> Node {
        self.name = n.to_string();
        self
    }

    #[allow(dead_code)]
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(|c| c.count()).sum::<usize>()
    }

    pub fn find(&self, id: u64) -> Option<&Node> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(id))
    }

    pub fn find_mut(&mut self, id: u64) -> Option<&mut Node> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter_mut().find_map(|c| c.find_mut(id))
    }

    /// Parent id of `id` within this tree.
    pub fn parent_of(&self, id: u64) -> Option<u64> {
        for c in &self.children {
            if c.id == id {
                return Some(self.id);
            }
            if let Some(p) = c.parent_of(id) {
                return Some(p);
            }
        }
        None
    }

    /// Remove `id` from the tree, returning it with its index in the parent.
    pub fn remove(&mut self, id: u64) -> Option<(Node, u64, usize)> {
        if let Some(i) = self.children.iter().position(|c| c.id == id) {
            let n = self.children.remove(i);
            return Some((n, self.id, i));
        }
        for c in self.children.iter_mut() {
            if let Some(r) = c.remove(id) {
                return Some(r);
            }
        }
        None
    }

    pub fn reassign_ids(&mut self) {
        self.id = new_id();
        for c in self.children.iter_mut() {
            c.reassign_ids();
        }
    }

    pub fn max_id(&self) -> u64 {
        self.children.iter().map(|c| c.max_id()).max().unwrap_or(0).max(self.id)
    }

    #[allow(dead_code)]
    pub fn walk<F: FnMut(&Node, usize)>(&self, depth: usize, f: &mut F) {
        f(self, depth);
        for c in &self.children {
            c.walk(depth + 1, f);
        }
    }

    /// Visit every node (read-only, no depth).
    pub fn walk_mut_ref<F: FnMut(&Node)>(&self, f: &mut F) {
        f(self);
        for c in &self.children {
            c.walk_mut_ref(f);
        }
    }

    pub fn walk_mut<F: FnMut(&mut Node)>(&mut self, f: &mut F) {
        f(self);
        for c in self.children.iter_mut() {
            c.walk_mut(f);
        }
    }

}

// ---------------------------------------------------------------- frames

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Device {
    pub id: &'static str,
    pub label: &'static str,
    pub w: f32,
    pub h: f32,
}

/// Device presets (sizes estimated, see MECHANICS.md §3).
pub const DEVICES: &[Device] = &[
    Device { id: "phone-small", label: "Small phone", w: 375.0, h: 667.0 },
    Device { id: "phone", label: "Phone", w: 402.0, h: 874.0 },
    Device { id: "phone-pro", label: "Phone Pro", w: 402.0, h: 874.0 },
    Device { id: "phone-max", label: "Phone Max", w: DEFAULT_FRAME_W, h: DEFAULT_FRAME_H },
    Device { id: "tablet-mini", label: "Tablet mini 8.3\"", w: 744.0, h: 1133.0 },
    Device { id: "tablet-11", label: "Tablet 11\"", w: 834.0, h: 1194.0 },
    Device { id: "tablet-13", label: "Tablet 12.9\"", w: 1024.0, h: 1366.0 },
    Device { id: "laptop-13", label: "Laptop 13\"", w: 1280.0, h: 832.0 },
    Device { id: "laptop-14", label: "Laptop 14\"", w: 1512.0, h: 982.0 },
    Device { id: "laptop-16", label: "Laptop 16\"", w: 1728.0, h: 1117.0 },
    Device { id: "desktop", label: "Desktop", w: 1440.0, h: 1024.0 },
];

/// Default phone frame: the original's canvas-frame reader (sub_108d600) falls back to
/// 440 × 956 when a frame has no size.
pub const DEFAULT_PHONE: &str = "phone-max";
pub const DEFAULT_FRAME_W: f32 = 440.0;
pub const DEFAULT_FRAME_H: f32 = 956.0;

pub fn device(id: &str) -> Option<Device> {
    DEVICES.iter().copied().find(|d| d.id == id)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub id: u64,
    pub name: String,
    pub device: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub root: Node,
    #[serde(default)]
    pub prompt: String,
    /// A screen the agent is still making: drawn as the original's pulsing skeleton until the
    /// reply fills it (dropped on load if the app closed meanwhile).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pending: bool,
}

impl Frame {
    pub fn new(name: &str, device_id: &str, mut body: Node) -> Frame {
        let d = device(device_id).unwrap_or(DEVICES[3]);
        body.props.width = Size::Fill;
        body.props.height = Size::Fill;
        if body.props.fill.is_empty() {
            body.props.fill = "background".into();
        }
        Frame {
            id: new_id(),
            name: name.to_string(),
            device: d.id.to_string(),
            x: 0.0,
            y: 0.0,
            w: d.w,
            h: d.h,
            root: body,
            prompt: String::new(),
            pending: false,
        }
    }

    pub fn is_desktop(&self) -> bool {
        self.w > 900.0
    }
}

// ---------------------------------------------------------------- components

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub preview: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Axis {
    pub name: String,
    pub options: Vec<String>,
    pub default: usize,
    pub toggle: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Override {
    pub axis: usize,
    pub option: usize,
    pub node: u64,
    pub props: Props,
}

/// A component parameter driving one property of one node inside it (the original's
/// prop bindings: mode direct, visibility_when_present, or a value map).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub param: String,
    pub node: u64,
    /// text, icon, color, fill or visible
    pub prop: String,
    #[serde(default)]
    pub mode: String,
    /// for mode "map": (parameter value, property value); "*" matches anything
    #[serde(default)]
    pub map: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub id: u64,
    pub name: String,
    pub root: Node,
    pub params: Vec<Param>,
    pub axes: Vec<Axis>,
    pub overrides: Vec<Override>,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

/// Copy onto `target` only the properties where `variant` differs from `base`, so overrides
/// of several axes (variant + size + full width...) add up instead of replacing each other.
pub fn patch_props(target: &mut Props, base: &Props, variant: &Props) {
    if base == variant {
        return;
    }
    let (Ok(serde_json::Value::Object(b)), Ok(serde_json::Value::Object(v)), Ok(serde_json::Value::Object(mut t))) = (
        serde_json::to_value(base),
        serde_json::to_value(variant),
        serde_json::to_value(&*target),
    ) else {
        return;
    };
    for (k, val) in v {
        if b.get(&k) != Some(&val) {
            t.insert(k, val);
        }
    }
    if let Ok(p) = serde_json::from_value(serde_json::Value::Object(t)) {
        *target = p;
    }
}

impl Component {
    /// The component tree with the given variant choice applied (one option per axis).
    pub fn resolve(&self, choice: &[usize], params: &[(String, String)]) -> Node {
        let mut root = self.root.clone();
        for (ai, axis) in self.axes.iter().enumerate() {
            let opt = choice.get(ai).copied().unwrap_or(axis.default);
            if opt == axis.default {
                continue;
            }
            for ov in self.overrides.iter().filter(|o| o.axis == ai && o.option == opt) {
                let Some(base) = self.root.find(ov.node) else { continue };
                if let Some(n) = root.find_mut(ov.node) {
                    patch_props(&mut n.props, &base.props, &ov.props);
                }
            }
        }
        // parameter bindings
        for b in &self.bindings {
            let val = params
                .iter()
                .find(|(k, _)| k == &b.param)
                .map(|(_, v)| v.clone())
                .or_else(|| self.params.iter().find(|p| p.name == b.param).map(|p| p.preview.clone()))
                .unwrap_or_default();
            let Some(n) = root.find_mut(b.node) else { continue };
            let val = if b.mode == "map" {
                match b.map.iter().find(|(k, _)| *k == val).or_else(|| b.map.iter().find(|(k, _)| k == "*")) {
                    Some((_, v)) => v.clone(),
                    None => continue,
                }
            } else {
                val
            };
            match b.prop.as_str() {
                "visible" => {
                    n.props.visible = if b.mode == "visible_when_present" {
                        !val.trim().is_empty()
                    } else {
                        val != "false" && !val.is_empty()
                    }
                }
                "text" => n.props.text = val,
                "icon" => n.props.icon = val,
                "color" if !val.is_empty() => n.props.color = val,
                "fill" if !val.is_empty() => n.props.fill = val,
                _ => {}
            }
        }
        // parameter substitution: {name} in text
        root.walk_mut(&mut |n| {
            if n.props.text.contains('{') {
                let mut t = n.props.text.clone();
                for p in &self.params {
                    let val = params
                        .iter()
                        .find(|(k, _)| k == &p.name)
                        .map(|(_, v)| v.clone())
                        .unwrap_or_else(|| p.preview.clone());
                    t = t.replace(&format!("{{{}}}", p.name), &val);
                }
                n.props.text = t;
            }
            if n.props.values.is_empty() && matches!(n.kind, Kind::LineChart | Kind::BarChart) {
                if let Some(p) = self.params.iter().find(|p| p.name.contains("data")) {
                    n.props.values = parse_values(&p.preview);
                }
            }
        });
        root
    }

    pub fn default_choice(&self) -> Vec<usize> {
        self.axes.iter().map(|a| a.default).collect()
    }
}

pub fn parse_values(s: &str) -> Vec<f32> {
    s.split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|x| x.trim().parse::<f32>().ok())
        .collect()
}

// ---------------------------------------------------------------- design

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Design {
    pub id: u64,
    pub name: String,
    pub theme: Theme,
    #[serde(default)]
    pub dark: bool,
    pub frames: Vec<Frame>,
    #[serde(default)]
    pub components: Vec<Component>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub prompts: Vec<String>,
    #[serde(default)]
    pub updated: u64,
    /// The theme the design was made with: the Preset Themes list's "Generated Theme", which
    /// brings it back (the original's theme.restore_generated).
    #[serde(default)]
    pub generated_theme: Option<Theme>,
}

impl Design {
    pub fn new(name: &str, theme: Theme) -> Design {
        Design {
            id: new_id(),
            name: name.to_string(),
            generated_theme: Some(theme.clone()),
            theme,
            dark: false,
            frames: Vec::new(),
            components: Vec::new(),
            comments: Vec::new(),
            prompts: Vec::new(),
            updated: now_secs(),
        }
    }

    pub fn frame(&self, id: u64) -> Option<&Frame> {
        self.frames.iter().find(|f| f.id == id)
    }

    pub fn frame_mut(&mut self, id: u64) -> Option<&mut Frame> {
        self.frames.iter_mut().find(|f| f.id == id)
    }

    pub fn component(&self, id: u64) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }

    pub fn component_mut(&mut self, id: u64) -> Option<&mut Component> {
        self.components.iter_mut().find(|c| c.id == id)
    }

    /// Where the next frame goes: right of the right-most frame.
    pub fn next_frame_pos(&self) -> (f32, f32) {
        let x = self.frames.iter().map(|f| f.x + f.w).fold(f32::MIN, f32::max);
        if x == f32::MIN {
            (0.0, 0.0)
        } else {
            (x + FRAME_GAP, self.frames.iter().map(|f| f.y).fold(f32::MAX, f32::min))
        }
    }

    pub fn add_frame(&mut self, mut f: Frame) -> u64 {
        let (x, y) = self.next_frame_pos();
        f.x = x;
        f.y = y;
        let id = f.id;
        self.frames.push(f);
        id
    }

    pub fn max_id(&self) -> u64 {
        let mut m = self.id;
        for f in &self.frames {
            m = m.max(f.id).max(f.root.max_id());
        }
        for c in &self.components {
            m = m.max(c.id).max(c.root.max_id());
        }
        for c in &self.comments {
            m = m.max(c.id);
        }
        m
    }
}

/// Gap between frames: the original's frame.list gives x = 0, 470, 940… for 440-wide frames.
pub const FRAME_GAP: f32 = 30.0;

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
