//! Left side: the icon rail and the panel it opens (palette, pages and tree, theme, data...).

use crate::editor::property::inspector::Fresh;
use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
use crate::render::{icon_glyph, ICON_NAMES};
use egui::{vec2, Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, StrokeKind, Ui};
use crate::ai::builder::AiBuilder;
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::canvas::page_overview::PageOverview;
use crate::editor::left::palette::PaletteState;
use crate::editor::data::schema::SchemaUi;

#[derive(Default)]
pub struct LeftPanel {
    pub tree_query: String,
    pub search_query: String,
    pub media_query: String,
}

// Original icon fonts, with the main menu glyphs matched to editor captures.
const RAIL_EDGE: Color32 = Color32::from_rgb(0x2B, 0x2E, 0x31);
const RAIL: &[(LeftTab, &str, char, &str)] = &[
    (LeftTab::Palette, "flutterflow-icons", '\u{e959}', "Widget Palette (Tab+1)"),
    (LeftTab::Pages, "flutterflow-icons", '\u{e919}', "File Explorer & Widget Tree (Tab+2)"),
    (LeftTab::Search, "flutterflow-icons", '\u{e998}', "Search (Tab+3)"),
    // Tooltips as the original shows them (captures 11..24); its rail has no Custom Code tab.
    (LeftTab::Storyboard, "flutterflow-icons", '\u{e9b7}', "Storyboard (Tab+4)"),
    (LeftTab::TestMode, "material", '\u{eedd}', "Test Mode (Tab+5)"),
    (LeftTab::Firestore, "flutterflow-icons", '\u{e902}', "Firestore (Tab+6)"),
    (LeftTab::DataTypes, "flutterflow-icons", '\u{e9c5}', "Data Types (Tab+7)"),
    (LeftTab::AppState, "flutterflow-icons", '\u{e938}', "App Values (Tab+8)"),
    (LeftTab::ApiCalls, "flutterflow-icons", '\u{e909}', "API Calls (Tab+9)"),
    (LeftTab::Media, "flutterflow-icons", '\u{e968}', "Media Assets"),
    (LeftTab::CloudFunctions, "material", '\u{ef5f}', "Cloud Functions"),
    (LeftTab::TestPilot, "material", '\u{ee4c}', "Tests"),
    (LeftTab::AiAgents, "material", '\u{f3a8}', "Agents"),
    (LeftTab::AppEvents, "flutterflow-icons", '\u{e9aa}', "App Events"),
];

pub fn rail(app: &mut FlowApp, ui: &mut Ui) {
    // The first icon 23 below the bar (68 in a 1600 × 1000 window, 37 to the next), as the original's.
    ui.add_space(7.0);
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().id_salt("rail_scroll").max_height((ui.available_height() - 112.0).max(100.0)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let separated = explorer_separated(ui.ctx());
            for (tab, font, glyph, tip) in RAIL {
                // Separate views: File Explorer and Widget Tree each have their icon (03-vue-separee/02, 03).
                if *tab == LeftTab::Pages && separated {
                    rail_button(app, ui, *tab, font, '\u{e914}', "File Explorer (Tab+2)");
                    rail_button(app, ui, *tab, font, *glyph, "Widget Tree (Tab+3)");
                    continue;
                }
                rail_button(app, ui, *tab, font, *glyph, tip);
                if *tab == LeftTab::Search { ui.add_space(6.0); ui.separator(); ui.add_space(6.0); }
            }
        });
        // Theme, Settings and the account 128, 90 and 55 above the column's end (872, 910, 945 in a 1000 window).
        let rest = ui.available_height() - 116.0;
        ui.add_space(rest.max(0.0));
        rail_button(app, ui, LeftTab::Theme, "material", '\u{f24f}', "Theme Settings");
        rail_button(app, ui, LeftTab::Settings, "flutterflow-icons", '\u{e903}', "Settings and Integrations");
        let (r, user) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
        if user.hovered() { ui.painter().rect_filled(r, 8, CARD_FILL); }
        ui.painter().circle_filled(r.center(), 14.0, Color32::from_rgb(15, 16, 17));
        let name = app.dashboard.profile_name.clone();
        let short: String = name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase();
        ui.painter().text(r.center(), Align2::CENTER_CENTER, &short,
            FontId::new(15.0, egui::FontFamily::Name("storyboard-bold".into())), Color32::WHITE);
        if user.clicked() { app.dashboard.user_menu = !app.dashboard.user_menu; }
        crate::dashboard::user_menu(app, ui, egui::pos2(r.right() + 1.0, r.bottom()), Align2::LEFT_BOTTOM);
    });
}

fn rail_button(editor: &mut Editor, ui: &mut Ui, tab: LeftTab, font: &str, glyph: char, tip: &str) {
    let (r, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("rail_control",tip)),r));
    let tree_only = ui.ctx().data_mut(|data| data.get_temp::<bool>(egui::Id::new("widget_tree_only")).unwrap_or(false));
    let active = editor.left == tab || (tab == LeftTab::Palette && editor.left == LeftTab::Components);
    let separated = explorer_separated(ui.ctx());
    let on = active && (tab != LeftTab::Pages || !separated || tree_only == tip.starts_with("Widget Tree"));
    // The open tab: the cards' fill and a 2b2e31 edge (FlutterFlow 7.2.44, 01-pages/01).
    if on {
        ui.painter().rect(r, CornerRadius::same(8), CARD_FILL, Stroke::new(1.0, RAIL_EDGE), StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(8), CARD_FILL);
    }
    let col = if on { Color32::WHITE } else if resp.hovered() { TEXT } else { MUTED };
    ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, FontId::new(18.0, egui::FontFamily::Name(font.into())), col);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tip));
    // Right of the icon, centred on it (01-pages/02, 03-vue-separee/02-03).
    tip_at(ui, &resp, tip, egui::pos2(r.right() + 8.0, r.center().y), Align2::LEFT_CENTER, 365.0);
    if resp.clicked() {
        // The palette's icon docks a detached palette (01-palette/104-palette-rattachee).
        if tab == LeftTab::Palette { crate::editor::left::palette::dock(ui.ctx()); }
        editor.left = tab;
        if tab != LeftTab::Pages { crate::editor::code::file_editor::close(editor); }
        if tab == LeftTab::Pages { ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("widget_tree_only"), separated && tip.starts_with("Widget Tree"))); }
    }
    // 37 points from one tab to the next (68, 105, 142… in the original's captures).
    ui.add_space(5.0);
}

#[cfg(test)]
mod tree_rows_tests {
    use super::*;

    #[test]
    fn guide_lines_go_on_until_the_last_row_of_their_level() {
        assert_eq!(guide_lines(&[0, 1, 2, 2, 1, 2]),
            vec![vec![], vec![true], vec![true, true], vec![true, false], vec![false], vec![false, false]]);
    }

    fn rows(app: &FlowApp, ctx: &egui::Context, page: &Page) -> Vec<(usize, String)> {
        tree_rows(app, ctx, &page.root, Some(page), "").into_iter().map(|(depth, row)| (depth, match row {
            TreeRow::Root => "page".to_string(),
            TreeRow::Widget(n, branch) => branch.map(|(label, _)| label.to_string()).unwrap_or_else(|| n.kind.label().to_string()),
            TreeRow::Element(label) => label.to_string(),
            TreeRow::Branch(_, content, label, shown) => format!("{label} {} {shown}", content.kind.label()),
            TreeRow::Cell(cell) => format!("DataTableCell {}", cell.kind.label()),
        })).collect()
    }

    /// VocoStar in FlutterFlow 7.2.44: the AppBar first (UserLibrary, capture 01), last when made from a template
    /// (SettingsUser, capture 13); a Conditional Builder's branches as If and Else above their widgets.
    #[test]
    fn the_tree_lists_the_app_bar_and_a_builders_branches_as_flutterflow() {
        let ctx = egui::Context::default();
        let app = FlowApp::for_test_sample(&ctx);
        let mut page = Page::new("UserLibrary");
        page.app_bar = Some(AppBar { title: String::new(), ..AppBar::default() });
        let builder = Node::new(Kind::ConditionalBuilder).with(|p| { p.spec.insert("cb_show".into(), "1".into()); })
            .kids(vec![Node::new(Kind::Container), Node::new(Kind::Text)]);
        page.root = Node::new(Kind::Column).kids(vec![builder]);
        assert_eq!(rows(&app, &ctx, &page), [(0, "page"), (1, "AppBar"), (1, "Column"), (2, "ConditionalBuilder"),
            (3, "If Container false"), (4, "Container"), (3, "Else Text true"), (4, "Text")].map(|(d, s)| (d, s.to_string())));
        page.app_bar.as_mut().unwrap().template = "BACK_BUTTON_LEFT_TITLE".into();
        page.app_bar.as_mut().unwrap().title = "Settings".into();
        let listed = rows(&app, &ctx, &page);
        assert_eq!(listed[listed.len() - 2..], [(1, "AppBar".to_string()), (2, "Text".to_string())]);
    }

    /// A RichText's spans show while the RichText (or a span) is selected: beside a newly added Image the original's
    /// RichText row is folded (25-image/01); its own capture (24-richtext/01) and a selected span (24-richtext/08) show
    /// them.
    #[test]
    fn rich_text_spans_show_while_the_rich_text_or_one_of_its_spans_is_selected() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let rich = Node::new(Kind::RichText).kids(vec![Node::new(Kind::RichTextSpan), Node::new(Kind::RichTextSpan)]);
        let (rich_id, span_id) = (rich.id, rich.children[1].id);
        let mut page = Page::new("SecondPage");
        page.root = Node::new(Kind::Column).kids(vec![rich, Node::new(Kind::Image)]);
        let image_id = page.root.children[1].id;
        let names = |app: &FlowApp| rows(app, &ctx, &page).into_iter().map(|(_, row)| row).collect::<Vec<_>>();
        app.selected = Some(image_id);
        assert_eq!(names(&app), ["page", "Column", "RichText", "Image"]);
        app.selected = Some(rich_id);
        assert_eq!(names(&app), ["page", "Column", "RichText", "RichTextSpan", "RichTextSpan", "Image"]);
        app.selected = Some(span_id);
        assert_eq!(names(&app), ["page", "Column", "RichText", "RichTextSpan", "RichTextSpan", "Image"]);
        // The chevron opens a folded RichText until it is folded again.
        app.selected = Some(image_id);
        set_spans_open(&ctx, rich_id, true);
        assert_eq!(names(&app), ["page", "Column", "RichText", "RichTextSpan", "RichTextSpan", "Image"]);
        set_spans_open(&ctx, rich_id, false);
        assert_eq!(names(&app), ["page", "Column", "RichText", "Image"]);
    }
}

#[cfg(test)]
mod rail_tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    #[test]
    fn palette_counts_and_search_match_the_actual_tiles() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            app.left = LeftTab::Palette;
            for list in [false, true] {
                app.palette.list = list;
                for (query, summary, tile, absent) in [
                    ("", "79 widgets · 4 page elements", "Text", ""),
                    // Fuzzy as the original (palette_search scorer): near names stay in.
                    (" datatable ", "2 widgets · 0 page elements", "DataTable", "PaginatedDataTable"),
                    ("Form Validation", "1 widget · 0 page elements", "Form Validation", ""),
                    ("drawer", "4 widgets · 2 page elements", "EndDrawer", "☰ Nav Bar Item"),
                    ("AppBar", "2 widgets · 1 page element", "AppBar", ""),
                    ("HtmlView", "1 widget · 0 page elements", "ListView", "HtmlView"),
                    ("ChatPage", "2 widgets · 0 page elements", "Chart", "ChatPage"),
                    ("ChatPreview", "1 widget · 0 page elements", "Chart", "ChatPreview"),
                    ("Placeholder", "1 widget · 0 page elements", "PlacePicker", "Placeholder"),
                    ("Flex", "6 widgets · 1 page element", "Flex", ""),
                    ("Shader", "9 widgets · 0 page elements", "ShaderWrapper", ""),
                ] {
                    app.palette.query = query.into();
                    for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
                    let output = frame(&ctx, &mut app, size, vec![]);
                    let visible: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if shape.clip_rect.contains(text.pos)
                            && text.pos.x > 48.0 && text.pos.x < 380.0 => Some(text.galley.job.text.as_str()),
                        _ => None,
                    }).collect();
                    // The original shows no count line; the count itself stays right.
                    assert_eq!(palette_summary(query), summary);
                    assert!(!visible.contains(&summary), "Count shown at {size:?}: {query}: {visible:?}");
                    assert!(visible.contains(&tile), "Missing tile at {size:?}: {query}: {visible:?}");
                    // The search input also contains the query; only test an absent
                    // tile label when it differs from that input's full text.
                    if !absent.is_empty() && absent != query { assert!(!visible.contains(&absent)); }
                }
            }
        }
    }

    #[test]
    fn explorer_filters_and_palette_tiles_work_through_the_editor() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            app.left = LeftTab::Pages;
            let page = app.project.pages.last().unwrap().clone();
            click(&ctx, &mut app, size, &page.name);
            assert!(app.editing == Editing::Page(page.id));
            click(&ctx, &mut app, size, "\u{e915}");
            assert_eq!(ctx.data_mut(|data| data.get_temp::<usize>(egui::Id::new("file_explorer_scope"))), Some(2));
            app.left = LeftTab::Palette;
            let before = app.root().unwrap().children.len();
            let text_count = |app: &FlowApp| { fn texts(n: &Node) -> usize { usize::from(n.kind == Kind::Text) + n.children.iter().map(texts).sum::<usize>() } texts(app.root().unwrap()) };
            let texts_before = text_count(&app);
            // As in the original (panels/01-palette steps 19, 20), a click on a tile adds nothing;
            // dragging it onto the page does.
            click(&ctx, &mut app, size, "Text");
            assert_eq!(app.root().unwrap().children.len(), before);
            let output = frame(&ctx, &mut app, size, vec![]);
            let start = output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == "Text" && s.clip_rect.contains(t.pos) => Some(t.pos + vec2(t.galley.size().x / 2.0, -14.0)),
                _ => None,
            }).expect("Text tile");
            let canvas = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_body"))).expect("canvas body");
            let end = canvas.center_top() + vec2(0.0, 40.0);
            let press = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), press(start, true)]);
            for step in 1..=12 {
                let pos = start + (end - start) * (step as f32 / 12.0);
                frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(pos)]);
            }
            assert!(matches!(egui::DragAndDrop::payload::<DragItem>(&ctx).as_deref(), Some(DragItem::New(Kind::Text))), "the drag carries the Text tile");
            frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(end), press(end, false)]);
            frame(&ctx, &mut app, size, vec![]);
            assert_eq!(text_count(&app), texts_before + 1);
            assert!(app.selected_node().is_some_and(|n| n.kind == Kind::Text));
        }
    }

    #[test]
    fn project_search_finds_component_children_and_custom_code() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Search;
        let root = Node::new(Kind::Text).with(|props| *props.text_mut() = "needle".into());
        let node_id = root.id;
        let component_id = new_id();
        app.project.setup().components.push(Component { id: component_id, name: "SearchFixture".into(), root });
        // The original finds pages, components, state and fonts by name, not widget contents.
        let _ = node_id;
        app.left_panel.search_query = "SearchFix".into();
        click(&ctx, &mut app, [1600.0, 1000.0], "SearchFixture");
        assert!(app.editing == Editing::Component(component_id));
        app.left_panel.search_query = "needle".into();
        let code_index = app.project.custom_code.len();
        app.project.setup().custom_code.push(crate::editor::data::sources::SourceFile { name: "needleAction".into(), ..Default::default() });
        click(&ctx, &mut app, [1600.0, 1000.0], "needleAction");
        assert!(app.left == LeftTab::CustomCode);
        assert_eq!(app.schema.code_sel, code_index);
        app.left = LeftTab::Search;
        app.left_panel.search_query.clear();
        let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.job.text == "Find anything in your project")));
    }

    #[test]
    fn recovered_grid_and_search_messages_use_the_original_rules() {
        use crate::editor::left::palette::palette_columns;
        use crate::verified::PALETTE_TILE_ASPECT;
        assert_eq!(palette_columns(270.0), 3);
        assert_eq!(palette_columns(359.0), 3);
        assert_eq!(palette_columns(360.0), 4);
        assert_eq!(palette_columns(450.0), 5);
        assert_eq!(PALETTE_TILE_ASPECT, 1.15);

        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Search;
        app.left_panel.search_query = " UnknownWidget ".into();
        // With Design on, the query is always offered as a Hardcoded Font (panels/03-search/05);
        // without it a search can find nothing.
        for all in [false] {
            ctx.data_mut(|data| data.insert_temp(egui::Id::new("project_search_filters"),
                [true, false, true, true, true]));
            let output = frame(&ctx, &mut app, [1100.0, 700.0], vec![]);
            let expected = no_search_matches("UnknownWidget", all);
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.job.text == expected)));
            let message = output.shapes.iter().find(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.job.text == expected)).unwrap();
            let bounds = message.shape.visual_bounding_rect();
            assert!(bounds.left() >= 70.0 && bounds.right() <= 400.0,
                "Search message must stay inside the panel: {bounds:?}");
        }
    }

    #[test]
    fn primary_menu_keeps_components_in_the_file_explorer() {
        assert!(!super::RAIL.iter().any(|(tab, _, _, _)| *tab == super::LeftTab::Components),
            "Components already live in the file explorer and widget palette");
        let mut tabs = std::collections::HashSet::new();
        for (tab, _, _, label) in super::RAIL {
            assert!(tabs.insert(format!("{tab:?}")), "Duplicate menu entry {label}");
        }
    }

    #[test]
    fn explorer_search_keeps_native_folders_folded_and_pages_found() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            app.left = LeftTab::Pages;
            crate::editor::code::file_editor::open(&mut app.schema, &mut app.editor, crate::editor::code::file_editor::MAIN);
            let page_name = app.project.pages[0].name.clone();
            let visible = |output: &egui::FullOutput, label: &str| output.shapes.iter().any(|shape|
                matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label
                    && text.pos.x > 48.0 && text.pos.x < 380.0 && text.pos.y > 128.0
                    && shape.clip_rect.contains(text.pos + text.galley.size()/2.0)));
            // Pages outside folders sit at the root, as in the original (panels/02-explorer/00-page).
            for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
            assert!(visible(&frame(&ctx, &mut app, size, vec![]), &page_name));
            app.left_panel.tree_query = page_name.to_lowercase();
            for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
            assert!(visible(&frame(&ctx, &mut app, size, vec![]), &page_name));
            app.left_panel.tree_query.clear();
            // Android starts folded and a search leaves it so, its row still listed (FlutterFlow 7.2.44,
            // 01-pages/39: « dart » leaves main.dart folded).
            app.left_panel.tree_query = "androidmanifest".into();
            for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
            let output = frame(&ctx, &mut app, size, vec![]);
            assert!(!visible(&output, "AndroidManifest.xml") && visible(&output, "Android"));
            app.left_panel.tree_query.clear();
            assert!(!visible(&frame(&ctx, &mut app, size, vec![]), "AndroidManifest.xml"));
        }
    }

    #[test]
    fn original_menu_icons_and_brand_have_registered_glyphs() {
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts_mut(|fonts| {
                for (_, family, glyph, label) in super::RAIL {
                    let font = egui::FontId::new(18.0, egui::FontFamily::Name((*family).into()));
                    assert!(fonts.has_glyph(&font, *glyph), "Missing icon for {label}");
                }
                let font = egui::FontId::new(23.0, egui::FontFamily::Name("flutterflow-icons".into()));
                assert!(fonts.has_glyphs(&font, "\u{e903}\u{e9ba}"));
                let material = egui::FontId::new(21.0, egui::FontFamily::Name("material".into()));
                for glyph in ['\u{f24f}', '\u{eff6}', '\u{ef7f}', '\u{f00d}', '\u{efaa}', '\u{f102}', '\u{f4aa}'] { assert!(fonts.has_glyph(&material, glyph)); }
            });
        });
    }
}

/// Material Icons code points, outlined style, read from the font's own glyph names (`<name>_outlined` in its CFF
/// charset, mapped through its cmap). The icon names are the ones the original lists in its icon picker, e.g.
/// `data_object` 0x4071380, `auto_awesome` 0x41aea00, `science` 0x4017cd0, `campaign` 0x432cd90.
pub fn material_icon(name: &str) -> Option<char> {
    let cp = match name {
        "add_box" => 0xee3c,
        "account_tree" => 0xee36,
        "search" => 0xf34b,
        "widgets" => 0xf4c7,
        "build" => 0xef06,
        "grid_view" => 0xf0d7,
        "hourglass_top" => 0xf113,
        "bolt" => 0xeedd,
        "storage" => 0xf3ec,
        "data_object" => 0xf05e0,
        "api" => 0xee7b,
        "campaign" => 0xef27,
        "auto_awesome" => 0xeea9,
        "close" => 0xef5a,
        "open_in_new" => 0xf242,
        "add" => 0xee47,
        "dock" => 0xefe0,
        "dock_left" => 0xf078,
        "dock_right" => 0xf154,
        "science" => 0xf33d,
        "perm_media" => 0xf272,
        "palette" => 0xf24f,
        "settings" => 0xf36e,
        "settings_suggest" => 0xf373,
        "web_asset" => 0xf4c0,
        "route" => 0xf0658,
        "folder" => 0xf091,
        "smart_toy" => 0xf3a8,
        "info" => 0xf128,
        "school" => 0xf33c,
        "group" => 0xf0d9,
        "local_fire_department" => 0xf17a,
        "translate" => 0xf45e,
        "devices" => 0xefbb,
        "verified_user" => 0xf47d,
        "extension" => 0xf03f,
        "tune" => 0xf466,
        "lock" => 0xf197,
        "notifications" => 0xf237,
        "rocket_launch" => 0xf0653,
        "language" => 0xf14f,
        "inventory" => 0xf135,
        "link" => 0xf169,
        "analytics" => 0xee74,
        "payments" => 0xf266,
        "code" => 0xef66,
        "play_circle" => 0xf2b1,
        "map" => 0xf1ae,
        "ads_click" => 0xf05b5,
        _ => return None,
    };
    char::from_u32(cp)
}

