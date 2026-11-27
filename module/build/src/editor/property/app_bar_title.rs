//! The AppBar's title as the widget it is in FlutterFlow 7.2.44: a Text, child of the AppBar (the Widget Tree's
//! « Text » row under « AppBar », its panel « Tт Text » with the ID `Text_…`), with every setting, action, animation
//! and documentation of a Text (evidence/parite/proprietes/flutterflow/05-text).
//!
//! The bar keeps it in `AppBar::title_widget`. A bar saved before keeps its title as three fields (`title`,
//! `title_style`, `text_color`) and the App Bar settings' family and size: it gets its Text, made from them, the first
//! time the title is selected (`ensure`); until then every reader sees that same Text (`node`). Once the bar has its
//! Text, the three fields mirror it (`sync`) for what still reads them.

use crate::core::model::{AppBar, ColorRef, Kind, Node, Page, Project};
use std::borrow::Cow;

/// What the canvas shows for a title without text (05-text/40-texte-vide: « [Text Widget] »).
pub const EMPTY_TEXT: &str = "[Text Widget]";

/// Whether the bar has a title Text (a bar imported without one, or written `title: ''` by an older FullApp, has none).
pub fn has_title(bar: &AppBar) -> bool {
    bar.title_widget.is_some() || !bar.title.is_empty()
}

/// The title's text as written (variables and translations aside).
pub fn text(bar: &AppBar) -> &str {
    match &bar.title_widget {
        Some(n) => n.props.text(),
        None => &bar.title,
    }
}

/// The title as a Text made from an older bar's fields: its text, its colour, its theme style, else the App Bar
/// settings' (crate::setting::general::nav_bar_settings: the style chosen, Headline Medium for Custom, the size, 22.0 unless Custom, and
/// the family).
pub fn from_fields(project: &Project, bar: &AppBar) -> Node {
    let mut n = Node::new(Kind::Text);
    let p = &mut n.props;
    *p.text_mut() = bar.title.clone();
    *p.color_mut() = bar.text_color.clone();
    if bar.title_style.is_empty() {
        let chosen = crate::setting::general::nav_bar_settings::text_style(project);
        *p.style_mut() = if chosen == "Custom" { "Headline Medium".into() } else { chosen };
        if let Some(size) = crate::setting::general::nav_bar_settings::title_size(project) {
            *p.font_size_mut() = size;
        }
        p.button_mut().font_family = match crate::core::project_setting::appbar::FONT_FAMILY.str(project) {
            "" | "Primary Family" => String::new(),
            "Secondary Family" => project.theme.body_font.clone(),
            family => family.to_string(),
        };
    } else {
        *p.style_mut() = bar.title_style.clone();
    }
    n
}

/// The title's Text: the bar's own, else the one its fields make (`from_fields`); None when the bar has no title.
pub fn node<'a>(project: &Project, bar: &'a AppBar) -> Option<Cow<'a, Node>> {
    match &bar.title_widget {
        Some(n) => Some(Cow::Borrowed(n.as_ref())),
        None if !bar.title.is_empty() => Some(Cow::Owned(from_fields(project, bar))),
        None => None,
    }
}

/// The bar of the page gets its title Text when it has a title without one; its id. None without a bar or a title.
pub fn ensure(project: &mut Project, page: u64) -> Option<u64> {
    let made = {
        let pg = project.page(page)?;
        let bar = pg.app_bar.as_ref()?;
        match &bar.title_widget {
            Some(n) => return Some(n.id),
            None if bar.title.is_empty() => return None,
            None => from_fields(project, bar),
        }
    };
    let id = made.id;
    let bar = project.pages.iter_mut().find(|p| p.id == page)?.app_bar.as_mut()?;
    bar.title_widget = Some(Box::new(made));
    sync(bar);
    Some(id)
}

/// The fields an older reader looks at, from the Text: `title`, `title_style` and `text_color` (its colour when set).
pub fn sync(bar: &mut AppBar) {
    // A title that isn't a Text (a Row with a logo) keeps the text the import mirrored.
    let Some(n) = bar.title_widget.as_deref().filter(|n| n.kind == Kind::Text) else { return };
    let (text, style, color) = (n.props.text().clone(), n.props.style().clone(), n.props.color().clone());
    if bar.title != text { bar.title = text; }
    if bar.title_style != style { bar.title_style = style; }
    if color != ColorRef::None && bar.text_color != color { bar.text_color = color; }
}

/// Sets the title's text (and the Text's, when the bar has it).
pub fn set_text(bar: &mut AppBar, text: &str) {
    if let Some(n) = bar.title_widget.as_deref_mut() {
        *n.props.text_mut() = text.to_string();
    }
    bar.title = text.to_string();
}

/// The title Text of id `id` among the page's (its bar's, or a widget under it).
pub fn find(page: &Page, id: u64) -> Option<&Node> {
    page.app_bar.as_ref()?.title_widget.as_deref()?.find(id)
}

