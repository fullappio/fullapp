//! The rest of the original's widget set: names, defaults, sample children, the upgrades of older projects and the
//! preview's gesture constants.

use crate::model::*;

/// Swipeable stack (FlutterFlowSwipeableStack template, App __const 0x41e08e9 / 0x41e09b6): `threshold ?? 50`
/// percent of the card width, `padding ?? EdgeInsets.symmetric(horizontal: 20, …)` (the preview's swipe).
pub const SWIPE_THRESHOLD: f32 = 0.5;
pub const SWIPE_PAD_X: f32 = 20.0;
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
        // The widget is « Form » in the tree, on the canvas and in the panel; its tile reads « Form Validation »
        // (model::palette_label, 17-form-validation/01-ajout).
        Kind::Form => "Form",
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
        // The widget is « GenUIChatWidget » in the tree, the panel and on the canvas; its tile reads « GenUI Chat »
        // (model::palette_label, 64-genui-chat/01-ajout).
        Kind::GenUIChat => "GenUIChatWidget",
        _ => "Widget",
    }
}


fn fill_w(p: &mut WidgetProps) {
    p.width_mode = SizeMode::Fill;
}

fn fixed_h(p: &mut WidgetProps, h: f32) {
    p.height_mode = SizeMode::Fixed;
    p.height = h;
}

pub fn defaults(k: Kind, p: &mut WidgetProps) {
    defaults_by_kind(k, p);
    // round19/code: these are exported in Expanded when added to a page (the GoogleMap panel
    // shows Expansion: expanded).
    if matches!(k, Kind::GridView | Kind::Markdown | Kind::GoogleMap | Kind::PageView | Kind::StaggeredView | Kind::SwipeableStack | Kind::Expandable) {
        p.flex = 1;
    }
}