pub fn panel(app: &mut FlowApp, ui: &mut Ui) {
    // Inter and the original icon font match the supplied builder captures.
    for font in ui.style_mut().text_styles.values_mut() {
        font.family = egui::FontFamily::Name("storyboard".into());
    }
    ui.style_mut().visuals.override_text_color = Some(MUTED);
    if app.left == LeftTab::Pages {
        pages_and_tree(&mut app.ai, &mut app.schema, &mut app.left_panel, &mut app.page_overview, &mut app.editor, ui);
        return;
    }
    if matches!(app.left, LeftTab::Palette | LeftTab::Components) {
        palette(&mut app.schema, &mut app.canvas, &mut app.left_panel, &mut app.palette, &mut app.editor, ui);
        return;
    }
    // The Theme panel's card: its texts start 12 points in and 20 under the card's edge (captures 15-theme).
    let margin = if app.left == LeftTab::Theme { egui::Margin { left: 12, right: 12, top: 20, bottom: 10 } } else { egui::Margin::same(10) };
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(ui.available_height());
        match app.left {
            LeftTab::Palette => palette(&mut app.schema, &mut app.canvas, &mut app.left_panel, &mut app.palette, &mut app.editor, ui),
            LeftTab::Pages => {},
            LeftTab::Search => search(&mut app.schema, &mut app.left_panel, &mut app.editor, ui),
            LeftTab::Components => components(&mut app.schema, &mut app.canvas, &mut app.left_panel, &mut app.palette, &mut app.editor, ui),
            LeftTab::Storyboard => crate::editor::canvas::storyboard::side_panel(&mut app.story, &mut app.canvas, &mut app.editor, ui),
            LeftTab::DataTypes => crate::editor::data::schema::data_schema(&mut app.schema, &mut app.editor, ui),
            LeftTab::AppState => crate::editor::data::schema::app_values(&mut app.schema, &mut app.editor, ui),
            LeftTab::ApiCalls => crate::editor::data::schema::api_calls(&mut app.schema, &mut app.editor, ui),
            LeftTab::AppEvents => crate::editor::data::schema::app_events(&mut app.schema, &mut app.editor, ui, false),
            LeftTab::AiAgents => crate::editor::data::schema::ai_agents(&mut app.schema, &mut app.editor, ui),
            LeftTab::TestPilot => crate::editor::data::schema::test_pilot(&mut app.schema, &mut app.editor, ui, false),
            LeftTab::Media => media(&mut app.left_panel, &mut app.editor, ui),
            LeftTab::Theme => theme(&mut app.schema, &mut app.canvas, &mut app.editor, ui),
            LeftTab::Settings => settings(app, ui),
            LeftTab::Firestore | LeftTab::CloudFunctions | LeftTab::CustomCode | LeftTab::TestMode => {},
        }
    });
}

/// Older panel/navigation call sites. Widget icons always carry an explicit family.
fn panel_icon(glyph: char) -> crate::render::widget_icons::WidgetIcon {
    let family = match glyph {
        '\u{e806}' => "legacy-widget-icons",
        '\u{e800}' => "widget-tree-icons",
        // Lucide layout-template, swatch-book and picture-in-picture: the palette's Templates and Theme
        // widgets tabs and "Detach palette" (panels/01-palette/00-page.png).
        '\u{e207}' | '\u{e59f}' | '\u{e3ae}' => "lucide-light",
        glyph if glyph as u32 >= 0xee00 => "material",
        _ => "flutterflow-icons",
    };
    crate::render::widget_icons::WidgetIcon::new(family, glyph)
}

fn paint_icon(ui: &Ui, center: egui::Pos2, glyph: char, size: f32, color: Color32) {
    panel_icon(glyph).paint(ui.painter(), center, size, color);
}

fn icon_button(ui: &mut Ui, glyph: char, tip: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("explorer_control",tip)),rect));
    if selected || response.hovered() {
        ui.painter().rect_filled(rect, 6, PANEL2);
    }
    if glyph == '\u{e933}' {
        ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, BORDER), StrokeKind::Inside);
    }
    paint_icon(ui, rect.center(), glyph, 16.0, if selected { TEXT } else { MUTED });
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, tip));
    response.on_hover_text(tip)
}



pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str) {
    // An × clears a search that has text (panels/01-palette/31-search-tex).
    let field = fullapp_ui::search_box(ui, text, hint);
    let response = &field.inner;
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("search_box_rect", hint)), response.rect));
    if hint == "Search variables" && ui.ctx().data_mut(|data|data.remove_temp::<bool>(egui::Id::new("variable_search_autofocus"))).unwrap_or(false) {
        response.request_focus();
    }
    // A field asked to take the focus as it opens (the palette « Add a child to this widget » opens).
    // (Kept until the field has it: a new popup's first frame only measures it.)
    let autofocus = egui::Id::new(("search_autofocus", hint));
    if ui.ctx().data_mut(|data| data.get_temp::<bool>(autofocus)).unwrap_or(false) {
        if response.has_focus() { ui.ctx().data_mut(|data| data.remove::<bool>(autofocus)); } else { response.request_focus(); }
    }
    if hint == "Search variables" && response.has_focus() {
        ui.painter().rect_stroke(field.response.rect, 8, Stroke::new(1.0, ACCENT_HI), StrokeKind::Inside);
    }
}

fn header(ui: &mut Ui, title: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong().size(15.0).color(TEXT));
    });
    ui.add_space(6.0);
}

// ---------------------------------------------------------------- palette

/// The palette in this column (crate::editor::left::palette).
fn palette(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui) {
    crate::editor::left::palette::panel(schema, canvas, left_panel, palette, editor, ui);
}

/// "Request a Widget" (panels/01-palette/32-request-widget): Describe your Widget, Cancel, Submit.
/// Submitting goes to FlutterFlow's servers, so Submit stays off here.
pub fn request_widget_dialog(ctx: &egui::Context) {
    let id = egui::Id::new(REQUEST_WIDGET);
    let Some(mut text) = ctx.data(|d| d.get_temp::<String>(id)) else { return };
    let mut close = false;
    let frame = egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(20));
    egui::Modal::new(egui::Id::new("request_widget_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(490.0);
        ui.label(RichText::new("Request a Widget").font(FontId::new(14.0, crate::render::bold_family())).color(TEXT));
        ui.add_space(14.0);
        ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut text).hint_text("Describe your Widget").vertical_align(egui::Align::Center));
        ui.add_space(12.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_enabled(false, egui::Button::new(RichText::new("Submit").color(Color32::WHITE)).fill(ACCENT).corner_radius(8).min_size(vec2(84.0, 34.0)))
                .on_disabled_hover_text("Requests go to FlutterFlow's servers.");
            if ui.add(egui::Button::new("Cancel").fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).min_size(vec2(84.0, 34.0))).clicked() { close = true; }
        });
    });
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ctx.data_mut(|d| d.remove::<String>(id)); } else { ctx.data_mut(|d| d.insert_temp(id, text)); }
}

const REQUEST_WIDGET: &str = "request_widget_text";

/// « + Request Widget »: the « Request a Widget » dialog.
pub fn open_request_widget(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(REQUEST_WIDGET), String::new()));
}

/// Dropping a page element turns it on for the page being edited (crate::editor::left::page_elements: a 2nd AppBar is refused).
pub fn add_page_element(editor: &mut Editor, key: &str) {
    if let Some(refused) = crate::editor::left::page_elements::add(editor, key) { editor.toast(refused); }
}

// ---------------------------------------------------------------- pages and tree

/// The left panel's width in a window `window` wide: the original narrows it with the window, its card's edge at 421
/// in 1500 (orig/08-custom-items/03) and at 372 in 1342 (evidence/vocostar-panels-20261120/flutterflow/01).
pub fn panel_width(window: f32) -> f32 {
    (380.0 - (1500.0 - window).max(0.0) * 50.0 / 158.0).max(260.0)
}

/// The File Explorer and Widget Tree cards as FlutterFlow Studio 7.2.44 draws them (evidence/parite/explorer, project
/// mytesta, 1600 × 1000): two cards 8 apart sharing the column (45-501 and 509-966), 16181b with a 2e333a edge, 12 round.
pub const CARD_FILL: Color32 = fullapp_ui::control::PANEL;
pub const CARD_EDGE: Color32 = fullapp_ui::control::SWITCH_OFF;
const EXPLORER_CARD_GAP: f32 = 8.0;
/// The explorer card's width in a 1600-point window (card 52-372): the left column's width for this tab.
pub const EXPLORER_PANEL_WIDTH: f32 = 330.0;
/// The segmented scopes' well, the search field's edge and its edge with the focus or a query.
const SCOPE_WELL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const SEARCH_EDGE: Color32 = Color32::from_rgb(0x21, 0x25, 0x29);
const SEARCH_FOCUS: Color32 = Color32::from_rgb(0x60, 0x54, 0xF0);
const BUTTON_HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
const PLUS_GLYPH: Color32 = Color32::from_rgb(0x8B, 0x95, 0x9D);
const GRID_GLYPH: Color32 = Color32::from_rgb(0x56, 0x5D, 0x64);
const GRID_GLYPH_HOVER: Color32 = Color32::from_rgb(0x90, 0x95, 0x99);
const LUCIDE_SEARCH: char = '\u{e151}';
const LUCIDE_X: char = '\u{e1b2}';
const LUCIDE_PLUS: char = '\u{e13d}';
const LUCIDE_LAYOUT_GRID: char = '\u{e0ff}';
const LUCIDE_PIN: char = '\u{e259}';

/// Whether the explorer and the Widget Tree are separate views (rail: File Explorer, Widget Tree), and in that case
/// whether the Widget Tree is the one shown.
pub fn explorer_separated(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new("explorer_separated")).unwrap_or(false))
}
pub fn set_explorer_separated(ctx: &egui::Context, separated: bool) {
    ctx.data_mut(|d| { d.insert_temp(egui::Id::new("explorer_separated"), separated); d.insert_temp(egui::Id::new("widget_tree_only"), separated); });
}
fn widget_tree_only(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new("widget_tree_only")).unwrap_or(false))
}

/// A tooltip shown after the pointer rests on `response`, its box placed with `align` at `at` (the original places
/// each of this panel's tooltips its own way: under a tab, 13 under a button, right of a rail icon).
pub fn tip_at(ui: &Ui, response: &egui::Response, tip: &str, at: egui::Pos2, align: Align2, wrap: f32) {
    let since_id = response.id.with("tip-since");
    if !response.hovered() || tip.is_empty() || ui.input(|i| i.pointer.any_down()) { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let now = ui.input(|i| i.time);
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    fullapp_ui::control::tooltip_rich(ui.ctx(), at, align, response.id, &[(tip, fullapp_ui::control::TEXT)], wrap);
}

fn lucide(size: f32) -> FontId { fullapp_ui::control::lucide(size) }

/// A card of the column: its fill, edge and corners, and a child Ui on its inside (10 in).
fn panel_card(ui: &mut Ui, rect: egui::Rect, id: &str, add: impl FnOnce(&mut Ui, egui::Rect)) {
    ui.painter().rect(rect, 12, CARD_FILL, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect.shrink(10.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect()));
    add(&mut child, rect);
}

fn pages_and_tree(ai: &mut AiBuilder, schema: &mut SchemaUi, left_panel: &mut LeftPanel, page_overview: &mut PageOverview, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let separated = explorer_separated(&ctx);
    let area = ui.available_rect_before_wrap();
    // A file open (main.dart…) hides the Widget Tree: the explorer takes the whole column (captures 27-35).
    let (show_explorer, show_tree) = if separated { (!widget_tree_only(&ctx), widget_tree_only(&ctx)) } else { (true, !crate::editor::code::file_editor::active(editor)) };
    let split = if show_explorer && show_tree { (area.top() + (area.height() - EXPLORER_CARD_GAP) / 2.0).floor() } else { area.bottom() };
    if show_explorer {
        panel_card(ui, egui::Rect::from_min_max(area.min, egui::pos2(area.right(), split)), "explorer_card", |ui, card| file_explorer(schema, left_panel, page_overview, editor, ui, card));
    }
    if show_tree {
        let top = if show_explorer { split + EXPLORER_CARD_GAP } else { area.top() };
        panel_card(ui, egui::Rect::from_min_max(egui::pos2(area.left(), top), area.max), "tree_card", |ui, card| widget_tree(ai, schema, editor, ui, card));
    }
    ui.allocate_rect(area, Sense::hover());
}

/// A row of the "+" menu's submenus: a Lucide glyph, the label, a crown for paid features.
fn submenu_row(ui: &mut Ui, glyph: char, label: &str, enabled: bool, crown: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width().max(190.0), 32.0), if enabled { Sense::click() } else { Sense::hover() });
    let colour = if enabled { TEXT } else { MUTED };
    if enabled && response.hovered() { ui.painter().rect_filled(rect, 4, PANEL2); }
    if glyph != '\0' {
        ui.painter().text(rect.left_center() + vec2(14.0, 0.0), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    }
    ui.painter().text(rect.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(13.5), colour);
    if crown {
        ui.painter().text(rect.right_center() - vec2(14.0, 0.0), Align2::CENTER_CENTER, '\u{e1d6}'.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), crate::studio::ACCENT_HI);
    }
    if enabled { response } else { response.on_hover_cursor(egui::CursorIcon::NotAllowed) }
}

fn explorer_command(ui: &mut Ui, label: &str, glyph: char, submenu: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width().max(184.0), 32.0), Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 4, PANEL2); }
    paint_icon(ui, rect.left_center() + vec2(12.0, 0.0), glyph, 16.0, MUTED);
    ui.painter().text(rect.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, label,
        FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), TEXT);
    if submenu { ui.painter().text(rect.right_center() - vec2(10.0, 0.0), Align2::CENTER_CENTER,
        "›", FontId::proportional(16.0), MUTED); }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

/// The « + » menu as FlutterFlow Studio 7.2.44 draws it (01-palette/97…100-menu-plus): 195 wide, 5 below the button and
/// aligned on its left, rows of 32 (a glyph 19 in, the name 38 in, › 14 from the edge); a submenu 219 wide right
/// against it, opened by its row under the pointer. Escape leaves it open; a click elsewhere closes it.
pub fn add_menu(schema: &mut SchemaUi, left_panel: &mut LeftPanel, editor: &mut Editor, button: &egui::Response, anchor: egui::Rect) {
    let ctx = button.ctx.clone();
    let open_id = button.id.with("add_menu_open");
    let mut open = ctx.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if button.clicked() { open = !open; ctx.data_mut(|d| d.insert_temp(open_id, open)); return; }
    if !open { return; }
    let menu = egui::Rect::from_min_size(egui::pos2(anchor.left() + 1.0, anchor.bottom() + 4.0), vec2(198.0, 5.0 * 32.0 + 1.0));
    let sub_id = button.id.with("add_menu_sub");
    let mut sub: Option<usize> = ctx.data(|d| d.get_temp(sub_id));
    let mut close = false;
    let pointer = ctx.pointer_hover_pos();
    let rows = [("Add Page", '\u{e914}', true), ("Add Component", '\u{e915}', true), ("Add Custom Code", '\u{e92f}', true), ("Add Flow", '\u{e9b7}', false), ("Add Folder", '\u{f091}', false)];
    let sub_rect = |i: usize| -> egui::Rect {
        let n = if i == 2 { 4.0 } else { 4.0 };
        egui::Rect::from_min_size(egui::pos2(menu.right() - 2.0, menu.top() + 32.0 * i as f32), vec2(219.0, n * 32.0 + 1.0))
    };
    if let Some(p) = pointer {
        if let Some(i) = (0..5).find(|i| egui::Rect::from_min_size(egui::pos2(menu.left(), menu.top() + 32.0 * *i as f32), vec2(menu.width(), 32.0)).contains(p)) {
            sub = rows[i].2.then_some(i);
        } else if sub.is_some_and(|i| !sub_rect(i).contains(p)) && !menu.contains(p) {
            // The submenu stays while the pointer goes to it.
        }
    }
    ctx.data_mut(|d| match sub { Some(i) => d.insert_temp(sub_id, i), None => d.remove::<usize>(sub_id) });
    let edge = Color32::from_rgb(0x23, 0x27, 0x2C);
    let fill = CARD_FILL;
    let hover = Color32::from_rgb(0x23, 0x28, 0x2E);
    let text = Color32::from_rgb(0xE3, 0xE5, 0xE7);
    let font = FontId::new(13.0, egui::FontFamily::Name("storyboard".into()));
    egui::Area::new(button.id.with("add_menu_area")).order(egui::Order::Foreground).fixed_pos(menu.min).show(&ctx, |ui| {
        ui.set_clip_rect(ctx.content_rect());
        ui.painter().add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(70) }.as_shape(menu, 8));
        ui.painter().rect(menu, 8, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
        ui.allocate_rect(menu, Sense::hover());
        for (i, (label, glyph, more)) in rows.iter().enumerate() {
            let row = egui::Rect::from_min_size(egui::pos2(menu.left() + 1.0, menu.top() + 32.0 * i as f32 + 0.5), vec2(menu.width() - 2.0, 32.0));
            let response = ui.interact(row, button.id.with(("add_menu_row", i)), Sense::click());
            if response.hovered() || sub == Some(i) { ui.painter().rect_filled(row.shrink2(vec2(3.0, 1.0)), 6, hover); }
            // Add Folder: Lucide's folder-plus; the others the original's icon font.
            if i == 4 { ui.painter().text(egui::pos2(menu.left() + 19.0, row.center().y), Align2::CENTER_CENTER, '\u{e0d9}'.to_string(), lucide(15.0), MUTED); }
            else { paint_icon(ui, egui::pos2(menu.left() + 19.0, row.center().y), *glyph, 16.0, MUTED); }
            ui.painter().text(egui::pos2(menu.left() + 38.0, row.center().y), Align2::LEFT_CENTER, *label, font.clone(), text);
            if *more { ui.painter().text(egui::pos2(menu.right() - 14.0, row.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::CHEVRON_RIGHT.to_string(), lucide(14.0), MUTED); }
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *label));
            if response.clicked() && !more {
                if i == 3 {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::studio::dialogs::GALLERY_TAB), 2usize));
                    editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
                } else {
                    editor.file_editor.new_folder = Some((String::new(), false));
                }
                close = true;
            }
        }
    });
    if let Some(i) = sub {
        let rect = sub_rect(i);
        egui::Area::new(button.id.with("add_menu_sub_area")).order(egui::Order::Foreground).fixed_pos(rect.min).show(&ctx, |ui| {
            ui.set_clip_rect(ctx.content_rect());
            ui.painter().add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(70) }.as_shape(rect, 8));
            ui.painter().rect(rect, 8, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
            ui.allocate_rect(rect, Sense::hover());
            let items: Vec<(&str, char, bool, bool)> = match i {
                0 => vec![("Create Blank Page", '\u{e0c9}', true, false), ("Use Template", '\u{e207}', true, false), ("Generate with Designer", '\u{e357}', false, false), ("Import from Figma", '\0', false, true)],
                1 => vec![("Create Blank Component", '\u{e915}', true, false), ("Use Template", '\u{e207}', true, false), ("Generate with Designer", '\u{e357}', false, false), ("Import from Figma", '\0', false, true)],
                _ => vec![("Add Function", '\u{e92f}', true, false), ("Add Action", '\u{e425}', true, false), ("Add Widget", '\u{e29c}', true, false), ("Add Code File", '\u{e0cc}', true, false)],
            };
            for (j, (label, glyph, enabled, crown)) in items.into_iter().enumerate() {
                let row = egui::Rect::from_min_size(egui::pos2(rect.left() + 1.0, rect.top() + 32.0 * j as f32 + 0.5), vec2(rect.width() - 2.0, 32.0));
                let response = ui.interact(row, button.id.with(("add_menu_sub_row", i, j)), if enabled { Sense::click() } else { Sense::hover() });
                if response.hovered() && enabled { ui.painter().rect_filled(row.shrink2(vec2(3.0, 1.0)), 6, hover); }
                let family = if i == 1 && j == 0 || (i == 2 && j == 0) { "flutterflow-icons" } else { "lucide-light" };
                if glyph == '\0' { figma_glyph(ui.painter(), egui::pos2(rect.left() + 18.0, row.center().y), MUTED); }
                else { ui.painter().text(egui::pos2(rect.left() + 18.0, row.center().y), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(15.0, egui::FontFamily::Name(family.into())), MUTED); }
                ui.painter().text(egui::pos2(rect.left() + 37.0, row.center().y), Align2::LEFT_CENTER, label, font.clone(), text);
                if crown { ui.painter().text(egui::pos2(rect.right() - 13.0, row.center().y), Align2::CENTER_CENTER, '\u{e1d6}'.to_string(), lucide(14.0), crate::studio::ACCENT_HI); }
                response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
                if !response.clicked() || !enabled { continue; }
                match (i, j) {
                    (0 | 1, 0) => editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: i == 1, description: String::new(), templates: false, item: None }),
                    (0 | 1, _) => {
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::studio::dialogs::GALLERY_TAB), i));
                        editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: i == 1, description: String::new(), templates: true, item: None });
                    }
                    (_, j) => {
                        let category = ["Functions", "Actions", "Widgets", crate::editor::data::sources::CODE_FILES][j.min(3)];
                        let file = crate::editor::code::custom::new_original(&editor.project, category);
                        let path = crate::editor::data::sources::source_path(&file);
                        editor.project.scope().custom_code.push(file);
                        left_panel.tree_query.clear();
                        crate::editor::code::file_editor::open(schema, editor, &path);
                    }
                }
                close = true;
            }
        });
    }
    // A click outside the menu, its submenu and its button closes it.
    let clicked_elsewhere = ctx.input(|i| i.pointer.any_pressed()) && ctx.input(|i| i.pointer.interact_pos())
        .is_some_and(|p| !menu.contains(p) && !anchor.contains(p) && !sub.is_some_and(|i| sub_rect(i).contains(p)));
    if close || clicked_elsewhere { ctx.data_mut(|d| { d.insert_temp(open_id, false); d.remove::<usize>(sub_id); }); }
}