/// The page whose bar holds the title Text `id`.
pub fn page_of(project: &Project, id: u64) -> Option<u64> {
    project.pages.iter().find(|p| find(p, id).is_some()).map(|p| p.id)
}

/// The title on the canvas at `at` (`align` as the bar places it), its scale `s`: its text (« [Text Widget] » while
/// empty), its theme style with its own size, weight, italic, underline, strikethrough, letter spacing, colour (the
/// gradient's first one; `fallback` while unset and without a style colour), and its shadows under it. Its box.
#[allow(clippy::too_many_arguments)]
pub fn paint(painter: &egui::Painter, project: &Project, bar: &AppBar, at: egui::Pos2, align: egui::Align2, s: f32, dark: bool, fallback: egui::Color32) -> Option<egui::Rect> {
    let n = node(project, bar)?;
    let p = &n.props;
    let b = p.button();
    let style = project.theme.style(p.style());
    let size = if p.font_size() > 0.0 { p.font_size() } else { style.size };
    let bold = p.bold() || b.font_weight >= 600 || (matches!(b.font_weight, 0 | 400) && style.bold);
    let family = if bold { crate::render::bold_family() } else { egui::FontFamily::Proportional };
    let font = crate::render::atlas_safe_font(painter.ctx(), egui::FontId::new(size * s, family));
    let resolve = |c: &ColorRef| match c {
        ColorRef::Theme(name) => crate::render::c32(project.theme.color(name, dark)),
        ColorRef::Custom(v) => crate::render::c32(*v),
        ColorRef::None => fallback,
    };
    let color = match p.text_gradient() {
        Some(g) if !g.colors.is_empty() => resolve(&g.colors[0]),
        _ => resolve(p.color()),
    };
    let text = if p.text().is_empty() { EMPTY_TEXT.to_string() } else { crate::localization::preview_text(project, p.text()) };
    let job = |color: egui::Color32| {
        let mut format = egui::TextFormat { font_id: font.clone(), color, italics: p.italic(), extra_letter_spacing: b.letter_spacing * s, ..Default::default() };
        if p.underline() { format.underline = egui::Stroke::new(1.0 * s, color); }
        if b.strikethrough { format.strikethrough = egui::Stroke::new(1.0 * s, color); }
        egui::text::LayoutJob::single_section(text.clone(), format)
    };
    let galley = painter.layout_job(job(color));
    let rect = align.anchor_size(at, galley.size());
    for (i, shadow) in b.text_shadows.iter().enumerate() {
        let c = b.text_shadow_colors.get(i).filter(|c| **c != ColorRef::None).map(&resolve).unwrap_or(egui::Color32::from_black_alpha(64));
        painter.galley(rect.min + egui::vec2(shadow[0], shadow[1]) * s, painter.layout_job(job(c)), c);
    }
    painter.galley(rect.min, galley, color);
    Some(rect)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        p.pages.push(crate::core::model::page_from_template("Blank", "SecondPage"));
        crate::editor::property::app_bar_title::set_text(p.pages[1].app_bar.as_mut().unwrap(), "Page Title");
        p
    }

    /// An older bar's title becomes a Text with its text, colour and the App Bar settings' style (Headline Medium, 22).
    #[test]
    fn an_older_title_becomes_its_text_widget_once() {
        let mut p = project();
        let page = p.pages[1].id;
        assert!(p.pages[1].app_bar.as_ref().unwrap().title_widget.is_none());
        let id = ensure(&mut p, page).unwrap();
        assert_eq!(ensure(&mut p, page), Some(id), "made once");
        let n = find(&p.pages[1], id).unwrap();
        assert_eq!(n.kind, Kind::Text);
        assert_eq!(n.props.text(), "Page Title");
        assert_eq!(n.props.style(), "Headline Medium");
        assert_eq!(n.props.font_size(), 22.0);
        assert_eq!(*n.props.color(), ColorRef::Custom([255, 255, 255, 255]));
        assert_eq!(page_of(&p, id), Some(page));
        // A bar without a title has no Text.
        set_text(p.pages[0].app_bar.as_mut().unwrap(), "");
        let home = p.pages[0].id;
        assert_eq!(ensure(&mut p, home), None);
    }

    /// The exported page writes the title as its Text: its settings (gradient, shadows with their colour, max lines,
    /// selectable…); a bar without its Text keeps the code it had.
    #[test]
    fn the_title_is_exported_as_its_text() {
        let mut p = project();
        let before = crate::export::codegen::widgets_page_file(&p, &p.pages[1]).text;
        assert!(before.contains("title: Text('Page Title', style: "), "{before}");
        let page = p.pages[1].id;
        let id = ensure(&mut p, page).unwrap();
        let n = p.pages[1].find_in_slots_mut(id).unwrap();
        n.props.button_mut().text_shadows = vec![[2.0, 3.0, 4.0]];
        n.props.button_mut().text_shadow_colors = vec![ColorRef::theme("Secondary Text")];
        *n.props.max_lines_mut() = 2;
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[1]).text;
        let title = &code[code.find("title: ").unwrap()..];
        assert!(title.starts_with("title: Text(") && title.contains("'Page Title'") && title.contains("maxLines: 2"), "{code}");
        assert!(title.contains("fontSize: 22.0") && title.contains("shadows: [Shadow(color: ") && !title[..title.find("actions:").unwrap()].contains("0x40000000"), "{code}");
        crate::core::model::set_text_gradient(&mut p.pages[1].find_in_slots_mut(id).unwrap().props, true);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[1]).text;
        assert!(code.contains("title: GradientText(") && code.contains("simple_gradient_text"), "{code}");
    }

    /// The canvas draws the title's own text, « [Text Widget] » while it is empty.
    #[test]
    fn an_empty_title_shows_text_widget_on_the_canvas() {
        let mut p = project();
        let page = p.pages[1].id;
        let id = ensure(&mut p, page).unwrap();
        *p.pages[1].find_in_slots_mut(id).unwrap().props.text_mut() = String::new();
        sync(p.pages[1].app_bar.as_mut().unwrap());
        assert!(has_title(p.pages[1].app_bar.as_ref().unwrap()), "an empty Text stays the title");
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let mut drawn = None;
        let _ = ctx.run(Default::default(), |_| {});
        let _ = ctx.run(Default::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            drawn = paint(&painter, &p, p.pages[1].app_bar.as_ref().unwrap(), egui::pos2(10.0, 10.0), egui::Align2::LEFT_TOP, 1.0, false, egui::Color32::WHITE);
        });
        assert!(drawn.is_some_and(|r| r.width() > 50.0));
    }

    /// The page written in the agent's Dart and read back keeps its title Text whole.
    #[test]
    fn the_title_widget_survives_the_dart_round_trip() {
        let mut p = project();
        let page = p.pages[1].id;
        let id = ensure(&mut p, page).unwrap();
        *p.pages[1].find_in_slots_mut(id).unwrap().props.selectable_mut() = true;
        let text = crate::ai::dsl::page_to_dart(&p, &p.pages[1]);
        let (back, _) = crate::ai::dsl::page_from_dart(&text, &p, Some(page)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        assert_eq!(back.app_bar, p.pages[1].app_bar, "{text}");
    }

    /// `FULLAPP_TITLE_SAMPLE=<file> cargo test write_title_sample -- --ignored`: a project whose titles use every
    /// setting of the Text (one page each: shadows and max lines, a gradient, auto size, animate changes and
    /// selectable), to export and analyse with Flutter.
    #[test]
    #[ignore]
    fn write_title_sample() {
        let Ok(path) = std::env::var("FULLAPP_TITLE_SAMPLE") else { return };
        let mut p = crate::core::model::project_from_template("Blank", "titles");
        for name in ["ShadowPage", "GradientPage", "AutoPage", "AnimatedPage"] { p.pages.push(crate::core::model::page_from_template("Blank", name)); }
        for i in 0..p.pages.len() {
            let page = p.pages[i].id;
            let id = ensure(&mut p, page).unwrap();
            let n = p.pages[i].find_in_slots_mut(id).unwrap();
            match i {
                1 => {
                    n.props.button_mut().text_shadows = vec![[2.0, 2.0, 2.0]];
                    n.props.button_mut().text_shadow_colors = vec![ColorRef::theme("Secondary Text")];
                    *n.props.max_lines_mut() = 1;
                    *n.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
                    *n.props.italic_mut() = true;
                }
                2 => crate::core::model::set_text_gradient(&mut n.props, true),
                3 => { *n.props.auto_size_mut() = true; *n.props.min_font_size_mut() = Some(12.0); }
                4 => { *n.props.text_animation_mut() = Some(Default::default()); *n.props.selectable_mut() = true; *n.props.text_mut() = String::new(); }
                _ => {}
            }
            sync(p.pages[i].app_bar.as_mut().unwrap());
        }
        std::fs::write(path, crate::core::model::project_to_json(&p)).unwrap();
    }

    /// The Text is saved with the project and read back, the older fields following it.
    #[test]
    fn the_title_widget_is_saved_and_read_back() {
        let mut p = project();
        let page = p.pages[1].id;
        let id = ensure(&mut p, page).unwrap();
        {
            let n = p.pages[1].find_in_slots_mut(id).unwrap();
            *n.props.text_mut() = "Hello".into();
            *n.props.selectable_mut() = true;
            *n.props.color_mut() = ColorRef::theme("Primary Text");
            n.inspector.testing_key = "title-key".into();
        }
        sync(p.pages[1].app_bar.as_mut().unwrap());
        let bar = p.pages[1].app_bar.as_ref().unwrap();
        assert_eq!((bar.title.as_str(), bar.title_style.as_str(), &bar.text_color), ("Hello", "Headline Medium", &ColorRef::theme("Primary Text")));
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        let n = find(&back.pages[1], id).unwrap();
        assert_eq!(n.props.text(), "Hello");
        assert!(n.props.selectable());
        assert_eq!(n.inspector.testing_key, "title-key");
        assert_eq!(back.pages[1].app_bar, p.pages[1].app_bar);
    }
}
