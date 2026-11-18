//! Gate T6 (PLAN_MIGRATION.md, phase 5): the canvas against Flutter, image by image.
//!
//! The cases ([`cases`]) are pages of one project. `cargo test canvas_t6_export -- --ignored` writes that project's
//! generated code into golden/canvas/ (lib/, pubspec.yaml, the list lib/t6_cases.dart); `flutter test
//! --update-goldens` there renders each page with Flutter into golden/canvas/refs/<widget>/<case>.png, and each
//! node's box into refs/<widget>/<case>.boxes.json; `cargo test canvas_t6 -- --ignored --nocapture` draws the same
//! pages with the canvas (no frame, no status bar, no safe area: only the page) at the same logical size and pixel
//! ratio, and scores each pair: the images, and the canvas's boxes against Flutter's (conception § 3.10, the dump
//! format `[{ id, kind, role, rect }]` in dp, from the exact engine's dump). golden/canvas/run.sh does the three;
//! golden/canvas/README.md has the baseline and how to read the scores.

#[cfg(test)]
pub(crate) mod tests {
    use crate::model::{Align9, ColorRef, CrossAxis, Kind, MainAxis, Node, Project, SizeMode, TextAlignment, TextOverflowMode};
    use egui::{pos2, vec2, Rect};
    use image::{Rgba, RgbaImage};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    /// The device pixel ratio of both images (a Retina screen at 100 %).
    const DPR: f32 = 2.0;
    /// A pixel matches when no channel differs by more than this (antialiasing, colour rounding).
    const TOLERANCE: i32 = 16;
    /// A pixel is content (not the page's background) past this difference.
    const CONTENT: i32 = 12;
    /// A pixel belongs to the nearest layout colour (or the background) within this.
    const COLOR_MATCH: i32 = 24;
    /// Pieces of one colour this many pixels apart or less (across, down) are one region: the glyphs of a line join
    /// into one box, the lines of a paragraph stay apart.
    const MERGE: (i32, i32) = (10, 2);

    pub struct Case {
        pub widget: &'static str,
        pub name: &'static str,
        pub size: [f32; 2],
        pub root: Node,
    }

    // ------------------------------------------------------------------ cases

    fn boxed(w: f32, h: f32, color: &str) -> Node {
        Node::new(Kind::Container).with(|p| {
            p.width = w;
            p.height = h;
            *p.fill_mut() = ColorRef::theme(color);
        })
    }

    fn custom(hex: u32) -> ColorRef {
        ColorRef::Custom([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255])
    }

    fn text(t: &str, style: &str) -> Node {
        Node::new(Kind::Text).with(|p| {
            *p.text_mut() = t.into();
            *p.style_mut() = style.into();
        })
    }

    fn layout(kind: Kind, children: Vec<Node>, f: impl FnOnce(&mut crate::model::WidgetProps)) -> Node {
        let mut n = Node::new(kind).with(f);
        n.children = children;
        n
    }

    fn three() -> Vec<Node> {
        vec![boxed(40.0, 40.0, "Primary"), boxed(40.0, 40.0, "Secondary"), boxed(40.0, 40.0, "Tertiary")]
    }

    fn uneven() -> Vec<Node> {
        vec![boxed(40.0, 30.0, "Primary"), boxed(40.0, 60.0, "Secondary"), boxed(40.0, 45.0, "Tertiary")]
    }

    fn row(main: MainAxis, cross: CrossAxis, children: Vec<Node>) -> Node {
        layout(Kind::Row, children, |p| { *p.main_axis_mut() = main; *p.cross_axis_mut() = cross; })
    }

    fn column(main: MainAxis, cross: CrossAxis, children: Vec<Node>) -> Node {
        layout(Kind::Column, children, |p| { *p.main_axis_mut() = main; *p.cross_axis_mut() = cross; })
    }

    fn flexed(mut n: Node, flex: u32) -> Node {
        n.props.flex = flex;
        n
    }

    fn aligned(mut n: Node, at: &str) -> Node {
        n.props.spec.insert("align_self".into(), at.into());
        n
    }

    fn flexible(mut n: Node, flex: u32) -> Node {
        n.props.flex = flex;
        n.props.flexible = true;
        n
    }

