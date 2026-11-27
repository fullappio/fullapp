//! The compositions the form widgets share (phase 5, step 6; conception § 3.5, § 3.17): Material's ListTile, the
//! InputDecorator of a TextField / DropdownButtonFormField, the fixed-size controls (Checkbox, Radio, Switch, the
//! IconButton of a counter…), and a reader of the Dart a widget's `code()` writes, so that each `build` takes its
//! values (text styles, paddings, borders) from the very call the export writes.

use super::build::{BuildCx, Platform, Special};
use super::compose;
use super::geom::{Edges, Size};
use super::prim::forms::{DecoratorSpec, ListTileSpec};
use super::prim::{LeafRule, ParagraphBox, Prim, TextOverflow, TextWidthBasis};
use super::style::{dart_span, Inherited};
use super::text::{ParagraphSpec, Span, TextAlign};
use super::geom::Alignment;
use super::tree::{Border, BorderSide, BoxId, Decoration, DecorationPosition, Paint, Transform};
use crate::core::model::Node;
use std::rc::Rc;

// ---------------------------------------------------------------------------------------------------------------
// The exported Dart, read back.

/// A call of the exported Dart on one line (`dart::Call::flat`): its name, positional and named arguments.
#[derive(Clone, Debug, Default)]
pub struct Dart {
    pub name: String,
    pub positional: Vec<String>,
    pub args: Vec<(String, String)>,
}

/// Splits at the top-level commas (outside brackets and quotes).
fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut escaped = false;
    for (i, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match (quote, ch) {
            (Some(_), '\\') => escaped = true,
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(ch),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ',') if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}

/// `name:` at the start of an argument (an identifier then a colon).
fn named(part: &str) -> Option<(&str, &str)> {
    let i = part.find(':')?;
    let key = part[..i].trim();
    (!key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !key.starts_with(|c: char| c.is_ascii_digit()))
        .then(|| (key, part[i + 1..].trim()))
}