/// Figma's mark in outline, 10 × 15: two rounded squares and a drop on the left, a circle on the right.
fn figma_glyph(p: &egui::Painter, c: egui::Pos2, color: Color32) {
    let stroke = Stroke::new(1.2, color);
    let (w, h) = (5.0, 5.0);
    for (dx, dy) in [(-w / 2.0, -h), (w / 2.0, -h), (-w / 2.0, 0.0), (-w / 2.0, h)] {
        let r = egui::Rect::from_center_size(egui::pos2(c.x + dx, c.y + dy), vec2(w, h));
        p.rect_stroke(r, 2.5, stroke, StrokeKind::Middle);
    }
    p.circle_stroke(egui::pos2(c.x + w / 2.0, c.y), w / 2.0, stroke);
}

/// The "+" menu of the File Explorer and the Widget Palette: Add Page ›, Add Component ›,
/// Add Custom Code ›, Add Flow, Add Folder (panels/01-palette steps 08-11).
pub fn add_menu_body(schema: &mut SchemaUi, left_panel: &mut LeftPanel, editor: &mut Editor, ui: &mut Ui) {
    ui.set_width(184.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    for (name, component, glyph) in [("Add Page", false, '\u{e914}'), ("Add Component", true, '\u{e915}')] {
        let response = explorer_command(ui, name, glyph, true);
        egui::containers::menu::SubMenu::new().show(ui, &response, |ui| {
            ui.set_width(210.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let blank = if component { "Create Blank Component" } else { "Create Blank Page" };
            if submenu_row(ui, '\u{e0c9}', blank, true, false).clicked() {
                editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component, description: String::new(), templates: false, item: None });
                ui.close();
            }
            if submenu_row(ui, '\u{e207}', "Use Template", true, false).clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::studio::dialogs::GALLERY_TAB), usize::from(component)));
                editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component, description: String::new(), templates: true, item: None });
                ui.close();
            }
            submenu_row(ui, '\u{e412}', "Generate with Designer", false, false).on_disabled_hover_text("Needs FlutterFlow's online designer.");
            submenu_row(ui, '\0', "Import from Figma", false, true).on_disabled_hover_text("Needs a Figma account and a paid plan.");
        });
    }
    let response = explorer_command(ui, "Add Custom Code", '\u{e92f}', true);
    egui::containers::menu::SubMenu::new().show(ui, &response, |ui| {
        ui.set_width(190.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for (glyph, label, category) in [('\u{e22d}', "Add Function", "Functions"), ('\u{e425}', "Add Action", "Actions"), ('\u{e29c}', "Add Widget", "Widgets")] {
            if submenu_row(ui, glyph, label, true, false).clicked() {
                // Named and started as the original's (orig/08-custom-items/03, 27, 46).
                let file=crate::editor::code::custom::new_original(&editor.project,category);
                let path=crate::editor::data::sources::source_path(&file);
                editor.project.scope().custom_code.push(file);
                left_panel.tree_query.clear();
                crate::editor::code::file_editor::open(schema, editor,&path);
                ui.close();
            }
        }
        if submenu_row(ui, '\u{e0c3}', "Add Code File", true, false).clicked() {
            let file = crate::editor::code::custom::new_code_file(&editor.project);
            let path = crate::editor::data::sources::source_path(&file);
            editor.project.scope().custom_code.push(file);
            left_panel.tree_query.clear();
            crate::editor::code::file_editor::open(schema, editor, &path);
            ui.close();
        }
    });
    // "Add Flow" opens the template gallery on Flows; "Add Folder" the "Folder Name" dialog
    // (panels/01-palette steps 35-37).
    if explorer_command(ui, "Add Flow", '\u{e9b7}', false).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::studio::dialogs::GALLERY_TAB), 2usize));
        editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
        ui.close();
    }
    if explorer_command(ui, "Add Folder", '\u{f091}', false).clicked() { editor.file_editor.new_folder = Some((String::new(), false)); ui.close(); }
}

/// The explorer's search field (the Widget Tree's too): 33 high, the Lucide search glyph 16 in, the text 31 in, an ×
/// that clears it once it holds a query (the focus stays), Escape clears it and leaves it. `focus_edge`: the edge turns
/// violet with the focus (the explorer's), else only once a query is typed (the Widget Tree's, captures 27-28).
pub fn explorer_search(ui: &mut Ui, rect: egui::Rect, text: &mut String, hint: &str, id: egui::Id, focus_edge: bool) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    if focused && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        text.clear();
        ui.memory_mut(|m| m.surrender_focus(id));
    }
    let lit = !text.is_empty() || (focus_edge && focused);
    ui.painter().rect(rect, 8, CARD_FILL, Stroke::new(1.0, if lit { SEARCH_FOCUS } else { SEARCH_EDGE }), StrokeKind::Inside);
    ui.painter().text(egui::pos2(rect.left() + 16.0, rect.center().y), Align2::CENTER_CENTER, LUCIDE_SEARCH.to_string(), lucide(14.0), ROW_TEXT);
    let clear = !text.is_empty();
    let text_rect = egui::Rect::from_min_max(egui::pos2(rect.left() + 31.0, rect.top() + 1.0), egui::pos2(rect.right() - if clear { 34.0 } else { 8.0 }, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let font = FontId::new(13.0, egui::FontFamily::Name("storyboard".into()));
    let edit = egui::TextEdit::singleline(text).id(id).frame(false).font(font.clone()).text_color(ROW_SELECTED_TEXT)
        .hint_text(RichText::new(hint).font(font).color(ROW_TEXT)).margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center).desired_width(text_rect.width());
    let response = child.add_sized(text_rect.size(), edit);
    // Escape clears the query and leaves the field (01-pages/43, 02-arbre/31), even when the field took it first.
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { text.clear(); }
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("search_box_rect", hint)), rect));
    if !text.is_empty() {
        let x = egui::Rect::from_center_size(egui::pos2(rect.right() - 21.0, rect.center().y), vec2(20.0, 20.0));
        let hit = ui.interact(x, id.with("clear"), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(13.0), ROW_TEXT);
        if hit.clicked() {
            text.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    response
}

/// The explorer card: the scopes (All, Pages, Components, Custom Code) in a well, View All Pages outside All, the « + »
/// menu, the search, then the list (FlutterFlow 7.2.44, evidence/parite/explorer/flutterflow/01-pages).
fn file_explorer(schema: &mut SchemaUi, left_panel: &mut LeftPanel, page_overview: &mut PageOverview, editor: &mut Editor, ui: &mut Ui, card: egui::Rect) {
    let id = egui::Id::new("file_explorer_scope");
    let mut scope = ui.ctx().data_mut(|data| data.get_temp::<usize>(id).unwrap_or(0));
    // ⌥1-4 choose the scope when no field has the focus.
    if ui.memory(|m| m.focused().is_none()) {
        for (index, key) in [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4].into_iter().enumerate() {
            if ui.input(|i| i.modifiers.alt && !i.modifiers.command && i.key_pressed(key)) { scope = index; }
        }
    }
    let well = egui::Rect::from_min_size(card.min + vec2(14.0, 14.0), vec2(159.0, 32.0));
    ui.painter().rect_filled(well, 8, SCOPE_WELL);
    for (index, (glyph, label)) in [('\u{e92e}', "All (⌥+1)"), ('\u{e914}', "Pages (⌥+2)"),
        ('\u{e915}', "Components (⌥+3)"), ('\u{e92f}', "Custom Code (⌥+4)")].into_iter().enumerate() {
        let cell = egui::Rect::from_min_size(egui::pos2(well.left() + 1.0 + 40.0 * index as f32, well.top() + 2.0), vec2(36.0, 28.0));
        let response = ui.interact(cell, ui.id().with(("explorer_scope", index)), Sense::click());
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("explorer_control", label)), cell));
        let on = scope == index;
        if on { ui.painter().rect_filled(cell, 6, CARD_FILL); }
        paint_icon(ui, egui::pos2(well.left() + 19.0 + 40.0 * index as f32, well.center().y), glyph, 16.0, if on || response.hovered() { ROW_SELECTED_TEXT } else { ROW_TEXT });
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, label));
        tip_at(ui, &response, label, egui::pos2(cell.center().x, cell.bottom() - 1.0), Align2::CENTER_TOP, 365.0);
        if response.clicked() { scope = index; }
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, scope));
    // « + »: 32 square, outlined; its menu (the dialogues section) under it.
    let plus = egui::Rect::from_min_size(egui::pos2(card.right() - 45.0, card.top() + 13.5), vec2(32.0, 32.0));
    let add = ui.interact(plus, ui.id().with("explorer_add"), Sense::click());
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("explorer_control", "Add Page, Component, Custom Code, or Flow")), plus));
    ui.painter().rect(plus, 8, if add.hovered() { BUTTON_HOVER } else { CARD_FILL }, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    ui.painter().text(plus.center(), Align2::CENTER_CENTER, LUCIDE_PLUS.to_string(), lucide(17.0), if add.hovered() { ROW_SELECTED_TEXT } else { PLUS_GLYPH });
    add.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Add Page, Component, Custom Code, or Flow"));
    tip_at(ui, &add, "Add Page, Component, Custom Code, or Flow", egui::pos2(plus.center().x, plus.bottom() + 13.0), Align2::CENTER_TOP, 365.0);
    add_menu(schema, left_panel, editor, &add, plus);
    // View All Pages (View All Components on the Components scope) outside All (captures 12-14).
    if scope != 0 {
        let grid = egui::Rect::from_min_size(egui::pos2(card.right() - 81.0, card.top() + 14.0), vec2(32.0, 32.0));
        let tip = if scope == 2 { "View All Components" } else { "View All Pages" };
        let response = ui.interact(grid, ui.id().with("explorer_grid"), Sense::click());
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("explorer_control", "View All Pages")), grid));
        if response.hovered() { ui.painter().rect_filled(grid, 8, BUTTON_HOVER); }
        ui.painter().text(grid.center(), Align2::CENTER_CENTER, LUCIDE_LAYOUT_GRID.to_string(), lucide(16.0), if response.hovered() { GRID_GLYPH_HOVER } else { GRID_GLYPH });
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
        tip_at(ui, &response, tip, egui::pos2(grid.center().x, grid.bottom() + 13.0), Align2::CENTER_TOP, 365.0);
        if response.clicked() { crate::editor::canvas::page_overview::open(page_overview, ui.ctx(), scope == 2); }
    }
    let field = egui::Rect::from_min_max(egui::pos2(card.left() + 13.0, card.top() + 58.0), egui::pos2(card.right() - 13.0, card.top() + 91.0));
    explorer_search(ui, field, &mut left_panel.tree_query, "Search pages, components, or custom ...", egui::Id::new("explorer_search"), true);
    let query = left_panel.tree_query.trim().to_lowercase();
    let list = egui::Rect::from_min_max(egui::pos2(card.left() + 10.0, card.top() + 98.0), egui::pos2(card.right() - 10.0, card.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("explorer_list").max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(list.expand2(vec2(10.0, 0.0)).intersect(ui.clip_rect()));
    egui::ScrollArea::vertical().id_salt("file_explorer_scroll").auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).max_height(list.height()).show(&mut child, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        page_selector(schema, left_panel, editor, ui, &query, scope);
    });
}

// ---------------------------------------------------------------- page selector rows

// The page selector's and the Widget Tree's rows as FlutterFlow 7.2.44 draws them, sampled on the person's VocoStar
// captures (evidence/vocostar-panels-20261120/flutterflow/01, 06, 07, 13).
const ROW_TEXT: Color32 = Color32::from_rgb(0x92, 0x9B, 0xA4);
const ROW_COUNT: Color32 = Color32::from_rgb(0x5B, 0x62, 0x69);
const ROW_SELECTED_TEXT: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF8);
const ROW_SELECTED: Color32 = Color32::from_rgb(0x28, 0x2D, 0x32);
const ROW_HOVERED: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
/// The rows a folder under the pointer holds (capture 17).
const ROW_LIT: Color32 = Color32::from_rgb(0x17, 0x19, 0x1D);
/// A row's pin while the pointer is on the row.
const ROW_PIN: Color32 = Color32::from_rgb(0x89, 0x92, 0x9A);
const ROW_GUIDE: Color32 = Color32::from_rgb(0x49, 0x4F, 0x55);
const ROW_CHEVRON: Color32 = Color32::from_rgb(0x80, 0x88, 0x91);
/// Page selector: 26 px rows, 18 px a level; the icon 6 px in, the name 13 px after the icon's centre.
const PICK_ROW: f32 = 26.0;
const PICK_STEP: f32 = 18.0;

/// For each row of a tree given by its depths (0 at the root), whether the guide line of each level 1..=depth goes on
/// below the row: a later row sits at that level before the tree goes back above it. The last level is the row's own
/// connector (├ when it goes on, └ when it is the last there).
fn guide_lines(depths: &[usize]) -> Vec<Vec<bool>> {
    depths.iter().enumerate().map(|(i, &d)| (1..=d).map(|level| {
        depths[i + 1..].iter().take_while(|&&e| e >= level).any(|&e| e == level)
    }).collect()).collect()
}

/// A dotted line, 2 px dashes every 5 px, the dashes aligned on the panel so the rows' pieces join up.
fn dotted(painter: &egui::Painter, from: egui::Pos2, to: egui::Pos2) {
    let stroke = Stroke::new(1.0, ROW_GUIDE);
    if from.x == to.x {
        let mut y = (from.y / 5.0).floor() * 5.0;
        while y < to.y {
            let (a, b) = (y.max(from.y), (y + 2.0).min(to.y));
            if b > a { painter.line_segment([egui::pos2(from.x, a), egui::pos2(from.x, b)], stroke); }
            y += 5.0;
        }
    } else {
        let mut x = from.x + 4.0;
        while x < to.x {
            painter.line_segment([egui::pos2(x, from.y), egui::pos2((x + 2.0).min(to.x), from.y)], stroke);
            x += 5.0;
        }
    }
}

/// A row's guides: the lines of its ancestors that go on, then its own connector to the icon at `icon_x`.
/// `guide_x(level)` is where the line of that level runs (under its parent's icon).
fn paint_guides(painter: &egui::Painter, rect: egui::Rect, lines: &[bool], guide_x: impl Fn(usize) -> f32, icon_x: f32) {
    let depth = lines.len();
    for (i, &goes_on) in lines.iter().enumerate() {
        let x = guide_x(i + 1).floor() + 0.5;
        if i + 1 < depth {
            if goes_on { dotted(painter, egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())); }
        } else {
            dotted(painter, egui::pos2(x, rect.top()), egui::pos2(x, if goes_on { rect.bottom() } else { rect.center().y }));
            let y = rect.center().y.floor() + 0.5;
            dotted(painter, egui::pos2(x, y), egui::pos2(icon_x - 8.0, y));
        }
    }
}

/// The chevron that ends a row that folds: down when open, right when folded.
fn paint_chevron(painter: &egui::Painter, center: egui::Pos2, open: bool) {
    let icon = if open { panel_icon('\u{e900}') } else { crate::render::widget_icons::WidgetIcon::new("material", '\u{ef4e}') };
    icon.paint(painter, center, if open { 13.0 } else { 16.0 }, ROW_CHEVRON);
}

enum Pick {
    /// A folder (its index in the configuration), with what it holds at any depth.
    Folder(usize, usize),
    /// A page, component or custom code file: its kind ("page", "component", "source"), id, name and file path.
    Doc(&'static str, u64, String, String),
    /// Flutter, Android, iOS: the project's own configuration files.
    Group(&'static str, char, usize),
    /// One of those files: its name and path.
    File(&'static str, &'static str),
}

/// Whether a folder row is open, and where that is kept (by the folder's name, between sessions).
fn folder_open(ui: &Ui, name: &str, default_open: bool) -> (egui::Id, bool) {
    let id = egui::Id::new(("explorer_folder", name));
    (id, ui.ctx().data_mut(|data| data.get_persisted::<bool>(id).unwrap_or(default_open)))
}

/// Opens or folds a folder row of the explorer (kept by the folder's name, as a click does).
pub fn set_folder_open(ctx: &egui::Context, name: &str, open: bool) {
    ctx.data_mut(|data| data.insert_persisted(egui::Id::new(("explorer_folder", name)), open));
}

/// The page selector under the search: the folders by name (subfolders first, then the pages and components together
/// by name), each with all it holds below it; the pages and components outside folders; Flutter, Android and iOS.
fn page_selector(schema: &mut SchemaUi, left_panel: &mut LeftPanel, editor: &mut Editor, ui: &mut Ui, query: &str, scope: usize) {
    let config = crate::editor::code::file_editor::configuration(&editor.project);
    let searching = !query.is_empty();
    let matches = |name: &str| name.to_lowercase().contains(query);
    // What each folder holds itself, by name.
    let held: Vec<Vec<(&'static str, u64, String, String)>> = (0..config.folders.len()).map(|index| {
        let folder = &config.folders[index];
        let mut items: Vec<_> = editor.project.pages.iter().filter(|p| folder.pages.contains(&p.id) && (scope == 0 || scope == 1)).map(|p| ("page", p.id, p.name.clone(), String::new()))
            .chain(editor.project.components.iter().filter(|c| folder.components.contains(&c.id) && (scope == 0 || scope == 2)).map(|c| ("component", c.id, c.name.clone(), String::new())))
            .chain(editor.project.custom_code.iter().filter(|f| !crate::editor::data::sources::is_server(f) && (scope == 0 || scope == 3) && config.source_folder(f) == Some(index))
                .map(|f| ("source", 0, f.name.clone(), crate::editor::data::sources::source_path(f))))
            .filter(|item| matches(&item.2)).collect();
        items.sort_by_key(|item| item.2.to_lowercase());
        items
    }).collect();
    let below: Vec<usize> = (0..config.folders.len()).map(|i| held[i].len() + config.descendants(&config.folders[i].name).iter().map(|d| held[*d].len()).sum::<usize>()).collect();
    let mut rows: Vec<(usize, Pick)> = vec![];
    // A folder's own pages come after its subfolders: kept until the tree leaves it.
    let mut pending: Vec<(usize, usize)> = vec![];
    let mut closed_depth: Option<usize> = None;
    let flush = |rows: &mut Vec<(usize, Pick)>, pending: &mut Vec<(usize, usize)>, depth: usize| {
        while pending.last().is_some_and(|(d, _)| *d >= depth) {
            let (d, index) = pending.pop().unwrap();
            for (kind, id, name, path) in held[index].iter().cloned() { rows.push((d + 1, Pick::Doc(kind, id, name, path))); }
        }
    };
    for (index, depth) in config.folder_tree() {
        if closed_depth.is_some_and(|d| depth > d) { continue; }
        closed_depth = None;
        let folder = &config.folders[index];
        let shown = below[index] > 0 || (scope == 0 && (!searching || matches(&folder.name)));
        if !shown { closed_depth = Some(depth); continue; }
        flush(&mut rows, &mut pending, depth);
        rows.push((depth, Pick::Folder(index, below[index])));
        // FlutterFlow's custom code folder starts folded, the person's folders open.
        let (_, open) = folder_open(ui, &folder.name, folder.code.is_empty());
        if open || searching { pending.push((depth, index)); } else { closed_depth = Some(depth); }
    }
    flush(&mut rows, &mut pending, 0);
    // Pages, components and code outside folders sit at the root by name, the pinned ones first
    // (panels/02-explorer/00-page: AppointmentDetailPage, BookingPage, EmptyAppointments, ModulesTest).
    let in_folder_page = |id: &u64| config.folders.iter().any(|f| f.pages.contains(id));
    let in_folder_component = |id: &u64| config.folders.iter().any(|f| f.components.contains(id));
    let mut root: Vec<(&'static str, u64, String, String)> = editor.project.pages.iter().filter(|p| (scope == 0 || scope == 1) && !in_folder_page(&p.id)).map(|p| ("page", p.id, p.name.clone(), String::new()))
        .chain(editor.project.components.iter().filter(|c| (scope == 0 || scope == 2) && !in_folder_component(&c.id)).map(|c| ("component", c.id, c.name.clone(), String::new())))
        .chain(editor.project.custom_code.iter().filter(|f| !crate::editor::data::sources::is_server(f) && (scope == 0 || scope == 3) && config.source_folder(f).is_none())
            .map(|f| ("source", 0, f.name.clone(), crate::editor::data::sources::source_path(f))))
        .filter(|item| matches(&item.2)).collect();
    root.sort_by_key(|item| item.2.to_lowercase());
    let pinned = ui.ctx().data_mut(|d| d.get_persisted::<Vec<(String, u64)>>(egui::Id::new(PINNED)).unwrap_or_default());
    root.sort_by_key(|(kind, id, _, _)| pinned.iter().position(|(k, p)| k == kind && p == id).unwrap_or(usize::MAX));
    rows.extend(root.into_iter().map(|(kind, id, name, path)| (0, Pick::Doc(kind, id, name, path))));
    // Flutter, Android and iOS: always listed on All and Custom Code, folded unless opened, whatever the search (« dart »
    // leaves main.dart folded, « zzz » leaves the three: captures 39, 40).
    let code_start = rows.len();
    if scope == 0 || scope == 3 {
        for (name, glyph) in [("Flutter", '\u{e91a}'), ("Android", ANDROID_GLYPH), ("iOS", '\u{f04be}')] {
            let files: Vec<_> = crate::editor::code::file_editor::FILES.iter().filter(|f| f.0 == name).collect();
            let reveal = ui.ctx().data_mut(|d| d.get_temp::<String>(egui::Id::new("reveal_explorer_row")));
            let (id, open) = folder_open(ui, name, false);
            if reveal.as_deref().is_some_and(|r| files.iter().any(|f| f.1 == r)) { ui.ctx().data_mut(|d| d.insert_persisted(id, true)); }
            rows.push((0, Pick::Group(name, glyph, files.len())));
            if open || reveal.as_deref().is_some_and(|r| files.iter().any(|f| f.1 == r)) {
                rows.extend(files.into_iter().map(|f| (1, Pick::File(f.1, f.2))));
            }
        }
    }
    let lines = guide_lines(&rows.iter().map(|(d, _)| *d).collect::<Vec<_>>());
    // A folder under the pointer lights what it holds, faintly (capture 17).
    let lit_folder = ui.ctx().data_mut(|d| d.get_temp::<usize>(egui::Id::new("explorer_hovered_folder")));
    let mut lit_until: Option<usize> = None;
    let mut hovered_folder = None;
    for (index, ((depth, pick), lines)) in rows.into_iter().zip(lines).enumerate() {
        // The project's own files sit 4 below the pages (capture 01: SecondPage 169-195, Flutter 199-225).
        if index == code_start && index > 0 { ui.add_space(4.0); }
        if index == code_start && index == 0 { ui.add_space(4.0); }
        if lit_until.is_some_and(|d| depth <= d) { lit_until = None; }
        let lit = lit_until.is_some();
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("explorer_row_lit"), lit));
        match pick {
            Pick::Folder(index, count) => {
                let folder = &config.folders[index];
                if rename_row(editor, ui, &format!("folder:{}", folder.name), 0, '\u{f091}') { continue; }
                let (id, open) = folder_open(ui, &folder.name, folder.code.is_empty());
                // Lucide folder and folder-open, as the original draws them.
                let icon = if folder.flow { panel_icon('\u{e9b7}') } else { crate::render::widget_icons::WidgetIcon::new("lucide-light", if open || searching { '\u{e247}' } else { '\u{e0d7}' }) };
                let response = pick_row(ui, depth, &lines, (icon, 15.0), &folder.name, Some(count), Some(open || searching), false);
                // « Pin to top », left of the chevron while the pointer is on the row (capture 18).
                let pinned_folders = ui.ctx().data_mut(|d| d.get_persisted::<Vec<String>>(egui::Id::new("explorer_pinned_folders")).unwrap_or_default());
                let pin_hit = row_pin(ui, &response, response.rect.right() - 27.0, pinned_folders.contains(&folder.name), Some("Pin to top"));
                if pin_hit { toggle_folder_pin(ui, &folder.name); }
                else if response.clicked() { ui.ctx().data_mut(|data| data.insert_persisted(id, !open)); }
                if response.hovered() { hovered_folder = Some(index); }
                if lit_folder == Some(index) && (open || searching) { lit_until = Some(depth); }
                let name = folder.name.clone();
                response.context_menu(|ui| folder_menu(schema, left_panel, editor, ui, Some(&name)));
            }
            Pick::Doc(kind, id, name, path) => {
                let glyph = match kind { "page" => '\u{e914}', "component" => '\u{e915}', _ => '\u{e91e}' };
                if kind != "source" && rename_row(editor, ui, kind, id, glyph) { continue; }
                let icon = match kind {
                    "source" => match editor.project.custom_code.iter().find(|f| crate::editor::data::sources::source_path(f) == path).map(|f| f.category.as_str()) {
                        Some("Widgets") => crate::render::widget_icons::CUSTOM,
                        Some("Functions") => crate::render::widget_icons::WidgetIcon::new("lucide-light", '\u{e22d}'),
                        Some(crate::editor::data::sources::CODE_FILES) => crate::render::widget_icons::WidgetIcon::new("lucide-light", '\u{e0c3}'),
                        _ => crate::render::widget_icons::WidgetIcon::new("lucide-light", '\u{e425}'),
                    },
                    _ => panel_icon(glyph),
                };
                let editing = if kind == "page" { Editing::Page(id) } else { Editing::Component(id) };
                let selected = if kind == "source" { editor.file_editor.path.as_deref() == Some(path.as_str()) } else { !crate::editor::code::file_editor::active(editor) && editor.editing == editing };
                let response = pick_row(ui, depth, &lines, (icon, 14.0), &name, None, None, selected);
                // A page's or component's pin at the row's end, without a tooltip (captures 19-22).
                let pinned = ui.ctx().data_mut(|d| d.get_persisted::<Vec<(String, u64)>>(egui::Id::new(PINNED)).unwrap_or_default());
                if kind != "source" && row_pin(ui, &response, response.rect.right() - 5.0, pinned.iter().any(|(k, p)| k == kind && *p == id), None) { toggle_pin(ui, kind, id); }
                else if response.clicked() {
                    if kind == "source" { crate::editor::code::file_editor::open(schema, editor, &path); }
                    else { crate::editor::code::file_editor::close(editor); editor.editing = editing; editor.selected = None; }
                }
                response.context_menu(|ui| document_menu(editor, ui, kind, id, &path));
            }
            Pick::Group(name, glyph, count) => {
                let (id, open) = folder_open(ui, name, false);
                // The platforms' logos, larger than the folders' (capture 13).
                let response = pick_row(ui, depth, &lines, (panel_icon(glyph), 17.0), name, Some(count), Some(open), false);
                if response.clicked() { ui.ctx().data_mut(|data| data.insert_persisted(id, !open)); }
            }
            Pick::File(label, path) => {
                if pick_row(ui, depth, &lines, (panel_icon('\u{f12d}'), 14.0), label, None, None, editor.file_editor.path.as_deref() == Some(path)).clicked() {
                    crate::editor::code::file_editor::open(schema, editor, path);
                }
            }
        }
    }
    ui.ctx().data_mut(|d| match hovered_folder { Some(i) => d.insert_temp(egui::Id::new("explorer_hovered_folder"), i), None => d.remove::<usize>(egui::Id::new("explorer_hovered_folder")) });
    ui.ctx().data_mut(|d| d.remove::<bool>(egui::Id::new("explorer_row_lit")));
}

