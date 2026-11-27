use super::build::BuildCx;
use super::compose::{self, ContainerSpec};
use super::geom::{Axis, Edges, TextBaseline};
use super::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize, ParagraphBox, TextOverflow, TextWidthBasis, WrapCrossAlignment, WrapSpec};
use super::text::{FontStyle, LeadingDistribution, ParagraphSpec, Span, Strut, TextAlign, TextDecoration};
use super::tree::{Border, BorderSide, BoxId, Decoration};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Scheme {
    pub on_surface: u32,
    pub primary: u32,
    pub surface: u32,
    pub outline: u32,
}

impl Scheme {
    pub fn of(dark: bool) -> Scheme {
        if dark {
            Scheme { on_surface: 0xFFE6_E0E9, primary: 0xFFD0_BCFF, surface: 0xFF14_1218, outline: 0xFF93_8F99 }
        } else {
            Scheme { on_surface: super::style::M3_ON_SURFACE, primary: 0xFF67_50A4, surface: 0xFFFE_F7FF, outline: 0xFF79_747E }
        }
    }
}

impl Scheme {
    pub fn m2(dark: bool) -> Scheme {
        if dark {
            Scheme { on_surface: 0xFFFF_FFFF, primary: 0xFF21_96F3, surface: 0xFF42_4242, outline: 0x1FFF_FFFF }
        } else {
            Scheme { on_surface: 0xDD00_0000, primary: 0xFF21_96F3, surface: 0xFFFF_FFFF, outline: 0x1F00_0000 }
        }
    }
}

fn m2_style(scheme: Scheme, size: f64, weight: u16, letter_spacing: f64) -> Span {
    Span { height: None, leading_distribution: None, ..m3_style(scheme, size, weight, letter_spacing, 1.0) }
}

pub(crate) fn m3_style(scheme: Scheme, size: f64, weight: u16, letter_spacing: f64, height: f64) -> Span {
    Span {
        text: String::new(),
        font_family: "Roboto".into(),
        font_size: size,
        font_weight: weight,
        letter_spacing: Some(letter_spacing),
        height: Some(height),
        leading_distribution: Some(LeadingDistribution::Even),
        color: Some(scheme.on_surface),
        decoration: TextDecoration { color: Some(scheme.on_surface), ..TextDecoration::default() },
        ..Span::default()
    }
}

pub(crate) fn body_medium(scheme: Scheme) -> Span {
    m3_style(scheme, 14.0, 400, 0.25, 1.43)
}

pub(crate) fn with_text(style: &Span, text: impl Into<String>) -> Span {
    Span { text: text.into(), ..style.clone() }
}

pub(crate) fn paragraph(cx: &mut BuildCx, spans: Vec<Span>, root: Span, strut: bool, soft_wrap: bool, max_lines: Option<u32>, text_scale: f64) -> BoxId {
    let mut spec = ParagraphSpec::new(spans);
    spec.text_scale = text_scale;
    spec.max_lines = max_lines;
    if strut {
        spec.strut = Some(Strut {
            font_family: Some(root.font_family.clone()),
            font_size: Some(root.font_size),
            height: root.height,
            leading: None,
            font_weight: Some(root.font_weight),
            font_style: Some(root.font_style),
            force_strut_height: false,
            leading_distribution: root.height.and(root.leading_distribution),
        });
    }
    spec.root = Some(root);
    let p = ParagraphBox::new(cx.text, spec, soft_wrap, TextOverflow::Clip, TextWidthBasis::Parent);
    let b = compose::paragraph(&mut cx.tree, p);
    cx.tree.node_mut(b).origin.flutter = "RichText";
    b
}

fn rich_text(cx: &mut BuildCx, spans: Vec<Span>, root: Span, selectable: bool, text_scale: f64) -> BoxId {
    if !selectable {
        let b = paragraph(cx, spans, root, false, true, None, text_scale);
        cx.tree.node_mut(b).origin.flutter = "Text";
        return b;
    }
    let text = paragraph(cx, spans, root, true, true, None, text_scale);
    let b = compose::padding(&mut cx.tree, Edges::ltrb(0.0, 0.0, 3.0, 0.0), Some(text));
    cx.tree.node_mut(b).origin.flutter = "SelectableText";
    b
}

