//! The rest of the original's widget set: names, defaults, sample children, sizes and drawing.
//! Kept apart from render.rs so the core widgets stay readable.

use crate::model::*;
use crate::render::{bold_family, hsv, icon_glyph, Renderer};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Swipeable stack (FlutterFlowSwipeableStack template, App __const 0x41e08e9 / 0x41e09b6):
/// `threshold ?? 50` percent of the card width, `maxAngle ?? 30` degrees,
/// `padding ?? EdgeInsets.symmetric(horizontal: 20, vertical: 25)`, `backCardOffset ?? Offset(0, 40)`.
pub const SWIPE_THRESHOLD: f32 = 0.5;
pub const SWIPE_MAX_ANGLE: f32 = 30.0;
pub const SWIPE_PAD_X: f32 = 20.0;
pub const SWIPE_PAD_Y: f32 = 25.0;
pub const SWIPE_BACK_OFFSET: f32 = 40.0;
/// Place picker label when nothing is picked (template 0x45128e5: `defaultText ?? 'Search places'`).
/// right/strips/placepicker: "Select Location".
pub const PLACE_PICKER_TEXT: &str = "Select Location";

pub fn label(k: Kind) -> &'static str {
    match k {
        Kind::Carousel => "Carousel",
        Kind::StaggeredView => "StaggeredView",
        Kind::SwipeableStack => "SwipeableStack",
        Kind::FlippableCard => "FlippableCard",
        Kind::StickyHeader => "StickyHeader",
        Kind::AspectRatio => "AspectRatio",
        Kind::ShaderWrapper => "ShaderWrapper",
        Kind::ShaderFill => "ShaderFill",
        Kind::Transform => "Transform",
        Kind::Blur => "Blur",
        Kind::Form => "Form Validation",
        Kind::ConditionalBuilder => "ConditionalBuilder",
        Kind::MouseRegion => "MouseRegion",
        Kind::Draggable => "Draggable",
        Kind::DragTarget => "DragTarget",
        Kind::RichText => "RichText",
        Kind::RichTextSpan => "RichTextSpan",
        Kind::Tab => "Tab",
        Kind::DataTableHeader => "DataTableHeader",
        Kind::SlidableActionWidget => "SlidableActionWidget",
        Kind::ChildSlot => "ChildSlot",
        Kind::Markdown => "Markdown",
        Kind::HtmlView => "HtmlView",
        Kind::Chart => "Chart",
        Kind::Calendar => "Calendar",
        Kind::DataTable => "DataTable",
        Kind::PaginatedDataTable => "PaginatedDataTable",
        Kind::Barcode => "Barcode",
        Kind::LottieAnimation => "LottieAnimation",
        Kind::RiveAnimation => "RiveAnimation",
        Kind::MediaDisplay => "MediaDisplay",
        Kind::PlaceholderWidget => "Placeholder",
        Kind::SlidableListTile => "SlidableListTile",
        Kind::CheckboxGroup => "CheckboxGroup",
        Kind::Signature => "Signature",
        Kind::CreditCardForm => "CreditCardForm",
        Kind::LanguageSelector => "LanguageSelector",
        Kind::PlacePicker => "PlacePicker",
        Kind::VideoPlayer => "VideoPlayer",
        Kind::AudioPlayer => "AudioPlayer",
        Kind::YoutubePlayer => "YoutubePlayer",
        Kind::WebView => "WebView",
        Kind::PdfViewer => "PdfViewer",
        Kind::GoogleMap => "GoogleMap",
        Kind::StaticMap => "StaticMap",
        Kind::MuxBroadcast => "MuxBroadcast",
        Kind::AdBanner => "AdBanner",
        Kind::ChatPage => "ChatPage",
        Kind::ChatPreview => "ChatPreview",
        Kind::GenUIChat => "GenUI Chat",
        _ => "Widget",
    }
}



/// Flutter's PaginatedDataTable footer is 56 high.
const TABLE_FOOTER_HEIGHT: f32 = 56.0;

/// The builder view of a Paginated Data Table: the heading row with each header's
/// widget, "UI Builder Number of Rows" rows repeating the cell widgets, row colours
/// alternating when set, the dividers and the paginator (FFPaginatedDataTableClass
/// internalBuild 0xb858d4).
fn draw_paginated_table(r: &mut Renderer, n: &Node, rect: Rect, depth: usize) {
    let s = r.s;
    let t = &n.props.data_table;
    let painter = r.painter.clone();
    let (all_headers, all_cells) = crate::model::data_table_parts(n);
    // Columns from a variable: the first header and cell once per column, with that column's
    // "Dynamic Column Index" (0xb6b608).
    let dynamic = crate::model::data_table_columns_dynamic(n) && !all_headers.is_empty() && !all_cells.is_empty();
    let generated: Vec<(Node, Node)> = if dynamic {
        (0..crate::model::builder_column_count(t) as usize)
            .map(|i| (crate::inspector::bind_column(all_headers[0], n.id, i), crate::inspector::bind_column(all_cells[0], n.id, i)))
            .collect()
    } else {
        Vec::new()
    };
    let (headers, cells): (Vec<&Node>, Vec<&Node>) = if dynamic {
        (generated.iter().map(|g| &g.0).collect(), generated.iter().map(|g| &g.1).collect())
    } else {
        (all_headers, all_cells)
    };
    let cols = headers.len().max(1);
    let radius = rr(r, t.border_radius);
    painter.rect_filled(rect, radius, r.color(&t.row_color));
    let check_w = if t.selectable { 48.0 * s } else { 0.0 };
    let fixed: f32 = headers.iter().filter(|h| h.props.width_mode == SizeMode::Fixed).map(|h| h.props.width * s).sum();
    let flexible = headers.iter().filter(|h| h.props.width_mode != SizeMode::Fixed).count().max(1) as f32;
    let free = ((rect.width() - check_w - fixed) / flexible).max(24.0 * s);
    let mut xs = vec![rect.left() + check_w];
    for h in &headers {
        let w = if h.props.width_mode == SizeMode::Fixed { h.props.width * s } else { free };
        let last = *xs.last().unwrap();
        xs.push(last + w);
    }
    if headers.is_empty() {
        xs.push(rect.right());
    }
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), t.heading_row_height * s));
    let top = egui::CornerRadius { nw: radius.nw, ne: radius.ne, sw: 0, se: 0 };
    painter.rect_filled(head, top, r.color(&t.heading_row_color));
    let pad = t.column_spacing * s / 2.0;
    let mut place = |r: &mut Renderer, node: &Node, cell: Rect| {
        let inner = cell.shrink2(vec2(pad.min(cell.width() / 3.0), 0.0));
        let sz = r.size(node, inner.width(), inner.height());
        let at = pos2(inner.left(), inner.center().y - sz.y / 2.0);
        r.draw(node, Rect::from_min_size(at, vec2(sz.x.min(inner.width()), sz.y)), depth + 1);
    };
    for (i, header) in headers.iter().enumerate() {
        let cell = Rect::from_min_max(pos2(xs[i], head.top()), pos2(xs[i + 1], head.bottom()));
        place(r, header, cell);
        if header.props.sortable {
            painter.text(pos2(cell.right() - 10.0 * s, cell.center().y), Align2::CENTER_CENTER, "↑", FontId::proportional(14.0 * s), r.color(&t.sort_icon_color));
        }
    }
    let row_h = t.data_row_height * s;
    // Rows generated from a list draw one row per item, with the item's values in the cells.
    let items = n.inspector.dynamic.as_ref()
        .filter(|d| crate::inspector::dynamic_name_error(&d.variable).is_none())
        .and_then(|d| crate::inspector::list_values(d, r.project, r.rt).map(|values| (d.variable.clone(), values)));
    let rows = items.as_ref().map(|(_, values)| values.len().min(1000)).unwrap_or(t.builder_rows.max(1) as usize);
    for row in 0..rows {
        let band = Rect::from_min_size(pos2(rect.left(), head.bottom() + row_h * row as f32), vec2(rect.width(), row_h));
        if band.top() >= rect.bottom() {
            break;
        }
        let colour = if row % 2 == 1 && t.alternate_row_color != ColorRef::None { &t.alternate_row_color } else { &t.row_color };
        painter.rect_filled(band, egui::CornerRadius::ZERO, r.color(colour));
        if t.selectable {
            let b = Rect::from_center_size(pos2(rect.left() + check_w / 2.0, band.center().y), Vec2::splat(18.0 * s));
            painter.rect_filled(b, egui::CornerRadius::same((2.0 * s) as u8), r.color(&t.checkbox_unselected_fill));
            painter.rect_stroke(b, egui::CornerRadius::same((2.0 * s) as u8), Stroke::new(2.0 * s, r.color(&t.checkbox_unselected_border)), StrokeKind::Inside);
        }
        for (i, cell_node) in cells.iter().take(cols).enumerate() {
            let cell = Rect::from_min_max(pos2(xs[i], band.top()), pos2(xs[(i + 1).min(xs.len() - 1)], band.bottom()));
            match &items {
                Some((variable, values)) => place(r, &crate::inspector::bind_item(cell_node, n.id, variable, row, &values[row]), cell),
                None => place(r, cell_node, cell),
            }
        }
        let last = row + 1 == rows;
        if t.add_horizontal_dividers && (!last || t.add_bottom_divider) {
            let y = band.bottom();
            painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(t.horizontal_divider_thickness * s, r.color(&t.horizontal_divider_color)));
        }
    }
    let body_bottom = (head.bottom() + row_h * rows as f32).min(rect.bottom());
    if t.add_vertical_dividers {
        for x in &xs[1..xs.len().saturating_sub(1)] {
            painter.line_segment([pos2(*x, head.top()), pos2(*x, body_bottom)], Stroke::new(t.vertical_divider_thickness * s, r.color(&t.vertical_divider_color)));
        }
    }
    if t.paginated && !t.hide_paginator {
        let foot = Rect::from_min_max(pos2(rect.left(), body_bottom), rect.max);
        let sub = r.tc("Secondary Text");
        let total = t.num_rows.unwrap_or(rows as u32);
        let y = foot.center().y;
        let arrows = if t.show_first_last { ["⇤", "‹", "›", "⇥"].as_slice() } else { ["‹", "›"].as_slice() };
        let mut x = foot.right() - 24.0 * s;
        for a in arrows.iter().rev() {
            painter.text(pos2(x, y), Align2::CENTER_CENTER, *a, FontId::proportional(20.0 * s), sub);
            x -= 32.0 * s;
        }
        painter.text(pos2(x - 8.0 * s, y), Align2::RIGHT_CENTER, format!("1–{} of {}", rows.min(total as usize), total), FontId::proportional(12.5 * s), sub);
    }
}

fn fill_w(p: &mut Props) {
    p.width_mode = SizeMode::Fill;
}

fn fixed_h(p: &mut Props, h: f32) {
    p.height_mode = SizeMode::Fixed;
    p.height = h;
}

pub fn defaults(k: Kind, p: &mut Props) {
    defaults_by_kind(k, p);
    // round19/code: these are exported in Expanded when added to a page (the GoogleMap panel
    // shows Expansion: expanded).
    if matches!(k, Kind::GridView | Kind::Markdown | Kind::GoogleMap | Kind::PageView | Kind::StaggeredView | Kind::SwipeableStack | Kind::Expandable) {
        p.flex = 1;
    }
}

fn defaults_by_kind(k: Kind, p: &mut Props) {
    match k {
        // round18/tabbar-code.dart: a Tab Bar added to a page is exported in Expanded.
        Kind::TabBar => {
            p.flex = 1;
        }
        // round19/code/Slider.dart: a new Slider exports the plain Slider (Platform Type Android).
        Kind::Slider => {
            p.form.platform_android = true;
        }
        // FFCarouselClass.defaultProto (0xee1010): its settings; Width inf, Height 200 as a new
        // Carousel shows them (round14/carousel).
        Kind::Carousel => {
            fill_w(p);
            fixed_h(p, 200.0);
        }
        Kind::StaggeredView => {
            fill_w(p);
            p.columns = 2;
            p.spacing = 10.0;
        }
        Kind::SwipeableStack => {
            fill_w(p);
            fixed_h(p, 280.0);
        }
        // WidgetsTest capture: a 100 x 100 card reading "Front".
        Kind::FlippableCard => {
            p.width_mode = SizeMode::Fixed;
            p.width = 100.0;
            fixed_h(p, 100.0);
        }
        Kind::StickyHeader => fill_w(p),
        // The original's panel for a new one: Ratio Custom, Value 1.0 (right/strips/aspectratio),
        // square on its canvas (WidgetsTest capture: 412 x 410).
        Kind::AspectRatio => {
            fill_w(p);
            p.aspect = 1.0;
        }
        // FFShaderFillClass.defaultProto (0xedfbdc): 200 x 200, Gritty Gradient, cache on.
        Kind::ShaderFill => {
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 200.0);
            p.shader = crate::shaders::fill_defaults();
        }
        Kind::Transform => {
            p.value = 1.0;
            p.max = 0.0;
        }
        Kind::Blur => {
            p.value = 4.0;
            p.fill = ColorRef::Custom([255, 255, 255, 60]);
            p.radius = 12.0;
        }
        Kind::Form => {
            fill_w(p);
            p.spacing = 12.0;
        }
        Kind::ConditionalBuilder => {
            fill_w(p);
            p.label = String::new();
        }
        Kind::DragTarget => {
            fill_w(p);
            fixed_h(p, 100.0);
            p.border_color = ColorRef::theme("Primary");
            p.radius = 12.0;
        }
        // FFRichTextClass default proto (0xee9eb4): Body Medium; its spans come from default_children.
        Kind::RichText => p.style = "Body Medium".into(),
        // FFRichTextSpanClass default proto (0xeea608).
        Kind::RichTextSpan => {
            p.text = "Hello World ".into();
            p.style = "Body Medium".into();
        }
        Kind::Markdown => {
            fill_w(p);
            // right/strips/markdown, round19/code/Markdown.dart: the new widget's text, selectable.
            p.text = "# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**".into();
            p.form.selectable = true;
        }
        Kind::HtmlView => {
            fill_w(p);
            p.text = "<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>".into();
        }
        // WidgetsTest capture: 370 x 230.
        Kind::Chart => {
            p.width_mode = SizeMode::Fixed;
            p.width = 370.0;
            fixed_h(p, 230.0);
            // Sample points drawn while the Data Source is Unset; the type is the panel's Chart Type
            // (Line), not the old "Bar" hint.
            p.options = vec!["4".into(), "7".into(), "3".into(), "8".into(), "6".into(), "9".into()];
            p.color = ColorRef::theme("Primary");
            p.fill = ColorRef::theme("Secondary Background");
            p.radius = 12.0;
        }
        // WidgetsTest capture: no card of its own, seven 40 dp columns (280 across).
        Kind::Calendar => {
            p.width_mode = SizeMode::Auto;
            p.color = ColorRef::theme("Primary");
            p.fill = ColorRef::None;
            p.radius = 12.0;
        }
        // FFPaginatedDataTableClass.defaultProto (0xee8874): the settings' defaults; the
        // headers and cells come from default_children.
        Kind::PaginatedDataTable => fill_w(p),
        Kind::DataTable => {
            fill_w(p);
            p.options = vec!["Name".into(), "Role".into(), "Status".into()];
            p.columns = 3;
            p.fill = ColorRef::theme("Secondary Background");
            p.radius = 8.0;
        }
        // WidgetsTest capture: a 200 x 200 QR code.
        Kind::Barcode => {
            p.text = "123456789012".into();
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 200.0);
            p.color = ColorRef::theme("Primary Text");
        }
        // WidgetsTest captures: a Lottie 200 x 200, a Rive 150 x 130.
        Kind::LottieAnimation | Kind::RiveAnimation => {
            p.width_mode = SizeMode::Fixed;
            p.width = if k == Kind::LottieAnimation { 200.0 } else { 150.0 };
            fixed_h(p, if k == Kind::LottieAnimation { 200.0 } else { 130.0 });
            p.color = ColorRef::theme(if k == Kind::LottieAnimation { "Primary" } else { "Tertiary" });
        }
        // WidgetsTest capture: a 300 x 300 photo.
        Kind::MediaDisplay => {
            p.width_mode = SizeMode::Fixed;
            p.width = 300.0;
            fixed_h(p, 300.0);
            p.radius = 8.0;
            p.image_seed = 7;
            p.label = crate::model::default_photo();
        }
        // FFPlaceholderWidgetClass: a page slot of a TabBar, PageView or Carousel; it
        // shows its one child, or Container() when empty (PlaceholderWidgetCodeGen 0x46b140).
        Kind::PlaceholderWidget => {
            p.width_mode = SizeMode::Fill;
            p.height_mode = SizeMode::Fill;
            p.color = ColorRef::theme("Secondary Text");
        }
        // FFSlidableListTileClass.defaultProto (0xee7280): a ListTile titled "Title" (Title
        // Large) and "Subtitle" (Label Medium: the looks of Props.list_tile) on Secondary
        // Background, with one action. `style` and `subtitle_style` are no longer read (project
        // format 3) but stay as they were: saved files rely on this template (golden/templates/).
        Kind::SlidableListTile => {
            fill_w(p);
            p.text = "Title".into();
            p.style = "Title Large".into();
            p.label = "Subtitle".into();
            p.subtitle_style = "Label Medium".into();
            p.icon = String::new();
            p.fill = ColorRef::theme("Secondary Background");
            p.color = ColorRef::None;
        }
        // FFChildSlotClass.defaultProto (0xee2a90): "Preview Dimensions" width and height
        // (defaultChildSlotPlaceholderDimensions 0x5560dc, boxed Doubles: estimated).
        Kind::ChildSlot => {
            p.width_mode = SizeMode::Fixed;
            p.width = 100.0;
            p.height_mode = SizeMode::Fixed;
            p.height = 100.0;
        }
        // FFSlidableActionWidgetClass.defaultProto (0xeeaea8): "Delete", Error, Material 0xf696.
        Kind::SlidableActionWidget => {
            p.text = "Delete".into();
            p.color = ColorRef::theme("Error");
            p.icon = "delete_outline_rounded".into();
        }
        Kind::CheckboxGroup => {
            p.options = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
            p.color = ColorRef::theme("Primary");
        }
        // FFSignatureClass.defaultProto 0xeead3c: background SECONDARY_BACKGROUND,
        // pen PRIMARY_TEXT, export background white; Height 120 and Pen Stroke Width 2 as a new
        // Signature shows them (round14/signature).
        Kind::Signature => {
            fill_w(p);
            fixed_h(p, 120.0);
            p.color = ColorRef::theme("Primary Text");
            p.fill = ColorRef::theme("Secondary Background");
            p.export_background = ColorRef::Custom([255, 255, 255, 255]);
            p.pen_stroke_width = 2.0;
        }
        Kind::CreditCardForm => {
            fill_w(p);
            p.fill = ColorRef::theme("Primary");
            p.gradient_to = ColorRef::theme("Tertiary");
        }
        // WidgetsTest capture: 200 x 40.
        Kind::LanguageSelector => {
            p.options = vec!["English".into(), "Français".into(), "Español".into(), "Deutsch".into()];
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 40.0);
            p.radius = 8.0;
            p.border_color = ColorRef::theme("Alternate");
            p.fill = ColorRef::theme("Secondary Background");
        }
        // WidgetsTest capture: 200 x 40.
        Kind::PlacePicker => {
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 40.0);
            p.text = PLACE_PICKER_TEXT.into();
            p.fill = ColorRef::theme("Primary");
            // right/strips/placepicker, round19/code/PlacePicker.dart: Title Small in Info; size and
            // weight follow the style.
            p.style = "Title Small".into();
            p.color = ColorRef::theme("Info");
            p.button.font_weight = 0;
            p.radius = 8.0;
        }
        Kind::VideoPlayer | Kind::YoutubePlayer | Kind::MuxBroadcast => {
            // right/strips/videoplayer, youtubeplayer: Width and Height left unset (the player
            // takes the parent's width at 16:9).
            if k == Kind::MuxBroadcast {
                fill_w(p);
                fixed_h(p, 200.0);
            }
            p.radius = 8.0;
            p.label = match k {
                Kind::YoutubePlayer => "https://www.youtube.com/watch?v=example".into(),
                Kind::MuxBroadcast => String::new(),
                // The original's sample video for a new player (its App binary; WidgetsTest capture).
                _ => "https://assets.mixkit.co/videos/529/529-720.mp4".into(),
            };
        }
        Kind::AudioPlayer => {
            fill_w(p);
            p.text = "Audio title".into();
            p.label = "https://example.com/audio.mp3".into();
            p.fill = ColorRef::theme("Secondary Background");
            // right/strips/audioplayer: Title Text Style is Title Large in Primary Text; the
            // button and track colours are the panel's own rows.
            p.style = "Title Large".into();
            p.color = ColorRef::theme("Primary Text");
            // The weight follows the style ("600 - Semi Bold") until it's set.
            p.button.font_weight = 0;
            p.radius = 12.0;
        }
        Kind::WebView | Kind::PdfViewer => {
            // right/strips/webview, pdfviewer: Width unset; Height 500 (WebView) or 300 (PDF).
            fixed_h(p, if k == Kind::WebView { 500.0 } else { 300.0 });
            p.label = if k == Kind::WebView { "https://example.com".into() } else { "https://example.com/file.pdf".into() };
        }
        // WidgetsTest captures: a static map 300 x 300.
        Kind::GoogleMap | Kind::StaticMap => {
            if k == Kind::StaticMap { p.width_mode = SizeMode::Fixed; p.width = 300.0; } else { fill_w(p); }
            fixed_h(p, if k == Kind::GoogleMap { 250.0 } else { 300.0 });
            // FlutterFlowStaticMap template: borderRadius = BorderRadius.zero, zoom = 12 (0x3d3d744)
            p.radius = 0.0;
            p.value = 12.0;
            p.color = ColorRef::theme("Error");
        }
        // WidgetsTest capture: across the page, 50 high.
        Kind::AdBanner => {
            fill_w(p);
            fixed_h(p, 50.0);
        }
        Kind::ChatPage | Kind::GenUIChat => {
            fill_w(p);
            fixed_h(p, 420.0);
            p.fill = ColorRef::theme("Primary");
            p.hint = if k == Kind::GenUIChat { "Ask me anything...".into() } else { "Type message here".into() };
        }
        Kind::ChatPreview => {
            fill_w(p);
            p.text = "Sam".into();
            p.label = "See you tomorrow!".into();
            p.fill = ColorRef::theme("Secondary Background");
        }
        _ => {}
    }
}