fn defaults_by_kind(k: Kind, p: &mut WidgetProps) {
    match k {
        // round18/tabbar-code.dart: a Tab Bar added to a page is exported in Expanded.
        Kind::TabBar => {
            p.flex = 1;
        }
        // round19/code/Slider.dart: a new Slider exports the plain Slider (Platform Type Android).
        Kind::Slider => {
            p.form_mut().platform_android = true;
        }
        // FFCarouselClass.defaultProto (0xee1010): its settings; Width inf, Height 200 as a new
        // Carousel shows them (round14/carousel).
        Kind::Carousel => {
            fill_w(p);
            fixed_h(p, 200.0);
        }
        Kind::StaggeredView => {
            fill_w(p);
            *p.columns_mut() = 2;
            *p.spacing_mut() = 10.0;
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
            *p.aspect_mut() = 1.0;
        }
        // FFShaderFillClass.defaultProto (0xedfbdc): 200 x 200, Gritty Gradient, cache on.
        Kind::ShaderFill => {
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 200.0);
            *p.shader_mut() = crate::shaders::fill_defaults();
        }
        Kind::Transform => {
            *p.value_mut() = 1.0;
            *p.max_mut() = 0.0;
        }
        // 42-blur: Sigma X | Sigma Y 2.0, no tint, the backdrop's Border Radius unset.
        Kind::Blur => {
            *p.value_mut() = 2.0;
            *p.fill_mut() = ColorRef::None;
            *p.radius_mut() = 0.0;
        }
        // 17-form-validation/02: Width empty (between several children, 12 apart).
        Kind::Form => {
            *p.spacing_mut() = 12.0;
        }
        Kind::ConditionalBuilder => {
            fill_w(p);
            *p.label_mut() = String::new();
        }
        Kind::DragTarget => {
            fill_w(p);
            fixed_h(p, 100.0);
            *p.border_color_mut() = ColorRef::theme("Primary");
            *p.radius_mut() = 12.0;
        }
        // FFRichTextClass default proto (0xee9eb4): Body Medium; its spans come from default_children.
        Kind::RichText => *p.style_mut() = "Body Medium".into(),
        // FFRichTextSpanClass default proto (0xeea608).
        Kind::RichTextSpan => {
            *p.text_mut() = "Hello World ".into();
            *p.style_mut() = "Body Medium".into();
        }
        Kind::Markdown => {
            fill_w(p);
            // right/strips/markdown, round19/code/Markdown.dart: the new widget's text, selectable.
            *p.text_mut() = "# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**".into();
            p.form_mut().selectable = true;
        }
        Kind::HtmlView => {
            fill_w(p);
            *p.text_mut() = "<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>".into();
        }
        // WidgetsTest capture: 370 x 230.
        Kind::Chart => {
            p.width_mode = SizeMode::Fixed;
            p.width = 370.0;
            fixed_h(p, 230.0);
            // Sample points drawn while the Data Source is Unset; the type is the panel's Chart Type
            // (Line), not the old "Bar" hint.
            // 53-chart/01: the original's sample line read on its capture (ten points, the lowest on the floor, the highest at the top).
            *p.options_mut() = ["2", "3.6", "0", "4.1", "6.1", "6.6", "9.2", "10", "7.1", "3.4"].iter().map(|v| v.to_string()).collect();
            *p.color_mut() = ColorRef::theme("Primary");
            *p.fill_mut() = ColorRef::theme("Secondary Background");
            *p.radius_mut() = 12.0;
        }
        // WidgetsTest capture: no card of its own, seven 40 dp columns (280 across).
        Kind::Calendar => {
            p.width_mode = SizeMode::Auto;
            *p.color_mut() = ColorRef::theme("Primary");
            *p.fill_mut() = ColorRef::None;
            *p.radius_mut() = 12.0;
        }
        // FFPaginatedDataTableClass.defaultProto (0xee8874): the settings' defaults; the
        // headers and cells come from default_children.
        Kind::PaginatedDataTable => fill_w(p),
        Kind::DataTable => {
            fill_w(p);
            *p.options_mut() = vec!["Name".into(), "Role".into(), "Status".into()];
            *p.columns_mut() = 3;
            *p.fill_mut() = ColorRef::theme("Secondary Background");
            *p.radius_mut() = 8.0;
        }
        // WidgetsTest capture: a 200 x 200 QR code.
        Kind::Barcode => {
            *p.text_mut() = "123456789012".into();
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 200.0);
            *p.color_mut() = ColorRef::theme("Primary Text");
        }
        // WidgetsTest captures: a Lottie 200 x 200, a Rive 150 x 130.
        Kind::LottieAnimation | Kind::RiveAnimation => {
            p.width_mode = SizeMode::Fixed;
            p.width = if k == Kind::LottieAnimation { 200.0 } else { 150.0 };
            fixed_h(p, if k == Kind::LottieAnimation { 200.0 } else { 130.0 });
            *p.color_mut() = ColorRef::theme(if k == Kind::LottieAnimation { "Primary" } else { "Tertiary" });
        }
        // WidgetsTest capture: a 300 x 300 photo.
        Kind::MediaDisplay => {
            p.width_mode = SizeMode::Fixed;
            p.width = 300.0;
            fixed_h(p, 300.0);
            *p.radius_mut() = 8.0;
            *p.image_seed_mut() = 7;
            *p.label_mut() = crate::model::default_photo();
        }
        // FFPlaceholderWidgetClass: a page slot of a TabBar, PageView or Carousel; it
        // shows its one child, or Container() when empty (PlaceholderWidgetCodeGen 0x46b140).
        Kind::PlaceholderWidget => {
            p.width_mode = SizeMode::Fill;
            p.height_mode = SizeMode::Fill;
            *p.color_mut() = ColorRef::theme("Secondary Text");
        }
        // FFSlidableListTileClass.defaultProto (0xee7280): a ListTile titled "Title" (Title
        // Large) and "Subtitle" (Label Medium: the looks of the `list_tile` group) on Secondary
        // Background, with one action. `style` and `subtitle_style` are no longer read (project
        // format 3) but stay as they were: saved files rely on this template (golden/templates/).
        Kind::SlidableListTile => {
            fill_w(p);
            *p.text_mut() = "Title".into();
            *p.style_mut() = "Title Large".into();
            *p.label_mut() = "Subtitle".into();
            *p.subtitle_style_mut() = "Label Medium".into();
            *p.icon_mut() = String::new();
            *p.fill_mut() = ColorRef::theme("Secondary Background");
            *p.color_mut() = ColorRef::None;
            // Border Radius 8.0 (31-slidablelisttile/03-panneau-defile; 0 until format 8).
            *p.radius_mut() = 8.0;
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
            *p.text_mut() = "Delete".into();
            *p.color_mut() = ColorRef::theme("Error");
            *p.icon_mut() = "delete_outline_rounded".into();
        }
        // 83-checkboxgroup/05: the Checked Label Text Style's colour unset (Primary Text).
        Kind::CheckboxGroup => {
            *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
        }
        // FFSignatureClass.defaultProto 0xeead3c: background SECONDARY_BACKGROUND,
        // pen PRIMARY_TEXT, export background white; Height 120 and Pen Stroke Width 2 as a new
        // Signature shows them (round14/signature).
        // 84-signature/02: its Width empty (the Signature takes its parent's width).
        Kind::Signature => {
            fixed_h(p, 120.0);
            *p.color_mut() = ColorRef::theme("Primary Text");
            *p.fill_mut() = ColorRef::theme("Secondary Background");
            *p.export_background_mut() = ColorRef::Custom([255, 255, 255, 255]);
            *p.pen_stroke_width_mut() = 2.0;
        }
        Kind::CreditCardForm => {
            fill_w(p);
            *p.fill_mut() = ColorRef::theme("Primary");
            *p.gradient_to_mut() = ColorRef::theme("Tertiary");
        }
        // WidgetsTest capture: 200 x 40.
        Kind::LanguageSelector => {
            *p.options_mut() = vec!["English".into(), "Français".into(), "Español".into(), "Deutsch".into()];
            p.width_mode = SizeMode::Fixed;
            p.width = 200.0;
            fixed_h(p, 40.0);
            *p.radius_mut() = 8.0;
            *p.border_color_mut() = ColorRef::theme("Alternate");
            *p.fill_mut() = ColorRef::theme("Secondary Background");
        }
        // WidgetsTest capture: 200 x 40.
        // Its size is its rows' (Width « w », Height « h »: 200 × 40), not the stored one: no handles on the canvas
        // (82-placepicker/01).
        Kind::PlacePicker => {
            *p.text_mut() = PLACE_PICKER_TEXT.into();
            *p.fill_mut() = ColorRef::theme("Primary");
            // right/strips/placepicker, round19/code/PlacePicker.dart: Title Small in Info; size and
            // weight follow the style.
            *p.style_mut() = "Title Small".into();
            *p.color_mut() = ColorRef::theme("Info");
            p.button_mut().font_weight = 0;
            *p.radius_mut() = 8.0;
        }
        // 54-muxbroadcast: Width and Height unset, no radius (its settings are its spec rows, crate::widgets::mux_panel).
        Kind::MuxBroadcast => {}
        Kind::VideoPlayer | Kind::YoutubePlayer => {
            // right/strips/videoplayer, youtubeplayer: Width and Height left unset (the player
            // takes the parent's width at 16:9).
            *p.radius_mut() = 8.0;
            *p.label_mut() = match k {
                Kind::YoutubePlayer => "https://www.youtube.com/watch?v=example".into(),
                // The original's sample video for a new player (its App binary; WidgetsTest capture).
                _ => "https://assets.mixkit.co/videos/529/529-720.mp4".into(),
            };
        }
        Kind::AudioPlayer => {
            fill_w(p);
            *p.text_mut() = "Audio title".into();
            *p.label_mut() = "https://example.com/audio.mp3".into();
            *p.fill_mut() = ColorRef::theme("Secondary Background");
            // right/strips/audioplayer: Title Text Style is Title Large in Primary Text; the
            // button and track colours are the panel's own rows.
            *p.style_mut() = "Title Large".into();
            *p.color_mut() = ColorRef::theme("Primary Text");
            // The weight follows the style ("600 - Semi Bold") until it's set.
            p.button_mut().font_weight = 0;
            *p.radius_mut() = 12.0;
        }
        Kind::WebView | Kind::PdfViewer => {
            // right/strips/webview, pdfviewer: Width unset; Height 500 (WebView) or 300 (PDF).
            fixed_h(p, if k == Kind::WebView { 500.0 } else { 300.0 });
            *p.label_mut() = if k == Kind::WebView { "https://example.com".into() } else { "https://example.com/file.pdf".into() };
        }
        // WidgetsTest captures: a static map 300 x 300.
        Kind::GoogleMap | Kind::StaticMap => {
            if k == Kind::StaticMap { p.width_mode = SizeMode::Fixed; p.width = 300.0; } else { fill_w(p); }
            fixed_h(p, if k == Kind::GoogleMap { 250.0 } else { 300.0 });
            // FlutterFlowStaticMap template: borderRadius = BorderRadius.zero, zoom = 12 (0x3d3d744)
            *p.radius_mut() = 0.0;
            *p.value_mut() = 12.0;
            *p.color_mut() = ColorRef::theme("Error");
        }
        // Across the page, 50 high; dropped from the palette, Width 100.0 % (crate::widgets::palette_defaults: a template
        // keeps no spec entry, else a widget in pixels couldn't be saved apart from it).
        Kind::AdBanner => {
            fill_w(p);
            fixed_h(p, 50.0);
        }
        // 64-genui-chat: Width and Height unset (400 high on the canvas), its settings its spec rows
        // (crate::widgets::genui_chat).
        Kind::GenUIChat => {}
        Kind::ChatPage => {
            fill_w(p);
            fixed_h(p, 420.0);
            *p.fill_mut() = ColorRef::theme("Primary");
            *p.hint_mut() = "Type message here".into();
        }
        Kind::ChatPreview => {
            fill_w(p);
            *p.text_mut() = "Sam".into();
            *p.label_mut() = "See you tomorrow!".into();
            *p.fill_mut() = ColorRef::theme("Secondary Background");
        }
        _ => {}
    }
}

