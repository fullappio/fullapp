//! Flutter as an agent writes it, read into the format (PLAN_CODE_PROPRE.md, phase 0): `MainAxisAlignment.center`,
//! `Colors.red`, `EdgeInsets.all(8)`, `TextStyle(…)`, `Padding(child: …)`, `Text('Hi')`, `FilledButton(onPressed: …,
//! child: Text('OK'))`, `onTap: () => context.pushNamed('Home')`… Each is turned, where it is written, into what the
//! format keeps (a prop's value, a setting of the widget, the widget's `flows`), before the reader reads it as usual;
//! what the builder has no place for is refused there, with what to write instead. Nothing understood is dropped
//! without a word: an argument it doesn't keep is an error, or a warning when it changes nothing the builder shows.
//!
//! The writer side (`show`) writes values back in these forms, so that what the agent reads is what it may write.

use super::parse::{app_state_read, Arg, Call, Closure, DslError, Expr, ExprKind, Pos, StmtKind};
use crate::model::{Kind, Project};
use serde_json::{json, Value};

// ---------------------------------------------------------------- building expressions

fn ex(pos: Pos, kind: ExprKind) -> Expr {
    Expr { pos, kind }
}

fn s(pos: Pos, text: &str) -> Expr {
    ex(pos, ExprKind::Str(text.into()))
}

/// A number as JSON text (`40`, `0.5`).
fn num(pos: Pos, v: f64) -> Expr {
    ex(pos, ExprKind::Num(number_text(v)))
}

pub(crate) fn number_text(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{}", v as i64) } else { format!("{v}") }
}

fn map(pos: Pos, entries: Vec<(&str, Expr)>) -> Expr {
    ex(pos, ExprKind::Map(entries.into_iter().map(|(k, v)| (k.to_string(), pos, v)).collect()))
}

fn list(pos: Pos, items: Vec<Expr>) -> Expr {
    ex(pos, ExprKind::List(items))
}

fn arg(name: &str, value: Expr) -> Arg {
    Arg { name: name.into(), pos: value.pos, value }
}

fn num_of(e: &Expr) -> Option<f64> {
    match &e.kind {
        ExprKind::Num(n) => n.parse().ok(),
        _ => None,
    }
}

fn str_of(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Str(s) => Some(s),
        _ => None,
    }
}

/// The registry kind a name is, if it is one.
pub(crate) fn registry_kind(name: &str) -> Option<Kind> {
    serde_json::from_value::<Kind>(json!(name)).ok().filter(|k| crate::widgets::spec(*k).is_some())
}

// ---------------------------------------------------------------- colours

/// Flutter's Material colours (`Colors.red`, `Colors.red.shade100`, `Colors.redAccent`): ARGB.
fn material_color(path: &str) -> Option<u32> {
    let rest = path.strip_prefix("Colors.")?;
    let fixed: &[(&str, u32)] = &[
        ("transparent", 0x00000000), ("black", 0xFF000000), ("black87", 0xDD000000), ("black54", 0x8A000000),
        ("black45", 0x73000000), ("black38", 0x61000000), ("black26", 0x42000000), ("black12", 0x1F000000),
        ("white", 0xFFFFFFFF), ("white70", 0xB3FFFFFF), ("white60", 0x99FFFFFF), ("white54", 0x8AFFFFFF),
        ("white38", 0x62FFFFFF), ("white30", 0x4DFFFFFF), ("white24", 0x3DFFFFFF), ("white12", 0x1FFFFFFF), ("white10", 0x1AFFFFFF),
    ];
    if let Some((_, c)) = fixed.iter().find(|(n, _)| *n == rest) {
        return Some(*c);
    }
    let (name, shade) = match rest.split_once('.') {
        Some((n, s)) => (n, s.strip_prefix("shade")?.parse::<u32>().ok()?),
        None => (rest, 0),
    };
    const SHADES: [u32; 10] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900];
    let primaries: &[(&str, [u32; 10])] = &[
        ("red", [0xFFEBEE, 0xFFCDD2, 0xEF9A9A, 0xE57373, 0xEF5350, 0xF44336, 0xE53935, 0xD32F2F, 0xC62828, 0xB71C1C]),
        ("pink", [0xFCE4EC, 0xF8BBD0, 0xF48FB1, 0xF06292, 0xEC407A, 0xE91E63, 0xD81B60, 0xC2185B, 0xAD1457, 0x880E4F]),
        ("purple", [0xF3E5F5, 0xE1BEE7, 0xCE93D8, 0xBA68C8, 0xAB47BC, 0x9C27B0, 0x8E24AA, 0x7B1FA2, 0x6A1B9A, 0x4A148C]),
        ("deepPurple", [0xEDE7F6, 0xD1C4E9, 0xB39DDB, 0x9575CD, 0x7E57C2, 0x673AB7, 0x5E35B1, 0x512DA8, 0x4527A0, 0x311B92]),
        ("indigo", [0xE8EAF6, 0xC5CAE9, 0x9FA8DA, 0x7986CB, 0x5C6BC0, 0x3F51B5, 0x3949AB, 0x303F9F, 0x283593, 0x1A237E]),
        ("blue", [0xE3F2FD, 0xBBDEFB, 0x90CAF9, 0x64B5F6, 0x42A5F5, 0x2196F3, 0x1E88E5, 0x1976D2, 0x1565C0, 0x0D47A1]),
        ("lightBlue", [0xE1F5FE, 0xB3E5FC, 0x81D4FA, 0x4FC3F7, 0x29B6F6, 0x03A9F4, 0x039BE5, 0x0288D1, 0x0277BD, 0x01579B]),
        ("cyan", [0xE0F7FA, 0xB2EBF2, 0x80DEEA, 0x4DD0E1, 0x26C6DA, 0x00BCD4, 0x00ACC1, 0x0097A7, 0x00838F, 0x006064]),
        ("teal", [0xE0F2F1, 0xB2DFDB, 0x80CBC4, 0x4DB6AC, 0x26A69A, 0x009688, 0x00897B, 0x00796B, 0x00695C, 0x004D40]),
        ("green", [0xE8F5E9, 0xC8E6C9, 0xA5D6A7, 0x81C784, 0x66BB6A, 0x4CAF50, 0x43A047, 0x388E3C, 0x2E7D32, 0x1B5E20]),
        ("lightGreen", [0xF1F8E9, 0xDCEDC8, 0xC5E1A5, 0xAED581, 0x9CCC65, 0x8BC34A, 0x7CB342, 0x689F38, 0x558B2F, 0x33691E]),
        ("lime", [0xF9FBE7, 0xF0F4C3, 0xE6EE9C, 0xDCE775, 0xD4E157, 0xCDDC39, 0xC0CA33, 0xAFB42B, 0x9E9D24, 0x827717]),
        ("yellow", [0xFFFDE7, 0xFFF9C4, 0xFFF59D, 0xFFF176, 0xFFEE58, 0xFFEB3B, 0xFDD835, 0xFBC02D, 0xF9A825, 0xF57F17]),
        ("amber", [0xFFF8E1, 0xFFECB3, 0xFFE082, 0xFFD54F, 0xFFCA28, 0xFFC107, 0xFFB300, 0xFFA000, 0xFF8F00, 0xFF6F00]),
        ("orange", [0xFFF3E0, 0xFFE0B2, 0xFFCC80, 0xFFB74D, 0xFFA726, 0xFF9800, 0xFB8C00, 0xF57C00, 0xEF6C00, 0xE65100]),
        ("deepOrange", [0xFBE9E7, 0xFFCCBC, 0xFFAB91, 0xFF8A65, 0xFF7043, 0xFF5722, 0xF4511E, 0xE64A19, 0xD84315, 0xBF360C]),
        ("brown", [0xEFEBE9, 0xD7CCC8, 0xBCAAA4, 0xA1887F, 0x8D6E63, 0x795548, 0x6D4C41, 0x5D4037, 0x4E342E, 0x3E2723]),
        ("grey", [0xFAFAFA, 0xF5F5F5, 0xEEEEEE, 0xE0E0E0, 0xBDBDBD, 0x9E9E9E, 0x757575, 0x616161, 0x424242, 0x212121]),
        ("blueGrey", [0xECEFF1, 0xCFD8DC, 0xB0BEC5, 0x90A4AE, 0x78909C, 0x607D8B, 0x546E7A, 0x455A64, 0x37474F, 0x263238]),
    ];
    let accents: &[(&str, [u32; 4])] = &[
        ("redAccent", [0xFF8A80, 0xFF5252, 0xFF1744, 0xD50000]), ("pinkAccent", [0xFF80AB, 0xFF4081, 0xF50057, 0xC51162]),
        ("purpleAccent", [0xEA80FC, 0xE040FB, 0xD500F9, 0xAA00FF]), ("deepPurpleAccent", [0xB388FF, 0x7C4DFF, 0x651FFF, 0x6200EA]),
        ("indigoAccent", [0x8C9EFF, 0x536DFE, 0x3D5AFE, 0x304FFE]), ("blueAccent", [0x82B1FF, 0x448AFF, 0x2979FF, 0x2962FF]),
        ("lightBlueAccent", [0x80D8FF, 0x40C4FF, 0x00B0FF, 0x0091EA]), ("cyanAccent", [0x84FFFF, 0x18FFFF, 0x00E5FF, 0x00B8D4]),
        ("tealAccent", [0xA7FFEB, 0x64FFDA, 0x1DE9B6, 0x00BFA5]), ("greenAccent", [0xB9F6CA, 0x69F0AE, 0x00E676, 0x00C853]),
        ("lightGreenAccent", [0xCCFF90, 0xB2FF59, 0x76FF03, 0x64DD17]), ("limeAccent", [0xF4FF81, 0xEEFF41, 0xC6FF00, 0xAEEA00]),
        ("yellowAccent", [0xFFFF8D, 0xFFFF00, 0xFFEA00, 0xFFD600]), ("amberAccent", [0xFFE57F, 0xFFD740, 0xFFC400, 0xFFAB00]),
        ("orangeAccent", [0xFFD180, 0xFFAB40, 0xFF9100, 0xFF6D00]), ("deepOrangeAccent", [0xFF9E80, 0xFF6E40, 0xFF3D00, 0xDD2C00]),
    ];
    if let Some((_, v)) = primaries.iter().find(|(n, _)| *n == name) {
        let i = match shade {
            0 => 5,
            350 if name == "grey" => return Some(0xFFD6D6D6),
            850 if name == "grey" => return Some(0xFF303030),
            s => SHADES.iter().position(|x| *x == s)?,
        };
        return Some(0xFF000000 | v[i]);
    }
    if let Some((_, v)) = accents.iter().find(|(n, _)| *n == name) {
        let i = match shade {
            0 | 200 => 1,
            100 => 0,
            400 => 2,
            700 => 3,
            _ => return None,
        };
        return Some(0xFF000000 | v[i]);
    }
    None
}

/// The theme colour a `Theme.of(context)…` member names (`colorScheme.primary` → Primary).
fn theme_color(member: &str) -> Option<&'static str> {
    let m = member.strip_prefix("colorScheme.").unwrap_or(member);
    Some(match m {
        "primary" | "primaryColor" => "Primary",
        "onPrimary" | "onSecondary" | "onTertiary" | "onError" => "Info",
        "primaryContainer" => "Accent 1",
        "secondary" => "Secondary",
        "secondaryContainer" => "Accent 2",
        "tertiary" => "Tertiary",
        "tertiaryContainer" => "Accent 3",
        "error" => "Error",
        "surface" | "cardColor" | "surfaceContainerLowest" | "canvasColor" => "Secondary Background",
        "background" | "scaffoldBackgroundColor" | "surfaceContainer" | "surfaceContainerLow" | "surfaceContainerHigh" => "Primary Background",
        "onSurface" | "onBackground" | "onPrimaryContainer" | "onSecondaryContainer" => "Primary Text",
        "onSurfaceVariant" | "hintColor" => "Secondary Text",
        "outline" | "outlineVariant" | "surfaceVariant" | "surfaceContainerHighest" | "dividerColor" => "Alternate",
        _ => return None,
    })
}

/// The theme text style a `Theme.of(context).textTheme.<name>` is (`titleLarge` → Title Large).
fn theme_text_style(member: &str) -> Option<String> {
    let m = member.strip_prefix("textTheme.")?;
    let names = ["display", "headline", "title", "body", "label"];
    let sizes = ["Large", "Medium", "Small"];
    for n in names {
        for s in sizes {
            if m == format!("{n}{s}") {
                let mut cap = n.to_string();
                cap[..1].make_ascii_uppercase();
                return Some(format!("{cap} {s}"));
            }
        }
    }
    None
}

fn hex_text(argb: u32) -> String {
    match argb >> 24 {
        0xFF => format!("#{:06X}", argb & 0xFFFFFF),
        _ => format!("#{argb:08X}"),
    }
}

/// `Theme.of(context)`.
fn is_theme_of(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Call(c) if c.name == "Theme.of" && c.target.is_none())
}

// ---------------------------------------------------------------- a new widget, as Flutter has it

/// A new widget of the kind as the Dart view compares and completes it (`ai_builder::compact_node_dart`): the
/// builder's, except where Flutter's widget of that name looks otherwise, so that `Container(child: …)` is
/// Flutter's Container: no colour and the size of its child; an Image has square corners; an IconButton no fill;
/// a tile or a text field no placeholder text.
pub(crate) fn dart_template(kind: Kind) -> crate::model::Node {
    let mut n = crate::widgets::template(kind);
    let set = match kind {
        Kind::Container => {
            n.props.width_mode = crate::model::SizeMode::Auto;
            n.props.height_mode = crate::model::SizeMode::Auto;
            json!({ "fillColor": null })
        }
        Kind::Image => json!({ "borderRadius": 0 }),
        Kind::IconButton => json!({ "fillColor": null, "iconColor": "Primary Text" }),
        Kind::ListTile => json!({ "title": "", "subtitle": "", "trailingIcon": "" }),
        Kind::SwitchListTile | Kind::CheckboxListTile => json!({ "title": "", "subtitle": "" }),
        Kind::TextField => json!({ "labelText": "", "prefixIcon": "" }),
        _ => return n,
    };
    if let Value::Object(mut m) = set {
        let _ = crate::widgets::set_agent_props(kind, &mut n.props, &mut m);
    }
    n
}

// ---------------------------------------------------------------- the reader's side

/// What a callback's parameter stands for while its body is read.
#[derive(Clone, Copy, PartialEq)]
enum Param {
    /// The widget's own new value: `{{widget:@self}}`.
    WidgetValue,
    /// A toggle's new state (read by the two flows OnToggledOn / OnToggledOff).
    Toggle,
}

/// The widget value of the widget whose flow holds it, made its id once ids are given (`super::link_self_refs`).
pub(crate) const SELF_REF: &str = "{{widget:@self}}";

pub(crate) struct Lower<'a> {
    pub project: &'a Project,
    pub errors: Vec<DslError>,
    pub warnings: Vec<String>,
}

impl<'a> Lower<'a> {
    pub fn new(project: &'a Project) -> Lower<'a> {
        Lower { project, errors: vec![], warnings: vec![] }
    }

    fn error(&mut self, pos: Pos, message: impl Into<String>) {
        self.errors.push(DslError::at(pos, None, message));
    }

    fn warn(&mut self, pos: Pos, message: impl Into<String>) {
        self.warnings.push(format!("{pos}: {}", message.into()));
    }

    /// A page: its `root: Scaffold(…)` becomes the page's settings and its body the root; every widget is read.
    pub fn page(&mut self, call: &mut Call) {
        let Some(i) = call.args.iter().position(|a| a.name == "root") else { return };
        let root = std::mem::replace(&mut call.args[i].value, ex(call.pos, ExprKind::Invalid));
        let root = match root.kind {
            ExprKind::Call(c) if c.name == "Scaffold" => {
                let (body, settings) = self.scaffold(c);
                for a in settings {
                    if let Some(given) = call.args.iter().find(|b| b.name == a.name) {
                        let at = given.pos;
                        self.error(a.pos, format!("the Scaffold gives the page's {} and Page( gives it too (at {at}): keep one", a.name));
                    } else {
                        call.args.push(a);
                    }
                }
                body
            }
            _ => self.widget_expr(root),
        };
        call.args[i].value = root;
    }

    /// A component: its root is read.
    pub fn component(&mut self, call: &mut Call) {
        if let Some(a) = call.args.iter_mut().find(|a| a.name == "root") {
            let root = std::mem::replace(&mut a.value, ex(a.pos, ExprKind::Invalid));
            a.value = self.widget_expr(root);
        }
    }

    /// A widget written alone (one part of a page).
    pub fn widget_call(&mut self, call: Call) -> Option<Call> {
        self.widget(call)
    }

    fn widget_expr(&mut self, e: Expr) -> Expr {
        match e.kind {
            ExprKind::Call(c) => match self.widget(c) {
                Some(c) => ex(e.pos, ExprKind::Call(c)),
                None => ex(e.pos, ExprKind::Invalid),
            },
            kind => ex(e.pos, kind),
        }
    }

    /// `Scaffold(appBar:, body:, backgroundColor:, …)`: the page's root (its body) and the page's settings.
    fn scaffold(&mut self, mut c: Call) -> (Expr, Vec<Arg>) {
        let mut settings = vec![];
        self.no_positional(&c);
        let mut body = None;
        let mut bar_actions = None;
        let mut fab_widget = None;
        for a in std::mem::take(&mut c.args) {
            match a.name.as_str() {
                "body" => body = Some(a.value),
                "appBar" => {
                    // PreferredSize(preferredSize: Size.fromHeight(h), child: AppBar(…)): the bar's own height.
                    let (bar, height) = match a.value.kind {
                        ExprKind::Call(ps) if ps.name == "PreferredSize" => {
                            let height = match ps.arg("preferredSize").map(|e| &e.kind) {
                                Some(ExprKind::Call(size)) if size.name == "Size.fromHeight" || (size.name == "fromHeight" && size.target.as_ref().is_some_and(|t| matches!(&t.kind, ExprKind::Name(n) if n == "Size"))) => size.positional.first().and_then(num_of),
                                _ => None,
                            };
                            match (ps.args.into_iter().find(|x| x.name == "child").map(|x| x.value.kind), height) {
                                (Some(ExprKind::Call(bar)), Some(h)) if bar.name == "AppBar" => (Some(bar), Some(h)),
                                _ => (None, None),
                            }
                        }
                        ExprKind::Call(bar) if bar.name == "AppBar" => (Some(bar), None),
                        _ => (None, None),
                    };
                    match bar {
                        Some(bar) => {
                            let (m, actions) = self.app_bar(bar);
                            if let Some(mut m) = m {
                                if let (Some(h), ExprKind::Map(entries)) = (height, &mut m.kind) {
                                    entries.retain(|(k, _, _)| k != "appbar_height");
                                    entries.push(("appbar_height".into(), a.pos, num(a.pos, h)));
                                }
                                settings.push(Arg { name: "app_bar".into(), pos: a.pos, value: m });
                            }
                            bar_actions = actions;
                        }
                        None => self.error(a.value.pos, "appBar: the page's app bar is AppBar(title: Text('…'), backgroundColor: …, centerTitle: …), or PreferredSize(preferredSize: Size.fromHeight(56), child: AppBar(…))"),
                    }
                }
                "backgroundColor" => {
                    if let Some(c) = self.color_value(&a.value) {
                        settings.push(Arg { name: "background".into(), pos: a.pos, value: stored_color(a.value.pos, &c) });
                    }
                }
                "floatingActionButton" => match &a.value.kind {
                    ExprKind::Call(fab) if fab.name == "FloatingActionButton" && fab.arg("onPressed").is_none_or(empty_callback) => {
                        let icon = fab.arg("child").and_then(|c| self.icon_name(c));
                        match icon {
                            Some(icon) => settings.push(Arg { name: "fab".into(), pos: a.pos, value: s(a.value.pos, &icon) }),
                            None => self.error(a.value.pos, "floatingActionButton: the page's floating button is FloatingActionButton(onPressed: () {}, child: Icon(Icons.add)): an icon only"),
                        }
                    }
                    ExprKind::Call(fab) if fab.name.starts_with("FloatingActionButton") => {
                        fab_widget = self.floating_button(fab.clone());
                    }
                    _ => self.error(a.value.pos, "floatingActionButton is FloatingActionButton(onPressed: …, child: Icon(Icons.add))"),
                },
                "resizeToAvoidBottomInset" => {
                    if matches!(a.value.kind, ExprKind::Bool(false)) {
                        settings.push(Arg { name: "disable_resize_to_avoid_bottom_inset".into(), pos: a.pos, value: ex(a.value.pos, ExprKind::Bool(true)) });
                    }
                }
                "key" => {}
                other => self.error(a.pos, format!("Scaffold: {other} isn't a setting of the page here (a page has appBar, body, backgroundColor, floatingActionButton); a bottom bar is the pages' nav_item (get_formats('page'))")),
            }
        }
        let body = match body {
            Some(b) => b,
            None => {
                self.error(c.pos, "Scaffold has no body: add body: Column(…)");
                return (ex(c.pos, ExprKind::Invalid), settings);
            }
        };
        // SafeArea(child: …) as the body: the page's own safe area.
        let body = match body.kind {
            ExprKind::Call(sa) if sa.name == "SafeArea" && sa.args.iter().all(|a| a.name == "child") => {
                settings.push(Arg { name: "safe_area".into(), pos: sa.pos, value: ex(sa.pos, ExprKind::Bool(true)) });
                sa.args.into_iter().find(|a| a.name == "child").map(|a| a.value).unwrap_or(ex(sa.pos, ExprKind::Invalid))
            }
            kind => ex(body.pos, kind),
        };
        let mut body = self.widget_expr(body);
        // The app bar's buttons: a Row at the top of the body.
        if let Some((pos, actions)) = bar_actions {
            let mut row = Call::new("Row", pos);
            row.args.push(arg("mainAxisAlignment", ex(pos, ExprKind::Name("MainAxisAlignment.end".into()))));
            row.args.push(arg("children", list(pos, actions)));
            if let (Some(row), ExprKind::Call(b)) = (self.widget(row), &mut body.kind) {
                let row = ex(pos, ExprKind::Call(row));
                match (b.name.as_str(), b.args.iter_mut().find(|a| a.name == "children" || a.name == "child")) {
                    ("Column" | "ListView", Some(a)) => {
                        match &mut a.value.kind {
                            ExprKind::List(items) => items.insert(0, row),
                            _ => {
                                let one = std::mem::replace(&mut a.value, ex(pos, ExprKind::Invalid));
                                a.name = "children".into();
                                a.value = list(pos, vec![row, one]);
                            }
                        }
                    }
                    _ => {
                        let mut inner = std::mem::replace(b, Call::new("Column", pos));
                        set_arg(&mut inner, "flex", num(pos, 1.0));
                        b.args.push(arg("children", list(pos, vec![row, ex(pos, ExprKind::Call(inner))])));
                    }
                }
            }
        }
        // A floating button that does something: over the body, at the bottom end, in a Stack.
        if let Some(fab) = fab_widget {
            let pos = fab.pos;
            if let ExprKind::Call(b) = &mut body.kind {
                let mut inner = std::mem::replace(b, Call::new("Stack", pos));
                set_arg(&mut inner, "width_mode", s(pos, "Fill"));
                set_arg(&mut inner, "height_mode", s(pos, "Fill"));
                b.args.push(arg("children", list(pos, vec![ex(pos, ExprKind::Call(inner)), ex(pos, ExprKind::Call(fab))])));
            }
        }
        (body, settings)
    }

    /// A FloatingActionButton that does something: an IconButton (or a Button with its label) at the bottom end.
    fn floating_button(&mut self, fab: Call) -> Option<Call> {
        let pos = fab.pos;
        self.warn(pos, "floatingActionButton: the page's own floating button has no actions here; this one is a button over the body, at its bottom end (a Stack)");
        let label = fab.arg("label").cloned();
        let mut out = match label {
            Some(l) => {
                let mut b = Call::new("FilledButton.icon", pos);
                b.args.push(arg("label", l));
                for a in &fab.args {
                    if ["icon", "onPressed"].contains(&a.name.as_str()) {
                        b.args.push(a.clone());
                    }
                }
                let mut w = self.widget(b)?;
                set_arg(&mut w, "borderRadius", num(pos, 16.0));
                set_arg(&mut w, "height", num(pos, 56.0));
                set_arg(&mut w, "height_mode", s(pos, "Fixed"));
                w
            }
            None => {
                let mut b = Call::new("IconButton.filled", pos);
                for a in &fab.args {
                    match a.name.as_str() {
                        "child" => b.args.push(Arg { name: "icon".into(), ..a.clone() }),
                        "onPressed" => b.args.push(a.clone()),
                        _ => {}
                    }
                }
                let mut w = self.widget(b)?;
                set_arg(&mut w, "buttonSize", num(pos, 56.0));
                set_arg(&mut w, "borderRadius", num(pos, 16.0));
                w
            }
        };
        for a in &fab.args {
            match a.name.as_str() {
                "backgroundColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "fillColor", s(a.value.pos, &v)); }
                }
                "foregroundColor" => {
                    if let Some(v) = self.color_value(&a.value) {
                        let name = if out.name == "Button" { "color" } else { "iconColor" };
                        set_arg(&mut out, name, s(a.value.pos, &v));
                    }
                }
                "child" | "onPressed" | "icon" | "label" | "tooltip" | "heroTag" | "key" => {}
                other => self.warn(a.pos, format!("FloatingActionButton: {other} isn't kept")),
            }
        }
        set_spec(&mut out, "align_self", "1,1", pos);
        set_arg(&mut out, "padding", list(pos, [0.0, 0.0, 16.0, 16.0].iter().map(|x| num(pos, *x)).collect()));
        Some(out)
    }