/// Android's head, as the original's (no « APK » under it).
const ANDROID_GLYPH: char = '\u{e91b}';
/// How far down the Android glyph is drawn so that its head sits on the row's centre.
const ANDROID_SHIFT: f32 = 3.0;

/// A row's pin at `x` while the pointer is on the row (always once pinned); whether it was clicked.
fn row_pin(ui: &Ui, row: &egui::Response, x: f32, pinned: bool, tip: Option<&str>) -> bool {
    let hovered = ui.rect_contains_pointer(row.rect);
    if !hovered && !pinned { return false; }
    let rect = egui::Rect::from_center_size(egui::pos2(x, row.rect.center().y), vec2(18.0, 18.0));
    let response = ui.interact(rect, row.id.with("pin"), Sense::click());
    let painter = ui.painter().with_clip_rect(ui.clip_rect().expand2(vec2(10.0, 0.0)));
    painter.text(rect.center(), Align2::CENTER_CENTER, LUCIDE_PIN.to_string(), lucide(13.0), if response.hovered() || pinned { ROW_SELECTED_TEXT } else { ROW_PIN });
    if let Some(tip) = tip { tip_at(ui, &response, tip, egui::pos2(rect.center().x, row.rect.bottom() + 14.0), Align2::CENTER_TOP, 365.0); }
    response.clicked()
}

/// One row of the page selector: its guides, icon and name (a folder's in semibold with its count and chevron), the
/// selected one lit across the card.
#[allow(clippy::too_many_arguments)]
fn pick_row(ui: &mut Ui, depth: usize, lines: &[bool], (icon, size): (crate::render::widget_icons::WidgetIcon, f32), name: &str, count: Option<usize>, open: Option<bool>, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), PICK_ROW), Sense::click());
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("explorer_row", name)), rect));
    // A row asked to be revealed (keyboard/automation) scrolls the explorer card to it, as does the page or component
    // just opened (capture 13: SettingsUser brought into view).
    let revealed = egui::Id::new("explorer_revealed_row");
    if ui.ctx().data_mut(|d| d.get_temp::<String>(egui::Id::new("reveal_explorer_row"))).as_deref() == Some(name)
        || (selected && ui.ctx().data_mut(|d| d.get_temp::<String>(revealed)).as_deref() != Some(name) && !ui.clip_rect().contains_rect(rect)) {
        ui.scroll_to_rect_animation(rect, Some(egui::Align::Center), egui::style::ScrollAnimation::none());
        ui.ctx().data_mut(|d| { d.remove::<String>(egui::Id::new("reveal_explorer_row")); if selected { d.insert_temp(revealed, name.to_string()); } });
    }
    // The card's whole width, beyond its 10 px margin.
    let painter = ui.painter().with_clip_rect(ui.clip_rect().expand2(vec2(10.0, 0.0)));
    let lit = ui.ctx().data_mut(|d| d.get_temp::<bool>(egui::Id::new("explorer_row_lit"))).unwrap_or(false);
    if selected || response.hovered() || lit { painter.rect_filled(rect.expand2(vec2(10.0, 0.0)), 0, if selected { ROW_SELECTED } else if response.hovered() { ROW_HOVERED } else { ROW_LIT }); }
    let icon_x = rect.left() + 6.0 + PICK_STEP * depth as f32;
    paint_guides(&painter, rect, lines, |level| rect.left() + 8.0 + PICK_STEP * (level - 1) as f32, icon_x);
    let color = if selected { ROW_SELECTED_TEXT } else { ROW_TEXT };
    if icon.glyph == ANDROID_GLYPH {
        // FlutterFlow's Android head without the « APK » the icon font writes under it.
        let center = egui::pos2(icon_x, rect.center().y + ANDROID_SHIFT);
        icon.paint(&painter.with_clip_rect(painter.clip_rect().intersect(egui::Rect::everything_above(rect.center().y + 5.0))), center, size, color);
    } else {
        icon.paint(&painter, egui::pos2(icon_x, rect.center().y), size, color);
    }
    let family = if selected || count.is_some() { "storyboard-bold" } else { "storyboard" };
    let font = FontId::new(12.0, egui::FontFamily::Name(family.into()));
    let text = painter.with_clip_rect(rect.shrink2(vec2(1.0, 0.0)).intersect(ui.clip_rect())).text(egui::pos2(icon_x + 13.0, rect.center().y), Align2::LEFT_CENTER, name, font, color);
    if let Some(count) = count {
        painter.text(egui::pos2(text.right() + 6.0, rect.center().y), Align2::LEFT_CENTER, count.to_string(),
            FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), ROW_COUNT);
    }
    if let Some(open) = open { paint_chevron(&painter, egui::pos2(rect.right() - 5.0, rect.center().y), open); }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, name));
    response
}

/// A menu row with its icon, as the original's explorer menus draw them.
fn menu_row(ui: &mut Ui, glyph: char, label: &str, color: Color32, submenu: bool, enabled: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width().max(190.0), 32.0), if enabled { Sense::click() } else { Sense::hover() });
    if response.hovered() && enabled { ui.painter().rect_filled(rect, 4, PANEL2); }
    let color = if enabled { color } else { MUTED };
    let family = if matches!(glyph, '\u{e914}' | '\u{e915}' | '\u{e9b7}') { "flutterflow-icons" } else { "material" };
    crate::render::widget_icons::WidgetIcon::new(family, glyph).paint(ui.painter(), rect.left_center() + vec2(14.0, 0.0), 16.0, color);
    ui.painter().text(rect.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, label, FontId::new(13.0, crate::render::bold_family()), color);
    if submenu { ui.painter().text(rect.right_center() - vec2(10.0, 0.0), Align2::CENTER_CENTER, "›", FontId::proportional(16.0), MUTED); }
    response
}

/// A page's or component's right-click menu (panels/02-explorer/10, 14, 36, 41).
pub(crate) fn document_menu(editor: &mut Editor, ui: &mut Ui, kind: &str, id: u64, path: &str) {
    ui.set_width(210.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    if kind == "source" { move_to_folder(editor, ui, kind, id, path); return; }
    let noun = if kind == "page" { "Page" } else { "Component" };
    if menu_row(ui, '\u{f2d7}', "Pin to Top", TEXT, false, true).clicked() { toggle_pin(ui, kind, id); ui.close(); }
    ui.separator();
    if menu_row(ui, '\u{e190}', &format!("Copy {noun}"), TEXT, false, true).clicked() {
        let text = if kind == "page" { editor.project.page(id).and_then(|p| serde_json::to_string(p).ok()) } else { editor.project.component(id).and_then(|c| serde_json::to_string(c).ok()) };
        if let Some(text) = text { ui.ctx().copy_text(text); editor.toast(format!("{noun} copied")); }
        ui.close();
    }
    if menu_row(ui, '\u{e375}', &format!("Duplicate {noun}"), TEXT, false, true).clicked() {
        if kind == "page" { editor.duplicate_page(id); } else { duplicate_component(editor, id); }
        ui.close();
    }
    // Into the local marketplace (My Templates), with the components it uses.
    if menu_row(ui, '\u{efa1}', "Save as Template", TEXT, false, true).clicked() {
        use crate::marketplace::{save, Content, ItemKind};
        let saved = if kind == "page" {
            editor.project.page(id).cloned().map(|p| { let (name, description) = (p.name.clone(), p.description.clone()); save(&editor.project, ItemKind::Page, &name, &description, Content::Page(p)) })
        } else {
            editor.project.component(id).cloned().map(|c| {
                let mut instance = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = c.id);
                instance.name = c.name.clone();
                let (name, description) = (c.name.clone(), c.root.inspector.description.clone());
                save(&editor.project, ItemKind::Component, &name, &description, Content::Node(instance))
            })
        };
        match saved { Some(Ok(name)) => editor.toast(format!("Saved template {name}")), Some(Err(e)) => editor.toast(e), None => {} }
        ui.close();
    }
    ui.separator();
    let usages = menu_row(ui, '\u{e567}', "Find Usages", TEXT, true, true);
    egui::containers::menu::SubMenu::new().show(ui, &usages, |ui| {
        ui.set_width(240.0);
        let found = usages_of(editor, kind, id);
        if found.is_empty() { ui.label(RichText::new("No references found").color(MUTED)); }
        for (page, label) in found {
            if ui.button(label).clicked() { editor.editing = Editing::Page(page); editor.selected = None; ui.close(); }
        }
    });
    move_to_folder(editor, ui, kind, id, path);
    if menu_row(ui, '\u{f00d}', &format!("Rename {noun}"), TEXT, false, true).clicked() {
        let name = if kind == "page" { editor.project.page(id).map(|p| p.name.clone()) } else { editor.project.component(id).map(|c| c.name.clone()) }.unwrap_or_default();
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(RENAMING), (kind.to_string(), id, name, true)));
        ui.close();
    }
    ui.separator();
    if menu_row(ui, '\u{efa9}', &format!("Delete {noun}"), RED, false, true).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(DELETING), (kind.to_string(), id)));
        ui.close();
    }
}

/// A folder's right-click menu (panels/02-explorer/08-rclick-pages-folder).
fn folder_menu(schema: &mut SchemaUi, left_panel: &mut LeftPanel, editor: &mut Editor, ui: &mut Ui, folder: Option<&str>) {
    ui.set_width(210.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    menu_row(ui, '\u{f2d7}', "Pin to Top", TEXT, false, folder.is_some()).clicked().then(|| { if let Some(name) = folder { toggle_folder_pin(ui, name); } ui.close(); });
    ui.separator();
    // Add Page ›, Add Component ›, Add Custom Code ›, Add Flow, Add Folder, as in the "+" menu.
    add_menu_body(schema, left_panel, editor, ui);
    ui.separator();
    menu_row(ui, '\u{eff8}', "Move to Folder", TEXT, true, false);
    if menu_row(ui, '\u{f00d}', "Rename Folder", TEXT, false, folder.is_some()).clicked() {
        if let Some(name) = folder { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(RENAMING), (format!("folder:{name}"), 0u64, name.to_string(), true))); }
        ui.close();
    }
    ui.separator();
    if menu_row(ui, '\u{efa9}', "Delete Folder", RED, false, folder.is_some()).clicked() {
        if let Some(name) = folder {
            let mut c = crate::editor::code::file_editor::configuration(&editor.project);
            c.remove_folder(name);
            crate::editor::code::file_editor::store(editor.project.scope(), &c);
        }
        ui.close();
    }
}

const RENAMING: &str = "explorer_renaming";
const DELETING: &str = "explorer_deleting";
const PINNED: &str = "explorer_pinned";

fn toggle_pin(ui: &Ui, kind: &str, id: u64) {
    let key = egui::Id::new(PINNED);
    let mut pinned = ui.ctx().data_mut(|d| d.get_persisted::<Vec<(String, u64)>>(key).unwrap_or_default());
    let item = (kind.to_string(), id);
    if let Some(i) = pinned.iter().position(|p| *p == item) { pinned.remove(i); } else { pinned.insert(0, item); }
    ui.ctx().data_mut(|d| d.insert_persisted(key, pinned));
}

fn toggle_folder_pin(ui: &Ui, name: &str) {
    let key = egui::Id::new("explorer_pinned_folders");
    let mut pinned = ui.ctx().data_mut(|d| d.get_persisted::<Vec<String>>(key).unwrap_or_default());
    if let Some(i) = pinned.iter().position(|p| p == name) { pinned.remove(i); } else { pinned.insert(0, name.to_string()); }
    ui.ctx().data_mut(|d| d.insert_persisted(key, pinned));
}

fn duplicate_component(editor: &mut Editor, id: u64) {
    let Some(mut component) = editor.project.component(id).cloned() else { return };
    component.id = new_id();
    component.root = component.root.cloned_fresh();
    component.name = crate::core::document_names::unique(&editor.project, &format!("{}Copy", component.name), "Component", false);
    editor.project.scope().components.push(component);
}

/// Where a page is navigated to, or a component is placed: (page to open, label).
fn usages_of(editor: &Editor, kind: &str, id: u64) -> Vec<(u64, String)> {
    let mut found = vec![];
    for page in &editor.project.pages {
        let mut hit = false;
        let mut stack = vec![&page.root];
        while let Some(node) = stack.pop() {
            if kind == "component" && node.kind == Kind::ComponentRef && node.props.component() == id { hit = true; }
            if kind == "page" {
                for flow in &node.flows {
                    crate::action::walk(&flow.actions, &mut |a| if matches!(a, crate::core::model::Action::NavigateTo { page } if *page == id) { hit = true; });
                }
            }
            stack.extend(node.children.iter());
        }
        if hit && !(kind == "page" && page.id == id) { found.push((page.id, page.name.clone())); }
    }
    found
}

/// The row being renamed inline (Rename Page / Rename Component, panels/02-explorer/37): a text
/// field in the row; Enter keeps the name, Escape or clicking away drops it.
fn rename_row(editor: &mut Editor, ui: &mut Ui, kind: &str, id: u64, glyph: char) -> bool {
    let key = egui::Id::new(RENAMING);
    let Some((k, rid, mut text, first)) = ui.ctx().data(|d| d.get_temp::<(String, u64, String, bool)>(key)) else { return false };
    if k != kind || rid != id { return false; }
    let mut done = None;
    ui.horizontal(|ui| {
        paint_icon(ui, ui.cursor().left_center() + vec2(16.0, 13.0), glyph, 14.0, MUTED);
        ui.add_space(30.0);
        let r = ui.add_sized([ui.available_width() - 6.0, 26.0], egui::TextEdit::singleline(&mut text).id(egui::Id::new(("rename_row", kind, id))));
        if first { r.request_focus(); }
        if r.lost_focus() { done = Some(ui.input(|i| i.key_pressed(egui::Key::Enter))); }
    });
    match done {
        Some(true) if !text.trim().is_empty() => {
            let name = text.trim().to_string();
            if let Some(old) = kind.strip_prefix("folder:") {
                let mut c = crate::editor::code::file_editor::configuration(&editor.project);
                if !c.folders.iter().any(|f| f.name.eq_ignore_ascii_case(&name)) {
                    c.rename_folder(old, &name);
                    crate::editor::code::file_editor::store(editor.project.scope(), &c);
                }
            } else if kind == "page" {
                if let Some(page) = editor.project.scope().pages.iter_mut().find(|p| p.id == id) {
                    if page.route == route_for(&page.name) { page.route = route_for(&name); }
                    page.name = name;
                }
            } else if let Some(component) = editor.project.scope().components.iter_mut().find(|c| c.id == id) { component.name = name; }
            ui.ctx().data_mut(|d| d.remove::<(String, u64, String, bool)>(key));
        }
        Some(_) => ui.ctx().data_mut(|d| d.remove::<(String, u64, String, bool)>(key)),
        None => ui.ctx().data_mut(|d| d.insert_temp(key, (k, rid, text, false))),
    }
    true
}

/// "Delete <name>?" with No / Yes (panels/02-explorer/39-delete-page-dialog).
pub fn explorer_dialogs(editor: &mut Editor, ctx: &egui::Context) {
    let key = egui::Id::new(DELETING);
    let Some((kind, id)) = ctx.data(|d| d.get_temp::<(String, u64)>(key)) else { return };
    let name = if kind == "page" { editor.project.page(id).map(|p| p.name.clone()) } else { editor.project.component(id).map(|c| c.name.clone()) };
    let Some(name) = name else { ctx.data_mut(|d| d.remove::<(String, u64)>(key)); return };
    let mut answer = None;
    let frame = egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(20));
    egui::Modal::new(egui::Id::new("explorer_delete_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.label(RichText::new(format!("Delete {name}?")).font(FontId::new(14.0, crate::render::bold_family())).color(TEXT));
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(RichText::new("Yes").color(Color32::WHITE)).fill(RED).corner_radius(6).min_size(vec2(52.0, 30.0))).clicked() { answer = Some(true); }
            if ui.add(egui::Button::new("No").fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, BORDER)).corner_radius(6).min_size(vec2(44.0, 30.0))).clicked() { answer = Some(false); }
        });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { answer = Some(false); }
    if let Some(yes) = answer {
        if yes {
            if kind == "page" { editor.delete_page(id); } else {
                editor.project.scope().components.retain(|component| component.id != id);
                if editor.editing == Editing::Component(id) { editor.editing = Editing::Page(editor.project.initial_page); editor.selected = None; }
            }
        }
        ctx.data_mut(|d| d.remove::<(String, u64)>(key));
    }
}