#[derive(Clone, Debug, PartialEq)]
enum MdNode {
    El(MdEl),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
struct MdEl {
    tag: &'static str,
    start: Option<u64>,
    src: String,
    attributes: bool,
    children: Vec<MdNode>,
}

impl MdEl {
    fn new(tag: &'static str) -> MdEl {
        MdEl { tag, start: None, src: String::new(), attributes: false, children: Vec::new() }
    }
}

fn push_text(el: &mut MdEl, text: &str) {
    if let Some(MdNode::Text(t)) = el.children.last_mut() {
        t.push_str(text);
    } else {
        el.children.push(MdNode::Text(text.to_string()));
    }
}

fn parse(data: &str) -> Vec<MdNode> {
    let mut stack: Vec<MdEl> = vec![MdEl::new("")];
    let mut skip = 0usize;
    let close = |stack: &mut Vec<MdEl>| {
        if stack.len() > 1 {
            let el = stack.pop().expect("an open element");
            stack.last_mut().expect("the root").children.push(MdNode::El(el));
        }
    };
    for event in Parser::new_ext(data, Options::ENABLE_STRIKETHROUGH) {
        if skip > 0 {
            match event {
                Event::Start(Tag::Image { .. } | Tag::HtmlBlock) => skip += 1,
                Event::End(TagEnd::Image | TagEnd::HtmlBlock) => skip -= 1,
                _ => {}
            }
            continue;
        }
        match event {
            Event::Start(tag) => {
                let el = match tag {
                    Tag::Paragraph => MdEl::new("p"),
                    Tag::Heading { level, .. } => MdEl::new(match level {
                        HeadingLevel::H1 => "h1",
                        HeadingLevel::H2 => "h2",
                        HeadingLevel::H3 => "h3",
                        HeadingLevel::H4 => "h4",
                        HeadingLevel::H5 => "h5",
                        HeadingLevel::H6 => "h6",
                    }),
                    Tag::BlockQuote(_) => MdEl::new("blockquote"),
                    Tag::CodeBlock(_) => {
                        stack.push(MdEl::new("pre"));
                        MdEl::new("code")
                    }
                    Tag::List(None) => MdEl::new("ul"),
                    Tag::List(Some(start)) => MdEl { start: Some(start), attributes: true, ..MdEl::new("ol") },
                    Tag::Item => MdEl::new("li"),
                    Tag::Emphasis => MdEl::new("em"),
                    Tag::Strong => MdEl::new("strong"),
                    Tag::Strikethrough => MdEl::new("del"),
                    Tag::Link { .. } => MdEl { attributes: true, ..MdEl::new("a") },
                    Tag::Image { dest_url, .. } => {
                        let img = MdEl { src: dest_url.to_string(), attributes: true, ..MdEl::new("img") };
                        stack.last_mut().expect("an element").children.push(MdNode::El(img));
                        skip = 1;
                        continue;
                    }
                    Tag::HtmlBlock => {
                        skip = 1;
                        continue;
                    }
                    _ => MdEl::new("span"),
                };
                stack.push(el);
            }
            Event::End(end) => {
                close(&mut stack);
                if end == TagEnd::CodeBlock {
                    if let Some(MdNode::El(code)) = stack.last_mut().and_then(|pre| pre.children.last_mut()) {
                        if code.children.is_empty() {
                            code.children.push(MdNode::Text(String::new()));
                        }
                    }
                    close(&mut stack);
                }
            }
            Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) => push_text(stack.last_mut().expect("an element"), &t),
            Event::Code(t) => {
                let mut code = MdEl::new("code");
                code.children.push(MdNode::Text(t.to_string()));
                stack.last_mut().expect("an element").children.push(MdNode::El(code));
            }
            Event::SoftBreak => push_text(stack.last_mut().expect("an element"), "\n"),
            Event::HardBreak => stack.last_mut().expect("an element").children.push(MdNode::El(MdEl::new("br"))),
            Event::Rule => stack.last_mut().expect("an element").children.push(MdNode::El(MdEl::new("hr"))),
            _ => {}
        }
    }
    while stack.len() > 1 {
        close(&mut stack);
    }
    let mut nodes = stack.pop().map(|r| r.children).unwrap_or_default();
    autolink(&mut nodes, false);
    nodes
}