fn text(t: &str, style: &str) -> Node {
    Node::new(Kind::Text).with(|p| {
        p.text = t.into();
        p.style = style.into();
        p.color = ColorRef::theme(Theme::style_default_color(style));
    })
}

/// Sample content a container comes with when dropped, so it shows something at once.
/// The seven spans of a new RichText (0xee9eb4, each made by _createFFText 0xeea46c):
/// text, then whether it is bold (FontWeight.w700), italic and underlined.
pub const RICH_TEXT_DEFAULT_SPANS: [(&str, bool, bool, bool); 7] = [
    ("RichText allows for various styles and features to be customized within one set of text, such as ", false, false, false),
    ("bold", true, false, false),
    (", ", false, false, false),
    ("italics", false, true, false),
    (", and ", false, false, false),
    ("underline", false, false, true),
    (", unlike plain text.", false, false, false),
];

pub fn rich_text_span(text: &str, bold: bool, italic: bool, underline: bool) -> Node {
    Node::new(Kind::RichTextSpan).with(|p| {
        p.text = text.into();
        p.bold = bold;
        p.italic = italic;
        p.underline = underline;
    })
}

/// Projects saved before spans were widgets kept them as a list of texts, every second
/// one highlighted; they become RichTextSpan children with the same look.
pub fn upgrade_rich_text_spans(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::RichText && n.children.is_empty() && !n.props.options.is_empty() {
            let accent = n.props.color.clone();
            let style = n.props.style.clone();
            n.children = std::mem::take(&mut n.props.options)
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let mut span = rich_text_span(t, i % 2 == 1, false, false);
                    span.props.style = style.clone();
                    if i % 2 == 1 {
                        span.props.color = accent.clone();
                    }
                    span
                })
                .collect();
            n.props.color = ColorRef::None;
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}

/// FFTabBarClass.createDefaultTab (0xeeed80): a Tab labelled "Tab <index + 1>".
pub fn default_tab(index: usize) -> Node {
    Node::new(Kind::Tab).with(|p| p.text = format!("Tab {}", index + 1))
}

/// FFTabBarClass.createDefaultTabView (0xeeec98): a PlaceholderWidget page holding a Column.
pub fn default_tab_page() -> Node {
    Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Column)])
}

/// Projects saved before tabs were widgets kept the labels in `options` and one child per
/// page; they become Tab / page pairs, each old child moved into its page.
pub fn upgrade_tab_bars(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::TabBar && !n.children.iter().any(|c| c.kind == Kind::Tab) {
            let labels = std::mem::take(&mut n.props.options);
            let mut pages: Vec<Node> = std::mem::take(&mut n.children);
            let count = labels.len().max(pages.len()).max(1);
            pages.resize_with(count, || Node::new(Kind::Column));
            for (i, content) in pages.into_iter().enumerate() {
                let mut tab = default_tab(i);
                if let Some(label) = labels.get(i) {
                    tab.props.text = label.clone();
                }
                n.children.push(tab);
                n.children.push(Node::new(Kind::PlaceholderWidget).kids(vec![content]));
            }
            n.props.color = ColorRef::theme("Primary Text");
            n.props.style = "Title Medium".into();
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}

/// FFPaginatedDataTableClass._createDefaultHeader (0xd06f70): a DataTableHeader holding
/// the Text "Edit Header <index + 1>" in Label Large.
pub fn default_table_header(index: usize) -> Node {
    let label = Node::new(Kind::Text).with(|p| {
        p.text = format!("Edit Header {}", index + 1);
        p.style = "Label Large".into();
        p.color = ColorRef::None;
    });
    Node::new(Kind::DataTableHeader).kids(vec![label])
}

/// FFPaginatedDataTableClass._createDefaultDataRowCell (0xd06dbc): the Text
/// "Edit Column <index + 1>" in Body Medium.
pub fn default_table_cell(index: usize) -> Node {
    Node::new(Kind::Text).with(|p| {
        p.text = format!("Edit Column {}", index + 1);
        p.style = "Body Medium".into();
        p.color = ColorRef::None;
    })
}

/// Sets a Paginated Data Table to `count` columns: a header and a cell each.
pub fn resize_table_columns(n: &mut Node, count: usize) {
    let (mut headers, mut cells): (Vec<Node>, Vec<Node>) = std::mem::take(&mut n.children).into_iter().partition(|c| c.kind == Kind::DataTableHeader);
    headers.truncate(count);
    cells.truncate(count);
    while headers.len() < count {
        headers.push(default_table_header(headers.len()));
    }
    while cells.len() < count {
        cells.push(default_table_cell(cells.len()));
    }
    n.children = headers;
    n.children.extend(cells);
}

/// Projects saved before headers and cells were widgets kept the column names in
/// `options`; they become headers labelled with those names and default cells.
pub fn upgrade_data_tables(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::PaginatedDataTable && !n.children.iter().any(|c| c.kind == Kind::DataTableHeader) {
            let names = std::mem::take(&mut n.props.options);
            resize_table_columns(n, names.len().max(1));
            for (header, name) in n.children.iter_mut().filter(|c| c.kind == Kind::DataTableHeader).zip(&names) {
                if let Some(label) = header.children.first_mut() {
                    label.props.text = name.clone();
                }
            }
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}

/// The Child Widget parameters of a component, in order.
pub fn child_slot_names(component: &crate::model::Component) -> Vec<String> {
    component.root.inspector.component_parameters.iter().filter(|v| v.ty == VarType::ChildWidget).map(|v| v.name.clone()).collect()
}

/// Every instance of a component holds one PlaceholderWidget per Child Widget parameter,
/// named after it (addChildSlotPlaceholders 0x54fb74); missing ones are added, existing
/// ones and their contents are kept.
pub fn sync_child_slots(project: &mut crate::model::Project) {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut visit = |n: &mut Node| {
        if n.kind != Kind::ComponentRef {
            return;
        }
        for name in slots.get(&n.props.component).into_iter().flatten() {
            if !n.children.iter().any(|c| c.kind == Kind::PlaceholderWidget && c.name == *name) {
                let mut slot = Node::new(Kind::PlaceholderWidget);
                slot.name = name.clone();
                n.children.push(slot);
            }
        }
    };
    for page in &mut project.pages {
        page.root.walk_mut(&mut visit);
    }
    for comp in &mut project.components {
        comp.root.walk_mut(&mut visit);
    }
}

/// Projects saved when a Slidable List Tile had one built-in action keep it as a
/// SlidableActionWidget child.
pub fn upgrade_slidable_tiles(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::SlidableListTile && n.children.is_empty() {
            let mut action = Node::new(Kind::SlidableActionWidget);
            if !n.props.icon.is_empty() {
                action.props.icon = std::mem::take(&mut n.props.icon);
            }
            if n.props.color != ColorRef::None {
                action.props.color = std::mem::replace(&mut n.props.color, ColorRef::None);
            }
            n.children.push(action);
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}

pub fn default_children(k: Kind) -> Vec<Node> {
    match k {
        // createDefaultSlidableActionWidget (0xd62af0).
        Kind::SlidableListTile => vec![Node::new(Kind::SlidableActionWidget)],
        // createDefaultChildren (0xee8d70): three headers, then three cells.
        Kind::PaginatedDataTable => (0..3).map(default_table_header).chain((0..3).map(default_table_cell)).collect(),
        // FFTabBarClass.defaultProto (0xeee874): three tab / page pairs.
        Kind::TabBar => (0..3).flat_map(|i| [default_tab(i), default_tab_page()]).collect(),
        Kind::RichText => RICH_TEXT_DEFAULT_SPANS.iter().map(|(t, b, i, u)| rich_text_span(t, *b, *i, *u)).collect(),
        // FFPageViewClass.createDefaultPage (0xee8804) and FFCarouselClass.createDefaultChild
        // (0xee12b8): a Column wrapped in a PlaceholderWidget page (createPlaceholder
        // 0xd06574), three of them (defaultProto 0xee8484 / 0xee1010).
        Kind::PageView => (0..3).map(|_| default_tab_page()).collect(),
        // WidgetsTest capture: a new Carousel shows three photos (radius 8, filling their page),
        // each in its page slot.
        Kind::Carousel => (0..3).map(|_| Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Image).with(|p| {
            p.width_mode = SizeMode::Fill;
            p.height_mode = SizeMode::Fill;
            p.radius = 8.0;
            p.image_fit = crate::model::ImageFit::Cover;
            p.image_path = crate::model::default_photo();
        })])).collect(),
        Kind::StaggeredView => [120.0, 180.0, 150.0, 110.0, 170.0, 130.0]
            .iter()
            .enumerate()
            .map(|(i, h)| {
                // WidgetsTest capture: photos with corners 16.
                Node::new(Kind::Image).with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Fixed;
                    p.height = *h;
                    p.radius = 16.0;
                    p.image_seed = 20 + i as u32;
                    p.image_path = crate::model::default_photo();
                })
            })
            .collect(),
        Kind::SwipeableStack => (0..3)
            .map(|i| {
                Node::new(Kind::Card)
                    .with(|p| {
                        p.width_mode = SizeMode::Fill;
                        p.height_mode = SizeMode::Fill;
                        p.radius = 16.0;
                        p.padding = [0.0; 4];
                        p.elevation = 4.0;
                    })
                    .kids(vec![Node::new(Kind::Image).with(|p| {
                        p.width_mode = SizeMode::Fill;
                        p.height_mode = SizeMode::Fill;
                        p.radius = 16.0;
                        p.image_seed = 30 + i;
                        p.image_path = crate::model::default_photo();
                    })])
            })
            .collect(),
        Kind::FlippableCard => ["Front", "Back"]
            .iter()
            .enumerate()
            .map(|(i, t)| {
                Node::new(Kind::Container)
                    .with(|p| {
                        // WidgetsTest capture: a 100 x 100 side, corners 8, its name in 14 dp white.
                        p.width_mode = SizeMode::Fill;
                        p.height_mode = SizeMode::Fill;
                        p.radius = 8.0;
                        p.fill = ColorRef::theme(if i == 0 { "Primary" } else { "Secondary" });
                        p.align = Align9 { x: 0, y: 0 };
                    })
                    .kids(vec![Node::new(Kind::Text).with(|p| {
                        p.text = (*t).into();
                        p.style = "Body Medium".into();
                        p.color = ColorRef::Custom([255, 255, 255, 255]);
                    })])
            })
            .collect(),
        Kind::StickyHeader => {
            let mut v = vec![Node::new(Kind::Container)
                .with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Auto;
                    p.fill = ColorRef::theme("Primary Background");
                    p.padding = [16.0, 10.0, 16.0, 10.0];
                    p.align = Align9 { x: -1, y: 0 };
                })
                .kids(vec![text("Header", "Title Medium")])];
            for i in 1..=3 {
                v.push(Node::new(Kind::ListTile).with(|p| {
                    p.text = format!("Item {i}");
                    p.label = String::new();
                }));
            }
            v
        }
        // A new builder's THEN and ELSE read "Empty" (right/strips/conditionalbuilder): two empty slots.
        Kind::ConditionalBuilder => vec![Node::new(Kind::PlaceholderWidget), Node::new(Kind::PlaceholderWidget)],
        Kind::Form => vec![
            Node::new(Kind::TextField).with(|p| p.label = "Name".into()),
            Node::new(Kind::TextField).with(|p| p.label = "Email".into()),
            Node::new(Kind::Button).with(|p| {
                p.text = "Submit".into();
                p.width_mode = SizeMode::Fill;
            }),
        ],
        _ => vec![],
    }
}

// ---------------------------------------------------------------- measuring

fn visible_kids<'n>(r: &Renderer, n: &'n Node) -> Vec<&'n Node> {
    n.children.iter().filter(|c| r.is_visible(c)).collect()
}

fn column_size(r: &mut Renderer, kids: &[&Node], w: f32, spacing: f32) -> Vec2 {
    let mut h = 0.0;
    let mut mw: f32 = 0.0;
    for (i, c) in kids.iter().enumerate() {
        let sz = r.size(c, w, f32::INFINITY);
        h += sz.y + if i > 0 { spacing } else { 0.0 };
        mw = mw.max(sz.x);
    }
    vec2(mw, h)
}

/// The branch a ConditionalBuilder shows: in the editor the one marked "Show in UI Builder"; in
/// Preview the first condition that holds, else the ELSE branch (the last child).
fn branch(r: &Renderer, n: &Node) -> usize {
    let p = &n.props;
    if !r.preview { return p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0); }
    let conditions: Vec<String> = std::iter::once(p.label.clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect();
    let holds = |name: &str| { let v = r.rt.app_state.get(name).map(|s| s.as_str()).unwrap_or("false"); !(v == "false" || v == "0" || v.is_empty()) };
    conditions.iter().position(|c| c.is_empty() || holds(c)).unwrap_or_else(|| crate::widgets::conditional_builder::else_branch(conditions.len(), n.children.len()))
}

#[allow(dead_code)]
fn condition(r: &Renderer, n: &Node) -> bool {
    if n.props.label.is_empty() || !r.preview {
        return true;
    }
    let v = r.rt.app_state.get(&n.props.label).map(|s| s.as_str()).unwrap_or("false");
    !(v == "false" || v == "0" || v.is_empty())
}