fn move_to_folder(editor: &mut Editor,ui:&mut Ui,kind:&str,id:u64,path:&str) {
    // "Move to Folder ›": a "Move to folder..." search, then the folders (panels/02-explorer/10).
    let response = menu_row(ui, '\u{eff8}', "Move to Folder", TEXT, true, true);
    egui::containers::menu::SubMenu::new().show(ui, &response, |ui|{
        ui.set_width(220.0);
        let search_id = egui::Id::new("move_to_folder_search");
        let mut search = ui.ctx().data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();
        ui.add(egui::TextEdit::singleline(&mut search).hint_text("Move to folder...").desired_width(f32::INFINITY));
        ui.ctx().data_mut(|d| d.insert_temp(search_id, search.clone()));
        let mut c=crate::editor::code::file_editor::configuration(&editor.project);
        let mut destination=None;
        let root = if kind == "component" { "components" } else { "pages" };
        let _ = root;
        for (index,folder) in c.folders.iter().enumerate().filter(|(_, f)| f.name.to_lowercase().contains(&search.to_lowercase())){if ui.button(&folder.name).clicked(){destination=Some(Some(index));}}
        if let Some(destination)=destination {
            for folder in &mut c.folders {match kind {"page"=>folder.pages.retain(|n|*n!=id),"component"=>folder.components.retain(|n|*n!=id),_=>folder.sources.retain(|n|n!=path)}}
            if let Some(index)=destination {match kind {"page"=>c.folders[index].pages.push(id),"component"=>c.folders[index].components.push(id),_=>c.folders[index].sources.push(path.into())}}
            crate::editor::code::file_editor::store(editor.project.scope(),&c);ui.close();
        }
    });
}


pub fn tree_scroll_locked(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| data.get_persisted::<bool>(egui::Id::new("lock_widget_tree_scroll_position")).unwrap_or(false))
}

/// A Widget Tree header button: 28 square, lit while the pointer is on it (the glyph white).
fn lucide_button(ui: &mut Ui, center: egui::Pos2, glyph: char, tip: &str, id: &str) -> egui::Response {
    let rect = egui::Rect::from_center_size(center, vec2(28.0, 28.0));
    let response = ui.interact(rect, ui.id().with(("tree_header", id)), Sense::click());
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("explorer_control", id)), rect));
    if response.hovered() { ui.painter().rect_filled(rect, 6, BUTTON_HOVER); }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(16.0), if response.hovered() { ROW_SELECTED_TEXT } else { ROW_TEXT });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
    tip_at(ui, &response, tip, egui::pos2(rect.center().x, rect.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
    response
}

/// The Widget Tree title's tooltip (capture 02-hover-titre).
const TREE_TITLE_TIP: &str = "When dragging and dropping, the color of the bar indicates how the widget will be added:\n\n• Orange: Add as child\n• Purple: Add as sibling (below it, sharing the same parent)\n\nYou can switch from the initially displayed color by holding and waiting.\n\nDrag and drop is disabled when searching for widgets.";

/// Whether the Widget Tree shows its Collapsed View (every widget with children folded, the page open).
pub fn tree_collapsed_view(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new("tree_collapsed_view")).unwrap_or(false))
}

fn widget_tree(ai: &mut AiBuilder, schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, card: egui::Rect) {
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tree_card_rect"), card));
    // The header (FlutterFlow 7.2.44, capture 02-arbre/01): the list glyph, « Widget Tree », then lock, separate /
    // stack and the view's fold, 37 apart.
    let y = card.top() + 30.0;
    paint_icon(ui, egui::pos2(card.left() + 22.0, y), '\u{e904}', 18.0, ROW_TEXT);
    ui.painter().text(egui::pos2(card.left() + 39.0, y), Align2::LEFT_CENTER, "Widget Tree", FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), ROW_TEXT);
    let title = ui.interact(egui::Rect::from_min_max(egui::pos2(card.left() + 13.0, y - 14.0), egui::pos2(card.left() + 125.0, y + 14.0)), ui.id().with("tree_title"), Sense::hover());
    tip_at(ui, &title, TREE_TITLE_TIP, egui::pos2(card.left() + 111.0, card.top() + 45.0), Align2::CENTER_TOP, 300.0);
    let locked = tree_scroll_locked(ui.ctx());
    let tip = if locked {
        "Tap to allow the widget tree to scroll to the relevant position\nwhen you select elements on the canvas."
    } else {
        "Tap to prevent the widget tree from scrolling to the relevant\nposition when you select elements on the canvas."
    };
    let response = lucide_button(ui, egui::pos2(card.right() - 101.5, y), if locked { '\u{e10b}' } else { '\u{e10c}' }, tip, "lock");
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, locked, "Lock Widget Tree scrolling"));
    if response.clicked() {
        // Original callback 0x14ad87c toggles and saves the user preference.
        ui.ctx().data_mut(|data| {
            data.insert_persisted(egui::Id::new("lock_widget_tree_scroll_position"), !locked);
            data.remove::<u64>(egui::Id::new("reveal_widget"));
        });
    }
    // Stacked (explorer above the tree) or separate views.
    let separate = explorer_separated(ui.ctx());
    let (glyph, view_tip) = if separate { ('\u{e439}', "Stack Pages and Widget Tree Views") } else { ('\u{e3b7}', "Separate Pages and Widget Tree Views") };
    if lucide_button(ui, egui::pos2(card.right() - 64.5, y), glyph, view_tip, "separate").clicked() {
        set_explorer_separated(ui.ctx(), !separate);
    }
    // Expanded / Collapsed View: the tooltip names the view shown (captures 05, 25); folding it folds every widget
    // with children, the AppBar too, the page staying open.
    let collapsed_view = tree_collapsed_view(ui.ctx());
    let (glyph, fold_tip) = if collapsed_view { ('\u{e694}', "Collapsed View") } else { ('\u{e696}', "Expanded View") };
    if lucide_button(ui, egui::pos2(card.right() - 28.5, y), glyph, fold_tip, "fold").clicked() {
        let page = match editor.editing { Editing::Page(id) => Some(id), _ => None };
        if collapsed_view {
            editor.collapsed.clear();
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("tree_app_bar_folded", page)), false));
        } else if let Some(root) = editor.root() {
            let mut ids = vec![];
            root.walk(&mut |node| { if !node.children.is_empty() { ids.push(node.id); } });
            editor.collapsed.extend(ids);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("tree_app_bar_folded", page)), true));
        }
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tree_collapsed_view"), !collapsed_view));
    }
    let id = egui::Id::new("widget_tree_query");
    let mut query = ui.ctx().data_mut(|data| data.get_temp::<String>(id).unwrap_or_default());
    let field = egui::Rect::from_min_max(egui::pos2(card.left() + 13.0, card.top() + 57.0), egui::pos2(card.right() - 13.0, card.top() + 90.0));
    explorer_search(ui, field, &mut query, "Search for widget...", egui::Id::new("widget_tree_search"), false);
    ui.ctx().data_mut(|data| data.insert_temp(id, query.clone()));
    let query = query.trim().to_lowercase();
    let list = egui::Rect::from_min_max(egui::pos2(card.left() + 10.0, card.top() + 101.0), egui::pos2(card.right() - 10.0, card.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("tree_list").max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(list.expand2(vec2(10.0, 0.0)).intersect(ui.clip_rect()));
    let ui = &mut child;
    // The click mark (see tree_row_paint): set by a click in the list, dropped once the pointer moves.
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let mark_id = egui::Id::new("tree_click_mark");
    if let Some((at, _)) = ui.ctx().data_mut(|d| d.get_temp::<(egui::Pos2, bool)>(mark_id)) {
        if pointer != Some(at) { ui.ctx().data_mut(|d| d.remove::<(egui::Pos2, bool)>(mark_id)); }
    }
    if let Some(at) = ui.input(|i| if i.pointer.primary_released() { i.pointer.interact_pos() } else { None }).filter(|p| list.contains(*p)) {
        ui.ctx().data_mut(|d| d.insert_temp(mark_id, (at, at.x > list.right() - 12.0)));
    }
    let Some(root) = editor.root().cloned() else { return };
    let page = match editor.editing { Editing::Page(id) => editor.project.pages.iter().find(|p| p.id == id).cloned(), _ => None };
    let rows = tree_rows(editor, ui.ctx(), &root, page.as_ref(), &query);
    if !query.is_empty() && rows.len() <= 1 && !tree_root_matches(editor, &query) {
        no_tree_results(ui, list);
        return;
    }
    egui::ScrollArea::vertical().id_salt("tree").auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).max_height(list.height()).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let lines = guide_lines(&rows.iter().map(|(d, _)| *d).collect::<Vec<_>>());
        // The selected widget's parent and all it holds are faintly lit, unless that parent is the page's body
        // (captures 03, 04, 06, 07; not in 05, where it is).
        let mut group = std::collections::HashSet::new();
        if let Some((parent, _)) = editor.selected.and_then(|id| root.parent_of(id)).filter(|(p, _)| *p != root.id) {
            if let Some(parent) = root.find(parent) { parent.walk(&mut |n| { group.insert(n.id); }); }
        }
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tree_selection_group"), std::sync::Arc::new(group)));
        // The row under the pointer lights itself and all it holds (captures 06, 09, 11): kept from the last frame.
        let hovered_row = ui.ctx().data_mut(|d| d.get_temp::<usize>(egui::Id::new("tree_hovered_row")));
        let mut lit_until: Option<usize> = None;
        let mut hovered_now = None;
        let mut drop = None;
        for (index, ((depth, row), lines)) in rows.iter().zip(lines).enumerate() {
            if lit_until.is_some_and(|d| *depth <= d) { lit_until = None; }
            if hovered_row == Some(index) { lit_until = Some(*depth); }
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tree_row_lit"), lit_until.is_some() && hovered_row != Some(index)));
            let before = ui.cursor().min.y;
            match row {
                TreeRow::Root => tree_root_row(editor, ui, &root, page.as_ref(), &lines),
                TreeRow::Widget(n, branch) => tree_node(ai, schema, editor, ui, n, *depth, &lines, *branch, &query, &mut drop),
                TreeRow::Element(label) => if let Some(page) = &page { tree_element_row(editor, ui, page, label, *depth, &lines, &query) },
                TreeRow::Branch(builder, content, label, shown) => tree_branch_row(editor, ui, builder, content, label, *shown, *depth, &lines),
                TreeRow::Cell(cell) => tree_cell_row(editor, ui, cell, *depth, &lines),
            }
            let rect = egui::Rect::from_min_max(egui::pos2(list.left(), before), egui::pos2(list.right(), ui.cursor().min.y));
            if ui.rect_contains_pointer(rect) { hovered_now = Some(index); }
        }
        ui.ctx().data_mut(|d| { d.remove::<bool>(egui::Id::new("tree_row_lit")); match hovered_now { Some(i) => d.insert_temp(egui::Id::new("tree_hovered_row"), i), None => d.remove::<usize>(egui::Id::new("tree_hovered_row")) } });
        if let Some((moving, parent, index)) = drop { editor.move_node(moving, parent, index); }
    });
}

/// Whether the page's (or component's) own name matches the Widget Tree's search.
fn tree_root_matches(editor: &Editor, query: &str) -> bool { editor.editing_name().to_lowercase().contains(query) }

/// The Widget Tree's search found nothing: the original's illustration, « No Results » and its line (capture 29).
fn no_tree_results(ui: &mut Ui, list: egui::Rect) {
    let p = ui.painter();
    let c = egui::pos2(list.center().x, list.top() + 74.0);
    // A grey card under three wireframes, an orange underline: the original's « no results » picture, drawn.
    let back = Color32::from_rgb(0x2A, 0x2E, 0x34);
    let line = Color32::from_rgb(0x8E, 0x96, 0xA0);
    let orange = Color32::from_rgb(0xE0, 0x7B, 0x53);
    let frame = Color32::from_rgb(0x4A, 0x50, 0x57);
    p.add(egui::Shape::convex_polygon(vec![c + vec2(-80.0, 0.0), c + vec2(-62.0, -50.0), c + vec2(90.0, -52.0), c + vec2(90.0, 38.0), c + vec2(-80.0, 38.0)], back, Stroke::NONE));
    let screen = egui::Rect::from_min_size(c + vec2(-45.0, -48.0), vec2(72.0, 34.0));
    p.rect(screen, 2, back, Stroke::new(1.0, frame), StrokeKind::Inside);
    for (i, w) in [44.0, 36.0].into_iter().enumerate() { p.line_segment([screen.min + vec2(14.0, 12.0 + 6.0 * i as f32), screen.min + vec2(14.0 + w, 12.0 + 6.0 * i as f32)], Stroke::new(1.0, line)); }
    p.rect_stroke(egui::Rect::from_min_size(c + vec2(-56.0, -56.0), vec2(70.0, 60.0)), 2, Stroke::new(1.0, orange), StrokeKind::Inside);
    p.circle_filled(c + vec2(-52.0, -2.0), 4.0, ROW_SELECTED_TEXT);
    p.line_segment([c + vec2(-44.0, -2.0), c + vec2(-10.0, -2.0)], Stroke::new(1.5, orange));
    p.line_segment([c + vec2(-44.0, 3.0), c + vec2(-22.0, 3.0)], Stroke::new(1.0, line));
    p.line_segment([c + vec2(32.0, -2.0), c + vec2(62.0, -2.0)], Stroke::new(1.5, orange));
    let small = egui::Rect::from_min_size(c + vec2(-60.0, 12.0), vec2(52.0, 14.0));
    p.rect_stroke(small, 2, Stroke::new(1.0, frame), StrokeKind::Inside);
    p.circle_filled(small.left_center() + vec2(8.0, 0.0), 3.0, ROW_SELECTED_TEXT);
    p.line_segment([small.left_center() + vec2(14.0, 0.0), small.left_center() + vec2(40.0, 0.0)], Stroke::new(1.0, line));
    let user = egui::Rect::from_min_size(c + vec2(44.0, 6.0), vec2(22.0, 26.0));
    p.rect_stroke(user, 2, Stroke::new(1.0, frame), StrokeKind::Inside);
    p.circle_filled(user.center() - vec2(0.0, 4.0), 3.5, ROW_SELECTED_TEXT);
    p.line_segment([user.center() + vec2(-6.0, 6.0), user.center() + vec2(6.0, 6.0)], Stroke::new(1.5, ROW_SELECTED_TEXT));
    for i in 0..4 { for j in 0..3 { p.circle_filled(c + vec2(-74.0 + 4.0 * j as f32, -14.0 + 4.0 * i as f32), 0.8, frame); } }
    p.text(egui::pos2(list.center().x, list.top() + 158.0), Align2::CENTER_CENTER, "No Results", FontId::new(14.0, egui::FontFamily::Name("storyboard-bold".into())), ROW_SELECTED_TEXT);
    let galley = p.layout(TREE_NO_MATCH.to_string(), FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), ROW_TEXT, 200.0);
    let at = egui::pos2(list.center().x - galley.size().x / 2.0, list.top() + 180.0);
    // Each line centred, as the original's.
    for row in &galley.rows {
        let w = row.rect().width();
        let line = p.layout_no_wrap(row.text(), FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), ROW_TEXT);
        p.galley(egui::pos2(list.center().x - w / 2.0, at.y + row.rect().top()), line, ROW_TEXT);
    }
}

const TREE_NO_MATCH: &str = "No match for this widget name or ID";

/// Widget Tree: 32 px rows, 16 px a level; the icon 9 px in, the name 14 px after the icon's centre; the icons at the
/// row's end 24 px apart, the chevron at the card's margin (FlutterFlow 7.2.44, VocoStar captures 01, 06, 07, 13).
const TREE_ROW: f32 = 32.0;
const TREE_STEP: f32 = 16.0;
const TREE_SELECTED: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x40);
const TREE_SELECTED_HOVER: Color32 = Color32::from_rgb(0x23, 0x23, 0x47);
const TREE_SELECTED_MARK: Color32 = Color32::from_rgb(0x2A, 0x26, 0x78);
const TREE_HOVER: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
/// The rows around the selected widget: its parent and what that holds.
const TREE_GROUP: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
/// Component and custom widget instances.
const TREE_COMPONENT: Color32 = Color32::from_rgb(0x92, 0x89, 0xFA);
/// The actions mark: the right panel's Actions glyph.
const TREE_ACTIONS: Color32 = Color32::from_rgb(0x70, 0xCE, 0xC4);
/// Generate Dynamic Children: a Column glyph.
const TREE_DYNAMIC: Color32 = Color32::from_rgb(0xB1, 0x6F, 0x4C);
const TREE_ACTIONS_ICON: crate::render::widget_icons::WidgetIcon = crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", '\u{e906}');
const TREE_DYNAMIC_ICON: crate::render::widget_icons::WidgetIcon = crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", '\u{e90d}');
const TREE_ADD_ICON: crate::render::widget_icons::WidgetIcon = crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", '\u{e959}');

#[derive(Clone, Copy)]
enum TreeRow<'a> {
    /// The page or component itself.
    Root,
    /// A widget; a Conditional Builder's branch with its label (If, Else If, Else) and whether the builder shows it.
    Widget(&'a Node, Option<(&'static str, bool)>),
    /// A Conditional Builder's branch holding a widget: the builder, the widget, its label and whether it shows.
    Branch(&'a Node, &'a Node, &'static str, bool),
    /// One of the page's Scaffold parts: AppBar, its title's Text, Drawer, End Drawer, FloatingActionButton.
    Element(&'static str),
    /// A PaginatedDataTable's cell: the « DataTableCell » slot above the cell's widget (21-datatable/01-ajout).
    Cell(&'a Node),
}

fn tree_folded_id(editor: &Editor) -> egui::Id { egui::Id::new(("tree_root_folded", editor.editing_name())) }

/// Whether a widget, or one under it, matches the Widget Tree's search.
fn tree_matches(n: &Node, query: &str) -> bool {
    let mut matches = false;
    n.walk(&mut |node| {
        matches |= format!("{} {} {} {}", node.kind.label(), node.name, node.props.text(), node.props.label()).to_lowercase().contains(query);
    });
    matches
}

/// The Widget Tree's rows in order, each with its depth: the page (or component), its AppBar first (last for an app bar
/// made from one of FlutterFlow's templates, as SettingsUser's in capture 13), the body's widgets with a Conditional
/// Builder's branches as If, Else If, Else, then the Drawer, End Drawer and FloatingActionButton.
fn tree_rows<'a>(editor: &Editor, ctx: &egui::Context, root: &'a Node, page: Option<&'a Page>, query: &str) -> Vec<(usize, TreeRow<'a>)> {
    let mut rows = vec![(0, TreeRow::Root)];
    if query.is_empty() && ctx.data_mut(|d| d.get_temp::<bool>(tree_folded_id(editor)).unwrap_or(false)) { return rows; }
    let element = |label: &str| query.is_empty() || label.to_lowercase().contains(query);
    let bar = |rows: &mut Vec<(usize, TreeRow<'a>)>| if let Some(bar) = page.and_then(|p| p.app_bar.as_ref()) {
        // A title that isn't a Text (a Row with a logo) is listed as the widgets it is.
        let other_title = bar.title_widget.as_deref().filter(|t| t.kind != Kind::Text);
        let title = other_title.is_none() && crate::editor::property::app_bar_title::has_title(bar) && element("Text");
        let slot_widgets: Vec<&'a Node> = bar.leading.as_deref().into_iter().chain(other_title).chain(bar.actions.iter()).chain(bar.bottom.as_deref()).collect();
        let found = slot_widgets.iter().any(|n| !query.is_empty() && tree_matches(n, query));
        if element("AppBar") || title || found { rows.push((1, TreeRow::Element("AppBar"))); }
        let folded = ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new(("tree_app_bar_folded", page.map(|p| p.id))))).unwrap_or(false);
        // Its Leading, its title, its Actions and its Bottom, in the bar's order (`AppBar::leading`, `actions`, `bottom`).
        let open = !(folded && query.is_empty());
        if let Some(leading) = bar.leading.as_deref().filter(|_| open) { widgets(editor, ctx, leading, 2, query, None, rows); }
        if title && open { rows.push((2, TreeRow::Element("Text"))); }
        if let Some(t) = other_title.filter(|_| open) { widgets(editor, ctx, t, 2, query, None, rows); }
        if open { for a in &bar.actions { widgets(editor, ctx, a, 2, query, None, rows); } }
        if let Some(bottom) = bar.bottom.as_deref().filter(|_| open) { widgets(editor, ctx, bottom, 2, query, None, rows); }
        // Background Properties › Add Background Widget: « AppBar Background » and its Image (crate::editor::property::app_bar).
        if let Some(background) = bar.options.background.as_deref().filter(|_| !(folded && query.is_empty())) {
            widgets(editor, ctx, background, 2, query, None, rows);
        }
    };
    let bar_last = page.and_then(|p| p.app_bar.as_ref()).is_some_and(|b| !b.template.is_empty() || b.after_body);
    if !bar_last { bar(&mut rows); }
    fn widgets<'a>(editor: &Editor, ctx: &egui::Context, n: &'a Node, depth: usize, query: &str, branch: Option<(&'static str, bool)>, rows: &mut Vec<(usize, TreeRow<'a>)>) {
        if !query.is_empty() && !tree_matches(n, query) { return; }
        rows.push((depth, TreeRow::Widget(n, branch)));
        if query.is_empty() && (editor.collapsed.contains(&n.id) || !span_rows_open(editor, ctx, n)) { return; }
        let shown: usize = n.props.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0);
        let last = n.children.len().saturating_sub(1);
        for (i, child) in n.children.iter().enumerate() {
            let branch = (n.kind == Kind::ConditionalBuilder).then(|| (if i == 0 { "If" } else if i == last { "Else" } else { "Else If" }, i == shown));
            match branch {
                // The import keeps a branch's widget without its PlaceholderWidget: its row comes back above it.
                Some((label, on)) if child.kind != Kind::PlaceholderWidget => {
                    if !query.is_empty() && !tree_matches(child, query) { continue; }
                    rows.push((depth + 1, TreeRow::Branch(n, child, label, on)));
                    if !(query.is_empty() && editor.collapsed.contains(&branch_fold_id(child))) { widgets(editor, ctx, child, depth + 2, query, None, rows); }
                }
                // A table's cell sits in its « DataTableCell » slot (21-datatable/01-ajout).
                _ if n.kind == Kind::PaginatedDataTable && child.kind != Kind::DataTableHeader => {
                    if !query.is_empty() && !tree_matches(child, query) { continue; }
                    rows.push((depth + 1, TreeRow::Cell(child)));
                    if !(query.is_empty() && editor.collapsed.contains(&branch_fold_id(child))) { widgets(editor, ctx, child, depth + 2, query, None, rows); }
                }
                _ => widgets(editor, ctx, child, depth + 1, query, branch, rows),
            }
        }
    }
    widgets(editor, ctx, root, 1, query, None, &mut rows);
    if bar_last { bar(&mut rows); }
    // After the AppBar (66-fab/01-ajout, 67-drawer/01-ajout): the FAB with its Icon, the Drawer, the EndDrawer.
    if let Some(page) = page {
        for (on, label) in [(page.fab.is_some(), "FloatingActionButton"), (page.drawer, "Drawer"), (page.end_drawer, "End Drawer")] {
            let icon = label == "FloatingActionButton" && page.fab_options.child.is_some() && element("Icon");
            if on && (element(crate::editor::left::page_elements::label(label)) || icon) { rows.push((1, TreeRow::Element(label))); }
            let folded = ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new(("tree_fab_folded", page.id)))).unwrap_or(false);
            if on && icon && !(folded && query.is_empty()) { rows.push((2, TreeRow::Element("FabIcon"))); }
            // A drawer's content (`DrawerOptions::child`) under its row.
            let content = match label { "Drawer" if page.drawer => page.drawer_options.child.as_ref(), "End Drawer" if page.end_drawer => page.end_drawer_options.child.as_ref(), _ => None };
            if let Some(child) = content {
                let folded = ctx.data_mut(|d| d.get_temp::<bool>(drawer_fold_id(page.id, label))).unwrap_or(false);
                if !query.is_empty() && !element(crate::editor::left::page_elements::label(label)) && tree_matches(child, query) { rows.push((1, TreeRow::Element(label))); }
                if !(folded && query.is_empty()) { widgets(editor, ctx, child, 2, query, None, &mut rows); }
            }
        }
    }
    rows
}