fn autolink(nodes: &mut Vec<MdNode>, inside: bool) {
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes.drain(..) {
        match node {
            MdNode::El(mut el) => {
                let inside = inside || matches!(el.tag, "a" | "code" | "pre");
                autolink(&mut el.children, inside);
                out.push(MdNode::El(el));
            }
            MdNode::Text(t) if !inside => out.extend(split_autolinks(&t)),
            text => out.push(text),
        }
    }
    *nodes = out;
}

fn split_autolinks(text: &str) -> Vec<MdNode> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut plain = String::new();
    let mut i = 0;
    while i < chars.len() {
        let preceded = i == 0 || matches!(chars[i - 1], '\n' | ' ' | '*' | '_' | '~' | '(' | '>');
        if let Some(len) = preceded.then(|| autolink_at(&chars[i..])).flatten() {
            if !plain.is_empty() {
                out.push(MdNode::Text(std::mem::take(&mut plain)));
            }
            let mut a = MdEl { attributes: true, ..MdEl::new("a") };
            a.children.push(MdNode::Text(chars[i..i + len].iter().collect()));
            out.push(MdNode::El(a));
            i += len;
            continue;
        }
        plain.push(chars[i]);
        i += 1;
    }
    if !plain.is_empty() {
        out.push(MdNode::Text(plain));
    }
    out
}

fn autolink_at(s: &[char]) -> Option<usize> {
    let lower: String = s.iter().take(8).collect::<String>().to_lowercase();
    let scheme = ["https://", "http://", "ftp://", "www."].into_iter().find(|p| lower.starts_with(p))?.len();
    let run = s[scheme..].iter().take_while(|c| !c.is_whitespace() && **c != '<').count();
    let mut end = scheme + run;
    while end > scheme && matches!(s[end - 1], '?' | '!' | '.' | ',' | ':' | '*' | '_' | '~') {
        end -= 1;
    }
    let domain: Vec<char> = s[scheme..end].iter().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).copied().collect();
    let labels: Vec<&[char]> = domain.split(|c| *c == '.').collect();
    let valid = labels.len() >= 2 && labels[labels.len() - 2..].iter().all(|l| !l.is_empty() && !l.contains(&'_'));
    if !valid || end <= scheme {
        return None;
    }
    let link = &s[..end];
    if link.last() == Some(&')') {
        let open = link.iter().filter(|c| **c == '(').count() as i64;
        let closed = link.iter().filter(|c| **c == ')').count() as i64;
        let trailing = link.iter().rev().take_while(|c| **c == ')').count() as i64;
        let excluded = if open == 0 { trailing } else { (closed - open).max(0) };
        end -= excluded as usize;
    } else if link.last() == Some(&';') {
        let amp = link.iter().rposition(|c| *c == '&');
        if let Some(a) = amp.filter(|a| a + 2 < link.len() && link[a + 1..link.len() - 1].iter().all(|c| c.is_ascii_alphanumeric())) {
            end = a;
        }
    }
    (end > scheme).then_some(end)
}

struct Sheet {
    scheme: Scheme,
    p: Span,
    h: [Span; 6],
    code: Span,
}

impl Sheet {
    fn m2(scheme: Scheme) -> Sheet {
        let p = m2_style(scheme, 14.0, 400, 0.25);
        let body_large = m2_style(scheme, 16.0, 400, 0.5);
        let h = [m2_style(scheme, 24.0, 400, 0.0), m2_style(scheme, 20.0, 500, 0.15), m2_style(scheme, 16.0, 400, 0.15), body_large.clone(), body_large.clone(), body_large];
        let code = Span { font_family: "monospace".into(), font_size: 14.0 * 0.85, ..p.clone() };
        Sheet { scheme, p, h, code }
    }