fn text(t: &str, style: &str) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = t.into();
        *p.style_mut() = style.into();
        *p.color_mut() = ColorRef::theme(Theme::style_default_color(style));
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
        *p.text_mut() = text.into();
        *p.bold_mut() = bold;
        *p.italic_mut() = italic;
        *p.underline_mut() = underline;
    })
}

/// Projects saved before spans were widgets kept them as a list of texts, every second
/// one highlighted; they become RichTextSpan children with the same look.
pub fn upgrade_rich_text_spans(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::RichText && n.children.is_empty() && !n.props.options().is_empty() {
            let accent = n.props.color().clone();
            let style = n.props.style().clone();
            n.children = std::mem::take(n.props.options_mut())
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let mut span = rich_text_span(t, i % 2 == 1, false, false);
                    *span.props.style_mut() = style.clone();
                    if i % 2 == 1 {
                        *span.props.color_mut() = accent.clone();
                    }
                    span
                })
                .collect();
            *n.props.color_mut() = ColorRef::None;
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
    Node::new(Kind::Tab).with(|p| *p.text_mut() = format!("Tab {}", index + 1))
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
            let labels = std::mem::take(n.props.options_mut());
            let mut pages: Vec<Node> = std::mem::take(&mut n.children);
            let count = labels.len().max(pages.len()).max(1);
            pages.resize_with(count, || Node::new(Kind::Column));
            for (i, content) in pages.into_iter().enumerate() {
                let mut tab = default_tab(i);
                if let Some(label) = labels.get(i) {
                    *tab.props.text_mut() = label.clone();
                }
                n.children.push(tab);
                n.children.push(Node::new(Kind::PlaceholderWidget).kids(vec![content]));
            }
            *n.props.color_mut() = ColorRef::theme("Primary Text");
            *n.props.style_mut() = "Title Medium".into();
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
        *p.text_mut() = format!("Edit Header {}", index + 1);
        *p.style_mut() = "Label Large".into();
        // Its style's own colour (Secondary Text), grey on the header row (21-datatable/01-ajout).
        *p.color_mut() = ColorRef::theme(Theme::style_default_color("Label Large"));
    });
    Node::new(Kind::DataTableHeader).kids(vec![label])
}