/// The row's frame: its background (selected: lit across the card), its guides, and its icon and name.
#[allow(clippy::too_many_arguments)]
fn tree_row_paint(ui: &Ui, rect: egui::Rect, depth: usize, lines: &[bool], icon: crate::render::widget_icons::WidgetIcon, label: &str, color: Color32, strong: bool, selected: bool, hovered: bool, grouped: bool) -> egui::Painter {
    let painter = ui.painter().with_clip_rect(ui.clip_rect().expand2(vec2(10.0, 0.0)));
    // Under the pointer: the row and what it holds lit, its name in white semibold (captures 06, 09, 11); selected:
    // violet, the name white (captures 14-17), lighter still under the pointer (capture 35).
    // A click leaves the row under the pointer without its hover until the pointer moves; a click on a chevron
    // marks the selected row brighter (captures 14, 17, 35).
    let mark = ui.ctx().data_mut(|d| d.get_temp::<(egui::Pos2, bool)>(egui::Id::new("tree_click_mark")));
    let hovered = hovered && mark.is_none();
    let lit = ui.ctx().data_mut(|d| d.get_temp::<bool>(egui::Id::new("tree_row_lit"))).unwrap_or(false) && mark.is_none();
    let chevron_mark = mark.is_some_and(|(_, chevron)| chevron) && ui.rect_contains_pointer(rect.expand2(vec2(10.0, 0.0)));
    // The page's row (depth 0) under the pointer while selected is lighter (capture 06); a widget's stays (34).
    let fill = if selected && chevron_mark { Some(TREE_SELECTED_MARK) } else if selected && hovered && depth == 0 { Some(TREE_SELECTED_HOVER) } else if selected { Some(TREE_SELECTED) } else if hovered || lit { Some(TREE_HOVER) } else if grouped { Some(TREE_GROUP) } else { None };
    if let Some(fill) = fill { painter.rect_filled(rect.expand2(vec2(10.0, 0.0)), 0, fill); }
    let icon_x = rect.left() + 9.0 + TREE_STEP * depth as f32;
    paint_guides(&painter, rect, lines, |level| rect.left() + 9.0 + TREE_STEP * (level - 1) as f32, icon_x);
    let color = if selected || hovered { ROW_SELECTED_TEXT } else { color };
    icon.paint(&painter, egui::pos2(icon_x, rect.center().y), 16.0, color);
    let family = if strong || selected || hovered { "storyboard-bold" } else { "storyboard" };
    painter.with_clip_rect(rect.shrink2(vec2(1.0, 0.0)).intersect(ui.clip_rect())).text(egui::pos2(icon_x + 14.0, rect.center().y), Align2::LEFT_CENTER, label,
        FontId::new(12.0, egui::FontFamily::Name(family.into())), color);
    painter
}

/// Where the row's end icons go, right to left: the chevron's place, then one every 24 px.
struct RowEnd { x: f32 }
impl RowEnd {
    fn new(rect: egui::Rect, chevron: bool) -> Self { RowEnd { x: rect.right() - if chevron { 30.0 } else { 22.0 } } }
    fn next(&mut self) -> f32 { let x = self.x; self.x -= 24.0; x }
}

/// The page or component row: its actions mark (On Page Load, On Dispose), Add a child and its chevron.
fn tree_root_row(editor: &mut Editor, ui: &mut Ui, root: &Node, page: Option<&Page>, lines: &[bool]) {
    let element = page.and_then(|p| crate::editor::property::page_element(ui.ctx(), p.id));
    let title = editor.editing_name();
    // Lit while no widget nor page part is selected: the panel on the right then shows the page (FlutterFlow 7.2.44,
    // mytesta: 02-arbre/01, 17).
    let picked = egui::Id::new("tree_root_picked");
    // While a palette opened by Add a child is up, the row it adds to is lit instead (31-slidablelisttile/00).
    let target = ui.ctx().data_mut(|d| d.get_temp::<u64>(egui::Id::new(TREE_ADD_POPOVER)));
    let selected = (editor.selected.is_none() && element.is_none() && target.is_none()) || target == Some(root.id);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW), Sense::click());
    let icon = if page.is_some() { crate::render::widget_icons::SCAFFOLD } else { crate::render::widget_icons::COMPONENT };
    let painter = tree_row_paint(ui, rect, 0, lines, icon, &title, ROW_TEXT, false, selected, response.hovered(), false);
    let folded_id = tree_folded_id(editor);
    let folded = ui.ctx().data_mut(|d| d.get_temp::<bool>(folded_id).unwrap_or(false));
    let chevron = egui::pos2(rect.right() - 2.0, rect.center().y);
    paint_chevron(&painter, chevron, !folded);
    let mut end = RowEnd::new(rect, true);
    tree_add_button(ui, &painter, root, ("tree_add_page", root.id), end.next(), rect.center().y, true);
    if page.is_some_and(|p| !p.on_load.is_empty() || !p.on_dispose.is_empty()) {
        TREE_ACTIONS_ICON.paint(&painter, egui::pos2(end.next(), rect.center().y), 16.0, TREE_ACTIONS);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &title));
    if response.clicked() {
        if ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| (p.x - chevron.x).abs() < 12.0) {
            ui.ctx().data_mut(|d| d.insert_temp(folded_id, !folded));
        } else {
            editor.selected = None;
            ui.ctx().data_mut(|d| d.insert_temp(picked, title.clone()));
            if let Some(page) = page { crate::editor::property::select_page_element(ui.ctx(), page.id, None); }
        }
    }
}

/// A Scaffold part's row (AppBar and its title, Drawer, End Drawer, FloatingActionButton): selecting it shows its
/// properties.
fn tree_element_row(editor: &mut Editor, ui: &mut Ui, page: &Page, label: &'static str, depth: usize, lines: &[bool], query: &str) {
    if label == "FabIcon" || label == "FloatingActionButton" || label == "Drawer" || label == "End Drawer" { return tree_page_element_row(editor, ui, page, label, depth, lines, query); }
    let owner = if label == "Text" { "AppBar" } else { label };
    // The AppBar's title is a Text widget (crate::editor::property::app_bar_title): its row selects it, its panel is a Text's.
    let selected = if label == "Text" { editor.title_selected() }
        else { editor.selected.is_none() && crate::editor::property::page_element(ui.ctx(), page.id).as_deref() == Some(owner) };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
    let icon = if label == "Text" { Kind::Text.icon() } else { crate::render::widget_icons::page_element(label).unwrap_or(crate::render::widget_icons::PAGE) };
    let found = !query.is_empty() && label.to_lowercase().contains(query);
    // The AppBar goes by its own name (crate::editor::property::app_bar::name).
    let shown = match page.app_bar.as_ref().filter(|_| label == "AppBar") { Some(bar) => crate::editor::property::app_bar::name(bar), None => label };
    let painter = tree_row_paint(ui, rect, depth, lines, icon, shown, if found { ROW_SELECTED_TEXT } else { ROW_TEXT }, found, selected, response.hovered(), false);
    // The AppBar folds over its title.
    let titled = label == "AppBar" && page.app_bar.as_ref().is_some_and(|b| crate::editor::property::app_bar_title::has_title(b) || b.options.background.is_some() || b.leading.is_some() || !b.actions.is_empty() || b.bottom.is_some());
    let folded_id = egui::Id::new(("tree_app_bar_folded", Some(page.id)));
    let folded = ui.ctx().data_mut(|d| d.get_temp::<bool>(folded_id).unwrap_or(false));
    let chevron = egui::pos2(rect.right() - 2.0, rect.center().y);
    if titled { paint_chevron(&painter, chevron, !folded); }
    if response.clicked() {
        if titled && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| (p.x - chevron.x).abs() < 12.0) {
            ui.ctx().data_mut(|d| d.insert_temp(folded_id, !folded));
        } else if label == "Text" {
            editor.selected = crate::editor::property::app_bar_title::ensure(editor.project.scope(), page.id);
            crate::editor::property::select_page_element(ui.ctx(), page.id, None);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("tree_app_bar_title", page.id)), true));
        } else {
            editor.selected = None;
            crate::editor::property::select_page_element(ui.ctx(), page.id, Some(owner));
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("tree_app_bar_title", page.id)), false));
        }
    }
}

/// The FAB (its chevron folding its Icon), its Icon, the Drawer and the EndDrawer (66-fab/01-ajout, 67-drawer/01-ajout):
/// « Add a child to this widget » on the FAB and the drawers; the Icon's row picks the Icon, its panel an Icon's.
fn tree_page_element_row(editor: &mut Editor, ui: &mut Ui, page: &Page, label: &'static str, depth: usize, lines: &[bool], query: &str) {
    let icon_node = page.fab_options.child.as_ref();
    let selected = if label == "FabIcon" { icon_node.is_some_and(|n| editor.selected == Some(n.id)) }
        else { editor.selected.is_none() && crate::editor::property::page_element(ui.ctx(), page.id).as_deref() == Some(label) };
    let shown: String = if label == "FabIcon" { icon_node.map(|n| n.display_name().to_string()).unwrap_or_else(|| "Icon".into()) } else { crate::editor::left::page_elements::label(label).to_string() };
    let shown = shown.as_str();
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, shown));
    let glyph = if label == "FabIcon" { Kind::Icon.icon() } else { crate::render::widget_icons::page_element(label).unwrap_or(crate::render::widget_icons::PAGE) };
    let found = !query.is_empty() && shown.to_lowercase().contains(query);
    let painter = tree_row_paint(ui, rect, depth, lines, glyph, shown, if found { ROW_SELECTED_TEXT } else { ROW_TEXT }, found, selected, response.hovered(), false);
    let fab = label == "FloatingActionButton";
    let folded_id = if fab { egui::Id::new(("tree_fab_folded", page.id)) } else { drawer_fold_id(page.id, label) };
    let folded = ui.ctx().data_mut(|d| d.get_temp::<bool>(folded_id).unwrap_or(false));
    let chevron = egui::pos2(rect.right() - 2.0, rect.center().y);
    let drawer_child = match label { "Drawer" => page.drawer_options.child.as_ref(), "End Drawer" => page.end_drawer_options.child.as_ref(), _ => None };
    let has_child = (fab && icon_node.is_some()) || drawer_child.is_some();
    if has_child { paint_chevron(&painter, chevron, !folded); }
    if label != "FabIcon" {
        // « Add a child to this widget »: the drawers take one; the FAB holds its Icon already.
        let mut end = RowEnd::new(rect, true);
        let add = egui::Rect::from_center_size(egui::pos2(end.next(), rect.center().y), vec2(20.0, 20.0));
        let hit = ui.interact(add, ui.id().with(("tree_element_add", label)), Sense::click());
        TREE_ADD_ICON.paint(&painter, add.center(), 16.0, if hit.hovered() { ROW_SELECTED_TEXT } else { ROW_TEXT });
        let tip = if has_child { "This widget can only have one child" } else { "Add a child to this widget" };
        tip_at(ui, &hit, tip, egui::pos2(add.center().x, rect.center().y + TREE_ROW / 2.0 + 6.0), Align2::CENTER_TOP, 365.0);
    }
    if response.clicked() {
        if has_child && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| (p.x - chevron.x).abs() < 12.0) {
            ui.ctx().data_mut(|d| d.insert_temp(folded_id, !folded));
        } else if label == "FabIcon" {
            editor.selected = icon_node.map(|n| n.id);
            editor.right = RightTab::Properties;
            crate::editor::property::select_page_element(ui.ctx(), page.id, None);
        } else {
            crate::editor::left::page_elements::select(editor, ui.ctx(), label);
        }
    }
}

/// The fold of a drawer's row over its content.
fn drawer_fold_id(page: u64, label: &str) -> egui::Id { egui::Id::new(("tree_drawer_folded", page, label.to_string())) }

fn in_selection_group(ui: &Ui, id: u64) -> bool {
    ui.ctx().data(|d| d.get_temp::<std::sync::Arc<std::collections::HashSet<u64>>>(egui::Id::new("tree_selection_group"))).is_some_and(|g| g.contains(&id))
}

/// The fold of a Conditional Builder's branch row, kept with the widgets' folds (a widget's id turned over).
fn branch_fold_id(content: &Node) -> u64 { !content.id }

/// A Conditional Builder's branch (If, Else If, Else): the eye of the one the builder shows (eye-off for the others),
/// Add a child to its widget, its chevron. Selecting it selects the builder, whose panel holds the conditions.
#[allow(clippy::too_many_arguments)]
fn tree_branch_row(editor: &mut Editor, ui: &mut Ui, builder: &Node, content: &Node, label: &'static str, shown: bool, depth: usize, lines: &[bool]) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, false, label));
    let painter = tree_row_paint(ui, rect, depth, lines, Kind::PlaceholderWidget.icon(), label, ROW_TEXT, false, false, response.hovered(), in_selection_group(ui, content.id));
    let fold = branch_fold_id(content);
    let folded = editor.collapsed.contains(&fold);
    let chevron = egui::pos2(rect.right() - 2.0, rect.center().y);
    paint_chevron(&painter, chevron, !folded);
    let mut end = RowEnd::new(rect, true);
    tree_add_button(ui, &painter, content, ("tree_branch_add", content.id), end.next(), rect.center().y, shown);
    crate::render::widget_icons::WidgetIcon::new("material", if shown { '\u{e6bd}' } else { '\u{e6be}' })
        .paint(&painter, egui::pos2(end.next(), rect.center().y), 16.0, if shown { ROW_SELECTED_TEXT } else { ROW_TEXT });
    if response.clicked() {
        if ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| (p.x - chevron.x).abs() < 12.0) {
            if folded { editor.collapsed.remove(&fold); } else { editor.collapsed.insert(fold); }
        } else {
            editor.selected = Some(builder.id);
        }
    }
}

/// A PaginatedDataTable's « DataTableCell » slot: the placeholder's icon, Add a child (it holds its one widget
/// already) and its chevron. Selecting it selects the cell's widget.
fn tree_cell_row(editor: &mut Editor, ui: &mut Ui, cell: &Node, depth: usize, lines: &[bool]) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, false, "DataTableCell"));
    let painter = tree_row_paint(ui, rect, depth, lines, Kind::PlaceholderWidget.icon(), "DataTableCell", ROW_TEXT, false, false, response.hovered(), in_selection_group(ui, cell.id));
    let fold = branch_fold_id(cell);
    let folded = editor.collapsed.contains(&fold);
    let chevron = egui::pos2(rect.right() - 2.0, rect.center().y);
    paint_chevron(&painter, chevron, !folded);
    let mut end = RowEnd::new(rect, true);
    let x = end.next();
    let add = egui::Rect::from_center_size(egui::pos2(x, rect.center().y), vec2(20.0, 20.0));
    let add_response = ui.interact(add, ui.id().with(("tree_cell_add", cell.id)), Sense::click());
    TREE_ADD_ICON.paint(&painter, add.center(), 16.0, if add_response.hovered() { ROW_SELECTED_TEXT } else { ROW_TEXT });
    tip_at(ui, &add_response, "This widget can only have one child", egui::pos2(add.center().x, rect.center().y + TREE_ROW / 2.0 + 6.0), Align2::CENTER_TOP, 365.0);
    if response.clicked() {
        if ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| (p.x - chevron.x).abs() < 12.0) {
            if folded { editor.collapsed.remove(&fold); } else { editor.collapsed.insert(fold); }
        } else {
            editor.selected = Some(cell.id);
        }
    }
}

/// "Add a child to this widget": the palette's widgets in a menu. A widget that holds one child already says so.
#[allow(clippy::too_many_arguments)]
fn tree_add_button(ui: &mut Ui, painter: &egui::Painter, n: &Node, salt: (&str, u64), x: f32, y: f32, shown: bool) {
    let add = egui::Rect::from_center_size(egui::pos2(x, y), vec2(20.0, 20.0));
    let response = ui.interact(add, ui.id().with(salt), Sense::click());
    let shown = shown && n.props.visible;
    let open = shown && n.can_take_child();
    TREE_ADD_ICON.paint(painter, add.center(), 16.0, if !shown { Color32::from_rgb(0x4A, 0x50, 0x56) } else if response.hovered() { ROW_SELECTED_TEXT } else { ROW_TEXT });
    let tip = if !shown { "Cannot add child to widget that is not visible" }
        else if !n.can_take_child() { "This widget can only have one child" } else { "Add a child to this widget" };
    // Under the button, 6 below its row (captures 07, 10).
    tip_at(ui, &response, tip, egui::pos2(add.center().x, y + TREE_ROW / 2.0 + 6.0), Align2::CENTER_TOP, 365.0);
    if !open || !response.clicked() { return; }
    // The widget palette opens beside the tree, its search focused, the widget selected (capture 32); a widget
    // chosen there becomes this one's last child.
    // The panel stays on what it showed; the row is lit while its palette is open (31-slidablelisttile/00,
    // explorer 02-arbre/32: Scaffold's panel, the Column's row lit).
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(TREE_ADD_POPOVER), n.id));
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("search_autofocus", "Search widget...")), true));
}

const TREE_ADD_POPOVER: &str = "tree_add_popover";
const TREE_ADD_TARGET: Color32 = Color32::from_rgb(0x21, 0x20, 0x4F);

/// A RichText's TextSpans are its builder's children: the tree shows them while the RichText (or one of its spans) is
/// selected. Beside a newly added Image the original's RichText row is folded (25-image/01); the RichText's own capture
/// (24-richtext/01) and a selected span (24-richtext/08) show them. A click on the chevron opens them until it is used
/// again to fold the row.
fn span_rows_open(editor: &Editor, ctx: &egui::Context, n: &Node) -> bool {
    if n.kind != Kind::RichText { return true; }
    if editor.selected.is_some_and(|sel| n.find(sel).is_some()) { return true; }
    ctx.data(|d| d.get_temp::<std::collections::HashSet<u64>>(egui::Id::new("tree_spans_open"))).is_some_and(|open| open.contains(&n.id))
}

fn set_spans_open(ctx: &egui::Context, id: u64, open: bool) {
    let key = egui::Id::new("tree_spans_open");
    let mut rows = ctx.data(|d| d.get_temp::<std::collections::HashSet<u64>>(key)).unwrap_or_default();
    if open { rows.insert(id); } else { rows.remove(&id); }
    ctx.data_mut(|d| d.insert_temp(key, rows));
}