    fn new(scheme: Scheme) -> Sheet {
        let p = body_medium(scheme);
        let body_large = m3_style(scheme, 16.0, 400, 0.5, 1.5);
        let h = [
            m3_style(scheme, 24.0, 400, 0.0, 1.33),
            m3_style(scheme, 22.0, 400, 0.0, 1.27),
            m3_style(scheme, 16.0, 500, 0.15, 1.5),
            body_large.clone(),
            body_large.clone(),
            body_large,
        ];
        let code = Span { font_family: "monospace".into(), font_size: 14.0 * 0.85, ..p.clone() };
        Sheet { scheme, p, h, code }
    }

    fn block(&self, tag: Option<&str>) -> Option<Span> {
        match tag? {
            "p" | "li" | "pre" | "table" | "blockquote" => Some(self.p.clone()),
            h if h.len() == 2 && h.starts_with('h') => h[1..].parse::<usize>().ok().filter(|n| (1..=6).contains(n)).map(|n| self.h[n - 1].clone()),
            _ => None,
        }
    }

    fn inline(&self, parent: &Span, tag: &str) -> Span {
        let mut s = parent.clone();
        match tag {
            "a" => s.color = Some(0xFF21_96F3),
            "em" => s.font_style = FontStyle::Italic,
            "strong" => s.font_weight = 700,
            "del" => s.decoration.line_through = true,
            "code" => s = self.code.clone(),
            "img" => s = self.p.clone(),
            _ => {}
        }
        s
    }
}