impl Dart {
    /// `Name(…)` or `Name<T>(…)`, or `Name.ctor(…)`; `None` for anything else.
    pub fn parse(s: &str) -> Option<Dart> {
        let s = s.trim().trim_start_matches("const ");
        let open = s.find('(')?;
        if !s.ends_with(')') {
            return None;
        }
        let name = s[..open].trim();
        let name = name.split('<').next().unwrap_or(name).to_string();
        let inner = &s[open + 1..s.len() - 1];
        let mut d = Dart { name, ..Dart::default() };
        for part in split_top(inner) {
            match named(part) {
                Some((k, v)) => d.args.push((k.to_string(), v.to_string())),
                None => d.positional.push(part.to_string()),
            }
        }
        Some(d)
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.args.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
    pub fn num(&self, name: &str) -> Option<f64> {
        self.get(name).and_then(|v| v.trim_end_matches(".toDouble()").trim().parse().ok())
    }
    pub fn flag(&self, name: &str) -> Option<bool> {
        self.get(name).and_then(|v| v.parse().ok())
    }
    pub fn call(&self, name: &str) -> Option<Dart> {
        self.get(name).and_then(Dart::parse)
    }
    pub fn child(&self) -> Option<Dart> {
        self.call("child")
    }
    /// The first call named `name` among this one and its `child:` chain.
    pub fn find(&self, name: &str) -> Option<Dart> {
        let mut c = Some(self.clone());
        while let Some(d) = c {
            if d.name == name {
                return Some(d);
            }
            c = d.child();
        }
        None
    }
}

/// `EdgeInsetsDirectional.fromSTEB(s, t, e, b)`, `EdgeInsets.all(v)`, `EdgeInsets.symmetric(…)`,
/// `EdgeInsets.zero`, `EdgeInsets.only(…)` (LTR).
pub fn dart_edges(v: &str) -> Option<Edges> {
    let v = v.trim().trim_start_matches("const ");
    if v.ends_with(".zero") {
        return Some(Edges::ZERO);
    }
    let d = Dart::parse(v)?;
    let n = |s: &String| s.trim().parse::<f64>().ok();
    match d.name.as_str() {
        "EdgeInsetsDirectional.fromSTEB" | "EdgeInsets.fromLTRB" => {
            let p: Vec<f64> = d.positional.iter().filter_map(n).collect();
            (p.len() == 4).then(|| Edges::ltrb(p[0], p[1], p[2], p[3]))
        }
        "EdgeInsets.all" | "EdgeInsetsDirectional.all" => d.positional.first().and_then(n).map(Edges::all),
        "EdgeInsets.symmetric" | "EdgeInsetsDirectional.symmetric" => {
            let h = d.num("horizontal").unwrap_or(0.0);
            let v = d.num("vertical").unwrap_or(0.0);
            Some(Edges::ltrb(h, v, h, v))
        }
        "EdgeInsets.only" | "EdgeInsetsDirectional.only" => Some(Edges::ltrb(
            d.num("left").or(d.num("start")).unwrap_or(0.0),
            d.num("top").unwrap_or(0.0),
            d.num("right").or(d.num("end")).unwrap_or(0.0),
            d.num("bottom").unwrap_or(0.0),
        )),
        _ => None,
    }
}

/// `BorderRadius.circular(r)` → every corner.
pub fn dart_radius(v: &str) -> Option<[f64; 4]> {
    let d = Dart::parse(v)?;
    match d.name.as_str() {
        "BorderRadius.circular" => d.positional.first()?.trim().parse().ok().map(|r| [r; 4]),
        "BorderRadius.only" => {
            let corner = |k: &str| d.get(k).and_then(|c| Dart::parse(c)?.positional.first()?.trim().parse().ok()).unwrap_or(0.0);
            Some([corner("topLeft"), corner("topRight"), corner("bottomRight"), corner("bottomLeft")])
        }
        _ => None,
    }
}

/// The text of a Dart string literal (`'Option 1'`), unescaped; `None` for an expression.
pub fn dart_string(v: &str) -> Option<String> {
    let v = v.trim();
    let inner = v.strip_prefix('\'').and_then(|s| s.strip_suffix('\''))?;
    Some(inner.replace("\\'", "'").replace("\\$", "$").replace("\\\\", "\\"))
}

// ---------------------------------------------------------------------------------------------------------------
// Boxes.

/// A fixed-size box the widget draws itself (`widgets::<w>::paint`, part `part`).
pub fn painted_leaf(cx: &mut BuildCx, n: &Node, size: Size, part: u8, flutter: &'static str) -> BoxId {
    let b = compose::leaf(&mut cx.tree, LeafRule::Fixed(size));
    cx.tree.node_mut(b).origin.flutter = flutter;
    cx.special.insert(b, Special::Paint(Rc::new(n.clone()), part));
    b
}

/// A box as big as its constraints allow, drawn by the widget (a slider's track, a signature pad…).
pub fn painted_fill(cx: &mut BuildCx, n: &Node, rule: LeafRule, part: u8, flutter: &'static str) -> BoxId {
    let b = compose::leaf(&mut cx.tree, rule);
    cx.tree.node_mut(b).origin.flutter = flutter;
    cx.special.insert(b, Special::Paint(Rc::new(n.clone()), part));
    b
}

/// `Text(text, style:, maxLines:, overflow:, softWrap:)`.
pub fn text(cx: &mut BuildCx, span: Span, align: TextAlign, max_lines: Option<u32>, soft_wrap: bool, overflow: TextOverflow) -> BoxId {
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.align = align;
    spec.max_lines = max_lines;
    spec.text_scale = cx.media.text_scale;
    let p = ParagraphBox::new(cx.text, spec, soft_wrap, overflow, TextWidthBasis::Parent);
    let b = compose::paragraph(&mut cx.tree, p);
    cx.tree.node_mut(b).origin.flutter = "Text";
    b
}

/// `Text(text, style: <dart style>)` with the defaults of `Text`.
pub fn dart_text(cx: &mut BuildCx, style: &str, s: &str, inherit: Inherited) -> BoxId {
    let span = dart_span(cx, style, s.to_string(), inherit);
    text(cx, span, TextAlign::Start, None, true, TextOverflow::Clip)
}

/// The editor's canvas lays fields and list tiles out as the original's does, in Material 2 (FlutterFlow's themes:
/// no inputGap, Material 2's paddings, text lines at their font's height, a tile's minimum vertical padding 4); the
/// preview and the exact layout keep Material 3, as the exported app.
pub fn canvas_m2(cx: &BuildCx) -> bool {
    cx.mode == super::Mode::Builder && !cx.preview()
}

/// `ThemeData.materialTapTargetSize` of the emulated platform: `padded` on a phone, Android and iOS alike.
pub fn tap_target_padded(cx: &BuildCx) -> bool {
    matches!(cx.platform, Platform::Android | Platform::Ios)
}

/// `VisualDensity.baseSizeAdjustment` of a density (`standard` 0, `compact` −2 → −8 dp).
pub fn density_adjustment(compact: bool) -> f64 {
    if compact { -8.0 } else { 0.0 }
}

/// Checkbox / Radio (`checkbox.dart:515`, `radio.dart:732`): `kMinInteractiveDimension` padded, minus 8 shrink-
/// wrapped, plus the density's adjustment, square.
pub fn toggle_size(padded: bool, compact: bool) -> Size {
    let s = if padded { 48.0 } else { 40.0 } + density_adjustment(compact);
    Size::new(s, s)
}

/// Switch (`switch.dart:587`, `_SwitchConfigM3`): 52 wide plus the theme's horizontal padding of 4 on each side,
/// 48 high padded (`switchMinSize.height + 8`), 40 shrink-wrapped. The adaptive Switch of an iPhone is 60 × 48 as
/// well (`_SwitchConfigCupertino`, without padding).
pub fn switch_size(padded: bool) -> Size {
    Size::new(60.0, if padded { 48.0 } else { 40.0 })
}

/// `IconButton` (Material 3, `_IconButtonM3`): 40 × 40 at least plus the density, inside `_InputPadding(48)` when
/// padded. The icon (24) and its padding (8) fit in it.
pub fn icon_button_size(cx: &BuildCx, icon: f64) -> Size {
    let inner = (icon + 16.0).max(40.0);
    let s = if tap_target_padded(cx) { inner.max(48.0) } else { inner };
    Size::new(s, s)
}

// ---------------------------------------------------------------------------------------------------------------
// ListTile

pub struct Tile {
    pub leading: Option<BoxId>,
    pub title: BoxId,
    pub subtitle: Option<BoxId>,
    pub trailing: Option<BoxId>,
    pub dense: bool,
    /// `visualDensity` (horizontal, vertical): the theme's (standard) unless the tile sets one.
    pub density: (f64, f64),
    /// `contentPadding` (LTR), `None` for Material 3's start 16, end 24.
    pub padding: Option<Edges>,
    pub color: Option<u32>,
    pub radius: Option<[f64; 4]>,
}

/// `Material(color: transparent)` › `ListTile.build`: InkWell › Ink(ShapeDecoration(tileColor, shape)) ›
/// SafeArea(minimum: contentPadding, top: false, bottom: false) › `_ListTile`.
pub fn list_tile(cx: &mut BuildCx, t: Tile) -> BoxId {
    let mut spec = ListTileSpec::m3(t.leading.is_some(), t.subtitle.is_some(), t.trailing.is_some(), t.dense, t.density);
    // Material 2's minimum vertical padding on the canvas (72-checkboxlisttile/01: 64 high, Dense 56).
    if canvas_m2(cx) { spec.min_vertical_padding = 4.0; }
    let kids: Vec<BoxId> = [t.leading, Some(t.title), t.subtitle, t.trailing].into_iter().flatten().collect();
    let tile = compose::multi(&mut cx.tree, Prim::ListTile(spec), &kids, "ListTile");
    let p = t.padding.unwrap_or(Edges::ltrb(16.0, 0.0, 24.0, 0.0));
    // SafeArea: the device's side insets (MediaQuery.padding) when larger than the minimum.
    let m = cx.media.padding;
    let safe = Edges::ltrb(p.left.max(m.left), p.top, p.right.max(m.right), p.bottom);
    let padded = compose::padding(&mut cx.tree, safe, Some(tile));
    cx.tree.node_mut(padded).origin.flutter = "SafeArea";
    let ink = Decoration { color: t.color, border_radius: t.radius, ..Decoration::default() };
    let ink = compose::proxy(&mut cx.tree, Paint::Decoration(ink, DecorationPosition::Background), Some(padded), "Ink");
    let well = compose::proxy(&mut cx.tree, Paint::None, Some(ink), "InkWell");
    compose::proxy(&mut cx.tree, Paint::None, Some(well), "Material")
}

// ---------------------------------------------------------------------------------------------------------------
// InputDecorator

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FieldBorder {
    None,
    /// Its side, and the corners its fill takes when written (`borderRadius`: UnderlineInputBorder's outer path).
    Underline(BorderSide, Option<[f64; 4]>),
    /// Side, corner radii (top-left, top-right, bottom-right, bottom-left), `gapPadding` (4).
    Outline(BorderSide, [f64; 4], f64),
}

impl FieldBorder {
    /// `OutlineInputBorder(borderSide: BorderSide(color:, width:), borderRadius: BorderRadius.circular(r))`,
    /// `UnderlineInputBorder(…)`, `InputBorder.none`.
    pub fn from_dart(cx: &BuildCx, v: &str) -> FieldBorder {
        if v.trim() == "InputBorder.none" {
            return FieldBorder::None;
        }
        let Some(d) = Dart::parse(v) else { return FieldBorder::None };
        let side = d.call("borderSide").map_or(BorderSide::solid(1.0, 0xFF00_0000), |s| {
            BorderSide::solid(s.num("width").unwrap_or(1.0), s.get("color").and_then(|c| super::style::dart_color(cx, c)).unwrap_or(0xFF00_0000))
        });
        match d.name.as_str() {
            "OutlineInputBorder" => FieldBorder::Outline(side, d.get("borderRadius").and_then(dart_radius).unwrap_or([4.0; 4]), d.num("gapPadding").unwrap_or(4.0)),
            _ => FieldBorder::Underline(side, d.get("borderRadius").and_then(dart_radius)),
        }
    }
    fn is_outline(&self) -> bool {
        matches!(self, FieldBorder::Outline(..))
    }
}

pub struct Field {
    pub input: Option<BoxId>,
    /// The inline label (`labelText`) and its style.
    pub label: Option<Span>,
    pub hint: Option<Span>,
    /// The prefix icon (`prefixIcon`), before the input.
    pub prefix_icon: Option<BoxId>,
    pub suffix_icon: Option<BoxId>,
    pub content_padding: Option<Edges>,
    pub dense: bool,
    pub filled: bool,
    pub fill: Option<u32>,
    pub border: FieldBorder,
    pub is_empty: bool,
    /// The message of a field that failed Validate Form (`errorText`), in its style.
    pub error: Option<Span>,
    /// `VisualDensity.baseSizeAdjustment.dy`: 0 (standard), -8 for FlutterFlow's canvas (compact, a desktop's).
    pub density_dy: f64,
}

/// `InputDecorator.build` (Material 3): the content padding, floating label height and input gap of its border,
/// then `_Decorator` (`_RenderDecoration`) over the `_BorderContainer` (fill and border).
pub fn input_decorator(cx: &mut BuildCx, f: Field) -> BoxId {
    let outline = f.border.is_outline();
    let label_size = f.label.as_ref().map_or(16.0, |l| l.font_size);
    let m2 = canvas_m2(cx);
    let (padding, floating) = if m2 {
        // Material 2's paddings, as the original's canvas lays its fields out (69-textfield/01: 41 high dense and
        // outlined, 17-dense-bascule 49, 19-enabled-bascule 25 filled): no gap before the input.
        let p = match (outline, f.filled, f.dense) {
            (true, _, true) => Edges::ltrb(12.0, 20.0, 12.0, 12.0),
            (true, _, false) => Edges::ltrb(12.0, 24.0, 12.0, 16.0),
            (false, true, true) => Edges::ltrb(12.0, 8.0, 12.0, 8.0),
            (false, true, false) => Edges::all(12.0),
            (false, false, true) => Edges::ltrb(0.0, 8.0, 0.0, 8.0),
            (false, false, false) => Edges::ltrb(0.0, 12.0, 0.0, 12.0),
        };
        (p, if outline { 0.0 } else { (4.0 + 0.75 * label_size) * cx.media.text_scale })
    } else if outline {
        (if f.dense { Edges::ltrb(12.0, 16.0, 12.0, 8.0) } else { Edges::ltrb(12.0, 20.0, 12.0, 12.0) }, 0.0)
    } else {
        let v = if f.dense { 4.0 } else { 8.0 };
        let h = if f.filled { 12.0 } else { 0.0 };
        (Edges::ltrb(h, v, h, v), (4.0 + 0.75 * label_size) * cx.media.text_scale)
    };
    let content_padding = f.content_padding.unwrap_or(padding);
    let input_gap = match f.border {
        _ if m2 => 0.0,
        FieldBorder::Outline(_, _, gap) => gap,
        _ if f.filled => 4.0,
        _ => 0.0,
    };
    // The container: the fill and the border, as big as the decorator makes it.
    let (border, radius) = match f.border {
        FieldBorder::None => (None, None),
        FieldBorder::Underline(s, r) => (Some(Border { bottom: s, ..Border::default() }), r),
        FieldBorder::Outline(s, r, _) => (Some(Border::all(s.width, s.color)), Some(r)),
    };
    let border_weight = match f.border { FieldBorder::None => 0.0, FieldBorder::Underline(s, _) | FieldBorder::Outline(s, _, _) => s.width };
    let decoration = Decoration { color: if f.filled { f.fill } else { None }, border, border_radius: radius, ..Decoration::default() };
    let container = compose::leaf(&mut cx.tree, LeafRule::Smallest);
    {
        let b = cx.tree.node_mut(container);
        b.paint = Paint::Decoration(decoration, DecorationPosition::Background);
        b.origin.flutter = "_BorderContainer";
    }
    // The label floats (scaled to 0.75, over the border's top for an outline, `_RenderDecoration.paint`) once the field
    // has text, and while it shows a hint too: FlutterFlow writes such a field with `FloatingLabelBehavior.always`
    // (crate::widget::text_field), its captures show the label above the hint (FinWallet's loginPage, Blurred Shapes
    // Login). Otherwise it is inline, in the input's place, and the hint hidden under it (`_hasInlineLabel`).
    let floats = !f.is_empty || (f.label.is_some() && f.hint.is_some());
    let label = f.label.map(|s| {
        let t = text(cx, s, TextAlign::Start, Some(1), true, TextOverflow::Ellipsis);
        if floats { compose::transform(&mut cx.tree, Transform::scale(0.75, 0.75, Alignment::TOP_LEFT), Some(t)) } else { t }
    });
    let hint = f.hint.filter(|_| f.is_empty).map(|s| text(cx, s, TextAlign::Start, None, true, TextOverflow::Clip));
    // `_HelperError._buildError`: `Text(errorText, style: errorStyle, overflow: ellipsis)`.
    let error = f.error.map(|s| text(cx, s, TextAlign::Start, None, true, TextOverflow::Ellipsis));
    let spec = DecoratorSpec {
        content_padding,
        input_gap,
        floating_label_height: floating,
        outline,
        is_dense: f.dense,
        is_collapsed: false,
        is_empty: f.is_empty,
        maintain_hint_size: true,
        density_dy: f.density_dy,
        floating_label_progress: if floats { 1.0 } else { 0.0 },
        border_weight,
        align_label_with_hint: false,
        expands: false,
        input: f.input.is_some(),
        label: label.is_some(),
        hint: hint.is_some(),
        prefix_icon: f.prefix_icon.is_some(),
        suffix_icon: f.suffix_icon.is_some(),
        helper_error: error.is_some(),
    };
    let kids: Vec<BoxId> = [Some(container), f.input, label, hint, f.prefix_icon, f.suffix_icon, error].into_iter().flatten().collect();
    compose::multi(&mut cx.tree, Prim::InputDecorator(spec), &kids, "InputDecorator")
}

/// A text of the code as the app shows it: a literal, or a translated one (`AppLocalizations.of(context)!.<name>`, a
/// project with languages, crate::localization::expression) in the language the canvas shows: the project's text of
/// that name. The translated ones were read as their key (`txt_…`) or not at all: VocoStar's menus showed keys and
/// lost their hint. The variables it shows have their values, as a Text's (crate::render::resolve_text): a
/// translated text's (`.hello(userName.toString())`) and a literal's (`'Hello ${AppState.instance.userName}'`) were
/// shown as their code.
pub fn dart_shown(cx: &BuildCx, v: &str) -> Option<String> {
    let n = &crate::export::codegen::Names::STANDARD;
    if let Some(member) = v.trim().strip_prefix(&n.apply("«localizations».of(context)!.")) {
        let name = member.split_once('(').map_or(member, |(name, _)| name);
        let text = crate::localization::text_named(cx.project, name)?;
        return Some(crate::render::resolve_text(cx.project, cx.rt, &text));
    }
    match interpolated(v) {
        Some(parts) => Some(parts.into_iter().map(|(text, code)| if code { shown_value(cx, &text) } else { text }).collect()),
        None => dart_string(v),
    }
}

/// A string literal that interpolates code (`'Hi ${AppState.instance.userName}'`): its text and its code, in order
/// (code: true); None for another value or a literal without code.
fn interpolated(v: &str) -> Option<Vec<(String, bool)>> {
    let chars: Vec<char> = v.trim().strip_prefix('\'')?.strip_suffix('\'')?.chars().collect();
    let mut parts: Vec<(String, bool)> = vec![(String::new(), false)];
    let mut i = 0;
    let push = |parts: &mut Vec<(String, bool)>, c: char| match parts.last_mut() {
        Some((text, false)) => text.push(c),
        _ => parts.push((c.to_string(), false)),
    };
    while i < chars.len() {
        match chars[i] {
            '\\' => {
                let c = chars.get(i + 1).copied().unwrap_or('\\');
                push(&mut parts, match c { 'n' => '\n', 'r' => '\r', 't' => '\t', c => c });
                i += 2;
            }
            '$' if chars.get(i + 1) == Some(&'{') => {
                let mut depth = 0;
                let mut j = i + 2;
                while j < chars.len() && !(chars[j] == '}' && depth == 0) {
                    match chars[j] { '{' => depth += 1, '}' => depth -= 1, _ => {} }
                    j += 1;
                }
                parts.push((chars[i + 2..j.min(chars.len())].iter().collect(), true));
                i = j + 1;
            }
            '$' if chars.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic() || *c == '_') => {
                let mut j = i + 1;
                while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') { j += 1; }
                parts.push((chars[i + 1..j].iter().collect(), true));
                i = j;
            }
            '\'' => return None,
            c => {
                push(&mut parts, c);
                i += 1;
            }
        }
    }
    parts.iter().any(|(_, code)| *code).then_some(parts)
}