/// Size of an added widget's content when its width/height are "Auto".
pub fn content_size(r: &mut Renderer, n: &Node, w: f32, h: f32) -> Vec2 {
    let s = r.s;
    let p = &n.props;
    let wf = if w.is_finite() { w } else { 300.0 * s };
    match n.kind {
        Kind::Carousel => vec2(wf, if h.is_finite() { h } else { 180.0 * s }),
        Kind::StaggeredView => {
            let cols = p.columns.max(1) as usize;
            let sp = p.spacing * s;
            let cw = (wf - sp * (cols as f32 - 1.0)) / cols as f32;
            let mut heights = vec![0.0f32; cols];
            for c in visible_kids(r, n) {
                let sz = r.size(c, cw, f32::INFINITY);
                let (i, _) = heights.iter().enumerate().min_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap();
                heights[i] += sz.y + sp;
            }
            vec2(wf, heights.iter().cloned().fold(0.0, f32::max).max(sp) - sp)
        }
        Kind::SwipeableStack => vec2(wf, if h.is_finite() { h } else { 280.0 * s }),
        Kind::FlippableCard => {
            let idx = if r.preview && r.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or(false) { 1 } else { 0 };
            n.children.get(idx).map(|c| r.size(c, wf, h)).unwrap_or(vec2(wf, 200.0 * s))
        }
        Kind::StickyHeader | Kind::Form => {
            let kids = visible_kids(r, n);
            let sz = column_size(r, &kids, wf, p.spacing * s);
            vec2(wf, sz.y.max(40.0 * s))
        }
        Kind::ConditionalBuilder => {
            let idx = branch(r, n);
            match n.children.get(idx) {
                // An empty branch: its name in a 40 dp row (WidgetsTest capture: "If").
                Some(c) if !r.preview && c.kind == Kind::PlaceholderWidget && c.children.is_empty() => vec2(wf, 40.0 * s),
                Some(c) => r.size(c, wf, h),
                None => vec2(wf, 40.0 * s),
            }
        }
        Kind::AspectRatio => vec2(wf, wf / p.aspect.max(0.1)),
        Kind::ShaderFill => vec2(p.width.max(0.0) * s, p.height.max(0.0) * s),
        Kind::Transform | Kind::Blur | Kind::MouseRegion | Kind::Draggable | Kind::DragTarget | Kind::ShaderWrapper => match n.children.first() {
            // A Transform paints its child moved, turned or scaled; its own size stays the child's.
            Some(c) => r.size(c, w, h),
            None => vec2(wf.min(200.0 * s), 80.0 * s),
        },
        Kind::RichText | Kind::Markdown | Kind::HtmlView => {
            let job = text_job(r, n, wf);
            r.painter.layout_job(job).size()
        }
        Kind::Chart => vec2(wf, 220.0 * s),
        Kind::Calendar => vec2(if p.width_mode == SizeMode::Auto { (7.0 * crate::widget_specs::num(p, Kind::Calendar, "row_h").max(16.0) * s).min(wf) } else { wf }, calendar_height(p, s)),
        Kind::DataTable => vec2(wf, (48.0 + 48.0 * p.columns.max(1) as f32) * s),
        Kind::PaginatedDataTable => {
            let t = &p.data_table;
            let footer = if t.paginated && !t.hide_paginator { TABLE_FOOTER_HEIGHT } else { 0.0 };
            let h = t.table_height.unwrap_or(t.heading_row_height + t.data_row_height * t.builder_rows.max(1) as f32 + footer);
            vec2(t.table_width.map(|w| w * s).unwrap_or(wf), h * s)
        }
        Kind::Barcode => vec2(crate::widget_specs::num(p, Kind::Barcode, "w").max(20.0) * s, crate::widget_specs::num(p, Kind::Barcode, "h").max(20.0) * s),
        Kind::LottieAnimation => Vec2::splat(200.0 * s),
        Kind::RiveAnimation => vec2(150.0 * s, 130.0 * s),
        Kind::PlaceholderWidget => match n.children.first() {
            Some(c) => r.size(c, w, h),
            None => vec2(wf, if h.is_finite() { h } else { 150.0 * s }),
        },
        // A ChildSlot is as big as what fills it in an instance, else its preview size.
        Kind::ChildSlot => match r.slots.iter().find(|(name, _)| *name == p.label).map(|(_, slot)| slot.clone()) {
            Some(slot) if !slot.children.is_empty() => r.size(&slot, w, h),
            _ => vec2(p.width * s, p.height * s),
        },
        // A DataTableHeader is as big as the widget it holds (internalBuild 0xb6cf10).
        Kind::DataTableHeader => n.children.first().map(|c| r.size(c, w, h)).unwrap_or(Vec2::ZERO),
        // In the Video view, the Aspect Ratio once set.
        Kind::MediaDisplay => match crate::widget_specs::opt(p, Kind::MediaDisplay, "aspect").filter(|a| *a > 0.05 && crate::widget_specs::text(p, Kind::MediaDisplay, "view") == "Video") {
            Some(aspect) => vec2(wf.min(300.0 * s), wf.min(300.0 * s) / aspect),
            None => vec2(wf.min(300.0 * s), 200.0 * s),
        },
        Kind::SlidableListTile => vec2(wf, if p.label.is_empty() { 56.0 } else { 72.0 } * s),
        Kind::SlidableActionWidget => Vec2::ZERO,
        Kind::CheckboxGroup => {
            let mut mw: f32 = 0.0;
            for o in &p.options {
                mw = mw.max(r.painter.layout_no_wrap(o.clone(), FontId::proportional(14.0 * s), Color32::WHITE).size().x);
            }
            vec2(mw + 36.0 * s, p.options.len() as f32 * 36.0 * s)
        }
        Kind::Signature => vec2(wf, 120.0 * s),
        Kind::CreditCardForm => {
            // WidgetsTest capture: 138 high (two rows of 48 fields).
            let _ = Kind::CreditCardForm;
            vec2(wf, 138.0 * s)
        }
        Kind::LanguageSelector => vec2(200.0 * s, 40.0 * s),
        Kind::PlacePicker => {
            let w = crate::widget_specs::num(p, Kind::PlacePicker, "w");
            vec2(if w.is_infinite() { wf } else { (w.max(20.0) * s).min(wf) }, crate::widget_specs::num(p, Kind::PlacePicker, "h").max(20.0) * s)
        }
        // A video's Aspect Ratio once set (16:9 until then).
        Kind::VideoPlayer | Kind::YoutubePlayer | Kind::MuxBroadcast => vec2(wf, wf / crate::widget_specs::opt(p, Kind::VideoPlayer, "aspect").filter(|a| *a > 0.05 && n.kind == Kind::VideoPlayer).unwrap_or(16.0 / 9.0)),
        // WidgetsTest capture: 76 high.
        Kind::AudioPlayer => vec2(wf, 76.0 * s),
        Kind::WebView | Kind::PdfViewer => vec2(wf, 300.0 * s),
        Kind::GoogleMap | Kind::StaticMap => vec2(wf, 220.0 * s),
        Kind::AdBanner => vec2(wf, 50.0 * s),
        Kind::ChatPage | Kind::GenUIChat => vec2(wf, if h.is_finite() { h } else { 420.0 * s }),
        Kind::ChatPreview => vec2(wf, 72.0 * s),
        _ => vec2(100.0 * s, 40.0 * s),
    }
}

// ---------------------------------------------------------------- rich text

fn md_line(job: &mut egui::text::LayoutJob, line: &str, s: f32, col: Color32, strong: Color32) {
    // flutter_markdown as the original's canvas draws a new Markdown (WidgetsTest capture):
    // headings in the regular weight at 24 / 20 / 16, *italic*, **bold** in the text colour.
    let _ = strong;
    let (size, prefix, body) = if let Some(t) = line.strip_prefix("### ") {
        (16.0, "", t)
    } else if let Some(t) = line.strip_prefix("## ") {
        (20.0, "", t)
    } else if let Some(t) = line.strip_prefix("# ") {
        (24.0, "", t)
    } else if let Some(t) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        (14.0, "•  ", t)
    } else {
        (14.0, "", line)
    };
    if !prefix.is_empty() {
        job.append(prefix, 0.0, egui::TextFormat::simple(FontId::proportional(size * s), col));
    }
    for (i, part) in body.split("**").enumerate() {
        let fam = if i % 2 == 1 { bold_family() } else { FontFamily::Proportional };
        for (j, piece) in part.split('*').enumerate() {
            if piece.is_empty() { continue; }
            let mut format = egui::TextFormat::simple(FontId::new(size * s, fam.clone()), col);
            format.italics = j % 2 == 1;
            job.append(piece, 0.0, format);
        }
    }
    job.append("\n", 0.0, egui::TextFormat::simple(FontId::proportional(size * 0.5 * s), col));
}

/// Simple HTML to the markdown subset above (headings, paragraphs, bold, list items).
fn html_to_md(html: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let b = html.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            let end = html[i..].find('>').map(|j| i + j).unwrap_or(b.len() - 1);
            let tag = html[i + 1..end].trim().to_lowercase();
            match tag.as_str() {
                "h1" => out.push_str("\n# "),
                "h2" => out.push_str("\n## "),
                "h3" | "h4" => out.push_str("\n### "),
                "li" => out.push_str("\n- "),
                "b" | "strong" | "/b" | "/strong" => out.push_str("**"),
                "br" | "br/" | "br /" | "p" | "/p" | "/h1" | "/h2" | "/h3" | "/h4" => out.push('\n'),
                _ => {}
            }
            i = end + 1;
        } else {
            let next = html[i..].find('<').map(|j| i + j).unwrap_or(b.len());
            out.push_str(&html[i..next].replace("&amp;", "&").replace("&nbsp;", " "));
            i = next;
        }
    }
    out
}

fn text_job(r: &Renderer, n: &Node, w: f32) -> egui::text::LayoutJob {
    let s = r.s;
    let p = &n.props;
    let base = r.tc("Primary Text");
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = w.max(10.0);
    match n.kind {
        Kind::RichText => {
            // RichText(text: TextSpan(children: [...]), textAlign, maxLines) (textWidgetCode 0x46e078).
            job.halign = match p.text_align {
                TextAlignment::Start => egui::Align::LEFT,
                TextAlignment::Center => egui::Align::Center,
                TextAlignment::End => egui::Align::RIGHT,
                TextAlignment::Justify => egui::Align::LEFT,
            };
            if p.max_lines > 0 {
                job.wrap.max_rows = p.max_lines as usize;
            }
            for span in n.children.iter().filter(|c| c.kind == Kind::RichTextSpan && r.is_visible(c)) {
                let resolved;
                let sp = if span.props.bindings.is_empty() {
                    &span.props
                } else {
                    resolved = crate::bindings::resolve_in(&span.props, Some(r.project), r.rt, r.viewport, r.dark);
                    &resolved
                };
                let (font, _) = r.font(&sp.style, sp.font_size, sp.bold);
                let col = r.text_color(&sp.color, &sp.style);
                let mut format = egui::TextFormat::simple(font.clone(), col);
                format.italics = sp.italic;
                if sp.underline {
                    format.underline = egui::Stroke::new((font.size / 14.0).max(1.0), col);
                }
                job.append(&crate::localization::preview_text(r.project, &r.resolve(&sp.text)), 0.0, format);
            }
        }
        Kind::Markdown | Kind::HtmlView => {
            let src = if n.kind == Kind::HtmlView { html_to_md(&p.text) } else { p.text.clone() };
            for line in src.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
                md_line(&mut job, line, s, base, r.tc("Primary"));
            }
        }
        _ => {}
    }
    job
}

// ---------------------------------------------------------------- drawing

fn rr(r: &Renderer, v: f32) -> CornerRadius {
    CornerRadius::same((v * r.s).clamp(0.0, 255.0) as u8)
}

/// A Material elevation's shadow under `rect`, as boxes draw theirs.
fn elevation_shadow(r: &Renderer, rect: Rect, radius: f32, elevation: f32) {
    if elevation <= 0.0 { return; }
    let s = r.s;
    let sh = egui::epaint::Shadow { offset: [0, (elevation * s).round().min(40.0) as i8], blur: (elevation * 3.0 * s).min(60.0) as u8, spread: 0, color: Color32::from_black_alpha(if r.dark { 90 } else { 30 }) };
    r.painter.add(sh.as_shape(rect, rr(r, radius)));
}

/// A video player's controls (Chewie's bar): play, progress, time, then the playback speed and
/// full screen buttons when allowed.
fn video_controls(r: &Renderer, rect: Rect, playing: bool, progress: f32, speed: bool, fullscreen: bool, accent: Color32) {
    let s = r.s;
    let painter = &r.painter;
    let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 34.0 * s), rect.max);
    painter.rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(90));
    let white = Color32::from_white_alpha(230);
    painter.text(pos2(bar.left() + 16.0 * s, bar.center().y), Align2::CENTER_CENTER, if playing { "❚❚" } else { "▶" }, FontId::proportional(12.0 * s), white);
    let mut right = bar.right() - 10.0 * s;
    if fullscreen {
        painter.text(pos2(right - 8.0 * s, bar.center().y), Align2::CENTER_CENTER, "⛶", FontId::proportional(14.0 * s), white);
        right -= 26.0 * s;
    }
    if speed {
        painter.text(pos2(right - 8.0 * s, bar.center().y), Align2::CENTER_CENTER, "1x", FontId::proportional(11.0 * s), white);
        right -= 26.0 * s;
    }
    let time = painter.layout_no_wrap("0:00".into(), FontId::proportional(11.0 * s), white);
    let tw = time.size().x;
    painter.galley(pos2(bar.left() + 32.0 * s, bar.center().y - time.size().y / 2.0), time, white);
    let (l, rgt) = (bar.left() + 40.0 * s + tw, right - 6.0 * s);
    if rgt > l {
        painter.line_segment([pos2(l, bar.center().y), pos2(rgt, bar.center().y)], Stroke::new(3.0 * s, Color32::from_white_alpha(60)));
        painter.line_segment([pos2(l, bar.center().y), pos2(l + (rgt - l) * progress, bar.center().y)], Stroke::new(3.0 * s, accent));
    }
}

/// The Video Player's source: its Path (the original's sample video for a new one), an asset
/// imported from a project, or the legacy label.
fn video_source(p: &Props) -> String {
    if p.spec.contains_key("path") { crate::widget_specs::text(p, Kind::VideoPlayer, "path") }
    else if (p.label.starts_with("http") || std::path::Path::new(&p.label).exists()) && !p.label.contains("example.com") { p.label.clone() }
    else { crate::widget_specs::text(p, Kind::VideoPlayer, "path") }
}

fn play_button(r: &Renderer, c: egui::Pos2, size: f32, bg: Color32) {
    let s = r.s;
    r.painter.circle_filled(c, size * s, bg);
    let t = size * 0.45 * s;
    r.painter.add(Shape::convex_polygon(vec![c + vec2(-t * 0.6, -t), c + vec2(t, 0.0), c + vec2(-t * 0.6, t)], Color32::WHITE, Stroke::NONE));
}

fn today() -> (i64, u32, u32) {
    // civil date from days since 1970 (Howard Hinnant's algorithm)
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) as i64;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

/// The month a calendar opens on and its chosen day: the Initial Date (YYYY-MM-DD, a time after
/// it ignored) when it reads as one, else today.
fn calendar_month(p: Option<&crate::model::Props>) -> (i64, u32, u32) {
    let initial = p.map(|p| crate::widget_specs::text(p, Kind::Calendar, "initial")).unwrap_or_default();
    let date = initial.trim().split(['T', ' ']).next().unwrap_or("").to_string();
    let mut parts = date.split('-').map(|v| v.parse::<i64>().ok());
    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
        (Some(y), Some(m), Some(d)) if (1..=12).contains(&m) && d >= 1 && d <= month_len(y, m as u32) as i64 => (y, m as u32, d as u32),
        _ => today(),
    }
}

/// How many week rows a month takes: 6 with Fixed Weeks, 1 in Week View.
fn calendar_rows(p: &crate::model::Props, y: i64, m: u32) -> u32 {
    use crate::widget_specs as ws;
    let k = Kind::Calendar;
    if ws::on(p, k, "week") { return 1; }
    if ws::on(p, k, "fixed") { return 6; }
    let first = (weekday_of_first(y, m) + if ws::on(p, k, "monday") { 6 } else { 0 }) % 7;
    (first + month_len(y, m)).div_ceil(7)
}

/// Months Shown (1 in Week View), one under the other.
fn calendar_months(p: &crate::model::Props) -> u32 {
    use crate::widget_specs as ws;
    if ws::on(p, Kind::Calendar, "week") { 1 } else { ws::num(p, Kind::Calendar, "months").clamp(1.0, 12.0) as u32 }
}

/// The month `k` months after (y, m).
fn month_after(y: i64, m: u32, k: u32) -> (i64, u32) {
    let index = y * 12 + (m as i64 - 1) + k as i64;
    (index.div_euclid(12), (index.rem_euclid(12) + 1) as u32)
}

/// One month's block: its title, the days of the week and its rows.
fn month_height(p: &crate::model::Props, s: f32, y: i64, m: u32) -> f32 {
    use crate::widget_specs as ws;
    let k = Kind::Calendar;
    // WidgetsTest capture: the dates start 81 dp under the top, rows of 40, nothing below
    // (November 2026: 81 + 5 x 40 = 281).
    let header = if ws::text(p, k, "header") != "Hidden" { 81.0 } else { 30.0 };
    (header + calendar_rows(p, y, m) as f32 * ws::num(p, k, "row_h").max(16.0)) * s
}

fn weekday_of_first(y: i64, m: u32) -> u32 {
    // Sakamoto: 0 = Sunday
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] + 1).rem_euclid(7)) as u32
}

fn month_len(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// Day cell rects of the calendar (used by the preview for taps).
#[cfg(test)]
#[test]
fn iso_weeks_follow_iso_8601() {
    // 2026-01-01 is a Thursday: week 1; 2027-01-01 (Friday) is in 2026's week 53; 2026-11-14 is in week 46.
    assert_eq!(iso_week(2026, 1, 1), 1);
    assert_eq!(iso_week(2027, 1, 1), 53);
    assert_eq!(iso_week(2026, 11, 14), 46);
    assert_eq!(iso_week(2026, 11, 0), 44);
}

/// ISO 8601 week number of a day of a month (the day may fall before the 1st or after the end).
fn iso_week(year: i32, month: u32, day: i64) -> u32 {
    // Days from 1970-01-01 (civil calendar).
    let days = |y: i32, m: u32, d: i64| -> i64 {
        let (y, m) = if m <= 2 { (y as i64 - 1, m as i64 + 9) } else { (y as i64, m as i64 - 3) };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * m + 2) / 5 + d - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    };
    let n = days(year, month, day);
    let weekday = (n + 3).rem_euclid(7) + 1; // 1 = Monday
    let thursday = n + 4 - weekday;
    // The year holding that Thursday and its first Thursday.
    let mut y = year + 1;
    while days(y, 1, 1) > thursday { y -= 1; }
    let jan4 = days(y, 1, 4);
    let first_thursday = jan4 + 4 - ((jan4 + 3).rem_euclid(7) + 1);
    ((thursday - first_thursday) / 7 + 1) as u32
}

/// The day cells with the calendar's Header, Row Height, Start week on Monday and Week View
/// (right/strips/calendar).
pub fn calendar_days_for(r: &Renderer, rect: Rect, p: Option<&crate::model::Props>) -> Vec<(u32, Rect)> {
    let (y, m, d) = calendar_month(p);
    calendar_days_in(r, rect, p, y, m, d)
}

/// The day cells of month (y, m) in its block; Week View keeps the week of `today_d`.
fn calendar_days_in(r: &Renderer, rect: Rect, p: Option<&crate::model::Props>, y: i64, m: u32, today_d: u32) -> Vec<(u32, Rect)> {
    use crate::widget_specs as ws;
    let k = Kind::Calendar;
    let s = r.s;
    let monday = p.is_some_and(|p| ws::on(p, k, "monday"));
    let first = (weekday_of_first(y, m) + if monday { 6 } else { 0 }) % 7;
    let cw = rect.width() / 7.0;
    let header = p.map(|p| ws::text(p, k, "header") != "Hidden").unwrap_or(true);
    let row_h = p.map(|p| ws::num(p, k, "row_h").max(16.0)).unwrap_or(36.0) * s;
    let top = rect.top() + if header { 81.0 } else { 30.0 } * s;
    let week = p.is_some_and(|p| ws::on(p, k, "week"));
    let today_row = (first + today_d - 1) / 7;
    (1..=month_len(y, m))
        .filter(|d| !week || (first + d - 1) / 7 == today_row)
        .map(|d| {
            let idx = first + d - 1;
            let row = if week { 0 } else { idx / 7 };
            let cell = Rect::from_min_size(pos2(rect.left() + cw * (idx % 7) as f32, top + row_h * row as f32), vec2(cw, row_h));
            (d, cell)
        })
        .collect()
}

/// An axis title or label look ("x_title", "y_label"...): theme style, then the Font Size and Font
/// Weight once edited, and the Text Color. The canvas has one typeface, so Font Family isn't drawn.
fn chart_look(r: &Renderer, p: &Props, prefix: &str, fallback: Color32) -> (FontId, Color32) {
    use crate::widget_specs as ws;
    let k = Kind::Chart;
    let key = |s: &str| format!("{prefix}_{s}");
    let style = r.project.theme.style(&ws::text(p, k, &key("style")));
    // The Font Size row shows 14 (Body Medium's) until edited; a theme style picked alone brings its own.
    let size = if p.spec.contains_key(&key("size")) { ws::num(p, k, &key("size")) } else { style.size };
    let bold = match p.spec.get(&key("weight")) {
        Some(w) => w.split(' ').next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(400) >= 600,
        None => style.bold,
    };
    let colour = match ws::color(p, k, &key("color")) { ColorRef::None => fallback, c => r.color(&c) };
    (FontId::new(size.max(1.0) * r.s, if bold { bold_family() } else { FontFamily::Proportional }), colour)
}

/// fl_chart's getEfficientInterval: about one grid line every 40 px, rounded to a 1, 2, 5 or 10 step.
fn efficient_interval(view: f32, diff: f32) -> f32 {
    let accurate = diff / (view / 40.0).floor().max(1.0);
    if !(accurate > 0.0) { return 1.0; }
    let decimal = 10f32.powf(accurate.log10().floor());
    let scaled = accurate / decimal;
    decimal * if scaled >= 7.6 { 10.0 } else if scaled >= 2.6 { 5.0 } else if scaled >= 1.6 { 2.0 } else { 1.0 }
}