const BLOCK_TAGS: [&str; 18] = ["p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "blockquote", "pre", "ol", "ul", "hr", "table", "thead", "tbody", "tr", "section"];
const BLOCK_SPACING: f64 = 8.0;
const BULLET_WIDTH: f64 = 24.0 + 4.0;

fn is_block(tag: &str) -> bool {
    BLOCK_TAGS.contains(&tag)
}

struct Block {
    tag: Option<&'static str>,
    children: Vec<BoxId>,
    next_list_index: i64,
}

enum Piece {
    Text(Vec<(Option<Span>, String)>, bool),
    Widget(BoxId),
}

struct Inline {
    style: Option<Span>,
    children: Vec<Piece>,
}

struct Builder<'c, 'a> {
    cx: &'c mut BuildCx<'a>,
    sheet: Sheet,
    selectable: bool,
    text_scale: f64,
    list_indents: Vec<&'static str>,
    blocks: Vec<Block>,
    inlines: Vec<Inline>,
    current_block_tag: Option<&'static str>,
    last_visited_tag: Option<&'static str>,
    in_blockquote: bool,
}

impl Builder<'_, '_> {
    fn visit(&mut self, node: &MdNode) {
        match node {
            MdNode::Text(t) => self.visit_text(t),
            MdNode::El(el) => {
                if self.before(el) {
                    for c in &el.children {
                        self.visit(c);
                    }
                    self.after(el);
                }
            }
        }
    }

    fn before(&mut self, el: &MdEl) -> bool {
        let tag = el.tag;
        self.current_block_tag.get_or_insert(tag);
        self.last_visited_tag = Some(tag);
        if is_block(tag) {
            self.anonymous_block();
            let mut start = 0;
            if tag == "ul" || tag == "ol" {
                self.list_indents.push(tag);
                if let Some(s) = el.start {
                    start = s as i64 - 1;
                }
            } else if tag == "blockquote" {
                self.in_blockquote = true;
            }
            self.blocks.push(Block { tag: Some(tag), children: Vec::new(), next_list_index: start });
        } else {
            if tag == "a" && extract_text(el).is_none() {
                return false;
            }
            self.parent_inline();
            let parent = self.inlines.last().and_then(|i| i.style.clone()).unwrap_or_else(|| self.sheet.p.clone());
            let style = self.sheet.inline(&parent, tag);
            self.inlines.push(Inline { style: Some(style), children: Vec::new() });
        }
        true
    }

    fn parent_inline(&mut self) {
        if self.inlines.is_empty() {
            let tag = self.blocks.last().and_then(|b| b.tag);
            self.inlines.push(Inline { style: self.sheet.block(tag), children: Vec::new() });
        }
    }

    fn visit_text(&mut self, text: &str) {
        let Some(block_tag) = self.blocks.last().and_then(|b| b.tag) else {
            return;
        };
        self.parent_inline();
        let piece = if block_tag == "pre" {
            let code = text.strip_suffix('\n').unwrap_or(text);
            let style = self.sheet.code.clone();
            let t = self.rich(vec![(Some(style), code.to_string())], true);
            let padded = compose::padding(&mut self.cx.tree, Edges::all(8.0), Some(t));
            Piece::Widget(compose::scroll_view(&mut self.cx.tree, Axis::Horizontal, 0.0, Some(padded)))
        } else {
            let inline = self.inlines.last().and_then(|i| i.style.clone());
            if self.in_blockquote {
                Piece::Text(vec![(Some(inline.unwrap_or_else(|| self.sheet.p.clone())), text.to_string())], true)
            } else {
                Piece::Text(vec![(inline, self.trim(text))], true)
            }
        };
        if let Some(i) = self.inlines.last_mut() {
            i.children.push(piece);
        }
        self.last_visited_tag = None;
    }

    fn trim(&self, text: &str) -> String {
        let mut text = text;
        if matches!(self.last_visited_tag, Some("ul" | "ol" | "li" | "p" | "br")) {
            text = text.trim_start_matches(' ');
        }
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len());
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                ' ' if chars.get(i + 1) == Some(&'\n') => i += 1,
                '\n' => {
                    out.push(' ');
                    i += 1;
                    while chars.get(i) == Some(&' ') {
                        i += 1;
                    }
                }
                c => {
                    out.push(c);
                    i += 1;
                }
            }
        }
        out
    }

    fn after(&mut self, el: &MdEl) {
        let tag = el.tag;
        if is_block(tag) {
            self.anonymous_block();
            let current = self.blocks.pop().expect("an open block");
            let mut child = if current.children.is_empty() {
                compose::sized_box(&mut self.cx.tree, None, None, None)
            } else {
                column(self.cx, &current.children)
            };
            match tag {
                "ul" | "ol" => {
                    self.list_indents.pop();
                }
                "li" => {
                    if let Some(&list) = self.list_indents.last() {
                        let bullet = self.bullet(list);
                        let bullet = compose::sized_box(&mut self.cx.tree, Some(BULLET_WIDTH), None, Some(bullet));
                        let content = compose::flexible(&mut self.cx.tree, 1, child);
                        let spec = FlexSpec {
                            main_axis_size: MainAxisSize::Min,
                            cross_axis_alignment: CrossAxisAlignment::Baseline,
                            text_baseline: Some(TextBaseline::Alphabetic),
                            ..FlexSpec::row()
                        };
                        child = compose::flex(&mut self.cx.tree, spec, &[bullet, content]);
                    }
                }
                "blockquote" => {
                    self.in_blockquote = false;
                    let padded = compose::padding(&mut self.cx.tree, Edges::all(8.0), Some(child));
                    let d = Decoration { color: Some(0xFFBB_DEFB), border_radius: Some([2.0; 4]), ..Decoration::default() };
                    child = compose::decorated_box(&mut self.cx.tree, d, Some(padded));
                }
                "pre" => {
                    let d = Decoration { color: Some(self.sheet.scheme.surface), border_radius: Some([2.0; 4]), ..Decoration::default() };
                    child = compose::container(&mut self.cx.tree, ContainerSpec { decoration: Some(d), clip: true, child: Some(child), ..ContainerSpec::default() });
                }
                "hr" => {
                    let top = BorderSide::solid(5.0, self.sheet.scheme.outline);
                    let d = Decoration { border: Some(Border { top, ..Border::default() }), ..Decoration::default() };
                    child = compose::container(&mut self.cx.tree, ContainerSpec { decoration: Some(d), ..ContainerSpec::default() });
                }
                _ => {}
            }
            self.add_block_child(child);
        } else if let Some(mut current) = self.inlines.pop() {
            if tag == "img" {
                let image = self.image(&el.src);
                current.children.push(Piece::Widget(image));
            } else if tag == "br" {
                current.children.push(Piece::Text(vec![(None, "\n".into())], true));
            }
            match self.inlines.last_mut() {
                Some(parent) => parent.children.append(&mut current.children),
                None => self.inlines.push(current),
            }
        }
        if self.current_block_tag == Some(tag) {
            self.current_block_tag = None;
        }
        self.last_visited_tag = Some(tag);
    }

    fn image(&mut self, src: &str) -> BoxId {
        let parts: Vec<&str> = src.split('#').collect();
        let (mut width, mut height) = (None, None);
        if parts.len() == 2 {
            if let Some((w, h)) = parts[1].split_once('x') {
                width = w.parse::<f64>().ok();
                height = h.parse::<f64>().ok();
            }
        }
        let url = parts.first().copied().unwrap_or("");
        let natural = if url.starts_with("http://") || url.starts_with("https://") {
            match crate::render::media::load(&self.cx.ctx, url) {
                crate::render::media::ImageState::Ready(_, [w, h]) if w > 0 && h > 0 => Some(super::Size::new(w as f64, h as f64)),
                _ => None,
            }
        } else {
            None
        };
        let image = crate::widget::ui::image::ImageBox { width, height, natural };
        let b = compose::single(&mut self.cx.tree, super::Prim::Custom(std::rc::Rc::new(image)), None, "RenderImage");
        if natural.is_some() {
            let fit = crate::core::model::ImageFit::ScaleDown;
            self.cx.special.insert(b, super::build::Special::Image { source: url.to_string(), fit, radius: 0.0 });
        }
        b
    }

    fn bullet(&mut self, list: &str) -> BoxId {
        let index = self.blocks.last().map_or(0, |b| b.next_list_index);
        let (text, align) = if list == "ul" { ("•".to_string(), TextAlign::Center) } else { (format!("{}.", index + 1), TextAlign::Right) };
        let span = with_text(&self.sheet.p, text);
        let t = super::reserved::span_text(self.cx, span, align, None);
        compose::padding(&mut self.cx.tree, Edges::ltrb(0.0, 0.0, 4.0, 0.0), Some(t))
    }

    fn add_block_child(&mut self, child: BoxId) {
        let parent = self.blocks.last_mut().expect("the root block");
        if !parent.children.is_empty() {
            let gap = compose::sized_box(&mut self.cx.tree, None, Some(BLOCK_SPACING), None);
            parent.children.push(gap);
        }
        parent.children.push(child);
        parent.next_list_index += 1;
    }

    fn anonymous_block(&mut self) {
        let Some(inline) = self.inlines.first_mut() else {
            return;
        };
        if inline.children.is_empty() {
            return;
        }
        let pieces = merge_pieces(std::mem::take(&mut inline.children));
        self.inlines.clear();
        let boxes: Vec<BoxId> = pieces
            .into_iter()
            .map(|p| match p {
                Piece::Text(spans, single) => self.rich(spans, single),
                Piece::Widget(b) => b,
            })
            .collect();
        let spec = WrapSpec { cross_axis_alignment: WrapCrossAlignment::Center, ..WrapSpec::default() };
        let wrap = compose::wrap(&mut self.cx.tree, spec, &boxes);
        self.add_block_child(wrap);
    }

    fn rich(&mut self, spans: Vec<(Option<Span>, String)>, single: bool) -> BoxId {
        let default = self.sheet.p.clone();
        let root = match (single && self.selectable, spans.first()) {
            (true, Some((Some(s), _))) => s.clone(),
            _ => default.clone(),
        };
        let spans = spans.into_iter().map(|(s, t)| with_text(s.as_ref().unwrap_or(&default), t)).collect();
        rich_text(self.cx, spans, root, self.selectable, self.text_scale)
    }
}