    /// `AppBar(…)` as the page's `app_bar` (its stored form, a map).
    fn app_bar(&mut self, bar: Call) -> (Option<Expr>, Option<(Pos, Vec<Expr>)>) {
        let pos = bar.pos;
        let mut actions: Option<(Pos, Vec<Expr>)> = None;
        let mut title_widget: Option<Expr> = None;
        let mut v = serde_json::to_value(crate::model::AppBar::default()).expect("an app bar is JSON");
        // Flutter shows the back arrow when the page can go back.
        v["back_button"] = json!(true);
        let mut ok = true;
        for a in &bar.args {
            match a.name.as_str() {
                "title" => match self.text_of(&a.value) {
                    Some((text, mut style)) => {
                        // The builder's own props on the Text (`Text('…', themeStyle: 'Title Large', color: 'Primary')`).
                        if let ExprKind::Call(t) = &a.value.kind {
                            for x in &t.args {
                                if x.name == "themeStyle" || x.name == "color" {
                                    let value = self.prop_value(Kind::Text, &x.name, x.value.clone());
                                    if let Some(j) = super::expr_json(&value) {
                                        style.push((x.name.clone(), j));
                                    }
                                } else if !["style", "text", "textAlign", "maxLines", "overflow", "key"].contains(&x.name.as_str()) {
                                    self.warn(x.pos, format!("AppBar: the title keeps a theme text style and a colour only; {} isn't kept", x.name));
                                }
                            }
                        }
                        for (k, _) in style.iter().filter(|(k, _)| !["themeStyle", "color"].contains(&k.as_str())) {
                            self.warn(a.pos, format!("AppBar: the title keeps a theme text style and a colour only; its {k} isn't kept: choose the theme's style that has it (style: Theme.of(context).textTheme.headlineMedium)"));
                        }
                        v["title"] = json!(text);
                        if let Some(t) = style.iter().find(|(k, _)| k == "themeStyle").and_then(|(_, x)| x.as_str()) {
                            v["title_style"] = json!(t);
                        }
                        if let Some(c) = style.iter().find(|(k, _)| k == "color").and_then(|(_, x)| x.as_str()) {
                            v["text_color"] = color_json(c);
                        }
                    }
                    None if matches!(&a.value.kind, ExprKind::Call(t) if t.name != "Text") => {
                        self.warn(a.pos, "AppBar: the page's app bar has a text as its title here; this title widget is put at the top of the body, in a Row with the bar's buttons");
                        v["title"] = json!("");
                        let mut expanded = Call::new("Expanded", a.value.pos);
                        expanded.args.push(arg("child", a.value.clone()));
                        title_widget = Some(ex(a.value.pos, ExprKind::Call(expanded)));
                    }
                    None => ok = false,
                },
                "backgroundColor" => match self.color_value(&a.value) {
                    Some(c) => v["fill"] = color_json(&c),
                    None => ok = false,
                },
                "foregroundColor" => match self.color_value(&a.value) {
                    Some(c) => {
                        v["text_color"] = color_json(&c);
                        v["button_color"] = color_json(&c);
                    }
                    None => ok = false,
                },
                // iconTheme: IconThemeData(color: …): the colour of the bar's buttons (its back arrow).
                "iconTheme" => match &a.value.kind {
                    ExprKind::Call(t) if t.name == "IconThemeData" && t.args.iter().all(|x| x.name == "color") && t.arg("color").is_some() => {
                        match self.color_value(t.arg("color").expect("given")) {
                            Some(c) => v["button_color"] = color_json(&c),
                            None => ok = false,
                        }
                    }
                    _ => self.error(a.value.pos, "iconTheme is IconThemeData(color: …): the colour of the bar's buttons"),
                },
                "centerTitle" => match a.value.kind {
                    ExprKind::Bool(b) => v["center_title"] = json!(b),
                    _ => self.error(a.value.pos, "centerTitle is true or false"),
                },
                "elevation" => match num_of(&a.value) {
                    Some(n) => v["elevation"] = json!(n),
                    None => self.error(a.value.pos, "elevation is a number"),
                },
                "toolbarHeight" => match num_of(&a.value) {
                    Some(n) => v["toolbar_height"] = json!(n),
                    None => self.error(a.value.pos, "toolbarHeight is a number"),
                },
                "automaticallyImplyLeading" => match a.value.kind {
                    ExprKind::Bool(b) => v["back_button"] = json!(b),
                    _ => self.error(a.value.pos, "automaticallyImplyLeading is true or false"),
                },
                "leading" => {
                    // the back arrow, written out
                    let back = matches!(&a.value.kind, ExprKind::Call(b) if b.name == "IconButton" || b.name == "BackButton");
                    if back {
                        self.warn(a.pos, "AppBar: leading is read as the page's back arrow (back_button), which goes back");
                        v["back_button"] = json!(true);
                    } else {
                        self.error(a.value.pos, "AppBar's leading is its back arrow only (automaticallyImplyLeading: true)");
                        ok = false;
                    }
                }
                "actions" => match &a.value.kind {
                    ExprKind::List(items) => {
                        if !items.is_empty() {
                            self.warn(a.pos, "AppBar: the page's app bar has no buttons here; its actions are a Row at the top of the body, at its end");
                            actions = Some((a.pos, items.clone()));
                        }
                    }
                    _ => {
                        self.error(a.value.pos, "AppBar's actions are a list of widgets: actions: [IconButton(…)]");
                        ok = false;
                    }
                },
                "key" => {}
                other => {
                    self.error(a.pos, format!("AppBar: {other} isn't a setting of the page's app bar (it has title, backgroundColor, foregroundColor, iconTheme, centerTitle, elevation, toolbarHeight, automaticallyImplyLeading)"));
                    ok = false;
                }
            }
        }
        if let Some(t) = title_widget {
            match &mut actions {
                Some((_, items)) => items.insert(0, t),
                None => actions = Some((t.pos, vec![t])),
            }
        }
        (ok.then(|| json_expr(pos, &v)), actions)
    }

    fn no_positional(&mut self, c: &Call) {
        for p in &c.positional {
            self.error(p.pos, format!("positional argument: {}'s arguments are named", c.name));
        }
    }

    /// A widget of the text, in the format: a kind of the registry with its props, settings and flows.
    fn widget(&mut self, c: Call) -> Option<Call> {
        let mut w = self.widget_inner(c)?;
        fixed_sizes(&mut w);
        Some(w)
    }

    fn widget_inner(&mut self, c: Call) -> Option<Call> {
        let name = c.name.clone();
        match name.as_str() {
            "Padding" | "Center" | "Align" | "Expanded" | "Flexible" | "Opacity" | "Visibility" | "SafeArea"
            | "SingleChildScrollView" | "GestureDetector" | "InkWell" | "ClipRRect" | "ClipOval" => self.wrapper(c),
            "SizedBox" | "SizedBox.square" | "SizedBox.expand" if c.arg("child").is_some() => self.wrapper(c),
            "SizedBox" | "SizedBox.square" => self.space(c),
            "Text" => self.text(c),
            "Icon" => self.icon(c),
            "FilledButton" | "ElevatedButton" | "OutlinedButton" | "TextButton" | "FilledButton.icon" | "ElevatedButton.icon"
            | "OutlinedButton.icon" | "TextButton.icon" | "FilledButton.tonal" => self.button(c),
            "IconButton" | "IconButton.filled" | "IconButton.outlined" => self.icon_button(c),
            "CircleAvatar" => self.circle_avatar(c),
            "Image.network" | "Image.asset" | "Image" => self.image(c),
            "Container" | "DecoratedBox" => self.container(c),
            "Card" => self.card(c),
            "ListTile" | "SwitchListTile" | "CheckboxListTile" => self.list_tile(c),
            "TextField" | "TextFormField" => self.text_field(c),
            "Switch" | "Switch.adaptive" | "Checkbox" => self.toggle(c),
            "Slider" | "Slider.adaptive" => self.slider(c),
            "DropdownButton" | "DropdownButtonFormField" | "DropdownMenu" => self.dropdown(c),
            "Divider" | "VerticalDivider" => self.divider(c),
            "ListView" | "GridView" | "GridView.count" => self.list(c),
            "LinearProgressIndicator" | "CircularProgressIndicator" => self.progress(c),
            "Column" | "Row" | "Stack" | "Wrap" | "Spacer" => self.flex(c),
            "ActionChip" | "Chip" => self.chip(c),
            "ExpansionTile" => self.expansion_tile(c),
            "ListView.builder" | "ListView.separated" | "GridView.builder" => {
                self.error(c.pos, format!("{name}: a list built from data is the list's generated children: ListView(inspector: {{'dynamic': …}}, children: [the item]) (get_formats('dynamic')); a fixed list is ListView(children: [...])"));
                None
            }
            "Scaffold" => {
                self.error(c.pos, "a Scaffold is the page itself: only Page(root: Scaffold(…)) has one; here write its body");
                None
            }
            "AppBar" => {
                self.error(c.pos, "an AppBar is the page's: Page(root: Scaffold(appBar: AppBar(…), body: …))");
                None
            }
            _ => {
                if let Some(kind) = registry_kind(&name) {
                    return self.kind_widget(kind, c);
                }
                if let Some(hint) = flutter_hint(&name) {
                    self.error(c.pos, format!("{name} isn't a widget of the builder: {hint}"));
                    return None;
                }
                // The reader says it's unknown, with the nearest kind.
                Some(c)
            }
        }
    }