/// The palette « Add a child to this widget » opens: a card 298 wide right of the Widget Tree, down to the column's
/// end, its arrow pointing at the tree; Escape or a click outside closes it.
pub fn tree_add_popover(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ctx: &egui::Context) {
    let Some(target) = ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new(TREE_ADD_POPOVER))) else { return };
    let Some(card) = ctx.data_mut(|d| d.get_temp::<egui::Rect>(egui::Id::new("tree_card_rect"))) else { return };
    if editor.left != LeftTab::Pages || editor.root().and_then(|r| r.find(target)).is_none() { ctx.data_mut(|d| d.remove::<u64>(egui::Id::new(TREE_ADD_POPOVER))); return; }
    let rect = egui::Rect::from_min_max(egui::pos2(card.right() - 8.0, card.bottom() - 499.0), egui::pos2(card.right() + 290.0, card.bottom()));
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    egui::Area::new(egui::Id::new("tree_add_popover_area")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.set_clip_rect(rect.expand2(vec2(20.0, 0.0)));
        // The area covers the card: the wheel over its list finds it (31-slidablelisttile/00-palette-surgissante).
        ui.expand_to_include_rect(rect);
        let tip = egui::pos2(rect.left() - 19.0, rect.top() + 160.0);
        ui.painter().add(egui::Shape::convex_polygon(vec![tip, egui::pos2(rect.left() + 1.0, tip.y - 10.0), egui::pos2(rect.left() + 1.0, tip.y + 10.0)], CARD_FILL, Stroke::NONE));
        ui.painter().rect(rect, 10, CARD_FILL, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(13.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        inner.set_clip_rect(rect.shrink(1.0));
        let left = editor.left;
        editor.left = LeftTab::Palette;
        inner.ctx().data_mut(|d| d.insert_temp(egui::Id::new("palette_add_target"), target));
        let _ = &mut inner;
        crate::editor::left::palette::body(schema, canvas, left_panel, palette, editor, ui, rect, rect.top(), crate::editor::left::palette::Place::Popover);
        ui.ctx().data_mut(|d| d.remove::<u64>(egui::Id::new("palette_add_target")));
        editor.left = left;
        if ui.input(|i| i.pointer.any_pressed()) && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !rect.contains(p) && !card.contains(p)) { close = true; }
    });
    if ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("palette_added"))).unwrap_or(false) { close = true; }
    if close { ctx.data_mut(|d| d.remove::<u64>(egui::Id::new(TREE_ADD_POPOVER))); }
}

/// A widget's row: its icon and name (a component or custom widget instance in violet, a Conditional Builder's branch
/// as If, Else If, Else) and, right to left, its chevron, Add a child, its visibility's eye, its actions mark and the
/// Generate Dynamic Children mark. It drags to move the widget; widgets dragged onto it go before, inside or after it.
#[allow(clippy::too_many_arguments)]
fn tree_node(ai: &mut AiBuilder, schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, n: &Node, depth: usize, lines: &[bool], branch: Option<(&'static str, bool)>, query: &str, drop: &mut Option<(u64, u64, usize)>) {
    let on = editor.selected == Some(n.id);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW),
        if query.is_empty() { Sense::click_and_drag() } else { Sense::click() });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, n.display_name()));
    if on && !tree_scroll_locked(ui.ctx()) && ui.ctx().data_mut(|d| d.get_temp::<u64>(egui::Id::new("reveal_widget"))) == Some(n.id) {
        ui.scroll_to_rect(r, Some(egui::Align::Center));
        ui.ctx().data_mut(|d| d.remove::<u64>(egui::Id::new("reveal_widget")));
    }
    let indent = 9.0 + depth as f32 * TREE_STEP;
    let dragging = egui::DragAndDrop::payload::<DragItem>(ui.ctx());
    let pointer_y = ui.input(|i| i.pointer.hover_pos()).map(|p| p.y).unwrap_or(r.center().y);
    let insert_before = pointer_y < r.top() + r.height() * 0.25;
    let insert_inside = !insert_before && pointer_y <= r.bottom() - r.height() * 0.25 && n.can_take_child();
    let valid_move = !dragging.as_deref().is_some_and(|item| match item {
        DragItem::Move(id) => editor.root().and_then(|root| root.find(*id)).is_some_and(|source| source.find(n.id).is_some()),
        _ => false,
    });
    let hover_drop = query.is_empty() && dragging.is_some() && valid_move && ui.rect_contains_pointer(r);
    // Its name: an instance's own, else its component's or custom widget's.
    let mut label = n.display_name();
    if n.kind == Kind::PlaceholderWidget && n.name.is_empty() {
        // FFPlaceholderWidgetClass.placeholderLabel (0xbf969c): a page slot is named after its
        // parent, then " · " and what it holds.
        let parent = editor.root().and_then(|r| r.parent_of(n.id)).and_then(|(p, _)| editor.root().and_then(|r| r.find(p))).map(|p| p.kind);
        label = match parent {
            Some(Kind::TabBar) => "TabBar Page",
            Some(Kind::PageView) => "PageView Page",
            Some(Kind::Carousel) => "Carousel Page",
            Some(Kind::SwipeableStack) => "SwipeableStack Page",
            _ => "Placeholder",
        }
        .to_string();
    }
    if n.kind == Kind::ComponentRef && n.name.is_empty() {
        label = editor.project.component(n.props.component()).map(|c| c.name.clone()).unwrap_or("Missing".into());
    }
    if n.kind == Kind::CustomWidget && n.name.is_empty() && !n.props.custom_name().is_empty() { label = n.props.custom_name().clone(); }
    if let Some((branch, _)) = branch { label = branch.to_string(); }
    let instance = matches!(n.kind, Kind::ComponentRef | Kind::CustomWidget);
    let color = if instance { TREE_COMPONENT } else if n.props.visible { ROW_TEXT } else { ROW_COUNT };
    // A widget the search found: its name in white semibold (captures 28, 30).
    let found = !query.is_empty() && format!("{} {} {} {}", n.kind.label(), n.name, n.props.text(), n.props.label()).to_lowercase().contains(query);
    let color = if found { ROW_SELECTED_TEXT } else { color };
    // The row the open palette adds to, not selected (the panel stays on what it showed): violet, its name grey
    // (widgets/flutterflow/11-verticaldivider/00-refus-dans-column, 31-slidablelisttile/00).
    if !on && ui.ctx().data_mut(|d| d.get_temp::<u64>(egui::Id::new(TREE_ADD_POPOVER))) == Some(n.id) {
        ui.painter().with_clip_rect(ui.clip_rect().expand2(vec2(10.0, 0.0))).rect_filled(r.expand2(vec2(10.0, 0.0)), 0, TREE_ADD_TARGET);
    }
    // A SlidableListTile's row is a ListTile's (31-slidablelisttile/01-ajout).
    let icon = if n.kind == Kind::SlidableListTile { Kind::ListTile.icon() } else { n.kind.icon() };
    let painter = tree_row_paint(ui, r, depth, lines, icon, &label, color, instance || found, on, resp.hovered() || editor.hovered_tree == Some(n.id), in_selection_group(ui, n.id));
    if hover_drop {
        if insert_inside {
            painter.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.5, Color32::from_rgb(221, 151, 109)), StrokeKind::Inside);
        } else {
            let y = if insert_before { r.top() } else { r.bottom() };
            painter.line_segment([egui::pos2(r.left() + indent, y), egui::pos2(r.right(), y)], Stroke::new(2.0, ACCENT_HI));
        }
    }
    let has_kids = !n.children.is_empty();
    let collapsed = query.is_empty() && (editor.collapsed.contains(&n.id) || !span_rows_open(editor, ui.ctx(), n));
    let chevron = egui::pos2(r.right() - 2.0, r.center().y);
    if has_kids {
        paint_chevron(&painter, chevron, !collapsed);
        if resp.clicked() && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| (p.x - chevron.x).abs() < 12.0) {
            if collapsed {
                editor.collapsed.remove(&n.id);
                if n.kind == Kind::RichText { set_spans_open(ui.ctx(), n.id, true); }
            } else {
                editor.collapsed.insert(n.id);
                if n.kind == Kind::RichText { set_spans_open(ui.ctx(), n.id, false); }
            }
        }
    }
    let mut end = RowEnd::new(r, has_kids);
    // Every widget that holds children has it, as in the original (a Container holding its one child too); a
    // Conditional Builder's branches are its children.
    // The widgets made of fixed slots add none here: their pages, faces, header and views, cells (13-pageview,
    // 14-carousel, 15-expandable, 19-flippablecard, 20-swipeablestack, 21-datatable/01-ajout).
    let slots = matches!(n.kind, Kind::PageView | Kind::Carousel | Kind::SwipeableStack | Kind::Expandable | Kind::FlippableCard | Kind::PaginatedDataTable);
    if query.is_empty() && n.kind.accepts_children() && n.kind != Kind::ConditionalBuilder && !slots {
        tree_add_button(ui, &painter, n, ("tree_add_child", n.id), end.next(), r.center().y, branch.is_none_or(|(_, shown)| shown));
    }
    // The eye: a branch the builder shows (eye-off for the others), a widget shown on a condition (eye-off when the
    // builder hides it; an imported FlutterFlow condition is marked `conditional_visibility`), a hidden widget.
    let eye = match branch {
        Some((_, shown)) => Some(shown),
        None if !n.props.visible_if.is_empty() || n.props.spec.contains_key("conditional_visibility") => Some(n.props.show_in_builder),
        None => (!n.props.visible).then_some(false),
    };
    if let Some(shown) = eye {
        crate::render::widget_icons::WidgetIcon::new("material", if shown { '\u{e6bd}' } else { '\u{e6be}' })
            .paint(&painter, egui::pos2(end.next(), r.center().y), 16.0, if shown { ROW_SELECTED_TEXT } else { ROW_TEXT });
    }
    // A widget hidden at some screen size: the devices icon (proprietes 03-column/70-responsive-1-off).
    if !n.props.responsive_visibility.values().into_iter().all(|v| v) {
        crate::render::widget_icons::WidgetIcon::new("material", '\u{e1cb}').paint(&painter, egui::pos2(end.next(), r.center().y), 16.0, ROW_TEXT);
    }
    if n.flows.iter().any(|f| !f.actions.is_empty()) {
        TREE_ACTIONS_ICON.paint(&painter, egui::pos2(end.next(), r.center().y), 16.0, TREE_ACTIONS);
    }
    if n.inspector.dynamic.is_some() {
        TREE_DYNAMIC_ICON.paint(&painter, egui::pos2(end.next(), r.center().y), 14.0, TREE_DYNAMIC);
    }
    if !n.animations.is_empty() {
        painter.text(egui::pos2(end.next(), r.center().y), Align2::CENTER_CENTER, "▶", FontId::proportional(11.0), ACCENT_HI);
    }
    if resp.hovered() {
        editor.hovered_tree = Some(n.id);
    }
    if query.is_empty() && resp.drag_started() {
        editor.selected = Some(n.id);
        egui::DragAndDrop::set_payload(ui.ctx(), DragItem::Move(n.id));
    }
    if resp.clicked() {
        editor.selected = Some(n.id);
    }
    if hover_drop && ui.input(|i| i.pointer.any_released()) {
        if let Some(item) = egui::DragAndDrop::take_payload::<DragItem>(ui.ctx()) {
            let root = editor.root().cloned();
            if let Some(root) = root {
                let target = if insert_inside { Some((n.id, n.children.len())) }
                    else { root.parent_of(n.id).map(|(p, i)| (p, if insert_before { i } else { i + 1 }))
                        .or_else(|| n.can_take_child().then_some((n.id, n.children.len()))) };
                if let Some((parent, idx)) = target {
                    match (*item).clone() {
                        DragItem::Move(id) => { editor.collapsed.remove(&parent); *drop = Some((id, parent, idx)); },
                        DragItem::New(k) => editor.add_kind(k, Some((parent, idx))),
                        DragItem::Component(c) => editor.add_component(c, Some((parent, idx))),
                        DragItem::CustomWidget(name) => crate::editor::code::custom::insert_named_widget(schema, editor, &name, Some((parent, idx))),
                        DragItem::PageElement(key) => add_page_element(editor, key),
                    }
                }
            }
        }
    }
    resp.context_menu(|ui| widget_menu(ai, editor, ui, n.id));
}

/// Right-click menu shared by the tree and the canvas.
pub fn widget_menu(ai: &mut AiBuilder, editor: &mut Editor, ui: &mut Ui, id: u64) {
    editor.selected = Some(id);
    let Some(node) = editor.root().and_then(|r| r.find(id)).cloned() else { return };
    ui.set_width(300.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    // Icon row (panels/02-explorer/28-rclick-image, hover-wm-*).
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (glyph, tip, red) in [('\u{ef80}', "Cut (⌘ + X)", false), ('\u{e190}', "Copy (⌘ + C)", false), ('\u{f05d0}', "Paste (⌘ + P)", false),
            ('\u{e68c}', "Undo (⌘ + Z)", false), ('\u{e512}', "Redo (⌘+Shift+Z)", false), ('\u{efa9}', "Delete", true)] {
            let (rect, response) = ui.allocate_exact_size(vec2(36.0, 34.0), Sense::click());
            ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { PANEL }, Stroke::new(1.0, BORDER), StrokeKind::Inside);
            crate::render::widget_icons::WidgetIcon::new("material", glyph).paint(ui.painter(), rect.center(), 18.0, if red { RED } else { TEXT });
            if response.on_hover_text(tip).clicked() {
                match tip {
                    "Cut (⌘ + X)" => { editor.copy_selected(); editor.delete_selected(); }
                    "Copy (⌘ + C)" => editor.copy_selected(),
                    "Paste (⌘ + P)" => editor.paste(),
                    "Undo (⌘ + Z)" => editor.do_undo(),
                    "Redo (⌘+Shift+Z)" => editor.do_redo(),
                    _ => editor.delete_selected(),
                }
                ui.close();
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
    let takes_children = node.can_take_child();
    let themed = crate::editor::theme::widgets::supports(node.kind);
    let row = |ui: &mut Ui, glyph: char, label: &str, info: Option<&str>, enabled: bool| -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), if enabled { Sense::click() } else { Sense::hover() });
        if response.hovered() && enabled { ui.painter().rect_filled(rect, 4, PANEL2); }
        let color = if enabled { TEXT } else { MUTED };
        crate::render::widget_icons::WidgetIcon::new("material", glyph).paint(ui.painter(), rect.left_center() + vec2(14.0, 0.0), 16.0, color);
        let text = ui.painter().text(rect.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, label,
            FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), color);
        if let Some(info) = info {
            let center = egui::pos2(text.right() + 10.0, rect.center().y);
            ui.painter().circle_stroke(center, 5.5, Stroke::new(1.0, MUTED));
            ui.painter().text(center, Align2::CENTER_CENTER, "i", FontId::proportional(8.5), MUTED);
            ui.interact(egui::Rect::from_center_size(center, vec2(14.0, 14.0)), ui.id().with(("menu_info", label)), Sense::hover()).on_hover_text(info);
        }
        response
    };
    if row(ui, '\u{e375}', "Duplicate (⌘+D)", None, true).clicked() { editor.duplicate_selected(); ui.close(); }
    if takes_children && row(ui, '\u{ee3c}', "Insert Widget (⌘+Shift+F)", None, true).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::studio::dialogs::GALLERY_TAB), 3usize));
        editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None });
        ui.close();
    }
    if row(ui, '\u{e6f8}', "Wrap Widget (⌘+B)", None, true).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(WIDGET_PICKER), (id, false)));
        ui.close();
    }
    if row(ui, '\u{e625}', "Replace Widget", None, true).clicked() {
        if !replacements(node.kind).is_empty() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(WIDGET_PICKER), (id, true))); }
        ui.close();
    }
    if node.children.len() <= 1 && row(ui, '\u{e518}', "Remove Widget", Some("Remove this widget from the tree. The removed widget's children will move to be under its parent.\n\nThis is different from delete, which would delete the widget and all of its children."), true).clicked() {
        remove_keep_children(editor, id);
        ui.close();
    }
    row(ui, '\u{ef6e}', "Add Comment", None, false).on_hover_text("Comments are kept on FlutterFlow's servers.");
    if row(ui, '\u{e2bb}', "Copy Widget Style (⌘+Shift+C)", Some("Copy the style of this widget, including properties set from variables."), true).clicked() {
        ui.ctx().copy_text(serde_json::to_string(&node.props).unwrap_or_default());
        editor.toast("Widget style copied");
        ui.close();
    }
    if row(ui, '\u{e176}', "Copy Widget Code (⌘+J)", None, true).clicked() {
        ui.ctx().copy_text(crate::export::codegen::widget_code(&editor.project, &node));
        editor.toast("Copied widget code!");
        ui.close();
    }
    row(ui, '\u{ef04}', "Get Bug Report Code", None, false).on_hover_text("Bug report codes come from FlutterFlow's servers.");
    if row(ui, '\u{e190}', "Copy AI Selector (⌘+L)", Some("Copy a selector that FullApp's AI agent can paste into a prompt to target this widget"), true).clicked() {
        ui.ctx().copy_text(ai_selector(editor, &node));
        ui.close();
    }
    if row(ui, '\u{e915}', "Convert to Component", None, true).clicked() { editor.convert_to_component(); ui.close(); }
    if row(ui, '\u{efa1}', "Save as Template", None, true).clicked() {
        match crate::marketplace::save(&editor.project, crate::marketplace::ItemKind::Element, &node.display_name(), "", crate::marketplace::Content::Node(node.clone())) {
            Ok(name) => editor.toast(format!("Saved template {name}")),
            Err(error) => editor.toast(error),
        }
        ui.close();
    }
    if themed && row(ui, '\u{f3f6}', "Save as Theme Style Widget", None, true).clicked() { editor.save_selected_as_theme_widget(); ui.close(); }
    if takes_children { row(ui, '\u{eea9}', "Generate Component", None, false).on_hover_text("Generating components uses FlutterFlow's online AI."); }
    ui.add_space(4.0);
    ui.separator();
    ui.label(RichText::new("AI Agent").strong().size(12.5).color(TEXT));
    if row(ui, '\u{eea9}', "Add Widget to Context", Some("Attach this widget to the AI Agent as context"), true).clicked() {
        let context = ai_selector(editor, &node);
        ai.attach(context, false);
        ui.close();
    }
}

/// The text the AI Agent and Copy AI Selector use for a widget.
fn ai_selector(editor: &Editor, node: &Node) -> String {
    let name = if node.name.is_empty() { node.kind.label().to_string() } else { node.name.clone() };
    format!("[Widget \"{name}\" ({}) on {}]", node.kind.label(), editor.editing_name())
}

/// "Remove Widget": the widget leaves the tree and its children take its place.
pub(crate) fn remove_keep_children(editor: &mut Editor, id: u64) {
    let Some((parent, index)) = editor.root().and_then(|r| r.parent_of(id)) else { return };
    // Without a child it is a delete (the only page of a Page View stays); with one, the child takes its place, so the
    // parent must take it: a span of a Rich Text, the action of a slidable tile, a Tab Bar's tab don't go to a Column.
    let refusal = editor.root().and_then(|root| {
        let node = root.find(id)?;
        let mut p = root.find(parent)?.clone();
        if node.children.is_empty() { return editor.leaving_refusal(id); }
        p.children.retain(|c| c.id != id);
        node.children.iter().find_map(|c| { let why = p.refusal(c.kind); p.children.push(c.clone()); why })
            .or_else(|| (p.kind == Kind::TabBar).then(|| "Add a tab in the \"Active Tab\" selector".to_string()))
    });
    if let Some(why) = refusal {
        editor.toast(why);
        return;
    }
    let Some(root) = editor.root_mut() else { return };
    let Some(node) = root.remove(id) else { return };
    if let Some(p) = root.find_mut(parent) {
        for (offset, child) in node.children.into_iter().enumerate() { p.children.insert((index + offset).min(p.children.len()), child); }
    }
    editor.selected = Some(parent);
}

const WIDGET_PICKER: &str = "wrap_replace_picker";

/// What Wrap Widget offers (panels/02-explorer/29, 31).
const WRAP_CHOICES: &[Kind] = &[Kind::Container, Kind::Card, Kind::Column, Kind::Row, Kind::Stack, Kind::ListView,
    Kind::GridView, Kind::Wrap, Kind::Form, Kind::Blur, Kind::MouseRegion, Kind::Transform, Kind::Tooltip,
    Kind::ConditionalBuilder, Kind::Draggable, Kind::ShaderWrapper, Kind::DragTarget, Kind::Flex, Kind::AspectRatio];

/// What Replace Widget offers for a kind (panels/02-explorer/30, 32-replace-Column); kinds the
/// original offers nothing for (Slider, Switch, CheckboxListTile, ListTile) open no dialog.
fn replacements(kind: Kind) -> Vec<Kind> {
    let layouts = [Kind::Column, Kind::Row, Kind::Wrap, Kind::StaggeredView, Kind::ListView, Kind::GridView, Kind::Flex];
    match kind {
        Kind::Image => vec![Kind::CircleImage, Kind::Container],
        k if layouts.contains(&k) => layouts.iter().copied().filter(|other| *other != k).collect(),
        _ => vec![],
    }
}

/// The Wrap Widget / Replace Widget dialog.
pub fn widget_picker_dialog(editor: &mut Editor, ctx: &egui::Context) {
    let key = egui::Id::new(WIDGET_PICKER);
    let Some((id, replace)) = ctx.data(|d| d.get_temp::<(u64, bool)>(key)) else { return };
    let Some(kind) = editor.root().and_then(|r| r.find(id)).map(|n| n.kind) else { ctx.data_mut(|d| d.remove::<(u64, bool)>(key)); return };
    let choices = if replace { replacements(kind) } else { WRAP_CHOICES.to_vec() };
    let (mut close, mut pick) = (false, None);
    let frame = egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(20));
    egui::Modal::new(egui::Id::new("widget_picker_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(400.0);
        ui.label(RichText::new(if replace { "Replace Widget" } else { "Wrap Widget" }).font(FontId::new(14.0, crate::render::bold_family())).color(TEXT));
        ui.add_space(8.0);
        let subtitle = if replace { format!("Select what you want to replace this {} widget with.", kind.label()) } else { "Select what you want to wrap this widget in.".to_string() };
        ui.label(RichText::new(subtitle).color(MUTED).size(13.0));
        ui.add_space(6.0);
        egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, ACCENT.gamma_multiply(0.4))).corner_radius(6).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.label(RichText::new("ⓘ  This could cause an error depending on the layout.").color(TEXT).size(13.0));
        });
        ui.add_space(10.0);
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            for row in choices.chunks(3) {
                ui.horizontal(|ui| {
                    for kind in row {
                        let (rect, response) = ui.allocate_exact_size(vec2(94.0, 100.0), Sense::click());
                        ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { BG }, Stroke::new(1.0, if response.hovered() { ACCENT } else { BORDER }), StrokeKind::Inside);
                        kind.icon().paint(ui.painter(), rect.center() - vec2(0.0, 12.0), 30.0, MUTED);
                        ui.painter().text(egui::pos2(rect.center().x, rect.center().y + 26.0), Align2::CENTER_CENTER, palette_label(*kind),
                            FontId::new(12.5, egui::FontFamily::Name("storyboard".into())), MUTED);
                        if response.clicked() { pick = Some(*kind); }
                    }
                });
                ui.add_space(8.0);
            }
        });
        ui.add_space(6.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new("Cancel").fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).min_size(vec2(84.0, 34.0))).clicked() { close = true; }
        });
    });
    if let Some(kind) = pick {
        editor.selected = Some(id);
        if replace { replace_widget(editor, id, kind); } else { editor.wrap_selected(kind); }
        close = true;
    }
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ctx.data_mut(|d| d.remove::<(u64, bool)>(key)); }
}