fn merge_pieces(children: Vec<Piece>) -> Vec<Piece> {
    let mut merged: Vec<Piece> = Vec::new();
    for child in children {
        match (merged.pop(), child) {
            (None, c) => merged.push(c),
            (Some(Piece::Text(mut a, _)), Piece::Text(b, _)) => {
                a.extend(b);
                let mut spans: Vec<(Option<Span>, String)> = Vec::new();
                for (style, text) in a {
                    match spans.last_mut() {
                        Some(last) if last.0 == style => last.1.push_str(&text),
                        _ => spans.push((style, text)),
                    }
                }
                merged.push(Piece::Text(spans, false));
            }
            (Some(last), c) => {
                merged.push(last);
                merged.push(c);
            }
        }
    }
    merged
}

fn extract_text(el: &MdEl) -> Option<String> {
    if el.children.is_empty() {
        return if el.attributes { None } else { Some(String::new()) };
    }
    Some(
        el.children
            .iter()
            .map(|c| match c {
                MdNode::Text(t) => t.clone(),
                MdNode::El(e) => extract_text(e).unwrap_or_else(|| "null".into()),
            })
            .collect(),
    )
}

fn column(cx: &mut BuildCx, children: &[BoxId]) -> BoxId {
    let spec = FlexSpec { main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::column() };
    compose::flex(&mut cx.tree, spec, children)
}