    /// A widget whose kind is the registry's, written with Flutter's forms or the format's: its values, callbacks
    /// and children read.
    fn kind_widget(&mut self, kind: Kind, mut c: Call) -> Option<Call> {
        let mut out = Call::new(&c.name, c.pos);
        let positional = std::mem::take(&mut c.positional);
        if let Some(first) = positional.first() {
            // Text('…'), Icon(Icons.x): the kind's first prop (the reader refuses the others).
            let main = match kind {
                Kind::Text | Kind::Button => Some("text"),
                Kind::Icon | Kind::IconButton => Some("icon"),
                Kind::Image | Kind::CircleImage => Some("path"),
                _ => None,
            };
            match main {
                Some(n) if positional.len() == 1 => {
                    let v = self.prop_value(kind, n, first.clone());
                    out.args.push(arg(n, v));
                }
                _ => out.positional = positional,
            }
        }
        let mut flows = vec![];
        for a in std::mem::take(&mut c.args) {
            self.kind_arg(kind, a, &mut out, &mut flows);
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// One argument of a registry widget: children read, callbacks into flows, Flutter values into the prop's.
    fn kind_arg(&mut self, kind: Kind, a: Arg, out: &mut Call, flows: &mut Vec<Expr>) {
        match a.name.as_str() {
            "children" if !matches!(a.value.kind, ExprKind::List(_) | ExprKind::Invalid) => {
                self.error(a.value.pos, "children made from data (.map(…).toList(), List.generate…) are the widget's generated children: the first child repeated for each item of a list variable, ListView(inspector: {'dynamic': {'variable': 'item', 'value': {'source': 'AppState', 'name': 'items'}}}, children: [the item]) (get_formats('dynamic'))");
            }
            "child" | "children" | "root" => {
                let value = match a.value.kind {
                    ExprKind::List(items) => list(a.value.pos, items.into_iter().map(|x| self.widget_expr(x)).collect()),
                    kind => self.widget_expr(ex(a.value.pos, kind)),
                };
                out.args.push(Arg { value, ..a });
            }
            name if callback_trigger(kind, name).is_some() => {
                if let ExprKind::Closure(f) = &a.value.kind {
                    flows.extend(self.callback(kind, name, f, a.value.pos));
                } else if matches!(a.value.kind, ExprKind::Null) {
                    // onPressed: null, a disabled button: nothing to do.
                } else {
                    self.error(a.value.pos, format!("{name} is a function: {name}: () => context.pushNamed('Page'), or {name}: () {{ … }}"));
                }
            }
            "key" | "semanticLabel" | "tooltip" | "heroTag" | "mainAxisSize" | "shrinkWrap" | "textDirection" | "clipBehavior" if !crate::widgets::agent_names(kind).contains(&a.name) => {
                self.ignored(&a, kind);
            }
            "style" if kind == Kind::Text => {
                let (props, ok) = self.text_style(&a.value);
                if ok { out.args.extend(props); }
            }
            "controller" => {
                self.error(a.value.pos, "controller: a widget's value is read by the actions as {{widget:<name>}}: remove controller and give the widget a name: (name: 'email'), then '{{widget:email}}' in an action (get_formats('actions'))");
            }
            "padding" | "margin" => {
                let value = self.value(&a.value);
                out.args.push(Arg { value, ..a });
            }
            "width" | "height" => self.size(out, &a),
            _ => {
                // Flutter's name of a prop the builder names otherwise (`Button(backgroundColor: …)` is its fillColor).
                let name = match flutter_prop_name(kind, &a.name) {
                    Some(own) if !crate::widgets::agent_names(kind).contains(&a.name) => own.to_string(),
                    _ => a.name.clone(),
                };
                let value = self.prop_value(kind, &name, a.value);
                out.args.push(Arg { name, pos: a.pos, value });
            }
        }
    }

    /// An argument left aside: a warning when it changes nothing the builder keeps.
    fn ignored(&mut self, a: &Arg, kind: Kind) {
        match a.name.as_str() {
            "key" | "textDirection" | "heroTag" => {}
            "mainAxisSize" | "shrinkWrap" => {
                if matches!(&a.value.kind, ExprKind::Name(n) if n.ends_with(".min")) || matches!(a.value.kind, ExprKind::Bool(true)) {
                    self.warn(a.pos, format!("{kind:?}: {} isn't kept (the builder sizes it as its children and its own width / height settings)", a.name));
                }
            }
            other => self.warn(a.pos, format!("{kind:?}: {other} isn't kept (the builder has no such setting)")),
        }
    }

    /// The flows read from callbacks, put in the widget's `flows` (after those it gives itself).
    fn add_flows(&mut self, out: &mut Call, flows: Vec<Expr>) {
        if flows.is_empty() {
            return;
        }
        match out.args.iter_mut().find(|a| a.name == "flows") {
            Some(a) => match &mut a.value.kind {
                ExprKind::List(items) => items.extend(flows),
                _ => self.error(a.value.pos, "flows is a list; the callbacks (onTap…) are added to it"),
            },
            None => {
                let pos = flows[0].pos;
                out.args.push(arg("flows", list(pos, flows)));
            }
        }
    }

    /// width / height: a number, or double.infinity for the whole space (`width_mode: 'Fill'`).
    fn size(&mut self, out: &mut Call, a: &Arg) {
        let mode = format!("{}_mode", a.name);
        match &a.value.kind {
            ExprKind::Name(n) if n == "double.infinity" => out.args.push(Arg { name: mode, pos: a.pos, value: s(a.value.pos, "Fill") }),
            ExprKind::Num(_) => out.args.push(a.clone()),
            ExprKind::Computed(_) | ExprKind::Member(..) => {
                self.error(a.value.pos, format!("a computed {} isn't kept: write a number, double.infinity for all the space ({}_mode: 'Fill'), or a share of the screen as a percentage: {}: 80, spec: {{'{}_unit': '%'}}", a.name, a.name, a.name, a.name));
            }
            _ => {
                let value = self.value(&a.value);
                out.args.push(Arg { name: a.name.clone(), pos: a.pos, value });
            }
        }
    }

    /// The value of a prop of `kind`, from a Flutter value: a colour, a choice, a number, an app state read…
    fn prop_value(&mut self, kind: Kind, prop: &str, e: Expr) -> Expr {
        let spec = crate::widgets::spec(kind).and_then(|s| s.props.iter().find(|p| p.name == prop));
        let ty = spec.map(|p| p.ty);
        match (&e.kind, ty) {
            (ExprKind::Name(n), Some(crate::widgets::PropType::Text)) if n.starts_with("Icons.") => s(e.pos, &n["Icons.".len()..]),
            (ExprKind::Call(c), Some(crate::widgets::PropType::Text)) if c.name == "Icon" => match self.icon_name(&e) {
                Some(i) => s(e.pos, &i),
                None => ex(e.pos, ExprKind::Invalid),
            },
            (ExprKind::Name(n), Some(crate::widgets::PropType::Choice(choices))) => {
                let last = n.rsplit('.').next().unwrap_or(n);
                match choices.iter().find(|c| c.eq_ignore_ascii_case(last)) {
                    Some(c) => s(e.pos, c),
                    None => {
                        self.error(e.pos, format!("{prop} can't be {n}: it is one of {}", choices.join(", ")));
                        ex(e.pos, ExprKind::Invalid)
                    }
                }
            }
            (_, Some(crate::widgets::PropType::Color)) if !matches!(e.kind, ExprKind::Str(_) | ExprKind::Null) => match self.color_value(&e) {
                Some(c) => s(e.pos, &c),
                None => ex(e.pos, ExprKind::Invalid),
            },
            (_, Some(crate::widgets::PropType::Integer)) if prop == "fontWeight" => self.value(&e),
            _ => {
                if let Some(variable) = self.state_read(&e) {
                    if spec.is_some_and(|p| p.ty == crate::widgets::PropType::Text) {
                        return s(e.pos, &format!("{{{{{variable}}}}}"));
                    }
                    // The key the prop is bound under (`widgets::binding_keys`); a prop without one is written as it is.
                    let key = spec.and_then(|p| p.binding).or_else(|| crate::widgets::has_binding(kind, prop).then_some(prop));
                    match key {
                        Some(key) => self.error(e.pos, format!("{prop} set from the app state variable {variable}: write the prop's binding, bindings: {{'{key}': {{'source': 'AppState', 'name': '{variable}'}}}} (get_formats('bindings'))")),
                        None => self.error(e.pos, format!("{prop} can't come from a variable (the app state variable {variable}): a {kind:?} binds {} (get_schema's bindable)", crate::widgets::binding_keys(kind).iter().filter(|k| !k.starts_with("sem_")).cloned().collect::<Vec<_>>().join(", "))),
                    }
                    return ex(e.pos, ExprKind::Invalid);
                }
                self.value(&e)
            }
        }
    }

    /// The app state variable a value reads (`context.watch<AppState>().name`…).
    fn state_read(&self, e: &Expr) -> Option<String> {
        app_state_read(&expr_text(e)?)
    }

    /// A Flutter value as a literal of the format: an enum constant as its name, `Colors.x` / `Color(…)` as
    /// '#RRGGBB', `EdgeInsets.*` as [start, top, end, bottom], `BorderRadius.circular(r)` as r, `FontWeight.bold` as
    /// 700, `Duration(…)` as milliseconds; lists and maps item by item. Anything else is left for the reader.
    fn value(&mut self, e: &Expr) -> Expr {
        let pos = e.pos;
        match &e.kind {
            ExprKind::List(items) => list(pos, items.iter().map(|x| self.value(x)).collect()),
            ExprKind::Map(entries) => ex(pos, ExprKind::Map(entries.iter().map(|(k, at, x)| (k.clone(), *at, self.value(x))).collect())),
            ExprKind::Name(n) => {
                if let Some(c) = material_color(n) {
                    return s(pos, &hex_text(c));
                }
                if let Some(w) = font_weight(n) {
                    return num(pos, w as f64);
                }
                match n.as_str() {
                    "EdgeInsets.zero" | "EdgeInsetsDirectional.zero" => return list(pos, vec![num(pos, 0.0); 4]),
                    "BorderRadius.zero" => return num(pos, 0.0),
                    _ => {}
                }
                if let Some((ty, v)) = n.split_once('.') {
                    if ENUMS.contains(&ty) && !v.contains('.') {
                        return s(pos, v);
                    }
                    if ty == "Icons" {
                        return s(pos, v);
                    }
                }
                ex(pos, e.kind.clone())
            }
            ExprKind::Call(c) => {
                if let Some(p) = self.edge_insets(c) {
                    return p;
                }
                match c.name.as_str() {
                    "BorderRadius.circular" | "Radius.circular" => match c.positional.first().and_then(num_of) {
                        Some(r) => return num(pos, r),
                        None => {}
                    },
                    "BorderRadius.all" => {
                        if let Some(r) = c.positional.first().map(|x| self.value(x)).and_then(|x| num_of(&x)) {
                            return num(pos, r);
                        }
                    }
                    "Duration" => {
                        let mut ms = 0.0;
                        for a in &c.args {
                            let n = num_of(&a.value).unwrap_or(0.0);
                            ms += n * match a.name.as_str() { "milliseconds" => 1.0, "seconds" => 1000.0, "minutes" => 60000.0, _ => 0.0 };
                        }
                        return num(pos, ms);
                    }
                    _ => {}
                }
                if let Some(color) = self.color_call(e) {
                    return s(pos, &color);
                }
                ex(pos, e.kind.clone())
            }
            ExprKind::Member(..) => {
                if let Some(c) = self.theme_member_color(e) {
                    return s(pos, &c);
                }
                ex(pos, e.kind.clone())
            }
            _ => ex(pos, e.kind.clone()),
        }
    }

    /// `EdgeInsets.all(8)`, `.symmetric(horizontal: 16, vertical: 8)`, `.only(left: 4)`, `.fromLTRB(1, 2, 3, 4)`,
    /// `EdgeInsetsDirectional.only(start: 4)`: [start, top, end, bottom].
    fn edge_insets(&mut self, c: &Call) -> Option<Expr> {
        let pos = c.pos;
        let named = |n: &str| c.arg(n).and_then(num_of).unwrap_or(0.0);
        let v = match c.name.as_str() {
            "EdgeInsets.all" | "EdgeInsetsDirectional.all" => {
                let a = c.positional.first().and_then(num_of)?;
                [a, a, a, a]
            }
            "EdgeInsets.symmetric" | "EdgeInsetsDirectional.symmetric" => {
                let (h, v) = (named("horizontal"), named("vertical"));
                [h, v, h, v]
            }
            "EdgeInsets.only" => [named("left"), named("top"), named("right"), named("bottom")],
            "EdgeInsetsDirectional.only" => [named("start"), named("top"), named("end"), named("bottom")],
            "EdgeInsets.fromLTRB" | "EdgeInsetsDirectional.fromSTEB" => {
                let n: Vec<f64> = c.positional.iter().filter_map(num_of).collect();
                if n.len() != 4 {
                    return None;
                }
                [n[0], n[1], n[2], n[3]]
            }
            _ => return None,
        };
        Some(list(pos, v.iter().map(|x| num(pos, *x)).collect()))
    }

    /// A colour of the text as the props take it: '#RRGGBB' / '#AARRGGBB' or a theme colour's name. None (said)
    /// when it isn't one.
    fn color_value(&mut self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Str(s) => Some(s.clone()),
            ExprKind::Name(n) => match material_color(n) {
                Some(c) => Some(hex_text(c)),
                None => {
                    self.error(e.pos, format!("{n} isn't a colour FullApp knows: write Colors.<name> (Colors.red, Colors.grey.shade300), Color(0xFFRRGGBB), a theme colour (Theme.of(context).colorScheme.primary or its name 'Primary')"));
                    None
                }
            },
            ExprKind::Call(_) => match self.color_call(e) {
                Some(c) => Some(c),
                None => {
                    self.error(e.pos, "this colour isn't one FullApp can keep: write Colors.<name>, Color(0xFFRRGGBB), a theme colour (Theme.of(context).colorScheme.primary) or .withOpacity(x) on one of those");
                    None
                }
            },
            ExprKind::Member(..) => match self.theme_member_color(e) {
                Some(c) => Some(c),
                None => {
                    self.error(e.pos, format!("{} isn't a theme colour FullApp has: the theme colours are colorScheme.primary, secondary, tertiary, error, surface, onSurface, onPrimary, outline… or a name ('Primary Text')", expr_text(e).unwrap_or_default()));
                    None
                }
            },
            ExprKind::Null => Some(String::new()),
            _ => {
                self.error(e.pos, "a colour here is Colors.<name>, Color(0xFFRRGGBB) or a theme colour (Theme.of(context).colorScheme.primary)");
                None
            }
        }
    }

    /// `Color(0xFF…)`, `Color.fromARGB(a, r, g, b)`, `Color.fromRGBO(r, g, b, o)`, `x.withOpacity(o)` /
    /// `x.withValues(alpha: o)` / `x.withAlpha(a)` on a colour with its own value.
    fn color_call(&mut self, e: &Expr) -> Option<String> {
        let ExprKind::Call(c) = &e.kind else { return None };
        let n: Vec<f64> = c.positional.iter().filter_map(num_of).collect();
        let argb = match c.name.as_str() {
            "Color" if n.len() == 1 => n[0] as u32,
            "Color.fromARGB" if n.len() == 4 => ((n[0] as u32) << 24) | ((n[1] as u32) << 16) | ((n[2] as u32) << 8) | n[3] as u32,
            "Color.fromRGBO" if n.len() == 4 => (((n[3] * 255.0).round() as u32) << 24) | ((n[0] as u32) << 16) | ((n[1] as u32) << 8) | n[2] as u32,
            "withOpacity" | "withValues" | "withAlpha" => {
                let base = c.target.as_deref().and_then(|t| self.base_argb(t))?;
                let alpha = match c.name.as_str() {
                    "withOpacity" => (c.positional.first().and_then(num_of)? * 255.0).round() as u32,
                    "withValues" => (c.arg("alpha").and_then(num_of)? * 255.0).round() as u32,
                    _ => c.positional.first().and_then(num_of)? as u32,
                };
                (base & 0xFFFFFF) | (alpha.min(255) << 24)
            }
            name if name.ends_with(".withOpacity") || name.ends_with(".withAlpha") || name.ends_with(".withValues") => {
                let (path, method) = name.rsplit_once('.')?;
                let base = material_color(path)?;
                let alpha = match method {
                    "withOpacity" => (c.positional.first().and_then(num_of)? * 255.0).round() as u32,
                    "withValues" => (c.arg("alpha").and_then(num_of)? * 255.0).round() as u32,
                    _ => c.positional.first().and_then(num_of)? as u32,
                };
                (base & 0xFFFFFF) | (alpha.min(255) << 24)
            }
            _ => return None,
        };
        Some(hex_text(argb))
    }

    fn base_argb(&mut self, e: &Expr) -> Option<u32> {
        match &e.kind {
            ExprKind::Name(n) => material_color(n),
            // A theme colour with an opacity: its light value (a stored colour has no theme and opacity at once).
            ExprKind::Member(..) => {
                let name = self.theme_member_color(e)?;
                let c = self.project.theme.colors.iter().find(|c| c.name == name)?.light;
                self.warn(e.pos, format!("{} with an opacity is read as the theme colour's light value ('{name}'), which doesn't follow dark mode", expr_text(e).unwrap_or_default()));
                Some(((c[3] as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32)
            }
            ExprKind::Call(_) => {
                let hex = self.color_call(e)?;
                let h = hex.trim_start_matches('#');
                let v = u32::from_str_radix(h, 16).ok()?;
                Some(if h.len() == 6 { 0xFF000000 | v } else { v })
            }
            _ => None,
        }
    }

    /// `Theme.of(context).colorScheme.primary`, `Theme.of(context).primaryColor`: the theme colour's name.
    /// Also a colour of the project's theme by its name in lowerCamelCase (`colorScheme.secondaryBackground`,
    /// `colorScheme.accent1`), as FlutterFlow's theme names them.
    fn theme_member_color(&self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Member(target, member) if is_theme_of(target) => theme_color(member).map(str::to_string).or_else(|| {
                let m = member.strip_prefix("colorScheme.").unwrap_or(member);
                let key = |n: &str| n.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
                self.project.theme.colors.iter().find(|c| key(&c.name) == key(m)).map(|c| c.name.clone())
            }),
            _ => None,
        }
    }

    /// An icon's name: `Icon(Icons.home)`, `Icons.home`, `const Icon(Icons.home, …)` (its other settings refused).
    fn icon_name(&mut self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Name(n) if n.starts_with("Icons.") => Some(n["Icons.".len()..].into()),
            ExprKind::Str(s) => Some(s.clone()),
            ExprKind::Call(c) if c.name == "Icon" => match c.positional.first().map(|p| &p.kind) {
                Some(ExprKind::Name(n)) if n.starts_with("Icons.") => Some(n["Icons.".len()..].into()),
                _ => match c.arg("icon").and_then(str_of) {
                    Some(i) => Some(i.into()),
                    None => {
                        self.error(e.pos, "an icon is Icon(Icons.<name>)");
                        None
                    }
                },
            },
            _ => None,
        }
    }

    /// `Icon(…)`'s own settings besides its icon: size and colour, as (name, value).
    fn icon_settings(&mut self, e: &Expr) -> (Option<Expr>, Option<Expr>) {
        let ExprKind::Call(c) = &e.kind else { return (None, None) };
        let size = c.arg("size").map(|x| self.value(x));
        let color = c.arg("color").and_then(|x| self.color_value(x)).map(|v| s(e.pos, &v));
        (size, color)
    }

    /// A text widget's text and style: `Text('Hi', style: …)` → ('Hi', [(prop, value)]). None when it isn't a Text.
    fn text_of(&mut self, e: &Expr) -> Option<(String, Vec<(String, Value)>)> {
        let ExprKind::Call(c) = &e.kind else { return None };
        if c.name != "Text" {
            return None;
        }
        let text = match c.positional.first() {
            Some(p) => match &p.kind {
                ExprKind::Str(s) => s.clone(),
                _ => match self.state_read(p) {
                    Some(v) => format!("{{{{{v}}}}}"),
                    None => {
                        self.computed_text(p);
                        return None;
                    }
                },
            },
            None => c.arg("text").and_then(str_of).unwrap_or_default().to_string(),
        };
        let mut style = vec![];
        if let Some(st) = c.arg("style") {
            let (props, _) = self.text_style(st);
            for a in props {
                if let Some(v) = super::expr_json(&a.value) {
                    style.push((a.name, v));
                }
            }
        }
        for a in &c.args {
            if ["textAlign", "maxLines", "overflow"].contains(&a.name.as_str()) {
                let v = self.prop_value(Kind::Text, &a.name, a.value.clone());
                if let Some(v) = super::expr_json(&v) {
                    style.push((a.name.clone(), v));
                }
            }
        }
        Some((text, style))
    }

    fn computed_text(&mut self, p: &Expr) {
        let what = match &p.kind {
            ExprKind::Computed(w) => w.clone(),
            _ => expr_text(p).unwrap_or_else(|| "a Dart value".into()),
        };
        self.error(p.pos, format!("a text here is written as it is ('Hello'); {what} isn't kept: a variable of the project is '{{{{name}}}}' in the text ('Hello {{{{userName}}}}'), a computed text a custom function's (get_formats('bindings'))"));
    }

    /// `TextStyle(fontSize:, fontWeight:, color:, …)`, `Theme.of(context).textTheme.titleLarge` and its
    /// `.copyWith(…)`: the Text props they are. The props, and whether all was read.
    fn text_style(&mut self, e: &Expr) -> (Vec<Arg>, bool) {
        let mut out = vec![];
        let mut ok = true;
        let pos = e.pos;
        let fields: Option<&Call> = match &e.kind {
            ExprKind::Call(c) if c.name == "TextStyle" => Some(c),
            ExprKind::Call(c) if c.name == "copyWith" || c.name == "merge" => {
                match c.target.as_deref() {
                    Some(t) => {
                        let (base, base_ok) = self.text_style(t);
                        out.extend(base);
                        ok &= base_ok;
                    }
                    None => ok = false,
                }
                Some(c)
            }
            ExprKind::Member(target, member) if is_theme_of(target) => {
                match theme_text_style(member) {
                    Some(t) => out.push(arg("themeStyle", s(pos, &t))),
                    None => {
                        self.error(pos, format!("{member} isn't a text style of the theme: textTheme.displayLarge … labelSmall"));
                        ok = false;
                    }
                }
                None
            }
            ExprKind::Name(n) if n.starts_with("GoogleFonts.") => {
                self.error(pos, "GoogleFonts: a font is fontFamily: 'Inter' in a TextStyle (the fonts of the project's theme)");
                return (out, false);
            }
            _ => {
                self.error(pos, "style is a TextStyle(fontSize: 18, fontWeight: FontWeight.bold, color: …) or Theme.of(context).textTheme.titleLarge");
                return (out, false);
            }
        };
        let Some(c) = fields else { return (out, ok) };
        for a in &c.args {
            let (name, value) = match a.name.as_str() {
                "fontSize" | "letterSpacing" | "fontFamily" => (a.name.as_str(), self.value(&a.value)),
                "height" => ("lineHeight", self.value(&a.value)),
                "fontWeight" => ("fontWeight", self.value(&a.value)),
                "color" => match self.color_value(&a.value) {
                    Some(c) => ("color", s(a.value.pos, &c)),
                    None => {
                        ok = false;
                        continue;
                    }
                },
                "fontStyle" => match &a.value.kind {
                    ExprKind::Name(n) if n == "FontStyle.italic" => ("italic", ex(a.value.pos, ExprKind::Bool(true))),
                    ExprKind::Name(n) if n == "FontStyle.normal" => ("italic", ex(a.value.pos, ExprKind::Bool(false))),
                    _ => {
                        self.error(a.value.pos, "fontStyle is FontStyle.italic or FontStyle.normal");
                        ok = false;
                        continue;
                    }
                },
                "decoration" => match &a.value.kind {
                    ExprKind::Name(n) if n == "TextDecoration.underline" => ("underline", ex(a.value.pos, ExprKind::Bool(true))),
                    ExprKind::Name(n) if n == "TextDecoration.lineThrough" => ("lineThrough", ex(a.value.pos, ExprKind::Bool(true))),
                    ExprKind::Name(n) if n == "TextDecoration.none" => continue,
                    _ => {
                        self.error(a.value.pos, "decoration is TextDecoration.underline or TextDecoration.lineThrough");
                        ok = false;
                        continue;
                    }
                },
                "inherit" | "textBaseline" | "leadingDistribution" | "decorationColor" | "decorationStyle" | "decorationThickness" => {
                    self.warn(a.pos, format!("TextStyle: {} isn't kept (the builder has no such setting)", a.name));
                    continue;
                }
                other => {
                    self.error(a.pos, format!("TextStyle: {other} isn't a text setting of the builder (fontSize, fontWeight, color, fontStyle, decoration, letterSpacing, height, fontFamily)"));
                    ok = false;
                    continue;
                }
            };
            out.retain(|x: &Arg| x.name != name);
            out.push(Arg { name: name.into(), pos: a.pos, value });
        }
        for p in &c.positional {
            self.error(p.pos, "TextStyle's arguments are named");
            ok = false;
        }
        (out, ok)
    }

    // ------------------------------------------------------------ wrappers and settings

    /// `Padding`, `Center`, `Align`, `Expanded`, `Flexible`, `SizedBox`, `Opacity`, `Visibility`, `SafeArea`,
    /// `SingleChildScrollView`, `GestureDetector` / `InkWell`, `ClipRRect`: settings of the widget they hold.
    fn wrapper(&mut self, mut c: Call) -> Option<Call> {
        self.no_positional(&c);
        let Some(i) = c.args.iter().position(|a| a.name == "child") else {
            self.error(c.pos, format!("{} has no child: it is a setting of the widget it holds ({}(child: Text(…)))", c.name, c.name));
            return None;
        };
        let child = c.args.remove(i);
        if c.name == "Padding" && c.arg("padding").is_none() {
            self.error(c.pos, "Padding has no padding: add padding: EdgeInsets.all(8)");
            return None;
        }
        if c.name == "Align" && c.arg("alignment").is_none() {
            c.args.push(arg("alignment", ex(c.pos, ExprKind::Name("Alignment.center".into()))));
        }
        let child = match child.value.kind {
            ExprKind::Call(inner) => self.widget(inner)?,
            ExprKind::Invalid => return None,
            _ => {
                self.error(child.value.pos, "child is a widget: child: Text(…)");
                return None;
            }
        };
        let mut w = child;
        let kind = registry_kind(&w.name);
        let name = c.name.clone();
        let mut flows = vec![];
        for a in std::mem::take(&mut c.args) {
            let at = a.value.pos;
            match (name.as_str(), a.name.as_str()) {
                (_, "key") => {}
                ("Padding", "padding") | ("SingleChildScrollView", "padding") => {
                    let v = self.value(&a.value);
                    let Some(p) = padding_of(&v) else {
                        self.error(at, "padding is EdgeInsets.all(8), EdgeInsets.symmetric(…), EdgeInsets.only(…) or EdgeInsets.fromLTRB(…)");
                        continue;
                    };
                    self.add_padding(&mut w, kind, p, at, &name);
                }
                ("Align", "alignment") => match alignment_of(&a.value) {
                    Some((x, y)) => set_spec(&mut w, "align_self", &format!("{},{}", number_text(x), number_text(y)), at),
                    None => self.error(at, "alignment is Alignment.center, Alignment.topLeft … or Alignment(x, y)"),
                },
                ("Align", "widthFactor") | ("Align", "heightFactor") | ("Center", "widthFactor") | ("Center", "heightFactor") => {
                    self.error(a.pos, format!("{name}: {} isn't a setting of the builder", a.name));
                }
                ("Expanded", "flex") | ("Flexible", "flex") => match num_of(&a.value) {
                    Some(n) => set_arg(&mut w, "flex", num(at, n)),
                    None => self.error(at, "flex is a whole number"),
                },
                ("Flexible", "fit") => match &a.value.kind {
                    ExprKind::Name(n) if n == "FlexFit.tight" => set_arg(&mut w, "flexible", ex(at, ExprKind::Bool(false))),
                    ExprKind::Name(n) if n == "FlexFit.loose" => {}
                    _ => self.error(at, "fit is FlexFit.loose or FlexFit.tight"),
                },
                ("SizedBox", "width") | ("SizedBox", "height") | ("SizedBox.square", "dimension") => {
                    let axes: Vec<&str> = if a.name == "dimension" { vec!["width", "height"] } else { vec![a.name.as_str()] };
                    for axis in axes {
                        let a2 = Arg { name: axis.to_string(), pos: a.pos, value: a.value.clone() };
                        w.args.retain(|x| x.name != axis && x.name != format!("{axis}_mode"));
                        self.size(&mut w, &a2);
                    }
                }
                ("Opacity", "opacity") => match num_of(&a.value) {
                    Some(o) => set_arg(&mut w, "opacity", json_expr(at, &json!({ "animation": null, "value": { "ty": "Double", "value": format!("{o:?}"), "variable": null } }))),
                    None => self.error(at, "opacity is a number from 0 to 1"),
                },
                ("Visibility", "visible") => match &a.value.kind {
                    ExprKind::Bool(b) => set_arg(&mut w, "visible", ex(at, ExprKind::Bool(*b))),
                    _ => match self.state_read(&a.value) {
                        Some(v) => set_bindings(&mut w, "visible", &v, at),
                        None => self.error(at, "visible is true, false or an app state variable (context.watch<AppState>().showDetails); a condition: bindings: {'visible': …} (get_formats('bindings'))"),
                    },
                },
                ("SingleChildScrollView", "scrollDirection") => {}
                ("SingleChildScrollView", "physics") => match scroll_physics(&a.value) {
                    Some(ph) => set_arg(&mut w, "physics", s(at, &ph)),
                    None => self.error(at, "physics is BouncingScrollPhysics(), ClampingScrollPhysics(), NeverScrollableScrollPhysics() or AlwaysScrollableScrollPhysics()"),
                },
                ("SingleChildScrollView", "primary" | "reverse") => self.warn(a.pos, format!("SingleChildScrollView: {} isn't kept", a.name)),
                ("GestureDetector", cb) | ("InkWell", cb) if callback_trigger(Kind::Container, cb).is_some() => {
                    if let ExprKind::Closure(f) = &a.value.kind {
                        let k = kind.unwrap_or(Kind::Container);
                        flows.extend(self.callback_as(k, cb, f, at, true));
                    } else if !matches!(a.value.kind, ExprKind::Null) {
                        self.error(at, format!("{cb} is a function: {cb}: () => context.pushNamed('Page')"));
                    }
                }
                ("InkWell", "borderRadius") | ("InkWell", "splashColor") | ("InkWell", "highlightColor") | ("GestureDetector", "behavior") => {}
                ("ClipRRect", "borderRadius") => {
                    let v = self.value(&a.value);
                    match (kind, num_of(&v)) {
                        (Some(Kind::Image | Kind::Container | Kind::Card | Kind::Button), Some(r)) => {
                            set_arg(&mut w, "borderRadius", num(at, r));
                            if kind == Some(Kind::Container) {
                                set_arg(&mut w, "clipBehavior", s(at, "antiAlias"));
                            }
                        }
                        (Some(Kind::ProgressBar), _) => self.warn(at, "ClipRRect: a progress bar keeps the builder's own ends here; this rounding isn't kept"),
                        _ => self.error(at, "ClipRRect rounds an Image, a Container or a Card here (their borderRadius): BorderRadius.circular(12)"),
                    }
                }
                ("ClipRRect", "clipBehavior") => {}
                ("SafeArea", "top" | "bottom" | "left" | "right" | "minimum" | "maintainBottomViewPadding") => {}
                (_, other) => self.error(a.pos, format!("{name}: {other} isn't a setting the builder keeps")),
            }
        }
        match name.as_str() {
            "Center" => set_spec(&mut w, "align_self", "0,0", c.pos),
            "Expanded" if !w.args.iter().any(|a| a.name == "flex") => set_arg(&mut w, "flex", num(c.pos, 1.0)),
            "Flexible" => {
                if !w.args.iter().any(|a| a.name == "flex") {
                    set_arg(&mut w, "flex", num(c.pos, 1.0));
                }
                if !w.args.iter().any(|a| a.name == "flexible") {
                    set_arg(&mut w, "flexible", ex(c.pos, ExprKind::Bool(true)));
                }
            }
            "SizedBox.expand" => {
                set_arg(&mut w, "width_mode", s(c.pos, "Fill"));
                set_arg(&mut w, "height_mode", s(c.pos, "Fill"));
            }
            "SafeArea" => match kind {
                Some(Kind::Container) => set_arg(&mut w, "safeArea", ex(c.pos, ExprKind::Bool(true))),
                _ => self.warn(c.pos, "SafeArea inside the page: the page keeps the device's safe area itself (its safe_area); a Container can have its own (safeArea: true)"),
            },
            "SingleChildScrollView" => match kind {
                Some(Kind::Column | Kind::Row) => set_arg(&mut w, "scrollable", ex(c.pos, ExprKind::Bool(true))),
                _ => self.error(c.pos, "SingleChildScrollView scrolls a Column or a Row here (scrollable: true): put the content in a Column"),
            },
            "ClipOval" => match kind {
                Some(Kind::Image) => {
                    w.name = "CircleImage".into();
                    self.warn(c.pos, "ClipOval(child: Image…) is read as a CircleImage");
                }
                _ => self.error(c.pos, "ClipOval rounds an Image here (a CircleImage)"),
            },
            _ => {}
        }
        self.add_flows(&mut w, flows);
        Some(w)
    }

    /// Padding around a widget: its padding (added to the one it has); a Button's around it; a Container's, a
    /// Card's is inside them, so it has no place.
    fn add_padding(&mut self, w: &mut Call, kind: Option<Kind>, p: [f64; 4], at: Pos, wrapper: &str) {
        match kind {
            Some(Kind::Container | Kind::Card) if wrapper == "Padding" => outer_space(w, p, at),
            Some(Kind::Button) => {
                let outer = format!("{},{},{},{}", number_text(p[0]), number_text(p[1]), number_text(p[2]), number_text(p[3]));
                set_spec(w, "outer_padding", &outer, at);
            }
            _ => {
                let existing = w.args.iter().position(|a| a.name == "padding");
                let mut sum = p;
                if let Some(i) = existing {
                    match padding_of(&w.args[i].value) {
                        Some(q) => {
                            for k in 0..4 {
                                sum[k] += q[k];
                            }
                        }
                        None => return,
                    }
                    w.args.remove(i);
                }
                w.args.push(arg("padding", list(at, sum.iter().map(|x| num(at, *x)).collect())));
            }
        }
    }

    /// `SizedBox(height: 16)` (no child): an empty space, a Container without colour of that size.
    fn space(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let mut w = Call::new("Container", c.pos);
        for a in &c.args {
            match a.name.as_str() {
                "width" | "height" => self.size(&mut w, a),
                "dimension" => {
                    for axis in ["width", "height"] {
                        self.size(&mut w, &Arg { name: axis.into(), pos: a.pos, value: a.value.clone() });
                    }
                }
                "key" => {}
                other => self.error(a.pos, format!("SizedBox: {other} isn't a setting of an empty space (width, height)")),
            }
        }
        Some(w)
    }

    // ------------------------------------------------------------ widgets

    fn text(&mut self, mut c: Call) -> Option<Call> {
        let mut out = Call::new("Text", c.pos);
        let positional = std::mem::take(&mut c.positional);
        match positional.as_slice() {
            [] => {}
            [p] => match &p.kind {
                ExprKind::Str(_) => out.args.push(arg("text", p.clone())),
                _ => match self.state_read(p) {
                    Some(v) => out.args.push(arg("text", s(p.pos, &format!("{{{{{v}}}}}")))),
                    None => self.computed_text(p),
                },
            },
            [_, second, ..] => self.error(second.pos, "Text takes one text: Text('Hello', style: …)"),
        }
        let mut flows = vec![];
        for a in std::mem::take(&mut c.args) {
            match a.name.as_str() {
                "softWrap" | "textScaler" | "textScaleFactor" | "semanticsLabel" => self.warn(a.pos, format!("Text: {} isn't kept (the builder has no such setting)", a.name)),
                _ => self.kind_arg(Kind::Text, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    fn icon(&mut self, mut c: Call) -> Option<Call> {
        let mut out = Call::new("Icon", c.pos);
        let positional = std::mem::take(&mut c.positional);
        match positional.as_slice() {
            [] => {}
            [p] => match self.icon_name(p) {
                Some(i) => out.args.push(arg("icon", s(p.pos, &i))),
                None => self.error(p.pos, "Icon takes an icon: Icon(Icons.home)"),
            },
            [_, second, ..] => self.error(second.pos, "Icon takes one icon: Icon(Icons.home, size: 24)"),
        }
        let mut flows = vec![];
        for a in std::mem::take(&mut c.args) {
            self.kind_arg(Kind::Icon, a, &mut out, &mut flows);
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// `FilledButton`, `ElevatedButton`, `OutlinedButton`, `TextButton` (and `.icon`): a Button, its look as theirs.
    fn button(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let mut out = Call::new("Button", pos);
        let base = c.name.split('.').next().unwrap_or("").to_string();
        match base.as_str() {
            "ElevatedButton" => out.args.push(arg("elevation", num(pos, 2.0))),
            "OutlinedButton" => {
                out.args.push(arg("fillColor", ex(pos, ExprKind::Null)));
                out.args.push(arg("color", s(pos, "Primary")));
                out.args.push(arg("borderColor", s(pos, "Alternate")));
                out.args.push(arg("borderWidth", num(pos, 1.0)));
            }
            "TextButton" => {
                out.args.push(arg("fillColor", ex(pos, ExprKind::Null)));
                out.args.push(arg("color", s(pos, "Primary")));
            }
            _ => {}
        }
        let mut flows = vec![];
        let mut text_given = false;
        for a in c.args {
            match a.name.as_str() {
                "child" | "label" => match { text_given = true; self.button_content(&a.value) } {
                    Some((text, icon, style)) => {
                        text_given = true;
                        set_arg(&mut out, "text", s(a.value.pos, &text));
                        if let Some(i) = icon {
                            set_arg(&mut out, "icon", s(a.value.pos, &i));
                        }
                        for (k, v) in style {
                            set_arg(&mut out, &k, json_expr(a.value.pos, &v));
                        }
                    }
                    None => {}
                },
                "icon" => match self.icon_name(&a.value) {
                    Some(i) => {
                        set_arg(&mut out, "icon", s(a.value.pos, &i));
                        let (size, color) = self.icon_settings(&a.value);
                        if let Some(sz) = size { set_arg(&mut out, "iconSize", sz); }
                        if let Some(col) = color { set_arg(&mut out, "iconColor", col); }
                    }
                    None => self.error(a.value.pos, "a button's icon is Icon(Icons.<name>)"),
                },
                "style" => self.button_style(&a.value, &mut out),
                "onPressed" | "onLongPress" => {
                    if let ExprKind::Closure(f) = &a.value.kind {
                        flows.extend(self.callback(Kind::Button, &a.name, f, a.value.pos));
                    } else if matches!(a.value.kind, ExprKind::Null) {
                        set_arg(&mut out, "disableOptions", ex(a.value.pos, ExprKind::Bool(true)));
                    } else {
                        self.error(a.value.pos, format!("{} is a function: () => context.pushNamed('Page')", a.name));
                    }
                }
                "key" | "autofocus" | "focusNode" => {}
                _ => self.kind_arg(Kind::Button, a, &mut out, &mut flows),
            }
        }
        if !text_given && !out.args.iter().any(|a| a.name == "text") {
            self.error(pos, format!("{}: its text is child: Text('…')", c.name));
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// A button's child: `Text('OK', style: …)`, or a Row of an Icon and a Text. (text, icon, text style props).
    fn button_content(&mut self, e: &Expr) -> Option<(String, Option<String>, Vec<(String, Value)>)> {
        if let ExprKind::Computed(what) = &e.kind {
            self.error(e.pos, format!("{what} isn't kept: a button shows one text (child: Text('…')); a spinner while its actions run is showLoadingIndicator: true, another look from a variable a binding (get_formats('bindings'))"));
            return None;
        }
        if let Some((t, style)) = self.text_of(e) {
            return Some((t, None, style));
        }
        if let ExprKind::Call(row) = &e.kind {
            if row.name == "Row" {
                let items = match row.arg("children").map(|c| &c.kind) {
                    Some(ExprKind::List(items)) => items.clone(),
                    _ => vec![],
                };
                let mut icon = None;
                let mut text = None;
                for x in &items {
                    match &x.kind {
                        ExprKind::Call(i) if i.name == "Icon" => icon = self.icon_name(x),
                        ExprKind::Call(t) if t.name == "Text" => text = self.text_of(x),
                        ExprKind::Call(sb) if sb.name == "SizedBox" => {}
                        _ => {}
                    }
                }
                if let Some((t, style)) = text {
                    return Some((t, icon, style));
                }
            }
            if matches!(row.name.as_str(), "CircularProgressIndicator" | "SizedBox") {
                self.error(e.pos, "a button's child is its text here: child: Text('…') (showLoadingIndicator: true shows a spinner while its actions run)");
                return None;
            }
        }
        self.error(e.pos, "a button shows a text and an icon here: child: Text('…') (and icon: Icon(Icons.x) with .icon); other content: a Container with onTap");
        None
    }

    /// `ElevatedButton.styleFrom(…)` and the others' `styleFrom`: the Button's props.
    fn button_style(&mut self, e: &Expr, out: &mut Call) {
        let ExprKind::Call(c) = &e.kind else {
            self.error(e.pos, "style is FilledButton.styleFrom(backgroundColor: …, foregroundColor: …, padding: …, shape: …)");
            return;
        };
        if !c.name.ends_with(".styleFrom") {
            self.error(e.pos, "style is <Button>.styleFrom(backgroundColor: …, foregroundColor: …, padding: …, shape: …)");
            return;
        }
        for a in &c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "backgroundColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(out, "fillColor", s(at, &v)); }
                }
                "foregroundColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(out, "color", s(at, &v)); }
                }
                "padding" => {
                    let v = self.value(&a.value);
                    set_arg(out, "buttonPadding", v);
                }
                "elevation" => {
                    let v = self.value(&a.value);
                    set_arg(out, "elevation", v);
                }
                "side" => self.border_side(&a.value, out),
                "shape" => self.shape(&a.value, out),
                "minimumSize" | "fixedSize" => match &a.value.kind {
                    ExprKind::Call(sz) if sz.name == "Size.fromHeight" => {
                        if let Some(h) = sz.positional.first().and_then(num_of) {
                            set_arg(out, "width_mode", s(at, "Fill"));
                            set_arg(out, "height", num(at, h));
                            set_arg(out, "height_mode", s(at, "Fixed"));
                        }
                    }
                    ExprKind::Call(sz) if sz.name == "Size" => {
                        let n: Vec<f64> = sz.positional.iter().filter_map(num_of).collect();
                        if n.len() == 2 {
                            set_arg(out, "width", num(at, n[0]));
                            set_arg(out, "width_mode", s(at, "Fixed"));
                            set_arg(out, "height", num(at, n[1]));
                            set_arg(out, "height_mode", s(at, "Fixed"));
                        } else if let Some(ExprKind::Name(w)) = sz.positional.first().map(|p| &p.kind) {
                            if w == "double.infinity" {
                                set_arg(out, "width_mode", s(at, "Fill"));
                                if let Some(h) = sz.positional.get(1).and_then(num_of) {
                                    set_arg(out, "height", num(at, h));
                                    set_arg(out, "height_mode", s(at, "Fixed"));
                                }
                            }
                        }
                    }
                    _ => self.error(at, "minimumSize is Size(width, height) or Size.fromHeight(48)"),
                },
                "textStyle" => {
                    let (props, _) = self.text_style(&a.value);
                    for p in props { set_arg(out, &p.name, p.value); }
                }
                other => self.error(a.pos, format!("styleFrom: {other} isn't a button setting of the builder (backgroundColor, foregroundColor, padding, elevation, side, shape, minimumSize, textStyle)")),
            }
        }
    }

    fn border_side(&mut self, e: &Expr, out: &mut Call) {
        let ExprKind::Call(c) = &e.kind else { return };
        if c.name != "BorderSide" {
            self.error(e.pos, "side is BorderSide(color: …, width: 1)");
            return;
        }
        if let Some(col) = c.arg("color").and_then(|x| self.color_value(x)) {
            set_arg(out, "borderColor", s(e.pos, &col));
        }
        set_arg(out, "borderWidth", c.arg("width").map(|w| self.value(w)).unwrap_or(num(e.pos, 1.0)));
    }

    fn shape(&mut self, e: &Expr, out: &mut Call) {
        let ExprKind::Call(c) = &e.kind else {
            self.error(e.pos, "shape is RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)) or StadiumBorder()");
            return;
        };
        match c.name.as_str() {
            "RoundedRectangleBorder" => {
                if let Some(r) = c.arg("borderRadius") {
                    let v = self.value(r);
                    set_arg(out, "borderRadius", v);
                }
                if let Some(side) = c.arg("side") {
                    if out.name == "Card" {
                        self.error(side.pos, "a Card has no border here: a Container has one (Container(decoration: BoxDecoration(border: Border.all(…), borderRadius: BorderRadius.circular(12)), child: …))");
                    } else {
                        self.border_side(side, out);
                    }
                }
            }
            "StadiumBorder" => set_arg(out, "borderRadius", num(e.pos, 100.0)),
            _ => self.error(e.pos, "shape is RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)) or StadiumBorder()"),
        }
    }

    fn icon_button(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let mut out = Call::new("IconButton", pos);
        if c.name != "IconButton" {
            // IconButton.filled / .outlined: the builder's filled button
            let t = crate::widgets::template(Kind::IconButton);
            for p in ["fillColor", "iconColor"] {
                if let Some(v) = crate::widgets::spec(Kind::IconButton).and_then(|s| s.props.iter().find(|x| x.name == p)).map(|x| (x.get)(&t.props)) {
                    out.args.push(arg(p, json_expr(pos, &v)));
                }
            }
        }
        let mut flows = vec![];
        for a in c.args {
            match a.name.as_str() {
                "icon" => match self.icon_name(&a.value) {
                    Some(i) => {
                        set_arg(&mut out, "icon", s(a.value.pos, &i));
                        let (size, color) = self.icon_settings(&a.value);
                        if let Some(sz) = size { set_arg(&mut out, "iconSize", sz); }
                        if let Some(col) = color { set_arg(&mut out, "iconColor", col); }
                    }
                    None => self.error(a.value.pos, "an IconButton's icon is Icon(Icons.<name>)"),
                },
                "color" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "iconColor", s(a.value.pos, &v)); }
                }
                "iconSize" => {
                    let v = self.value(&a.value);
                    set_arg(&mut out, "iconSize", v);
                }
                "onPressed" | "onLongPress" => {
                    if let ExprKind::Closure(f) = &a.value.kind {
                        flows.extend(self.callback(Kind::IconButton, &a.name, f, a.value.pos));
                    } else if matches!(a.value.kind, ExprKind::Null) {
                        set_arg(&mut out, "disabled", ex(a.value.pos, ExprKind::Bool(true)));
                    }
                }
                "tooltip" | "splashRadius" | "constraints" | "visualDensity" => self.warn(a.pos, format!("IconButton: {} isn't kept (the builder has no such setting)", a.name)),
                _ => self.kind_arg(Kind::IconButton, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    fn circle_avatar(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let radius = c.arg("radius").and_then(num_of).unwrap_or(20.0);
        let image = c.arg("backgroundImage").or(c.arg("foregroundImage")).cloned();
        if let (Some(_), Some(child)) = (&image, c.arg("child")) {
            self.warn(pos, "CircleAvatar with an image and a child: a Stack of the round image and the child over it");
            let mut only = c.clone();
            only.args.retain(|a| a.name != "child");
            let mut stack = Call::new("Stack", pos);
            stack.args.push(arg("children", list(pos, vec![ex(pos, ExprKind::Call(only)), child.clone()])));
            return self.widget_inner(stack);
        }
        if let Some(img) = image {
            let path = self.image_provider(&img)?;
            let mut out = Call::new("CircleImage", pos);
            out.args.push(arg("path", s(img.pos, &path)));
            out.args.push(arg("diameter", num(pos, radius * 2.0)));
            for a in &c.args {
                if !["radius", "backgroundImage", "foregroundImage", "key", "backgroundColor"].contains(&a.name.as_str()) {
                    self.error(a.pos, format!("CircleAvatar with an image: {} isn't kept (a CircleImage has its path and diameter)", a.name));
                }
            }
            return Some(out);
        }
        let mut out = Call::new("Container", pos);
        out.args.push(arg("shape", s(pos, "circle")));
        out.args.push(arg("width", num(pos, radius * 2.0)));
        out.args.push(arg("height", num(pos, radius * 2.0)));
        out.args.push(arg("fillColor", s(pos, "Accent 1")));
        for a in c.args {
            match a.name.as_str() {
                "radius" | "key" => {}
                "backgroundColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "fillColor", s(a.value.pos, &v)); }
                }
                "child" => {
                    let v = self.widget_expr(a.value);
                    out.args.push(arg("child", v));
                }
                other => self.error(a.pos, format!("CircleAvatar: {other} isn't kept (radius, backgroundImage, backgroundColor, child)")),
            }
        }
        Some(out)
    }

    /// `NetworkImage(url)`, `AssetImage(path)`, `Image.network(url)`: the image's path.
    fn image_provider(&mut self, e: &Expr) -> Option<String> {
        if let ExprKind::Call(c) = &e.kind {
            if matches!(c.name.as_str(), "NetworkImage" | "CachedNetworkImageProvider") {
                if let Some(p) = c.positional.first().and_then(str_of) {
                    return Some(p.into());
                }
            }
            if c.name == "AssetImage" {
                if let Some(p) = c.positional.first() {
                    return self.asset(p);
                }
            }
        }
        self.error(e.pos, "an image here is NetworkImage('https://…') or AssetImage('assets/images/…')");
        None
    }

    /// An image of the project named in `Image.asset(…)` / `AssetImage(…)`: its path as the project keeps it
    /// (`app.media/logo_1a2b.png`), also when written as the exported app names it (`assets/images/logo_1a2b.png`).
    fn asset(&mut self, e: &Expr) -> Option<String> {
        let Some(path) = str_of(e) else {
            self.error(e.pos, "the image's path is a text: Image.asset('…')");
            return None;
        };
        let assets = &self.project.assets;
        if assets.iter().any(|a| a == path) {
            return Some(path.into());
        }
        let norm = |p: &str| p.rsplit('/').next().unwrap_or(p).chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        if let Some(a) = assets.iter().find(|a| crate::media::export_path(a) == path || norm(a) == norm(path)) {
            return Some(a.clone());
        }
        let names: Vec<String> = assets.iter().filter(|a| crate::media::asset_kind(a) == crate::media::AssetKind::Image).map(|a| format!("'{a}'")).collect();
        self.error(e.pos, format!("the project has no image {path}: its images are {} (Image.asset with one of them), or an address Image.network('https://…'); a new picture is added to the project's media first", if names.is_empty() { "none".into() } else { names.join(", ") }));
        None
    }

    fn image(&mut self, mut c: Call) -> Option<Call> {
        let pos = c.pos;
        let mut out = Call::new("Image", pos);
        let positional = std::mem::take(&mut c.positional);
        match (c.name.as_str(), positional.first()) {
            ("Image.network", Some(p)) => match str_of(p) {
                Some(path) => out.args.push(arg("path", s(p.pos, path))),
                None => self.error(p.pos, "the image's path is a text: Image.network('https://…')"),
            },
            ("Image.asset", Some(p)) => {
                if let Some(path) = self.asset(p) {
                    out.args.push(arg("path", s(p.pos, &path)));
                }
            }
            ("Image", None) => {}
            _ => self.error(pos, "an image is Image.network('https://…') or Image.asset('assets/images/…')"),
        }
        let mut flows = vec![];
        for a in std::mem::take(&mut c.args) {
            match a.name.as_str() {
                "image" => {
                    if let Some(p) = self.image_provider(&a.value) {
                        set_arg(&mut out, "path", s(a.value.pos, &p));
                    }
                }
                "errorBuilder" | "loadingBuilder" | "frameBuilder" => self.warn(a.pos, format!("Image: {} isn't kept (showErrorImage: true shows an image when it fails)", a.name)),
                _ => self.kind_arg(Kind::Image, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// `Container(color:, decoration: BoxDecoration(…), padding:, width:, height:, alignment:, child:)`.
    fn container(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let mut out = Call::new("Container", pos);
        let mut flows = vec![];
        let mut margin = None;
        for a in c.args {
            match a.name.as_str() {
                "color" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "fillColor", s(a.value.pos, &v)); }
                }
                "decoration" => self.box_decoration(&a.value, &mut out),
                "margin" => {
                    let v = self.value(&a.value);
                    match padding_of(&v) {
                        Some(p) if p == [0.0; 4] => {}
                        Some(p) => margin = Some((p, a.value.pos)),
                        None => self.error(a.value.pos, "margin is EdgeInsets.all(8), EdgeInsets.symmetric(…), EdgeInsets.only(…)"),
                    }
                }
                "constraints" => match &a.value.kind {
                    ExprKind::Call(bc) if bc.name == "BoxConstraints" => {
                        for b in &bc.args {
                            if ["minWidth", "maxWidth", "minHeight", "maxHeight"].contains(&b.name.as_str()) {
                                let v = self.value(&b.value);
                                set_arg(&mut out, &b.name, v);
                            } else {
                                self.error(b.pos, format!("BoxConstraints: {} isn't kept (minWidth, maxWidth, minHeight, maxHeight)", b.name));
                            }
                        }
                    }
                    _ => self.error(a.value.pos, "constraints is BoxConstraints(maxWidth: 400, …)"),
                },
                "alignment" => match alignment_name(&a.value) {
                    Some(n) => set_arg(&mut out, "alignment", s(a.value.pos, n)),
                    None => {
                        let v = self.prop_value(Kind::Container, "alignment", a.value);
                        set_arg(&mut out, "alignment", v);
                    }
                },
                "transform" | "foregroundDecoration" => self.error(a.pos, format!("Container: {} isn't kept here", a.name)),
                _ => self.kind_arg(Kind::Container, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        if let Some((p, at)) = margin {
            fixed_sizes(&mut out);
            outer_space(&mut out, p, at);
        }
        Some(out)
    }

    /// `BoxDecoration(color:, borderRadius:, border:, boxShadow:, shape:, gradient:, image:)`: the Container's props.
    fn box_decoration(&mut self, e: &Expr, out: &mut Call) {
        let ExprKind::Call(c) = &e.kind else {
            self.error(e.pos, "decoration is BoxDecoration(color: …, borderRadius: BorderRadius.circular(12), border: Border.all(…))");
            return;
        };
        if c.name != "BoxDecoration" && c.name != "ShapeDecoration" {
            self.error(e.pos, "decoration is BoxDecoration(color: …, borderRadius: BorderRadius.circular(12), border: Border.all(…))");
            return;
        }
        for a in &c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "color" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(out, "fillColor", s(at, &v)); }
                }
                "borderRadius" => {
                    let v = self.value(&a.value);
                    if num_of(&v).is_some() {
                        set_arg(out, "borderRadius", v);
                    } else {
                        self.error(at, "borderRadius is BorderRadius.circular(12) here (the same on every corner)");
                    }
                }
                "border" => match &a.value.kind {
                    ExprKind::Call(b) if b.name == "Border.all" => {
                        if let Some(col) = b.arg("color").and_then(|x| self.color_value(x)) {
                            set_arg(out, "borderColor", s(at, &col));
                        }
                        set_arg(out, "borderWidth", b.arg("width").map(|w| self.value(w)).unwrap_or(num(at, 1.0)));
                    }
                    _ => self.error(at, "border is Border.all(color: …, width: 1) here"),
                },
                "shape" => {
                    let v = self.prop_value(Kind::Container, "shape", a.value.clone());
                    set_arg(out, "shape", v);
                }
                "boxShadow" => {
                    // a shadow: the Container's elevation, its blur
                    let blur = match &a.value.kind {
                        ExprKind::List(items) => items.first().and_then(|x| match &x.kind {
                            ExprKind::Call(sh) if sh.name == "BoxShadow" => Some(sh.arg("blurRadius").and_then(num_of).unwrap_or(4.0)),
                            _ => None,
                        }),
                        _ => None,
                    };
                    match blur {
                        Some(b) => {
                            set_arg(out, "boxShadow", ex(at, ExprKind::Bool(true)));
                            set_arg(out, "elevation", num(at, (b / 2.0).max(1.0).round()));
                            self.warn(a.pos, "boxShadow is read as the Container's shadow (boxShadow: true, elevation from its blur); its colour and offset are the builder's");
                        }
                        None => self.error(at, "boxShadow is [BoxShadow(blurRadius: 8, …)]"),
                    }
                }
                "gradient" => match &a.value.kind {
                    ExprKind::Call(g) if g.name == "LinearGradient" => {
                        let colors: Vec<Expr> = match g.arg("colors").map(|c| &c.kind) { Some(ExprKind::List(items)) => items.clone(), _ => vec![] };
                        if colors.len() == 2 {
                            let a1 = self.color_value(&colors[0]);
                            let a2 = self.color_value(&colors[1]);
                            if let (Some(c1), Some(c2)) = (a1, a2) {
                                set_arg(out, "gradient", ex(at, ExprKind::Bool(true)));
                                set_arg(out, "fillColor", s(at, &c1));
                                set_arg(out, "gradientTo", s(at, &c2));
                                if g.arg("begin").is_some() || g.arg("end").is_some() {
                                    self.warn(a.pos, "LinearGradient: the builder's gradient goes from top to bottom");
                                }
                            }
                        } else {
                            self.error(at, "a gradient here goes from one colour to another: LinearGradient(colors: [a, b])");
                        }
                    }
                    _ => self.error(at, "gradient is LinearGradient(colors: [a, b]) here"),
                },
                "image" => match &a.value.kind {
                    ExprKind::Call(di) if di.name == "DecorationImage" => {
                        if let Some(img) = di.arg("image") {
                            if let Some(p) = self.image_provider(img) {
                                set_arg(out, "image", s(at, &p));
                            }
                        }
                    }
                    _ => self.error(at, "image is DecorationImage(image: NetworkImage('…'), fit: BoxFit.cover)"),
                },
                other => self.error(a.pos, format!("BoxDecoration: {other} isn't kept (color, borderRadius, border, shape, boxShadow, gradient, image)")),
            }
        }
    }

    fn card(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let side = c.arg("shape").and_then(|sh| match &sh.kind {
            ExprKind::Call(r) if r.name == "RoundedRectangleBorder" => r.arg("side").map(|sd| (r.arg("borderRadius").cloned(), sd.clone())),
            _ => None,
        });
        if let Some((radius, side)) = side {
            // a Card with a border: a Container with its colour, corners, border and shadow
            self.warn(pos, "Card with a border: read as a Container (the builder's Card has no border) with its colour, corners, border and shadow");
            let mut deco = Call::new("BoxDecoration", pos);
            deco.args.push(arg("color", c.arg("color").cloned().unwrap_or_else(|| s(pos, "Secondary Background"))));
            deco.args.push(arg("borderRadius", radius.unwrap_or_else(|| num(pos, 12.0))));
            if let ExprKind::Call(sd) = &side.kind {
                let mut border = Call::new("Border.all", side.pos);
                border.args = sd.args.clone();
                deco.args.push(arg("border", ex(side.pos, ExprKind::Call(border))));
            }
            let mut container = Call::new("Container", pos);
            container.args.push(arg("decoration", ex(pos, ExprKind::Call(deco))));
            container.args.push(arg("clipBehavior", ex(pos, ExprKind::Name("Clip.antiAlias".into()))));
            for a in &c.args {
                match a.name.as_str() {
                    "child" | "margin" | "onTap" => container.args.push(a.clone()),
                    "elevation" => {
                        if num_of(&a.value).is_some_and(|e| e > 0.0) {
                            container.args.push(a.clone());
                            container.args.push(arg("boxShadow", ex(a.value.pos, ExprKind::Bool(true))));
                        }
                    }
                    _ => {}
                }
            }
            return self.widget_inner(container);
        }
        let mut out = Call::new("Card", pos);
        let mut flows = vec![];
        let mut margin = None;
        for a in c.args {
            match a.name.as_str() {
                "color" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "fillColor", s(a.value.pos, &v)); }
                }
                "shape" => self.shape(&a.value, &mut out),
                "margin" => {
                    let v = self.value(&a.value);
                    match padding_of(&v) {
                        Some(p) if p == [0.0; 4] => {}
                        Some(p) => margin = Some((p, a.value.pos)),
                        None => self.error(a.value.pos, "margin is EdgeInsets.all(8), EdgeInsets.symmetric(…), EdgeInsets.only(…)"),
                    }
                }
                "clipBehavior" | "surfaceTintColor" | "shadowColor" => {}
                _ => self.kind_arg(Kind::Card, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        if let Some((p, at)) = margin {
            fixed_sizes(&mut out);
            outer_space(&mut out, p, at);
        }
        Some(out)
    }

    /// `ListTile(leading:, title:, subtitle:, trailing:, onTap:)`, `SwitchListTile`, `CheckboxListTile`.
    fn list_tile(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let kind = registry_kind(&c.name).unwrap_or(Kind::ListTile);
        let is_icon = |e: &Expr| matches!(&e.kind, ExprKind::Call(i) if i.name == "Icon") || matches!(&e.kind, ExprKind::Name(n) if n.starts_with("Icons.")) || matches!(e.kind, ExprKind::Str(_));
        let is_text = |e: &Expr| matches!(&e.kind, ExprKind::Call(t) if t.name == "Text" && t.positional.first().is_none_or(|p| matches!(p.kind, ExprKind::Str(_)))) || matches!(e.kind, ExprKind::Str(_));
        let rich = ["leading", "trailing"].iter().any(|n| c.arg(n).is_some_and(|e| !is_icon(e))) || ["title", "subtitle"].iter().any(|n| c.arg(n).is_some_and(|e| !is_text(e)));
        if kind == Kind::ListTile && rich {
            return self.tile_as_row(c);
        }
        if kind != Kind::ListTile && c.arg("secondary").is_some() {
            return self.tile_with_secondary(c);
        }
        let pos = c.pos;
        let mut out = Call::new(&c.name, pos);
        let mut flows = vec![];
        for a in c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "title" | "subtitle" if !matches!(a.value.kind, ExprKind::Str(_)) => match self.text_of(&a.value) {
                    Some((text, style)) => {
                        set_arg(&mut out, &a.name, s(at, &text));
                        if !style.is_empty() {
                            let prop = format!("{}Style", a.name);
                            let mut base = crate::widgets::schema(&crate::codegen::Names::STANDARD, kind).and_then(|s| s["props"][&prop]["default"].as_object().cloned()).unwrap_or_default();
                            for (k, v) in style {
                                base.insert(k, v);
                            }
                            set_arg(&mut out, &prop, json_expr(at, &Value::Object(base)));
                        }
                    }
                    None => self.error(at, format!("a tile's {} is a text: {}: Text('…')", a.name, a.name)),
                },
                "leading" | "secondary" if kind == Kind::ListTile || a.name == "secondary" => match self.icon_name(&a.value) {
                    Some(i) if kind == Kind::ListTile => {
                        set_arg(&mut out, "leadingIcon", s(at, &i));
                        let (_, color) = self.icon_settings(&a.value);
                        if color.is_some() {
                            self.warn(a.pos, "ListTile: the leading icon's colour is the theme's here");
                        }
                    }
                    _ => self.error(at, "a tile's leading is an icon here: leading: Icon(Icons.<name>); for a picture, a Row with a CircleImage and a Column of texts"),
                },
                "trailing" if kind == Kind::ListTile => match self.icon_name(&a.value) {
                    Some(i) => {
                        set_arg(&mut out, "trailingIcon", s(at, &i));
                        let (size, color) = self.icon_settings(&a.value);
                        if let Some(sz) = size { set_arg(&mut out, "trailingIconSize", sz); }
                        if let Some(col) = color { set_arg(&mut out, "trailingIconColor", col); }
                    }
                    None => self.error(at, "a tile's trailing is an icon here: trailing: Icon(Icons.<name>); a Switch in a tile is a SwitchListTile"),
                },
                "value" if kind != Kind::ListTile => self.toggle_value(&a, &mut out),
                "controlAffinity" => {
                    let v = self.prop_value(kind, "controlAffinity", a.value);
                    set_arg(&mut out, "controlAffinity", v);
                }
                "dense" | "contentPadding" | "tileColor" => self.kind_arg(kind, a, &mut out, &mut flows),
                "shape" => self.shape(&a.value, &mut out),
                "activeColor" | "activeThumbColor" | "activeTrackColor" | "checkColor" => self.kind_arg(kind, a, &mut out, &mut flows),
                _ => self.kind_arg(kind, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// A ListTile with a picture or a widget the builder's tile hasn't (its tile has icons and texts): a Row of
    /// leading, title over subtitle, trailing, in a Container with the tile's padding and taps.
    fn tile_as_row(&mut self, c: Call) -> Option<Call> {
        let pos = c.pos;
        self.warn(pos, "ListTile: the builder's tile has an icon, two texts and an icon; this one is read as a Row (leading, title over subtitle, trailing) in a Container with its padding and its taps");
        let mut texts = vec![];
        for (n, style, color) in [("title", "Body Large", None), ("subtitle", "Body Medium", Some("Secondary Text"))] {
            let Some(t) = c.arg(n) else { continue };
            let mut t = t.clone();
            if let ExprKind::Str(text) = &t.kind {
                let mut call = Call::new("Text", t.pos);
                call.positional.push(s(t.pos, text));
                t = ex(t.pos, ExprKind::Call(call));
            }
            if let ExprKind::Call(call) = &mut t.kind {
                if call.name == "Text" && call.arg("style").is_none() && call.arg("themeStyle").is_none() {
                    call.args.push(arg("themeStyle", s(t.pos, style)));
                    if let Some(col) = color {
                        call.args.push(arg("color", s(t.pos, col)));
                    }
                }
            }
            texts.push(t);
        }
        let mut column = Call::new("Column", pos);
        column.args.push(arg("crossAxisAlignment", ex(pos, ExprKind::Name("CrossAxisAlignment.start".into()))));
        column.args.push(arg("children", list(pos, texts)));
        let mut expanded = Call::new("Expanded", pos);
        expanded.args.push(arg("child", ex(pos, ExprKind::Call(column))));
        let mut children = vec![];
        if let Some(l) = c.arg("leading") { children.push(l.clone()); }
        children.push(ex(pos, ExprKind::Call(expanded)));
        if let Some(t) = c.arg("trailing") { children.push(t.clone()); }
        let mut row = Call::new("Row", pos);
        row.args.push(arg("spacing", num(pos, 16.0)));
        row.args.push(arg("children", list(pos, children)));
        let mut container = Call::new("Container", pos);
        let padding = c.arg("contentPadding").cloned().unwrap_or_else(|| list(pos, [16.0, 8.0, 16.0, 8.0].iter().map(|x| num(pos, *x)).collect()));
        container.args.push(arg("padding", padding));
        container.args.push(arg("child", ex(pos, ExprKind::Call(row))));
        for a in &c.args {
            match a.name.as_str() {
                "leading" | "title" | "subtitle" | "trailing" | "contentPadding" | "key" | "dense" | "visualDensity" => {}
                "onTap" | "onLongPress" => container.args.push(a.clone()),
                "tileColor" => container.args.push(Arg { name: "color".into(), ..a.clone() }),
                other => self.warn(a.pos, format!("ListTile read as a Row: {other} isn't kept")),
            }
        }
        self.widget_inner(container)
    }

    /// A SwitchListTile / CheckboxListTile with a `secondary` widget: a Row of it and the tile.
    fn tile_with_secondary(&mut self, mut c: Call) -> Option<Call> {
        let pos = c.pos;
        self.warn(pos, format!("{}: the builder's tile has no secondary widget; it is read as a Row of the secondary widget and the tile", c.name));
        let i = c.args.iter().position(|a| a.name == "secondary")?;
        let secondary = c.args.remove(i).value;
        let mut padded = Call::new("Padding", pos);
        padded.args.push(arg("padding", list(pos, [16.0, 0.0, 0.0, 0.0].iter().map(|x| num(pos, *x)).collect())));
        padded.args.push(arg("child", secondary));
        let mut expanded = Call::new("Expanded", pos);
        expanded.args.push(arg("child", ex(pos, ExprKind::Call(c))));
        let mut row = Call::new("Row", pos);
        row.args.push(arg("children", list(pos, vec![ex(pos, ExprKind::Call(padded)), ex(pos, ExprKind::Call(expanded))])));
        self.widget_inner(row)
    }

    /// `ActionChip(label: Text('…'), avatar: Icon(…), onPressed: …)`, `Chip(label: …)`: a small outlined Button.
    fn chip(&mut self, c: Call) -> Option<Call> {
        let pos = c.pos;
        self.warn(pos, format!("{}: read as a small outlined Button (the builder's chips are a ChoiceChips, a set of options to choose)", c.name));
        let mut b = Call::new("OutlinedButton", pos);
        for a in &c.args {
            match a.name.as_str() {
                "label" => b.args.push(Arg { name: "child".into(), ..a.clone() }),
                "onPressed" => b.args.push(a.clone()),
                "avatar" => b.args.push(Arg { name: "icon".into(), ..a.clone() }),
                "backgroundColor" => {}
                "key" | "padding" | "shape" | "side" | "labelStyle" => {}
                other => self.warn(a.pos, format!("{}: {other} isn't kept", c.name)),
            }
        }
        let mut w = self.widget_inner(b)?;
        set_arg(&mut w, "height", num(pos, 32.0));
        set_arg(&mut w, "height_mode", s(pos, "Fixed"));
        set_arg(&mut w, "buttonPadding", list(pos, [12.0, 0.0, 12.0, 0.0].iter().map(|x| num(pos, *x)).collect()));
        set_arg(&mut w, "themeStyle", s(pos, "Label Large"));
        if let Some(bg) = c.arg("backgroundColor").and_then(|x| self.color_value(x)) {
            set_arg(&mut w, "fillColor", s(pos, &bg));
        }
        Some(w)
    }

    /// `ExpansionTile(title: Text('…'), children: […])`: an Expandable, its header the title's text.
    fn expansion_tile(&mut self, c: Call) -> Option<Call> {
        let pos = c.pos;
        let mut out = Call::new("Expandable", pos);
        let mut body: Vec<Expr> = vec![];
        let mut padding = None;
        for a in &c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "title" => match self.text_of(&a.value) {
                    Some((t, _)) => set_arg(&mut out, "title", s(at, &t)),
                    None => self.error(at, "an ExpansionTile's title is a text here: title: Text('…') (an Expandable's header)"),
                },
                "children" => match &a.value.kind {
                    ExprKind::List(items) => body = items.clone(),
                    _ => self.error(at, "children is a list of widgets"),
                },
                "childrenPadding" => padding = Some(a.value.clone()),
                "initiallyExpanded" => set_arg(&mut out, "initiallyExpanded", a.value.clone()),
                "leading" | "subtitle" | "trailing" | "tilePadding" | "shape" | "collapsedShape" => self.warn(a.pos, format!("ExpansionTile: {} isn't kept (an Expandable has a header text and a body)", a.name)),
                "expandedCrossAxisAlignment" | "expandedAlignment" | "key" | "backgroundColor" | "collapsedBackgroundColor" => {}
                other => self.warn(a.pos, format!("ExpansionTile: {other} isn't kept")),
            }
        }
        let mut column = Call::new("Column", pos);
        column.args.push(arg("crossAxisAlignment", ex(pos, ExprKind::Name("CrossAxisAlignment.start".into()))));
        column.args.push(arg("children", list(pos, body)));
        let content = match padding {
            Some(p) => {
                let mut padded = Call::new("Padding", pos);
                padded.args.push(arg("padding", p));
                padded.args.push(arg("child", ex(pos, ExprKind::Call(column))));
                padded
            }
            None => column,
        };
        let body = self.widget(content)?;
        out.args.push(arg("children", list(pos, vec![ex(pos, ExprKind::Call(body))])));
        Some(out)
    }

    /// A toggle's `value:`: true / false, or an app state variable (its binding).
    fn toggle_value(&mut self, a: &Arg, out: &mut Call) {
        match &a.value.kind {
            ExprKind::Bool(b) => set_arg(out, "initialValue", ex(a.value.pos, ExprKind::Bool(*b))),
            _ => match self.state_read(&a.value) {
                Some(v) => set_bindings(out, "checked", &v, a.value.pos),
                None => self.error(a.value.pos, "value is true, false or an app state variable (context.watch<AppState>().darkMode)"),
            },
        }
    }

    fn toggle(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let name = if c.name.starts_with("Switch") { "Switch" } else { "Checkbox" };
        let kind = registry_kind(name)?;
        let mut out = Call::new(name, c.pos);
        let mut flows = vec![];
        for a in c.args {
            match a.name.as_str() {
                "value" => self.toggle_value(&a, &mut out),
                "activeColor" | "activeTrackColor" | "inactiveThumbColor" | "inactiveTrackColor" | "checkColor" => self.kind_arg(kind, a, &mut out, &mut flows),
                "thumbColor" | "trackColor" | "materialTapTargetSize" | "visualDensity" | "side" | "shape" | "fillColor" | "tristate" => {
                    self.error(a.pos, format!("{name}: {} isn't kept here (activeColor, activeTrackColor, inactiveThumbColor, inactiveTrackColor, checkColor)", a.name))
                }
                _ => self.kind_arg(kind, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    fn slider(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let mut out = Call::new("Slider", c.pos);
        let mut flows = vec![];
        let t = crate::widgets::template(Kind::Slider);
        let (min, max) = (c.arg("min").and_then(num_of).unwrap_or(t.props.min() as f64), c.arg("max").and_then(num_of).unwrap_or(t.props.max() as f64));
        for a in c.args {
            match a.name.as_str() {
                "value" => match &a.value.kind {
                    ExprKind::Num(_) => set_arg(&mut out, "initialValue", a.value.clone()),
                    _ => match self.state_read(&a.value) {
                        Some(v) => set_bindings(&mut out, "value", &v, a.value.pos),
                        None => self.error(a.value.pos, "value is a number or an app state variable"),
                    },
                },
                "divisions" => match num_of(&a.value) {
                    Some(d) if d > 0.0 => set_arg(&mut out, "stepSize", num(a.value.pos, (max - min) / d)),
                    _ => self.error(a.value.pos, "divisions is a whole number"),
                },
                "label" => self.warn(a.pos, "Slider: label isn't kept (showValue: true shows the value)"),
                _ => self.kind_arg(Kind::Slider, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// `DropdownButton<String>(value:, items: [DropdownMenuItem(value: 'a', child: Text('A'))…], onChanged:, hint:)`.
    fn dropdown(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let mut out = Call::new("DropDown", pos);
        let mut flows = vec![];
        for a in c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "items" | "dropdownMenuEntries" => match &a.value.kind {
                    ExprKind::List(items) => {
                        let mut values = vec![];
                        let mut labels = vec![];
                        for it in items {
                            let ExprKind::Call(item) = &it.kind else {
                                self.error(it.pos, "an item is DropdownMenuItem(value: 'a', child: Text('A'))");
                                continue;
                            };
                            // DropdownMenuItem(value: 2, …): the option '2' (the builder's options are texts).
                            let value = item.arg("value").and_then(|v| match &v.kind {
                                ExprKind::Num(n) => Some(n.clone()),
                                _ => str_of(v).map(str::to_string),
                            });
                            let label = item.arg("child").or(item.arg("label")).and_then(|t| match &t.kind {
                                ExprKind::Str(s) => Some(s.clone()),
                                _ => self.text_of(t).map(|x| x.0),
                            });
                            match (value, label) {
                                (Some(v), Some(l)) => {
                                    values.push(v);
                                    labels.push(l);
                                }
                                (Some(v), None) => {
                                    labels.push(v.clone());
                                    values.push(v);
                                }
                                _ => self.error(it.pos, "an item is DropdownMenuItem(value: 'a', child: Text('A')) with a text value"),
                            }
                        }
                        set_arg(&mut out, "options", list(at, values.iter().map(|v| s(at, v)).collect()));
                        if labels != values {
                            set_arg(&mut out, "optionLabels", list(at, labels.iter().map(|v| s(at, v)).collect()));
                            set_arg(&mut out, "showOptionLabels", ex(at, ExprKind::Bool(true)));
                        }
                    }
                    _ => self.error(at, "items is a list: [DropdownMenuItem(value: 'a', child: Text('A')), …] (options made from data: a custom widget, or a ChoiceChips bound to a list)"),
                },
                "value" | "initialSelection" | "initialValue" => match &a.value.kind {
                    ExprKind::Str(_) => set_arg(&mut out, "initialOption", a.value.clone()),
                    ExprKind::Num(n) => set_arg(&mut out, "initialOption", s(at, n)),
                    ExprKind::Null => {}
                    _ => self.error(at, "value is the option chosen at first, a text ('a')"),
                },
                "hint" | "decoration" | "hintText" => match &a.value.kind {
                    ExprKind::Str(t) => set_arg(&mut out, "hintText", s(at, t)),
                    ExprKind::Call(d) if d.name == "InputDecoration" => {
                        if let Some(l) = d.arg("labelText").or(d.arg("hintText")).and_then(str_of) {
                            set_arg(&mut out, "hintText", s(at, l));
                        }
                        if d.args.iter().any(|x| !["labelText", "hintText", "border"].contains(&x.name.as_str())) {
                            self.warn(a.pos, "DropDown: only the decoration's label is kept (as its hint)");
                        }
                    }
                    _ => match self.text_of(&a.value) {
                        Some((t, _)) => set_arg(&mut out, "hintText", s(at, &t)),
                        None => self.error(at, "hint is Text('…')"),
                    },
                },
                "isExpanded" => {
                    if matches!(a.value.kind, ExprKind::Bool(true)) {
                        set_arg(&mut out, "width_mode", s(at, "Fill"));
                    }
                }
                "underline" | "borderRadius" | "dropdownColor" | "elevation" | "icon" | "style" | "label" | "width" => {
                    if a.name == "label" || a.name == "width" {
                        self.kind_arg(Kind::DropDown, a, &mut out, &mut flows);
                    } else {
                        self.warn(a.pos, format!("DropDown: {} isn't kept as written (see get_schema('DropDown'))", a.name));
                    }
                }
                _ => self.kind_arg(Kind::DropDown, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    fn divider(&mut self, c: Call) -> Option<Call> {
        let name = if c.name == "VerticalDivider" { "VerticalDivider" } else { "Divider" };
        let kind = registry_kind(name)?;
        let mut out = Call::new(name, c.pos);
        let mut flows = vec![];
        for a in c.args {
            match a.name.as_str() {
                "height" | "width" if registry_kind(name).is_some() => {
                    let v = self.value(&a.value);
                    set_arg(&mut out, "height", v);
                }
                _ => self.kind_arg(kind, a, &mut out, &mut flows),
            }
        }
        Some(out)
    }

    fn list(&mut self, c: Call) -> Option<Call> {
        let kind = if c.name.starts_with("GridView") { Kind::GridView } else { Kind::ListView };
        let mut out = Call::new(&format!("{kind:?}"), c.pos);
        let mut flows = vec![];
        let mut fields = serde_json::Map::new();
        for a in c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "scrollDirection" => match &a.value.kind {
                    ExprKind::Name(n) if n == "Axis.horizontal" => {
                        fields.insert("scrollDirection".into(), json!({ "ty": "String", "value": "horizontal", "variable": null }));
                    }
                    ExprKind::Name(n) if n == "Axis.vertical" => {}
                    _ => self.error(at, "scrollDirection is Axis.vertical or Axis.horizontal"),
                },
                "reverse" | "shrinkWrap" | "primary" => match &a.value.kind {
                    ExprKind::Bool(b) => {
                        fields.insert(a.name.clone(), json!({ "ty": "Boolean", "value": b.to_string(), "variable": null }));
                    }
                    _ => self.error(at, format!("{} is true or false", a.name)),
                },
                "physics" => match scroll_physics(&a.value) {
                    Some(ph) => {
                        fields.insert("physics".into(), json!({ "ty": "String", "value": ph, "variable": null }));
                    }
                    None => self.error(at, "physics is NeverScrollableScrollPhysics(), BouncingScrollPhysics(), ClampingScrollPhysics() or AlwaysScrollableScrollPhysics()"),
                },
                "padding" => {
                    let v = self.value(&a.value);
                    set_arg(&mut out, "padding", v);
                }
                _ => self.kind_arg(kind, a, &mut out, &mut flows),
            }
        }
        if !fields.is_empty() {
            set_widget_fields(&mut out, fields, c.pos);
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    fn progress(&mut self, c: Call) -> Option<Call> {
        let circular = c.name.starts_with("Circular");
        let pos = c.pos;
        let has_value = c.arg("value").is_some();
        let mut out = Call::new("ProgressBar", pos);
        out.args.push(arg("circular", ex(pos, ExprKind::Bool(circular))));
        out.args.push(arg("text", s(pos, "")));
        for a in c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "value" => match num_of(&a.value) {
                    Some(v) => set_arg(&mut out, "percent", num(at, v)),
                    None => self.error(at, "value is a number from 0 to 1"),
                },
                "color" | "valueColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "progressColor", s(at, &v)); }
                }
                "backgroundColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(&mut out, "backgroundColor", s(at, &v)); }
                }
                "minHeight" | "strokeWidth" => {
                    let v = self.value(&a.value);
                    set_arg(&mut out, "lineWidth", v);
                }
                "borderRadius" => {}
                _ => self.error(a.pos, format!("{}: {} isn't kept (value, color, backgroundColor, minHeight)", c.name, a.name)),
            }
        }
        if !has_value {
            self.error(pos, format!("{}: a progress bar here shows a value (value: 0.5); a spinner while actions run is a Button's showLoadingIndicator", c.name));
            return None;
        }
        Some(out)
    }

    fn flex(&mut self, c: Call) -> Option<Call> {
        let kind = registry_kind(&c.name)?;
        let mut out = Call::new(&c.name, c.pos);
        out.positional = c.positional.clone();
        let mut flows = vec![];
        for a in c.args {
            match a.name.as_str() {
                "mainAxisSize" if matches!(kind, Kind::Column | Kind::Row) => {}
                "physics" if matches!(kind, Kind::Column | Kind::Row) => match scroll_physics(&a.value) {
                    Some(ph) => set_arg(&mut out, "physics", s(a.value.pos, &ph)),
                    None => self.kind_arg(kind, a, &mut out, &mut flows),
                },
                "spacing" | "runSpacing" => {
                    let v = self.value(&a.value);
                    out.args.push(Arg { value: v, ..a });
                }
                "alignment" if kind == Kind::Stack => match alignment_name(&a.value) {
                    Some(n) => set_arg(&mut out, "alignment", s(a.value.pos, n)),
                    None => self.kind_arg(kind, a, &mut out, &mut flows),
                },
                "fit" | "clipBehavior" if kind == Kind::Stack => {}
                _ => self.kind_arg(kind, a, &mut out, &mut flows),
            }
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    /// `TextField(decoration: InputDecoration(…), obscureText:, keyboardType:, style:, onChanged:, …)`.
    fn text_field(&mut self, c: Call) -> Option<Call> {
        self.no_positional(&c);
        let pos = c.pos;
        let mut out = Call::new("TextField", pos);
        let mut flows = vec![];
        let mut fields = serde_json::Map::new();
        for a in c.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "decoration" => self.input_decoration(&a.value, &mut out),
                "style" => {
                    let (props, _) = self.text_style(&a.value);
                    for p in props { set_arg(&mut out, &p.name, p.value); }
                }
                "keyboardType" => match &a.value.kind {
                    ExprKind::Name(n) if n.starts_with("TextInputType.") => {
                        fields.insert("keyboardType".into(), json!({ "ty": "String", "value": &n["TextInputType.".len()..], "variable": null }));
                    }
                    _ => self.error(at, "keyboardType is TextInputType.emailAddress, .number, .phone, .multiline…"),
                },
                "maxLines" | "minLines" | "maxLength" => match num_of(&a.value) {
                    Some(n) => {
                        fields.insert(a.name.clone(), json!({ "ty": "Integer", "value": number_text(n), "variable": null }));
                    }
                    None if matches!(a.value.kind, ExprKind::Null) => {
                        fields.insert(a.name.clone(), json!({ "ty": "Integer", "value": "0", "variable": null }));
                    }
                    None => self.error(at, format!("{} is a whole number", a.name)),
                },
                "autofocus" | "readOnly" | "enabled" => match &a.value.kind {
                    ExprKind::Bool(b) => {
                        fields.insert(a.name.clone(), json!({ "ty": "Boolean", "value": b.to_string(), "variable": null }));
                    }
                    _ => self.error(at, format!("{} is true or false", a.name)),
                },
                "textInputAction" => match &a.value.kind {
                    ExprKind::Name(n) if n.starts_with("TextInputAction.") => {
                        fields.insert("textInputAction".into(), json!({ "ty": "String", "value": &n["TextInputAction.".len()..], "variable": null }));
                    }
                    _ => self.error(at, "textInputAction is TextInputAction.done, .next, .search…"),
                },
                "textCapitalization" => match &a.value.kind {
                    ExprKind::Name(n) if n.starts_with("TextCapitalization.") => {
                        fields.insert("textCapitalization".into(), json!({ "ty": "String", "value": &n["TextCapitalization.".len()..], "variable": null }));
                    }
                    _ => self.error(at, "textCapitalization is TextCapitalization.words…"),
                },
                "initialValue" => self.kind_arg(Kind::TextField, a, &mut out, &mut flows),
                "validator" | "onSaved" | "inputFormatters" | "focusNode" => self.error(a.pos, format!("TextField: {} isn't kept here (a check before an action: a Conditional on '{{{{widget:<name>}}}}'; your own code: a custom action)", a.name)),
                "onTap" | "onEditingComplete" | "onTapOutside" => self.error(a.pos, format!("TextField: {} isn't one of its actions here (onChanged, onSubmitted)", a.name)),
                "textAlign" | "obscureText" => self.kind_arg(Kind::TextField, a, &mut out, &mut flows),
                "cursorColor" => match self.color_value(&a.value) {
                    Some(v) => {
                        fields.insert("cursorColor".into(), json!({ "ty": "Color", "value": v, "variable": null }));
                    }
                    None => {}
                },
                _ => self.kind_arg(Kind::TextField, a, &mut out, &mut flows),
            }
        }
        if !fields.is_empty() {
            set_widget_fields(&mut out, fields, pos);
        }
        self.add_flows(&mut out, flows);
        Some(out)
    }

    fn input_decoration(&mut self, e: &Expr, out: &mut Call) {
        let ExprKind::Call(d) = &e.kind else {
            self.error(e.pos, "decoration is InputDecoration(labelText: …, hintText: …, prefixIcon: Icon(…), border: OutlineInputBorder())");
            return;
        };
        if d.name != "InputDecoration" {
            self.error(e.pos, "decoration is InputDecoration(labelText: …, hintText: …, prefixIcon: Icon(…), border: OutlineInputBorder())");
            return;
        }
        for a in &d.args {
            let at = a.value.pos;
            match a.name.as_str() {
                "labelText" | "hintText" => set_arg(out, &a.name, a.value.clone()),
                "label" | "hint" => match self.text_of(&a.value) {
                    Some((t, _)) => set_arg(out, &format!("{}Text", a.name), s(at, &t)),
                    None => self.error(at, format!("{} is Text('…'), or {}Text: '…'", a.name, a.name)),
                },
                "prefixIcon" => match self.icon_name(&a.value) {
                    Some(i) => set_arg(out, "prefixIcon", s(at, &i)),
                    None => self.error(at, "prefixIcon is Icon(Icons.<name>)"),
                },
                "border" | "enabledBorder" => self.input_border(&a.value, out, false),
                "focusedBorder" => self.input_border(&a.value, out, true),
                "filled" => set_arg(out, "filled", a.value.clone()),
                "fillColor" => {
                    if let Some(v) = self.color_value(&a.value) { set_arg(out, "fillColor", s(at, &v)); }
                }
                "contentPadding" => {
                    let v = self.value(&a.value);
                    set_arg(out, "contentPadding", v);
                }
                "isDense" => set_arg(out, "isDense", a.value.clone()),
                "labelStyle" | "hintStyle" => {
                    let which = &a.name[..a.name.len() - 5];
                    let (props, _) = self.text_style(&a.value);
                    set_arg(out, &format!("custom{}{}Style", which[..1].to_uppercase(), &which[1..]), ex(at, ExprKind::Bool(true)));
                    for p in props {
                        let name = match p.name.as_str() {
                            "fontSize" => format!("{which}FontSize"),
                            "color" => format!("{which}Color"),
                            "themeStyle" => format!("{which}ThemeStyle"),
                            other => {
                                self.warn(p.pos, format!("{}: {other} isn't kept (fontSize, color, a theme style)", a.name));
                                continue;
                            }
                        };
                        set_arg(out, &name, p.value);
                    }
                }
                "counterText" => {}
                "alignLabelWithHint" => set_arg(out, "alignLabelWithHint", a.value.clone()),
                other => match crate::widgets::prop_at_dart(Kind::TextField, &format!("decoration.{other}")) {
                    Some(prop) => {
                        let v = self.prop_value(Kind::TextField, prop.name, a.value.clone());
                        set_arg(out, prop.name, v);
                    }
                    None => self.error(a.pos, format!("InputDecoration: {other} isn't kept (labelText, hintText, prefixIcon, suffixIcon, border, filled, fillColor, hoverColor, contentPadding, isDense, labelStyle, hintStyle)")),
                },
            }
        }
    }

    fn input_border(&mut self, e: &Expr, out: &mut Call, focused: bool) {
        let (ty, c) = match &e.kind {
            ExprKind::Call(c) if c.name == "OutlineInputBorder" => ("outline", Some(c)),
            ExprKind::Call(c) if c.name == "UnderlineInputBorder" => ("underline", Some(c)),
            ExprKind::Name(n) if n == "InputBorder.none" => ("none", None),
            _ => {
                self.error(e.pos, "border is OutlineInputBorder(…), UnderlineInputBorder() or InputBorder.none");
                return;
            }
        };
        if !focused {
            set_arg(out, "borderType", s(e.pos, ty));
        }
        let Some(c) = c else { return };
        if let Some(r) = c.arg("borderRadius") {
            let v = self.value(r);
            if !focused { set_arg(out, "borderRadius", v); }
        }
        if let Some(ExprKind::Call(side)) = c.arg("borderSide").map(|x| &x.kind) {
            if side.name == "BorderSide" {
                if let Some(col) = side.arg("color").and_then(|x| self.color_value(x)) {
                    set_arg(out, if focused { "focusBorderColor" } else { "borderColor" }, s(e.pos, &col));
                }
                if let Some(w) = side.arg("width") {
                    let v = self.value(w);
                    if !focused { set_arg(out, "borderWidth", v); }
                }
            }
        }
    }

    // ------------------------------------------------------------ actions

    /// A callback's flows: `onTap: () => …` → [{'trigger': 'OnTap', 'actions': […]}]; a toggle's `onChanged` gives
    /// its On Toggled On / Off; an empty function, none.
    fn callback(&mut self, kind: Kind, name: &str, f: &Closure, pos: Pos) -> Vec<Expr> {
        self.callback_as(kind, name, f, pos, false)
    }

    fn callback_as(&mut self, kind: Kind, name: &str, f: &Closure, pos: Pos, tap_only: bool) -> Vec<Expr> {
        let Some(trigger) = callback_trigger(kind, name).filter(|t| !tap_only || matches!(*t, "OnTap" | "OnLongPress" | "OnDoubleTap")) else {
            self.error(pos, format!("{kind:?} has no {name} here"));
            return vec![];
        };
        if f.body.is_empty() {
            return vec![];
        }
        let param = f.params.first().cloned();
        if trigger == "Toggle" {
            // onChanged: (value) => state.x = value → On: x = true; Off: x = false
            if let ([stmt], Some(p)) = (f.body.as_slice(), &param) {
                if let StmtKind::Assign(target, op, Some(value)) = &stmt.kind {
                    if op == "=" && matches!(&value.kind, ExprKind::Name(n) if n == p) {
                        if let Some(var) = self.state_target(target) {
                            let on = update(stmt.pos, &var, "Set", "true");
                            let off = update(stmt.pos, &var, "Set", "false");
                            return vec![flow(pos, "OnToggledOn", vec![on]), flow(pos, "OnToggledOff", vec![off])];
                        }
                    }
                }
            }
            let actions = self.actions(f, param.as_deref(), Some(Param::Toggle));
            return match actions {
                Some(a) => vec![flow(pos, "OnToggledOn", a.clone()), flow(pos, "OnToggledOff", a)],
                None => vec![],
            };
        }
        let p = (crate::variable_sources::value_type(kind).is_some()).then_some(Param::WidgetValue);
        match self.actions(f, param.as_deref(), p) {
            Some(a) => vec![flow(pos, trigger, a)],
            None => vec![],
        }
    }

    /// The statements of a function as actions; None when one isn't an action (said where it is).
    fn actions(&mut self, f: &Closure, param: Option<&str>, p: Option<Param>) -> Option<Vec<Expr>> {
        let mut out = vec![];
        let mut ok = true;
        for st in &f.body {
            match &st.kind {
                StmtKind::Other(what) if what == "return" => {}
                StmtKind::Other(what) => {
                    let hint = if what == "`if`" {
                        "a condition is a Conditional action in flows: (get_formats('actions')), or the logic goes in a custom action (actions.myAction())"
                    } else {
                        "a page's actions are calls (navigation, a SnackBar, the app state, a custom action); other code goes in a custom action (actions.myAction())"
                    };
                    self.error(st.pos, format!("{what} in an action: {hint}"));
                    ok = false;
                }
                StmtKind::Assign(target, op, value) => match self.assign(target, op, value.as_ref(), param, p, st.pos) {
                    Some(a) => out.push(a),
                    None => ok = false,
                },
                StmtKind::Expr(e) => match self.action_call(e, param, p) {
                    Some(list) => out.extend(list),
                    None => ok = false,
                },
                // `final result = await http.get(…)`: an API call whose result is named (its output).
                StmtKind::Local(name, e) => match self.api_call(e, Some(name), param, p) {
                    Some(Some(a)) => out.push(a),
                    Some(None) => ok = false,
                    None => {
                        self.error(st.pos, format!("final {name} = …: a local variable is only an API call's result here (final {name} = await http.get(Uri.parse('https://…'))); a page's own state is Page(state: […]) with Update Page State, other code goes in a custom action (actions.myAction())"));
                        ok = false;
                    }
                },
            }
        }
        ok.then_some(out)
    }

    /// An API call: `http.get(Uri.parse('https://…'))` (also post, put, patch, delete, with `headers: {…}` and
    /// `body: '…'`), or a call of the project's API Calls tab `GetUsersCall.call(userId: '42')` (as the exported code
    /// calls it), `await` in front or not. None when `e` isn't one; Some(None) when it is one with a mistake (said).
    fn api_call(&mut self, e: &Expr, output: Option<&str>, param: Option<&str>, p: Option<Param>) -> Option<Option<Expr>> {
        let ExprKind::Call(c) = &e.kind else { return None };
        let pos = e.pos;
        // `http.get` is one dotted name, or `get` on the target `http`.
        let full = match c.target.as_deref().and_then(expr_text) {
            Some(t) => format!("{t}.{}", c.name),
            None => c.name.clone(),
        };
        let mut params: Vec<(String, Value)> = vec![];
        let (head, method) = full.rsplit_once('.').unwrap_or(("", full.as_str()));
        match (head, method) {
            ("http", m @ ("get" | "post" | "put" | "patch" | "delete")) => {
                let url = match c.positional.first().map(|u| &u.kind) {
                    Some(ExprKind::Call(u)) if u.target.is_none() && u.name == "Uri.parse" && u.positional.len() == 1 => {
                        match self.action_text(&u.positional[0], param, p) {
                            Some(t) => t,
                            None => return Some(None),
                        }
                    }
                    _ => {
                        self.error(pos, format!("http.{m}: its URL is Uri.parse('https://…')"));
                        return Some(None);
                    }
                };
                params.push(("method".into(), json!(m.to_uppercase())));
                params.push(("url".into(), json!(url)));
                for a in &c.args {
                    match a.name.as_str() {
                        "headers" => match &a.value.kind {
                            ExprKind::Map(entries) => {
                                let mut lines = vec![];
                                for (k, _, v) in entries {
                                    match self.action_text(v, param, p) {
                                        Some(v) => lines.push(format!("{k}: {v}")),
                                        None => return Some(None),
                                    }
                                }
                                params.push(("headers".into(), json!(lines.join("\n"))));
                            }
                            _ => {
                                self.error(a.value.pos, "headers is a map: headers: {'Authorization': 'Bearer …'}");
                                return Some(None);
                            }
                        },
                        "body" => match self.action_text(&a.value, param, p) {
                            Some(b) => params.push(("body".into(), json!(b))),
                            None => return Some(None),
                        },
                        other => {
                            self.error(a.pos, format!("http.{m}: {other} isn't kept (an API call has headers: and body:)"));
                            return Some(None);
                        }
                    }
                }
            }
            (class, "call") if class.ends_with("Call") && is_ident(class) && c.positional.is_empty() => {
                let wanted = &class[..class.len() - 4];
                let key = |n: &str| n.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
                let Some(call) = self.project.api_calls.iter().find(|x| key(&x.name) == key(wanted)) else {
                    let names: Vec<String> = self.project.api_calls.iter().map(|x| format!("{}Call", x.name)).collect();
                    self.error(pos, format!("{class} isn't an API call of the project: {}", if names.is_empty() { "it has none (the API Calls tab); a call to a URL is http.get(Uri.parse('https://…'))".into() } else { format!("its calls are {}", names.join(", ")) }));
                    return Some(None);
                };
                params.push(("call".into(), json!(call.name)));
                for a in &c.args {
                    let Some(v) = call.variables.iter().find(|v| key(&v.name) == key(&a.name)) else {
                        let names: Vec<&str> = call.variables.iter().map(|v| v.name.as_str()).collect();
                        self.error(a.pos, format!("{class}: {} isn't one of its variables ({})", a.name, if names.is_empty() { "it has none".into() } else { names.join(", ") }));
                        return Some(None);
                    };
                    match self.action_text(&a.value, param, p) {
                        Some(t) => params.push((format!("arg:{}", v.name), json!(t))),
                        None => return Some(None),
                    }
                }
            }
            _ => return None,
        }
        let mut action = json!({ "kind": "api_call", "params": Value::Object(params.into_iter().collect()) });
        if let Some(o) = output {
            action["output"] = json!(o);
        }
        Some(Some(json_expr(pos, &json!({ "Do": action }))))
    }

    /// The app state variable an assignment's target is (`context.read<AppState>().count`, `AppState.instance.count`).
    fn state_target(&self, target: &Expr) -> Option<String> {
        app_state_read(&expr_text(target)?)
    }

    fn assign(&mut self, target: &Expr, op: &str, value: Option<&Expr>, param: Option<&str>, p: Option<Param>, pos: Pos) -> Option<Expr> {
        let Some(var) = self.state_target(target) else {
            let t = expr_text(target).unwrap_or_else(|| "this".into());
            self.error(pos, format!("{t} = …: an action changes the app state (context.read<AppState>().name = value); a page's own state is Page(state: […]) with the action Update Page State (get_formats('actions')), setState isn't one"));
            return None;
        };
        if !self.project.app_state.iter().any(|v| v.name == var) {
            let names: Vec<String> = self.project.app_state.iter().map(|v| v.name.clone()).collect();
            let hint = crate::ai_builder::closest(&var, &names).map(|n| format!("did you mean {n}? ")).unwrap_or_default();
            self.error(pos, format!("the app state has no variable {var}: {hint}its variables are {} (add one with the app state tools)", if names.is_empty() { "none".into() } else { names.join(", ") }));
            return None;
        }
        let (op_name, text) = match (op, value) {
            ("++", None) => ("Increment", "1".to_string()),
            ("--", None) => ("Decrement", "1".to_string()),
            ("+=", Some(v)) => ("Increment", self.action_text(v, param, p)?),
            ("-=", Some(v)) => ("Decrement", self.action_text(v, param, p)?),
            ("=", Some(v)) => {
                // x = !x
                if let ExprKind::Computed(w) = &v.kind {
                    if w.starts_with("a negation") {
                        return Some(update(pos, &var, "Toggle", ""));
                    }
                }
                ("Set", self.action_text(v, param, p)?)
            }
            _ => {
                self.error(pos, format!("{op}: an app state variable is set (=), increased (+=, ++) or decreased (-=, --)"));
                return None;
            }
        };
        Some(update(pos, &var, op_name, &text))
    }

    /// A value in an action, as the action keeps it (text): a literal, the callback's value, an app state variable.
    fn action_text(&mut self, v: &Expr, param: Option<&str>, p: Option<Param>) -> Option<String> {
        match &v.kind {
            ExprKind::Str(s) => Some(s.clone()),
            ExprKind::Num(n) => Some(n.clone()),
            ExprKind::Bool(b) => Some(b.to_string()),
            ExprKind::Name(n) if Some(n.as_str()) == param => match p {
                Some(Param::WidgetValue) => Some(SELF_REF.into()),
                _ => {
                    self.error(v.pos, format!("{n} here: write onChanged: ({n}) => context.read<AppState>().name = {n}, alone, or the flows of the widget (get_formats('actions'))"));
                    None
                }
            },
            _ => match self.state_read(v) {
                Some(var) => Some(format!("{{{{{var}}}}}")),
                None => {
                    let what = match &v.kind { ExprKind::Computed(w) => w.clone(), _ => expr_text(v).unwrap_or_else(|| "this value".into()) };
                    self.error(v.pos, format!("{what} isn't a value an action keeps: a literal ('Hello', 42, true), the widget's value, an app state variable, or a code expression '{{{{= count + 1}}}}' (get_formats('actions'))"));
                    None
                }
            },
        }
    }

    /// A call in a callback, as actions: navigation, a SnackBar, the app state's lists, a custom action….
    fn action_call(&mut self, e: &Expr, param: Option<&str>, p: Option<Param>) -> Option<Vec<Expr>> {
        let pos = e.pos;
        let ExprKind::Call(c) = &e.kind else {
            let what = match &e.kind { ExprKind::Computed(w) => w.clone(), _ => expr_text(e).unwrap_or_else(|| "this".into()) };
            self.error(pos, format!("{what} isn't an action: {ACTION_CALLS}"));
            return None;
        };
        if let Some(read) = self.api_call(e, None, param, p) {
            return read.map(|a| vec![a]);
        }
        let target_text = c.target.as_deref().and_then(expr_text);
        let name = c.name.as_str();
        let first_str = || c.positional.first().and_then(str_of).map(str::to_string);
        match (target_text.as_deref(), name) {
            (None, "context.pushNamed" | "context.pushReplacementNamed" | "context.goNamed" | "context.push" | "context.go" | "context.pushReplacement") => {
                let page = self.page_ref(first_str(), c, pos)?;
                let replace = name.contains("go") || name.contains("Replacement");
                Some(vec![navigate(pos, page, replace)])
            }
            (None, "Navigator.pushNamed" | "Navigator.pushReplacementNamed" | "Navigator.restorablePushNamed" | "Navigator.pushNamedAndRemoveUntil") => {
                let route = c.positional.get(1).and_then(str_of).map(str::to_string);
                let page = self.page_ref(route, c, pos)?;
                Some(vec![navigate(pos, page, name != "Navigator.pushNamed")])
            }
            (Some("Navigator.of(context)"), "pushNamed" | "pushReplacementNamed") => {
                let page = self.page_ref(first_str(), c, pos)?;
                Some(vec![navigate(pos, page, name != "pushNamed")])
            }
            (None, "Navigator.push" | "Navigator.pushReplacement") | (Some("Navigator.of(context)"), "push" | "pushReplacement") => {
                // MaterialPageRoute(builder: (context) => const HomePage())
                let route = c.positional.iter().find(|x| matches!(&x.kind, ExprKind::Call(r) if r.name.ends_with("PageRoute")));
                let page_name = route.and_then(|r| match &r.kind {
                    ExprKind::Call(r) => r.arg("builder").and_then(|b| match &b.kind {
                        ExprKind::Closure(f) => f.body.first().and_then(|st| match &st.kind {
                            StmtKind::Expr(Expr { kind: ExprKind::Call(w), .. }) => Some(w.name.clone()),
                            _ => None,
                        }),
                        _ => None,
                    }),
                    _ => None,
                });
                let page = self.page_ref(page_name.map(|n| n.trim_end_matches("Widget").to_string()), c, pos)?;
                Some(vec![navigate(pos, page, name.contains("Replacement"))])
            }
            (None, "context.pop" | "Navigator.pop" | "context.safePop" | "Navigator.maybePop" | "GoRouter.of(context).pop") | (Some("Navigator.of(context)" | "GoRouter.of(context)"), "pop" | "maybePop") => {
                Some(vec![s(pos, "NavigateBack")])
            }
            (Some("ScaffoldMessenger.of(context)"), "showSnackBar") => {
                let bar = c.positional.first();
                let Some(ExprKind::Call(sb)) = bar.map(|b| &b.kind) else {
                    self.error(pos, "showSnackBar(SnackBar(content: Text('…')))");
                    return None;
                };
                let message = match sb.arg("content").and_then(|t| self.text_of(t)) {
                    Some((m, _)) => m,
                    None => {
                        self.error(sb.pos, "a SnackBar's content is a text here: SnackBar(content: Text('Saved!'))");
                        return None;
                    }
                };
                let millis = sb.arg("duration").map(|d| self.value(d)).and_then(|d| num_of(&d)).unwrap_or(4000.0);
                for a in &sb.args {
                    if !["content", "duration", "key"].contains(&a.name.as_str()) {
                        self.warn(a.pos, format!("SnackBar: {} isn't kept (a message and its duration)", a.name));
                    }
                }
                Some(vec![map(pos, vec![("ShowSnackBar", map(pos, vec![("message", s(pos, &message)), ("millis", num(pos, millis))]))])])
            }
            (Some("ScaffoldMessenger.of(context)"), "hideCurrentSnackBar" | "removeCurrentSnackBar") => {
                Some(vec![map(pos, vec![("Do", map(pos, vec![("kind", s(pos, "hide_snack_bar")), ("params", map(pos, vec![]))]))])])
            }
            (None, "setState") => match c.positional.first().map(|x| &x.kind) {
                Some(ExprKind::Closure(inner)) => self.actions(inner, param, p),
                _ => {
                    self.error(pos, "setState(() => …)");
                    None
                }
            },
            (None, "launchUrl" | "launchUrlString" | "launch") => {
                let url = match c.positional.first().map(|x| &x.kind) {
                    Some(ExprKind::Str(u)) => Some(u.clone()),
                    Some(ExprKind::Call(u)) if u.name == "Uri.parse" => u.positional.first().and_then(str_of).map(str::to_string),
                    _ => None,
                };
                match url {
                    Some(u) => Some(vec![map(pos, vec![("LaunchUrl", map(pos, vec![("url", s(pos, &u))]))])]),
                    None => {
                        self.error(pos, "launchUrl(Uri.parse('https://…')) with the address written out");
                        None
                    }
                }
            }
            (None, "Clipboard.setData") => {
                let text = match c.positional.first().map(|x| &x.kind) {
                    Some(ExprKind::Call(d)) if d.name == "ClipboardData" => d.arg("text").and_then(str_of).map(str::to_string),
                    _ => None,
                };
                match text {
                    Some(t) => Some(vec![map(pos, vec![("CopyToClipboard", map(pos, vec![("text", s(pos, &t))]))])]),
                    None => {
                        self.error(pos, "Clipboard.setData(ClipboardData(text: '…')) with the text written out");
                        None
                    }
                }
            }
            (None, "Future.delayed") => {
                let ms = c.positional.first().map(|d| self.value(d)).and_then(|d| num_of(&d));
                match ms {
                    Some(ms) => Some(vec![map(pos, vec![("Wait", map(pos, vec![("millis", num(pos, ms))]))])]),
                    None => {
                        self.error(pos, "Future.delayed(const Duration(milliseconds: 800))");
                        None
                    }
                }
            }
            (None, "showDialog") => {
                let dialog = c.arg("builder").and_then(|b| match &b.kind {
                    ExprKind::Closure(f) => f.body.first().and_then(|st| match &st.kind {
                        StmtKind::Expr(Expr { kind: ExprKind::Call(d), .. }) if d.name == "AlertDialog" => Some(d.clone()),
                        _ => None,
                    }),
                    _ => None,
                });
                let Some(d) = dialog else {
                    self.error(pos, "showDialog: a dialog here is an AlertDialog(title: Text('…'), content: Text('…')) with an Ok button; another one is a custom action or a component (the action Show Custom Dialog)");
                    return None;
                };
                let title = d.arg("title").and_then(|t| self.text_of(t)).map(|x| x.0).unwrap_or_default();
                let message = d.arg("content").and_then(|t| self.text_of(t)).map(|x| x.0).unwrap_or_default();
                if d.arg("actions").is_some() {
                    self.warn(pos, "AlertDialog: its buttons are one Ok button here (Show Alert Dialog)");
                }
                Some(vec![map(pos, vec![("ShowAlertDialog", map(pos, vec![("title", s(pos, &title)), ("message", s(pos, &message))]))])])
            }
            (Some(t), list_op @ ("add" | "remove" | "clear" | "insert" | "removeAt")) if app_state_read(t).is_some() => {
                let var = app_state_read(t).expect("checked");
                let (op, value, index) = match list_op {
                    "add" => ("AddToList", c.positional.first().and_then(|v| self.action_text(v, param, p))?, None),
                    "remove" => ("RemoveFromList", c.positional.first().and_then(|v| self.action_text(v, param, p))?, None),
                    "clear" => ("ClearList", String::new(), None),
                    "removeAt" => ("RemoveAtIndex", String::new(), Some(c.positional.first().and_then(|v| self.action_text(v, param, p))?)),
                    _ => ("InsertAtIndex", c.positional.get(1).and_then(|v| self.action_text(v, param, p))?, Some(c.positional.first().and_then(|v| self.action_text(v, param, p))?)),
                };
                let mut fields = vec![("variable", s(pos, &var)), ("op", s(pos, op)), ("value", s(pos, &value))];
                if let Some(i) = index {
                    fields.push(("index", s(pos, &i)));
                }
                Some(vec![map(pos, vec![("UpdateAppState", map(pos, fields))])])
            }
            (None, n) if n.starts_with("actions.") => {
                let action = &n["actions.".len()..];
                let Some(file) = crate::custom::find(self.project, "Actions", action) else {
                    let names: Vec<String> = self.project.custom_code.iter().filter(|f| f.category == "Actions").map(|f| f.name.clone()).collect();
                    let hint = crate::ai_builder::closest(action, &names).map(|n| format!("did you mean {n}? ")).unwrap_or_default();
                    self.error(pos, format!("the project has no custom action {action}: {hint}its custom actions are {}", if names.is_empty() { "none".into() } else { names.join(", ") }));
                    return None;
                };
                let params: Vec<String> = file.parameters.iter().map(|x| x.name.clone()).collect();
                let mut fields = vec![("name", s(pos, action))];
                let mut entries: Vec<(String, Expr)> = vec![];
                for (i, v) in c.positional.iter().enumerate() {
                    let Some(pname) = params.get(i) else {
                        self.error(v.pos, format!("{action} takes {} argument(s): {}", params.len(), params.join(", ")));
                        return None;
                    };
                    let text = self.action_text(v, param, p)?;
                    entries.push((format!("arg:{pname}"), s(v.pos, &text)));
                }
                for a in &c.args {
                    if a.name == "context" {
                        continue;
                    }
                    if !params.contains(&a.name) {
                        self.error(a.pos, format!("{action} has no parameter {}: its parameters are {}", a.name, if params.is_empty() { "none".into() } else { params.join(", ") }));
                        return None;
                    }
                    let text = self.action_text(&a.value, param, p)?;
                    entries.push((format!("arg:{}", a.name), s(a.value.pos, &text)));
                }
                let params_map = ex(pos, ExprKind::Map(entries.into_iter().map(|(k, v)| (k, pos, v)).collect()));
                let mut call_fields = vec![("kind", s(pos, "custom_action"))];
                let mut all = vec![("name".to_string(), pos, fields.remove(0).1)];
                if let ExprKind::Map(m) = params_map.kind {
                    all.extend(m);
                }
                call_fields.push(("params", ex(pos, ExprKind::Map(all))));
                Some(vec![map(pos, vec![("Do", map(pos, call_fields))])])
            }
            _ => {
                let shown = match &target_text {
                    Some(t) => format!("{t}.{name}(…)"),
                    None => format!("{name}(…)"),
                };
                self.error(pos, format!("{shown} isn't an action FullApp knows: {ACTION_CALLS}"));
                None
            }
        }
    }

    /// The page a navigation names (its name, its route, or its class), as its id.
    fn page_ref(&mut self, what: Option<String>, c: &Call, pos: Pos) -> Option<u64> {
        let Some(w) = what else {
            self.error(pos, format!("{}: the page is written out: context.pushNamed('HomePage')", c.name));
            return None;
        };
        let pages = &self.project.pages;
        let found = pages.iter().find(|p| p.name == w).or_else(|| pages.iter().find(|p| p.route == w)).or_else(|| pages.iter().find(|p| p.name.eq_ignore_ascii_case(&w) || p.route.eq_ignore_ascii_case(&w)));
        match found {
            Some(p) => Some(p.id),
            None => {
                let names: Vec<String> = pages.iter().map(|p| p.name.clone()).collect();
                let hint = crate::ai_builder::closest(&w, &names).map(|n| format!("did you mean '{n}'? ")).unwrap_or_default();
                self.error(pos, format!("no page is named '{w}' (nor has that route): {hint}the pages are {} (a new page: add its file first)", names.join(", ")));
                None
            }
        }
    }
}

/// The actions written as calls, for the messages.
const ACTION_CALLS: &str = "the actions written as calls are context.pushNamed('Page') (or Navigator.pushNamed(context, '/route')), context.goNamed('Page'), context.pop(), ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('…'))), context.read<AppState>().name = value (+=, ++, .add(x), .remove(x), .clear()), actions.myAction(…), launchUrl(Uri.parse('…')), Clipboard.setData(ClipboardData(text: '…')), Future.delayed(Duration(…)), showDialog(… AlertDialog …); any other action of the builder goes in flows: (get_formats('actions')), your own code in a custom action";

fn navigate(pos: Pos, page: u64, replace: bool) -> Expr {
    match replace {
        false => map(pos, vec![("NavigateTo", map(pos, vec![("page", num(pos, page as f64))]))]),
        true => map(pos, vec![("Do", map(pos, vec![("kind", s(pos, "navigate_to")), ("params", map(pos, vec![("page", s(pos, &page.to_string())), ("allow_back", s(pos, "false"))]))]))]),
    }
}

fn update(pos: Pos, var: &str, op: &str, value: &str) -> Expr {
    map(pos, vec![("UpdateAppState", map(pos, vec![("variable", s(pos, var)), ("op", s(pos, op)), ("value", s(pos, value))]))])
}

fn flow(pos: Pos, trigger: &str, actions: Vec<Expr>) -> Expr {
    map(pos, vec![("trigger", s(pos, trigger)), ("actions", list(pos, actions))])
}

/// The trigger a callback argument stands for on a widget of `kind` (`Toggle`: a toggle's onChanged, its two
/// triggers).
fn callback_trigger(kind: Kind, name: &str) -> Option<&'static str> {
    let toggles = matches!(kind, Kind::Switch | Kind::Checkbox | Kind::SwitchListTile | Kind::CheckboxListTile);
    let selects = matches!(kind, Kind::DropDown | Kind::Slider | Kind::ChoiceChips | Kind::RadioButton | Kind::RatingBar);
    Some(match name {
        "onTap" | "onPressed" if !toggles && !selects => "OnTap",
        "onLongPress" if !toggles => "OnLongPress",
        "onDoubleTap" if !toggles => "OnDoubleTap",
        "onChanged" if toggles => "Toggle",
        "onChanged" | "onSelected" if selects => "OnSelected",
        "onChanged" if matches!(kind, Kind::TextField | Kind::PinCode) => "OnChanged",
        // The day chosen: the Calendar's On Date Changed (crate::widgets::calendar).
        "onChanged" | "onDaySelected" if kind == Kind::Calendar => "OnChanged",
        "onSubmitted" | "onFieldSubmitted" if kind == Kind::TextField => "OnSubmit",
        _ => return None,
    })
}

/// A function that does nothing: `() {}`.
fn empty_callback(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Closure(f) if f.body.is_empty()) || matches!(e.kind, ExprKind::Null)
}

/// The enum types whose constants are read as their name: `MainAxisAlignment.spaceBetween` → 'spaceBetween'.
const ENUMS: &[&str] = &[
    "MainAxisAlignment", "CrossAxisAlignment", "MainAxisSize", "TextAlign", "BoxFit", "TextOverflow", "Clip", "BoxShape",
    "Axis", "WrapAlignment", "WrapCrossAlignment", "VerticalDirection", "ListTileControlAffinity", "BorderStyle",
    "StackFit", "FlexFit", "TextInputAction", "TextCapitalization", "TextInputType",
];

fn font_weight(n: &str) -> Option<u32> {
    Some(match n {
        "FontWeight.bold" => 700,
        "FontWeight.normal" => 400,
        _ => n.strip_prefix("FontWeight.w")?.parse().ok()?,
    })
}

/// [start, top, end, bottom] of a list of four numbers.
fn padding_of(e: &Expr) -> Option<[f64; 4]> {
    let ExprKind::List(items) = &e.kind else { return None };
    let n: Vec<f64> = items.iter().filter_map(num_of).collect();
    (n.len() == 4 && items.len() == 4).then(|| [n[0], n[1], n[2], n[3]])
}

/// `Alignment.center`, `Alignment.topRight`, `AlignmentDirectional.centerStart`, `Alignment(x, y)`: (x, y).
fn alignment_of(e: &Expr) -> Option<(f64, f64)> {
    match &e.kind {
        ExprKind::Name(n) => {
            let v = n.strip_prefix("Alignment.").or_else(|| n.strip_prefix("AlignmentDirectional."))?;
            let (y, x) = match v {
                "topLeft" | "topStart" => (-1.0, -1.0),
                "topCenter" => (-1.0, 0.0),
                "topRight" | "topEnd" => (-1.0, 1.0),
                "centerLeft" | "centerStart" => (0.0, -1.0),
                "center" => (0.0, 0.0),
                "centerRight" | "centerEnd" => (0.0, 1.0),
                "bottomLeft" | "bottomStart" => (1.0, -1.0),
                "bottomCenter" => (1.0, 0.0),
                "bottomRight" | "bottomEnd" => (1.0, 1.0),
                _ => return None,
            };
            Some((x, y))
        }
        ExprKind::Call(c) if c.name == "Alignment" || c.name == "AlignmentDirectional" => {
            let n: Vec<f64> = c.positional.iter().filter_map(num_of).collect();
            (n.len() == 2).then(|| (n[0], n[1]))
        }
        _ => None,
    }
}

/// An alignment as the Container's and Stack's choices name it (`topStart`…).
fn alignment_name(e: &Expr) -> Option<&'static str> {
    let (x, y) = alignment_of(e)?;
    const NAMES: [[&str; 3]; 3] = [["topStart", "topCenter", "topEnd"], ["centerStart", "center", "centerEnd"], ["bottomStart", "bottomCenter", "bottomEnd"]];
    let i = |v: f64| if v < -0.5 { Some(0) } else if v.abs() < 1e-9 { Some(1) } else if v > 0.5 { Some(2) } else { None };
    Some(NAMES[i(y)?][i(x)?])
}

/// `const BouncingScrollPhysics()`, `NeverScrollableScrollPhysics()`: the physics' class name.
fn scroll_physics(e: &Expr) -> Option<String> {
    let name = match &e.kind {
        ExprKind::Call(c) if c.args.is_empty() && c.positional.is_empty() && c.target.is_none() => c.name.clone(),
        ExprKind::Name(n) | ExprKind::Str(n) => n.clone(),
        _ => return None,
    };
    ["BouncingScrollPhysics", "ClampingScrollPhysics", "NeverScrollableScrollPhysics", "AlwaysScrollableScrollPhysics"].contains(&name.as_str()).then_some(name)
}

/// What a Flutter widget the builder doesn't have is, instead.
fn flutter_hint(name: &str) -> Option<&'static str> {
    Some(match name {
        "ExpansionTile" => "an Expandable (get_schema('Expandable')) holds a header and a body that opens",
        "ActionChip" | "Chip" | "FilterChip" | "ChoiceChip" | "InputChip" => "a row of chips is one ChoiceChips(options: ['a', 'b'], …) (get_schema('ChoiceChips'))",
        "FloatingActionButton" | "FloatingActionButton.extended" => "it is the page's: Scaffold(floatingActionButton: FloatingActionButton(onPressed: () {}, child: Icon(Icons.add)))",
        "Tooltip" => "a Tooltip widget holds what it describes (get_schema('Tooltip'))",
        "RichText" | "Text.rich" => "a RichText of TextSpans (get_schema('RichText'))",
        "BottomNavigationBar" | "NavigationBar" => "the bottom bar is the pages' nav_item (get_formats('page'))",
        "Drawer" => "a page's drawer is its setting drawer: true (get_formats('page'))",
        "TabBar" | "DefaultTabController" | "TabBarView" => "a TabBar holds its Tabs (get_schema('TabBar'))",
        "PageView" => "a PageView (get_schema('PageView'))",
        "Form" => "a Form holds its fields (get_schema('Form'))",
        "Positioned" => "a widget in a Stack is placed by its align (spec: {'align_self': 'x,y'}) and padding",
        "AspectRatio" => "an AspectRatio (get_schema('AspectRatio'))",
        "FittedBox" | "LayoutBuilder" | "Builder" | "StreamBuilder" | "FutureBuilder" | "Consumer" | "Selector" | "ValueListenableBuilder" | "AnimatedBuilder" => "the page is read as it shows, not built by code: data comes from bindings and generated children (get_formats('bindings'), get_formats('dynamic')); your own widget is a custom widget",
        "Material" | "Ink" | "Semantics" | "MediaQuery" | "Theme" | "DefaultTextStyle" | "IntrinsicHeight" | "IntrinsicWidth" | "LimitedBox" | "ConstrainedBox" | "FractionallySizedBox" | "Transform" | "Transform.scale" | "Transform.rotate" | "RotatedBox" => "write the widget it holds, with its settings (padding, width, height, align…)",
        _ => return None,
    })
}

// ---------------------------------------------------------------- helpers on calls

/// Space around a Container or a Card (Flutter's margin, a Padding around it): its own padding is inside it, so a
/// Container without colour around it, with that padding.
fn outer_space(w: &mut Call, p: [f64; 4], at: Pos) {
    let inner = std::mem::replace(w, Call::new("Container", at));
    w.args.push(arg("padding", list(at, p.iter().map(|x| num(at, *x)).collect())));
    w.args.push(arg("children", list(at, vec![ex(at, ExprKind::Call(inner))])));
}

/// A width or height given as a number is a fixed size (`width_mode: 'Fixed'`), unless the mode is given too.
fn fixed_sizes(w: &mut Call) {
    for axis in ["width", "height"] {
        let mode = format!("{axis}_mode");
        let given = w.args.iter().find(|a| a.name == axis).filter(|a| matches!(a.value.kind, ExprKind::Num(_))).map(|a| a.value.pos);
        if let Some(pos) = given {
            if !w.args.iter().any(|a| a.name == mode) {
                w.args.push(arg(&mode, s(pos, "Fixed")));
            }
        }
    }
}

/// Adds Additional Properties (`inspector: {'widget_fields': …}`) to a widget, into the `inspector` the text gives
/// it, if any (`ListView(primary: false, inspector: {'dynamic': …})`: the generated children stay).
fn set_widget_fields(w: &mut Call, fields: serde_json::Map<String, Value>, pos: Pos) {
    let given = w.args.iter_mut().find(|a| a.name == "inspector");
    match given {
        Some(a) => match &mut a.value.kind {
            ExprKind::Map(entries) => match entries.iter_mut().find(|(k, _, _)| k == "widget_fields") {
                Some((_, _, wf)) => {
                    if let ExprKind::Map(own) = &mut wf.kind {
                        for (k, v) in fields {
                            if !own.iter().any(|(o, _, _)| *o == k) {
                                own.push((k, pos, json_expr(pos, &v)));
                            }
                        }
                    }
                }
                None => entries.push(("widget_fields".into(), pos, json_expr(pos, &Value::Object(fields)))),
            },
            _ => {}
        },
        None => w.args.push(arg("inspector", json_expr(pos, &json!({ "widget_fields": Value::Object(fields) })))),
    }
}

/// The builder's prop for a Flutter argument of the same meaning, on a widget written under the builder's kind
/// (`Button(…)`, as the files show it): the colours Flutter's buttons and boxes name otherwise.
fn flutter_prop_name(kind: Kind, name: &str) -> Option<&'static str> {
    match (kind, name) {
        (Kind::Button, "foregroundColor" | "textColor") => Some("color"),
        (Kind::Button | Kind::IconButton | Kind::Container | Kind::Card | Kind::TextField, "backgroundColor") => Some("fillColor"),
        (Kind::IconButton, "color" | "foregroundColor") => Some("iconColor"),
        (Kind::Container | Kind::Card, "color") => Some("fillColor"),
        (Kind::ListTile, "tileColor" | "backgroundColor") => Some("tileColor"),
        (Kind::Switch | Kind::Checkbox, "value") => Some("initialValue"),
        _ => None,
    }
}

/// Sets an argument, replacing the one of that name.
fn set_arg(w: &mut Call, name: &str, value: Expr) {
    w.args.retain(|a| a.name != name);
    w.args.push(arg(name, value));
}

/// Sets an entry of the widget's `spec` map (its stored settings: `align_self`, `outer_padding`).
fn set_spec(w: &mut Call, key: &str, value: &str, pos: Pos) {
    match w.args.iter_mut().find(|a| a.name == "spec") {
        Some(a) => {
            if let ExprKind::Map(entries) = &mut a.value.kind {
                entries.retain(|(k, _, _)| k != key);
                entries.push((key.into(), pos, s(pos, value)));
            }
        }
        None => w.args.push(arg("spec", map(pos, vec![(key, s(pos, value))]))),
    }
}

/// Adds a binding of the prop `key` to an app state variable.
fn set_bindings(w: &mut Call, key: &str, variable: &str, pos: Pos) {
    let binding = map(pos, vec![("source", s(pos, "AppState")), ("name", s(pos, variable))]);
    match w.args.iter_mut().find(|a| a.name == "bindings") {
        Some(a) => {
            if let ExprKind::Map(entries) = &mut a.value.kind {
                entries.retain(|(k, _, _)| k != key);
                entries.push((key.into(), pos, binding));
            }
        }
        None => w.args.push(arg("bindings", map(pos, vec![(key, binding)]))),
    }
}

/// A JSON value as an expression of the text, at `pos`.
pub(crate) fn json_expr(pos: Pos, v: &Value) -> Expr {
    let kind = match v {
        Value::Null => ExprKind::Null,
        Value::Bool(b) => ExprKind::Bool(*b),
        Value::Number(n) => ExprKind::Num(n.to_string()),
        Value::String(t) => ExprKind::Str(t.clone()),
        Value::Array(items) => ExprKind::List(items.iter().map(|x| json_expr(pos, x)).collect()),
        Value::Object(o) => ExprKind::Map(o.iter().map(|(k, x)| (k.clone(), pos, json_expr(pos, x))).collect()),
    };
    ex(pos, kind)
}

/// A colour of the props ('#RRGGBB', a theme name, '' for none) in its stored form, for a page's settings.
fn color_json(c: &str) -> Value {
    if c.is_empty() {
        return json!("None");
    }
    match c.strip_prefix('#').and_then(|h| u32::from_str_radix(h, 16).ok().map(|v| (h.len(), v))) {
        Some((6, v)) => json!({ "Custom": [(v >> 16) & 255, (v >> 8) & 255, v & 255, 255] }),
        Some((8, v)) => json!({ "Custom": [(v >> 16) & 255, (v >> 8) & 255, v & 255, v >> 24] }),
        _ => json!({ "Theme": c }),
    }
}

fn stored_color(pos: Pos, c: &str) -> Expr {
    json_expr(pos, &color_json(c))
}

/// A short Dart text of an expression made of names and calls (for app state reads and messages):
/// `context.watch<AppState>().count`, `Theme.of(context).colorScheme.primary`.
pub(crate) fn expr_text(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Name(n) => Some(n.clone()),
        ExprKind::Member(t, m) => Some(format!("{}.{m}", expr_text(t)?)),
        ExprKind::Call(c) => {
            let types = if c.types.is_empty() { String::new() } else { format!("<{}>", c.types.join(", ")) };
            let mut args: Vec<String> = c.positional.iter().map(|p| expr_text(p).unwrap_or_else(|| "…".into())).collect();
            args.extend(c.args.iter().map(|a| format!("{}: {}", a.name, expr_text(&a.value).unwrap_or_else(|| "…".into()))));
            let head = match &c.target {
                Some(t) => format!("{}.{}", expr_text(t)?, c.name),
                None => c.name.clone(),
            };
            Some(format!("{head}{types}({})", args.join(", ")))
        }
        ExprKind::Str(t) => Some(super::string(t)),
        ExprKind::Num(n) => Some(n.clone()),
        ExprKind::Bool(b) => Some(b.to_string()),
        ExprKind::Null => Some("null".into()),
        _ => None,
    }
}

// ---------------------------------------------------------------- the writer's side

/// A value the writer writes as Dart code, as it is (`Colors…`, `EdgeInsets.all(8.0)`, a callback): a JSON string
/// with this mark in front, which no text of a page holds.
pub(crate) const RAW: &str = "\u{0}dart:";

fn raw(code: impl Into<String>) -> Value {
    Value::String(format!("{RAW}{}", code.into()))
}

/// The Dart code of a value marked `RAW`.
pub(crate) fn raw_code(v: &Value) -> Option<&str> {
    v.as_str().and_then(|s| s.strip_prefix(RAW))
}

/// Flutter's enum of a choice prop, by its name, where the builder's choices are that enum's values.
fn choice_enum(kind: Kind, prop: &str) -> Option<&'static str> {
    Some(match (kind, prop) {
        (_, "mainAxisAlignment") => "MainAxisAlignment",
        (Kind::Wrap, "crossAxisAlignment") => "WrapCrossAlignment",
        (_, "crossAxisAlignment") => "CrossAxisAlignment",
        (_, "textAlign") => "TextAlign",
        (_, "fit") => "BoxFit",
        (_, "overflow") => "TextOverflow",
        (_, "clipBehavior") => "Clip",
        (Kind::Container, "shape") => "BoxShape",
        (Kind::Wrap, "direction") => "Axis",
        (Kind::Wrap, "alignment" | "runAlignment") => "WrapAlignment",
        (Kind::Wrap, "verticalDirection") => "VerticalDirection",
        (Kind::Container | Kind::Stack, "alignment") => "AlignmentDirectional",
        (Kind::Image | Kind::CircleImage, "alignment") => "Alignment",
        (_, "controlAffinity") => "ListTileControlAffinity",
        _ => return None,
    })
}

fn is_ident(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The props whose value is a Material icon's name.
fn icon_prop(prop: &str) -> bool {
    prop == "icon" || prop.ends_with("Icon")
}

/// `[s, t, e, b]` as Flutter writes it: `EdgeInsets.all(8.0)`, `EdgeInsets.symmetric(horizontal: 16.0)`,
/// `EdgeInsetsDirectional.fromSTEB(…)`.
fn show_padding(v: &Value) -> Option<String> {
    let items = v.as_array().filter(|a| a.len() == 4)?;
    let n: Vec<&serde_json::Number> = items.iter().filter_map(|x| x.as_number()).collect();
    if n.len() != 4 {
        return None;
    }
    let f: Vec<f64> = n.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
    if f.iter().all(|x| *x == f[0]) {
        return Some(format!("EdgeInsets.all({})", n[0]));
    }
    if f[0] == f[2] && f[1] == f[3] {
        let mut parts = vec![];
        if f[0] != 0.0 { parts.push(format!("horizontal: {}", n[0])); }
        if f[1] != 0.0 { parts.push(format!("vertical: {}", n[1])); }
        return Some(format!("EdgeInsets.symmetric({})", parts.join(", ")));
    }
    Some(format!("EdgeInsetsDirectional.fromSTEB({}, {}, {}, {})", n[0], n[1], n[2], n[3]))
}

/// A widget's arguments as the Dart view writes them (`super::widget_args`), in Flutter's forms where the reader
/// reads them back the same: colours `Color(0xFF…)`, choices `MainAxisAlignment.center`, `FontWeight.w600`,
/// paddings `EdgeInsets…`, icons `Icons.home`, a Text's text first and unnamed (`Text('Hi', …)`, an argument named
/// ''), sizes (a width given is a fixed one), and the flows as callbacks when each reads back the same.
pub(crate) fn show_args(kind_name: &str, args: &mut Vec<(String, Value)>, project: &Project, root: bool, id: Option<u64>) {
    let Some(kind) = registry_kind(kind_name) else { return };
    // Sizes: `width: 72.0` is a fixed width; another mode is written beside it.
    let template = match root {
        true => crate::storage::page_root_template(kind),
        false => serde_json::to_value(dart_template(kind)).unwrap_or_default(),
    };
    for axis in ["width", "height"] {
        let mode = format!("{axis}_mode");
        if !args.iter().any(|(k, v)| *k == axis && v.is_number()) {
            continue;
        }
        let shown = args.iter().position(|(k, _)| *k == mode);
        let effective = shown.map(|i| args[i].1.clone()).unwrap_or_else(|| template["props"][&mode].clone());
        match (effective.as_str() == Some("Fixed"), shown) {
            (true, Some(i)) => { args.remove(i); }
            (false, None) => {
                let at = args.iter().position(|(k, _)| *k == axis).map_or(args.len(), |i| i + 1);
                args.insert(at, (mode, effective));
            }
            _ => {}
        }
    }
    let spec = crate::widgets::spec(kind);
    for (name, v) in args.iter_mut() {
        let prop = spec.and_then(|s| s.props.iter().find(|p| p.name == name.as_str()));
        let ty = prop.map(|p| p.ty);
        let shown = match (ty, &*v) {
            (Some(crate::widgets::PropType::Color), Value::String(c)) if c.starts_with('#') => {
                let h = &c[1..];
                match h.len() {
                    6 => Some(format!("Color(0xFF{})", h.to_uppercase())),
                    8 => Some(format!("Color(0x{})", h.to_uppercase())),
                    _ => None,
                }
            }
            (Some(crate::widgets::PropType::Choice(_)), Value::String(c)) if is_ident(c) => choice_enum(kind, name).map(|e| format!("{e}.{c}")),
            (Some(crate::widgets::PropType::Integer), Value::Number(n)) if name == "fontWeight" => match n.as_u64() {
                Some(700) => Some("FontWeight.bold".into()),
                Some(w) if (100..=900).contains(&w) && w % 100 == 0 => Some(format!("FontWeight.w{w}")),
                _ => None,
            },
            (Some(crate::widgets::PropType::Text), Value::String(i)) if icon_prop(name) && is_ident(i) && i.chars().next().is_some_and(|c| c.is_ascii_lowercase()) => Some(format!("Icons.{i}")),
            (_, Value::Array(_)) if name == "padding" || (prop.is_some_and(|p| p.ty == crate::widgets::PropType::Object) && ["buttonPadding", "iconPadding", "contentPadding"].contains(&name.as_str())) => show_padding(v),
            _ => None,
        };
        if let Some(code) = shown {
            *v = raw(code);
        }
    }
    // Text('Hi', …), Icon(Icons.home, …)
    let first = match kind {
        Kind::Text => args.iter().position(|(k, v)| k == "text" && v.is_string()),
        Kind::Icon => args.iter().position(|(k, v)| k == "icon" && raw_code(v).is_some()),
        _ => None,
    };
    if let Some(i) = first {
        let (_, v) = args.remove(i);
        args.insert(0, (String::new(), v));
    }
    // flows → callbacks
    if let Some(i) = args.iter().position(|(k, _)| k == "flows") {
        if let Some(callbacks) = show_flows(kind, &args[i].1, project, id) {
            args.remove(i);
            for (k, code) in callbacks.into_iter().rev() {
                args.insert(i, (k, raw(code)));
            }
        }
    }
}

/// A colour of a page's settings as the files write one: `{'Theme': 'Primary'}` → `'Primary'`, `{'Custom': [r, g, b,
/// a]}` → `Color(0xAARRGGBB)`, `'None'` → `null` (read back by `color_value` and `color_json`).
fn color_ref_code(v: &Value) -> Option<String> {
    if let Some(t) = v.get("Theme").and_then(|t| t.as_str()) {
        return Some(super::string(t));
    }
    if let Some(c) = v.get("Custom").and_then(|c| c.as_array()) {
        let n: Vec<u64> = c.iter().map(|x| x.as_u64().filter(|x| *x < 256)).collect::<Option<_>>()?;
        let [r, g, b, a] = n.as_slice() else { return None };
        return Some(format!("Color(0x{a:02X}{r:02X}{g:02X}{b:02X})"));
    }
    (v.as_str() == Some("None")).then(|| "null".into())
}

/// `Theme.of(context).textTheme.titleLarge` for the theme text style 'Title Large'.
fn text_theme_code(style: &str) -> Option<String> {
    let mut words = style.split(' ');
    let (n, size) = (words.next()?, words.next()?);
    let member = format!("textTheme.{}{size}", n.to_lowercase());
    (words.next().is_none() && theme_text_style(&member).as_deref() == Some(style)).then(|| format!("Theme.of(context).{member}"))
}

/// The page's app bar (its stored map) as `AppBar(…)`: only what differs from the app bar Flutter gives a page that
/// can go back, as `Lower::app_bar` reads it. None when the map holds what an AppBar can't say (the bar's own height).
fn app_bar_code(bar: &Value) -> Option<String> {
    let mut read = serde_json::to_value(crate::model::AppBar::default()).ok()?;
    read["back_button"] = json!(true);
    let o = bar.as_object()?;
    // `after_body` is the Widget Tree's order (the builder's), not something the AppBar says.
    if o.keys().any(|k| read.get(k).is_none() && k != "after_body") {
        return None;
    }
    let get = |k: &str| o.get(k).unwrap_or(&read[k]).clone();
    let differs = |k: &str| get(k) != read[k];
    let height = match differs("appbar_height") {
        true => Some(number_text(get("appbar_height").as_f64()?)),
        false => None,
    };
    let mut style = vec![];
    if differs("title_style") {
        style.push(get("title_style").as_str().and_then(text_theme_code)?);
    }
    let mut args = vec![];
    let (text, button) = (get("text_color"), get("button_color"));
    if differs("text_color") || differs("button_color") {
        if text == button {
            args.push(format!("foregroundColor: {}", color_ref_code(&text)?));
        } else {
            if differs("text_color") {
                style.push(format!("TextStyle(color: {})", color_ref_code(&text)?));
            }
            if differs("button_color") {
                args.push(format!("iconTheme: IconThemeData(color: {})", color_ref_code(&button)?));
            }
        }
    }
    let title = super::string(get("title").as_str()?);
    let title = match style.as_slice() {
        [] => format!("Text({title})"),
        [one] => format!("Text({title}, style: {one})"),
        [theme, color] => format!("Text({title}, style: {theme}.copyWith(color: {}))", color.strip_prefix("TextStyle(color: ")?.strip_suffix(')')?),
        _ => return None,
    };
    args.insert(0, format!("title: {title}"));
    if differs("fill") {
        args.push(format!("backgroundColor: {}", color_ref_code(&get("fill"))?));
    }
    if differs("center_title") {
        args.push(format!("centerTitle: {}", get("center_title")));
    }
    if differs("elevation") {
        args.push(format!("elevation: {}", number_text(get("elevation").as_f64()?)));
    }
    if differs("toolbar_height") {
        args.push(format!("toolbarHeight: {}", number_text(get("toolbar_height").as_f64()?)));
    }
    if differs("back_button") {
        args.push(format!("automaticallyImplyLeading: {}", get("back_button")));
    }
    let one = format!("AppBar({})", args.join(", "));
    let bar = match one.len() < 80 {
        true => one,
        false => format!("AppBar(\n{}\n)", args.iter().map(|a| format!("  {a},")).collect::<Vec<_>>().join("\n")),
    };
    Some(match height {
        Some(h) => format!("PreferredSize(\n  preferredSize: Size.fromHeight({h}),\n  child: {},\n)", bar.replace('\n', "\n  ")),
        None => bar,
    })
}

/// The page's settings a `Scaffold(…)` says (`appBar`, `backgroundColor`, `floatingActionButton`,
/// `resizeToAvoidBottomInset`), taken out of `fields` (the page's fields that differ from a new page's): the
/// arguments of the Scaffold, its body aside. Those it can't say stay in `fields` (written `app_bar: {…}`).
pub(crate) fn show_scaffold(fields: &mut serde_json::Map<String, Value>) -> Vec<(String, String)> {
    let mut out = vec![];
    if let Some(code) = fields.get("app_bar").filter(|b| b.is_object()).and_then(app_bar_code) {
        fields.remove("app_bar");
        out.push(("appBar".into(), code));
    }
    if let Some(code) = fields.get("background").and_then(color_ref_code) {
        fields.remove("background");
        out.push(("backgroundColor".into(), code));
    }
    if let Some(icon) = fields.get("fab").and_then(|f| f.as_str()).filter(|i| is_ident(i) && i.starts_with(|c: char| c.is_ascii_lowercase())) {
        out.push(("floatingActionButton".into(), format!("FloatingActionButton(onPressed: () {{}}, child: Icon(Icons.{icon}))")));
        fields.remove("fab");
    }
    if fields.get("disable_resize_to_avoid_bottom_inset") == Some(&json!(true)) {
        fields.remove("disable_resize_to_avoid_bottom_inset");
        out.push(("resizeToAvoidBottomInset".into(), "false".into()));
    }
    out
}

/// A widget's flows as callbacks (`onTap: () => context.pushNamed('Home')`), when each reads back as the same flow;
/// None to keep `flows: […]`.
fn show_flows(kind: Kind, flows: &Value, project: &Project, id: Option<u64>) -> Option<Vec<(String, String)>> {
    let list = flows.as_array()?;
    let original: Vec<crate::model::ActionFlow> = serde_json::from_value(flows.clone()).ok()?;
    let mut out: Vec<(String, String)> = vec![];
    let mut i = 0;
    while i < list.len() {
        let trigger = list[i].get("trigger")?.as_str()?;
        let actions = list[i].get("actions")?.as_array()?;
        if actions.is_empty() {
            return None;
        }
        let (name, param, take) = match trigger {
            "OnTap" if matches!(kind, Kind::Button | Kind::IconButton) => ("onPressed", false, 1),
            "OnTap" => ("onTap", false, 1),
            "OnLongPress" => ("onLongPress", false, 1),
            "OnDoubleTap" => ("onDoubleTap", false, 1),
            "OnChanged" => ("onChanged", true, 1),
            "OnSubmit" => ("onSubmitted", true, 1),
            "OnSelected" => ("onChanged", true, 1),
            "OnToggledOn" => ("onChanged", true, 2),
            _ => return None,
        };
        if callback_trigger(kind, name).is_none() || out.iter().any(|(k, _)| k == name) {
            return None;
        }
        let code = if take == 2 {
            // On: x = true and Off: x = false → (value) => x = value; the same actions on both → (value) { … }
            let next = list.get(i + 1)?;
            if next.get("trigger")?.as_str()? != "OnToggledOff" {
                return None;
            }
            let off = next.get("actions")?.as_array()?;
            let set = |a: &[Value], v: &str| -> Option<String> {
                let [one] = a else { return None };
                let u = one.get("UpdateAppState")?;
                (u.get("op")?.as_str()? == "Set" && u.get("value")?.as_str()? == v && u.get("index").is_none()).then(|| u.get("variable")?.as_str().map(str::to_string)).flatten()
            };
            match (set(actions, "true"), set(off, "false")) {
                (Some(a), Some(b)) if a == b => format!("(value) => context.read<AppState>().{a} = value"),
                _ if actions == off => closure(actions, project, true, id)?,
                _ => return None,
            }
        } else {
            closure(actions, project, param, id)?
        };
        out.push((name.to_string(), code));
        i += take;
    }
    // Read back, they must give the same flows.
    let mut low = Lower::new(project);
    let mut back = vec![];
    for (name, code) in &out {
        let e = super::parse::parse_value(code)?;
        let ExprKind::Closure(f) = &e.kind else { return None };
        back.extend(low.callback(kind, name, f, e.pos));
    }
    if !low.errors.is_empty() {
        return None;
    }
    let mut v = Value::Array(back.iter().map(super::expr_json).collect::<Option<Vec<_>>>()?);
    super::normalize_flows(&mut v);
    let text = serde_json::to_string(&v).ok()?;
    let text = match id {
        Some(id) => text.replace(SELF_REF, &format!("{{{{{}{id}}}}}", crate::variable_sources::WIDGET_REF)),
        None if text.contains(SELF_REF) => return None,
        None => text,
    };
    let back: Vec<crate::model::ActionFlow> = serde_json::from_str(&text).ok()?;
    (back == original).then_some(out)
}

/// The function of a flow's actions: `() => a` for one, `() async {\n  a;\n  b;\n}` for more.
fn closure(actions: &[Value], project: &Project, param: bool, id: Option<u64>) -> Option<String> {
    let statements: Vec<String> = actions.iter().map(|a| statement(a, project, id)).collect::<Option<_>>()?;
    let head = if param { "(value)" } else { "()" };
    match statements.as_slice() {
        [one] if !one.starts_with("await ") && !one.starts_with("final ") => Some(format!("{head} => {one}")),
        _ => {
            let is_async = statements.iter().any(|s| s.starts_with("await ") || s.contains(" = await "));
            Some(format!("{head}{} {{\n{}\n}}", if is_async { " async" } else { "" }, statements.iter().map(|s| format!("  {s};")).collect::<Vec<_>>().join("\n")))
        }
    }
}

/// A value of an action as a Dart literal the reader reads back as the same text.
fn literal(v: &str) -> String {
    let plain_number = {
        let t = v.strip_prefix('-').unwrap_or(v);
        let (int, frac) = t.split_once('.').map_or((t, None), |(a, b)| (a, Some(b)));
        !int.is_empty() && int.chars().all(|c| c.is_ascii_digit()) && (int == "0" || !int.starts_with('0'))
            && frac.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()))
    };
    match v {
        "true" | "false" => v.into(),
        _ if plain_number => v.into(),
        _ => super::string(v),
    }
}

/// One action as a call (`context.pushNamed('Home')`), when it is one the reader reads back.
fn statement(a: &Value, project: &Project, id: Option<u64>) -> Option<String> {
    if a.as_str() == Some("NavigateBack") {
        return Some("context.pop()".into());
    }
    let o = a.as_object().filter(|o| o.len() == 1)?;
    let (k, x) = o.iter().next()?;
    let page_name = |id: u64| project.pages.iter().find(|p| p.id == id).filter(|p| project.pages.iter().filter(|q| q.name == p.name).count() == 1).map(|p| super::string(&p.name));
    let state = |name: &str| format!("context.read<AppState>().{name}");
    match k.as_str() {
        "NavigateTo" => Some(format!("context.pushNamed({})", page_name(x.get("page")?.as_u64()?)?)),
        "ShowSnackBar" => {
            let m = x.get("message")?.as_str()?;
            let ms = x.get("millis")?.as_u64()?;
            let duration = if ms == 4000 { String::new() } else { format!(", duration: Duration(milliseconds: {ms})") };
            Some(format!("ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text({}){duration}))", super::string(m)))
        }
        "UpdateAppState" => {
            let var = x.get("variable")?.as_str()?;
            if !is_ident(var) {
                return None;
            }
            let value = x.get("value").and_then(|v| v.as_str()).unwrap_or("");
            let index = x.get("index").and_then(|v| v.as_str());
            let own = id.map(|i| format!("{{{{{}{i}}}}}", crate::variable_sources::WIDGET_REF));
            let val = if own.as_deref() == Some(value) { "value".to_string() } else { literal(value) };
            Some(match (x.get("op")?.as_str()?, index) {
                ("Set", None) => format!("{} = {val}", state(var)),
                ("Toggle", None) if value.is_empty() => format!("{0} = !{0}", state(var)),
                ("Increment", None) if value == "1" => format!("{}++", state(var)),
                ("Decrement", None) if value == "1" => format!("{}--", state(var)),
                ("Increment", None) => format!("{} += {val}", state(var)),
                ("Decrement", None) => format!("{} -= {val}", state(var)),
                ("AddToList", None) => format!("{}.add({val})", state(var)),
                ("RemoveFromList", None) => format!("{}.remove({val})", state(var)),
                ("ClearList", None) if value.is_empty() => format!("{}.clear()", state(var)),
                ("RemoveAtIndex", Some(i)) if value.is_empty() => format!("{}.removeAt({})", state(var), literal(i)),
                ("InsertAtIndex", Some(i)) => format!("{}.insert({}, {val})", state(var), literal(i)),
                _ => return None,
            })
        }
        "LaunchUrl" => Some(format!("launchUrl(Uri.parse({}))", super::string(x.get("url")?.as_str()?))),
        "CopyToClipboard" => Some(format!("Clipboard.setData(ClipboardData(text: {}))", super::string(x.get("text")?.as_str()?))),
        "Wait" => Some(format!("await Future.delayed(Duration(milliseconds: {}))", x.get("millis")?.as_u64()?)),
        "ShowAlertDialog" => Some(format!(
            "showDialog(context: context, builder: (context) => AlertDialog(title: Text({}), content: Text({})))",
            super::string(x.get("title")?.as_str()?), super::string(x.get("message")?.as_str()?))),
        "Do" => {
            let kind = x.get("kind")?.as_str()?;
            let params = x.get("params").and_then(|p| p.as_object()).cloned().unwrap_or_default();
            let o = x.as_object()?;
            let output = o.get("output").and_then(|d| d.as_str()).unwrap_or("");
            if o.get("disabled").is_some_and(|d| d != &json!(false)) || o.get("output").is_some_and(|d| !d.is_string()) || (!output.is_empty() && kind != "api_call") || o.keys().any(|k| !["kind", "params", "disabled", "output"].contains(&k.as_str())) {
                return None;
            }
            match kind {
                "api_call" => {
                    let get = |k: &str| params.get(k).and_then(|v| v.as_str());
                    let call = if let Some(name) = get("call") {
                        // A call of the API Calls tab, as the exported code calls it.
                        let class: String = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w[..1].to_uppercase() + &w[1..]).collect();
                        if !is_ident(&class) || class.starts_with(|c: char| c.is_ascii_digit()) {
                            return None;
                        }
                        let mut args = vec![];
                        for (k, v) in &params {
                            if k == "call" {
                                continue;
                            }
                            let var = k.strip_prefix("arg:").filter(|v| is_ident(v))?;
                            args.push(format!("{var}: {}", super::string(v.as_str()?)));
                        }
                        format!("{class}Call.call({})", args.join(", "))
                    } else {
                        let method = get("method")?.to_lowercase();
                        if !["get", "post", "put", "patch", "delete"].contains(&method.as_str()) || params.keys().any(|k| !["method", "url", "headers", "body"].contains(&k.as_str())) {
                            return None;
                        }
                        let mut args = vec![format!("Uri.parse({})", super::string(get("url")?))];
                        if let Some(h) = get("headers").filter(|h| !h.is_empty()) {
                            let entries: Vec<String> = h.split('\n').map(|l| l.split_once(": ").map(|(k, v)| format!("{}: {}", super::string(k), literal(v)))).collect::<Option<_>>()?;
                            args.push(format!("headers: {{{}}}", entries.join(", ")));
                        }
                        if let Some(b) = get("body").filter(|b| !b.is_empty()) {
                            args.push(format!("body: {}", super::string(b)));
                        }
                        format!("http.{method}({})", args.join(", "))
                    };
                    match output {
                        "" => Some(format!("await {call}")),
                        out if is_ident(out) => Some(format!("final {out} = await {call}")),
                        _ => None,
                    }
                }
                "navigate_to" if params.len() == 2 && params.get("allow_back")?.as_str()? == "false" => {
                    Some(format!("context.goNamed({})", page_name(params.get("page")?.as_str()?.parse().ok()?)?))
                }
                "hide_snack_bar" if params.is_empty() => Some("ScaffoldMessenger.of(context).hideCurrentSnackBar()".into()),
                "custom_action" => {
                    let name = params.get("name")?.as_str()?;
                    if !is_ident(name) {
                        return None;
                    }
                    let mut args = vec![];
                    for (k, v) in &params {
                        if k == "name" {
                            continue;
                        }
                        let p = k.strip_prefix("arg:")?;
                        args.push(format!("{p}: {}", literal(v.as_str()?)));
                    }
                    Some(format!("await actions.{name}({})", args.join(", ")))
                }
                _ => None,
            }
        }
        _ => None,
    }
}
