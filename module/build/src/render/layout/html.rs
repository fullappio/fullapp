//! The HtmlView widget's content in the new engine (conception § 3.18, contenu réservé): `HtmlWidget(html)` of
//! flutter_widget_from_html_core 0.16 as the exported app builds it (`RenderMode.column`), ported from the package's
//! source (`core_widget_factory.dart`, `internal/core_build_tree.dart`, `internal/flattener.dart`,
//! `internal/ops/*.dart`, `internal/margin_vertical.dart`, `widgets/css_sizing.dart`, `widgets/html_list_item.dart`,
//! `widgets/html_list_marker.dart`):
//!
//! - the HTML is parsed by a small tolerant parser (elements, attributes, text, character references, comments; void
//!   elements; a `p` closed by a block, an `li` by the next one, a heading by another; the line break after `<pre>`
//!   dropped), like package:html's `parseFragment` does for these documents;
//! - the styles inherit from the page's `DefaultTextStyle` (Material 3 `bodyMedium`, its height 1.43 kept by every
//!   size): `h1`…`h6` 2, 1.5, 1.17, 1, 0.83, 0.67 em and bold, `b`/`strong` bold, `i`/`em` italic, `u`/`ins`
//!   underlined, `s`/`del`/`strike` struck, `a[href]` in `colorScheme.primary` and underlined, `code`/`pre` in
//!   `Courier, monospace`, `pre` keeping its white space;
//! - the build tree (`CoreBuildTree`): an element with a block op is built on its own (`WidgetBit.block`), an inline
//!   one adds its bits to its parent's; the `Flattener` turns a block's run of inline bits into one `RichText` (the
//!   first strings in the block's style, one span per change of style; whitespace collapsed, swallowed next to a
//!   block, trimmed at both ends), each block bit into a child;
//! - the ops in their priority order: `hr`'s `Container()`, a list item's `HtmlListItem` (its marker painted 5 left of
//!   it, on its first baseline: `1.`, `a.`, `i.` in its style, or the disc, circle or square of `HtmlListMarker`), `pre`'s
//!   horizontal `SingleChildScrollView`, `display: block`'s `CssBlock` (as wide as the room), the lists' 40 px
//!   `padding-inline-start`, `hr`'s top border, the margins (`h1` 0.67em…, `p` 1em, `blockquote` 1em 40px, top-level
//!   lists 1em, `hr` 0.5em) as `HeightPlaceholder`s that collapse with their neighbours and leave their column
//!   (`ColumnPlaceholder`), and `_MinWidthZero` around a list's items;
//! - the body (`buildBodyWidget`): its first and last margins dropped, one child or a `Column(min, start)`.
//!
//! Not ported: `style` attributes and `<style>` sheets, tables, images, `text-align` (`center`), `sub`/`sup`
//! placement (only their smaller size), `mark`'s background, `details`, `ruby`, `q`; an element without an op is
//! inline text.

use super::build::BuildCx;
use super::compose::{self, ContainerSpec};
use super::geom::{Alignment, Axis, Constraints, Edges, Offset, Rect, TextBaseline};
use super::markdown::{body_medium, paragraph, with_text, Scheme};
use super::paint::Op;
use super::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
use super::sketch::{self, Cap, Path, SketchPaint};
use super::text::{FontStyle, ParagraphSpec, Span, TextLines};
use super::tree::{Border, BorderSide, BoxId, Decoration};
use std::rc::Rc;
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------------------------
// The parse.