pub fn markdown_body(cx: &mut BuildCx, data: &str, selectable: bool) -> BoxId {
    let sheet = Sheet::new(Scheme::of(cx.dark));
    markdown_with(cx, data, selectable, sheet)
}

pub fn markdown_body_m2(cx: &mut BuildCx, data: &str, selectable: bool) -> BoxId {
    let sheet = Sheet::m2(Scheme::m2(cx.dark));
    markdown_with(cx, data, selectable, sheet)
}

fn markdown_with(cx: &mut BuildCx, data: &str, selectable: bool, sheet: Sheet) -> BoxId {
    let nodes = parse(data);
    let text_scale = cx.media.text_scale;
    let mut b = Builder {
        cx: &mut *cx,
        sheet,
        selectable,
        text_scale,
        list_indents: Vec::new(),
        blocks: vec![Block { tag: None, children: Vec::new(), next_list_index: 0 }],
        inlines: Vec::new(),
        current_block_tag: None,
        last_visited_tag: None,
        in_blockquote: false,
    };
    for n in &nodes {
        b.visit(n);
    }
    let children = b.blocks.pop().map(|r| r.children).unwrap_or_default();
    if children.len() == 1 {
        children[0]
    } else {
        column(cx, &children)
    }
}

#[cfg(test)]
pub(crate) mod probe {
    use crate::render::layout::{BoxId, BuildCx, Constraints, Edges, Media, Mode, Platform, Size};

    pub(crate) fn rects(w: f64, h: f64, build: impl FnOnce(&mut BuildCx) -> BoxId) -> Vec<(&'static str, [f64; 4])> {
        let project = crate::core::model::Project::blank("Probe");
        let rt = crate::editor::canvas::editor_runtime(&project);
        crate::render::layout::text::app::set_test_fonts(true);
        let engine = crate::render::layout::text::app::engine();
        let media = Media { size: Size::new(w, h), padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(&project, &rt, media, Platform::Android, Mode::Exact, false, &*engine, egui::Context::default());
        let root = build(&mut cx);
        crate::render::layout::layout_root(&mut cx.tree, root, Constraints::tight(Size::new(w, h)));
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            let r = cx.tree.global_rect(id);
            out.push((cx.tree.node(id).origin.flutter, [r.x, r.y, r.w, r.h]));
            stack.extend(cx.tree.children(id).iter().rev());
        }
        crate::render::layout::text::app::set_test_fonts(false);
        out
    }