    /// Main Axis Size: min (a field of the widget's inspector, as the panel writes it).
    fn min_size(mut n: Node) -> Node {
        n.inspector.widget_fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(crate::model::VarType::String, "min"));
        n
    }

    /// A Container sized by its constraints and its child (Width and Height Auto).
    fn auto(color: &str) -> Node {
        boxed(0.0, 0.0, color).with(|p| { p.width_mode = SizeMode::Auto; p.height_mode = SizeMode::Auto; })
    }

    fn fill(color: &str) -> Node {
        boxed(0.0, 0.0, color).with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Fill; })
    }

    fn with_child(mut n: Node, child: Node) -> Node {
        n.children.push(child);
        n
    }

    fn six(uneven: bool) -> Vec<Node> {
        let colors = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary", "Secondary"];
        colors.iter().enumerate().map(|(i, c)| boxed(50.0, if uneven { [30.0, 50.0, 40.0][i % 3] } else { 40.0 }, c)).collect()
    }

    fn wrap(children: Vec<Node>, f: impl FnOnce(&mut crate::model::WidgetProps)) -> Node {
        layout(Kind::Wrap, children, f)
    }

    fn divider(f: impl FnOnce(&mut crate::model::WidgetProps)) -> Node {
        Node::new(Kind::Divider).with(f)
    }

    fn spacer(flex: u32) -> Node {
        Node::new(Kind::Spacer).with(|p| p.flex = flex)
    }

    fn scrolling(mut n: Node) -> Node {
        n.props.scroll_mut().scrollable = true;
        n
    }

    const LONG: &str = "The quick brown fox jumps over the lazy dog, then naps in the warm afternoon sun.";
    /// The local pictures of the image cases (golden/canvas/images, relative to the crate: the canvas reads them from
    /// there, the export copies them into the Flutter project's assets/images/).
    const WIDE: &str = "golden/canvas/images/t6_wide.png";
    const TALL: &str = "golden/canvas/images/t6_tall.png";

    /// The text-free cases of family 1 (conception § 3.11: Container, Row, Column, Flex, Stack, Wrap, Spacer,
    /// Divider, VerticalDivider): coloured boxes only, so their boxes isolate the layout from the text engine. They
    /// come after the first set so its node ids stay put.
    fn layout_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let b = |w, h, color| boxed(w, h, color);
        vec![
            // Row: the alignments the first set leaves out, Main Axis Size, Expanded / Flexible, Align around a child.
            c("flex_row", "main_end", s, row(MainAxis::End, CrossAxis::Center, three())),
            c("flex_row", "main_space_around", s, row(MainAxis::SpaceAround, CrossAxis::Center, three())),
            c("flex_row", "cross_center", s, row(MainAxis::Start, CrossAxis::Center, uneven())),
            c("flex_row", "cross_stretch", s, row(MainAxis::Start, CrossAxis::Stretch, vec![b(40.0, 30.0, "Primary"), auto("Secondary").with(|p| { p.width = 40.0; p.width_mode = SizeMode::Fixed; }), b(40.0, 45.0, "Tertiary")])),
            c("flex_row", "min_size", s, column(MainAxis::Center, CrossAxis::Center, vec![min_size(row(MainAxis::Start, CrossAxis::Center, three()).with(|p| *p.spacing_mut() = 6.0))])),
            c("flex_row", "flexible", s, row(MainAxis::Start, CrossAxis::Start, vec![b(40.0, 40.0, "Primary"), flexible(b(50.0, 40.0, "Secondary"), 1), flexible(b(300.0, 40.0, "Tertiary"), 1)])),
            c("flex_row", "flex_mix", s, row(MainAxis::Start, CrossAxis::End,
                vec![flexed(b(10.0, 30.0, "Primary"), 1), b(30.0, 50.0, "Secondary"), flexible(b(20.0, 40.0, "Tertiary"), 2), flexed(b(10.0, 20.0, "Alternate"), 3)])),
            c("flex_row", "spacing_between", s, row(MainAxis::SpaceBetween, CrossAxis::Start, three()).with(|p| *p.spacing_mut() = 20.0)),
            c("flex_row", "align_self", s, row(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 40.0, "Primary"), aligned(b(40.0, 40.0, "Secondary"), "0,1"), b(40.0, 40.0, "Tertiary")])),
            c("flex_row", "intrinsic_stretch", s, {
                let mut r = row(MainAxis::Start, CrossAxis::Stretch, vec![b(40.0, 30.0, "Primary"), b(40.0, 60.0, "Secondary"), auto("Tertiary").with(|p| { p.width = 40.0; p.width_mode = SizeMode::Fixed; })]);
                r.props.scroll_mut().intrinsic = true;
                r
            }),
            c("flex_row", "nested", s, column(MainAxis::Start, CrossAxis::Stretch, vec![
                row(MainAxis::End, CrossAxis::Center, three()),
                row(MainAxis::Center, CrossAxis::Start, uneven()),
                row(MainAxis::SpaceEvenly, CrossAxis::End, three()),
            ])),
            // Column
            c("flex_column", "main_end", s, column(MainAxis::End, CrossAxis::Start, three())),
            c("flex_column", "main_space_between", s, column(MainAxis::SpaceBetween, CrossAxis::Start, three())),
            c("flex_column", "main_space_evenly", s, column(MainAxis::SpaceEvenly, CrossAxis::Start, three())),
            c("flex_column", "cross_stretch", s, column(MainAxis::Start, CrossAxis::Stretch, vec![b(40.0, 30.0, "Primary"), auto("Secondary").with(|p| { p.height = 40.0; p.height_mode = SizeMode::Fixed; }), b(80.0, 30.0, "Tertiary")])),
            c("flex_column", "min_size", s, row(MainAxis::Center, CrossAxis::Center, vec![min_size(column(MainAxis::Center, CrossAxis::Center, uneven()))])),
            c("flex_column", "flexible", s, column(MainAxis::Start, CrossAxis::Start, vec![b(60.0, 30.0, "Primary"), flexible(b(60.0, 30.0, "Secondary"), 1), flexible(b(60.0, 300.0, "Tertiary"), 1)])),
            c("flex_column", "flex_mix", s, column(MainAxis::Start, CrossAxis::Center,
                vec![flexed(b(40.0, 10.0, "Primary"), 1), b(60.0, 30.0, "Secondary"), flexible(b(80.0, 20.0, "Tertiary"), 2), flexed(b(100.0, 10.0, "Alternate"), 1)])),
            c("flex_column", "fill_width", s, column(MainAxis::Start, CrossAxis::Center, vec![
                b(0.0, 40.0, "Primary").with(|p| p.width_mode = SizeMode::Fill), b(60.0, 40.0, "Secondary")])),
            c("flex_column", "spacing_between", s, column(MainAxis::SpaceBetween, CrossAxis::End, three()).with(|p| *p.spacing_mut() = 10.0)),
            c("flex_column", "nested", s, row(MainAxis::Start, CrossAxis::Stretch, vec![
                column(MainAxis::End, CrossAxis::Center, uneven()),
                column(MainAxis::Center, CrossAxis::End, three()),
                column(MainAxis::SpaceAround, CrossAxis::Start, uneven()),
            ])),
            // Flex (a Row or a Column chosen by Is Horizontal)
            c("flex", "horizontal", s, layout(Kind::Flex, three(), |p| { *p.flex_horizontal_mut() = true; *p.main_axis_mut() = MainAxis::SpaceBetween; *p.cross_axis_mut() = CrossAxis::Center; })),
            c("flex", "vertical", s, layout(Kind::Flex, three(), |p| { *p.main_axis_mut() = MainAxis::Center; *p.cross_axis_mut() = CrossAxis::End; })),
            // Stack: children placed by their own Align (the export has no Positioned), a sized Stack, a filling child.
            c("stack_align", "aligned_children", s, layout(Kind::Stack, vec![
                b(160.0, 100.0, "Alternate"), aligned(b(40.0, 30.0, "Primary"), "1,1"), aligned(b(40.0, 30.0, "Secondary"), "-1,1"),
            ], |p| *p.align_mut() = Align9::TOP_LEFT)),
            c("stack_align", "sized", s, layout(Kind::Stack, vec![b(60.0, 40.0, "Primary"), aligned(b(30.0, 30.0, "Secondary"), "1,-1")], |p| {
                *p.align_mut() = Align9::CENTER;
                p.width_mode = SizeMode::Fixed;
                p.width = 200.0;
                p.height_mode = SizeMode::Fixed;
                p.height = 120.0;
            })),
            c("stack_align", "fill_child", s, layout(Kind::Stack, vec![fill("Alternate"), b(60.0, 40.0, "Primary")], |p| *p.align_mut() = Align9 { x: 1, y: 1 })),
            // Wrap
            c("wrap", "start", s, wrap(six(false), |_| {})),
            c("wrap", "center", s, wrap(six(false), |p| p.form_mut().wrap_alignment = "Center".into())),
            c("wrap", "end", s, wrap(six(false), |p| p.form_mut().wrap_alignment = "End".into())),
            c("wrap", "space_between", s, wrap(six(false), |p| p.form_mut().wrap_alignment = "Space Between".into())),
            c("wrap", "space_evenly", s, wrap(six(false), |p| p.form_mut().wrap_alignment = "Space Evenly".into())),
            c("wrap", "cross_center", s, wrap(six(true), |p| { p.form_mut().wrap_cross = "Center".into(); p.form_mut().run_spacing = 12.0; })),
            c("wrap", "cross_end", s, wrap(six(true), |p| { p.form_mut().wrap_cross = "End".into(); *p.spacing_mut() = 4.0; })),
            c("wrap", "vertical", s, wrap(six(false), |p| { p.form_mut().wrap_vertical = true; p.form_mut().run_spacing = 10.0; })),
            // Container: constraints, padding, alignment, border
            c("box", "max_constraints", s, auto("Primary").with(|p| { p.container_mut().max_width = 120.0; p.container_mut().max_height = 80.0; })),
            c("box", "min_constraints", s, row(MainAxis::Start, CrossAxis::Start, vec![
                with_child(auto("Alternate").with(|p| { p.container_mut().min_width = 100.0; p.container_mut().min_height = 60.0; }), b(40.0, 20.0, "Primary"))])),
            c("box", "padding_align", s, with_child(b(180.0, 120.0, "Alternate").with(|p| { p.padding = [10.0, 20.0, 30.0, 5.0]; *p.align_mut() = Align9 { x: 1, y: 1 }; }), b(40.0, 30.0, "Primary"))),
            c("box", "border_padding", s, with_child(b(160.0, 100.0, "Secondary Background").with(|p| {
                *p.border_width_mut() = 6.0;
                *p.border_color_mut() = ColorRef::theme("Primary Text");
                p.padding = [10.0; 4];
            }), fill("Primary"))),
            c("box", "fill_width", s, column(MainAxis::Start, CrossAxis::Start, vec![b(0.0, 50.0, "Primary").with(|p| p.width_mode = SizeMode::Fill), b(60.0, 40.0, "Secondary")])),
            c("box", "nested_padding", s, with_child(b(200.0, 140.0, "Alternate").with(|p| p.padding = [12.0; 4]),
                with_child(auto("Secondary").with(|p| p.padding = [8.0; 4]), fill("Primary")))),
            c("box", "auto_in_row", s, row(MainAxis::Center, CrossAxis::Center, vec![with_child(auto("Alternate").with(|p| p.padding = [10.0; 4]), b(40.0, 40.0, "Primary"))])),
            // Divider and VerticalDivider
            c("divider", "in_column", s, column(MainAxis::Start, CrossAxis::Start, vec![b(80.0, 30.0, "Primary"), divider(|_| {}), b(80.0, 30.0, "Secondary")])),
            c("divider", "in_column_indent", s, column(MainAxis::Start, CrossAxis::Start, vec![b(80.0, 30.0, "Primary"), divider(|p| {
                p.height = 30.0;
                *p.border_width_mut() = 4.0;
                p.form_mut().indent = Some(20.0);
                p.form_mut().end_indent = Some(40.0);
            }), b(80.0, 30.0, "Secondary")])),
            c("divider", "in_row", s, row(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 40.0, "Primary"), divider(|_| {}), b(40.0, 40.0, "Secondary")])),
            c("divider", "in_row_line_width", s, row(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 40.0, "Primary"), divider(|p| p.form_mut().line_width = Some(60.0)), b(40.0, 40.0, "Secondary")])),
            c("divider", "vertical_in_row", s, row(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 40.0, "Primary"), Node::new(Kind::VerticalDivider), b(40.0, 40.0, "Secondary")])),
            c("divider", "vertical_in_column", s, column(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 30.0, "Primary"),
                Node::new(Kind::VerticalDivider).with(|p| { p.height = 50.0; *p.border_width_mut() = 6.0; p.form_mut().line_width = Some(30.0); }), b(40.0, 30.0, "Secondary")])),
            // Spacer
            c("spacer", "in_row", s, row(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 40.0, "Primary"), spacer(1), b(40.0, 40.0, "Secondary")])),
            c("spacer", "row_flex", s, row(MainAxis::Start, CrossAxis::Center, vec![b(40.0, 40.0, "Primary"), spacer(1), b(40.0, 40.0, "Secondary"), spacer(2), b(40.0, 40.0, "Tertiary")])),
            c("spacer", "in_column", s, column(MainAxis::Start, CrossAxis::Start, vec![b(40.0, 40.0, "Primary"), spacer(1), b(40.0, 40.0, "Secondary")])),
            c("spacer", "with_expanded", s, row(MainAxis::Start, CrossAxis::Center, vec![flexed(b(10.0, 40.0, "Primary"), 1), spacer(2), b(40.0, 40.0, "Secondary")])),
            // Scrolling Row and Column, one inside the other (scrolled to the start)
            c("scroll", "column", s, scrolling(column(MainAxis::Start, CrossAxis::Start, (0..5).map(|i| b(60.0, 50.0, ["Primary", "Secondary", "Tertiary"][i % 3])).collect()))),
            c("scroll", "row", s, scrolling(row(MainAxis::Start, CrossAxis::Center, (0..5).map(|i| b(70.0, 40.0, ["Primary", "Secondary", "Tertiary"][i % 3])).collect()))),
            c("scroll", "nested", s, scrolling(column(MainAxis::Start, CrossAxis::Start, vec![
                b(200.0, 40.0, "Alternate"),
                scrolling(row(MainAxis::Start, CrossAxis::Center, (0..4).map(|i| b(80.0, 50.0, ["Primary", "Secondary", "Tertiary"][i % 3])).collect()).with(|p| *p.spacing_mut() = 8.0)),
                b(200.0, 60.0, "Alternate"),
                b(200.0, 60.0, "Tertiary"),
            ]).with(|p| *p.spacing_mut() = 10.0))),
        ]
    }

    /// The first set (PLAN_MIGRATION.md, phase 5): Container, Padding / Align, Row, Column, Stack and Text, each case
    /// small and about one setting. Each is the root of its own page.
    pub fn cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let wide = [280.0, 160.0];
        // Room around a box so its shadow isn't cut by the page's edge.
        let around = |n: Node| layout(Kind::Column, vec![n], |p| p.padding = [30.0; 4]);
        vec![
            // Container
            c("container", "size", s, boxed(120.0, 80.0, "Primary")),
            c("container", "fill_custom", s, boxed(100.0, 60.0, "Primary").with(|p| *p.fill_mut() = custom(0x2E7D32))),
            c("container", "radius", s, boxed(140.0, 90.0, "Primary").with(|p| *p.radius_mut() = 16.0)),
            c("container", "border", s, boxed(140.0, 90.0, "Secondary Background").with(|p| {
                *p.border_width_mut() = 4.0;
                *p.border_color_mut() = ColorRef::theme("Primary Text");
            })),
            c("container", "border_radius", s, boxed(140.0, 90.0, "Secondary").with(|p| {
                *p.border_width_mut() = 3.0;
                *p.border_color_mut() = ColorRef::theme("Primary");
                *p.radius_mut() = 20.0;
            })),
            c("container", "padding_child", s, {
                let mut n = boxed(160.0, 100.0, "Tertiary").with(|p| p.padding = [24.0, 16.0, 8.0, 32.0]);
                n.children.push(boxed(0.0, 0.0, "Primary").with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Fill; }));
                n
            }),
            c("container", "align_child", s, {
                let mut n = boxed(180.0, 120.0, "Alternate").with(|p| *p.align_mut() = Align9 { x: 1, y: 1 });
                n.children.push(boxed(40.0, 40.0, "Primary"));
                n
            }),
            c("container", "shadow", s, around(boxed(120.0, 80.0, "Secondary Background").with(|p| { *p.radius_mut() = 12.0; *p.elevation_mut() = 4.0; }))),
            c("container", "circle", s, boxed(100.0, 100.0, "Secondary").with(|p| *p.circular_mut() = true)),
            // Padding and Align (the common props: the Padding and Align around a widget)
            c("common", "padding_text", s, layout(Kind::Column, vec![text("Padded text", "Body Medium").with(|p| p.padding = [20.0, 12.0, 0.0, 0.0])], |_| {})),
            c("common", "padding_row", s, row(MainAxis::Start, CrossAxis::Center, three()).with(|p| p.padding = [16.0, 24.0, 16.0, 0.0])),
            c("common", "align_center", s, column(MainAxis::Start, CrossAxis::Start, vec![aligned(boxed(60.0, 40.0, "Primary"), "0,0")])),
            c("common", "align_end", s, column(MainAxis::Start, CrossAxis::Start, vec![aligned(boxed(60.0, 40.0, "Primary"), "1,0")])),
            // Row
            c("row", "main_start", s, row(MainAxis::Start, CrossAxis::Center, three())),
            c("row", "main_center", s, row(MainAxis::Center, CrossAxis::Center, three())),
            c("row", "main_space_between", s, row(MainAxis::SpaceBetween, CrossAxis::Center, three())),
            c("row", "main_space_evenly", s, row(MainAxis::SpaceEvenly, CrossAxis::Center, three())),
            c("row", "cross_start", s, row(MainAxis::Start, CrossAxis::Start, uneven())),
            c("row", "cross_end", s, row(MainAxis::Start, CrossAxis::End, uneven())),
            c("row", "spacing", s, row(MainAxis::Start, CrossAxis::Center, three()).with(|p| *p.spacing_mut() = 12.0)),
            c("row", "expanded", s, row(MainAxis::Start, CrossAxis::Center,
                vec![boxed(40.0, 40.0, "Primary"), flexed(boxed(100.0, 40.0, "Secondary"), 1), flexed(boxed(100.0, 40.0, "Tertiary"), 2)])),
            // Column
            c("column", "main_start", s, column(MainAxis::Start, CrossAxis::Start, three())),
            c("column", "main_center", s, column(MainAxis::Center, CrossAxis::Start, three())),
            c("column", "main_space_around", s, column(MainAxis::SpaceAround, CrossAxis::Start, three())),
            c("column", "cross_center", s, column(MainAxis::Start, CrossAxis::Center, uneven())),
            c("column", "cross_end", s, column(MainAxis::Start, CrossAxis::End, uneven())),
            c("column", "spacing", s, column(MainAxis::Start, CrossAxis::Start, three()).with(|p| *p.spacing_mut() = 10.0)),
            c("column", "expanded", s, column(MainAxis::Start, CrossAxis::Start,
                vec![boxed(80.0, 30.0, "Primary"), flexed(boxed(80.0, 100.0, "Secondary"), 1), flexed(boxed(80.0, 100.0, "Tertiary"), 2)])),
            // Stack
            c("stack", "top_left", s, layout(Kind::Stack, vec![boxed(160.0, 100.0, "Alternate"), boxed(60.0, 40.0, "Primary")], |p| *p.align_mut() = Align9::TOP_LEFT)),
            c("stack", "center", s, layout(Kind::Stack, vec![boxed(160.0, 100.0, "Alternate"), boxed(60.0, 40.0, "Primary")], |p| *p.align_mut() = Align9::CENTER)),
            c("stack", "bottom_end", s, layout(Kind::Stack, vec![boxed(160.0, 100.0, "Alternate"), boxed(60.0, 40.0, "Primary")], |p| *p.align_mut() = Align9 { x: 1, y: 1 })),
            // Text
            c("text", "body_medium", s, text("Hello World", "Body Medium")),
            c("text", "label_small", s, text("Label small, muted", "Label Small")),
            c("text", "title_large", s, text("Title Large", "Title Large")),
            c("text", "headline_medium", wide, text("Headline Medium", "Headline Medium")),
            c("text", "sizes", s, layout(Kind::Column, vec![
                text("Size 10", "Body Medium").with(|p| *p.font_size_mut() = 10.0),
                text("Size 18", "Body Medium").with(|p| *p.font_size_mut() = 18.0),
                text("Size 28", "Body Medium").with(|p| *p.font_size_mut() = 28.0),
            ], |_| {})),
            c("text", "weights", s, layout(Kind::Column, vec![
                text("Regular 400", "Body Large"),
                text("SemiBold 600", "Body Large").with(|p| p.button_mut().font_weight = 600),
                text("Bold 700", "Body Large").with(|p| p.button_mut().font_weight = 700),
                text("Bold switch", "Body Large").with(|p| *p.bold_mut() = true),
            ], |_| {})),
            c("text", "align_center", s, column(MainAxis::Start, CrossAxis::Stretch, vec![text(LONG, "Body Medium").with(|p| *p.text_align_mut() = TextAlignment::Center)])),
            c("text", "align_end", s, column(MainAxis::Start, CrossAxis::Stretch, vec![text(LONG, "Body Medium").with(|p| *p.text_align_mut() = TextAlignment::End)])),
            c("text", "wrap", s, {
                let mut n = boxed(180.0, 140.0, "Secondary Background").with(|p| *p.align_mut() = Align9::TOP_LEFT);
                n.children.push(text(LONG, "Body Medium"));
                n
            }),
            c("text", "max_lines_ellipsis", s, {
                let mut n = boxed(180.0, 140.0, "Secondary Background").with(|p| *p.align_mut() = Align9::TOP_LEFT);
                n.children.push(text(LONG, "Body Medium").with(|p| { *p.max_lines_mut() = 2; *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis); }));
                n
            }),
        ].into_iter().chain(layout_cases()).collect()
    }

    /// Each node of a tree, parents first.
    fn walk<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
        out.push(n);
        for c in &n.children { walk(c, out); }
    }

    fn renumber(n: &mut Node, next: &mut u64) {
        n.id = *next;
        *next += 1;
        n.inspector.testing_key = n.id.to_string();
        for c in &mut n.children { renumber(c, next); }
    }

    /// The nodes Flutter doesn't build (no box to measure): the pages of a PageView or a TabBar other than the one
    /// shown at first (`PageView` lays out no page past its viewport: no cache extent), with their content.
    pub(crate) fn unbuilt(root: &Node) -> std::collections::HashSet<u64> {
        let mut out = std::collections::HashSet::new();
        let mut all = vec![];
        walk(root, &mut all);
        for n in all {
            let hidden: Vec<&Node> = match n.kind {
                Kind::PageView => {
                    let shown = (n.props.page_view().initial_index as usize).min(n.children.len().saturating_sub(1));
                    n.children.iter().enumerate().filter(|(i, _)| *i != shown).map(|(_, c)| c).collect()
                }
                Kind::TabBar => {
                    let (_, pages) = crate::model::tab_bar_parts(n);
                    let shown = (n.props.tab_bar().initial_index as usize).min(pages.len().saturating_sub(1));
                    pages.into_iter().enumerate().filter(|(i, _)| *i != shown).map(|(_, c)| c).collect()
                }
                // `PageView(viewportFraction:)` builds the pages that meet the view, the shown one centred (no cache).
                Kind::Carousel => {
                    let c = n.props.carousel();
                    let count = n.children.len();
                    let shown = (c.initial_index as usize).min(count.saturating_sub(1));
                    let f = c.viewport_fraction as f64;
                    n.children.iter().enumerate().filter(|(i, _)| {
                        // The page of item i, the shown page being 0: around it when infinite.
                        let k = if c.loop_items {
                            let d = (*i + count - shown) % count;
                            if d > count / 2 { d as f64 - count as f64 } else { d as f64 }
                        } else {
                            *i as f64 - shown as f64
                        };
                        let start = (1.0 - f) / 2.0 + k * f;
                        !(start < 1.0 && start + f > 0.0)
                    }).map(|(_, c)| c).collect()
                }
                _ => vec![],
            };
            for h in hidden {
                let mut sub = vec![];
                walk(h, &mut sub);
                out.extend(sub.iter().map(|n| n.id));
            }
        }
        out
    }

    /// Whether a case has text (its boxes then also depend on the text engine).
    fn has_text(c: &Case) -> bool {
        let mut nodes = vec![];
        walk(&c.root, &mut nodes);
        nodes.iter().any(|n| n.kind == Kind::Text)
    }

    /// The device every case is drawn on: a desktop of the case's logical size (square corners, no frame, no safe
    /// area), so the page is the whole image.
    fn device(size: [f32; 2]) -> crate::screen::Device {
        crate::screen::Device { name: "T6", w: size[0], h: size[1], kind: crate::screen::DeviceKind::Desktop, island: false }
    }

    /// The platform Flutter emulates for a device (decision 2 of the phase 5, PLAN_MIGRATION.md): iOS for an iPhone,
    /// Android for every other device. The references are made on it (`debugDefaultTargetPlatformOverride`).
    fn platform(device: &crate::screen::Device) -> &'static str {
        if device.name.starts_with("iPhone") { "TargetPlatform.iOS" } else { "TargetPlatform.android" }
    }

    /// The cases of the later steps of the phase 5 (conception § 3.11), each set in a block of ids of its own (see
    /// [`project`]) so sets written side by side keep their node ids: step 4 (family 2), block 200.
    fn family2_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let b = |w, h, color| boxed(w, h, color);
        let top = |children| column(MainAxis::Start, CrossAxis::Start, children);
        let icon = |size: f32| Node::new(Kind::Icon).with(|p| *p.icon_size_mut() = size);
        let icon_button = |f: &dyn Fn(&mut crate::model::WidgetProps)| Node::new(Kind::IconButton).with(f);
        let toggle = |f: &dyn Fn(&mut crate::model::WidgetProps)| Node::new(Kind::ToggleIcon).with(f);
        let button = |f: &dyn Fn(&mut crate::model::WidgetProps)| Node::new(Kind::Button).with(f);
        let card = |child: Node, f: &dyn Fn(&mut crate::model::WidgetProps)| with_child(Node::new(Kind::Card).with(f), child);
        let span = |t: &str, style: &str, f: &dyn Fn(&mut crate::model::WidgetProps)| Node::new(Kind::RichTextSpan).with(|p| { *p.text_mut() = t.into(); *p.style_mut() = style.into(); f(p); });
        let rich = |spans: Vec<Node>, f: &dyn Fn(&mut crate::model::WidgetProps)| layout(Kind::RichText, spans, f);
        let badge = |child: Option<Node>, f: &dyn Fn(&mut crate::model::WidgetProps)| { let mut n = Node::new(Kind::Badge).with(f); n.children = child.into_iter().collect(); n };
        let image = |path: &str, f: &dyn Fn(&mut crate::model::WidgetProps)| Node::new(Kind::Image).with(|p| { *p.image_path_mut() = path.into(); f(p); });
        let auto_size = |p: &mut crate::model::WidgetProps| { p.width_mode = SizeMode::Auto; p.height_mode = SizeMode::Auto; };
        let wrapper = |kind: Kind, child: Option<Node>, f: &dyn Fn(&mut crate::model::WidgetProps)| { let mut n = Node::new(kind).with(f); n.children = child.into_iter().collect(); n };
        vec![
            // Icon: SizedBox(size) › Center › glyph.
            c("icon", "sizes", s, top(vec![icon(24.0), icon(40.0).with(|p| p.padding = [8.0; 4]), icon(16.0)])),
            c("icon", "row", s, row(MainAxis::Start, CrossAxis::Center, vec![icon(16.0), icon(32.0), icon(48.0).with(|p| *p.color_mut() = ColorRef::theme("Primary"))])),
            c("icon", "centered", s, column(MainAxis::Center, CrossAxis::Center, vec![icon(36.0).with(|p| *p.icon_mut() = "favorite".into())])),
            // IconButton (FlutterFlowIconButton): Material › InkWell › SizedBox(buttonSize) › Center › Icon.
            c("icon_button", "default", s, top(vec![icon_button(&|_| {})])),
            c("icon_button", "large_border", s, top(vec![icon_button(&|p| { p.width = 64.0; *p.icon_size_mut() = 32.0; *p.radius_mut() = 32.0; *p.border_color_mut() = ColorRef::theme("Primary Text"); *p.border_width_mut() = 2.0; })])),
            c("icon_button", "percent", s, top(vec![icon_button(&|p| { p.width = 25.0; p.spec.insert("width_unit".into(), "%".into()); })])),
            c("icon_button", "row", s, row(MainAxis::SpaceEvenly, CrossAxis::Center, vec![icon_button(&|_| {}), icon_button(&|p| { p.width = 30.0; *p.icon_size_mut() = 20.0; }), icon_button(&|p| p.width = 50.0)])),
            // ToggleIcon (Material's IconButton, M3): InputPadding(48) › ConstrainedBox(min 40) › Padding(8) › Icon.
            c("toggle_icon", "on", s, top(vec![toggle(&|p| *p.checked_mut() = true)])),
            c("toggle_icon", "off_small", s, top(vec![toggle(&|p| p.form_mut().off_icon_size = Some(18.0))])),
            c("toggle_icon", "large", s, top(vec![toggle(&|p| { *p.checked_mut() = true; *p.icon_size_mut() = 40.0; })])),
            c("toggle_icon", "row", s, row(MainAxis::Start, CrossAxis::Center, vec![toggle(&|_| {}), toggle(&|p| *p.checked_mut() = true), b(40.0, 30.0, "Primary")])),
            // Button (FFButtonWidget → ElevatedButton): SizedBox › InputPadding(48) › ConstrainedBox(min 64 × 40) ›
            // Material › Padding › Align(1, 1) › label.
            c("button", "default", s, top(vec![button(&|_| {})])),
            c("button", "fixed", s, top(vec![button(&|p| { p.width_mode = SizeMode::Fixed; p.width = 160.0; p.height = 50.0; })])),
            c("button", "short", s, top(vec![button(&|p| *p.text_mut() = "OK".into())])),
            c("button", "fill", s, top(vec![button(&|p| p.width_mode = SizeMode::Fill)])),
            c("button", "icon", s, top(vec![button(&|p| { *p.icon_mut() = "add".into(); *p.icon_size_mut() = 18.0; })])),
            c("button", "icon_trailing", s, top(vec![button(&|p| { *p.icon_mut() = "arrow_forward".into(); *p.icon_size_mut() = 20.0; p.button_mut().icon_trailing = true; p.button_mut().icon_padding = [4.0, 0.0, 0.0, 0.0]; })])),
            c("button", "low", s, top(vec![button(&|p| p.height = 30.0)])),
            c("button", "padding", s, top(vec![button(&|p| { p.padding = [24.0, 8.0, 24.0, 8.0]; p.spec.insert("outer_padding".into(), "8,12,8,4".into()); })])),
            c("button", "elevation_border", s, column(MainAxis::Start, CrossAxis::Start, vec![button(&|p| { *p.elevation_mut() = 3.0; *p.border_width_mut() = 2.0; *p.border_color_mut() = ColorRef::theme("Primary Text"); *p.radius_mut() = 20.0; })]).with(|p| p.padding = [16.0; 4])),
            c("button", "in_row", s, row(MainAxis::SpaceBetween, CrossAxis::Center, vec![button(&|p| *p.text_mut() = "Cancel".into()), button(&|p| *p.text_mut() = "Save".into())])),
            c("button", "long_text", s, top(vec![button(&|p| { p.width_mode = SizeMode::Fixed; p.width = 140.0; *p.text_mut() = "Continue with a longer label".into(); *p.style_mut() = "Body Medium".into(); })])),
            // Card: Padding(4) › Material › [Padding] › child.
            c("card", "child", s, top(vec![card(b(120.0, 60.0, "Primary"), &|_| {})])),
            c("card", "padding", s, top(vec![card(b(100.0, 50.0, "Secondary"), &|p| { p.padding = [12.0; 4]; *p.radius_mut() = 16.0; *p.elevation_mut() = 2.0; })])),
            c("card", "stretch", s, column(MainAxis::Start, CrossAxis::Stretch, vec![card(b(60.0, 40.0, "Primary"), &|_| {}), card(b(60.0, 30.0, "Tertiary"), &|p| p.padding = [8.0, 4.0, 8.0, 4.0])])),
            c("card", "in_row", s, row(MainAxis::Center, CrossAxis::Center, vec![card(b(50.0, 50.0, "Primary"), &|_| {}), card(b(70.0, 40.0, "Secondary"), &|p| *p.elevation_mut() = 4.0)])),
            // RichText: spans over the RichText's style, no Material 3 inheritance.
            c("rich_text", "spans", s, top(vec![rich(vec![span("Hello ", "Body Medium", &|_| {}), span("World", "Body Medium", &|p| *p.color_mut() = ColorRef::theme("Primary"))], &|_| {})])),
            c("rich_text", "styled", s, top(vec![rich(vec![
                span("Big ", "Title Large", &|p| *p.bold_mut() = true),
                span("small italic ", "Body Small", &|p| { *p.italic_mut() = true; *p.underline_mut() = true; }),
                span("sized", "Body Medium", &|p| *p.font_size_mut() = 20.0),
            ], &|_| {})])),
            c("rich_text", "wrap_center", s, column(MainAxis::Start, CrossAxis::Stretch, vec![rich(vec![span(LONG, "Body Medium", &|_| {}), span(" The end.", "Label Large", &|p| *p.bold_mut() = true)], &|p| *p.text_align_mut() = TextAlignment::Center)])),
            c("rich_text", "max_lines_spacing", s, with_child(b(180.0, 140.0, "Secondary Background").with(|p| *p.align_mut() = Align9::TOP_LEFT),
                rich(vec![span(LONG, "Body Medium", &|_| {})], &|p| { *p.max_lines_mut() = 2; p.button_mut().letter_spacing = 1.0; p.button_mut().line_height = 1.6; }))),
            // Badge (badges 2.0.2): the badge alone, or a Stack with the badge positioned over the child.
            c("badge", "alone", s, column(MainAxis::Start, CrossAxis::Start, vec![badge(None, &|_| {})]).with(|p| p.padding = [20.0; 4])),
            c("badge", "on_icon", s, column(MainAxis::Center, CrossAxis::Center, vec![badge(Some(icon(32.0)), &|_| {})])),
            c("badge", "top_start", s, column(MainAxis::Center, CrossAxis::Center, vec![badge(Some(b(60.0, 40.0, "Alternate")), &|p| { *p.text_mut() = "12".into(); p.form_mut().badge_start = true; p.form_mut().badge_padding = [6.0, 4.0, 6.0, 4.0]; })])),
            c("badge", "hidden", s, column(MainAxis::Center, CrossAxis::Center, vec![badge(Some(b(60.0, 40.0, "Alternate")), &|p| { p.form_mut().show_badge = false; p.form_mut().animate = false; })])),
            // Image (Image.asset): RenderImage._sizeForConstraints with the picture's own size (120 × 80, 60 × 90).
            c("image", "fixed", s, top(vec![image(WIDE, &|p| { p.width = 120.0; p.height = 80.0; })])),
            c("image", "natural", s, top(vec![image(WIDE, &auto_size)])),
            c("image", "width_only", s, top(vec![image(WIDE, &|p| { p.width = 100.0; p.height_mode = SizeMode::Auto; })])),
            c("image", "fill_width", s, top(vec![image(WIDE, &|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Auto; })])),
            c("image", "tall_in_row", s, row(MainAxis::Start, CrossAxis::Start, vec![image(TALL, &auto_size), image(TALL, &|p| { p.width_mode = SizeMode::Auto; p.height = 40.0; *p.image_fit_mut() = crate::model::ImageFit::Contain; })])),
            c("image", "too_big", s, with_child(b(80.0, 50.0, "Alternate").with(|p| *p.align_mut() = Align9::CENTER), image(WIDE, &auto_size))),
            c("image", "radius", s, top(vec![image(TALL, &|p| { p.width = 100.0; p.height = 100.0; *p.radius_mut() = 16.0; })])),
            // CircleImage: Container(d, d, circle) › Image(∞, ∞).
            c("circle_image", "default", s, top(vec![Node::new(Kind::CircleImage).with(|p| { *p.image_path_mut() = WIDE.into(); p.width = 80.0; })])),
            c("circle_image", "percent", s, row(MainAxis::Center, CrossAxis::Center, vec![Node::new(Kind::CircleImage).with(|p| { *p.image_path_mut() = TALL.into(); p.width = 30.0; p.spec.insert("width_unit".into(), "%".into()); })])),
            // AspectRatio, Blur, Transform, Tooltip, MouseRegion, Draggable, DragTarget, Form: wrappers.
            c("aspect_ratio", "in_column", s, top(vec![wrapper(Kind::AspectRatio, Some(fill("Primary")), &|p| *p.aspect_mut() = 2.0)])),
            c("aspect_ratio", "in_row", s, row(MainAxis::Start, CrossAxis::Start, vec![wrapper(Kind::AspectRatio, Some(fill("Secondary")), &|p| *p.aspect_mut() = 0.75)])),
            c("aspect_ratio", "sixteen_nine", s, column(MainAxis::Start, CrossAxis::Stretch, vec![wrapper(Kind::AspectRatio, Some(fill("Tertiary")), &|p| *p.aspect_mut() = 16.0 / 9.0)])),
            c("blur", "backdrop", s, top(vec![wrapper(Kind::Blur, Some(b(120.0, 80.0, "Primary")), &|p| p.form_mut().backdrop = true)])),
            c("blur", "filtered", s, top(vec![wrapper(Kind::Blur, Some(b(100.0, 60.0, "Secondary")), &|_| {})])),
            c("blur", "off", s, top(vec![wrapper(Kind::Blur, Some(b(100.0, 60.0, "Tertiary")), &|p| p.form_mut().apply_blur = false)])),
            c("transform", "scale", s, column(MainAxis::Center, CrossAxis::Center, vec![wrapper(Kind::Transform, Some(b(60.0, 40.0, "Primary")), &|p| { p.spec.insert("type".into(), "Scale".into()); p.spec.insert("scale".into(), "1.5".into()); })])),
            c("transform", "rotate", s, column(MainAxis::Center, CrossAxis::Center, vec![wrapper(Kind::Transform, Some(b(60.0, 40.0, "Secondary")), &|p| { p.spec.insert("type".into(), "Rotate".into()); p.spec.insert("rotate".into(), "30".into()); })])),
            c("tooltip", "child", s, top(vec![wrapper(Kind::Tooltip, Some(b(80.0, 40.0, "Primary")), &|_| {})])),
            c("mouse_region", "child", s, top(vec![wrapper(Kind::MouseRegion, Some(b(80.0, 40.0, "Secondary")), &|_| {})])),
            c("draggable", "child", s, top(vec![wrapper(Kind::Draggable, Some(b(80.0, 40.0, "Tertiary")), &|_| {})])),
            c("drag_target", "child", s, top(vec![wrapper(Kind::DragTarget, Some(b(80.0, 40.0, "Primary")), &|_| {})])),
            c("drag_target", "empty", s, top(vec![wrapper(Kind::DragTarget, None, &|p| { p.height = 60.0; *p.radius_mut() = 8.0; })])),
            c("form", "column", s, top(vec![layout(Kind::Form, vec![b(60.0, 30.0, "Primary"), b(100.0, 30.0, "Secondary")], |p| *p.spacing_mut() = 12.0)])),
        ]
    }

    /// An Additional Properties field of a widget (`scrollDirection`, `shrinkWrap`…), as its panel writes it.
    fn field(mut n: Node, key: &str, value: &str) -> Node {
        let ty = if value == "true" || value == "false" { crate::model::VarType::Boolean } else { crate::model::VarType::String };
        n.inspector.widget_fields.insert(key.into(), crate::bindings::Input::literal(ty, value));
        n
    }

    fn list(children: Vec<Node>, f: impl FnOnce(&mut crate::model::WidgetProps)) -> Node {
        layout(Kind::ListView, children, f)
    }

    fn colors(i: usize) -> &'static str {
        ["Primary", "Secondary", "Tertiary", "Alternate"][i % 4]
    }

    /// `count` boxes of the given size, the colours in turn.
    fn boxes(count: usize, w: f32, h: f32) -> Vec<Node> {
        (0..count).map(|i| boxed(w, h, colors(i))).collect()
    }

    /// A page of a PageView / tab of a TabBar: its slot (`PlaceholderWidget`) holding the content.
    fn slot(child: Node) -> Node {
        layout(Kind::PlaceholderWidget, vec![child], |_| {})
    }

    fn page_view(pages: Vec<Node>, f: impl FnOnce(&mut crate::model::WidgetProps)) -> Node {
        layout(Kind::PageView, pages.into_iter().map(slot).collect(), |p| {
            p.width_mode = SizeMode::Fill;
            p.height_mode = SizeMode::Fixed;
            p.height = 140.0;
            f(p);
        })
    }

    fn tab_bar(pages: Vec<Node>, f: impl FnOnce(&mut crate::model::WidgetProps)) -> Node {
        let children = pages.into_iter().enumerate().flat_map(|(i, page)| [crate::extra::default_tab(i), slot(page)]).collect();
        layout(Kind::TabBar, children, f)
    }

    /// A widget the export wraps in `Expanded` (GridView, StaggeredView, PageView and TabBar have Flex 1 when added),
    /// in a Column as on a page.
    fn in_column(n: Node) -> Node {
        column(MainAxis::Start, CrossAxis::Start, vec![n])
    }

    /// Step 5 (scrolling: scroll views, lists, grids, pages, carousels, tabs), block 300.
    fn scroll_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let b = |w, h, color| boxed(w, h, color);
        vec![
            // ListView: items stretched across, one after the other; the viewport shrink-wraps them up to its room.
            c("list", "vertical", s, list(boxes(4, 60.0, 50.0), |_| {})),
            c("list", "spacing", s, list(boxes(3, 80.0, 40.0), |p| *p.spacing_mut() = 10.0)),
            c("list", "start_end_spacing", s, list(boxes(3, 80.0, 30.0), |p| {
                *p.spacing_mut() = 6.0;
                p.list_view_mut().start_spacing = Some(12.0);
                p.list_view_mut().end_spacing = Some(8.0);
            })),
            c("list", "apply_to_start_end", s, list(boxes(3, 80.0, 30.0), |p| { *p.spacing_mut() = 8.0; p.list_view_mut().apply_to_start_end = true; })),
            c("list", "horizontal", s, field(list(boxes(5, 70.0, 40.0), |p| *p.spacing_mut() = 4.0), "scrollDirection", "horizontal")),
            c("list", "horizontal_in_container", s, column(MainAxis::Start, CrossAxis::Start, vec![
                with_child(b(0.0, 80.0, "Alternate").with(|p| p.width_mode = SizeMode::Fill),
                    field(list(boxes(4, 60.0, 40.0), |p| *p.spacing_mut() = 8.0), "scrollDirection", "horizontal")),
            ])),
            c("list", "in_column", s, column(MainAxis::Start, CrossAxis::Start, vec![b(200.0, 30.0, "Alternate"), list(boxes(2, 60.0, 30.0), |_| {}), b(100.0, 20.0, "Tertiary")])),
            c("list", "expanded_no_shrink", s, column(MainAxis::Start, CrossAxis::Center, vec![
                b(120.0, 30.0, "Alternate"),
                flexed(field(list(boxes(2, 60.0, 30.0), |_| {}), "shrinkWrap", "false"), 1),
                b(120.0, 20.0, "Tertiary"),
            ])),
            c("list", "row_items", s, list((0..3).map(|i| row(MainAxis::SpaceBetween, CrossAxis::Center, vec![b(40.0, 30.0, colors(i)), b(60.0, 20.0, colors(i + 1))])).collect(), |p| *p.spacing_mut() = 12.0)),
            // Start at End: the export jumps to the end after the first frame (a scroll offset that isn't 0).
            c("list", "start_at_end", s, list(boxes(5, 60.0, 50.0), |p| p.list_view_mut().start_at_end = true)),
            // GridView: each child tight in its cell.
            c("grid", "two_columns", s, in_column(layout(Kind::GridView, boxes(4, 30.0, 30.0), |p| { *p.columns_mut() = 2; *p.spacing_mut() = 10.0; *p.aspect_mut() = 1.5; }))),
            c("grid", "three_columns", s, in_column(layout(Kind::GridView, boxes(6, 30.0, 30.0), |p| { *p.columns_mut() = 3; *p.spacing_mut() = 8.0; p.form_mut().main_spacing = Some(4.0); *p.aspect_mut() = 1.0; }))),
            c("grid", "end_spacing", s, in_column(layout(Kind::GridView, boxes(3, 30.0, 30.0), |p| {
                *p.columns_mut() = 3;
                *p.spacing_mut() = 6.0;
                *p.aspect_mut() = 2.0;
                p.list_view_mut().start_spacing = Some(10.0);
                p.list_view_mut().end_spacing = Some(20.0);
            }))),
            c("grid", "horizontal", s, in_column(field(layout(Kind::GridView, boxes(5, 30.0, 30.0), |p| { *p.columns_mut() = 2; *p.spacing_mut() = 10.0; *p.aspect_mut() = 1.0; }), "scrollDirection", "horizontal"))),
            c("grid", "in_column", s, column(MainAxis::Start, CrossAxis::Center, vec![b(120.0, 24.0, "Alternate"),
                layout(Kind::GridView, boxes(4, 30.0, 30.0), |p| { *p.columns_mut() = 4; *p.spacing_mut() = 4.0; *p.aspect_mut() = 1.0; p.flex = 0; })])),
            // StaggeredView (MasonryGridView): each child at the column's width, in the first shortest column.
            c("staggered", "two_columns", s, in_column(layout(Kind::StaggeredView, (0..5).map(|i| b(40.0, [40.0, 70.0, 30.0, 50.0, 20.0][i], colors(i))).collect(), |p| { *p.columns_mut() = 2; *p.spacing_mut() = 8.0; }))),
            c("staggered", "three_columns", s, in_column(layout(Kind::StaggeredView, (0..6).map(|i| b(40.0, [30.0, 50.0, 20.0, 40.0, 30.0, 60.0][i], colors(i))).collect(), |p| {
                *p.columns_mut() = 3;
                *p.spacing_mut() = 4.0;
                p.form_mut().main_spacing = Some(10.0);
                p.list_view_mut().start_spacing = Some(6.0);
            }))),
            // PageView: each page tight to the view (in its margin), the shown one in view, the dots over them.
            c("page_view", "default", s, in_column(page_view(vec![fill("Primary"), fill("Secondary"), fill("Tertiary")], |_| {}))),
            c("page_view", "initial_page", s, in_column(page_view(vec![fill("Primary"), b(60.0, 40.0, "Secondary"), fill("Tertiary")], |p| p.page_view_mut().initial_index = 1))),
            c("page_view", "no_margin_expanding", s, in_column(page_view(vec![fill("Secondary"), fill("Tertiary"), fill("Primary"), fill("Alternate")], |p| {
                p.page_view_mut().margin = [0.0; 4];
                p.page_view_mut().expansion_factor = 3.0;
                p.page_view_mut().initial_index = 2;
                p.page_view_mut().indicator_y = -1.0;
            }))),
            c("page_view", "vertical", s, in_column(page_view(vec![column(MainAxis::Center, CrossAxis::Center, boxes(2, 60.0, 30.0)), fill("Tertiary")], |p| {
                p.page_view_mut().vertical = true;
                p.page_view_mut().show_indicator = false;
                p.page_view_mut().margin = [8.0, 8.0, 8.0, 8.0];
            }))),
            // TabBar: the bar (its tabs aren't keyed in the export), then the shown tab's page in an Expanded TabBarView.
            c("tab_bar", "default", s, in_column(tab_bar(vec![fill("Primary"), fill("Secondary"), fill("Tertiary")], |_| {}))),
            c("tab_bar", "initial_bottom", s, in_column(tab_bar(vec![fill("Primary"), column(MainAxis::Start, CrossAxis::Start, boxes(2, 50.0, 30.0))], |p| {
                p.tab_bar_mut().initial_index = 1;
                p.tab_bar_mut().at_bottom = true;
            }))),
            // Carousel (carousel_slider): pages of half the view, the shown one centred; not enlarged (the scale of the
            // others is a transform, not yet in the boxes).
            c("carousel", "infinite", s, layout(Kind::Carousel, vec![slot(fill("Primary")), slot(fill("Secondary")), slot(fill("Tertiary"))], |p| {
                p.width_mode = SizeMode::Fill;
                p.height_mode = SizeMode::Fixed;
                p.height = 120.0;
                p.carousel_mut().shrink_factor = 0.0;
            })),
            c("carousel", "centered_first", s, layout(Kind::Carousel, vec![slot(b(60.0, 40.0, "Primary")), slot(b(60.0, 40.0, "Secondary")), slot(b(60.0, 40.0, "Tertiary"))], |p| {
                p.width_mode = SizeMode::Fill;
                p.height_mode = SizeMode::Fixed;
                p.height = 120.0;
                p.carousel_mut().shrink_factor = 0.0;
                p.carousel_mut().loop_items = false;
                p.carousel_mut().initial_index = 0;
                p.carousel_mut().center_items = true;
            })),
            // Scrolling Row and Column elsewhere than at the root.
            c("scroll_more", "column_in_expanded", s, row(MainAxis::Start, CrossAxis::Stretch, vec![b(60.0, 40.0, "Alternate"),
                flexed(scrolling(column(MainAxis::Start, CrossAxis::Start, boxes(4, 80.0, 50.0))), 1)])),
            c("scroll_more", "row_in_column", s, column(MainAxis::Start, CrossAxis::Start, vec![b(100.0, 30.0, "Alternate"),
                scrolling(row(MainAxis::Start, CrossAxis::Start, boxes(4, 90.0, 40.0)).with(|p| *p.spacing_mut() = 6.0)), b(100.0, 30.0, "Tertiary")])),
            c("scroll_more", "list_in_scrolling_column", s, scrolling(column(MainAxis::Start, CrossAxis::Start, vec![b(160.0, 40.0, "Alternate"),
                list(boxes(3, 60.0, 40.0), |p| *p.spacing_mut() = 4.0), b(160.0, 40.0, "Tertiary")]))),
        ]
    }

    /// Step 6 (forms and tiles: list tiles, checkboxes, switches, sliders, chips, text fields, dropdowns…), block 400.
    fn forms_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [320.0, 200.0];
        let n = Node::new;
        // A form widget alone at the top of a Column (start, start), as it is dropped on a page.
        let top = |w: Node| column(MainAxis::Start, CrossAxis::Start, vec![w]);
        let tile = |kind: Kind, f: fn(&mut crate::model::WidgetProps)| top(n(kind).with(f));
        vec![
            // ListTile (Material › ListTile): two lines, one line, dense, a leading icon, Content Padding, stacked.
            c("list_tile", "default", s, tile(Kind::ListTile, |_| {})),
            c("list_tile", "title_only", s, tile(Kind::ListTile, |p| p.label_mut().clear())),
            c("list_tile", "dense", s, tile(Kind::ListTile, |p| p.list_tile_mut().dense = true)),
            c("list_tile", "leading_icon", s, tile(Kind::ListTile, |p| { p.spec.insert("leading_icon".into(), "home".into()); })),
            c("list_tile", "padding", s, tile(Kind::ListTile, |p| p.list_tile_mut().content_padding = Some([24.0, 8.0, 24.0, 8.0]))),
            c("list_tile", "no_trailing", s, tile(Kind::ListTile, |p| { p.icon_mut().clear(); p.label_mut().clear(); })),
            c("list_tile", "stacked", s, column(MainAxis::Start, CrossAxis::Stretch, vec![
                n(Kind::ListTile), n(Kind::ListTile).with(|p| { p.label_mut().clear(); *p.fill_mut() = ColorRef::theme("Alternate"); })])),
            // CheckboxListTile, SwitchListTile
            c("checkbox_list_tile", "default", s, tile(Kind::CheckboxListTile, |_| {})),
            c("checkbox_list_tile", "leading", s, tile(Kind::CheckboxListTile, |p| p.list_tile_mut().leading = true)),
            c("checkbox_list_tile", "dense_title_only", s, tile(Kind::CheckboxListTile, |p| { p.list_tile_mut().dense = true; p.label_mut().clear(); *p.checked_mut() = false; })),
            c("switch_list_tile", "default", s, tile(Kind::SwitchListTile, |_| {})),
            c("switch_list_tile", "leading_off", s, tile(Kind::SwitchListTile, |p| { p.list_tile_mut().leading = true; *p.checked_mut() = false; })),
            c("switch_list_tile", "title_only", s, tile(Kind::SwitchListTile, |p| p.label_mut().clear())),
            // Its actions aren't laid out while the pane is closed (no box to read): the tile alone.
            c("slidable_list_tile", "default", s, top(n(Kind::SlidableListTile).kids(vec![]))),
            // Checkbox, Switch, RadioButton
            c("checkbox", "default", s, top(n(Kind::Checkbox))),
            c("checkbox", "row", s, row(MainAxis::Start, CrossAxis::Center, vec![
                n(Kind::Checkbox), n(Kind::Checkbox).with(|p| *p.checked_mut() = false), n(Kind::Checkbox).with(|p| p.form_mut().density = "Standard".into())])),
            c("switch", "default", s, top(n(Kind::Switch))),
            c("switch", "row", s, row(MainAxis::Start, CrossAxis::Center, vec![n(Kind::Switch), n(Kind::Switch).with(|p| *p.checked_mut() = false)])),
            c("radio_button", "default", s, top(n(Kind::RadioButton))),
            c("radio_button", "horizontal", s, top(n(Kind::RadioButton).with(|p| { p.spec.insert("axis".into(), "Horizontal".into()); }))),
            // Slider, RatingBar, CountController
            c("slider", "default", s, top(n(Kind::Slider))),
            c("slider", "stretched", s, column(MainAxis::Start, CrossAxis::Stretch, vec![n(Kind::Slider), n(Kind::Slider).with(|p| *p.value_mut() = 2.0)])),
            c("rating_bar", "default", s, top(n(Kind::RatingBar))),
            // The default 120 dp overflows in the app (12 + 48 + count + 48 + 12): wide enough here.
            c("count_controller", "default", s, top(n(Kind::CountController).with(|p| { p.width_mode = SizeMode::Fixed; p.width = 160.0; }))),
            // ChoiceChips, CheckboxGroup
            c("choice_chips", "default", s, top(n(Kind::ChoiceChips))),
            c("checkbox_group", "default", s, top(n(Kind::CheckboxGroup))),
            // The InputDecorator's widgets: TextField, DropDown, PinCode, CreditCardForm; and Signature.
            c("text_field", "default", s, top(n(Kind::TextField))),
            c("text_field", "fixed_width", s, top(n(Kind::TextField).with(|p| { p.width_mode = SizeMode::Fixed; p.width = 200.0; }))),
            c("text_field", "hint", s, top(n(Kind::TextField).with(|p| { p.label_mut().clear(); *p.hint_mut() = "Type here".into(); }))),
            c("drop_down", "default", s, top(n(Kind::DropDown))),
            c("credit_card_form", "default", [320.0, 360.0], top(n(Kind::CreditCardForm))),
            c("signature", "default", s, top(n(Kind::Signature))),
        ]
    }

    /// Step 7 (the rest: packages, media, maps, charts, animations, components, custom widgets), block 500. The
    /// package widgets are tested for their outer box: alone where the package renders under `flutter test`, else in
    /// a sized parent (golden/canvas/README.md « Étape 7 »).
    fn rest_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let col = |kids: Vec<Node>| layout(Kind::Column, kids, |_| {});
        let stretch = |kids: Vec<Node>| column(MainAxis::Start, CrossAxis::Stretch, kids);
        let w = |kind: Kind, f: &dyn Fn(&mut crate::model::WidgetProps)| {
            let mut n = Node::new(kind);
            f(&mut n.props);
            n.children.clear();
            n
        };
        let spec = |p: &mut crate::model::WidgetProps, pairs: &[(&str, &str)]| {
            for (k, v) in pairs {
                p.spec.insert((*k).into(), (*v).into());
            }
        };
        let kids = |mut n: Node, children: Vec<Node>| {
            n.children = children;
            n
        };
        let b = |w, h, color| boxed(w, h, color);
        vec![
            // percent_indicator: the ring's square in a Column(min), the line across the room.
            c("progress_bar", "circular", s, col(vec![w(Kind::ProgressBar, &|p| { *p.circular_mut() = true; p.form_mut().diameter = 120.0; })])),
            c("progress_bar", "circular_small", s, col(vec![w(Kind::ProgressBar, &|p| { *p.circular_mut() = true; p.form_mut().diameter = 60.0; p.text_mut().clear(); })])),
            c("progress_bar", "linear", s, col(vec![w(Kind::ProgressBar, &|p| { *p.circular_mut() = false; p.height = 12.0; p.text_mut().clear(); })])),
            // FlutterFlowTimer: its text.
            c("timer", "default", s, col(vec![w(Kind::Timer, &|_| {})])),
            // signature: the room's width, its height.
            c("signature", "sized", s, col(vec![w(Kind::Signature, &|p| { p.height = 80.0; p.width_mode = SizeMode::Fixed; p.width = 160.0; })])),
            // barcode_widget: SizedBox(width, height).
            c("barcode", "qr", s, col(vec![w(Kind::Barcode, &|p| spec(p, &[("w", "120"), ("h", "120")]))])),
            // fl_chart in its Container.
            c("chart", "line", s, col(vec![w(Kind::Chart, &|p| spec(p, &[("w", "200"), ("h", "120")]))])),
            // FFCalendar: a fixed month (no today mark), six weeks.
            c("calendar", "fixed_weeks", [300.0, 340.0], col(vec![w(Kind::Calendar, &|p| spec(p, &[("initial", "2020-02-01"), ("fixed", "true"), ("row_h", "30")]))])),
            // FFButtonWidget of the Place Picker.
            c("place_picker", "default", s, col(vec![w(Kind::PlacePicker, &|_| {})])),
            // FFEmbed stand-ins.
            c("embed", "ad_banner", s, col(vec![w(Kind::AdBanner, &|_| {})])),
            c("embed", "chat_page", s, col(vec![w(Kind::ChatPage, &|p| p.height = 100.0)])),
            c("embed", "mux_aspect", s, stretch(vec![w(Kind::MuxBroadcast, &|p| p.height_mode = SizeMode::Auto)])),
            // Short texts: one line each (the subtitle is in Roboto, the test font under `flutter test`).
            c("chat", "preview", s, col(vec![w(Kind::ChatPreview, &|p| { *p.text_mut() = "Ann".into(); *p.label_mut() = "Hi".into(); })])),
            // Wrappers and builders.
            c("form", "spacing", s, kids(w(Kind::Form, &|p| *p.spacing_mut() = 10.0), vec![b(60.0, 30.0, "Primary"), b(100.0, 30.0, "Secondary"), b(80.0, 30.0, "Tertiary")])),
            c("conditional_builder", "if", s, col(vec![kids(w(Kind::ConditionalBuilder, &|_| {}), vec![b(80.0, 40.0, "Primary")])])),
            // The back face at rest is turned edge-on by its perspective `Transform` (`getRect` 0 wide), which the canvas
            // doesn't apply to boxes: the front alone.
            c("flippable_card", "front", s, col(vec![kids(w(Kind::FlippableCard, &|_| {}), vec![fill("Primary")])])),
            c("sticky_header", "in_scroll", s, scrolling(col(vec![kids(w(Kind::StickyHeader, &|_| {}), vec![
                b(0.0, 30.0, "Alternate").with(|p| p.width_mode = SizeMode::Fill), b(120.0, 40.0, "Primary"), b(80.0, 40.0, "Secondary"),
            ])]))),
            c("expandable", "collapsed", s, stretch(vec![kids(w(Kind::Expandable, &|p| { p.flex = 0; *p.text_mut() = "Header".into(); }), vec![b(80.0, 30.0, "Primary")])])),
            c("expandable", "expanded", s, stretch(vec![kids(w(Kind::Expandable, &|p| { p.flex = 0; *p.text_mut() = "Header".into(); spec(p, &[("initial", "true")]); }),
                vec![b(80.0, 30.0, "Primary"), b(120.0, 30.0, "Secondary")])])),
            c("swipeable_stack", "one_card", s, col(vec![kids(w(Kind::SwipeableStack, &|p| { p.flex = 0; p.height = 150.0; }), vec![b(100.0, 60.0, "Primary")])])),
            // Text the canvas doesn't parse, in a box forced by its parent.
            c("markdown", "expanded", [240.0, 320.0], stretch(vec![w(Kind::Markdown, &|p| p.flex = 1)])),
            c("html", "expanded", [240.0, 320.0], stretch(vec![w(Kind::HtmlView, &|p| p.flex = 1)])),
            // Components, slots, custom widgets.
            c("component", "instance", s, col(vec![w(Kind::ComponentRef, &|p| *p.component_mut() = REST_COMPONENT)])),
            c("component", "slot", s, col(vec![kids(w(Kind::ComponentRef, &|p| *p.component_mut() = REST_SLOT_COMPONENT), vec![
                { let mut slot = kids(Node::new(Kind::PlaceholderWidget), vec![b(60.0, 20.0, "Tertiary")]); slot.name = "content".into(); slot },
            ])])),
            c("custom_widget", "missing", s, col(vec![w(Kind::CustomWidget, &|p| *p.custom_name_mut() = "NotInTheProject".into())])),
            c("placeholder", "child", s, col(vec![kids(w(Kind::PlaceholderWidget, &|_| {}), vec![b(80.0, 40.0, "Primary")])])),
            // An animation, the language selector, a table. Video, YouTube, web views, Google maps, PDF (pdfx throws
            // PlatformNotSupportedException under `flutter test` on Linux), network pictures, Rive and the shaders
            // don't render under `flutter test` (platform views, FFI, network, shader assets): their boxes are unit
            // tests of layout::reserved.
            c("lottie", "sized", s, col(vec![w(Kind::LottieAnimation, &|p| spec(p, &[("w", "100"), ("h", "100")]))])),
            c("language_selector", "default", s, col(vec![w(Kind::LanguageSelector, &|_| {})])),
            c("data_table", "rows", [240.0, 260.0], stretch(vec![w(Kind::DataTable, &|_| {})])),
        ]
    }

    /// The rest of step 7, block 700 (conception § 3.18, contenu réservé): the content of the package widgets drawn
    /// by the new engine. Same helpers as [`rest_cases`].
    fn reserved_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let kids = |mut n: Node, children: Vec<Node>| {
            n.children = children;
            n
        };
        let s = [240.0, 160.0];
        let col = |kids: Vec<Node>| layout(Kind::Column, kids, |_| {});
        let w = |kind: Kind, f: &dyn Fn(&mut crate::model::WidgetProps)| {
            let mut n = Node::new(kind);
            f(&mut n.props);
            n.children.clear();
            n
        };
        let spec = |p: &mut crate::model::WidgetProps, pairs: &[(&str, &str)]| {
            for (k, v) in pairs {
                p.spec.insert((*k).into(), (*v).into());
            }
        };
        vec![
            // The new widget's texts: the subtitle wraps beside the trailing time, the tile grows past 72.
            c("chat", "preview_wraps", s, col(vec![w(Kind::ChatPreview, &|_| {})])),
            // barcode 2.2.9's codes, the bars where the package puts them (barcode_codes.rs); a 1D code's text in the
            // Material bodyMedium (Roboto: the test font).
            c("barcode", "code128_text", s, col(vec![w(Kind::Barcode, &|p| spec(p, &[("dims", "1D Barcode"), ("type1", "Code 128"), ("value", "FlowCraft-128"), ("w", "220"), ("h", "100")]))])),
            c("barcode", "ean13_text", s, col(vec![w(Kind::Barcode, &|p| spec(p, &[("dims", "1D Barcode"), ("type1", "EAN-13"), ("value", "590123412345"), ("w", "200"), ("h", "90"), ("fg", "Primary")]))])),
            c("barcode", "data_matrix", s, col(vec![w(Kind::Barcode, &|p| spec(p, &[("type", "Data Matrix"), ("w", "110"), ("h", "110")]))])),
            c("barcode", "pdf417", s, col(vec![w(Kind::Barcode, &|p| spec(p, &[("type", "PDF417"), ("w", "230"), ("h", "100"), ("bg", "Secondary Background")]))])),
            c("barcode", "aztec", s, col(vec![w(Kind::Barcode, &|p| spec(p, &[("type", "Aztec"), ("w", "130"), ("h", "150")]))])),
            // The cards behind the top one, moved by backCardOffset × k and scaled by nextCardScale ^ k (at rest).
            c("swipeable_stack", "three_cards", [240.0, 220.0], col(vec![kids(w(Kind::SwipeableStack, &|p| { p.flex = 0; p.height = 200.0; spec(p, &[("offset_y", "20")]); }),
                vec![boxed(100.0, 60.0, "Primary"), boxed(100.0, 60.0, "Secondary"), boxed(100.0, 60.0, "Tertiary")])])),
            // The back face at rest, edge-on (rotateY(pi / 2)): a box without width at the card's centre.
            c("flippable_card", "both_faces", s, col(vec![kids(w(Kind::FlippableCard, &|p| { p.width_mode = SizeMode::Fixed; p.width = 160.0; p.height_mode = SizeMode::Fixed; p.height = 100.0; }),
                vec![fill("Primary"), fill("Secondary")])])),
            // fl_chart 1.0.0: bars, a pie, a straight dashed line with its dots, grid and border, axis names, a legend.
            c("chart", "bar", s, col(vec![w(Kind::Chart, &|p| spec(p, &[("type", "Bar"), ("w", "220"), ("h", "140")]))])),
            c("chart", "pie", [240.0, 200.0], col(vec![w(Kind::Chart, &|p| spec(p, &[("type", "Pie"), ("w", "200"), ("h", "180")]))])),
            c("chart", "line_grid", s, col(vec![w(Kind::Chart, &|p| spec(p, &[("w", "220"), ("h", "140"), ("grid", "true"), ("border", "true"),
                ("curved", "false"), ("dashed", "true"), ("dots", "true"), ("fill_below", "false")]))])),
            c("chart", "titles", s, col(vec![w(Kind::Chart, &|p| spec(p, &[("w", "220"), ("h", "150"), ("x_title", "Days"), ("y_title", "Sales")]))])),
            c("chart", "legend", s, col(vec![w(Kind::Chart, &|p| spec(p, &[("w", "220"), ("h", "140"), ("legend_on", "true"), ("legend", "Sales")]))])),
            c("chart", "labels", s, col(vec![w(Kind::Chart, &|p| spec(p, &[("w", "220"), ("h", "150"), ("x_labels", "true"), ("x_interval", "1"), ("y_labels", "true"),
                ("y_interval", "2"), ("y_reserved", "28"), ("x_reserved", "22")]))])),
            // The bench's network (golden/canvas/test/canvas_test.dart `_T6HttpOverrides`, media::set_test_network):
            // a picture and a Lottie file served from golden/canvas/images/.
            c("media", "network_image", s, col(vec![w(Kind::MediaDisplay, &|p| { p.width_mode = SizeMode::Fixed; p.width = 150.0; p.height_mode = SizeMode::Fixed; p.height = 100.0;
                spec(p, &[("path", "https://t6.flowcraft.test/t6_wide.png"), ("radius", "12"), ("fit", "Contain")]); })])),
            c("lottie", "network_file", s, col(vec![w(Kind::LottieAnimation, &|p| spec(p, &[("path", "https://t6.flowcraft.test/t6_lottie.json"), ("w", "120"), ("h", "120"), ("auto", "false")]))])),
            c("audio", "default", [360.0, 160.0], col(vec![w(Kind::AudioPlayer, &|p| spec(p, &[("title", "Song"), ("path", "https://t6.flowcraft.test/none.mp3")]))])),
        ]
    }

    /// Calendar, DataTable and PaginatedDataTable drawn by the new engine, block 900 (conception § 3.18, contenu
    /// réservé): FFCalendar's settings (months always fixed by an Initial Date: no today mark), Material's DataTable,
    /// data_table_2's PaginatedDataTable2 with the project's headers and cells.
    fn table_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let col = |kids: Vec<Node>| layout(Kind::Column, kids, |_| {});
        let stretch = |kids: Vec<Node>| column(MainAxis::Start, CrossAxis::Stretch, kids);
        let calendar = |pairs: &[(&str, &str)]| {
            let mut n = Node::new(Kind::Calendar);
            n.children.clear();
            for (k, v) in pairs {
                n.props.spec.insert((*k).into(), (*v).into());
            }
            n
        };
        let data_table = |labels: &[&str], rows: u32| {
            let mut n = Node::new(Kind::DataTable);
            n.children.clear();
            *n.props.options_mut() = labels.iter().map(|l| l.to_string()).collect();
            *n.props.columns_mut() = rows;
            n
        };
        // A PaginatedDataTable as the palette adds it (three headers, three cells), in a bounded height.
        let paginated = |height: f32, f: &dyn Fn(&mut Node)| {
            let mut n = Node::new(Kind::PaginatedDataTable);
            n.props.data_table_mut().table_height = Some(height);
            // Its own height, not Expanded as a new table is (these references were made so).
            n.props.flex = 0;
            f(&mut n);
            n
        };
        let cal = [300.0, 360.0];
        vec![
            c("calendar", "monday", cal, col(vec![calendar(&[("initial", "2020-03-01"), ("monday", "true")])])),
            c("calendar", "no_navigation", cal, col(vec![calendar(&[("initial", "2021-06-15"), ("nav", "false")])])),
            c("calendar", "outside_hidden", cal, col(vec![calendar(&[("initial", "2020-02-01"), ("outside", "false"), ("fixed", "true")])])),
            c("calendar", "week_view", [300.0, 160.0], col(vec![calendar(&[("initial", "2020-02-12"), ("week", "true")])])),
            c("calendar", "two_months", [300.0, 480.0], col(vec![calendar(&[("initial", "2019-12-01"), ("months", "2"), ("row_h", "24")])])),
            // 2021-01-01 is in the ISO week 53 of 2020.
            c("calendar", "week_numbers", cal, col(vec![calendar(&[("initial", "2021-01-01"), ("week_numbers", "true"), ("monday", "true")])])),
            c("calendar", "booked_styles", cal, col(vec![calendar(&[("initial", "2020-02-01"), ("booked", "2020-02-10, 2020-02-11"), ("booked_style", "Title Large"),
                ("title_style", "Headline Small"), ("dow_style", "Body Small"), ("inactive_style", "Label Small"), ("header", "Label"), ("style", "Classic")])])),
            c("calendar", "header_hidden", [300.0, 300.0], col(vec![calendar(&[("initial", "2020-02-01"), ("header", "Hidden"), ("row_h", "32")])])),
            // Material's DataTable: intrinsic columns of different widths (a long label in a heading that doesn't wrap),
            // and a single column (its flex fills the room).
            c("data_table", "widths", [560.0, 220.0], col(vec![data_table(&["ID", "Longer column", "Qty"], 2)])),
            c("data_table", "one_column", [240.0, 220.0], stretch(vec![data_table(&["Name"], 2)])),
            // data_table_2: the palette's table, selectable rows (a fixed and a sortable column), the pages of 120 rows,
            // the dividers, a table wider than its room, one not paginated.
            c("paginated_data_table", "default", [400.0, 320.0], col(vec![paginated(300.0, &|_| {})])),
            c("paginated_data_table", "selectable", [400.0, 260.0], col(vec![paginated(240.0, &|n| {
                n.props.data_table_mut().selectable = true;
                n.props.data_table_mut().builder_rows = 3;
                n.children[0].props.width_mode = SizeMode::Fixed;
                n.children[0].props.width = 120.0;
                *n.children[1].props.sortable_mut() = true;
            })])),
            c("paginated_data_table", "pages", [480.0, 420.0], col(vec![paginated(400.0, &|n| {
                n.props.data_table_mut().num_rows = Some(120);
                n.props.data_table_mut().show_first_last = true;
            })])),
            c("paginated_data_table", "dividers", [400.0, 260.0], col(vec![paginated(240.0, &|n| {
                let t = n.props.data_table_mut();
                t.builder_rows = 2;
                t.hide_default_dividers = false;
                t.add_vertical_dividers = true;
                t.vertical_divider_color = ColorRef::theme("Primary");
                t.add_bottom_divider = true;
                t.horizontal_divider_color = ColorRef::theme("Tertiary");
                t.horizontal_divider_thickness = 2.0;
                t.heading_row_color = ColorRef::theme("Accent 1");
            })])),
            c("paginated_data_table", "min_width", [320.0, 260.0], col(vec![paginated(240.0, &|n| {
                n.props.data_table_mut().builder_rows = 2;
                n.props.data_table_mut().min_width = Some(480.0);
            })])),
            c("paginated_data_table", "not_paginated", [400.0, 260.0], col(vec![paginated(240.0, &|n| {
                n.props.data_table_mut().builder_rows = 3;
                n.props.data_table_mut().paginated = false;
            })])),
            // Number of Rows past the list (App State t6Rows, 3 items): data_table_2's progress row after the third.
            c("paginated_data_table", "progress_row", [400.0, 320.0], col(vec![paginated(300.0, &|n| {
                let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "t6Rows");
                value.ty = Some(crate::model::VarType::String);
                n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
                n.props.data_table_mut().num_rows = Some(5);
            })])),
        ]
    }

    /// Markdown and HtmlView drawn by the new engine, block 800 (conception § 3.18, contenu réservé): every construction
    /// of flutter_markdown's MarkdownBody and flutter_widget_from_html_core's HtmlWidget the canvas lays out, in a
    /// column that stretches them and lets them take their own height (no Expanded: the box measures the content), the
    /// texts long enough to wrap.
    fn markdown_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let stretch = |kids: Vec<Node>| column(MainAxis::Start, CrossAxis::Stretch, kids);
        let md = |text: &str, selectable: bool| {
            let mut n = Node::new(Kind::Markdown);
            n.children.clear();
            n.props.flex = 0;
            *n.props.text_mut() = text.into();
            n.props.form_mut().selectable = selectable;
            stretch(vec![n])
        };
        let html = |text: &str| {
            let mut n = Node::new(Kind::HtmlView);
            n.children.clear();
            n.props.flex = 0;
            *n.props.text_mut() = text.into();
            stretch(vec![n])
        };
        vec![
            c("markdown", "headings", [240.0, 320.0], md("# Heading one wraps\n## Heading two\n### Heading three\n#### Heading four\n##### Heading five\n###### Heading six\nSetext two\n---", true)),
            c("markdown", "inline", [240.0, 320.0], md(concat!(
                "Plain, *italic*, **bold**, ***both***, ~~struck~~ and `inline code` with a [link](https://flutter.dev) ",
                "and www.example.com in a paragraph that wraps.\nSoft break here,  \nhard break there.",
            ), true)),
            c("markdown", "lists", [240.0, 360.0], md(concat!(
                "- First item that wraps onto a second line\n- Second\n  - Nested one\n  - Nested two\n    1. Deep ordered\n- Third\n\n",
                "3. Three\n4. Four is a longer item",
            ), true)),
            c("markdown", "blocks", [240.0, 360.0], md(concat!(
                "> A quote that is long enough to wrap\n> over lines\n\n```\nfn main() {}\nlet wide_value = 1;\n```\n\n---\n\n",
                "After the rule.\n\n    indented code",
            ), true)),
            c("markdown", "plain", [240.0, 320.0], md("## Not selectable\nSome *mixed* **text** that wraps in the body.\n\n- One\n  - Nested\n\n1. First", false)),
            c("html", "headings", [240.0, 360.0], html("<h1>Heading one wraps</h1><h2>Heading two</h2><h3>Three</h3><h4>Four</h4><h5>Five</h5><h6>Six</h6>")),
            c("html", "inline", [240.0, 320.0], html(concat!(
                "<p>Plain, <i>italic</i>, <b>bold</b>, <u>under</u>, <s>struck</s>, <code>code</code> and ",
                "<a href=\"https://flutter.dev\">a link</a> in a paragraph that wraps.</p>",
                "<div>Line<br>break, <em>em</em> <strong>strong</strong> <del>del</del>  and   spaces.</div><span>tail &amp; end</span>",
            ))),
            c("html", "lists", [240.0, 360.0], html(concat!(
                "<ul><li>First item that wraps onto two lines</li><li>Second<ul><li>Nested</li><li>Nested two<ul><li>Deep</li></ul></li></ul></li></ul>",
                "<ol><li>One</li><li>Two</li></ol><ol type=\"a\" start=\"3\"><li>Alpha</li></ol><ol type=\"i\"><li>Roman</li><li>Two</li></ol>",
            ))),
            c("html", "blocks", [240.0, 320.0], html(concat!(
                "<blockquote>A quote that is long enough to wrap</blockquote><hr><pre>\npre text\n  indented</pre>",
                "<div><p>Inner paragraph</p></div><p>After</p>",
            ))),
        ]
    }

    /// The components the step-7 cases place (ids out of every case's block).
    const REST_COMPONENT: u64 = 599_000;
    const REST_SLOT_COMPONENT: u64 = 599_100;

    fn rest_components() -> Vec<crate::model::Component> {
        let mut plain = layout(Kind::Column, vec![boxed(100.0, 40.0, "Primary"), boxed(60.0, 30.0, "Secondary")], |_| {});
        let mut next = REST_COMPONENT + 1;
        renumber(&mut plain, &mut next);
        let slot = Node::new(Kind::ChildSlot).with(|p| *p.label_mut() = "content".into());
        let mut slotted = layout(Kind::Column, vec![boxed(100.0, 40.0, "Primary"), slot], |_| {});
        slotted.inspector.component_parameters.push(crate::model::Variable::new("content", crate::model::VarType::ChildWidget, ""));
        let mut next = REST_SLOT_COMPONENT + 1;
        renumber(&mut slotted, &mut next);
        vec![
            crate::model::Component { id: REST_COMPONENT, name: "T6 Plain".into(), root: plain },
            crate::model::Component { id: REST_SLOT_COMPONENT, name: "T6 Slotted".into(), root: slotted },
        ]
    }

    /// A page-load animation of one effect, with its fields (the panel's values).
    fn animated(mut n: Node, effect: crate::model::Effect, values: &[(&str, f64)]) -> Node {
        let mut a = crate::inspector::new_animation(effect, crate::model::AnimTrigger::OnPageLoad);
        for (k, v) in values {
            a.settings.values.insert((*k).into(), crate::bindings::Input::literal(crate::model::VarType::Double, format!("{v:?}")));
        }
        n.animations.push(a);
        n
    }

    fn opacity(mut n: Node, o: f64) -> Node {
        n.props.opacity.value = crate::bindings::Input::literal(crate::model::VarType::Double, format!("{o:?}"));
        n
    }

    /// The leftovers of step 3 (shared engine: paint and text), block 600: rounded and oval clips, opacity layers,
    /// transforms (of settled page-load animations: the app's state after `pumpAndSettle`), AutoSizeText, GradientText.
    fn paint_cases() -> Vec<Case> {
        use crate::model::{Effect, GradientDirection, TextGradient};
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let clipped = |radius: f32, circular: bool| {
            with_child(boxed(140.0, 100.0, "Alternate").with(|p| {
                *p.radius_mut() = radius;
                *p.circular_mut() = circular;
                p.container_mut().clip = true;
            }), boxed(0.0, 0.0, "Primary").with(|p| {
                p.width_mode = SizeMode::Fill;
                p.height = 50.0;
            }))
        };
        let gradient = |direction, radial| TextGradient { colors: vec![ColorRef::theme("Primary"), ColorRef::theme("Tertiary")], direction, radial, radius: 1.0 };
        let in_box = |w: f32, h: f32, child: Node| with_child(boxed(w, h, "Secondary Background").with(|p| *p.align_mut() = Align9::TOP_LEFT), child);
        // A box with a smaller one in it, alone in the middle of the page.
        let two = || with_child(boxed(120.0, 60.0, "Primary").with(|p| *p.align_mut() = Align9::TOP_LEFT), boxed(40.0, 20.0, "Tertiary"));
        let centred = |n: Node| column(MainAxis::Center, CrossAxis::Center, vec![n]);
        vec![
            c("paint", "clip_rrect", s, clipped(24.0, false)),
            c("paint", "clip_oval", s, clipped(0.0, true).with(|p| p.width = 100.0)),
            c("paint", "opacity_group", s, opacity(with_child(boxed(160.0, 100.0, "Primary").with(|p| p.padding = [20.0; 4]), fill("Secondary")), 0.5)),
            c("paint", "opacity_text", s, in_box(200.0, 60.0, opacity(text("Half opaque text", "Title Large"), 0.4))),
            c("paint", "rotate", s, column(MainAxis::Center, CrossAxis::Center, vec![
                animated(with_child(boxed(120.0, 60.0, "Primary"), boxed(40.0, 20.0, "Secondary")), Effect::Rotate, &[("begin", 0.0), ("end", 0.125)]),
            ])),
            c("paint", "scale", s, column(MainAxis::Center, CrossAxis::Center, vec![
                animated(with_child(boxed(80.0, 50.0, "Primary").with(|p| *p.align_mut() = Align9::TOP_LEFT), boxed(30.0, 20.0, "Tertiary")), Effect::Scale,
                    &[("beginX", 1.0), ("beginY", 1.0), ("endX", 1.5), ("endY", 0.8)]),
            ])),
            c("paint", "move", s, animated(boxed(60.0, 40.0, "Primary"), Effect::Slide, &[("beginX", 0.0), ("beginY", 0.0), ("endX", 30.0), ("endY", 20.0)])),
            c("paint", "rotate_text", s, column(MainAxis::Center, CrossAxis::Center, vec![
                animated(text("Turned text", "Title Large"), Effect::Rotate, &[("begin", 0.0), ("end", -0.05)]),
            ])),
            c("paint", "autosize_shrinks", s, in_box(140.0, 40.0, text("Auto sized headline", "Headline Medium").with(|p| { *p.auto_size_mut() = true; *p.min_font_size_mut() = Some(10.0); }))),
            c("paint", "autosize_fits", s, in_box(220.0, 60.0, text("Fits as is", "Headline Medium").with(|p| *p.auto_size_mut() = true))),
            c("paint", "autosize_lines", s, in_box(120.0, 80.0, text("A longer text that wraps on several lines", "Title Large").with(|p| { *p.auto_size_mut() = true; *p.max_lines_mut() = 2; }))),
            c("paint", "autosize_min", s, in_box(80.0, 30.0, text("Never below the minimum size", "Headline Medium").with(|p| { *p.auto_size_mut() = true; *p.min_font_size_mut() = Some(14.0); }))),
            c("paint", "gradient_ltr", s, text("Gradient text", "Headline Medium").with(|p| *p.text_gradient_mut() = Some(gradient(GradientDirection::Ltr, false)))),
            c("paint", "gradient_ttb", s, column(MainAxis::Start, CrossAxis::Stretch, vec![
                text("Top to bottom gradient", "Title Large").with(|p| { *p.text_gradient_mut() = Some(gradient(GradientDirection::Ttb, false)); *p.text_align_mut() = TextAlignment::Center; }),
            ])),
            c("paint", "gradient_radial", s, text("Radial gradient", "Headline Medium").with(|p| *p.text_gradient_mut() = Some(gradient(GradientDirection::Ltr, true)))),
            // flutter_animate's painting effects at rest (after `pumpAndSettle`): a blur, a desaturation, a tint, a
            // shimmer (its band swept out, its Padding(0.5) left), a tilt and two flips with their perspective.
            c("paint", "blur", s, centred(animated(two(), Effect::Blur, &[]))),
            c("paint", "saturate", s, centred(animated(two(), Effect::Saturate, &[("begin", 100.0), ("end", 0.0)]))),
            c("paint", "tint", s, centred(animated(two(), Effect::Tint, &[("begin", 0.0), ("end", 0.5)]))),
            c("paint", "shimmer", s, centred(animated(two(), Effect::Shimmer, &[("angle", 30.0)]))),
            c("paint", "tilt", s, centred(animated(two(), Effect::Tilt, &[("endX", 15.0), ("endY", 35.0)]))),
            c("paint", "flip", s, centred(animated(two(), Effect::Flip, &[("endX", 0.0), ("endY", 140.0)]))),
            c("paint", "flip_turns", s, centred({
                let mut n = animated(two(), Effect::Flip, &[("begin", 0.0), ("end", 0.8)]);
                n.animations[0].settings.original_units = true;
                n
            })),
            // The blur over an icon's glyph and over a picture (in its rounded ClipRRect), drawn by Skia like the rest.
            c("paint", "blur_icon", s, centred(animated(Node::new(Kind::Icon).with(|p| { *p.icon_size_mut() = 48.0; *p.color_mut() = ColorRef::theme("Primary"); }), Effect::Blur, &[]))),
            c("paint", "blur_image", s, centred(animated(Node::new(Kind::Image).with(|p| { *p.image_path_mut() = WIDE.into(); p.width = 120.0; p.height = 80.0; *p.radius_mut() = 12.0; }),
                Effect::Blur, &[("endX", 3.0), ("endY", 3.0)]))),
            // What a widget paints itself (a checkbox, a switch) and a chart under the blur, drawn by Skia too.
            c("paint", "blur_checkbox", s, centred(animated(Node::new(Kind::Checkbox), Effect::Blur, &[("endX", 2.0), ("endY", 2.0)]))),
            c("paint", "blur_switch", s, centred(animated(Node::new(Kind::Switch), Effect::Blur, &[("endX", 2.0), ("endY", 2.0)]))),
            c("paint", "blur_chart", s, centred(animated(Node::new(Kind::Chart).with(|p| {
                p.spec.insert("w".into(), "180".into());
                p.spec.insert("h".into(), "110".into());
            }), Effect::Blur, &[("endX", 2.0), ("endY", 2.0)]))),
            // A Blur with Backdrop over a text and an icon: what is behind it blurred within its ClipRRect.
            c("paint", "backdrop_text_icon", s, layout(Kind::Stack, vec![
                column(MainAxis::Center, CrossAxis::Center, vec![
                    text("Behind the glass", "Headline Medium"),
                    Node::new(Kind::Icon).with(|p| { *p.icon_size_mut() = 40.0; *p.color_mut() = ColorRef::theme("Primary"); }),
                ]),
                {
                    let mut blur = Node::new(Kind::Blur).with(|p| { p.form_mut().backdrop = true; *p.radius_mut() = 8.0; });
                    blur.children = vec![Node::new(Kind::Container).with(|p| { p.width = 150.0; p.height = 60.0; *p.fill_mut() = ColorRef::Custom([255, 255, 255, 0]); })];
                    blur
                },
            ], |p| *p.align_mut() = Align9::CENTER)),
        ]
    }

    /// Colour emoji, block 1100: the Language Selector's flag (the project's language, English: 🇬🇧) and a Text with
    /// emoji, drawn with the bench's emoji font on both sides (Twemoji, COLRv0: `layout::text::app::set_test_fonts`).
    fn emoji_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let mut selector = Node::new(Kind::LanguageSelector);
        selector.children.clear();
        selector.props.spec.insert("hide_flags".into(), "false".into());
        vec![
            c("language_selector", "flag", s, layout(Kind::Column, vec![selector], |_| {})),
            c("text", "emoji", s, layout(Kind::Column, vec![text("Bonjour \u{1F44B} \u{1F1EB}\u{1F1F7} \u{1F389}", "Body Large")], |_| {})),
        ]
    }

    /// A network picture that fails to load (the bench's network answers 404 for a file it doesn't serve), block 1200:
    /// `Image`'s `_debugBuildErrorWidget` in the app in debug (the dark red Placeholder and the
    /// `NetworkImageLoadException` text in a FittedBox), or an Image's errorBuilder (Show Error Image on Failure: the
    /// broken-image icon); a Static Map whose Mapbox address the bench doesn't serve, and a Media Display's picture.
    fn image_error_cases() -> Vec<Case> {
        let c = |widget, name, size: [f32; 2], root| Case { widget, name, size, root };
        let s = [240.0, 160.0];
        let col = |kids: Vec<Node>| layout(Kind::Column, kids, |_| {});
        let sized = |kind: Kind, f: &dyn Fn(&mut crate::model::WidgetProps)| {
            let mut n = Node::new(kind);
            n.children.clear();
            (n.props.width_mode, n.props.width, n.props.height_mode, n.props.height) = (SizeMode::Fixed, 200.0, SizeMode::Fixed, 120.0);
            f(&mut n.props);
            n
        };
        let missing = "https://t6.flowcraft.test/missing.png";
        vec![
            c("image", "network_404", s, col(vec![sized(Kind::Image, &|p| *p.image_path_mut() = missing.into())])),
            c("image", "network_404_icon", s, col(vec![sized(Kind::Image, &|p| { *p.image_path_mut() = missing.into(); p.form_mut().error_image = true; })])),
            c("static_map", "not_served", s, col(vec![sized(Kind::StaticMap, &|p| { p.spec.insert("key".into(), "pk.t6".into()); })])),
            c("media", "network_404", s, col(vec![sized(Kind::MediaDisplay, &|p| { p.spec.insert("path".into(), missing.into()); })])),
        ]
    }

    /// The sets of cases with the block of ids each starts at.
    fn case_sets() -> Vec<(u64, Vec<Case>)> {
        vec![(0, cases()), (200, family2_cases()), (300, scroll_cases()), (400, forms_cases()), (500, rest_cases()), (600, paint_cases()), (700, reserved_cases()), (800, markdown_cases()), (900, table_cases()),
            (1100, emoji_cases()), (1200, image_error_cases())]
    }

    /// The project with one page per case (no app bar, no safe area), set after set. The nodes of the j-th case (from
    /// 0) of the set at block `base` are numbered (base + j + 1) × 1000 + 0, 1, 2… parents first, the same from run to
    /// run, and each has its id as its Testing Key: the export wraps it in `KeyedSubtree(key: ValueKey('<id>'))`, which
    /// the Flutter test finds to read the node's box.
    pub fn project() -> (Project, Vec<Case>) {
        let sets = case_sets();
        let bases: Vec<u64> = sets.iter().map(|s| s.0).collect();
        let mut cases = Vec::new();
        for (k, (base, set)) in sets.into_iter().enumerate() {
            assert!(bases.get(k + 1).is_none_or(|&end| base + set.len() as u64 <= end), "the set at block {base} runs into the next one");
            for (j, mut c) in set.into_iter().enumerate() {
                let j = j as u64;
                let mut next = (base + j + 1) * 1000;
                renumber(&mut c.root, &mut next);
                assert!(next < (base + j + 2) * 1000, "{}/{}: too many nodes", c.widget, c.name);
                cases.push(c);
            }
        }
        let mut project = Project::blank("t6_canvas");
        project.package_name = "t6_canvas".into();
        project.pages = cases.iter().map(|c| {
            let mut page = crate::model::Page::new(&format!("T6 {} {}", c.widget, c.name));
            page.app_bar = None;
            page.safe_area = false;
            page.root = c.root.clone();
            page
        }).collect();
        project.initial_page = project.pages[0].id;
        project.components.extend(rest_components());
        // The list of `paginated_data_table/progress_row`.
        let mut rows = crate::model::Variable::new("t6Rows", crate::model::VarType::String, "[\"a\",\"b\",\"c\"]");
        rows.is_list = true;
        project.app_state.push(rows);
        (project, cases)
    }

    fn golden_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/canvas")
    }

    fn out_dir() -> PathBuf {
        std::env::var_os("T6_OUT").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("target/t6"))
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// The generated code of the cases' project into golden/canvas/ (lib/ and pubspec.yaml, with flutter_test and the
    /// fonts folder added), and lib/t6_cases.dart: each case's page widget, size and pixel ratio.
    #[test]
    #[ignore]
    fn canvas_t6_export() {
        let dir = golden_dir();
        let (project, cases) = project();
        let _ = std::fs::remove_dir_all(dir.join("lib"));
        let files = crate::codegen::all_files(&project);
        for f in files.iter().filter(|f| f.path.starts_with("lib/")) {
            write(&dir.join(&f.path), &f.text);
        }
        let mut pubspec = crate::codegen::pubspec(&project).text;
        assert!(!pubspec.contains("dev_dependencies:"), "{pubspec}");
        pubspec = pubspec.replace("\nflutter:\n", "\ndev_dependencies:\n  flutter_test:\n    sdk: flutter\n\nflutter:\n");
        // The project's pictures (assets/images/…, declared by the export) and the fonts folder.
        let _ = std::fs::remove_dir_all(dir.join("assets"));
        for (path, bytes) in crate::media::export_files(&project).expect("the cases' pictures") {
            std::fs::create_dir_all(dir.join(&path).parent().unwrap()).unwrap();
            std::fs::write(dir.join(&path), bytes).unwrap();
        }
        if pubspec.contains("\n  assets:\n") {
            pubspec = pubspec.replace("\n  assets:\n", "\n  assets:\n    - test_fonts/\n");
        } else {
            pubspec.push_str("  assets:\n    - test_fonts/\n");
        }
        write(&dir.join("pubspec.yaml"), &pubspec);
        let mut imports = String::new();
        let mut list = String::new();
        for (case, page) in cases.iter().zip(&project.pages) {
            let file = crate::codegen::page_file(&project, page);
            let class = file.text.lines().find_map(|l| l.strip_prefix("class ")?.split_once(" extends StatefulWidget").map(|(c, _)| c.to_string()))
                .unwrap_or_else(|| panic!("no page class in {}", file.path));
            imports.push_str(&format!("import '{}';\n", file.path.trim_start_matches("lib/")));
            let mut nodes = vec![];
            walk(&case.root, &mut nodes);
            // Only the nodes the app builds under their key: not a tab of a TabBar (written without its node's
            // wrappers) nor the content of a page that isn't shown; a RichText's spans are TextSpans of its
            // paragraph, not widgets: no key, no box.
            let unbuilt = unbuilt(&case.root);
            // A component instance's slots aren't widgets of their own (component_ref::code writes what fills them).
            let slots: Vec<u64> = nodes.iter().filter(|n| n.kind == Kind::ComponentRef)
                .flat_map(|n| n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget).map(|c| c.id)).collect();
            // A paginated table's cells are built once per row shown (each row's cell has the key): no single box.
            let mut repeated: Vec<&Node> = vec![];
            for table in nodes.iter().filter(|n| n.kind == Kind::PaginatedDataTable && n.props.data_table().num_rows.unwrap_or(n.props.data_table().builder_rows) > 1) {
                for cell in table.children.iter().filter(|c| c.kind != Kind::DataTableHeader) {
                    walk(cell, &mut repeated);
                }
            }
            let repeated: Vec<u64> = repeated.iter().map(|n| n.id).collect();
            let nodes: Vec<String> = nodes.iter()
                .filter(|n| n.kind != Kind::RichTextSpan && file.text.contains(&format!("ValueKey('{}')", n.id)) && !unbuilt.contains(&n.id) && !slots.contains(&n.id)
                    && !repeated.contains(&n.id))
                .map(|n| format!("{}: '{:?}'", n.id, n.kind)).collect();
            list.push_str(&format!("  T6Case('{}', '{}', {:.1}, {:.1}, {}, {{{}}}, () => {class}()),\n",
                case.widget, case.name, case.size[0], case.size[1], platform(&device(case.size)), nodes.join(", ")));
        }
        write(&dir.join("lib/t6_cases.dart"), &format!(
            "// Written by `cargo test canvas_t6_export -- --ignored` (src/canvas_t6.rs): the T6 cases, one page each.\n\
             import 'package:flutter/foundation.dart';\n\
             import 'package:flutter/widgets.dart';\n{imports}\n\
             const double t6Dpr = {DPR:.1};\n\n\
             class T6Case {{\n  const T6Case(this.widget, this.name, this.width, this.height, this.platform, this.nodes, this.build);\n  \
             final String widget;\n  final String name;\n  final double width;\n  final double height;\n  \
             /// The platform Flutter emulates: iOS for a case drawn on an iPhone, Android for the others.\n  \
             final TargetPlatform platform;\n  \
             /// Each node of the page (parents first): its id, also its testing key (`ValueKey('<id>')`), and its kind.\n  \
             final Map<int, String> nodes;\n  final Widget Function() build;\n}}\n\n\
             final t6Cases = <T6Case>[\n{list}];\n"));
        println!("{} cases written to {}", cases.len(), dir.display());
    }

    // ------------------------------------------------------------------ canvas images

    /// The page drawn by the canvas as the editor draws it (`screen::draw_screen` with the frame, the status bar and
    /// the safe area off), on a screen of the case's logical size, rasterized at [`DPR`]. As the preview draws it
    /// (Exact mode, like its boxes): the running app, its animations at rest.
    fn render(project: &Project, page: &crate::model::Page, size: [f32; 2]) -> RgbaImage {
        render_on(project, page, &device(size), size, false, DPR)
    }

    /// A page drawn by the canvas on `device` (a screen of `size` dp) as the preview draws it, without the frame and
    /// the status bar, with the safe area when `safe_area`, rasterized at `dpr` (the page bench, golden/pages/, draws
    /// its pages on phones with their safe area).
    pub(crate) fn render_on(project: &Project, page: &crate::model::Page, device: &crate::screen::Device, size: [f32; 2], safe_area: bool, dpr: f32) -> RgbaImage {
        use crate::screen::{ScreenArgs, ScreenChrome};
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0], size[1]));
        let mut rt = crate::canvas::editor_runtime(project);
        rt.text_scale = Some(1.0);
        let mut textures: HashMap<egui::TextureId, egui::ColorImage> = HashMap::new();
        let mut last = None;
        // Fonts set in one pass apply from the next.
        for _ in 0..3 {
            let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(dpr);
            let out = ctx.run(input, |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                crate::screen::draw_screen(&painter, screen, &ScreenArgs {
                    chrome: Some(ScreenChrome { frame: false, status_bar: false, safe_area }),
                    project, root: &page.root, page: Some(page), rt: &rt, dark: false, preview: true, time: 0.0, anim_t0: 0.0,
                    s: 1.0, viewport: vec2(size[0], size[1]), scroll: 0.0, can_go_back: false, device,
                });
            });
            for (id, delta) in &out.textures_delta.set {
                let egui::ImageData::Color(src) = &delta.image;
                match delta.pos {
                    Some([x, y]) => {
                        let dst = textures.get_mut(id).expect("texture updated before it was set");
                        for row in 0..src.size[1] {
                            let start = (y + row) * dst.size[0] + x;
                            dst.pixels[start..start + src.size[0]].copy_from_slice(&src.pixels[row * src.size[0]..(row + 1) * src.size[0]]);
                        }
                    }
                    None => { textures.insert(*id, (**src).clone()); }
                }
            }
            last = Some(out);
        }
        let out = last.unwrap();
        assert_eq!(out.pixels_per_point, dpr);
        let mut jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
        // Meshes come in points; the rasterizer works in pixels.
        for job in &mut jobs {
            job.clip_rect = Rect::from_min_max(job.clip_rect.min * dpr, job.clip_rect.max * dpr);
            if let egui::epaint::Primitive::Mesh(mesh) = &mut job.primitive {
                for v in &mut mesh.vertices { v.pos = pos2(v.pos.x * dpr, v.pos.y * dpr); }
            }
        }
        crate::audit::rasterize(&jobs, &textures, (size[0] * dpr).round() as u32, (size[1] * dpr).round() as u32).expect("rasterize")
    }

    // ------------------------------------------------------------------ comparison

    fn diff(a: &Rgba<u8>, b: &Rgba<u8>) -> i32 {
        (0..3).map(|k| (a[k] as i32 - b[k] as i32).abs()).max().unwrap()
    }

    fn near(a: &Rgba<u8>, c: [u8; 3], tol: i32) -> bool {
        (0..3).all(|k| (a[k] as i32 - c[k] as i32).abs() <= tol)
    }

    #[derive(Clone, Copy, Debug)]
    struct Bounds { x0: i32, y0: i32, x1: i32, y1: i32 }

    impl Bounds {
        fn area(&self) -> f64 { ((self.x1 - self.x0).max(0) as f64) * ((self.y1 - self.y0).max(0) as f64) }
        fn iou(&self, o: &Bounds) -> f64 {
            let i = Bounds { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) }.area();
            let u = self.area() + o.area() - i;
            if u > 0.0 { i / u } else { 0.0 }
        }
    }

    /// The regions of a mask: pixels at most [`MERGE`] apart joined, each region's bounding box (of the mask's own
    /// pixels); specks under 6 pixels left out.
    fn regions(mask: &[bool], w: i32, h: i32) -> Vec<Bounds> {
        let mut grown = vec![false; mask.len()];
        for y in 0..h {
            for x in 0..w {
                if !mask[(y * w + x) as usize] { continue; }
                for yy in (y - MERGE.1 / 2).max(0)..=(y + MERGE.1 / 2).min(h - 1) {
                    for xx in (x - MERGE.0 / 2).max(0)..=(x + MERGE.0 / 2).min(w - 1) { grown[(yy * w + xx) as usize] = true; }
                }
            }
        }
        let mut label = vec![usize::MAX; mask.len()];
        let mut out = vec![];
        for start in 0..mask.len() {
            if !grown[start] || label[start] != usize::MAX { continue; }
            let id = out.len();
            let mut b = Bounds { x0: i32::MAX, y0: i32::MAX, x1: i32::MIN, y1: i32::MIN };
            let mut count = 0;
            let mut stack = vec![start];
            label[start] = id;
            while let Some(i) = stack.pop() {
                let (x, y) = ((i as i32) % w, (i as i32) / w);
                if mask[i] {
                    count += 1;
                    b = Bounds { x0: b.x0.min(x), y0: b.y0.min(y), x1: b.x1.max(x + 1), y1: b.y1.max(y + 1) };
                }
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
                    let j = (ny * w + nx) as usize;
                    if grown[j] && label[j] == usize::MAX { label[j] = id; stack.push(j); }
                }
            }
            out.push(if count >= 6 { Some(b) } else { None });
        }
        out.into_iter().flatten().collect()
    }

    /// How well the regions of `a` are found in `b`: each region's best IoU, weighted by its area.
    fn found(a: &[Bounds], b: &[Bounds]) -> (f64, f64) {
        let total: f64 = a.iter().map(Bounds::area).sum();
        let hit: f64 = a.iter().map(|r| r.area() * b.iter().map(|o| r.iou(o)).fold(0.0, f64::max)).sum();
        (hit, total)
    }

    pub(crate) struct Score {
        /// Pixels within [`TOLERANCE`], over the whole image.
        pub(crate) pixels: f64,
        /// The same over the pixels that are content in either image.
        pub(crate) content: f64,
        /// Regions of each colour (bounding boxes, IoU), both ways.
        pub(crate) layout: f64,
        boxes: Vec<(Bounds, bool)>,
    }

    pub(crate) fn compare(reference: &RgbaImage, canvas: &RgbaImage, background: [u8; 3]) -> Score {
        let (w, h) = (reference.width() as i32, reference.height() as i32);
        let at = |img: &RgbaImage, x: i32, y: i32| if x < img.width() as i32 && y < img.height() as i32 { *img.get_pixel(x as u32, y as u32) } else { Rgba([255, 0, 255, 255]) };
        let (mut same, mut content, mut content_same) = (0u64, 0u64, 0u64);
        for y in 0..h {
            for x in 0..w {
                let (a, b) = (at(reference, x, y), at(canvas, x, y));
                let ok = diff(&a, &b) <= TOLERANCE;
                same += ok as u64;
                if !near(&a, background, CONTENT) || !near(&b, background, CONTENT) {
                    content += 1;
                    content_same += ok as u64;
                }
            }
        }
        // The reference's colours that cover a part of it (flat fills, the cores of glyphs), at least COLOR_MATCH
        // apart (shades of one shadow are one colour), the background first: a pixel nearer to the background than to
        // any colour is no colour's (white on the light page is a colour, 14 from it).
        let mut counts: HashMap<[u8; 3], u64> = HashMap::new();
        for p in reference.pixels() { *counts.entry([p[0], p[1], p[2]]).or_default() += 1; }
        let mut colors: Vec<([u8; 3], u64)> = counts.into_iter().filter(|(c, n)| *n >= 40 && !near(&Rgba([c[0], c[1], c[2], 255]), background, CONTENT)).collect();
        colors.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut palette: Vec<[u8; 3]> = vec![background];
        for (c, _) in colors {
            if palette.len() < 9 && !palette[1..].iter().any(|p| near(&Rgba([c[0], c[1], c[2], 255]), *p, COLOR_MATCH)) { palette.push(c); }
        }
        let distance = |p: &Rgba<u8>, c: &[u8; 3]| (0..3).map(|k| (p[k] as i32 - c[k] as i32).abs()).max().unwrap();
        let class = |img: &RgbaImage| -> Vec<Option<usize>> {
            (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| {
                let p = at(img, x, y);
                palette.iter().enumerate().map(|(i, c)| (distance(&p, c), i)).min().filter(|(d, _)| *d <= COLOR_MATCH).map(|(_, i)| i)
            }).collect()
        };
        let (class_ref, class_canvas) = (class(reference), class(canvas));
        let (mut hit, mut total) = (0.0, 0.0);
        let mut boxes = vec![];
        for color in 1..palette.len() {
            let mask = |classes: &[Option<usize>]| -> Vec<bool> { classes.iter().map(|c| *c == Some(color)).collect() };
            let (ra, rb) = (regions(&mask(&class_ref), w, h), regions(&mask(&class_canvas), w, h));
            let (h1, t1) = found(&ra, &rb);
            let (h2, t2) = found(&rb, &ra);
            hit += h1 + h2;
            total += t1 + t2;
            boxes.extend(ra.into_iter().map(|b| (b, true)));
            boxes.extend(rb.into_iter().map(|b| (b, false)));
        }
        let pct = |a: f64, b: f64| if b > 0.0 { 100.0 * a / b } else { 100.0 };
        Score { pixels: pct(same as f64, (w * h) as f64), content: pct(content_same as f64, content as f64), layout: pct(hit, total), boxes }
    }

    // ------------------------------------------------------------------ boxes

    /// Two boxes match when each of x, y, width and height is within this, in dp (conception § 3.10).
    const BOX_TOLERANCE: f64 = 0.5;

    /// One box of a layout dump (conception § 3.10, the format of `layout/dump.rs`): `{ id, kind, role, rect }`, the
    /// rectangle in dp from the page's top-left corner. The Flutter references (`refs/<widget>/<case>.boxes.json`)
    /// have no role: theirs is always the node's outer box.
    #[derive(Clone, Debug, PartialEq)]
    pub struct DumpBox {
        /// The node's id (a number in the JSON, kept as its decimal text; a string is taken as it is).
        pub id: String,
        pub kind: String,
        /// "outer" (a wrapper of `Gen::node_inner`: padding, Align…), "own" (the widget's top box) or "wrapper" (a box
        /// inside the widget), as `layout::tree::Role`; any case.
        pub role: Option<String>,
        /// x, y, width, height.
        pub rect: [f64; 4],
    }

    /// Reads a dump: an array of `{ id, kind, role?, rect }`, `rect` either `[x, y, w, h]` or an object
    /// `{ x, y, w, h }` (also `left`, `top`, `width`, `height`).
    pub fn parse_boxes(json: &str) -> Result<Vec<DumpBox>, String> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let items = value.as_array().ok_or("not an array")?;
        items.iter().enumerate().map(|(i, item)| {
            let field = |k: &str| item.get(k).ok_or_else(|| format!("box {i}: no {k}"));
            let id = match field("id")? {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) => n.as_u64().map(|v| v.to_string()).unwrap_or_else(|| n.to_string()),
                other => return Err(format!("box {i}: id {other}")),
            };
            let kind = item.get("kind").and_then(|k| k.as_str()).unwrap_or_default().to_string();
            let role = item.get("role").and_then(|r| r.as_str()).map(str::to_string);
            let number = |v: Option<&serde_json::Value>, what: &str| v.and_then(|v| v.as_f64()).ok_or_else(|| format!("box {i}: rect {what}"));
            let rect = match field("rect")? {
                serde_json::Value::Array(a) if a.len() == 4 => [number(a.first(), "x")?, number(a.get(1), "y")?, number(a.get(2), "w")?, number(a.get(3), "h")?],
                serde_json::Value::Object(o) => {
                    let get = |a: &str, b: &str| number(o.get(a).or_else(|| o.get(b)), a);
                    [get("x", "left")?, get("y", "top")?, get("w", "width")?, get("h", "height")?]
                }
                other => return Err(format!("box {i}: rect {other}")),
            };
            Ok(DumpBox { id, kind, role, rect })
        }).collect()
    }

    /// The outer box of each node of a dump: the one Flutter's `tester.getRect(find.byKey(ValueKey(id)))` measures,
    /// the first render box under the node's `KeyedSubtree`, so with its `Align`, `Padding` and bound `SizedBox`
    /// (Expanded is only parent data). Of the node's boxes that aren't "wrapper", the largest (it holds the others);
    /// the first of them on a tie. In the order of the nodes' first boxes.
    pub fn outer_boxes(boxes: &[DumpBox]) -> Vec<DumpBox> {
        let mut out: Vec<DumpBox> = vec![];
        let area = |b: &DumpBox| b.rect[2].max(0.0) * b.rect[3].max(0.0);
        for b in boxes.iter().filter(|b| !b.role.as_deref().is_some_and(|r| r.eq_ignore_ascii_case("wrapper"))) {
            match out.iter_mut().find(|o| o.id == b.id) {
                Some(o) => if area(b) > area(o) { *o = b.clone() },
                None => out.push(b.clone()),
            }
        }
        out
    }

    /// The exact engine's dump of a case's page (JSON): a dump written beforehand by the command line
    /// (`--layout-dump`) at `$T6_DUMP/<widget>/<case>.json` when there is one, else `layout::dump` on the page at the
    /// case's size.
    fn exact_dump(project: &Project, page: &crate::model::Page, case: &Case) -> Option<String> {
        if let Some(dir) = std::env::var_os("T6_DUMP") {
            if let Ok(json) = std::fs::read_to_string(Path::new(&dir).join(case.widget).join(format!("{}.json", case.name))) {
                return Some(json);
            }
        }
        crate::layout::dump::page_on(project, page, &device(case.size)).ok().map(|rows| crate::layout::dump::to_json(&rows))
    }

    /// The canvas's boxes for a case: the exact engine's dump ([`exact_dump`]).
    fn canvas_boxes(project: &Project, page: &crate::model::Page, case: &Case) -> Vec<DumpBox> {
        let json = exact_dump(project, page, case).unwrap_or_else(|| panic!("{}/{}: no layout dump", case.widget, case.name));
        parse_boxes(&json).unwrap_or_else(|e| panic!("{}/{}: layout dump: {e}", case.widget, case.name))
    }

    /// A reference box the canvas doesn't match: what Flutter has, what the canvas has (`None`: no box for the node),
    /// and the largest difference of the four numbers.
    #[derive(Clone, Debug)]
    pub struct Offender {
        pub id: String,
        pub kind: String,
        pub expected: [f64; 4],
        pub got: Option<[f64; 4]>,
        pub error: f64,
    }

    #[derive(Clone, Debug, Default)]
    pub struct BoxScore {
        pub matched: usize,
        pub total: usize,
        /// The boxes that don't match, the farthest first.
        pub offenders: Vec<Offender>,
    }

    impl BoxScore {
        pub(crate) fn percent(&self) -> f64 {
            if self.total > 0 { 100.0 * self.matched as f64 / self.total as f64 } else { 100.0 }
        }
    }

    /// Each reference box against the canvas's outer box of the same node ([`outer_boxes`]): matched when x, y,
    /// width and height are all within [`BOX_TOLERANCE`].
    pub fn compare_boxes(reference: &[DumpBox], canvas: &[DumpBox]) -> BoxScore {
        let (reference, canvas) = (outer_boxes(reference), outer_boxes(canvas));
        let mut score = BoxScore { total: reference.len(), ..Default::default() };
        for r in &reference {
            let got = canvas.iter().find(|c| c.id == r.id).map(|c| c.rect);
            let error = got.map_or(f64::INFINITY, |g| (0..4).map(|k| (g[k] - r.rect[k]).abs()).fold(0.0, f64::max));
            if error <= BOX_TOLERANCE + 1e-9 {
                score.matched += 1;
            } else {
                score.offenders.push(Offender { id: r.id.clone(), kind: r.kind.clone(), expected: r.rect, got, error });
            }
        }
        score.offenders.sort_by(|a, b| b.error.total_cmp(&a.error));
        score
    }

    pub(crate) fn rect_text(r: &[f64; 4]) -> String {
        let n = |v: f64| { let s = format!("{v:.2}"); s.trim_end_matches('0').trim_end_matches('.').to_string() };
        format!("{},{} {}×{}", n(r[0]), n(r[1]), n(r[2]), n(r[3]))
    }

    /// The worst offenders of a case, at most `count`: `id Kind expected → got`.
    pub(crate) fn offenders_text(score: &BoxScore, count: usize) -> String {
        score.offenders.iter().take(count).map(|o| format!("{} {} {} → {}", o.id, o.kind, rect_text(&o.expected),
            o.got.as_ref().map_or("absent".to_string(), rect_text))).collect::<Vec<_>>().join(" ; ")
    }

    /// The family a case gates (conception § 3.11): family 1 for the text-free cases of Container, Padding / Align,
    /// Row, Column, Flex, Stack, Wrap, Spacer, Divider and the scrolling Row / Column; "text" for the cases with a Text
    /// (their boxes also measure the text engine).
    fn family(c: &Case) -> &'static str {
        if FORMS.contains(&c.widget) {
            "forms"
        } else if REST.contains(&c.widget) {
            "rest"
        } else if has_text(c) {
            "text"
        } else {
            "1"
        }
    }

    /// The widgets of step 7 (the rest: packages, media, components…), gated together whatever their text. `form` and
    /// `placeholder` (steps 4 and 5) and `signature` (step 6) stay with their step.
    const REST: [&str; 23] = ["progress_bar", "timer", "barcode", "chart", "calendar", "place_picker", "embed", "chat", "conditional_builder",
        "flippable_card", "sticky_header", "expandable", "swipeable_stack", "markdown", "html", "component", "custom_widget", "lottie",
        "language_selector", "data_table", "paginated_data_table", "media", "audio"];

    /// The widgets of step 6 (forms and tiles), gated together whatever their text.
    const FORMS: [&str; 16] = ["list_tile", "checkbox_list_tile", "switch_list_tile", "slidable_list_tile", "checkbox", "switch", "radio_button",
        "slider", "rating_bar", "count_controller", "choice_chips", "checkbox_group", "text_field", "drop_down", "credit_card_form", "signature"];

    /// The canvas draws emoji in colour with the platform's emoji font (the system's, else google_fonts' Noto Color
    /// Emoji), as the app does: the Language Selector's flag (it was a grey mark with the country's letters) and a
    /// Text's emoji.
    #[test]
    fn emoji_and_flags_are_drawn_in_colour() {
        // The pixels of a saturated red, blue and yellow (the Union Jack's red and blue, the emoji's yellow).
        let count = |image: &RgbaImage| {
            let mut n = [0usize; 3];
            for p in image.pixels() {
                let [r, g, b] = [p[0] as i32, p[1] as i32, p[2] as i32];
                n[0] += (r > 150 && g < 70 && b < 90) as usize;
                n[1] += (b > 80 && r < 40 && g < 70) as usize;
                n[2] += (r > 200 && g > 150 && b < 90) as usize;
            }
            n
        };
        let draw = |root: Node| {
            let mut project = Project::blank("Emoji");
            project.pages[0].app_bar = None;
            project.pages[0].safe_area = false;
            project.pages[0].root = layout(Kind::Column, vec![root], |_| {});
            count(&render(&project, &project.pages[0], [240.0, 120.0]))
        };
        let selector = |hide: &str| {
            let mut n = Node::new(Kind::LanguageSelector);
            n.children.clear();
            n.props.spec.insert("hide_flags".into(), hide.into());
            n
        };
        let [red, blue, _] = draw(selector("false"));
        assert!(red > 40 && blue > 40, "the flag's red {red} and blue {blue}");
        assert_eq!(draw(selector("true"))[..2], [0, 0], "no flag");
        let [_, _, yellow] = draw(text("Party \u{1F389}\u{1F600}", "Title Large"));
        assert!(yellow > 40, "the emoji's yellow {yellow}");
        assert_eq!(draw(text("Party", "Title Large"))[2], 0);
    }

    #[test]
    fn boxes_parse_both_rect_forms_and_compare_outer_boxes() {
        let reference = parse_boxes(r#"[{"id": 1001, "kind": "Row", "rect": [0.0, 0.0, 240.0, 40.0]},
            {"id": 1002, "kind": "Container", "rect": [10.0, 0.0, 40.0, 40.0]},
            {"id": 1003, "kind": "Container", "rect": [50.0, 0.0, 40.0, 40.0]}]"#).unwrap();
        assert_eq!(reference[1], DumpBox { id: "1002".into(), kind: "Container".into(), role: None, rect: [10.0, 0.0, 40.0, 40.0] });
        let canvas = parse_boxes(r#"[{"id": "1001", "kind": "Row", "role": "Own", "rect": {"x": 0.4, "y": 0, "w": 240, "h": 40}},
            {"id": 1002, "kind": "Container", "role": "own", "rect": {"left": 20, "top": 10, "width": 20, "height": 20}},
            {"id": 1002, "kind": "Container", "role": "outer", "rect": [10.3, 0, 40, 40.5]},
            {"id": 1002, "kind": "Container", "role": "wrapper", "rect": [0, 0, 500, 500]}]"#).unwrap();
        assert_eq!(outer_boxes(&canvas).iter().map(|b| (b.id.as_str(), b.rect)).collect::<Vec<_>>(),
            vec![("1001", [0.4, 0.0, 240.0, 40.0]), ("1002", [10.3, 0.0, 40.0, 40.5])]);
        let score = compare_boxes(&reference, &canvas);
        assert_eq!((score.matched, score.total), (2, 3));
        assert_eq!(offenders_text(&score, 3), "1003 Container 50,0 40×40 → absent");
        let moved = parse_boxes(r#"[{"id": 1001, "kind": "Row", "rect": [0, 0.6, 240, 40]}]"#).unwrap();
        let score = compare_boxes(&reference[..1], &moved);
        assert_eq!((score.matched, score.offenders[0].error), (0, 0.6));
        assert!(parse_boxes(r#"[{"id": 1, "rect": [0, 0, 1]}]"#).is_err());
    }

    /// The reference, the canvas and their differences side by side: in the third, the reference faded, the pixels
    /// past the tolerance in red (darker for a larger difference), the reference's regions in green and the
    /// canvas's in magenta.
    pub(crate) fn heatmap(reference: &RgbaImage, canvas: &RgbaImage, score: &Score) -> RgbaImage {
        let (w, h) = (reference.width(), reference.height());
        let gap = 8;
        let mut out = RgbaImage::from_pixel(w * 3 + gap * 2, h, Rgba([40, 40, 40, 255]));
        image::imageops::overlay(&mut out, reference, 0, 0);
        image::imageops::overlay(&mut out, canvas, (w + gap) as i64, 0);
        let x0 = (w + gap) * 2;
        for y in 0..h {
            for x in 0..w {
                let a = reference.get_pixel(x, y);
                let b = if x < canvas.width() && y < canvas.height() { *canvas.get_pixel(x, y) } else { Rgba([255, 0, 255, 255]) };
                let d = diff(a, &b);
                let grey = (a[0] as u32 + a[1] as u32 + a[2] as u32) / 3;
                let faded = (200 + grey * 55 / 255) as u8;
                let px = if d > TOLERANCE {
                    let t = (d as f32 / 255.0).clamp(0.25, 1.0);
                    Rgba([255, (230.0 * (1.0 - t)) as u8, (230.0 * (1.0 - t)) as u8, 255])
                } else { Rgba([faded, faded, faded, 255]) };
                out.put_pixel(x0 + x, y, px);
            }
        }
        for (b, is_ref) in &score.boxes {
            let color = if *is_ref { Rgba([0, 160, 0, 255]) } else { Rgba([200, 0, 200, 255]) };
            let (bx0, by0, bx1, by1) = (b.x0.max(0) as u32, b.y0.max(0) as u32, (b.x1 - 1).max(0) as u32, (b.y1 - 1).max(0) as u32);
            for x in bx0..=bx1.min(w - 1) { out.put_pixel(x0 + x, by0.min(h - 1), color); out.put_pixel(x0 + x, by1.min(h - 1), color); }
            for y in by0..=by1.min(h - 1) { out.put_pixel(x0 + bx0.min(w - 1), y, color); out.put_pixel(x0 + bx1.min(w - 1), y, color); }
        }
        out
    }

    struct Row<'a> {
        widget: &'a str,
        name: &'a str,
        family: &'static str,
        score: Score,
        boxes: BoxScore,
    }

    /// Each case drawn by the canvas and compared to its Flutter reference (golden/canvas/refs/): the image scores and
    /// the boxes score per case, per widget and per family, the canvas images, the heatmaps, the canvas's boxes
    /// (`boxes/<widget>/<case>.json`, the dump format) and the tables (`t6.md`) in $T6_OUT (target/t6 by default).
    #[test]
    #[ignore]
    fn canvas_t6() {
        crate::layout::text::app::set_test_fonts(true);
        crate::media::set_test_network(Some(golden_dir().join("images")));
        let (project, cases) = project();
        let refs = golden_dir().join("refs");
        let out = out_dir();
        let background = project.theme.color("Primary Background", false);
        let background = [background[0], background[1], background[2]];
        let mut rows: Vec<Row> = vec![];
        let mut missing = vec![];
        // `T6_ONLY=markdown,html`: those widgets' cases only (while working on them).
        let only: Option<Vec<String>> = std::env::var("T6_ONLY").ok().filter(|v| !v.is_empty()).map(|v| v.split(',').map(|w| w.trim().to_string()).collect());
        for (case, page) in cases.iter().zip(&project.pages) {
            if only.as_ref().is_some_and(|o| !o.iter().any(|w| w == case.widget)) {
                continue;
            }
            let canvas = render(&project, page, case.size);
            let file = format!("{}/{}.png", case.widget, case.name);
            std::fs::create_dir_all(out.join("canvas").join(case.widget)).unwrap();
            canvas.save(out.join("canvas").join(&file)).unwrap();
            let canvas_boxes = canvas_boxes(&project, page, case);
            let dump: Vec<serde_json::Value> = canvas_boxes.iter().map(|b| serde_json::json!({ "id": b.id, "kind": b.kind, "role": b.role, "rect": b.rect })).collect();
            write(&out.join("boxes").join(case.widget).join(format!("{}.json", case.name)), &serde_json::to_string_pretty(&dump).unwrap());
            let Ok(reference) = image::open(refs.join(&file)) else { missing.push(file); continue };
            let boxes_file = refs.join(case.widget).join(format!("{}.boxes.json", case.name));
            let Ok(reference_boxes) = std::fs::read_to_string(&boxes_file) else { missing.push(format!("{}/{}.boxes.json", case.widget, case.name)); continue };
            let reference_boxes = parse_boxes(&reference_boxes).unwrap_or_else(|e| panic!("{}: {e}", boxes_file.display()));
            let reference = reference.to_rgba8();
            assert_eq!((reference.width(), reference.height()), (canvas.width(), canvas.height()), "{file}: the reference isn't the canvas's size");
            let score = compare(&reference, &canvas, background);
            std::fs::create_dir_all(out.join("diff").join(case.widget)).unwrap();
            heatmap(&reference, &canvas, &score).save(out.join("diff").join(&file)).unwrap();
            rows.push(Row { widget: case.widget, name: case.name, family: family(case), score, boxes: compare_boxes(&reference_boxes, &canvas_boxes) });
        }
        let boxes_cell = |rs: &[&Row]| {
            let (m, t) = rs.iter().fold((0, 0), |(m, t), r| (m + r.boxes.matched, t + r.boxes.total));
            format!("{:.1} ({m}/{t})", if t > 0 { 100.0 * m as f64 / t as f64 } else { 100.0 })
        };
        let mean = |rs: &[&Row], f: fn(&Score) -> f64| rs.iter().map(|r| f(&r.score)).sum::<f64>() / rs.len().max(1) as f64;
        let line = |label: &str, rs: &[&Row]| format!("| {label} | {} | {} | {:.1} | {:.1} | {:.1} |\n", rs.len(), boxes_cell(rs), mean(rs, |s| s.pixels), mean(rs, |s| s.content), mean(rs, |s| s.layout));
        let all: Vec<&Row> = rows.iter().collect();
        let mut table = String::from("| Widget | Case | Boxes | Pixels | Content | Layout |\n|---|---|---:|---:|---:|---:|\n");
        for r in &rows {
            table.push_str(&format!("| {} | {} | {:.1} ({}/{}) | {:.1} | {:.1} | {:.1} |\n", r.widget, r.name, r.boxes.percent(), r.boxes.matched, r.boxes.total, r.score.pixels, r.score.content, r.score.layout));
        }
        let mut widgets: Vec<&str> = vec![];
        for r in &rows { if !widgets.contains(&r.widget) { widgets.push(r.widget); } }
        let mut summary = String::from("| Widget | Cases | Boxes | Pixels | Content | Layout |\n|---|---:|---:|---:|---:|---:|\n");
        for widget in &widgets {
            summary.push_str(&line(widget, &rows.iter().filter(|r| r.widget == *widget).collect::<Vec<_>>()));
        }
        summary.push_str(&line("**all**", &all));
        let mut families = String::from("| Family | Cases | Boxes | Pixels | Content | Layout |\n|---|---:|---:|---:|---:|---:|\n");
        for (family, label) in [("1", "1 (text-free)"), ("text", "with text"), ("forms", "6 (forms and tiles)"), ("rest", "7 (the rest)")] {
            families.push_str(&line(label, &rows.iter().filter(|r| r.family == family).collect::<Vec<_>>()));
        }
        let mut offenders = String::from("| Widget | Case | Worst boxes (id kind: Flutter → canvas, x,y w×h in dp) |\n|---|---|---|\n");
        for r in rows.iter().filter(|r| !r.boxes.offenders.is_empty()) {
            offenders.push_str(&format!("| {} | {} | {} |\n", r.widget, r.name, offenders_text(&r.boxes, 3)));
        }
        let report = format!("{families}\n{summary}\n{table}\n{offenders}");
        std::fs::write(out.join("t6.md"), &report).unwrap();
        println!("{report}");
        println!("canvas images: {}\nheatmaps (reference | canvas | differences): {}\ncanvas boxes: {}",
            out.join("canvas").display(), out.join("diff").display(), out.join("boxes").display());
        assert!(missing.is_empty(), "no reference for {missing:?}: run golden/canvas/run.sh (or flutter test --update-goldens in golden/canvas)");
    }
}