/// The value the canvas shows for a variable's code (`AppState.instance.userName`): the value of the app state's,
/// page's or constant variable the generator writes so (crate::editor::code::custom::value_dart), as a Text shows it; other code
/// as it is written.
fn shown_value(cx: &BuildCx, code: &str) -> String {
    let rt = cx.rt;
    let keys = rt.app_state.keys().chain(rt.page_state.keys()).chain(rt.constants.keys());
    for key in keys {
        if crate::editor::code::custom::value_dart(&format!("{{{{{key}}}}}"), &Default::default(), cx.project) == code {
            return crate::render::resolve_text(cx.project, rt, &format!("{{{{{key}}}}}"));
        }
    }
    format!("${{{code}}}")
}

/// A list of texts of the code (`dart_shown` each).
pub fn dart_texts(cx: &BuildCx, v: &str) -> Option<Vec<String>> {
    let v = v.trim().trim_end_matches(".toList()");
    let inner = v.strip_prefix('[')?.strip_suffix(']')?;
    split_top(inner).into_iter().map(|item| dart_shown(cx, item)).collect()
}

pub fn dart_strings(v: &str) -> Option<Vec<String>> {
    let v = v.trim().trim_end_matches(".toList()");
    let inner = v.strip_prefix('[')?.strip_suffix(']')?;
    split_top(inner)
        .into_iter()
        .map(|item| match Dart::parse(item) {
            Some(d) => d.positional.first().and_then(|s| dart_string(s)),
            None => dart_string(item),
        })
        .collect()
}