    pub(crate) fn of(rows: &[(&'static str, [f64; 4])], flutter: &str) -> Vec<[f64; 4]> {
        rows.iter().filter(|r| r.0 == flutter).map(|r| r.1).collect()
    }

    pub(crate) fn assert_rects(got: &[[f64; 4]], want: &[[f64; 4]]) {
        let same = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| g.iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-3));
        assert!(same, "got {got:?}\nwant {want:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, MdEl, MdNode};

    #[test]
    fn lays_out_like_flutter() {
        use super::probe::{assert_rects, of, rects};
        let rows = rects(240.0, 320.0, |cx| super::markdown_body(cx, "# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**", true));
        assert_rects(&of(&rows, "SelectableText"), &[
            [0.0, 0.0, 195.0, 32.0], [0.0, 40.0, 179.0, 28.0], [0.0, 76.0, 132.2, 24.0], [0.0, 108.0, 240.0, 40.0], [0.0, 156.0, 240.0, 40.0],
        ]);
        let data = "- one\n- two\n  - nested a\n\n1. first\n\n> quoted line\n> second\n\n```\ncode block\nline 2\n```\n\n---\n#### H4";
        let rows = rects(240.0, 320.0, |cx| super::markdown_body(cx, data, true));
        assert_rects(&of(&rows, "Row"), &[[0.0, 0.0, 73.75, 20.0], [0.0, 28.0, 173.0, 48.0], [28.0, 56.0, 145.0, 20.0], [0.0, 84.0, 102.25, 40.0]]);
        #[cfg(target_os = "macos")]
        let code = 124.49994;
        #[cfg(not(target_os = "macos"))]
        let code = 124.406;
        assert_rects(&of(&rows, "DecoratedBox"), &[[0.0, 132.0, 175.75, 56.0], [0.0, 196.0, code + 16.0, 50.0], [0.0, 254.0, 240.0, 5.0]]);
        assert_rects(&of(&rows, "SelectableText")[5..], &[[8.0, 204.0, code, 34.0], [0.0, 267.0, 36.0, 24.0]]);
        let rows = rects(240.0, 320.0, |cx| super::markdown_body(cx, "Some *mixed* **bold** text and a [link](https://x.y).\n\n- one", false));
        assert_rects(&of(&rows, "Text"), &[[0.0, 0.0, 240.0, 40.0], [0.0, 48.0, 24.0, 20.0], [28.0, 48.0, 42.75, 20.0]]);
    }

    fn el(tag: &'static str, children: Vec<MdNode>) -> MdNode {
        MdNode::El(MdEl { attributes: tag == "a", children, ..MdEl::new(tag) })
    }

    fn text(t: &str) -> MdNode {
        MdNode::Text(t.into())
    }

    #[test]
    fn parses_like_package_markdown() {
        assert_eq!(parse("# One\n## Two\n\nSome *em* **strong** ~~del~~ `code`\nnext  \nbreak"), vec![
            el("h1", vec![text("One")]),
            el("h2", vec![text("Two")]),
            el("p", vec![
                text("Some "),
                el("em", vec![text("em")]),
                text(" "),
                el("strong", vec![text("strong")]),
                text(" "),
                el("del", vec![text("del")]),
                text(" "),
                el("code", vec![text("code")]),
                text("\nnext"),
                el("br", vec![]),
                text("break"),
            ]),
        ]);
        let ol = |start: u64, children| MdNode::El(MdEl { start: Some(start), attributes: true, children, ..MdEl::new("ol") });
        assert_eq!(parse("- a\n  - b\n\n3. c\n\n> q\n> r\n\n```\nx\n```\n\n---\n[l](u) see www.x.org."), vec![
            el("ul", vec![el("li", vec![text("a"), el("ul", vec![el("li", vec![text("b")])])])]),
            ol(3, vec![el("li", vec![text("c")])]),
            el("blockquote", vec![el("p", vec![text("q\nr")])]),
            el("pre", vec![el("code", vec![text("x\n")])]),
            el("hr", vec![]),
            el("p", vec![el("a", vec![text("l")]), text(" see "), el("a", vec![text("www.x.org")]), text(".")]),
        ]);
        assert_eq!(parse("~a~"), vec![el("p", vec![el("del", vec![text("a")])])]);
    }
}