/// The values an axis marks every `interval` (multiples of it, from 0), with both ends when `ends`.
fn axis_steps(min: f32, max: f32, interval: f32, ends: bool) -> Vec<f32> {
    let mut out = vec![];
    if !(interval > 0.0) || !(max > min) { return out; }
    if ends { out.push(min); }
    let mut v = (min / interval).floor() * interval;
    if v <= min + interval * 1e-4 { v += interval; }
    while v < max - interval * 1e-4 && out.len() < 200 {
        out.push(v);
        v += interval;
    }
    if ends { out.push(max); }
    out
}

/// fl_chart's curved line: a cubic through each point with smoothness 0.35; Prevent overshooting
/// flattens the control points where the line turns (threshold 10 px).
fn curved_path(pts: &[egui::Pos2], prevent_overshoot: bool, s: f32) -> Vec<egui::Pos2> {
    if pts.len() < 3 { return pts.to_vec(); }
    let mut out = vec![pts[0]];
    let mut temp = Vec2::ZERO;
    for i in 1..pts.len() {
        let (previous, current) = (pts[i - 1], pts[i]);
        let next = pts[(i + 1).min(pts.len() - 1)];
        let c1 = previous + temp;
        temp = (next - previous) / 2.0 * 0.35;
        if prevent_overshoot {
            let threshold = 10.0 * s;
            if (next - current).y <= threshold || (current - previous).y <= threshold { temp.y = 0.0; }
            if (next - current).x <= threshold || (current - previous).x <= threshold { temp.x = 0.0; }
        }
        let c2 = current - temp;
        for step in 1..=12 {
            let t = step as f32 / 12.0;
            let u = 1.0 - t;
            let q = previous.to_vec2() * (u * u * u) + c1.to_vec2() * (3.0 * u * u * t) + c2.to_vec2() * (3.0 * u * t * t) + current.to_vec2() * (t * t * t);
            out.push(q.to_pos2());
        }
    }
    out
}

/// A chart as the original's editor draws it (flutterflow_charts.dart over fl_chart): the plot area
/// takes the Background Color; the X / Y axis titles (a band of font size + 12) and labels (Reserved
/// Size, every Label Interval and both ends, one decimal) sit outside it; then Show Grid (thin dashed
/// blue-grey lines), Show Border (1 px black), each series (Line Color, Thickness, Curved, Dashed,
/// Dots, Fill Below) and the legend box (100 × 50, 10 px swatches) in the top-right corner.
fn draw_chart(r: &Renderer, p: &Props, rect: Rect, painter: &egui::Painter, text_col: Color32) {
    use crate::widget_specs as ws;
    let k = Kind::Chart;
    let s = r.s;
    let kind_name = if p.spec.contains_key("type") || p.hint.is_empty() { ws::text(p, k, "type") } else { p.hint.clone() };
    // Older charts kept their background in the fill; the sheet's Background Color wins once set.
    let background = if p.spec.contains_key("background") || p.fill == ColorRef::None { r.sc(p, k, "background") } else { r.color(&p.fill) };
    let skey = |base: &str, i: usize| if i == 0 { base.to_string() } else { format!("{base}@{i}") };
    let count = p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1);
    let sample: Vec<f32> = p.options.iter().filter_map(|o| o.trim().parse::<f32>().ok()).collect();
    // A series whose Data Source is Unset (or a variable) shows the sample points.
    let series: Vec<Vec<f32>> = (0..count).map(|i| {
        let typed: Vec<f32> = ws::text(p, k, &skey("values", i)).split(',').filter_map(|v| v.trim().parse::<f32>().ok()).collect();
        if typed.is_empty() { sample.clone() } else { typed }
    }).collect();
    let line_colour = |i: usize| match ws::color(p, k, &skey("color", i)) { ColorRef::None => r.color(&p.color), c => r.color(&c) };

    if kind_name == "Pie" {
        painter.rect_filled(rect, 0.0, background);
        let vals = &series[0];
        let total: f32 = vals.iter().sum::<f32>().max(0.001);
        let c = rect.center();
        let rad = rect.width().min(rect.height()) / 2.0 - 8.0 * s;
        let mut a0 = -std::f32::consts::FRAC_PI_2;
        for (i, v) in vals.iter().enumerate() {
            let a1 = a0 + std::f32::consts::TAU * v / total;
            let mut mesh = egui::epaint::Mesh::default();
            let fill = hsv((250.0 + i as f32 * 47.0) % 360.0, 0.6, 0.9);
            mesh.colored_vertex(c, fill);
            for step in 0..=24 {
                let a = a0 + (a1 - a0) * step as f32 / 24.0;
                mesh.colored_vertex(c + vec2(a.cos(), a.sin()) * rad, fill);
            }
            for step in 1..=24u32 { mesh.add_triangle(0, step, step + 1); }
            painter.add(Shape::mesh(mesh));
            a0 = a1;
        }
    } else {
        let bar = kind_name == "Bar";
        let longest = series.iter().map(|v| v.len()).max().unwrap_or(0).max(1);
        let (lo, hi) = series.iter().flatten().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        let (mut lo, mut hi) = if lo.is_finite() { (lo, hi) } else { (0.0, 1.0) };
        if bar { lo = lo.min(0.0); hi = hi.max(0.0); }
        // Axis Bounds: the data's own range until Min / Max are given.
        let widen = |a: f32, b: f32| if b - a > 0.0 { (a, b) } else { (a - 1.0, b + 1.0) };
        let (min_y, max_y) = widen(ws::opt(p, k, "min_y").unwrap_or(lo), ws::opt(p, k, "max_y").unwrap_or(hi));
        let (min_x, max_x) = if bar { (-0.5, longest as f32 - 0.5) } else { widen(ws::opt(p, k, "min_x").unwrap_or(0.0), ws::opt(p, k, "max_x").unwrap_or((longest - 1) as f32)) };

        let x_title = ws::text(p, k, "x_title").trim().to_string();
        let y_title = ws::text(p, k, "y_title").trim().to_string();
        let (x_labels, y_labels) = (ws::on(p, k, "x_labels"), ws::on(p, k, "y_labels"));
        let (x_reserved, y_reserved) = (ws::num(p, k, "x_reserved").max(0.0) * s, ws::num(p, k, "y_reserved").max(0.0) * s);
        let band = |prefix: &str| chart_look(r, p, prefix, text_col).0.size + 12.0 * s;
        let mut area = rect;
        if !y_title.is_empty() { area.min.x += band("y_title"); }
        if y_labels { area.min.x += y_reserved; }
        if !x_title.is_empty() { area.max.y -= band("x_title"); }
        if x_labels { area.max.y -= x_reserved; }
        if area.width() < 8.0 * s || area.height() < 8.0 * s { area = rect; }
        let px = |x: f32| area.left() + area.width() * (x - min_x) / (max_x - min_x);
        let py = |y: f32| area.bottom() - area.height() * (y - min_y) / (max_y - min_y);

        painter.rect_filled(area, 0.0, background);
        // Lines and bars stay inside the widget; labels and axis names may run past it, as Flutter paints them.
        let labels = painter;
        let painter = &painter.with_clip_rect(painter.clip_rect().intersect(rect));
        if ws::on(p, k, "grid") {
            let line = Stroke::new((0.4 * s).max(0.5), Color32::from_rgb(0x60, 0x7d, 0x8b));
            for v in axis_steps(min_y, max_y, efficient_interval(area.height() / s, max_y - min_y), false) {
                painter.extend(Shape::dashed_line(&[pos2(area.left(), py(v)), pos2(area.right(), py(v))], line, 8.0 * s, 4.0 * s));
            }
            for v in axis_steps(min_x, max_x, efficient_interval(area.width() / s, max_x - min_x), false) {
                painter.extend(Shape::dashed_line(&[pos2(px(v), area.top()), pos2(px(v), area.bottom())], line, 8.0 * s, 4.0 * s));
            }
        }
        if ws::on(p, k, "border") { painter.rect_stroke(area, 0.0, Stroke::new(1.0 * s, Color32::BLACK), StrokeKind::Inside); }

        // Enable Tooltip, in a preview: the point under the pointer of each series (fl_chart's
        // touch: a line down from it, a larger dot, its value in a dark bubble above).
        let hover = if r.preview && ws::on(p, k, "tooltip") { painter.ctx().input(|i| i.pointer.hover_pos()).filter(|q| area.contains(*q)) } else { None };
        let mut touched: Vec<(egui::Pos2, f32, Color32)> = vec![];
        for (i, vals) in series.iter().enumerate() {
            let colour = line_colour(i);
            if let Some(q) = hover {
                let x = (((q.x - area.left()) / area.width()) * (max_x - min_x) + min_x).round().max(0.0) as usize;
                if let Some(v) = vals.get(x) { touched.push((pos2(px(x as f32), py(*v)), *v, colour)); }
            }
            let thickness = ws::num(p, k, &skey("thickness", i)).max(0.0) * s;
            if bar {
                let w = (ws::num(p, k, &skey("thickness", i)) * 6.0).max(4.0) * s;
                let offset = (i as f32 - (count as f32 - 1.0) / 2.0) * (w + 2.0 * s);
                for (x, v) in vals.iter().enumerate() {
                    let cx = px(x as f32) + offset;
                    let (top, bottom) = (py(v.max(0.0)), py(v.min(0.0)));
                    painter.rect_filled(Rect::from_min_max(pos2(cx - w / 2.0, top), pos2(cx + w / 2.0, bottom)), rr(r, 4.0), colour);
                }
                continue;
            }
            let pts: Vec<egui::Pos2> = vals.iter().enumerate().map(|(x, v)| pos2(px(x as f32), py(*v))).collect();
            let path = if ws::on(p, k, &skey("curved", i)) { curved_path(&pts, ws::on(p, k, &skey("overshoot", i)), s) } else { pts.clone() };
            if ws::on(p, k, &skey("fill_below", i)) && path.len() > 1 {
                let fill = r.sc(p, k, &skey("fill", i));
                let mut mesh = egui::epaint::Mesh::default();
                for q in &path {
                    mesh.colored_vertex(*q, fill);
                    mesh.colored_vertex(pos2(q.x, area.bottom()), fill);
                }
                for j in 0..path.len() as u32 - 1 {
                    mesh.add_triangle(2 * j, 2 * j + 1, 2 * j + 2);
                    mesh.add_triangle(2 * j + 1, 2 * j + 2, 2 * j + 3);
                }
                painter.add(Shape::mesh(mesh));
            }
            let stroke = Stroke::new(thickness, colour);
            if ws::on(p, k, &skey("dashed", i)) { painter.extend(Shape::dashed_line(&path, stroke, 6.0 * s, 4.0 * s)); } else { painter.add(Shape::line(path, stroke)); }
            if ws::on(p, k, &skey("dots", i)) {
                for q in pts { painter.circle(q, 4.0 * s, colour, Stroke::new(1.0 * s, crate::render::lerp_color(colour, Color32::BLACK, 0.3))); }
            }
        }

        if !touched.is_empty() {
            for (q, _, colour) in &touched {
                painter.line_segment([*q, pos2(q.x, area.bottom())], Stroke::new(4.0 * s, colour.gamma_multiply(0.6)));
                painter.circle(*q, 8.0 * s, *colour, Stroke::new(2.0 * s, crate::render::lerp_color(*colour, Color32::BLACK, 0.3)));
            }
            let font = FontId::new(14.0 * s, bold_family());
            let galleys: Vec<_> = touched.iter().map(|(_, v, c)| labels.layout_no_wrap(format!("{v:.1}"), font.clone(), *c)).collect();
            let w = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + 32.0 * s;
            let h = galleys.iter().map(|g| g.size().y).sum::<f32>() + 16.0 * s;
            let top = touched.iter().map(|(q, _, _)| q.y).fold(f32::INFINITY, f32::min);
            let bubble = Rect::from_min_size(pos2((touched[0].0.x - w / 2.0).clamp(rect.left(), (rect.right() - w).max(rect.left())), (top - 16.0 * s - h).max(rect.top())), vec2(w, h));
            labels.rect_filled(bubble, rr(r, 4.0), Color32::from_rgb(0x3e, 0x50, 0x59));
            let mut y = bubble.top() + 8.0 * s;
            for (g, (_, _, c)) in galleys.into_iter().zip(&touched) {
                let gh = g.size().y;
                labels.galley(pos2(bubble.center().x - g.size().x / 2.0, y), g, *c);
                y += gh;
            }
        }
        // Labels: one decimal, as LabelFormatter's default.
        let painter = labels;
        let ellipsis = |prefix: &str, text: String, font: FontId, colour: Color32, width: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text, font, colour);
            match ws::text(p, k, &format!("{prefix}_overflow")).as_str() {
                "Ellipsis" => { job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') }; }
                "Clip" | "Fade" => { job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: None }; }
                _ => {}
            }
            painter.layout_job(job)
        };
        if y_labels {
            let (font, colour) = chart_look(r, p, "y_label", text_col);
            let left = area.left() - y_reserved;
            let width = (y_reserved - 8.0 * s).max(1.0);
            for v in axis_steps(min_y, max_y, ws::num(p, k, "y_interval"), true) {
                let g = ellipsis("y_label", format!("{v:.1}"), font.clone(), colour, width);
                // The label sits in the reserved column, aligned as its Text Align says.
                let x = match ws::text(p, k, "y_label_align").as_str() { "Center" => left + (width - g.size().x) / 2.0, "Right" => left + width - g.size().x, _ => left };
                painter.galley(pos2(x, py(v) - g.size().y / 2.0), g, colour);
            }
        }
        if x_labels {
            let (font, colour) = chart_look(r, p, "x_label", text_col);
            let marks: Vec<f32> = if bar { (0..longest).map(|x| x as f32).collect() } else { axis_steps(min_x, max_x, ws::num(p, k, "x_interval"), true) };
            for v in marks {
                let g = ellipsis("x_label", format!("{v:.1}"), font.clone(), colour, f32::INFINITY);
                painter.galley(pos2(px(v) - g.size().x / 2.0, area.bottom() + 8.0 * s), g, colour);
            }
        }
        // Axis names: centred on their axis, the Y one turned to read upwards.
        if !x_title.is_empty() {
            let (font, colour) = chart_look(r, p, "x_title", text_col);
            let g = ellipsis("x_title", x_title, font, colour, area.width());
            let top = area.bottom() + if x_labels { x_reserved } else { 0.0 };
            painter.galley(pos2(area.center().x - g.size().x / 2.0, top + (band("x_title") - g.size().y) / 2.0), g, colour);
        }
        if !y_title.is_empty() {
            let (font, colour) = chart_look(r, p, "y_title", text_col);
            let g = ellipsis("y_title", y_title, font, colour, area.height());
            let at = pos2(rect.left() + (band("y_title") - g.size().y) / 2.0, area.center().y + g.size().x / 2.0);
            painter.add(egui::epaint::TextShape::new(at, g, colour).with_angle(-std::f32::consts::FRAC_PI_2));
        }
    }

    // Show Legend: FlutterFlowChartLegendWidget in the top-right corner.
    if ws::on(p, k, "legend_on") {
        let b = Rect::from_min_size(pos2(rect.right() - 100.0 * s, rect.top()), vec2(100.0 * s, 50.0 * s));
        let legend = painter.with_clip_rect(painter.clip_rect().intersect(b));
        legend.rect_stroke(b, 0.0, Stroke::new(1.0 * s, Color32::BLACK), StrokeKind::Inside);
        let font = FontId::proportional(r.project.theme.style("Body Medium").size * s);
        let mut y = b.top() + 5.0 * s;
        for i in 0..count {
            let g = legend.layout_no_wrap(ws::text(p, k, &skey("legend", i)), font.clone(), text_col);
            let row = g.size().y.max(10.0 * s);
            legend.rect_filled(Rect::from_min_size(pos2(b.left() + 5.0 * s, y + (row - 10.0 * s) / 2.0), Vec2::splat(10.0 * s)), 0.0, line_colour(i));
            legend.galley(pos2(b.left() + 20.0 * s, y + (row - g.size().y) / 2.0), g, text_col);
            y += row;
        }
    }
}

/// Move every point painted on `painter`'s layer since shape `start` through `map` (a squash, a
/// skew): each shape becomes a mesh first, text included, so glyphs follow too.
fn warp_painted(painter: &egui::Painter, start: usize, map: &dyn Fn(egui::Pos2) -> egui::Pos2) {
    fn warp(shape: &mut Shape, map: &dyn Fn(egui::Pos2) -> egui::Pos2, tess: &mut egui::epaint::Tessellator) {
        if let Shape::Vec(v) = shape { for x in v { warp(x, map, tess) } return; }
        if matches!(shape, Shape::Callback(_) | Shape::Noop) { return; }
        let mut mesh = egui::epaint::Mesh::default();
        tess.tessellate_shape(std::mem::replace(shape, Shape::Noop), &mut mesh);
        for v in mesh.vertices.iter_mut() { v.pos = map(v.pos); }
        *shape = Shape::mesh(mesh);
    }
    let ctx = painter.ctx();
    let mut tess = egui::epaint::Tessellator::new(ctx.pixels_per_point(), ctx.tessellation_options(|o| *o), ctx.fonts(|f| f.font_image_size()), vec![]);
    ctx.graphics_mut(|g| {
        let list = g.entry(painter.layer_id());
        for i in start..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |cs| warp(&mut cs.shape, map, &mut tess));
        }
    });
}

/// Turn everything painted on `painter`'s layer since shape `start` by `angle` (radians, clockwise)
/// about `origin`. Rectangles become meshes so their corners turn too; text keeps its glyphs and
/// turns with them. Their clip becomes the painter's, since a turned clip can't be kept.
fn rotate_painted(painter: &egui::Painter, start: usize, origin: egui::Pos2, angle: f32) {
    fn turn(shape: &mut Shape, o: egui::Pos2, angle: f32, tess: &mut egui::epaint::Tessellator) {
        let rot = egui::emath::Rot2::from_angle(angle);
        let rp = |q: egui::Pos2| o + rot * (q - o);
        match shape {
            Shape::Vec(v) => for x in v { turn(x, o, angle, tess) },
            Shape::Circle(c) => c.center = rp(c.center),
            Shape::Ellipse(e) => e.center = rp(e.center),
            Shape::LineSegment { points, .. } => for q in points.iter_mut() { *q = rp(*q) },
            Shape::Path(path) => for q in path.points.iter_mut() { *q = rp(*q) },
            Shape::QuadraticBezier(b) => for q in b.points.iter_mut() { *q = rp(*q) },
            Shape::CubicBezier(b) => for q in b.points.iter_mut() { *q = rp(*q) },
            Shape::Text(t) => { t.pos = rp(t.pos); t.angle += angle; }
            Shape::Mesh(m) => for v in std::sync::Arc::make_mut(m).vertices.iter_mut() { v.pos = rp(v.pos) },
            Shape::Rect(rs) => {
                let mut mesh = egui::epaint::Mesh::default();
                tess.tessellate_rect(rs, &mut mesh);
                for v in mesh.vertices.iter_mut() { v.pos = rp(v.pos); }
                *shape = Shape::mesh(mesh);
            }
            _ => {}
        }
    }
    let ctx = painter.ctx();
    let mut tess = egui::epaint::Tessellator::new(ctx.pixels_per_point(), ctx.tessellation_options(|o| *o), ctx.fonts(|f| f.font_image_size()), vec![]);
    let clip = painter.clip_rect();
    ctx.graphics_mut(|g| {
        let list = g.entry(painter.layer_id());
        for i in start..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |cs| { turn(&mut cs.shape, origin, angle, &mut tess); cs.clip_rect = clip; });
        }
    });
}