/// `Row(mainAxisSize: MainAxisSize.min, children:)` (cross axis centred).
pub fn row_min(cx: &mut BuildCx, kids: &[BoxId]) -> BoxId {
    use super::prim::{FlexSpec, MainAxisSize};
    compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, kids)
}

/// `Column(mainAxisSize: MainAxisSize.min, children:)` (cross axis centred).
pub fn column_min(cx: &mut BuildCx, kids: &[BoxId]) -> BoxId {
    use super::prim::{FlexSpec, MainAxisSize};
    let spec = FlexSpec { direction: super::geom::Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
    compose::flex(&mut cx.tree, spec, kids)
}

/// `Wrap(direction:, alignment:, spacing:, runSpacing:)`.
pub fn wrap(cx: &mut BuildCx, vertical: bool, alignment: &str, spacing: f64, run_spacing: f64, kids: &[BoxId]) -> BoxId {
    use super::prim::{WrapAlignment, WrapSpec};
    let alignment = match alignment {
        "WrapAlignment.center" => WrapAlignment::Center,
        "WrapAlignment.end" => WrapAlignment::End,
        "WrapAlignment.spaceBetween" => WrapAlignment::SpaceBetween,
        "WrapAlignment.spaceAround" => WrapAlignment::SpaceAround,
        "WrapAlignment.spaceEvenly" => WrapAlignment::SpaceEvenly,
        _ => WrapAlignment::Start,
    };
    let spec = WrapSpec {
        direction: if vertical { super::geom::Axis::Vertical } else { super::geom::Axis::Horizontal },
        alignment,
        spacing,
        run_spacing,
        ..WrapSpec::default()
    };
    compose::wrap(&mut cx.tree, spec, kids)
}

/// A box as wide and high as its bounded constraints, else `w` × `h` (`_RenderSlider.computeDryLayout`).
pub struct MaxOr {
    pub w: f64,
    pub h: f64,
}

impl super::prim::CustomBox for MaxOr {
    fn name(&self) -> &'static str {
        "MaxOr"
    }
    fn dry_layout(&self, c: super::geom::Constraints) -> Size {
        c.constrain(Size::new(if c.max_w.is_finite() { c.max_w } else { self.w }, if c.max_h.is_finite() { c.max_h } else { self.h }))
    }
    fn intrinsic(&self, dim: super::prim::Intrinsic, _extent: f64) -> f64 {
        if dim.is_width() { self.w } else { self.h }
    }
}