#[derive(Clone, Debug, PartialEq)]
enum HNode {
    El(HEl),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
struct HEl {
    tag: String,
    attrs: Vec<(String, String)>,
    children: Vec<HNode>,
}

impl HEl {
    fn new(tag: &str, attrs: Vec<(String, String)>) -> HEl {
        HEl { tag: tag.to_string(), attrs, children: Vec::new() }
    }
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

const VOID: [&str; 15] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr", "keygen"];
/// Start tags that close an open `p` (the HTML parser's « close a p element »).
const CLOSES_P: [&str; 34] = [
    "address", "article", "aside", "blockquote", "center", "details", "dialog", "dir", "div", "dl", "fieldset", "figcaption",
    "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hgroup", "hr", "main", "menu", "nav", "ol",
    "p", "pre", "section", "summary", "table", "ul",
];
const HEADINGS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];

/// Character references (named ones the documents use, decimal, hexadecimal).
fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    const NAMED: [(&str, &str); 40] = [
        ("amp", "&"), ("lt", "<"), ("gt", ">"), ("quot", "\""), ("apos", "'"), ("nbsp", "\u{a0}"), ("copy", "©"), ("reg", "®"),
        ("trade", "™"), ("hellip", "…"), ("mdash", "—"), ("ndash", "–"), ("lsquo", "‘"), ("rsquo", "’"), ("ldquo", "“"),
        ("rdquo", "”"), ("laquo", "«"), ("raquo", "»"), ("bull", "•"), ("middot", "·"), ("times", "×"), ("divide", "÷"),
        ("deg", "°"), ("euro", "€"), ("pound", "£"), ("yen", "¥"), ("cent", "¢"), ("sect", "§"), ("para", "¶"), ("shy", "\u{ad}"),
        ("ensp", "\u{2002}"), ("emsp", "\u{2003}"), ("thinsp", "\u{2009}"), ("zwnj", "\u{200c}"), ("zwj", "\u{200d}"),
        ("larr", "←"), ("rarr", "→"), ("uarr", "↑"), ("darr", "↓"), ("hearts", "♥"),
    ];
    // Named references the parser accepts without a semicolon.
    const BARE: [&str; 7] = ["amp", "lt", "gt", "quot", "nbsp", "copy", "reg"];
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        if let Some(num) = after.strip_prefix('#') {
            let (hex, digits) = match num.strip_prefix(['x', 'X']) {
                Some(h) => (true, h),
                None => (false, num),
            };
            let len = digits.chars().take_while(|c| if hex { c.is_ascii_hexdigit() } else { c.is_ascii_digit() }).count();
            if len > 0 {
                let value = u32::from_str_radix(&digits[..len], if hex { 16 } else { 10 }).ok();
                let ch = value.and_then(char::from_u32).filter(|c| *c != '\0').unwrap_or('\u{fffd}');
                out.push(ch);
                let consumed = 1 + usize::from(hex) + len;
                rest = &after[consumed..];
                rest = rest.strip_prefix(';').unwrap_or(rest);
                continue;
            }
        } else {
            let name_len = after.chars().take_while(|c| c.is_ascii_alphanumeric()).count();
            let name = &after[..name_len];
            let semi = after[name_len..].starts_with(';');
            if let Some((_, v)) = NAMED.iter().find(|(n, _)| *n == name).filter(|(n, _)| semi || BARE.contains(n)) {
                out.push_str(v);
                rest = &after[name_len + usize::from(semi)..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// `HtmlParser(html).parseFragment().nodes`, for the markup an HtmlView holds.
fn parse_html(src: &str) -> Vec<HNode> {
    let mut stack: Vec<HEl> = vec![HEl::new("", Vec::new())];
    let mut drop_newline = false;
    let close = |stack: &mut Vec<HEl>| {
        if stack.len() > 1 {
            let el = stack.pop().expect("an open element");
            stack.last_mut().expect("the root").children.push(HNode::El(el));
        }
    };
    let close_until = |stack: &mut Vec<HEl>, tag: &str| {
        if let Some(i) = stack.iter().rposition(|e| e.tag == tag).filter(|i| *i > 0) {
            while stack.len() > i {
                close(stack);
            }
        }
    };
    let text = |stack: &mut Vec<HEl>, t: &str, drop_newline: &mut bool| {
        let mut t = t;
        if std::mem::take(drop_newline) {
            t = t.strip_prefix("\r\n").or_else(|| t.strip_prefix('\n')).unwrap_or(t);
        }
        if t.is_empty() {
            return;
        }
        let t = decode_entities(t);
        let el = stack.last_mut().expect("an element");
        match el.children.last_mut() {
            Some(HNode::Text(prev)) => prev.push_str(&t),
            _ => el.children.push(HNode::Text(t)),
        }
    };
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < src.len() {
        let Some(off) = src[i..].find('<') else {
            text(&mut stack, &src[i..], &mut drop_newline);
            break;
        };
        if off > 0 {
            text(&mut stack, &src[i..i + off], &mut drop_newline);
        }
        let at = i + off;
        let rest = &src[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            i = at + 4 + comment.find("-->").map_or(comment.len(), |e| e + 3);
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            i = at + rest.find('>').map_or(rest.len(), |e| e + 1);
            continue;
        }
        let end_tag = rest.starts_with("</");
        let name_start = at + if end_tag { 2 } else { 1 };
        let name_len = src[name_start..].chars().take_while(|c| c.is_ascii_alphanumeric()).count();
        if name_len == 0 || !bytes[name_start].is_ascii_alphabetic() {
            // A lone `<`: text.
            text(&mut stack, "<", &mut drop_newline);
            i = at + 1;
            continue;
        }
        let name = src[name_start..name_start + name_len].to_ascii_lowercase();
        // The attributes, up to the closing `>` (outside quotes).
        let mut j = name_start + name_len;
        let mut attrs = Vec::new();
        let mut self_closing = false;
        loop {
            while j < src.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j >= src.len() {
                break;
            }
            match bytes[j] {
                b'>' => {
                    j += 1;
                    break;
                }
                b'/' => {
                    self_closing = true;
                    j += 1;
                }
                _ => {
                    let k = src[j..].find(|c: char| c.is_ascii_whitespace() || c == '=' || c == '>' || c == '/').map_or(src.len(), |e| j + e.max(1));
                    let attr = src[j..k].to_ascii_lowercase();
                    j = k;
                    while j < src.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    let mut value = String::new();
                    if j < src.len() && bytes[j] == b'=' {
                        j += 1;
                        while j < src.len() && bytes[j].is_ascii_whitespace() {
                            j += 1;
                        }
                        if j < src.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                            let q = bytes[j] as char;
                            let e = src[j + 1..].find(q).map_or(src.len(), |e| j + 1 + e);
                            value = decode_entities(&src[j + 1..e]);
                            j = (e + 1).min(src.len());
                        } else {
                            let e = src[j..].find(|c: char| c.is_ascii_whitespace() || c == '>').map_or(src.len(), |e| j + e);
                            value = decode_entities(&src[j..e]);
                            j = e;
                        }
                    }
                    attrs.push((attr, value));
                }
            }
        }
        i = j;
        drop_newline = false;
        if end_tag {
            match name.as_str() {
                "br" => stack.last_mut().expect("an element").children.push(HNode::El(HEl::new("br", Vec::new()))),
                // `</p>` without an open `p`: an empty paragraph.
                "p" if !stack.iter().any(|e| e.tag == "p") => stack.last_mut().expect("an element").children.push(HNode::El(HEl::new("p", Vec::new()))),
                h if HEADINGS.contains(&h) => {
                    if let Some(k) = stack.iter().rposition(|e| HEADINGS.contains(&e.tag.as_str())).filter(|k| *k > 0) {
                        while stack.len() > k {
                            close(&mut stack);
                        }
                    }
                }
                _ => close_until(&mut stack, &name),
            }
            continue;
        }
        if CLOSES_P.contains(&name.as_str()) || name == "li" || name == "dd" || name == "dt" {
            close_until(&mut stack, "p");
        }
        match name.as_str() {
            "li" => {
                // Close an open item of this list (list item scope).
                if let Some(k) = stack.iter().rposition(|e| matches!(e.tag.as_str(), "li" | "ul" | "ol")).filter(|k| stack[*k].tag == "li") {
                    while stack.len() > k {
                        close(&mut stack);
                    }
                }
            }
            "dd" | "dt" => {
                if let Some(k) = stack.iter().rposition(|e| matches!(e.tag.as_str(), "dd" | "dt" | "dl")).filter(|k| stack[*k].tag != "dl") {
                    while stack.len() > k {
                        close(&mut stack);
                    }
                }
            }
            h if HEADINGS.contains(&h) && HEADINGS.contains(&stack.last().expect("an element").tag.as_str()) => close(&mut stack),
            _ => {}
        }
        if VOID.contains(&name.as_str()) {
            stack.last_mut().expect("an element").children.push(HNode::El(HEl::new(&name, attrs)));
            continue;
        }
        if matches!(name.as_str(), "script" | "style" | "textarea" | "title") {
            // Raw text up to its end tag.
            let end = format!("</{name}");
            let body_end = src[i..].to_ascii_lowercase().find(&end).map_or(src.len(), |e| i + e);
            let mut el = HEl::new(&name, attrs);
            if body_end > i {
                el.children.push(HNode::Text(src[i..body_end].to_string()));
            }
            stack.last_mut().expect("an element").children.push(HNode::El(el));
            i = src[body_end..].find('>').map_or(src.len(), |e| body_end + e + 1);
            continue;
        }
        let _ = self_closing;
        stack.push(HEl::new(&name, attrs));
        drop_newline = matches!(name.as_str(), "pre" | "listing");
    }
    while stack.len() > 1 {
        close(&mut stack);
    }
    stack.pop().map(|r| r.children).unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------------------------
// The styles (InheritedProperties).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ws {
    Normal,
    Nowrap,
    Pre,
}

/// The resolved properties of an element: its prepared text style, its white space, and the identity of its
/// resolvers (a new one for an element that inherits something: its text is a span of its own).
#[derive(Clone, Debug)]
struct St {
    span: Span,
    ws: Ws,
    id: u32,
}

/// A list a `li` belongs to: its marker type, start, direction and the items rendered so far.
#[derive(Clone, Debug)]
struct ListData {
    style_type: &'static str,
    start: Option<i64>,
    reversed: bool,
    total: i64,
    items: i64,
}

/// The context an element is parsed in.
#[derive(Clone)]
struct Ctx {
    st: St,
    /// The parent element is `display: block` (its children get `_MinWidthZero` when not blocks themselves).
    parent_block: bool,
    /// The parent element is a list (its `li` children are items), by index in `Html::lists`.
    list: Option<usize>,
    /// How many lists are around (a nested `ul`'s marker).
    list_depth: usize,
}

// ---------------------------------------------------------------------------------------------------------------
// The build tree and its placeholders.

/// A `WidgetPlaceholder` before it is built: `Empty` (`_WidgetPlaceholderDefault`, `isEmpty`), `Void` (a text that
/// builds to `widget0`), a `HeightPlaceholder` (a margin), a text that builds to one (`LazyHeight`, a lone line break:
/// a margin in a column, but the builders wrapped around it see its `SizedBox`), a built widget, or a
/// `ColumnPlaceholder` with the builders wrapped around its inner column.
#[derive(Clone)]
enum Ph {
    Empty,
    Void,
    Height(f64),
    LazyHeight(f64),
    Leaf(BoxId),
    Col(Vec<Ph>, Vec<Wrapper>),
}

/// A builder `wrapWith` adds.
#[derive(Clone)]
enum Wrapper {
    /// `hr`'s `Container()` (the child is dropped).
    HrContainer,
    /// `HtmlListItem(marker:, child:)`.
    ListItem(Rc<Marker>),
    /// `pre`'s `SingleChildScrollView(scrollDirection: horizontal)`.
    ScrollH,
    /// `CssBlock`: as wide as the room (`preferredWidth: 100%`).
    CssBlock,
    /// `HorizontalMargin(left:, right:)`.
    HorizontalMargin(f64, f64),
    /// `_MinWidthZero`: `ConstraintsTransformBox(minWidth: 0, alignment: topLeft)`.
    MinWidthZero,
}

#[derive(Clone, Copy, Debug)]
enum Item {
    Height(f64),
    Box(BoxId),
}

/// A `li`'s marker: a text (`1.`, `a.`…) or a shape over the metrics of `1.` in the item's style.
struct Marker {
    kind: MarkerKind,
    lines: Arc<dyn TextLines>,
    width: f64,
    baseline: f64,
    color: u32,
    font_size: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum MarkerKind {
    Text,
    Disc,
    Circle,
    Square,
}

/// A bit of a build tree (`BuildBit`).
enum Bit {
    Text(String),
    Ws(String),
    Br,
    Block(Ph),
    Tree(Tree),
}

struct Tree {
    st: St,
    bits: Vec<Bit>,
}

impl Tree {
    /// `BuildTree.addText` of a text node (`CoreBuildTree._addText`): white space runs other than one space are bits
    /// of their own.
    fn add_text(&mut self, data: &str) {
        let is_ws = |c: char| matches!(c, '\t' | '\n' | '\u{c}' | '\r' | ' ');
        let start = data.find(|c: char| !is_ws(c));
        let Some(start) = start else {
            self.bits.push(Bit::Ws(data.to_string()));
            return;
        };
        let end = data.rfind(|c: char| !is_ws(c)).map_or(data.len(), |e| e + data[e..].chars().next().map_or(1, char::len_utf8));
        if start > 0 {
            self.bits.push(Bit::Ws(data[..start].to_string()));
        }
        let contents = &data[start..end];
        let mut offset = 0;
        let mut k = 0;
        while k < contents.len() {
            let c = contents[k..].chars().next().expect("a char");
            if !is_ws(c) {
                k += c.len_utf8();
                continue;
            }
            let run_end = contents[k..].find(|c: char| !is_ws(c)).map_or(contents.len(), |e| k + e);
            if &contents[k..run_end] != " " {
                self.bits.push(Bit::Text(contents[offset..k].to_string()));
                self.bits.push(Bit::Ws(contents[k..run_end].to_string()));
                offset = run_end;
            }
            k = run_end;
        }
        if offset < contents.len() {
            self.bits.push(Bit::Text(contents[offset..].to_string()));
        }
        if end < data.len() {
            self.bits.push(Bit::Ws(data[end..].to_string()));
        }
    }
}

/// One bit of a block's flattened run, with its parent tree.
struct FBit {
    kind: FKind,
    parent: usize,
}

enum FKind {
    Text(String),
    Ws(String),
    Br,
    Block(Ph),
}

struct FTree {
    st: St,
    parent: Option<usize>,
    first: Option<usize>,
    last: Option<usize>,
}

/// A string of the flattener (`_String`).
struct Str {
    data: String,
    ws: bool,
    swallowed: bool,
}

/// `List<_String>.toText`.
fn to_text(strs: &[Str], ws: Ws, is_first: bool, is_last: bool) -> String {
    if strs.is_empty() {
        return String::new();
    }
    let (mut min, mut max) = (0isize, strs.len() as isize - 1);
    if ws != Ws::Pre {
        if is_first {
            while min <= max && strs[min as usize].ws {
                min += 1;
            }
        }
        if is_last {
            while max >= min && strs[max as usize].ws {
                max -= 1;
            }
        }
    }
    let mut out = String::new();
    for s in strs.iter().take((max + 1).max(0) as usize).skip(min.max(0) as usize) {
        match (s.ws, ws) {
            (true, Ws::Normal) if !s.swallowed => out.push(' '),
            (true, Ws::Normal) => {}
            (true, Ws::Nowrap) => out.push('\u{a0}'),
            (false, Ws::Nowrap) => out.push_str(&s.data.replace(' ', "\u{a0}")),
            _ => out.push_str(&s.data),
        }
    }
    if ws != Ws::Pre && is_last {
        if let Some(stripped) = out.strip_suffix('\n') {
            out.truncate(stripped.len());
        }
    }
    out
}

/// The CSS lengths of a block's margins: top and bottom in em of its font size, left and right in px.
#[derive(Clone, Copy, Default)]
struct Margin {
    top_em: f64,
    bottom_em: f64,
    left: f64,
    right: f64,
}

// ---------------------------------------------------------------------------------------------------------------
// The builder.

struct Html<'c, 'a> {
    cx: &'c mut BuildCx<'a>,
    scheme: Scheme,
    next_id: u32,
    lists: Vec<ListData>,
}

impl Html<'_, '_> {
    fn fresh(&mut self, st: &St) -> St {
        self.next_id += 1;
        St { id: self.next_id, ..st.clone() }
    }

    /// An element (`CoreBuildTree._addBitsFromNode`): its bit in its parent, if any.
    fn element(&mut self, el: &HEl, ctx: &Ctx) -> Option<Bit> {
        let tag = el.tag.as_str();
        // `display: none`.
        if matches!(tag, "style" | "script") {
            return None;
        }
        let parent_size = ctx.st.span.font_size;
        let mut st = ctx.st.clone();
        let mut inherits = false;
        let mut block = false;
        let mut margin: Option<Margin> = None;
        let mut padding_left = 0.0;
        let mut border_top = false;
        let set_size = |st: &mut St, size: f64| st.span.font_size = size;
        match tag {
            "a" if el.attr("href").is_some() => {
                st.span.color = Some(self.scheme.primary);
                st.span.decoration.underline = true;
                inherits = true;
            }
            "b" | "strong" => {
                st.span.font_weight = 700;
                inherits = true;
            }
            "big" => {
                set_size(&mut st, parent_size * 1.2);
                inherits = true;
            }
            "small" | "sub" | "sup" => {
                set_size(&mut st, parent_size * (15.0 / 18.0));
                inherits = true;
            }
            "i" | "em" | "cite" | "dfn" | "var" => {
                st.span.font_style = FontStyle::Italic;
                inherits = true;
            }
            "code" | "kbd" | "samp" | "tt" => {
                st.span.font_family = "Courier".into();
                st.span.font_family_fallback = vec!["monospace".into()];
                inherits = true;
            }
            "pre" => {
                st.span.font_family = "Courier".into();
                st.span.font_family_fallback = vec!["monospace".into()];
                st.ws = Ws::Pre;
                inherits = true;
                block = true;
            }
            "del" | "s" | "strike" => {
                st.span.decoration.line_through = true;
                inherits = true;
            }
            "u" | "ins" => {
                st.span.decoration.underline = true;
                inherits = true;
            }
            "mark" => {
                st.span.color = Some(0xFF00_0000);
                inherits = true;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let (size, m) = match tag {
                    "h1" => (Some(2.0), 0.67),
                    "h2" => (Some(1.5), 0.83),
                    "h3" => (Some(1.17), 1.0),
                    "h4" => (None, 1.33),
                    "h5" => (Some(0.83), 1.67),
                    _ => (Some(0.67), 2.33),
                };
                if let Some(em) = size {
                    set_size(&mut st, parent_size * em);
                }
                st.span.font_weight = 700;
                inherits = true;
                block = true;
                margin = Some(Margin { top_em: m, bottom_em: m, ..Margin::default() });
            }
            "p" => {
                block = true;
                margin = Some(Margin { top_em: 1.0, bottom_em: 1.0, ..Margin::default() });
            }
            "blockquote" | "figure" => {
                block = true;
                margin = Some(Margin { top_em: 1.0, bottom_em: 1.0, left: 40.0, right: 40.0 });
            }
            "address" => {
                st.span.font_style = FontStyle::Italic;
                inherits = true;
                block = true;
            }
            "dd" => {
                block = true;
                margin = Some(Margin { bottom_em: 1.0, left: 40.0, ..Margin::default() });
            }
            "dt" => {
                st.span.font_weight = 700;
                inherits = true;
                block = true;
            }
            "hr" => {
                block = true;
                border_top = true;
                margin = Some(Margin { top_em: 0.5, bottom_em: 0.5, ..Margin::default() });
            }
            "ul" | "ol" => {
                block = true;
                padding_left = 40.0;
                if ctx.list_depth == 0 {
                    margin = Some(Margin { top_em: 1.0, bottom_em: 1.0, ..Margin::default() });
                }
            }
            "article" | "aside" | "dl" | "figcaption" | "footer" | "header" | "main" | "nav" | "section" | "div" | "center" => block = true,
            _ => {}
        }
        if inherits {
            st = self.fresh(&st);
        }
        // A list's item (`TagLi`'s item op: a block with its marker).
        let item = ctx.list.filter(|_| tag == "li");
        let is_list = matches!(tag, "ul" | "ol");
        let list = is_list.then(|| {
            let style_type = if tag == "ol" {
                match el.attr("type").unwrap_or("") {
                    "a" => "lower-alpha",
                    "A" => "upper-alpha",
                    "i" => "lower-roman",
                    "I" => "upper-roman",
                    _ => "decimal",
                }
            } else {
                match ctx.list_depth {
                    0 => "disc",
                    1 => "circle",
                    _ => "square",
                }
            };
            let total = el.children.iter().filter(|c| matches!(c, HNode::El(e) if e.tag == "li")).count() as i64;
            self.lists.push(ListData {
                style_type,
                start: el.attr("start").and_then(|s| s.trim().parse().ok()),
                reversed: el.attr("reversed").is_some(),
                total,
                items: 0,
            });
            self.lists.len() - 1
        });
        let child_ctx = Ctx { st: st.clone(), parent_block: block, list, list_depth: ctx.list_depth + usize::from(is_list) };
        let mut tree = Tree { st: st.clone(), bits: Vec::new() };
        if tag == "br" {
            tree.bits.push(Bit::Br);
        }
        for child in &el.children {
            match child {
                HNode::Text(t) => tree.add_text(t),
                HNode::El(e) => {
                    if let Some(bit) = self.element(e, &child_ctx) {
                        tree.bits.push(bit);
                    }
                }
            }
        }
        if !block && item.is_none() {
            return Some(Bit::Tree(tree));
        }
        // `CoreBuildTree.build`: the flattened children, then the ops in their priority order.
        let widgets = self.flatten(tree);
        let mut ph = column_placeholder(widgets);
        if tag == "hr" {
            ph = self.wrap(ph, Wrapper::HrContainer);
        }
        if let Some(list) = item {
            let marker = self.marker(list, &st);
            if let Some(marker) = marker {
                ph = self.wrap(ph, Wrapper::ListItem(Rc::new(marker)));
            }
        }
        if tag == "pre" {
            ph = self.wrap(ph, Wrapper::ScrollH);
        }
        if block && !matches!(ph, Ph::Empty) {
            ph = self.wrap(ph, Wrapper::CssBlock);
        }
        if padding_left > 0.0 {
            let child = self.build(ph);
            ph = Ph::Leaf(compose::padding(&mut self.cx.tree, Edges::ltrb(padding_left, 0.0, 0.0, 0.0), Some(child)));
        }
        if border_top {
            // `1px solid` in the current colour: `Container(decoration: BoxDecoration(border: Border(top: …)))`.
            let child = self.build(ph);
            let side = BorderSide::solid(1.0, st.span.color.unwrap_or(self.scheme.on_surface));
            let d = Decoration { border: Some(Border { top: side, ..Border::default() }), ..Decoration::default() };
            ph = Ph::Leaf(compose::container(&mut self.cx.tree, ContainerSpec { decoration: Some(d), child: Some(child), ..ContainerSpec::default() }));
        }
        if let Some(m) = margin {
            let size = st.span.font_size;
            let (top, bottom) = (size * m.top_em, size * m.bottom_em);
            let inner = if m.left > 0.0 || m.right > 0.0 { self.wrap(ph, Wrapper::HorizontalMargin(m.left, m.right)) } else { ph };
            let mut children = Vec::new();
            if top > 0.0 {
                children.push(Ph::Height(top));
            }
            children.push(inner);
            if bottom > 0.0 {
                children.push(Ph::Height(bottom));
            }
            ph = column_placeholder(children);
        }
        if item.is_some() && ctx.parent_block {
            ph = self.wrap(ph, Wrapper::MinWidthZero);
        }
        if matches!(ph, Ph::Empty) {
            return None;
        }
        Some(Bit::Block(ph))
    }

    /// `TagLi._buildItem`'s marker (`buildListMarker`), in the item's style without wrapping (`nowrap`, one line).
    fn marker(&mut self, list: usize, st: &St) -> Option<Marker> {
        let data = &mut self.lists[list];
        let i = data.items;
        data.items += 1;
        let index = if data.reversed { data.start.unwrap_or(data.total) - i } else { data.start.unwrap_or(1) + i };
        let style_type = data.style_type;
        let text = match style_type {
            "lower-alpha" | "upper-alpha" if (1..=26).contains(&index) => {
                let c = char::from(b'a' + (index - 1) as u8);
                Some(format!("{}.", if style_type == "upper-alpha" { c.to_ascii_uppercase() } else { c }))
            }
            "lower-roman" | "upper-roman" if (1..=3999).contains(&index) => {
                let r = roman(index);
                Some(format!("{}.", if style_type == "upper-roman" { r } else { r.to_lowercase() }))
            }
            "decimal" => Some(format!("{index}.")),
            _ => None,
        };
        let kind = match (text.is_some(), style_type) {
            (true, _) => MarkerKind::Text,
            (false, "circle") => MarkerKind::Circle,
            (false, "square") => MarkerKind::Square,
            (false, "none") => return None,
            _ => MarkerKind::Disc,
        };
        let label = text.unwrap_or_else(|| "1.".into());
        let mut spec = ParagraphSpec::new(vec![with_text(&st.span, label)]);
        spec.root = Some(st.span.clone());
        if kind == MarkerKind::Text {
            spec.max_lines = Some(1);
        }
        let shaped = self.cx.text.shape(&spec);
        let width = shaped.max_intrinsic_width();
        let lines = shaped.layout(width);
        Some(Marker {
            kind,
            baseline: lines.alphabetic_baseline(),
            lines,
            width,
            color: st.span.color.unwrap_or(self.scheme.on_surface),
            font_size: st.span.font_size,
        })
    }

    /// `Flattener(wf, tree).widgets`.
    fn flatten(&mut self, tree: Tree) -> Vec<Ph> {
        let mut trees: Vec<FTree> = Vec::new();
        let mut bits: Vec<FBit> = Vec::new();
        fn walk(tree: Tree, parent: Option<usize>, trees: &mut Vec<FTree>, bits: &mut Vec<FBit>) {
            let me = trees.len();
            trees.push(FTree { st: tree.st, parent, first: None, last: None });
            for bit in tree.bits {
                let kind = match bit {
                    Bit::Tree(t) => {
                        walk(t, Some(me), trees, bits);
                        continue;
                    }
                    Bit::Text(t) => FKind::Text(t),
                    Bit::Ws(w) => FKind::Ws(w),
                    Bit::Br => FKind::Br,
                    Bit::Block(ph) => FKind::Block(ph),
                };
                let k = bits.len();
                bits.push(FBit { kind, parent: me });
                // The tree and its ancestors' first and last bits.
                let mut t = Some(me);
                while let Some(i) = t {
                    trees[i].first.get_or_insert(k);
                    trees[i].last = Some(k);
                    t = trees[i].parent;
                }
            }
        }
        let root_st = tree.st.clone();
        walk(tree, None, &mut trees, &mut bits);
        // `BuildTree.first` / `last` see the bits of a tree's subtrees, so an ancestor's last is the last bit seen.
        let next_non_ws = |k: usize| (k + 1..bits.len()).find(|&n| !matches!(bits[n].kind, FKind::Ws(_)));
        let effective = |k: usize| -> Option<St> {
            let bit = &bits[k];
            let parent = &trees[bit.parent];
            if !matches!(bit.kind, FKind::Ws(_)) {
                return Some(parent.st.clone());
            }
            if parent.first == Some(k) {
                return None;
            }
            if parent.last == Some(k) {
                if let Some(n) = next_non_ws(k) {
                    let mut t = bit.parent;
                    while let Some(pp) = trees[t].parent.filter(|pp| trees[*pp].last == Some(k)) {
                        t = pp;
                    }
                    return (trees[t].parent == Some(bits[n].parent)).then(|| trees[bits[n].parent].st.clone());
                }
            }
            Some(parent.st.clone())
        };
        let mut f = Flat {
            widgets: Vec::new(),
            builders: Some(Vec::new()),
            first_st: root_st.clone(),
            first_strings: Vec::new(),
            cur_st: root_st,
            strings: Vec::new(),
            strings_is_first: true,
            swallow: false,
        };
        for k in 0..bits.len() {
            let this_st = effective(k).unwrap_or_else(|| f.cur_st.clone());
            if f.builders.is_none() {
                f.reset(this_st.clone());
            }
            if this_st.id != f.cur_st.id {
                f.save_span();
            }
            f.cur_st = this_st;
            match &bits[k].kind {
                FKind::Text(t) => f.write(Str { data: t.clone(), ws: false, swallowed: false }),
                FKind::Br => f.write(Str { data: "\n".into(), ws: false, swallowed: false }),
                FKind::Ws(w) => {
                    let before_block = next_non_ws(k).is_some_and(|n| matches!(bits[n].kind, FKind::Block(_)));
                    let swallowed = f.swallow || before_block;
                    f.write(Str { data: w.clone(), ws: true, swallowed });
                }
                FKind::Block(ph) => {
                    self.complete(&mut f);
                    f.widgets.push(ph.clone());
                }
            }
            f.swallow = !matches!(bits[k].kind, FKind::Text(_));
        }
        self.complete(&mut f);
        f.widgets
    }

    /// `_completeLoop`: the run so far as a text widget.
    fn complete(&mut self, f: &mut Flat) {
        f.save_span();
        let Some(builders) = f.builders.take() else {
            return;
        };
        if builders.is_empty() && f.first_strings.is_empty() {
            return;
        }
        let first_strings = std::mem::take(&mut f.first_strings);
        let first = f.first_st.clone();
        let mut children: Vec<Span> = Vec::new();
        let mut is_last = true;
        for (st, strs) in builders.iter().rev() {
            let text = to_text(strs, st.ws, false, is_last);
            if text.is_empty() {
                continue;
            }
            is_last = false;
            children.insert(0, with_text(&st.span, text));
        }
        let text = to_text(&first_strings, first.ws, true, is_last);
        let ph = if text.is_empty() && children.is_empty() {
            // A lone line break: one em of height.
            let non_ws: Vec<&Str> = first_strings.iter().filter(|s| !s.ws).collect();
            if non_ws.len() == 1 && non_ws[0].data == "\n" {
                Ph::LazyHeight(first.span.font_size)
            } else {
                Ph::Void
            }
        } else {
            // `buildTextSpan(children:, style:, text:)`, then `RichText(text:, softWrap:)`.
            let (root, spans) = if text.is_empty() && children.len() == 1 {
                (Span { text: String::new(), ..children[0].clone() }, children)
            } else {
                let mut spans = Vec::with_capacity(children.len() + 1);
                if !text.is_empty() {
                    spans.push(with_text(&first.span, text));
                }
                spans.extend(children);
                (first.span.clone(), spans)
            };
            Ph::Leaf(paragraph(self.cx, spans, root, false, first.ws != Ws::Nowrap, None, 1.0))
        };
        f.widgets.push(ph);
    }

    /// `placeholder.wrapWith(builder)`.
    fn wrap(&mut self, ph: Ph, w: Wrapper) -> Ph {
        match ph {
            Ph::Leaf(b) => Ph::Leaf(self.apply(&w, Some(b))),
            Ph::Col(children, mut wraps) => {
                wraps.push(w);
                Ph::Col(children, wraps)
            }
            // `HeightPlaceholder.wrapWith` keeps the placeholder as it is.
            Ph::Height(h) => Ph::Height(h),
            Ph::LazyHeight(h) => {
                let b = compose::sized_box(&mut self.cx.tree, None, Some(h), None);
                Ph::Leaf(self.apply(&w, Some(b)))
            }
            // The builder gets `widget0`.
            Ph::Empty | Ph::Void => Ph::Leaf(self.apply(&w, None)),
        }
    }

    fn apply(&mut self, w: &Wrapper, child: Option<BoxId>) -> BoxId {
        let t = &mut self.cx.tree;
        let child = match (w, child) {
            (Wrapper::HrContainer, _) => return compose::container(t, ContainerSpec::default()),
            // `HtmlListItem(child: widget0)`: as high as its marker.
            (Wrapper::ListItem(m), None) => {
                let b = compose::sized_box(t, Some(0.0), Some(m.lines.height()), None);
                return self.list_item(m.clone(), b);
            }
            (_, Some(c)) => c,
            (_, None) => compose::sized_box_shrink(t, None),
        };
        match w {
            Wrapper::HrContainer => unreachable!("handled above"),
            Wrapper::ListItem(m) => self.list_item(m.clone(), child),
            Wrapper::ScrollH => compose::scroll_view(t, Axis::Horizontal, 0.0, Some(child)),
            // `StyleSizing._build`: a `CssBlock` already is one.
            Wrapper::CssBlock if t.node(child).origin.flutter == "CssBlock" => child,
            // `_RenderCssSizing(preferredWidth: 100%)`: as wide as a bounded room, as its child in an unbounded one, as
            // high as its child. Its child gets the room's width tight where this gets it loose: the same boxes
            // outside, and the same drawing (start-aligned text, columns aligned at the start).
            Wrapper::CssBlock => {
                let b = compose::align_factors(t, Alignment::TOP_LEFT, None, Some(1.0), Some(child));
                t.node_mut(b).origin.flutter = "CssBlock";
                b
            }
            Wrapper::HorizontalMargin(l, r) => {
                let b = compose::padding(t, Edges::ltrb(*l, 0.0, *r, 0.0), Some(child));
                t.node_mut(b).origin.flutter = "HorizontalMargin";
                b
            }
            Wrapper::MinWidthZero => {
                let b = compose::align_factors(t, Alignment::TOP_LEFT, Some(1.0), Some(1.0), Some(child));
                t.node_mut(b).origin.flutter = "ConstraintsTransformBox";
                b
            }
        }
    }

    /// `HtmlListItem`: the child's box, the marker painted `markerWidth + 5` left of it, its baseline on the child's
    /// first one (`_ListItemRenderObject._compute`).
    fn list_item(&mut self, m: Rc<Marker>, child: BoxId) -> BoxId {
        let room = Constraints::new(0.0, self.cx.media.size.w, 0.0, f64::INFINITY);
        let child_baseline = super::prim::dry_baseline(&mut self.cx.tree, child, room, TextBaseline::Alphabetic).unwrap_or(m.baseline);
        let dy = child_baseline - m.baseline;
        let b = compose::proxy(&mut self.cx.tree, super::tree::Paint::None, Some(child), "HtmlListItem");
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let origin = Offset::new(rect.x - m.width - 5.0, rect.y + dy);
            if m.kind == MarkerKind::Text {
                return vec![Op::Text { origin, lines: m.lines.clone() }];
            }
            // `_ListMarkerRenderObject.paint` over `1.`'s first line.
            let line = m.lines.lines().first().copied().unwrap_or_default();
            let h = m.lines.height();
            let cy = if line.descent.is_finite() && line.unscaled_ascent.is_finite() {
                h - line.descent - line.unscaled_ascent + line.unscaled_ascent * 0.7
            } else {
                h / 2.0
            };
            let center = Offset::new(origin.x + m.width / 2.0, origin.y + cy);
            let radius = m.font_size * 0.2;
            let mut p = Path::new();
            match m.kind {
                MarkerKind::Circle => {
                    p.add_circle(center, radius * 0.9);
                    vec![sketch::path(p, SketchPaint::stroke(m.color, 1.0, Cap::Butt))]
                }
                MarkerKind::Square => {
                    let r = radius * 0.8;
                    vec![sketch::rect(Rect::new(center.x - r, center.y - r, 2.0 * r, 2.0 * r), m.color)]
                }
                _ => {
                    p.add_circle(center, radius);
                    vec![sketch::path(p, SketchPaint::fill(m.color))]
                }
            }
        });
        self.cx.special.insert(b, super::build::Special::Sketch(painter));
        b
    }

    /// A placeholder built (`WidgetPlaceholder.build`): `widget0` is `SizedBox.shrink()`.
    fn build(&mut self, ph: Ph) -> BoxId {
        match ph {
            Ph::Empty | Ph::Void => compose::sized_box_shrink(&mut self.cx.tree, None),
            Ph::Height(h) | Ph::LazyHeight(h) => compose::sized_box(&mut self.cx.tree, None, Some(h), None),
            Ph::Leaf(b) => b,
            Ph::Col(children, wraps) => {
                let items = self.build_widgets(children, wraps);
                self.column_widget(items)
            }
        }
    }

    /// `ColumnPlaceholder._buildWidgets`: the margins at both ends leave the column, the ones inside collapse.
    fn build_widgets(&mut self, children: Vec<Ph>, wraps: Vec<Wrapper>) -> Vec<Item> {
        let mut flat: Vec<Item> = Vec::new();
        for child in children {
            match child {
                Ph::Col(c, w) => {
                    let items = self.build_widgets(c, w);
                    flat.extend(items);
                }
                Ph::Empty | Ph::Void => {}
                Ph::Height(h) | Ph::LazyHeight(h) => flat.push(Item::Height(h)),
                Ph::Leaf(b) => flat.push(Item::Box(b)),
            }
        }
        let mut top: Option<f64> = None;
        let mut contents: Vec<Item> = Vec::new();
        let mut started = false;
        for item in flat {
            if !started {
                if let Item::Height(h) = item {
                    top = Some(top.map_or(h, |t| t.max(h)));
                    continue;
                }
                started = true;
            }
            if let (Item::Height(h), Some(Item::Height(prev))) = (item, contents.last_mut()) {
                *prev = prev.max(h);
                continue;
            }
            contents.push(item);
        }
        let bottom = match contents.last() {
            Some(Item::Height(_)) => contents.pop(),
            _ => None,
        };
        let column = (!contents.is_empty()).then(|| {
            let mut b = self.column_widget(contents);
            for w in &wraps {
                b = self.apply(w, Some(b));
            }
            b
        });
        top.map(Item::Height).into_iter().chain(column.map(Item::Box)).chain(bottom).collect()
    }

    /// `buildColumnWidget`: one child, or a `Column(min, start)` of them.
    fn column_widget(&mut self, items: Vec<Item>) -> BoxId {
        let t = &mut self.cx.tree;
        if items.len() == 1 {
            return match items[0] {
                Item::Box(b) => b,
                Item::Height(h) => compose::sized_box(t, None, Some(h), None),
            };
        }
        let boxes: Vec<BoxId> = items
            .into_iter()
            .map(|i| match i {
                Item::Box(b) => b,
                Item::Height(h) => compose::sized_box(t, None, Some(h), None),
            })
            .collect();
        let spec = FlexSpec { main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::column() };
        compose::flex(t, spec, &boxes)
    }
}

/// The flattener's state.
struct Flat {
    widgets: Vec<Ph>,
    builders: Option<Vec<(St, Vec<Str>)>>,
    first_st: St,
    first_strings: Vec<Str>,
    cur_st: St,
    strings: Vec<Str>,
    strings_is_first: bool,
    swallow: bool,
}

impl Flat {
    fn reset(&mut self, st: St) {
        self.builders = Some(Vec::new());
        self.first_st = st.clone();
        self.first_strings = Vec::new();
        self.cur_st = st;
        self.strings = Vec::new();
        self.strings_is_first = true;
    }
    fn write(&mut self, s: Str) {
        if self.strings_is_first {
            self.first_strings.push(s);
        } else {
            self.strings.push(s);
        }
    }
    /// `_saveSpan`: the strings since the last change of style as a span of their own.
    fn save_span(&mut self) {
        if !self.strings_is_first && !self.strings.is_empty() {
            let strings = std::mem::take(&mut self.strings);
            if let Some(b) = self.builders.as_mut() {
                b.push((self.cur_st.clone(), strings));
            }
        }
        self.strings = Vec::new();
        self.strings_is_first = false;
    }
}

/// `buildColumnPlaceholder`: none, the one child, or a `ColumnPlaceholder`.
fn column_placeholder(mut children: Vec<Ph>) -> Ph {
    match children.len() {
        0 => Ph::Empty,
        1 => children.pop().expect("one child"),
        _ => Ph::Col(children, Vec::new()),
    }
}

/// `RomanNumeralsConverter.convertToRoman`.
fn roman(mut n: i64) -> String {
    const TABLE: [(i64, &str); 13] = [
        (1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"),
        (5, "V"), (4, "IV"), (1, "I"),
    ];
    let mut out = String::new();
    for (v, s) in TABLE {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}

/// `HtmlWidget(html)` (`RenderMode.column`): the body of the document.
pub fn html_widget(cx: &mut BuildCx, html: &str) -> BoxId {
    let scheme = Scheme::of(cx.dark);
    if html.is_empty() {
        return compose::sized_box_shrink(&mut cx.tree, None);
    }
    let nodes = parse_html(html);
    // `InheritedProperties.root`: the `DefaultTextStyle`, its size scaled by `MediaQuery.textScaleFactor`.
    let mut root = body_medium(scheme);
    root.font_size *= cx.media.text_scale;
    let st = St { span: root, ws: Ws::Normal, id: 0 };
    let mut h = Html { cx: &mut *cx, scheme, next_id: 0, lists: Vec::new() };
    let ctx = Ctx { st: st.clone(), parent_block: false, list: None, list_depth: 0 };
    let mut tree = Tree { st, bits: Vec::new() };
    for n in &nodes {
        match n {
            HNode::Text(t) => tree.add_text(t),
            HNode::El(e) => {
                if let Some(bit) = h.element(e, &ctx) {
                    tree.bits.push(bit);
                }
            }
        }
    }
    let widgets = h.flatten(tree);
    // `buildBodyWidget`: the first and last margins dropped, a lone column's children.
    let body = match column_placeholder(widgets) {
        Ph::Empty | Ph::Void => compose::sized_box_shrink(&mut h.cx.tree, None),
        Ph::Height(v) | Ph::LazyHeight(v) => compose::sized_box(&mut h.cx.tree, None, Some(v), None),
        Ph::Leaf(b) => b,
        Ph::Col(children, wraps) => {
            let mut items = h.build_widgets(children, wraps);
            if matches!(items.first(), Some(Item::Height(_))) {
                items.remove(0);
            }
            if matches!(items.last(), Some(Item::Height(_))) {
                items.pop();
            }
            h.column_widget(items)
        }
    };
    body
}

#[cfg(test)]
mod tests {
    use super::{decode_entities, parse_html, HEl, HNode};

    /// The boxes of Flutter's render tree for the same `HtmlWidget` (Flutter 3.38.9, flutter_widget_from_html_core
    /// 0.16.1, `flutter test` in a 240 × 320 `Expanded`): blocks, collapsed margins, list items, quote, rule, `pre`.
    #[test]
    fn lays_out_like_flutter() {
        use crate::render::layout::markdown::probe::{assert_rects, of, rects};
        let rows = rects(240.0, 320.0, |cx| super::html_widget(cx, "<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>"));
        assert_rects(&of(&rows, "CssBlock"), &[[0.0, 0.0, 240.0, 30.0], [0.0, 47.43, 240.0, 40.0], [40.0, 101.43, 200.0, 40.0]]);
        assert_rects(&of(&rows, "HtmlListItem"), &[[40.0, 101.43, 42.75, 20.0], [40.0, 121.43, 42.75, 20.0]]);
        let html = concat!(
            "<h1>Title one</h1><h3>Three</h3><h4>Four</h4><h5>Five</h5><h6>Six</h6><div>A div with <i>italic</i>, <u>under</u>, ",
            "<s>struck</s> and <a href=\"https://x.y\">a link</a> that wraps.</div><p>Line<br>break <code>code</code></p><ol><li>First</li>",
            "<li>Second<ul><li>Inner</li></ul></li></ol><blockquote>Quote</blockquote><hr><pre>pre text\nline 2</pre><span>tail</span>",
        );
        let rows = rects(240.0, 320.0, |cx| super::html_widget(cx, html));
        let gaps: Vec<f64> = of(&rows, "SizedBox").iter().map(|r| r[3]).collect();
        let want = [18.76, 18.62, 19.405, 21.855, 21.855, 14.0, 14.0, 14.0, 14.0, 7.0];
        assert!(gaps.len() == want.len() && gaps.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-3), "{gaps:?}");
        assert_rects(&of(&rows, "HtmlListItem"), &[[40.0, 401.496, 71.25, 20.0], [40.0, 421.496, 200.0, 40.0], [80.0, 441.496, 71.25, 20.0]]);
        assert_rects(&of(&rows, "HorizontalMargin"), &[[0.0, 475.496, 240.0, 20.0]]);
        assert_rects(&of(&rows, "DecoratedBox"), &[[0.0, 509.496, 240.0, 1.0]]);
        let blocks = of(&rows, "CssBlock");
        assert_rects(&blocks[blocks.len() - 1..], &[[0.0, 517.496, 240.0, 40.0]]);
        let texts = of(&rows, "RichText");
        assert_rects(&texts[texts.len() - 2..], &[[0.0, 517.496, 114.0, 40.0], [0.0, 557.496, 57.0, 20.0]]);
    }

    fn el(tag: &str, children: Vec<HNode>) -> HNode {
        HNode::El(HEl { tag: tag.into(), attrs: Vec::new(), children })
    }

    fn text(t: &str) -> HNode {
        HNode::Text(t.into())
    }

    /// The tolerant parse: implied ends, void elements, references, the line break after `<pre>`.
    #[test]
    fn parses_like_package_html() {
        assert_eq!(parse_html("<h2>Hi</h2><p>a <b>b</b><p>c<ul><li>1<li>2</ul><br>x<hr>"), vec![
            el("h2", vec![text("Hi")]),
            el("p", vec![text("a "), el("b", vec![text("b")])]),
            el("p", vec![text("c")]),
            el("ul", vec![el("li", vec![text("1")]), el("li", vec![text("2")])]),
            el("br", vec![]),
            text("x"),
            el("hr", vec![]),
        ]);
        assert_eq!(parse_html("<pre>\n a&amp;b&#33;&nbsp;</pre><!-- c --><A HREF='u'>l</a>"), vec![
            el("pre", vec![text(" a&b!\u{a0}")]),
            HNode::El(HEl { tag: "a".into(), attrs: vec![("href".into(), "u".into())], children: vec![text("l")] }),
        ]);
        assert_eq!(decode_entities("&lt;x&gt; &copy &unknown; &#x41;"), "<x> © &unknown; A");
    }
}