/// Replace a widget with another kind, keeping its children and name.
fn replace_widget(editor: &mut Editor, id: u64, kind: Kind) {
    let Some(root) = editor.root_mut() else { return };
    let Some(node) = root.find_mut(id) else { return };
    let mut fresh = Node::new(kind);
    fresh.id = node.id;
    fresh.name = node.name.clone();
    fresh.children = std::mem::take(&mut node.children);
    *node = fresh;
}

// ---------------------------------------------------------------- search

// _SearchPageState::_restingState 0x1d4535c and _noMatches 0x1d451d0.
const SEARCH_MESSAGE_PADDING: f32 = 24.0;
const SEARCH_DESCRIPTION_WIDTH: f32 = 220.0;

fn no_search_matches(query: &str, all_categories: bool) -> String {
    if all_categories {
        format!("No matches for “{query}”.")
    } else {
        format!("No matches for “{query}” in the selected categories.")
    }
}

fn search(schema: &mut SchemaUi, left_panel: &mut LeftPanel, editor: &mut Editor, ui: &mut Ui) {
    // Data, Design, State, Code, Pages & Components (panels/03-search/01-filter-menu).
    const CATEGORIES: [&str; 5] = ["Data", "Design", "State", "Code", "Pages & Components"];
    let filter_id = egui::Id::new("project_search_filters");
    let mut filters = ui.ctx().data_mut(|data| data.get_temp::<[bool; 5]>(filter_id).unwrap_or([true; 5]));
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, ACCENT_HI)).corner_radius(8)
        .inner_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(RichText::new("\u{e998}").family(egui::FontFamily::Name("flutterflow-icons".into())).size(14.0).color(MUTED));
            let clear = !left_panel.search_query.is_empty();
            let width = (ui.available_width() - if clear { 60.0 } else { 38.0 }).max(60.0);
            ui.add(egui::TextEdit::singleline(&mut left_panel.search_query).hint_text("Search the project")
                .frame(false).desired_width(width));
            if clear && ui.add(egui::Button::new(RichText::new("✕").size(12.0).color(MUTED)).frame(false)).clicked() { left_panel.search_query.clear(); }
            let tip = if filters == [true; 5] { "Searching everything" } else { "Searching selected categories" };
            let filter = icon_button(ui, '\u{e986}', tip, filters != [true; 5]);
            egui::Popup::menu(&filter).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                ui.label(RichText::new("Search in").color(MUTED).size(12.5));
                let mut all = filters == [true; 5];
                if ui.checkbox(&mut all, "All").changed() { filters = [all; 5]; }
                ui.separator();
                for (index, name) in CATEGORIES.iter().enumerate() {
                    ui.checkbox(&mut filters[index], *name);
                }
            });
        });
    });
    ui.ctx().data_mut(|data| data.insert_temp(filter_id, filters));
    let raw = left_panel.search_query.trim().to_string();
    let query = raw.to_lowercase();
    if query.is_empty() {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let content = rect.shrink(SEARCH_MESSAGE_PADDING);
        let center = content.center();
        paint_icon(ui, center - vec2(0.0, 42.0), '\u{e998}', 32.0, MUTED.gamma_multiply(0.5));
        ui.painter().text(center - vec2(0.0, 4.0), Align2::CENTER_CENTER, "Find anything in your project",
            FontId::new(13.0, egui::FontFamily::Name("storyboard-bold".into())), TEXT);
        let mut job = egui::text::LayoutJob::simple("Search by name to see everywhere it is used.".into(),
            FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), MUTED,
            SEARCH_DESCRIPTION_WIDTH.min(content.width().max(1.0)));
        job.halign = egui::Align::Center;
        let description = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(center.x, center.y + 16.0), description, MUTED);
        return;
    }
    // (open target, icon, name, kind, usages when the row folds open)
    enum Target { Doc(Editing), Code(usize), None }
    let mut hits: Vec<(Target, crate::render::widget_icons::WidgetIcon, String, String, Option<Vec<String>>)> = vec![];
    if filters[4] {
        for page in editor.project.pages.iter().filter(|p| p.name.to_lowercase().contains(&query)) {
            let used = usages_of(editor, "page", page.id).into_iter().map(|(_, name)| name).collect();
            hits.push((Target::Doc(Editing::Page(page.id)), crate::render::widget_icons::PAGE, page.name.clone(), "Page".into(), Some(used)));
        }
        for component in editor.project.components.iter().filter(|c| c.name.to_lowercase().contains(&query)) {
            let used = usages_of(editor, "component", component.id).into_iter().map(|(_, name)| name).collect();
            hits.push((Target::Doc(Editing::Component(component.id)), crate::render::widget_icons::COMPONENT, component.name.clone(), "Component".into(), Some(used)));
        }
    }
    if filters[2] {
        for page in &editor.project.pages {
            for var in page.state.iter().filter(|v| v.name.to_lowercase().contains(&query) || page.name.to_lowercase().contains(&query)) {
                hits.push((Target::Doc(Editing::Page(page.id)), panel_icon('\u{e938}'), var.name.clone(), format!("Page State • {}", page.name), Some(vec![])));
            }
        }
        for var in editor.project.app_state.iter().filter(|v| v.name.to_lowercase().contains(&query)) {
            hits.push((Target::None, panel_icon('\u{e938}'), var.name.clone(), "App State".into(), Some(vec![])));
        }
    }
    if filters[0] {
        for data_type in editor.project.data_types.iter().filter(|d| d.name.to_lowercase().contains(&query)) {
            hits.push((Target::None, panel_icon('\u{e9c5}'), data_type.name.clone(), "Data Type".into(), Some(vec![])));
        }
        for item in editor.project.enums.iter().filter(|e| e.name.to_lowercase().contains(&query)) {
            hits.push((Target::None, panel_icon('\u{e9c5}'), item.name.clone(), "Enum".into(), Some(vec![])));
        }
    }
    if filters[3] {
        for (index, file) in editor.project.custom_code.iter().enumerate().filter(|(_, f)| f.name.to_lowercase().contains(&query)) {
            let icon = if file.category == "Widgets" { crate::render::widget_icons::CUSTOM } else { panel_icon('\u{e91e}') };
            hits.push((Target::Code(index), icon, file.name.clone(), "Custom Code".into(), Some(vec![])));
        }
    }
    if filters[1] {
        // The query itself as a font family, with the widgets that use it (panels/03-search/02-type-image).
        let mut used = vec![];
        for page in &editor.project.pages {
            page.root.walk(&mut |node| if node.props.button().font_family.eq_ignore_ascii_case(&raw) { used.push(format!("{} › {}", page.name, node.display_name())); });
        }
        hits.push((Target::None, panel_icon('\u{e9fa}'), raw.clone(), "Hardcoded Font".into(), Some(used)));
    }
    if hits.is_empty() {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let content = rect.shrink(SEARCH_MESSAGE_PADDING);
        let message = no_search_matches(&raw, filters == [true; 5]);
        let mut job = egui::text::LayoutJob::simple(message,
            FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), MUTED,
            content.width().max(1.0));
        job.halign = egui::Align::Center;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(content.center().x, content.center().y - galley.size().y / 2.0), galley, MUTED);
        return;
    }
    ui.add_space(10.0);
    ui.label(RichText::new(if hits.len() == 1 { "1 result".to_string() } else { format!("{} results", hits.len()) }).size(12.0).color(MUTED));
    let footer = 30.0;
    egui::ScrollArea::vertical().id_salt("project_search_results").auto_shrink([false, false]).max_height((ui.available_height() - footer).max(40.0)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (index, (target, icon, name, kind, usages)) in hits.into_iter().enumerate() {
            let open_id = egui::Id::new(("search_result_open", index, &name, &kind));
            let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
            if response.hovered() { ui.painter().rect_filled(rect, 4, PANEL2); }
            let mut x = rect.left() + 6.0;
            if usages.is_some() {
                ui.painter().text(egui::pos2(x + 4.0, rect.center().y), Align2::CENTER_CENTER, if open { "⌄" } else { "›" }, FontId::proportional(14.0), MUTED);
            }
            x += 16.0;
            icon.paint(ui.painter(), egui::pos2(x + 6.0, rect.center().y), 14.0, MUTED);
            let name_galley = ui.painter().text(egui::pos2(x + 18.0, rect.center().y), Align2::LEFT_CENTER, &name, FontId::new(13.0, crate::render::bold_family()), TEXT);
            let count = usages.as_ref().filter(|_| open).map(|u| format!(" • {}", u.len())).unwrap_or_default();
            ui.painter().text(egui::pos2(name_galley.right() + 8.0, rect.center().y), Align2::LEFT_CENTER, format!("{kind}{count}"), FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), MUTED);
            if response.clicked() {
                if usages.is_some() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(open_id, open)); }
                match target {
                    Target::Doc(editing) => { editor.editing = editing; editor.selected = None; }
                    Target::Code(index) => { editor.left = LeftTab::CustomCode; schema.code_sel = index; }
                    Target::None => {}
                }
            }
            if open {
                if let Some(usages) = usages {
                    if usages.is_empty() { ui.add_space(4.0); ui.label(RichText::new("      Not used anywhere yet.").color(MUTED).size(12.5)); ui.add_space(4.0); }
                    for usage in usages { ui.label(RichText::new(format!("      {usage}")).color(MUTED).size(12.5)); }
                }
            }
        }
    });
    // Keyboard hints under the results (panels/03-search/02-type-image).
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), footer), Sense::hover());
    let mut x = rect.left() + 4.0;
    for (keys, word) in [("↑ ↓", "navigate"), ("→ ←", "expand"), ("ENTER", "open")] {
        let k = ui.painter().text(egui::pos2(x, rect.center().y), Align2::LEFT_CENTER, keys, FontId::new(11.5, crate::render::bold_family()), TEXT);
        let w = ui.painter().text(egui::pos2(k.right() + 6.0, rect.center().y), Align2::LEFT_CENTER, word, FontId::new(11.5, egui::FontFamily::Name("storyboard".into())), MUTED);
        x = w.right() + 14.0;
    }
}

// ---------------------------------------------------------------- components

fn components(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui) {
    self::palette(schema, canvas, left_panel, palette, editor, ui);
}

// ---------------------------------------------------------------- data types

pub(crate) fn var_row(ui: &mut Ui, v: &mut Variable, show_default: bool, show_persist: bool, data_types: &[String]) -> bool {
    let mut delete = false;
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut v.name).desired_width(96.0));
        egui::ComboBox::from_id_salt(ui.next_auto_id()).width(84.0).selected_text(v.ty.label()).show_ui(ui, |ui| {
            for t in VarType::ALL {
                ui.selectable_value(&mut v.ty, t, t.label());
            }
        });
        if v.ty == VarType::DataType || v.ty == VarType::Enum {
            let want_enum = v.ty == VarType::Enum;
            let shown = if v.data_type.is_empty() { if want_enum { "enum…".to_string() } else { "type…".to_string() } } else { v.data_type.clone() };
            egui::ComboBox::from_id_salt(ui.next_auto_id()).width(80.0).selected_text(shown).show_ui(ui, |ui| {
                for d in data_types {
                    let is_enum = d.starts_with("enum:");
                    if is_enum == want_enum {
                        let name = d.trim_start_matches("enum:").to_string();
                        ui.selectable_value(&mut v.data_type, name.clone(), name);
                    }
                }
            });
        }
        ui.checkbox(&mut v.is_list, "List").on_hover_text("Is a list of values");
        if ui.small_button("🗑").clicked() {
            delete = true;
        }
    });
    ui.horizontal(|ui| {
        if show_default {
            ui.label(RichText::new("Default").color(MUTED).size(12.0));
            match v.ty {
                VarType::Boolean => {
                    let mut b = v.default == "true";
                    if ui.checkbox(&mut b, "").changed() {
                        v.default = b.to_string();
                    }
                }
                _ => {
                    ui.add(egui::TextEdit::singleline(&mut v.default).desired_width(120.0));
                }
            }
        }
        if show_persist {
            ui.checkbox(&mut v.persisted, "Persisted").on_hover_text("Kept on the device between launches");
        }
    });
    delete
}

pub(crate) fn data_types(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Data Types").strong().size(14.0).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Create").clicked() {
                let n = editor.project.data_types.len() + 1;
                editor.project.scope().data_types.push(DataType { name: format!("NewType{n}"), fields: vec![Variable::new("name", VarType::String, "")], folder: String::new() });
                schema.selected_type = editor.project.data_types.len() - 1;
            }
        });
    });
    ui.label(RichText::new("Custom data structures your app can store and pass around.").color(MUTED).size(12.0));
    ui.add_space(6.0);
    if editor.project.data_types.is_empty() {
        ui.label(RichText::new("No data types yet.").color(MUTED));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, d) in editor.project.data_types.iter().enumerate() {
            if ui.selectable_label(schema.selected_type == i, &d.name).clicked() {
                schema.selected_type = i;
            }
        }
    });
    ui.separator();
    let names: Vec<String> = editor.project.data_types.iter().map(|d| d.name.clone()).chain(editor.project.enums.iter().map(|e| format!("enum:{}", e.name))).collect();
    let idx = schema.selected_type.min(editor.project.data_types.len() - 1);
    let mut remove_type = false;
    {
        let dt = &mut editor.project.scope().data_types[idx];
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut dt.name);
            if ui.small_button("🗑").on_hover_text("Delete data type").clicked() {
                remove_type = true;
            }
        });
        section_title(ui, "Fields");
        let mut del = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (i, f) in dt.fields.iter_mut().enumerate() {
                card(ui, |ui| {
                    if var_row(ui, f, false, false, &names) {
                        del = Some(i);
                    }
                });
                ui.add_space(4.0);
            }
            if ui.button("+ Add Field").clicked() {
                dt.fields.push(Variable::new(&format!("field{}", dt.fields.len() + 1), VarType::String, ""));
            }
        });
        if let Some(i) = del {
            dt.fields.remove(i);
        }
    }
    if remove_type {
        editor.project.scope().data_types.remove(idx);
        schema.selected_type = 0;
    }
}

pub(crate) fn app_state(editor: &mut Editor, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("App State").strong().size(14.0).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Add Field").clicked() {
                let n = editor.project.app_state.len() + 1;
                editor.project.scope().app_state.push(Variable::new(&format!("variable{n}"), VarType::String, ""));
            }
        });
    });
    ui.label(RichText::new("Values every page can read and change. Show one in a text with {{name}}.").color(MUTED).size(12.0));
    ui.add_space(6.0);
    let names: Vec<String> = editor.project.data_types.iter().map(|d| d.name.clone()).chain(editor.project.enums.iter().map(|e| format!("enum:{}", e.name))).collect();
    let mut del = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (i, v) in editor.project.scope().app_state.iter_mut().enumerate() {
            card(ui, |ui| {
                if var_row(ui, v, true, true, &names) {
                    del = Some(i);
                }
            });
            ui.add_space(4.0);
        }
        if editor.project.app_state.is_empty() {
            ui.label(RichText::new("No app state yet.").color(MUTED));
        }
    });
    if let Some(i) = del {
        editor.project.scope().app_state.remove(i);
    }
}

// ---------------------------------------------------------------- media

pub(crate) fn media(left_panel: &mut LeftPanel, editor: &mut Editor, ui: &mut Ui) {
    crate::render::media::library(left_panel, editor, ui);
}

// ---------------------------------------------------------------- theme

pub const FONTS: &[&str] = &["Rubik", "Inter Tight", "Inter", "Readex Pro", "Outfit", "Plus Jakarta Sans", "Urbanist", "Manrope", "Sora", "Space Grotesk", "Roboto", "Poppins", "Montserrat", "Open Sans", "Lato"];

pub(crate) fn theme(schema: &mut SchemaUi, canvas: &mut CanvasView, editor: &mut Editor, ui: &mut Ui) {
    crate::editor::theme::panel(schema, canvas, editor, ui);
}

// ---------------------------------------------------------------- settings

pub(crate) fn settings(app: &mut FlowApp, ui: &mut Ui) {
    header(ui, "Settings and Integrations");
    egui::ScrollArea::vertical().show(ui, |ui| {
        section_title(ui, "General");
        card(ui, |ui| {
            egui::Grid::new("gen").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                ui.label("Project name");
                ui.text_edit_singleline(&mut *app.project.part(|p| &mut p.name));
                ui.end_row();
                ui.label("Package name");
                ui.text_edit_singleline(&mut *app.project.part(|p| &mut p.package_name));
                ui.end_row();
                ui.label("Initial page");
                let cur = app.project.page(app.project.initial_page).map(|p| p.name.clone()).unwrap_or_default();
                let pages: Vec<(u64, String)> = app.project.pages.iter().map(|p| (p.id, p.name.clone())).collect();
                egui::ComboBox::from_id_salt("initial").selected_text(cur).show_ui(ui, |ui| {
                    let mut initial = app.project.part(|p| &mut p.initial_page);
                    for (id, name) in pages {
                        ui.selectable_value(&mut *initial, id, name);
                    }
                });
                ui.end_row();
            });
        });
        section_title(ui, "Navigation");
        card(ui, |ui| {
            ui.checkbox(&mut *app.project.part(|p| &mut p.show_nav_bar), "Show the bottom navigation bar");
            ui.label(RichText::new("Pages with \"Show on Nav Bar\" turned on appear in it.").color(MUTED).size(12.0));
            for p in app.project.scope().pages.iter_mut() {
                ui.horizontal(|ui| {
                    let mut on = p.nav_item.is_some();
                    if ui.checkbox(&mut on, &p.name).changed() {
                        p.nav_item = if on { Some(NavItem { label: p.name.clone(), icon: "home".into() }) } else { None };
                    }
                    if let Some(it) = p.nav_item.as_mut() {
                        ui.add(egui::TextEdit::singleline(&mut it.label).desired_width(80.0));
                        icon_combo(ui, &format!("navicon{}", p.id), &mut it.icon);
                    }
                });
            }
        });
        section_title(ui, "Code");
        card(ui, |ui| {
            if ui.button("</>  View code").clicked() {
                app.dialogs.code_open = true;
            }
            if ui.button("⬇  Download code…").clicked() {
                app.download_code();
            }
            if ui.button("⚡  Local Run…").on_hover_text("Run on your devices with the Flutter SDK").clicked() {
                app.local.open = true;
            }
        });
        section_title(ui, "Online services");
        card(ui, |ui| {
            ui.label(RichText::new("Firebase, Supabase, publishing and team features need an online account; this version works offline only.").color(MUTED).size(12.0));
        });
    });
}

pub fn icon_combo(ui: &mut Ui, id: &str, v: &mut String) {
    let label = |name: &str| {
        let mut job = egui::text::LayoutJob::default();
        job.append(&icon_glyph(name).to_string(), 0.0,
            egui::TextFormat::simple(crate::render::nav_icons::font(16.0), TEXT));
        job.append(&format!("  {name}"), 0.0,
            egui::TextFormat::simple(FontId::proportional(12.0), TEXT));
        job
    };
    egui::ComboBox::from_id_salt(id).width(130.0).selected_text(label(v)).show_ui(ui, |ui| {
        for n in ICON_NAMES {
            ui.selectable_value(v, n.to_string(), label(n));
        }
    });
}

pub fn _unused(_: Color32) {}

/// "Folder Name" (panels/01-palette/35-plus-add-folder): New Folder Name..., Cancel, Create Folder.
pub fn folder_dialog(editor: &mut Editor, ctx: &egui::Context) {
    let Some((mut name, flow)) = editor.file_editor.new_folder.clone() else { return };
    let mut config = crate::editor::code::file_editor::configuration(&editor.project);
    let valid = !name.trim().is_empty() && name.trim() == name && !name.contains(['/', '\\'])
        && !["pages", "components", "customcode", "flutter", "android", "ios"].contains(&name.to_lowercase().as_str())
        && !config.folders.iter().any(|f| f.name.eq_ignore_ascii_case(&name));
    let mut finish = false;
    let frame = egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(18));
    egui::Modal::new(egui::Id::new("folder_name_dialog")).frame(frame).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.label(RichText::new("Folder Name").font(FontId::new(14.0, crate::render::bold_family())).color(TEXT));
        ui.add_space(8.0);
        let r = ui.add_sized([ui.available_width(), 34.0], egui::TextEdit::singleline(&mut name).hint_text("New Folder Name...").id(egui::Id::new("new_explorer_folder")).vertical_align(egui::Align::Center));
        if ui.memory(|m| m.focused().is_none()) { r.request_focus(); }
        ui.add_space(10.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(valid, egui::Button::new(RichText::new("Create Folder").color(Color32::WHITE)).fill(ACCENT).corner_radius(8).min_size(vec2(0.0, 32.0))).clicked()
                || (valid && r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                config.folders.push(crate::editor::code::file_editor::Folder { name: name.clone(), flow, ..Default::default() });
                crate::editor::code::file_editor::store(editor.project.scope(), &config);
                finish = true;
            }
            if ui.add(egui::Button::new("Cancel").fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).min_size(vec2(0.0, 32.0))).clicked() { finish = true; }
        });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { finish = true; }
    editor.file_editor.new_folder = if finish { None } else { Some((name, flow)) };
}

pub mod page_elements;
pub mod palette;
pub mod palette_search;
pub mod palette_templates;
pub mod palette_view;
pub mod widget_templates;