/// The calendar's height for its settings.
fn calendar_height(p: &crate::model::Props, s: f32) -> f32 {
    let (y, m, _) = calendar_month(Some(p));
    (0..calendar_months(p)).map(|i| { let (y, m) = month_after(y, m, i); month_height(p, s, y, m) }).sum()
}

/// A slid tile settles open past this share of its action pane (estimated: flutter_slidable's
/// default open threshold is half the extent ratio).
pub const SLIDABLE_OPEN_THRESHOLD: f32 = 0.5;
/// Width of the pick-up zone for a custom drag handle, at the item's end (estimated: the preview
/// doesn't draw the handle component).
pub const CUSTOM_HANDLE_ZONE: f32 = 48.0;

/// The builder's own blue for its placeholders (WebView, custom widgets), whatever the project's
/// theme: read (65, 54, 230) raw on the VocoStar captures, #4B39EF once converted from the
/// display's profile to sRGB (evidence/capture-tools/to_srgb.py), where Primary is yellow.
pub const BUILDER_PLACEHOLDER_BLUE: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
/// A custom widget placeholder's background: raw (239, 242, 247) all over UserPlayerMedia's
/// black page in the original's builder, #F1F4F8 in sRGB.
pub const BUILDER_PLACEHOLDER_BACKGROUND: Color32 = Color32::from_rgb(0xF1, 0xF4, 0xF8);