/// A length of the exported Dart: a number, `double.infinity`, `MediaQuery.sizeOf(context).width * f`.
pub fn dart_len(cx: &BuildCx, v: &str) -> Option<f64> {
    let v = v.trim();
    if v == "double.infinity" {
        return Some(f64::INFINITY);
    }
    if let Some(rest) = v.strip_prefix("MediaQuery.sizeOf(context).") {
        let (axis, f) = rest.split_once('*')?;
        let f: f64 = f.trim().parse().ok()?;
        return Some(if axis.trim() == "width" { cx.media.size.w } else { cx.media.size.h } * f);
    }
    v.parse().ok()
}

/// `BoxDecoration(color:, borderRadius:, border: Border.all(color:, width:), boxShadow: [BoxShadow(…)])`.
pub fn dart_box_decoration(cx: &BuildCx, v: &str) -> Decoration {
    use super::style::dart_color;
    use super::tree::BoxShadow;
    let Some(d) = Dart::parse(v) else { return Decoration::default() };
    let border = d.call("border").map(|b| Border::all(b.num("width").unwrap_or(1.0), b.get("color").and_then(|c| dart_color(cx, c)).unwrap_or(0xFF00_0000)));
    let shadows = d
        .get("boxShadow")
        .and_then(|l| l.trim().strip_prefix('[')?.strip_suffix(']').map(str::to_string))
        .map(|l| {
            split_top(&l)
                .into_iter()
                .filter_map(Dart::parse)
                .map(|s| {
                    let dy = s.call("offset").and_then(|o| o.positional.get(1)?.trim().parse().ok()).unwrap_or(0.0);
                    let dx = s.call("offset").and_then(|o| o.positional.first()?.trim().parse().ok()).unwrap_or(0.0);
                    BoxShadow {
                        color: s.get("color").and_then(|c| dart_color(cx, c)).unwrap_or(0x3300_0000),
                        dx,
                        dy,
                        blur_radius: s.num("blurRadius").unwrap_or(0.0),
                        spread_radius: s.num("spreadRadius").unwrap_or(0.0),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    Decoration {
        color: d.get("color").and_then(|c| dart_color(cx, c)),
        border,
        border_radius: d.get("borderRadius").and_then(dart_radius),
        shadows,
        ..Decoration::default()
    }
}

/// The value of a widget in the canvas's runtime (preview interactions), if any.
pub fn rt_val<'a>(cx: &'a BuildCx, n: &Node) -> Option<&'a crate::render::RtVal> {
    cx.rt.vals.get(&n.id)
}

/// A `TextFormField(style:, obscureText:, decoration: InputDecoration(…))` of the exported Dart showing `value`:
/// TextField's style is `bodyLarge` merged with `style` (text_field.dart), the InputDecorator's base style; the
/// input is its EditableText, one line as high as a line of that style (`preferredLineHeight`, a space when empty).
/// The inline label is `titleMedium` ⊕ base ⊕ Material 3's `bodyLarge` ⊕ `labelStyle`, height 1
/// (`_getInlineLabelStyle`); the hint `bodyLarge` ⊕ base in `onSurfaceVariant` ⊕ `hintStyle`.
/// `TextFormField(…)` with `value` typed in; `error` the message of a failed Validate Form; the input's box is a part
/// of node `part_of` (where the preview puts its live text box).
pub fn text_form_field(cx: &mut BuildCx, field: &Dart, value: &str, error: Option<String>, part_of: Option<u64>) -> BoxId {
    use super::style::{dart_color, BODY_LARGE};
    let style = field.get("style").map(str::to_string).unwrap_or_else(|| crate::export::codegen::style("bodyLarge"));
    // The canvas's Material 2 lines are as high as their font (69-textfield/01: the field 41 high).
    let m2 = canvas_m2(cx);
    let body = if m2 { Inherited { height: None, leading_distribution: None, ..BODY_LARGE } } else { BODY_LARGE };
    let base = dart_span(cx, &style, String::new(), body);
    let inherit = Inherited { size: base.font_size, letter_spacing: Some(base.letter_spacing.unwrap_or(0.5)), height: if m2 { base.height } else { Some(base.height.unwrap_or(1.5)) }, ..body };
    let obscure = field.flag("obscureText").unwrap_or(false);
    let shown = if obscure { "•".repeat(value.chars().count()) } else { value.to_string() };
    let align = match field.get("textAlign") {
        Some("TextAlign.center") => TextAlign::Center,
        Some("TextAlign.end") => TextAlign::End,
        _ => TextAlign::Start,
    };
    let mut input_span = base.clone();
    input_span.text = if shown.is_empty() { " ".into() } else { shown };
    // The preview edits the text in a live text box over the field: the canvas draws everything but the text.
    if cx.rt.live_inputs && cx.preview() {
        input_span.color = Some(0);
    }
    let input = text(cx, input_span, align, Some(1), false, TextOverflow::Clip);
    if let Some(id) = part_of {
        cx.part(id, input);
    }
    let deco = field.call("decoration").unwrap_or_default();
    let error = error.map(|message| match deco.get("errorStyle") {
        Some(es) => dart_span(cx, es, message, super::style::BODY_SMALL),
        // Material 3's `errorStyle`: the theme's `bodySmall` (Roboto 12) in `colorScheme.error`.
        None => {
            let mut s = base.clone();
            s.text = message;
            s.font_family = "Roboto".into();
            s.font_size = 12.0;
            s.font_weight = 400;
            s.letter_spacing = Some(0.4);
            s.height = Some(16.0 / 12.0);
            s.color = Some(ERROR);
            s
        }
    });
    // Translated ones (a project with languages: `AppLocalizations.of(context)!.emailAddress`) shown in the canvas's
    // language, as a Text's: they were dropped (FinWallet's login fields had neither label nor hint).
    let label = deco.get("labelText").and_then(|v| dart_shown(cx, v)).map(|t| {
        let mut s = match deco.get("labelStyle") {
            // `bodyLarge` (16) comes after the base style: a label style without a size keeps 16.
            Some(ls) => dart_span(cx, ls, t, Inherited { size: 16.0, ..inherit }),
            None => {
                // The theme's `bodyLarge` (Roboto, 16) over the base style.
                let mut s = base.clone();
                s.text = t;
                s.font_family = "Roboto".into();
                s.font_size = 16.0;
                s.font_weight = 400;
                s.color = Some(ON_SURFACE_VARIANT);
                s
            }
        };
        s.height = Some(1.0);
        s
    });
    // Without a hint style, the field's own style (FlutterFlow's canvas: 69-textfield/15, the hint as dark as a text).
    let hint = deco.get("hintText").and_then(|v| dart_shown(cx, v)).map(|t| match deco.get("hintStyle") {
        Some(hs) => dart_span(cx, hs, t, inherit),
        None => {
            let mut s = base.clone();
            s.text = t;
            s
        }
    });
    // A disabled field (`enabled: false`) has its disabledBorder, else `border`, else Flutter's underline.
    let enabled = field.flag("enabled").unwrap_or(true);
    let border = if enabled { deco.get("enabledBorder").or(deco.get("border")) } else { deco.get("disabledBorder").or(deco.get("border")) }
        .map_or(FieldBorder::Underline(BorderSide::solid(1.0, ON_SURFACE_VARIANT), None), |b| FieldBorder::from_dart(cx, b));
    // The suffix icon (a password's eye, the clear button: 69-textfield/20, 21): its glyph in Flutter's constraints
    // (kMinInteractiveDimension in the canvas's compact density: 40), 18 when dense, else 24.
    let dense = deco.flag("isDense").unwrap_or(false);
    let suffix_icon = deco.get("suffixIcon").map(|s| suffix_glyph(cx, s, dense));
    let prefix_icon = deco.get("prefixIcon").map(|s| suffix_glyph(cx, s, dense));
    input_decorator(cx, Field {
        input: Some(input),
        label,
        hint,
        prefix_icon,
        suffix_icon,
        content_padding: deco.get("contentPadding").and_then(dart_edges),
        dense: deco.flag("isDense").unwrap_or(false),
        filled: deco.flag("filled").unwrap_or(false),
        fill: deco.get("fillColor").and_then(|c| dart_color(cx, c)),
        border,
        is_empty: value.is_empty(),
        error,
        density_dy: -8.0,
    })
}

/// A suffix icon's glyph from its code (`Icon(Icons.clear, size: 20.0, color: …)`, the eye's ternary: hidden, so
/// its second icon), centred in its 40 × 40 box.
fn suffix_glyph(cx: &mut BuildCx, code: &str, dense: bool) -> BoxId {
    let names: Vec<&str> = code.match_indices("Icons.").map(|(i, _)| {
        let rest = &code[i + 6..];
        &rest[..rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())]
    }).collect();
    // A Font Awesome icon (`FontAwesomeIcons.<name>.data`) by its picker name; an icon the canvas can't name (the
    // project's own font) leaves its box empty.
    let fa = code.find("FontAwesomeIcons.").map(|i| {
        let rest = &code[i + 17..];
        format!("fa:{}", &rest[..rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())])
    });
    let Some(name) = names.last().map(|n| n.to_string()).or(fa) else { return compose::sized_box(&mut cx.tree, Some(40.0), Some(40.0), None) };
    let after = code.find("Icon(").map(|i| &code[i..]).unwrap_or(code);
    let size = after.split_once("size:").and_then(|(_, v)| v.trim_start().split(|c: char| c == ',' || c == ')').next()?.trim().parse::<f64>().ok()).unwrap_or(if dense { 18.0 } else { 24.0 });
    // Without a colour, the original's canvas draws them in black54 (69-textfield/20, 21).
    let color = after.split_once("color:").and_then(|(_, v)| super::style::dart_color(cx, v.trim_start().split(',').next()?.trim().trim_end_matches(')'))).unwrap_or(0x8A00_0000);
    let glyph = crate::widget::ui::icon::icon_box(cx, &name, size, color);
    let center = compose::center(&mut cx.tree, Some(glyph));
    compose::sized_box(&mut cx.tree, Some(40.0), Some(40.0), Some(center))
}

/// The color scheme's `error` of `ThemeData()` (Material 3's baseline).
pub const ERROR: u32 = 0xFFB3_261E;

/// The color scheme's `onSurfaceVariant` of `ThemeData()` (Material 3's seed colour 0xFF6750A4): hints and inline
/// labels the style doesn't colour.
pub const ON_SURFACE_VARIANT: u32 = 0xFF49_454F;

#[cfg(test)]
mod tests {
    use crate::render::layout::{BuildCx, Constraints, Media, Mode, Platform, Size};
    use crate::core::model::{Kind, Node, Project};

    /// The canvas lays a widget out as FlutterFlow Studio does, in Material 2: a palette CheckboxListTile is 64
    /// high, 56 when Dense (72-checkboxlisttile/01, 10), and the field is shorter than in the preview. The heights
    /// below are the test fonts (a line as high as its font size); the app's Inter makes the field 41 high
    /// (69-textfield/01), the tiles keep theirs.
    fn canvas_height(kind: Kind, builder: bool, dense: bool) -> f64 {
        let project = Project::blank("Canvas");
        let mut n = Node::new(kind);
        crate::widget::palette_defaults(&mut n);
        if dense { n.props.list_tile_mut().dense = true; }
        let engine = crate::render::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(390.0, 844.0), padding: crate::render::layout::Edges::ZERO, text_scale: 1.0 };
        let rt = crate::render::Runtime::default();
        let mut cx = BuildCx::new(&project, &rt, media, Platform::Android, if builder { Mode::Builder } else { Mode::Exact }, false, &engine, egui::Context::default());
        let root = crate::render::layout::wrap::node(&mut cx, &n, false).expect("the widget lays out");
        crate::render::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(390.0, 844.0))).h
    }

    /// A TextField with a label and a hint (FinWallet's loginPage): the label floats above the hint, scaled to 0.75
    /// (across the outline's top) on the canvas and in the app; a label alone stays inline, in the input's place.
    #[test]
    fn a_fields_label_floats_above_its_hint() {
        use crate::render::layout::prim::Prim;
        let project = Project::blank("Canvas");
        let engine = crate::render::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(390.0, 844.0), padding: crate::render::layout::Edges::ZERO, text_scale: 1.0 };
        let rt = crate::render::Runtime::default();
        // The label's and the hint's tops in the decorator (the hint's None when it isn't laid out), and whether the
        // label is scaled.
        let tops = |hint: &str, builder: bool| -> (f64, Option<f64>, bool) {
            let mut n = Node::new(Kind::TextField);
            crate::widget::palette_defaults(&mut n);
            *n.props.label_mut() = "Email Address".into();
            *n.props.hint_mut() = hint.into();
            let mut cx = BuildCx::new(&project, &rt, media, Platform::Android, if builder { Mode::Builder } else { Mode::Exact }, false, &engine, egui::Context::default());
            let root = crate::render::layout::wrap::node(&mut cx, &n, false).expect("the widget lays out");
            crate::render::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(390.0, 844.0)));
            let decorator = (0..cx.tree.nodes.len()).map(|i| crate::render::layout::BoxId(i as u32)).find(|b| matches!(cx.tree.node(*b).prim, Prim::InputDecorator(_))).expect("a decorator");
            let Prim::InputDecorator(spec) = cx.tree.node(decorator).prim.clone() else { unreachable!() };
            let kids = cx.tree.node(decorator).children.clone();
            let label = kids[if spec.input { 2 } else { 1 }];
            let hint = spec.hint.then(|| cx.tree.node(kids[if spec.input { 3 } else { 2 }]).offset.y);
            (cx.tree.node(label).offset.y, hint, matches!(cx.tree.node(label).paint, crate::render::layout::tree::Paint::Transform(_)))
        };
        for builder in [true, false] {
            let (label, hint, scaled) = tops("Enter your email...", builder);
            assert!(scaled && hint.is_some_and(|h| label < h), "floating above the hint: {label} {hint:?}");
            let (label, hint, scaled) = tops("", builder);
            assert!(!scaled && hint.is_none() && label > 0.0, "inline: {label} {hint:?}");
        }
    }

    #[test]
    fn the_canvas_lays_fields_and_tiles_out_in_material_2() {
        // Builder, then preview (Material 3): the field 38 / 37 with the test font (41 on the canvas with Inter);
        // the tile 64, 56 when Dense.
        assert_eq!([canvas_height(Kind::TextField, true, false), canvas_height(Kind::TextField, false, false),
            canvas_height(Kind::CheckboxListTile, true, false), canvas_height(Kind::CheckboxListTile, true, true)],
            [38.0, 37.0, 64.0, 56.0]);
    }
}