/// FFPaginatedDataTableClass._createDefaultDataRowCell (0xd06dbc): the Text
/// "Edit Column <index + 1>" in Body Medium.
pub fn default_table_cell(index: usize) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = format!("Edit Column {}", index + 1);
        *p.style_mut() = "Body Medium".into();
        *p.color_mut() = ColorRef::None;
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
            let names = std::mem::take(n.props.options_mut());
            resize_table_columns(n, names.len().max(1));
            for (header, name) in n.children.iter_mut().filter(|c| c.kind == Kind::DataTableHeader).zip(&names) {
                if let Some(label) = header.children.first_mut() {
                    *label.props.text_mut() = name.clone();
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
pub fn child_slots_missing(project: &crate::model::Project) -> bool {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut missing = false;
    let mut visit = |n: &Node| {
        if n.kind == Kind::ComponentRef {
            missing |= slots.get(&n.props.component()).into_iter().flatten().any(|name| !n.children.iter().any(|c| c.kind == Kind::PlaceholderWidget && c.name == *name));
        }
    };
    for root in project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)) {
        root.walk(&mut visit);
    }
    missing
}

pub fn sync_child_slots(project: &mut crate::model::Project) {
    let slots: std::collections::HashMap<u64, Vec<String>> = project.components.iter().map(|c| (c.id, child_slot_names(c))).collect();
    let mut visit = |n: &mut Node| {
        if n.kind != Kind::ComponentRef {
            return;
        }
        for name in slots.get(&n.props.component()).into_iter().flatten() {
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
            if !n.props.icon().is_empty() {
                *action.props.icon_mut() = std::mem::take(n.props.icon_mut());
            }
            if *n.props.color() != ColorRef::None {
                *action.props.color_mut() = std::mem::replace(n.props.color_mut(), ColorRef::None);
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
            *p.radius_mut() = 8.0;
            *p.image_fit_mut() = crate::model::ImageFit::Cover;
            *p.image_path_mut() = crate::model::default_photo();
        })])).collect(),
        // 18-staggeredview/01-ajout: a new StaggeredView is empty (the canvas shows its sample photos faded under
        // « Drag Widgets Here », crate::layout::editor).
        Kind::StaggeredView => vec![],
        // 20-swipeablestack/01-ajout: four « SwipeableStack Page » slots, each a photo filling it, corners 16.
        Kind::SwipeableStack => (0..4u32)
            .map(|i| {
                Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Image).with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Fill;
                    *p.radius_mut() = 16.0;
                    *p.image_fit_mut() = crate::model::ImageFit::Cover;
                    *p.image_seed_mut() = 30 + i;
                    *p.image_path_mut() = crate::model::default_photo();
                })])
            })
            .collect(),
        // 19-flippablecard/01-ajout: « Card Front » and « Card Back » slots, each a Container filling the card
        // (Primary, then Secondary; corners 8; its Text in the middle) reading « Front » and « Back » in white.
        Kind::FlippableCard => ["Front", "Back"]
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let face = Node::new(Kind::Container)
                    .with(|p| {
                        p.width_mode = SizeMode::Fill;
                        p.height_mode = SizeMode::Fill;
                        *p.radius_mut() = 8.0;
                        *p.fill_mut() = ColorRef::theme(if i == 0 { "Primary" } else { "Secondary" });
                        *p.align_mut() = Align9 { x: 0, y: 0 };
                    })
                    .kids(vec![Node::new(Kind::Text).with(|p| {
                        *p.text_mut() = (*t).into();
                        *p.style_mut() = "Body Medium".into();
                        *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
                    })]);
                let mut slot = Node::new(Kind::PlaceholderWidget).kids(vec![face]);
                slot.name = if i == 0 { "Card Front" } else { "Card Back" }.into();
                slot
            })
            .collect(),
        // 15-expandable/01-ajout: « Header » (a Text « Header »), « Collapsed View » and « Expanded View » (each a
        // Column holding a Text « Collapsed body text » / « Expanded body text »).
        Kind::Expandable => {
            let slot = |name: &str, child: Node| { let mut s = Node::new(Kind::PlaceholderWidget).kids(vec![child]); s.name = name.into(); s };
            let body = |t: &str| Node::new(Kind::Column).kids(vec![text(t, "Label Medium")]);
            vec![
                slot(crate::widgets::expandable::HEADER, text("Header", "Title Large")),
                slot(crate::widgets::expandable::COLLAPSED, body("Collapsed body text")),
                slot(crate::widgets::expandable::EXPANDED, body("Expanded body text")),
            ]
        }
        // 60-stickyheader/01: « StickyHeader Header » (a Container 12 / 16 in, « Header » in Title Medium) and
        // « StickyHeader Content » (a Column of five rows 4 apart: a white Container 12 / 16 in holding a Row of the
        // « A » circle 44 in Primary, « List Item » and a chevron).
        Kind::StickyHeader => {
            let slot = |name: &str, child: Node| { let mut s = Node::new(Kind::PlaceholderWidget).kids(vec![child]); s.name = name.into(); s };
            let header = Node::new(Kind::Container)
                .with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Auto;
                    *p.fill_mut() = ColorRef::theme("Primary Background");
                    p.padding = [16.0, 12.0, 16.0, 12.0];
                    *p.align_mut() = Align9 { x: -1, y: 0 };
                })
                .kids(vec![text("Header", "Title Medium")]);
            let item = || {
                let circle = Node::new(Kind::Container).with(|p| {
                    p.width_mode = SizeMode::Fixed;
                    p.width = 44.0;
                    fixed_h(p, 44.0);
                    *p.fill_mut() = ColorRef::theme("Primary");
                    *p.radius_mut() = 22.0;
                    *p.align_mut() = Align9 { x: 0, y: 0 };
                }).kids(vec![text("A", "Title Large").with(|p| *p.color_mut() = ColorRef::theme("Info"))]);
                let label = text("List Item", "Body Large").with(|p| { p.padding = [16.0, 0.0, 0.0, 0.0]; p.flex = 1; *p.color_mut() = ColorRef::theme("Primary Text"); });
                let chevron = Node::new(Kind::Icon).with(|p| { *p.icon_mut() = "chevron_right_rounded".into(); *p.color_mut() = ColorRef::theme("Secondary Text"); *p.icon_size_mut() = 24.0; });
                Node::new(Kind::Container).with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Auto;
                    *p.fill_mut() = ColorRef::theme("Secondary Background");
                    p.padding = [16.0, 12.0, 16.0, 12.0];
                }).kids(vec![Node::new(Kind::Row).with(|p| *p.cross_axis_mut() = crate::model::CrossAxis::Center).kids(vec![circle, label, chevron])])
            };
            let content = Node::new(Kind::Column).with(|p| *p.spacing_mut() = 4.0).kids((0..5).map(|_| item()).collect());
            vec![slot("StickyHeader Header", header), slot("StickyHeader Content", content)]
        }
        // A new builder's THEN and ELSE read "Empty" (right/strips/conditionalbuilder): two empty slots.
        Kind::ConditionalBuilder => vec![Node::new(Kind::PlaceholderWidget), Node::new(Kind::PlaceholderWidget)],
        // 17-form-validation/01-ajout: a new Form is empty (a blank 200 × 200 on the canvas, crate::layout::editor).
        Kind::Form => vec![],
        _ => vec![],
    }
}

/// A slid tile settles open past this share of its action pane (estimated: flutter_slidable's
/// default open threshold is half the extent ratio).
pub const SLIDABLE_OPEN_THRESHOLD: f32 = 0.5;
/// Width of the pick-up zone for a custom drag handle, at the item's end (estimated: the preview
/// doesn't draw the handle component).
pub const CUSTOM_HANDLE_ZONE: f32 = 48.0;