pub fn draw(r: &mut Renderer, n: &Node, rect: Rect, inner: Rect, depth: usize) {
    let s = r.s;
    let p = &n.props;
    let painter = r.painter.clone();
    let rt = r.rt.vals.get(&n.id).cloned().unwrap_or_default();
    let primary = r.tc("Primary");
    let text_col = r.tc("Primary Text");
    let sub = r.tc("Secondary Text");
    let alt = r.tc("Alternate");
    let card_bg = r.tc("Secondary Background");
    match n.kind {
        // ------------------------------------------------ layout
        Kind::Carousel => {
            let kids = visible_kids(r, n);
            if kids.is_empty() {
                painter.rect_stroke(rect, rr(r, 8.0), Stroke::new(1.0, alt), StrokeKind::Inside);
                return;
            }
            // CarouselOptions: each item takes the viewport fraction; with a shrink factor the
            // items out of focus are scaled down by it (enlargeCenterPage / enlargeFactor).
            let c = &p.carousel;
            // The editor shows the panel's "Active Page"; Preview starts at the initial index.
            let idx = rt.sel.or(if r.preview { None } else { p.spec.get("active_page").and_then(|v| v.parse::<usize>().ok()) }).unwrap_or(c.initial_index as usize).min(kids.len() - 1);
            let frac = c.viewport_fraction.clamp(0.05, 1.0);
            let along = if c.vertical { inner.height() } else { inner.width() } * frac;
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            let saved = std::mem::replace(&mut r.painter, clip);
            for off in [-2i32, -1, 1, 2, 0] {
                let i = idx as i32 + off;
                let i = if c.loop_items { i.rem_euclid(kids.len() as i32) } else { i };
                if i < 0 || i as usize >= kids.len() || (off != 0 && kids.len() < 2) {
                    continue;
                }
                let scale = if off == 0 || c.shrink_factor <= 0.0 { 1.0 } else { 1.0 - c.shrink_factor.min(0.9) };
                let cell = if c.vertical {
                    let y = inner.center().y - along / 2.0 + off as f32 * along;
                    Rect::from_center_size(pos2(inner.center().x, y + along / 2.0), vec2(inner.width() * scale, along * scale))
                } else {
                    let x = inner.center().x - along / 2.0 + off as f32 * along;
                    Rect::from_center_size(pos2(x + along / 2.0, inner.center().y), vec2(along * scale, inner.height() * scale))
                };
                let kid = kids[i as usize];
                let sz = r.size(kid, cell.width(), cell.height()).min(cell.size());
                let at = if c.center_items { cell.center() - sz / 2.0 } else { cell.min };
                r.draw(kid, Rect::from_min_size(at, sz), depth + 1);
            }
            r.painter = saved;
        }
        Kind::StaggeredView => {
            let cols = p.columns.max(1) as usize;
            let sp = p.spacing * s;
            let cw = (inner.width() - sp * (cols as f32 - 1.0)) / cols as f32;
            let mut heights = vec![0.0f32; cols];
            for c in visible_kids(r, n) {
                let sz = r.size(c, cw, f32::INFINITY);
                let (i, _) = heights.iter().enumerate().min_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap();
                let pos = pos2(inner.left() + i as f32 * (cw + sp), inner.top() + heights[i]);
                r.draw(c, Rect::from_min_size(pos, vec2(cw, sz.y)), depth + 1);
                heights[i] += sz.y + sp;
            }
        }
        Kind::SwipeableStack => {
            let kids = visible_kids(r, n);
            if kids.is_empty() {
                return;
            }
            use crate::widget_specs as ws;
            let sk = Kind::SwipeableStack;
            let swiped = rt.sel.or(if r.preview { None } else { p.spec.get("active_page").and_then(|v| v.parse::<usize>().ok()) }).unwrap_or(0);
            // Without Loop, the stack ends with its last card.
            let looping = ws::on(p, sk, "loop") || !r.preview;
            if !looping && swiped >= kids.len() { return; }
            let top = swiped % kids.len();
            let left = if looping { kids.len() } else { kids.len() - top };
            // numberOfCardsDisplayed: min(Card Display Count, itemCount)
            let shown = left.min(ws::num(p, sk, "count").max(1.0) as usize);
            let area = Rect::from_min_max(inner.min + vec2(SWIPE_PAD_X * s, SWIPE_PAD_Y * s), inner.max - vec2(SWIPE_PAD_X * s, SWIPE_PAD_Y * s));
            // Back Card Offset (Horizontal, Vertical) once set, else 40 down.
            let offset = vec2(ws::opt(p, sk, "offset_x").unwrap_or(0.0), ws::opt(p, sk, "offset_y").unwrap_or(SWIPE_BACK_OFFSET)) * s;
            let card_h = (area.height() - offset.y.max(0.0) * (shown as f32 - 1.0)).max(40.0 * s);
            let dx = if r.preview { rt.num.unwrap_or(0.0) * s } else { 0.0 };
            let dy = if r.preview { rt.drag_y * s } else { 0.0 };
            let max_angle = ws::opt(p, sk, "max_angle").unwrap_or(SWIPE_MAX_ANGLE);
            for k in (0..shown).rev() {
                let i = (top + k) % kids.len();
                let mut cell = Rect::from_min_size(pos2(area.left(), area.top()) + offset * k as f32, vec2(area.width(), card_h));
                // Next Card Scale, once set: each card behind is that much smaller, from its top.
                if k > 0 && p.spec.contains_key("scale") {
                    let f = ws::num(p, sk, "scale").clamp(0.05, 4.0).powi(k as i32);
                    cell = Rect::from_min_size(pos2(cell.center().x - cell.width() * f / 2.0, cell.top()), cell.size() * f);
                }
                if k == 0 {
                    // the dragged card follows the pointer and rises as it tilts (up to the Max Angle)
                    let tilt = (dx / area.width().max(1.0)).clamp(-1.0, 1.0) * max_angle.to_radians();
                    cell = cell.translate(vec2(dx, dy - tilt.abs() * 20.0 * s));
                }
                r.draw(kids[i], cell, depth + 1);
            }
        }
        Kind::FlippableCard => {
            // Edit Back of Card shows the back while editing; in a preview a tap turns it over,
            // narrowing the old side then widening the new one along the Flip Direction for the
            // Flip Animation Duration.
            use crate::widget_specs as ws;
            let fk = Kind::FlippableCard;
            let idx = if r.preview { usize::from(rt.on.unwrap_or(false)) } else { usize::from(ws::on(p, fk, "back")) };
            let duration = (ws::num(p, fk, "duration").max(1.0) / 1000.0) as f64;
            let t = rt.num.filter(|_| r.preview).map(|start| ((r.time - start as f64) / duration) as f32).filter(|t| (0.0..1.0).contains(t));
            let shown = match t { Some(t) if t < 0.5 => 1 - idx, _ => idx };
            if let Some(c) = n.children.get(shown) {
                let start = painter.ctx().graphics_mut(|g| g.entry(painter.layer_id()).next_idx().0);
                r.draw(c, inner, depth + 1);
                if let Some(t) = t {
                    painter.ctx().request_repaint();
                    let squash = (1.0 - 2.0 * t).abs().max(0.02);
                    let centre = inner.center();
                    let vertical = ws::text(p, fk, "direction") == "Vertical";
                    warp_painted(&painter, start, &|q: egui::Pos2| if vertical { pos2(q.x, centre.y + (q.y - centre.y) * squash) } else { pos2(centre.x + (q.x - centre.x) * squash, q.y) });
                }
            }
        }
        Kind::StickyHeader | Kind::Form => {
            let kids = visible_kids(r, n);
            let sp = p.spacing * s;
            let mut y = inner.top();
            for c in kids {
                let mut sz = r.size(c, inner.width(), f32::INFINITY);
                if c.props.width_mode != SizeMode::Fixed {
                    sz.x = inner.width();
                }
                r.draw(c, Rect::from_min_size(pos2(inner.left(), y), sz), depth + 1);
                y += sz.y + sp;
            }
            if n.children.is_empty() && !r.preview {
                painter.rect_stroke(rect, rr(r, 6.0), Stroke::new(1.0, alt), StrokeKind::Inside);
            }
        }
        Kind::ConditionalBuilder => {
            let idx = branch(r, n);
            match n.children.get(idx) {
                // An empty branch shows its name, small and grey, centred at the top: "If",
                // "Else If", "Else" (WidgetsTest capture).
                Some(c) if !r.preview && c.kind == Kind::PlaceholderWidget && c.children.is_empty() => {
                    let last = n.children.len().saturating_sub(1);
                    let name = if idx == 0 { "If" } else if idx == last { "Else" } else { "Else If" };
                    painter.text(pos2(inner.center().x, inner.top() + 20.0 * s), Align2::CENTER_CENTER, name, FontId::proportional(12.0 * s), Color32::from_gray(0x9E));
                }
                Some(c) => {
                    let sz = r.size(c, inner.width(), inner.height());
                    r.draw(c, Rect::from_min_size(inner.min, sz), depth + 1);
                }
                None => {}
            }
            // No outline of its own: the original's canvas draws only the active branch
            // (VocoStar Header capture, 2026-11-15).
        }
        // The original runs the GLSL in the canvas: so does the rebuild for the fills
        // (shader_canvas.rs); a custom shader or an unknown layout keeps the two-colour stand-in.
        Kind::ShaderFill if !p.shader.custom && crate::shaders::preset(&p.shader.preset).is_some_and(|pr| crate::shader_canvas::supported(pr.frag)) && {
            let sh = &p.shader;
            let frag = crate::shaders::preset(&sh.preset).map(|pr| pr.frag).unwrap_or_default();
            let colors: Vec<(String, [f32; 4])> = sh.colors.iter().map(|(k, c)| {
                let c = r.color(c).to_srgba_unmultiplied();
                (k.clone(), [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0])
            }).collect();
            let time = if sh.animation_mode == crate::shaders::AnimationMode::Continuous { r.time as f32 } else { sh.time };
            let logical = rect.size() / s.max(0.01);
            let drawn = crate::shader_canvas::paint(&painter.with_clip_rect(painter.clip_rect().intersect(rect)), rect, frag, logical, time, &sh.values, &colors);
            if drawn && sh.animation_mode == crate::shaders::AnimationMode::Continuous { painter.ctx().request_repaint(); }
            drawn
        } => {}
        Kind::ShaderFill => {
            let (top, bottom) = (r.tc("Primary"), r.tc("Secondary"));
            let bands = 24;
            for i in 0..bands {
                let t = i as f32 / (bands - 1) as f32;
                let band = Rect::from_min_max(pos2(rect.left(), rect.top() + rect.height() * i as f32 / bands as f32), pos2(rect.right(), rect.top() + rect.height() * (i + 1) as f32 / bands as f32));
                painter.rect_filled(band, CornerRadius::ZERO, top.lerp_to_gamma(bottom, t));
            }
        }
        Kind::AspectRatio | Kind::MouseRegion | Kind::Draggable | Kind::DragTarget | Kind::Blur | Kind::ShaderWrapper => {
            // A Blur paints no box of its own on the original's canvas (WidgetsTest capture): only
            // what it blurs.
            match n.children.first() {
                Some(c) => {
                    let sz = r.size(c, inner.width(), inner.height());
                    let sz = if n.kind == Kind::AspectRatio { inner.size() } else { sz };
                    let child_rect = Rect::from_min_size(inner.min, sz);
                    r.draw(c, child_rect, depth + 1);
                    // Shader Wrapper: the effect's GLSL over the child just drawn (shader_canvas.rs).
                    if n.kind == Kind::ShaderWrapper && !p.shader.custom {
                        if let Some(frag) = crate::shaders::preset(&p.shader.preset).map(|pr| pr.frag).filter(|f| crate::shader_canvas::supported_wrapper(f)) {
                            let sh = &p.shader;
                            let colors: Vec<(String, [f32; 4])> = sh.colors.iter().map(|(k, c)| {
                                let c = r.color(c).to_srgba_unmultiplied();
                                (k.clone(), [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0])
                            }).collect();
                            let time = if sh.animation_mode == crate::shaders::AnimationMode::Continuous { r.time as f32 } else { sh.time };
                            let area = child_rect.intersect(painter.clip_rect());
                            if area.width() >= 1.0 && area.height() >= 1.0 && crate::shader_canvas::paint(&painter.with_clip_rect(area), child_rect, frag, child_rect.size() / s.max(0.01), time, &sh.values, &colors)
                                && sh.animation_mode == crate::shaders::AnimationMode::Continuous { painter.ctx().request_repaint(); }
                        }
                    }
                }
                None if !r.preview && r.draw_hint(n, rect) => {}
                None => {
                    let col = if n.kind == Kind::DragTarget { r.color(&p.border_color) } else { alt };
                    dashed_rect(&painter, rect, col, s);
                    let msg = match n.kind {
                        Kind::DragTarget => "Drop here",
                        Kind::Blur => "",
                        // FFShaderWrapperClass.defaultChildrenInternal (0x104222c).
                        Kind::ShaderWrapper => "Add child here for shader",
                        _ => "Add a child",
                    };
                    painter.text(rect.center(), Align2::CENTER_CENTER, msg, FontId::proportional(13.0 * s), sub);
                }
            }
        }
        Kind::Transform => {
            if let Some(c) = n.children.first() {
                // Rotate (degrees, clockwise), Scale or Translate X / Y about the Transform Origin
                // and Alignment, as Transform.rotate / .scale / .translate paint it.
                use crate::widget_specs as ws;
                let k = Kind::Transform;
                let kind = if !p.spec.contains_key("type") && p.value != 1.0 && p.value != 0.0 { "Scale".to_string() } else { ws::text(p, k, "type") };
                let sz = r.size(c, inner.width(), inner.height());
                let child = Rect::from_center_size(inner.center(), sz);
                let origin = match ws::text(p, k, "origin").as_str() {
                    "Top Left" => child.left_top(), "Top Center" => child.center_top(), "Top Right" => child.right_top(),
                    "Center Left" => child.left_center(), "Center Right" => child.right_center(), "Bottom Left" => child.left_bottom(),
                    "Bottom Center" => child.center_bottom(), "Bottom Right" => child.right_bottom(), _ => child.center(),
                };
                match kind.as_str() {
                    "Scale" => {
                        let f = if p.spec.contains_key("scale") || p.value == 0.0 { ws::num(p, k, "scale") } else { p.value }.abs();
                        if f > 0.001 {
                            let old = r.s;
                            r.s = old * f;
                            let scaled = r.size(c, f32::INFINITY, f32::INFINITY);
                            r.draw(c, Rect::from_min_size(origin + (child.min - origin) * f, scaled), depth + 1);
                            r.s = old;
                        }
                    }
                    "Translate" => r.draw(c, child.translate(vec2(ws::num(p, k, "dx"), ws::num(p, k, "dy")) * s), depth + 1),
                    _ => {
                        let start = painter.ctx().graphics_mut(|g| g.entry(painter.layer_id()).next_idx().0);
                        r.draw(c, child, depth + 1);
                        let angle = ws::num(p, k, "rotate").to_radians();
                        if angle != 0.0 { rotate_painted(&painter, start, origin, angle); }
                    }
                }
            } else if r.preview || !r.draw_hint(n, rect) {
                dashed_rect(&painter, rect, alt, s);
            }
        }
        // ------------------------------------------------ base elements
        Kind::RichText | Kind::Markdown | Kind::HtmlView => {
            let job = text_job(r, n, inner.width() + 0.5);
            let g = painter.layout_job(job);
            painter.galley(inner.min, g, text_col);
        }
        Kind::Chart => draw_chart(r, p, rect, &painter, text_col),
        Kind::Calendar => {
            use crate::widget_specs as ws;
            let k = Kind::Calendar;
            painter.rect_filled(rect, rr(r, p.radius), r.color(&p.fill));
            let (y0, m0, d) = calendar_month(Some(p));
            // Each kind of date in its theme style (right/strips/calendar: Day of Week, Date,
            // Selected, Today, Booked and Inactive Date Style).
            let font = |key: &str| {
                let st = r.project.theme.style(&ws::text(p, k, key));
                FontId::new(st.size.max(6.0) * s, if st.bold { bold_family() } else { FontFamily::Proportional })
            };
            const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
            let header = ws::text(p, k, "header") != "Hidden";
            // Color, Icon Colors, Header, Show Navigation, Start week on Monday, Cell Radius (right/strips/calendar).
            let icons = r.sc(p, k, "icon_color");
            let cw = rect.width() / 7.0;
            let col = r.sc(p, k, "color");
            let cell_radius = ws::num(p, k, "cell_radius");
            let week_numbers = ws::on(p, k, "week_numbers");
            let classic = ws::text(p, k, "style") == "Classic";
            // Selection: the chosen day; a Date Range runs from it to the second day tapped.
            let sel = rt.sel.map(|x| x as u32).unwrap_or(d);
            let range_end = (ws::text(p, k, "selection") == "Date Range").then(|| rt.num.map(|x| x as u32)).flatten().filter(|e| *e > sel);
            let mut top = rect.top();
            // Months Shown: each month under the one before, the first with the navigation.
            for mi in 0..calendar_months(p) {
                let (y, m) = month_after(y0, m0, mi);
                let block = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), month_height(p, s, y, m)));
                top = block.bottom();
                if header {
                    // WidgetsTest capture: the month centred 18 dp down, a chevron at each end.
                    let title = r.project.theme.style(&ws::text(p, k, "title_style"));
                    painter.text(pos2(block.center().x, block.top() + 18.0 * s), Align2::CENTER_CENTER, format!("{} {}", MONTHS[(m - 1) as usize], y), FontId::new((title.size + 2.0).max(10.0) * s, FontFamily::Proportional), text_col);
                    if mi == 0 && ws::on(p, k, "nav") {
                        painter.text(pos2(block.left() + 12.0 * s, block.top() + 18.0 * s), Align2::CENTER_CENTER, crate::render::icon_glyph("chevron_left"), crate::nav_icons::font(20.0 * s), icons);
                        painter.text(pos2(block.right() - 12.0 * s, block.top() + 18.0 * s), Align2::CENTER_CENTER, crate::render::icon_glyph("chevron_right"), crate::nav_icons::font(20.0 * s), icons);
                    }
                }
                // WidgetsTest capture: "Su Mo Tu…" in the date colour, 63 dp down.
                let days = if ws::on(p, k, "monday") { ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] } else { ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] };
                let dow_y = block.top() + if header { 63.0 } else { 14.0 } * s;
                for (i, wd) in days.iter().enumerate() {
                    painter.text(pos2(block.left() + cw * (i as f32 + 0.5), dow_y), Align2::CENTER_CENTER, *wd, font("date_style"), text_col);
                }
                // Booked Dates (one per line, YYYY-MM-DD) of the shown month: struck through, greyed.
                let booked: Vec<u32> = ws::text(p, k, "booked").split(['\n', ',']).filter_map(|line| {
                    let mut parts = line.trim().split('-').map(|v| v.parse::<i32>().ok());
                    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
                        (Some(by), Some(bm), Some(bd)) if by == y as i32 && bm == m as i32 => Some(bd as u32),
                        _ => None,
                    }
                }).collect();
                let mut rows_seen: Vec<f32> = Vec::new();
                let days_shown = calendar_days_in(r, block, Some(p), y, m, if mi == 0 { d } else { 1 });
                // Show Outside Days: the days before and after the month, in the Inactive Date Style,
                // filling the first and last rows (and six rows with Fixed Weeks).
                if ws::on(p, k, "outside") && !ws::on(p, k, "week") {
                    if let (Some((_, first)), Some((_, last))) = (days_shown.first(), days_shown.last()) {
                        let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
                        let lead = ((first.left() - block.left()) / cw).round() as u32;
                        for i in 0..lead {
                            let cell = first.translate(vec2(-cw * (lead - i) as f32, 0.0));
                            painter.text(cell.center(), Align2::CENTER_CENTER, format!("{}", month_len(py, pm) - (lead - 1 - i)), font("inactive_style"), sub);
                        }
                        let rows = calendar_rows(p, y, m);
                        let row_of = |c: &Rect| ((c.top() - first.top()) / first.height()).round() as u32;
                        let mut cell = *last;
                        let mut next_day = 1;
                        loop {
                            cell = if cell.right() + cw / 2.0 > block.right() { Rect::from_min_size(pos2(block.left(), cell.bottom()), cell.size()) } else { cell.translate(vec2(cw, 0.0)) };
                            if row_of(&cell) >= rows || (row_of(&cell) > row_of(last) && !ws::on(p, k, "fixed")) { break; }
                            painter.text(cell.center(), Align2::CENTER_CENTER, format!("{next_day}"), font("inactive_style"), sub);
                            next_day += 1;
                        }
                    }
                }
                let today_d = { let t = today(); if (t.0, t.1) == (y, m) { Some(t.2) } else { None } };
                // A range's band: one strip per week row, from the first day's middle to the last's.
                if let (0, Some(end)) = (mi, range_end) {
                    let mut rows: Vec<(f32, f32, f32, f32)> = vec![];
                    for (day, cell) in days_shown.iter().filter(|(day, _)| *day >= sel && *day <= end) {
                        let left = if *day == sel { cell.center().x } else { cell.left() };
                        let right = if *day == end { cell.center().x } else { cell.right() };
                        match rows.iter_mut().find(|r| (r.0 - cell.center().y).abs() < 1.0) {
                            Some(r) => { r.1 = r.1.min(left); r.2 = r.2.max(right); }
                            None => rows.push((cell.center().y, left, right, cell.width().min(cell.height()) - 6.0 * s)),
                        }
                    }
                    for (cy, left, right, side) in rows {
                        if right > left { painter.rect_filled(Rect::from_min_max(pos2(left, cy - side / 2.0), pos2(right, cy + side / 2.0)), CornerRadius::ZERO, col.gamma_multiply(0.25)); }
                    }
                }
                for (day, cell) in days_shown {
                    // The chosen day (and a range's last) belong to the first month shown.
                    let on = mi == 0 && (day == sel || range_end == Some(day));
                    let inside = mi == 0 && range_end.is_some_and(|e| day > sel && day < e);
                    let side = cell.width().min(cell.height()) - 6.0 * s;
                    // Classic (FlutterFlowCalendar over table_calendar): round marks, today in a lighter
                    // one; Modern: a square with the Cell Radius.
                    if classic {
                        if on { painter.circle_filled(cell.center(), side / 2.0, col); }
                        else if today_d == Some(day) && !inside { painter.circle_filled(cell.center(), side / 2.0, col.gamma_multiply(0.45)); }
                    } else if on && rt.sel.is_some() {
                        painter.rect_filled(Rect::from_center_size(cell.center(), Vec2::splat(side)), rr(r, cell_radius.min(side / s / 2.0)), col);
                    } else if on || (today_d == Some(day) && !inside) {
                        // Today, nothing picked yet: Color at a fifth over the page, its date dark
                        // (WidgetsTest capture: #DCD9FB under "16", 38 dp square).
                        let side = cell.width().min(cell.height()) - 2.0 * s;
                        painter.rect_filled(Rect::from_center_size(cell.center(), Vec2::splat(side)), rr(r, cell_radius.min(side / s / 2.0)), col.gamma_multiply(0.2));
                    }
                    let is_booked = booked.contains(&day);
                    let colour = if on && rt.sel.is_some() { Color32::WHITE } else if is_booked { sub } else { text_col };
                    let style = if on { "selected_style" } else if is_booked { "booked_style" } else if today_d == Some(day) { "today_style" } else { "date_style" };
                    let g = painter.layout_no_wrap(format!("{day}"), font(style), colour);
                    let at = cell.center() - g.size() / 2.0;
                    if is_booked { painter.line_segment([pos2(at.x - 1.0, cell.center().y), pos2(at.x + g.size().x + 1.0, cell.center().y)], Stroke::new(1.0, colour)); }
                    painter.galley(at, g, colour);
                    // Show Week Numbers: the ISO week of each row, at the left edge.
                    if week_numbers && !rows_seen.iter().any(|yy| (yy - cell.center().y).abs() < 1.0) {
                        rows_seen.push(cell.center().y);
                        let col_index = ((cell.center().x - block.left()) / cw).floor() as i64;
                        let monday = day as i64 - col_index + 1;
                        painter.text(pos2(block.left() + 4.0 * s, cell.center().y), Align2::LEFT_CENTER, format!("{}", iso_week(y as i32, m, monday)), FontId::proportional(10.0 * s), sub);
                    }
                }
            }
        }
        Kind::PaginatedDataTable => draw_paginated_table(r, n, rect, depth),
        Kind::DataTable => {
            painter.rect_filled(rect, rr(r, p.radius), r.color(&p.fill));
            let cols = p.options.len().max(1);
            let cw = rect.width() / cols as f32;
            let row_h = 48.0 * s;
            for (i, c) in p.options.iter().enumerate() {
                painter.text(pos2(rect.left() + cw * i as f32 + 14.0 * s, rect.top() + row_h / 2.0), Align2::LEFT_CENTER, c, FontId::new(13.0 * s, bold_family()), sub);
            }
            for row in 0..p.columns.max(1) {
                let y = rect.top() + row_h * (row as f32 + 1.0);
                painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(1.0, alt));
                for i in 0..cols {
                    let cell = if i == 0 { format!("Row {}", row + 1) } else { format!("Value {}", i) };
                    painter.text(pos2(rect.left() + cw * i as f32 + 14.0 * s, y + row_h / 2.0), Align2::LEFT_CENTER, cell, FontId::proportional(13.5 * s), text_col);
                }
            }
        }
        Kind::Barcode => {
            // Dimensions, value, Foreground / Background colours and Show Text from the property
            // sheet (right/strips/barcode): a 2D code as a grid of modules, a 1D code as bars.
            use crate::widget_specs as ws;
            let k = Kind::Barcode;
            let col = r.sc(p, k, "fg");
            painter.rect_filled(rect, CornerRadius::ZERO, r.sc(p, k, "bg"));
            let value = ws::text(p, k, "value");
            let two_d = ws::text(p, k, "dims") != "1D Barcode";
            let show_text = !two_d && ws::on(p, k, "show_text");
            // Each Barcode Type its own pattern: the value and the type pick the modules.
            let kind_name = if two_d { ws::text(p, k, "type") } else { ws::text(p, k, "type1") };
            let mut seed: u32 = kind_name.bytes().chain(value.bytes()).fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
            let mut next = || { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); seed >> 16 };
            let module = |area: Rect, cols: usize, rows: usize, x: usize, y: usize| {
                let (cw, ch) = (area.width() / cols as f32, area.height() / rows as f32);
                painter.rect_filled(Rect::from_min_size(area.min + vec2(x as f32 * cw, y as f32 * ch), vec2(cw + 0.3, ch + 0.3)), CornerRadius::ZERO, col);
            };
            if two_d && kind_name == "PDF417" {
                // Stacked rows between a start and a stop pattern, as wide as the box.
                let area = Rect::from_center_size(rect.center(), vec2(rect.width(), rect.width().min(rect.height()) * 0.45));
                let (cols, rows) = (58, 12);
                let start_stop = [1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0];
                for y in 0..rows { for x in 0..cols {
                    let on = if x < 17 { start_stop[x] == 1 } else if x >= cols - 17 { start_stop[16 - (x - (cols - 17))] == 1 || x == cols - 1 } else { next() % 2 == 0 };
                    if on { module(area, cols, rows, x, y); }
                } }
            } else if two_d {
                let side = rect.width().min(rect.height());
                let area = Rect::from_center_size(rect.center(), Vec2::splat(side));
                let cells: usize = match kind_name.as_str() { "Data Matrix" => 18, "Aztec" => 19, _ => 25 };
                for y in 0..cells { for x in 0..cells {
                    let on = match kind_name.as_str() {
                        // Data Matrix: a solid L on the left and bottom, alternating top and right edges.
                        "Data Matrix" => if x == 0 || y == cells - 1 { true } else if y == 0 { x % 2 == 0 } else if x == cells - 1 { y % 2 == 1 } else { next() % 2 == 0 },
                        // Aztec: a bullseye of square rings in the middle.
                        "Aztec" => {
                            let c = cells / 2;
                            let ring = x.abs_diff(c).max(y.abs_diff(c));
                            if ring <= 5 { ring % 2 == 0 } else { next() % 2 == 0 }
                        }
                        // QR-Code: three finder squares in the corners.
                        _ => {
                            let finder = |a: usize, b: usize| a < 7 && b < 7;
                            if finder(x, y) || finder(cells - 1 - x, y) || finder(x, cells - 1 - y) {
                                let (fx, fy) = (if x < 7 { x } else if cells - 1 - x < 7 { cells - 1 - x } else { x }, if y < 7 { y } else { cells - 1 - y });
                                fx == 0 || fy == 0 || fx == 6 || fy == 6 || (2..=4).contains(&fx) && (2..=4).contains(&fy)
                            } else { next() % 2 == 0 }
                        }
                    };
                    if on { module(area, cells, cells, x, y); }
                } }
            } else {
                let text_h = if show_text { 18.0 * s } else { 0.0 };
                let bars = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - text_h));
                // EAN / UPC codes run their guard bars down beside the digits.
                let guards = matches!(kind_name.as_str(), "EAN-13" | "EAN-8" | "UPC-A");
                // Code 39 and ITF use narrow and wide bars only; the others four widths.
                let widths: &[f32] = if matches!(kind_name.as_str(), "Code 39" | "ITF") { &[1.0, 3.0] } else { &[1.0, 2.0, 3.0, 4.0] };
                let total = bars.width();
                let mut x = bars.left();
                let mut black = true;
                let mut index = 0;
                while x < bars.right() {
                    let w = widths[next() as usize % widths.len()] * 1.4 * s;
                    let guard = guards && (index < 3 || (x - bars.left() - total / 2.0).abs() < 4.0 * s || bars.right() - x < 8.0 * s);
                    let bottom = if guard { rect.bottom() - text_h / 2.0 } else { bars.bottom() };
                    if black { painter.rect_filled(Rect::from_min_max(pos2(x, bars.top()), pos2((x + w).min(bars.right()), bottom)), CornerRadius::ZERO, col); }
                    black = !black;
                    x += w;
                    index += 1;
                }
                if show_text { painter.text(pos2(rect.center().x, rect.bottom() - 8.0 * s), Align2::CENTER_CENTER, &value, FontId::monospace(12.0 * s), col); }
            }
        }
        Kind::LottieAnimation | Kind::RiveAnimation => {
            // FlutterFlow's canvas plays a Lottie with Auto Animate on (three captures of VocoStar's
            // onboard05 a second apart differ); the panel's "Preview Animations" (spec "preview")
            // plays it too. Animation Type Once stops after one run.
            let auto = crate::widget_specs::on(p, n.kind, "auto");
            let playing = auto || crate::widget_specs::on(p, Kind::RiveAnimation, "preview");
            let once = crate::widget_specs::text(p, n.kind, "type") == "Once";
            let run = r.time - if r.preview { r.anim_t0 } else { 0.0 };
            // The file's own frames when it can be read; nothing in its place otherwise (no
            // drawing of our own: the file is what the canvas shows).
            let path = crate::widget_specs::text(p, n.kind, "path");
            if let Some(anim) = (n.kind == Kind::LottieAnimation).then(|| crate::lottie::load(painter.ctx(), &path)).flatten() {
                let length = ((anim.op - anim.ip) / anim.fr.max(1.0)) as f64;
                let t = if !playing { 0.0 } else if once { run.min(length - 1e-3) } else { run };
                if playing && !(once && run >= length) { painter.ctx().request_repaint(); }
                crate::lottie::paint(&painter, &anim, rect, t, &crate::widget_specs::text(p, n.kind, "fit"));
            }
        }
        Kind::MediaDisplay => {
            use crate::widget_specs as ws;
            let k = Kind::MediaDisplay;
            // The sheet's Border Radius (8 until set, as the export), Media Path and UI Builder View (Image or Video) once set.
            let radius = ws::num(p, k, "radius");
            let path = if p.spec.contains_key("path") { ws::text(p, k, "path") } else { p.label.clone() };
            let seed = if p.spec.contains_key("path") { path.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)) } else { p.image_seed };
            let video = if p.spec.contains_key("view") { ws::text(p, k, "view") == "Video" } else { path.ends_with(".mp4") };
            let hue = (seed.wrapping_mul(2654435761) >> 8) % 360;
            if video {
                painter.rect_filled(rect, rr(r, radius), Color32::from_rgb(0x12, 0x14, 0x18));
                // Auto Play (and Loop Video) in a preview.
                let playing = r.preview && rt.on.unwrap_or(ws::on(p, k, "autoplay"));
                let played = (r.time - r.anim_t0) * 0.05;
                let prog = if !playing { 0.0 } else if ws::on(p, k, "loop") { (played % 1.0) as f32 } else { played.min(1.0) as f32 };
                if playing { painter.ctx().request_repaint(); } else { play_button(r, rect.center(), 22.0, Color32::from_white_alpha(50)); }
                if ws::on(p, k, "controls") { video_controls(r, rect, playing, prog, ws::on(p, k, "speed"), ws::on(p, k, "fullscreen"), primary); }
            } else if !path.trim().is_empty() {
                // The photo itself (WidgetsTest capture: a picsum photo, 300 x 300).
                let _ = hue;
                // Its Box Fit (Cover until set), as the export.
                use crate::model::ImageFit as Fit;
                let fit_name = crate::codegen::fit_dart(&ws::text(p, k, "fit"));
                let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
                crate::media::paint_on_canvas(&painter, r.rt.resolve(&path).trim(), rect, fit, radius * s);
            }
        }
        // FFChildSlotClass.internalBuild (0xb64fb0): in an instance, what fills the slot;
        // otherwise a dotted box (radius 4) reading "Child Widget".
        Kind::ChildSlot => match r.slots.iter().find(|(name, _)| *name == p.label).map(|(_, slot)| slot.clone()) {
            Some(slot) if !slot.children.is_empty() => r.draw(&slot, rect, depth + 1),
            Some(slot) => {
                r.draw(&slot, rect, depth + 1);
            }
            None => {
                let col = r.tc("Secondary Text");
                dashed_rect(&painter, rect, col, s);
                painter.text(rect.center(), Align2::CENTER_CENTER, "Child Widget", FontId::proportional(13.0 * s), col);
            }
        },
        Kind::DataTableHeader => {
            if let Some(c) = n.children.first() {
                let sz = r.size(c, rect.width(), rect.height());
                r.draw(c, Rect::from_min_size(rect.min, sz), depth + 1);
            }
        }
        // FFPlaceholderWidgetClass.internalBuild (0xb86440): the child, or a dotted box
        // with its label (placeholderLabel 0xbf969c).
        Kind::PlaceholderWidget => match n.children.first() {
            Some(c) => {
                let sz = r.size(c, rect.width(), rect.height());
                r.draw(c, Rect::from_min_size(rect.min, sz), depth + 1);
            }
            None => {
                let col = r.color(&p.color);
                dashed_rect(&painter, rect, col, s);
                painter.text(rect.center(), Align2::CENTER_CENTER, "Placeholder", FontId::proportional(13.0 * s), col);
            }
        },
        // The actions pane takes 0.25 of the width per action (ListTileCodeGen 0x45ab84:
        // extentRatio = actions × 0.25); in the preview a tap slides the tile open.
        Kind::SlidableListTile => {
            let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
            let pane_w = (rect.width() * 0.25 * actions.len() as f32).min(rect.width());
            // How far the tile is slid open: the pane's width when open, following a drag in
            // progress (`num`, in unscaled points) in the preview.
            // In the editor, "Open Slidable" (round14/slidable) shows the tile slid open.
            let editor_open = !r.preview && r.painter.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(("slidable-open", n.id)))).unwrap_or(false);
            let offset = if r.preview && !actions.is_empty() {
                let base = if rt.on.unwrap_or(false) { pane_w } else { 0.0 };
                (base - rt.num.unwrap_or(0.0) * s).clamp(0.0, pane_w)
            } else if editor_open {
                pane_w
            } else {
                0.0
            };
            if offset > 0.0 {
                // ScrollMotion: the actions move in with the tile, from its right edge.
                let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
                let each = pane_w / actions.len() as f32;
                for (i, a) in actions.iter().enumerate() {
                    let act = Rect::from_min_size(pos2(rect.right() - offset + each * i as f32, rect.top()), vec2(each, rect.height()));
                    painter.rect_filled(act, rr(r, 0.0), r.color(&a.props.color));
                    let has_label = !a.props.text.is_empty();
                    let icon_y = if has_label { act.center().y - 9.0 * s } else { act.center().y };
                    if !a.props.icon.is_empty() {
                        painter.text(pos2(act.center().x, icon_y), Align2::CENTER_CENTER, icon_glyph(&a.props.icon), crate::nav_icons::font(20.0 * s), Color32::WHITE);
                    }
                    if has_label {
                        painter.text(pos2(act.center().x, act.center().y + 12.0 * s), Align2::CENTER_CENTER, r.resolve(&a.props.text), FontId::proportional(12.0 * s), Color32::WHITE);
                    }
                }
            }
            let tile = rect.translate(vec2(-offset, 0.0));
            painter.rect_filled(tile, rr(r, p.radius), r.color(&p.fill));
            // The ListTile's looks (crate::widgets::list_tile): theme style, size and colour.
            let (title, subtitle) = (&p.list_tile.title, &p.list_tile.subtitle);
            let (title_font, _) = r.font(&title.style, title.size, false);
            let (subtitle_font, _) = r.font(&subtitle.style, subtitle.size, false);
            let title_col = r.text_color(&title.color, &title.style);
            let subtitle_col = r.text_color(&subtitle.color, &subtitle.style);
            if p.label.is_empty() {
                painter.text(tile.left_center() + vec2(16.0 * s, 0.0), Align2::LEFT_CENTER, r.resolve(&p.text), title_font, title_col);
            } else {
                painter.text(tile.left_center() + vec2(16.0 * s, -1.0 * s), Align2::LEFT_BOTTOM, r.resolve(&p.text), title_font, title_col);
                painter.text(tile.left_center() + vec2(16.0 * s, 3.0 * s), Align2::LEFT_TOP, r.resolve(&p.label), subtitle_font, subtitle_col);
            }
            if !p.icon.is_empty() {
                painter.text(tile.right_center() - vec2(28.0 * s, 0.0), Align2::CENTER_CENTER, icon_glyph(&p.icon), crate::icon_picker::font(&p.icon, 18.0 * s), subtitle_col);
            }
        }
        // An action has no box of its own: it shows in its tile's pane.
        Kind::SlidableActionWidget => {}
        // ------------------------------------------------ form elements
        Kind::CheckboxGroup => {
            // Checked / Check Border / Check colours, Border Radius, the checked and unchecked label
            // looks and Disable from the property sheet (right/strips/checkboxgroup).
            use crate::widget_specs as ws;
            let k = Kind::CheckboxGroup;
            let checked = r.sc(p, k, "checked");
            let border = r.sc(p, k, "border");
            let check = r.sc(p, k, "check");
            let radius = ws::num(p, k, "radius");
            let dim = if ws::on(p, k, "disabled") { 0.45 } else { 1.0 };
            let checked_font = FontId::proportional(if p.font_size > 0.0 { p.font_size } else { 14.0 } * s);
            let checked_col = if p.color == crate::model::ColorRef::None { text_col } else { r.color(&p.color) };
            let un_style = ws::text(p, k, "unchecked.style");
            let un_px = ws::opt(p, k, "unchecked.size").unwrap_or(r.project.theme.style(&un_style).size);
            let un_col = match ws::color(p, k, "unchecked.color") { crate::model::ColorRef::None => text_col, c => r.color(&c) };
            // The options Initially Selected (one per line) until some are ticked.
            let initial = ws::text(p, k, "initial");
            let initial: Vec<&str> = initial.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            for (i, o) in p.options.iter().enumerate() {
                let cy = rect.top() + (i as f32 + 0.5) * 36.0 * s;
                let on = rt.multi.contains(&i) || (rt.multi.is_empty() && initial.contains(&o.trim()));
                let b = Rect::from_center_size(pos2(rect.left() + 11.0 * s, cy), Vec2::splat(20.0 * s));
                if on {
                    painter.rect_filled(b, rr(r, radius), checked.gamma_multiply(dim));
                    painter.text(b.center(), Align2::CENTER_CENTER, "✔", FontId::proportional(13.0 * s), check.gamma_multiply(dim));
                } else {
                    painter.rect_stroke(b, rr(r, radius), Stroke::new(2.0 * s, border.gamma_multiply(dim)), StrokeKind::Inside);
                }
                let (font, col) = if on { (checked_font.clone(), checked_col) } else { (FontId::proportional(un_px * s), un_col) };
                painter.text(pos2(rect.left() + 30.0 * s, cy), Align2::LEFT_CENTER, o, font, col.gamma_multiply(dim));
            }
        }
        // ClipRect(Signature(backgroundColor: …)): a square box of the background colour (widgets::signature).
        Kind::Signature => crate::widgets::signature::paint(r, n, 0, rect),
        // The form the original's builder shows (WidgetsTest capture, 412 x 138): Card number across,
        // Exp. Date and CVV side by side 16 apart, 48 high, each label on its field's top edge,
        // the sample values 4242… (obscured), 12/34 and 123. No card artwork.
        Kind::CreditCardForm => {
            use crate::widget_specs as ws;
            let k = Kind::CreditCardForm;
            let radius = ws::num(p, k, "radius");
            let bw = ws::num(p, k, "border_w") * s;
            let border = match ws::color(p, k, "border") { crate::model::ColorRef::None => Color32::TRANSPARENT, c => r.color(&c) };
            let fill = if ws::on(p, k, "filled") { r.sc(p, k, "fill") } else { Color32::WHITE };
            let field_h = 48.0 * s;
            let ink = text_col;
            let number = if ws::on(p, k, "obscure_number") { "•".repeat(19) } else { "4242 4242 4242 4242".into() };
            let cvv = if ws::on(p, k, "obscure_cvv") { "•••".to_string() } else { "123".into() };
            let half = (rect.width() - 16.0 * s) / 2.0;
            let fields = [
                (Rect::from_min_size(rect.min + vec2(0.0, 12.0 * s), vec2(rect.width(), field_h)), "Card number", number),
                (Rect::from_min_size(rect.min + vec2(0.0, 81.0 * s), vec2(half, field_h)), "Exp. Date", "12/34".to_string()),
                (Rect::from_min_size(rect.min + vec2(half + 16.0 * s, 81.0 * s), vec2(half, field_h)), "CVV", cvv),
            ];
            for (fr, label, value) in fields {
                painter.rect_filled(fr, rr(r, radius), fill);
                if bw > 0.0 { painter.rect_stroke(fr, rr(r, radius), Stroke::new(bw, border), StrokeKind::Inside); }
                painter.text(pos2(fr.left() + 10.0 * s, fr.top()), Align2::LEFT_CENTER, label, FontId::proportional(12.0 * s), ink);
                painter.text(pos2(fr.left() + 10.0 * s, fr.center().y + 2.0 * s), Align2::LEFT_CENTER, value, FontId::proportional(16.0 * s), ink);
            }
        }
        Kind::LanguageSelector => {
            // Background, Border Radius and Border Color from the property sheet (right/strips/languageselector).
            let radius = crate::widget_specs::num(p, n.kind, "radius");
            painter.rect_filled(rect, rr(r, radius), r.sc(p, n.kind, "background"));
            painter.rect_stroke(rect, rr(r, radius), Stroke::new(2.0 * s, r.sc(p, n.kind, "border")), StrokeKind::Inside);
            // The app's language (the one chosen in the preview), named as the exported selector names it
            // (ffLanguageName: « English », « français »).
            let codes = crate::localization::codes(r.project);
            let current = crate::settings::get(r.project, "lang.preview", codes.first().map(String::as_str).unwrap_or("en"));
            let code = rt.sel.and_then(|i| codes.get(i).cloned()).unwrap_or(current);
            let lang = crate::widgets::language_selector::language_name(&code);
            // WidgetsTest capture: the language's name at 12 dp from the start, a down chevron at the end. With Hide
            // Flags off, the flag's room and the gap before the name, as the app: a mark with the country's letters
            // stands for the flag emoji (egui draws no colour emoji), a blank one for a language's picture.
            let mut x = rect.left() + 12.0 * s;
            if !crate::widget_specs::on(p, n.kind, "hide_flags") {
                if let Some(country) = crate::widgets::language_selector::language_flag(&code) {
                    let size = crate::widget_specs::num(p, n.kind, "flag").max(1.0) * s;
                    let mark = Rect::from_min_size(pos2(x, rect.center().y - size * 0.375), vec2(size, size * 0.75));
                    painter.rect_filled(mark, rr(r, 2.0), Color32::from_gray(0xD9));
                    painter.text(mark.center(), Align2::CENTER_CENTER, country.to_uppercase(), FontId::proportional(size * 0.4), Color32::from_gray(0x3C));
                    x += size + crate::widget_specs::opt(p, n.kind, "gap").unwrap_or(8.0) * s;
                }
            }
            painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, lang, FontId::proportional(14.0 * s), text_col);
            let icon = match crate::widget_specs::color(p, n.kind, "icon") { crate::model::ColorRef::None => text_col, c => r.color(&c) };
            painter.text(rect.right_center() - vec2(24.0 * s, 0.0), Align2::CENTER_CENTER, crate::render::icon_glyph("keyboard_arrow_down"), crate::nav_icons::font(22.0 * s), icon);
        }
        Kind::PlacePicker => {
            // Fill, Border Color / Width / Radius and the icon from the property sheet (right/strips/placepicker).
            use crate::widget_specs as ws;
            let k = Kind::PlacePicker;
            let radius = ws::num(p, k, "radius");
            elevation_shadow(r, rect, radius, ws::num(p, k, "elevation"));
            painter.rect_filled(rect, rr(r, radius), r.sc(p, k, "fill"));
            let bw = ws::num(p, k, "border_w");
            if bw > 0.0 { painter.rect_stroke(rect, rr(r, radius), Stroke::new(bw * s, r.sc(p, k, "border")), StrokeKind::Inside); }
            let label = if rt.text.is_empty() { p.text.clone() } else { rt.text.clone() };
            let font = FontId::new(if p.font_size > 0.0 { p.font_size } else { 15.0 } * s, bold_family());
            let tw = painter.layout_no_wrap(label.clone(), font.clone(), Color32::WHITE).size().x;
            let icon = ws::text(p, k, "icon");
            let isz = ws::num(p, k, "icon_size").max(6.0) * s;
            let left = rect.center().x - (tw + isz + 6.0 * s) / 2.0;
            painter.text(pos2(left + isz / 2.0, rect.center().y), Align2::CENTER_CENTER, crate::render::icon_glyph(&icon), crate::icon_picker::font(&icon, isz), r.sc(p, k, "icon_color"));
            let tc = if p.color == crate::model::ColorRef::None { Color32::WHITE } else { r.color(&p.color) };
            painter.text(pos2(left + isz + 6.0 * s, rect.center().y), Align2::LEFT_CENTER, label, font, tc);
        }
        // ------------------------------------------------ media and maps
        // The original's builder can't play YouTube on macOS: a white 16:9 box (WidgetsTest capture).
        Kind::YoutubePlayer if !r.preview => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
        }
        // The video itself (its first frame on the canvas, playing in a preview) under the
        // original's player controls (Chewie's desktop controls, WidgetsTest capture).
        Kind::VideoPlayer if matches!(crate::video::poster(painter.ctx(), &video_source(p)), crate::video::State::Ready(_)) => {
            use crate::widget_specs as ws;
            let k = Kind::VideoPlayer;
            let crate::video::State::Ready(poster) = crate::video::poster(painter.ctx(), &video_source(p)) else { return };
            let auto = ws::on(p, k, "autoplay");
            let playing = rt.on.unwrap_or(auto) && r.preview;
            let looping = ws::on(p, k, "loop");
            painter.rect_filled(rect, rr(r, p.radius), Color32::BLACK);
            let (texture, played) = if playing {
                crate::video::playing_frame(painter.ctx(), n.id, &video_source(p), looping, &poster).unwrap_or((poster.texture.clone(), 0.0))
            } else { (poster.texture.clone(), 0.0) };
            // Fitted inside the box (BoxFit.contain on black), as the player shows it.
            let ratio = poster.size[0] as f32 / poster.size[1].max(1) as f32;
            let fit = if rect.width() / rect.height().max(1.0) > ratio { vec2(rect.height() * ratio, rect.height()) } else { vec2(rect.width(), rect.width() / ratio) };
            let pic = Rect::from_center_size(rect.center(), fit);
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).image(texture.id(), pic, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            if ws::on(p, k, "controls") && !playing {
                // Paused: the picture dimmed, a play button in the middle, the bar and row below.
                painter.rect_filled(rect, rr(r, p.radius), Color32::from_black_alpha(70));
                painter.circle_filled(rect.center(), 27.0 * s, Color32::from_black_alpha(120));
                painter.text(rect.center(), Align2::CENTER_CENTER, crate::render::icon_glyph("play_arrow"), crate::nav_icons::font(30.0 * s), Color32::WHITE);
            }
            if ws::on(p, k, "controls") {
                let white = Color32::WHITE;
                let bar_y = rect.bottom() - 58.0 * s;
                let (l, rgt) = (rect.left() + 12.0 * s, rect.right() - 12.0 * s);
                let track = Rect::from_min_max(pos2(l, bar_y - 5.0 * s), pos2(rgt, bar_y + 5.0 * s));
                painter.rect_filled(track, CornerRadius::same((5.0 * s) as u8), Color32::from_white_alpha(90));
                let progress = if poster.duration > 0.0 { (played / poster.duration).clamp(0.0, 1.0) } else { 0.0 };
                let knob = pos2(l + 6.0 * s + (rgt - l - 12.0 * s) * progress, bar_y);
                painter.circle_filled(knob, 6.0 * s, Color32::from_rgb(0x42, 0x8E, 0xF4));
                let row_y = rect.bottom() - 28.0 * s;
                let icon = |x: f32, name: &str, size: f32| { painter.text(pos2(x, row_y), Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::nav_icons::font(size * s), white); };
                icon(rect.left() + 31.0 * s, if playing { "pause" } else { "play_arrow" }, 24.0);
                icon(rect.left() + 70.0 * s, "volume_off", 22.0);
                painter.text(pos2(rect.left() + 97.0 * s, row_y), Align2::LEFT_CENTER, format!("{} / {}", crate::video::clock(played), crate::video::clock(poster.duration)), FontId::proportional(14.0 * s), white);
                icon(rect.right() - 18.0 * s, "settings", 22.0);
            }
            if playing { painter.ctx().request_repaint(); }
        }
        Kind::VideoPlayer | Kind::MuxBroadcast | Kind::YoutubePlayer => {
            use crate::widget_specs as ws;
            let k = n.kind;
            // While the video is read, or without ffmpeg, or for a stream that won't open: the
            // player's dark box (no picture of our own).
            if k == Kind::VideoPlayer { let _ = crate::video::poster(painter.ctx(), &video_source(p)); }
            painter.rect_filled(rect, rr(r, p.radius), Color32::from_rgb(0x12, 0x14, 0x18));
            // Auto Play starts it in a preview; without Loop Video it stops at the end.
            let auto = k == Kind::VideoPlayer && ws::on(p, k, "autoplay");
            let playing = rt.on.unwrap_or(auto) && r.preview;
            let looping = k != Kind::VideoPlayer || ws::on(p, k, "loop");
            let played = (r.time - r.anim_t0) * 0.05;
            let prog = if !playing { 0.0 } else if looping { (played % 1.0) as f32 } else { played.min(1.0) as f32 };
            if playing && prog < 1.0 { painter.ctx().request_repaint(); }
            if n.kind == Kind::YoutubePlayer {
                let b = Rect::from_center_size(rect.center(), vec2(64.0 * s, 44.0 * s));
                painter.rect_filled(b, rr(r, 12.0), Color32::from_rgb(0xE6, 0x2B, 0x1E));
                let t = 11.0 * s;
                let c = b.center();
                painter.add(Shape::convex_polygon(vec![c + vec2(-t * 0.6, -t), c + vec2(t, 0.0), c + vec2(-t * 0.6, t)], Color32::WHITE, Stroke::NONE));
                // Show Controls: YouTube's bar with Mute Video's muted speaker and the full screen button.
                if ws::on(p, k, "controls") {
                    let bar_y = rect.bottom() - 14.0 * s;
                    painter.line_segment([pos2(rect.left() + 12.0 * s, bar_y - 12.0 * s), pos2(rect.right() - 12.0 * s, bar_y - 12.0 * s)], Stroke::new(3.0 * s, Color32::from_white_alpha(60)));
                    painter.line_segment([pos2(rect.left() + 12.0 * s, bar_y - 12.0 * s), pos2(rect.left() + 12.0 * s + (rect.width() - 24.0 * s) * prog, bar_y - 12.0 * s)], Stroke::new(3.0 * s, Color32::from_rgb(0xE6, 0x2B, 0x1E)));
                    let white = Color32::from_white_alpha(230);
                    painter.text(pos2(rect.left() + 20.0 * s, bar_y), Align2::CENTER_CENTER, "▶", FontId::proportional(11.0 * s), white);
                    let speaker = if ws::on(p, k, "mute") { "volume_off" } else { "volume_up" };
                    painter.text(pos2(rect.left() + 42.0 * s, bar_y), Align2::CENTER_CENTER, crate::render::icon_glyph(speaker), crate::icon_picker::font(speaker, 14.0 * s), white);
                    if ws::on(p, k, "fullscreen") { painter.text(pos2(rect.right() - 20.0 * s, bar_y), Align2::CENTER_CENTER, "⛶", FontId::proportional(13.0 * s), white); }
                }
            } else {
                if !playing { play_button(r, rect.center(), 26.0, Color32::from_white_alpha(50)); }
                // Show Controls (on by default), with the speed menu and full screen buttons it allows.
                if k == Kind::MuxBroadcast || ws::on(p, k, "controls") {
                    let (speed, full) = if k == Kind::VideoPlayer { (ws::on(p, k, "speed"), ws::on(p, k, "fullscreen")) } else { (false, true) };
                    video_controls(r, rect, playing, prog, speed, full, primary);
                }
            }
            if n.kind == Kind::MuxBroadcast {
                let badge = Rect::from_min_size(rect.min + vec2(12.0 * s, 12.0 * s), vec2(62.0 * s, 24.0 * s));
                painter.rect_filled(badge, rr(r, 6.0), Color32::from_rgb(0xE5, 0x39, 0x35));
                painter.text(badge.center(), Align2::CENTER_CENTER, if playing { "● LIVE" } else { "● Ready" }, FontId::new(11.0 * s, bold_family()), Color32::WHITE);
            }
        }
        Kind::AudioPlayer => {
            // The panel's Fill / Playback Button / Active / Inactive Track colours and title.
            let spec = |key: &str| r.color(&crate::widget_specs::color(p, Kind::AudioPlayer, key));
            let (button, active, inactive) = (spec("button"), spec("active"), spec("inactive"));
            elevation_shadow(r, rect, p.radius, crate::widget_specs::num(p, Kind::AudioPlayer, "elevation"));
            painter.rect_filled(rect, rr(r, p.radius), spec("fill"));
            let playing = rt.on.unwrap_or(false) && r.preview;
            let c = rect.left_center() + vec2(36.0 * s, 0.0);
            r.painter.circle_filled(c, 22.0 * s, button);
            if playing {
                painter.text(c, Align2::CENTER_CENTER, "❚❚", FontId::proportional(14.0 * s), Color32::WHITE);
            } else {
                play_button(r, c, 22.0, button);
            }
            let title = crate::widget_specs::text(p, Kind::AudioPlayer, "title");
            let title = if title.trim().is_empty() { p.text.clone() } else { title };
            let title_col = if p.color == ColorRef::None { text_col } else { r.color(&p.color) };
            painter.text(rect.left_top() + vec2(72.0 * s, 24.0 * s), Align2::LEFT_CENTER, &title, FontId::new(15.0 * s, bold_family()), title_col);
            let prog = if playing { ((r.time * 0.03) % 1.0) as f32 } else { 0.0 };
            let l = rect.left() + 72.0 * s;
            let rgt = rect.right() - 16.0 * s;
            let y = rect.top() + 50.0 * s;
            painter.line_segment([pos2(l, y), pos2(rgt, y)], Stroke::new(4.0 * s, inactive));
            painter.line_segment([pos2(l, y), pos2(l + (rgt - l) * prog, y)], Stroke::new(4.0 * s, active));
            // Playback Duration Text Style (theme style, size, colour).
            let (dfont, dcol) = r.spec_text_look(p, Kind::AudioPlayer, "duration", true, 11.0, sub);
            painter.text(pos2(l, y + 16.0 * s), Align2::LEFT_CENTER, format!("0:{:02}", (prog * 60.0) as u32), dfont.clone(), dcol);
            painter.text(pos2(rgt, y + 16.0 * s), Align2::RIGHT_CENTER, "1:00", dfont, dcol);
        }
        // The original's builder draws no page: a "WebView Placeholder" box at the top left, in
        // Primary with its diagonals (VocoStar PrivacyPolicy and TermsOfUse captures, 2026-11-15).
        Kind::WebView if !r.preview => {
            let primary = BUILDER_PLACEHOLDER_BLUE;
            let g = painter.layout_no_wrap("WebView Placeholder".into(), FontId::proportional(14.0 * s), primary);
            let b = Rect::from_min_size(rect.min, g.size() + vec2(24.0 * s, 24.0 * s)).intersect(rect);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            clip.line_segment([b.left_top(), b.right_bottom()], Stroke::new(1.5 * s, primary));
            clip.line_segment([b.right_top(), b.left_bottom()], Stroke::new(1.5 * s, primary));
            clip.rect_filled(Rect::from_center_size(b.center(), g.size() + vec2(4.0 * s, 0.0)), CornerRadius::ZERO, r.tc("Primary Background"));
            clip.rect_stroke(b, CornerRadius::ZERO, Stroke::new(2.0 * s, primary), StrokeKind::Inside);
            clip.galley(b.center() - g.size() / 2.0, g, primary);
        }
        Kind::WebView => {
            painter.rect_filled(rect, rr(r, 8.0), card_bg);
            let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 40.0 * s));
            painter.rect_filled(bar, rr(r, 8.0), r.tc("Primary Background"));
            let url = Rect::from_min_max(bar.min + vec2(40.0 * s, 8.0 * s), bar.max - vec2(12.0 * s, 8.0 * s));
            painter.rect_filled(url, rr(r, 12.0), card_bg);
            use crate::widget_specs as ws;
            let k = Kind::WebView;
            // Load content from HTML: its text shown (tags left out); else the Webview URL once set.
            let html = ws::on(p, k, "html_on");
            let address = if html { "about:blank".to_string() } else if p.spec.contains_key("url") { ws::text(p, k, "url") } else { p.label.clone() };
            painter.text(url.left_center() + vec2(10.0 * s, 0.0), Align2::LEFT_CENTER, format!("🔒 {address}"), FontId::proportional(12.0 * s), sub);
            painter.text(bar.left_center() + vec2(18.0 * s, 0.0), Align2::CENTER_CENTER, "⟳", FontId::proportional(14.0 * s), sub);
            let body = Rect::from_min_max(pos2(rect.left(), bar.bottom()), rect.max).shrink(16.0 * s);
            if html {
                let mut text = String::new();
                let mut in_tag = false;
                for c in ws::text(p, k, "html").chars() {
                    match c { '<' => { in_tag = true; text.push(' '); } '>' => in_tag = false, _ if !in_tag => text.push(c), _ => {} }
                }
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                let g = painter.layout(text, FontId::proportional(14.0 * s), text_col, body.width());
                painter.with_clip_rect(body.intersect(painter.clip_rect())).galley(body.min, g, text_col);
            } else {
                skeleton(&painter, body, alt, s);
            }
        }
        // The original renders the document; the editor has no PDF engine: the page (A4, fitted to
        // the height as the capture shows it), blank rather than with lines of its own.
        Kind::PdfViewer if !r.preview => {
            let page = Rect::from_center_size(rect.center(), vec2(rect.height() / 1.414, rect.height()));
            painter.rect_filled(page.intersect(rect), CornerRadius::ZERO, Color32::WHITE);
        }
        Kind::PdfViewer => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_gray(0x52));
            let page = Rect::from_center_size(rect.center(), vec2(rect.width() * 0.7, rect.height() * 0.86));
            // Horizontal Scroll: pages side by side, the next one showing at the right edge.
            let horizontal = crate::widget_specs::on(p, Kind::PdfViewer, "horizontal");
            let page = if horizontal { page.translate(vec2(-rect.width() * 0.12, 0.0)) } else { page };
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            for i in 0..if horizontal { 2 } else { 1 } {
                let at = page.translate(vec2((page.width() + 12.0 * s) * i as f32, 0.0));
                clip.rect_filled(at, CornerRadius::ZERO, Color32::WHITE);
                skeleton(&clip, at.shrink(14.0 * s), Color32::from_gray(210), s);
            }
            let tag = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 14.0 * s), vec2(50.0 * s, 18.0 * s));
            painter.rect_filled(tag, rr(r, 9.0), Color32::from_black_alpha(140));
            painter.text(tag.center(), Align2::CENTER_CENTER, format!("{} / 3", rt.sel.unwrap_or(0) + 1), FontId::proportional(11.0 * s), Color32::WHITE);
        }
        // The original's builder on macOS draws no map: the plugin's message (Google Map) or the
        // static map's missing-key message, as the WidgetsTest captures show them.
        Kind::GoogleMap if !r.preview => {
            let g = painter.layout("TargetPlatform.macOS is not yet supported by the maps plugin".into(), FontId::proportional(14.0 * s), Color32::from_gray(0x14), rect.width());
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(rect.min, g, Color32::from_gray(0x14));
        }
        Kind::StaticMap if !r.preview && crate::widget_specs::text(p, Kind::StaticMap, "key").trim().is_empty() => {
            let mut job = egui::text::LayoutJob::simple("Please\nenter\na valid\nAPI Key".into(), FontId::proportional(14.0 * s), Color32::from_gray(0x14), f32::INFINITY);
            job.halign = egui::Align::Center;
            let g = painter.layout_job(job);
            painter.galley(pos2(rect.center().x, rect.center().y - g.size().y / 2.0), g, Color32::from_gray(0x14));
        }
        Kind::GoogleMap | Kind::StaticMap => {
            use crate::widget_specs as ws;
            let k = n.kind;
            let google = k == Kind::GoogleMap;
            // The tiles' colours: Google's Map Type and Map Style (the styles of mapstyle.withgoogle.com),
            // or the Mapbox style of a static map. (land, park, water, road, main road)
            let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
            let style = if google {
                match ws::text(p, k, "map_type").as_str() {
                    "Satellite" | "Hybrid" => "Satellite".to_string(),
                    "Terrain" => "Terrain".to_string(),
                    _ => ws::text(p, k, "map_style"),
                }
            } else { ws::text(p, k, "style") };
            let [land, park, water, road, main] = match style.as_str() {
                "Silver" => [0xf5f5f5, 0xe5e5e5, 0xc9c9c9, 0xffffff, 0xdadada],
                "Retro" => [0xebe3cd, 0xa5b076, 0xb9d3c2, 0xf5f1e6, 0xf8c967],
                "Dark" => if google { [0x212121, 0x181818, 0x000000, 0x2c2c2c, 0x3c3c3c] } else { [0x343332, 0x2f3a2f, 0x191a1a, 0x454545, 0x565656] },
                "Night" => [0x242f3e, 0x263c3f, 0x17263c, 0x38414e, 0x746855],
                "Aubergine" => [0x1d2c4d, 0x023e58, 0x0e1626, 0x304a7d, 0x2c6675],
                "Satellite" => [0x4a5a3a, 0x3d5230, 0x1f3b4d, 0x8c8c7a, 0xb0a890],
                "Terrain" => [0xe8e4d8, 0xc9dfaf, 0xa3ccff, 0xffffff, 0xfdfcf8],
                "Light" => [0xf2f3f0, 0xe0e7dc, 0xcad2d3, 0xffffff, 0xffffff],
                "Streets" => [0xf8f4f0, 0xd8e8c8, 0xa0c8f0, 0xffffff, 0xfdd8a0],
                "Outdoors" => [0xefe9e1, 0xc8dfb0, 0x9fc8e8, 0xffffff, 0xf7c46c],
                _ => [0xece8df, 0xc8e6c0, 0xaad3f0, 0xffffff, 0xf6cf65],
            }.map(rgb);
            // A static map's own Border Radius once set.
            let radius = if !google && p.spec.contains_key("radius") { ws::num(p, k, "radius") } else { p.radius };
            painter.rect_filled(rect, rr(r, radius), land);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            // Where and how close: the centre moves the streets, the zoom spaces them, a static map's
            // Rotation turns them and its Tilt flattens them.
            let zoom = rt.num.unwrap_or_else(|| if p.spec.contains_key("zoom") || p.value == 0.0 { ws::num(p, k, "zoom") } else { p.value });
            let scale = 2f32.powf(((zoom - 12.0) * 0.5).clamp(-3.0, 3.0));
            let step = 46.0 * s * scale;
            let (lat, lng) = (ws::text(p, k, "lat").trim().parse::<f32>().unwrap_or(0.0), ws::text(p, k, "lng").trim().parse::<f32>().unwrap_or(0.0));
            let shift = vec2((lng * 997.0).rem_euclid(1.0), (lat * 991.0).rem_euclid(1.0)) * step;
            let angle = if google { 0.0 } else { ws::num(p, k, "rotation").to_radians() };
            let squash = if google { 1.0 } else { ws::num(p, k, "tilt").clamp(0.0, 60.0).to_radians().cos() };
            let rot = egui::emath::Rot2::from_angle(angle);
            let c = rect.center();
            let at = |q: Vec2| c + rot * vec2(q.x, q.y * squash);
            let reach = rect.size().length();
            clip.circle_filled(at(vec2(-rect.width() * 0.25, -rect.height() * 0.2) * scale + shift), rect.height() * 0.22 * scale, park);
            clip.add(Shape::convex_polygon([vec2(0.12, 0.08), vec2(0.62, 0.08), vec2(0.62, 0.58), vec2(0.12, 0.58)].iter().map(|q| at(vec2(q.x * rect.width(), q.y * rect.height()) * scale + shift)).collect(), water, Stroke::NONE));
            let mut x = -reach;
            while x < reach {
                clip.line_segment([at(vec2(x, -reach) + shift), at(vec2(x + 18.0 * s, reach) + shift)], Stroke::new(3.0 * s, road));
                x += step;
            }
            let mut y = -reach;
            while y < reach {
                clip.line_segment([at(vec2(-reach, y) + shift), at(vec2(reach, y - 10.0 * s) + shift)], Stroke::new(3.0 * s, road));
                y += step * 0.8;
            }
            let highway = [at(vec2(-reach, 20.0 * s) + shift * 0.5), at(vec2(reach, -30.0 * s) + shift * 0.5)];
            clip.line_segment(highway, Stroke::new(6.0 * s, main));
            // Show Traffic on Map: the highway in traffic colours.
            if google && ws::on(p, k, "traffic") {
                let traffic = [rgb(0x16e0a0), rgb(0xf5a623), rgb(0xe53935)];
                for (i, colour) in traffic.iter().enumerate() {
                    let a = highway[0] + (highway[1] - highway[0]) * (i as f32 / 3.0);
                    let b = highway[0] + (highway[1] - highway[0]) * ((i + 1) as f32 / 3.0);
                    clip.line_segment([a, b], Stroke::new(4.0 * s, *colour));
                }
            }
            // The marker: a static map's Map Marker Color; a Google map's Marker Color, shown once
            // it has markers.
            let marker = if google {
                (ws::text(p, k, "markers") != "None").then(|| {
                    let hue = match ws::text(p, k, "marker_color").as_str() {
                        "Red" => 0.0, "Orange" => 30.0, "Yellow" => 60.0, "Green" => 120.0, "Cyan" => 180.0,
                        "Azure" => 210.0, "Blue" => 240.0, "Magenta" => 300.0, "Rose" => 330.0, _ => 270.0,
                    };
                    hsv(hue, 0.85, 0.9)
                })
            } else {
                Some(match ws::color(p, k, "marker_color") { ColorRef::None => r.color(&p.color), colour => r.color(&colour) })
            };
            if let Some(col) = marker {
                let pin = rect.center();
                clip.circle_filled(pin - vec2(0.0, 14.0 * s), 10.0 * s, col);
                clip.add(Shape::convex_polygon(vec![pin - vec2(8.0 * s, 10.0 * s), pin + vec2(8.0 * s, -10.0 * s), pin], col, Stroke::NONE));
                clip.circle_filled(pin - vec2(0.0, 14.0 * s), 4.0 * s, Color32::WHITE);
            }
            if google {
                if ws::on(p, k, "zoom_buttons") {
                    for (i, g) in ["+", "−"].iter().enumerate() {
                        let b = Rect::from_min_size(pos2(rect.right() - 44.0 * s, rect.bottom() - 84.0 * s + i as f32 * 36.0 * s), vec2(32.0 * s, 32.0 * s));
                        clip.rect_filled(b, rr(r, 4.0), Color32::WHITE);
                        clip.text(b.center(), Align2::CENTER_CENTER, *g, FontId::proportional(18.0 * s), Color32::from_gray(60));
                    }
                }
                // Show User Location: the round "my location" button in the top-right corner.
                if ws::on(p, k, "user_location") {
                    let b = Rect::from_min_size(pos2(rect.right() - 44.0 * s, rect.top() + 12.0 * s), vec2(32.0 * s, 32.0 * s));
                    clip.rect_filled(b, rr(r, 4.0), Color32::WHITE);
                    clip.circle_stroke(b.center(), 6.0 * s, Stroke::new(2.0 * s, Color32::from_gray(90)));
                    clip.circle_filled(b.center(), 2.5 * s, Color32::from_gray(90));
                }
            }
        }
        // WidgetsTest capture: a grey band reading "AdMob Banner" (raw #989898, black 14 dp text).
        Kind::AdBanner => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_gray(0xA2));
            painter.text(rect.center(), Align2::CENTER_CENTER, "AdMob Banner", FontId::proportional(14.0 * s), Color32::from_gray(0x14));
        }
        // ------------------------------------------------ chat
        // FFChat (crate::widgets::chat, widgets::dart_helpers::CHAT_HELPER), drawn as the export lays it out: a GenUI Chat's
        // header, the bubbles in the list above the input (clipped there, as the ListView), the input with the Input
        // hint and the send button in Bubble Color.
        Kind::ChatPage | Kind::GenUIChat => {
            painter.rect_filled(rect, rr(r, 12.0), r.tc("Primary Background"));
            let mut list_top = rect.top();
            if n.kind == Kind::GenUIChat {
                painter.text(pos2(rect.left() + 14.0 * s, rect.top() + 22.0 * s), Align2::LEFT_CENTER, "✦ AI assistant", FontId::new(14.0 * s, bold_family()), primary);
                list_top += 30.0 * s;
            }
            let list = painter.with_clip_rect(Rect::from_min_max(pos2(rect.left(), list_top), pos2(rect.right(), rect.bottom() - 54.0 * s)).intersect(painter.clip_rect()));
            let mut y = list_top + 14.0 * s;
            let mut msgs: Vec<(bool, String)> = vec![(false, "Hi! How can I help?".into()), (true, "Show me something nice.".into())];
            if !rt.text.is_empty() {
                msgs.push((true, rt.text.clone()));
            }
            for (mine, m) in msgs {
                let g = list.layout(m, FontId::proportional(14.0 * s), if mine { Color32::WHITE } else { text_col }, rect.width() * 0.62);
                let bw = g.size().x + 24.0 * s;
                let bx = if mine { rect.right() - 12.0 * s - bw } else { rect.left() + 12.0 * s };
                let b = Rect::from_min_size(pos2(bx, y), vec2(bw, g.size().y + 16.0 * s));
                list.rect_filled(b, rr(r, 14.0), if mine { r.color(&p.fill) } else { card_bg });
                list.galley(b.min + vec2(12.0 * s, 8.0 * s), g, Color32::WHITE);
                y = b.bottom() + 10.0 * s;
            }
            let input = Rect::from_min_max(pos2(rect.left() + 10.0 * s, rect.bottom() - 54.0 * s), rect.max - vec2(10.0 * s, 10.0 * s));
            painter.rect_filled(input, rr(r, 22.0), card_bg);
            if rt.draft.is_empty() {
                painter.text(input.left_center() + vec2(16.0 * s, 0.0), Align2::LEFT_CENTER, &p.hint, FontId::proportional(14.0 * s), sub);
            }
            painter.circle_filled(input.right_center() - vec2(22.0 * s, 0.0), 16.0 * s, r.color(&p.fill));
            painter.text(input.right_center() - vec2(22.0 * s, 0.0), Align2::CENTER_CENTER, icon_glyph("send"), crate::icon_picker::font("send", 16.0 * s), Color32::WHITE);
        }
        Kind::ChatPreview => {
            painter.rect_filled(rect, rr(r, 12.0), r.color(&p.fill));
            let c = rect.left_center() + vec2(36.0 * s, 0.0);
            painter.circle_filled(c, 24.0 * s, hsv(220.0, 0.35, 0.9));
            painter.text(c, Align2::CENTER_CENTER, p.text.chars().next().map(|c| c.to_string()).unwrap_or_default(), FontId::new(18.0 * s, bold_family()), Color32::WHITE);
            painter.text(rect.left_top() + vec2(72.0 * s, 24.0 * s), Align2::LEFT_CENTER, &p.text, FontId::new(15.0 * s, bold_family()), text_col);
            painter.text(rect.left_top() + vec2(72.0 * s, 48.0 * s), Align2::LEFT_CENTER, &p.label, FontId::proportional(13.0 * s), sub);
            // Its Time: a text, or a DateTime variable's value as ffChatTime writes it.
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
            painter.text(rect.right_top() + vec2(-16.0 * s, 24.0 * s), Align2::RIGHT_CENTER, crate::widgets::chat::time_label(crate::widgets::chat::time(p), now), FontId::proportional(12.0 * s), sub);
        }
        _ => {}
    }
}

fn dashed_rect(painter: &egui::Painter, r: Rect, col: Color32, s: f32) {
    let dash = 6.0 * s;
    let stroke = Stroke::new(1.5 * s, col);
    let edges = [(r.left_top(), r.right_top()), (r.right_top(), r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), r.left_top())];
    for (a, b) in edges {
        let len = (b - a).length();
        let dir = (b - a) / len.max(0.001);
        let mut t = 0.0;
        while t < len {
            painter.line_segment([a + dir * t, a + dir * (t + dash).min(len)], stroke);
            t += dash * 2.0;
        }
    }
}

fn skeleton(painter: &egui::Painter, area: Rect, col: Color32, s: f32) {
    let mut y = area.top();
    let widths = [0.6, 0.95, 0.9, 0.8, 0.95, 0.5, 0.85, 0.9, 0.7];
    for (i, w) in widths.iter().enumerate() {
        let h = if i == 0 { 16.0 } else { 9.0 } * s;
        if y + h > area.bottom() {
            break;
        }
        painter.rect_filled(Rect::from_min_size(pos2(area.left(), y), vec2(area.width() * w, h)), CornerRadius::same(3), col);
        y += h + if i == 0 { 16.0 } else { 9.0 } * s;
    }
}
