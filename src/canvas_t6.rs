//! Gate T6 (PLAN_MIGRATION.md, phase 5): the canvas against Flutter, image by image.
//!
//! The cases ([`cases`]) are pages of one project. `cargo test canvas_t6_export -- --ignored` writes that project's
//! generated code into golden/canvas/ (lib/, pubspec.yaml, the list lib/t6_cases.dart); `flutter test
//! --update-goldens` there renders each page with Flutter into golden/canvas/refs/<widget>/<case>.png; `cargo test
//! canvas_t6 -- --ignored --nocapture` draws the same pages with the canvas (no frame, no status bar, no safe area:
//! only the page) at the same logical size and pixel ratio, and scores each pair. golden/canvas/run.sh does the
//! three; golden/canvas/README.md has the baseline and how to read the scores.

#[cfg(test)]
mod tests {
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
            p.fill = ColorRef::theme(color);
        })
    }

    fn custom(hex: u32) -> ColorRef {
        ColorRef::Custom([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255])
    }

    fn text(t: &str, style: &str) -> Node {
        Node::new(Kind::Text).with(|p| {
            p.text = t.into();
            p.style = style.into();
        })
    }

    fn layout(kind: Kind, children: Vec<Node>, f: impl FnOnce(&mut crate::model::Props)) -> Node {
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
        layout(Kind::Row, children, |p| { p.main_axis = main; p.cross_axis = cross; })
    }

    fn column(main: MainAxis, cross: CrossAxis, children: Vec<Node>) -> Node {
        layout(Kind::Column, children, |p| { p.main_axis = main; p.cross_axis = cross; })
    }

    fn flexed(mut n: Node, flex: u32) -> Node {
        n.props.flex = flex;
        n
    }

    fn aligned(mut n: Node, at: &str) -> Node {
        n.props.spec.insert("align_self".into(), at.into());
        n
    }

    const LONG: &str = "The quick brown fox jumps over the lazy dog, then naps in the warm afternoon sun.";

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
            c("container", "fill_custom", s, boxed(100.0, 60.0, "Primary").with(|p| p.fill = custom(0x2E7D32))),
            c("container", "radius", s, boxed(140.0, 90.0, "Primary").with(|p| p.radius = 16.0)),
            c("container", "border", s, boxed(140.0, 90.0, "Secondary Background").with(|p| {
                p.border_width = 4.0;
                p.border_color = ColorRef::theme("Primary Text");
            })),
            c("container", "border_radius", s, boxed(140.0, 90.0, "Secondary").with(|p| {
                p.border_width = 3.0;
                p.border_color = ColorRef::theme("Primary");
                p.radius = 20.0;
            })),
            c("container", "padding_child", s, {
                let mut n = boxed(160.0, 100.0, "Tertiary").with(|p| p.padding = [24.0, 16.0, 8.0, 32.0]);
                n.children.push(boxed(0.0, 0.0, "Primary").with(|p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Fill; }));
                n
            }),
            c("container", "align_child", s, {
                let mut n = boxed(180.0, 120.0, "Alternate").with(|p| p.align = Align9 { x: 1, y: 1 });
                n.children.push(boxed(40.0, 40.0, "Primary"));
                n
            }),
            c("container", "shadow", s, around(boxed(120.0, 80.0, "Secondary Background").with(|p| { p.radius = 12.0; p.elevation = 4.0; }))),
            c("container", "circle", s, boxed(100.0, 100.0, "Secondary").with(|p| p.circular = true)),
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
            c("row", "spacing", s, row(MainAxis::Start, CrossAxis::Center, three()).with(|p| p.spacing = 12.0)),
            c("row", "expanded", s, row(MainAxis::Start, CrossAxis::Center,
                vec![boxed(40.0, 40.0, "Primary"), flexed(boxed(100.0, 40.0, "Secondary"), 1), flexed(boxed(100.0, 40.0, "Tertiary"), 2)])),
            // Column
            c("column", "main_start", s, column(MainAxis::Start, CrossAxis::Start, three())),
            c("column", "main_center", s, column(MainAxis::Center, CrossAxis::Start, three())),
            c("column", "main_space_around", s, column(MainAxis::SpaceAround, CrossAxis::Start, three())),
            c("column", "cross_center", s, column(MainAxis::Start, CrossAxis::Center, uneven())),
            c("column", "cross_end", s, column(MainAxis::Start, CrossAxis::End, uneven())),
            c("column", "spacing", s, column(MainAxis::Start, CrossAxis::Start, three()).with(|p| p.spacing = 10.0)),
            c("column", "expanded", s, column(MainAxis::Start, CrossAxis::Start,
                vec![boxed(80.0, 30.0, "Primary"), flexed(boxed(80.0, 100.0, "Secondary"), 1), flexed(boxed(80.0, 100.0, "Tertiary"), 2)])),
            // Stack
            c("stack", "top_left", s, layout(Kind::Stack, vec![boxed(160.0, 100.0, "Alternate"), boxed(60.0, 40.0, "Primary")], |p| p.align = Align9::TOP_LEFT)),
            c("stack", "center", s, layout(Kind::Stack, vec![boxed(160.0, 100.0, "Alternate"), boxed(60.0, 40.0, "Primary")], |p| p.align = Align9::CENTER)),
            c("stack", "bottom_end", s, layout(Kind::Stack, vec![boxed(160.0, 100.0, "Alternate"), boxed(60.0, 40.0, "Primary")], |p| p.align = Align9 { x: 1, y: 1 })),
            // Text
            c("text", "body_medium", s, text("Hello World", "Body Medium")),
            c("text", "label_small", s, text("Label small, muted", "Label Small")),
            c("text", "title_large", s, text("Title Large", "Title Large")),
            c("text", "headline_medium", wide, text("Headline Medium", "Headline Medium")),
            c("text", "sizes", s, layout(Kind::Column, vec![
                text("Size 10", "Body Medium").with(|p| p.font_size = 10.0),
                text("Size 18", "Body Medium").with(|p| p.font_size = 18.0),
                text("Size 28", "Body Medium").with(|p| p.font_size = 28.0),
            ], |_| {})),
            c("text", "weights", s, layout(Kind::Column, vec![
                text("Regular 400", "Body Large"),
                text("SemiBold 600", "Body Large").with(|p| p.button.font_weight = 600),
                text("Bold 700", "Body Large").with(|p| p.button.font_weight = 700),
                text("Bold switch", "Body Large").with(|p| p.bold = true),
            ], |_| {})),
            c("text", "align_center", s, column(MainAxis::Start, CrossAxis::Stretch, vec![text(LONG, "Body Medium").with(|p| p.text_align = TextAlignment::Center)])),
            c("text", "align_end", s, column(MainAxis::Start, CrossAxis::Stretch, vec![text(LONG, "Body Medium").with(|p| p.text_align = TextAlignment::End)])),
            c("text", "wrap", s, {
                let mut n = boxed(180.0, 140.0, "Secondary Background").with(|p| p.align = Align9::TOP_LEFT);
                n.children.push(text(LONG, "Body Medium"));
                n
            }),
            c("text", "max_lines_ellipsis", s, {
                let mut n = boxed(180.0, 140.0, "Secondary Background").with(|p| p.align = Align9::TOP_LEFT);
                n.children.push(text(LONG, "Body Medium").with(|p| { p.max_lines = 2; p.text_overflow = Some(TextOverflowMode::Ellipsis); }));
                n
            }),
        ]
    }

    /// The project with one page per case (no app bar, no safe area), in the order of [`cases`].
    pub fn project() -> (Project, Vec<Case>) {
        let cases = cases();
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
        assert!(!pubspec.contains("dev_dependencies:") && !pubspec.contains("  assets:"), "{pubspec}");
        pubspec = pubspec.replace("\nflutter:\n", "\ndev_dependencies:\n  flutter_test:\n    sdk: flutter\n\nflutter:\n");
        pubspec.push_str("  assets:\n    - test_fonts/\n");
        write(&dir.join("pubspec.yaml"), &pubspec);
        let mut imports = String::new();
        let mut list = String::new();
        for (case, page) in cases.iter().zip(&project.pages) {
            let file = crate::codegen::page_file(&project, page);
            let class = file.text.lines().find_map(|l| l.strip_prefix("class ")?.split_once(" extends StatefulWidget").map(|(c, _)| c.to_string()))
                .unwrap_or_else(|| panic!("no page class in {}", file.path));
            imports.push_str(&format!("import '{}';\n", file.path.trim_start_matches("lib/")));
            list.push_str(&format!("  T6Case('{}', '{}', {:.1}, {:.1}, () => {class}()),\n", case.widget, case.name, case.size[0], case.size[1]));
        }
        write(&dir.join("lib/t6_cases.dart"), &format!(
            "// Written by `cargo test canvas_t6_export -- --ignored` (src/canvas_t6.rs): the T6 cases, one page each.\n\
             import 'package:flutter/widgets.dart';\n{imports}\n\
             const double t6Dpr = {DPR:.1};\n\n\
             class T6Case {{\n  const T6Case(this.widget, this.name, this.width, this.height, this.build);\n  \
             final String widget;\n  final String name;\n  final double width;\n  final double height;\n  final Widget Function() build;\n}}\n\n\
             final t6Cases = <T6Case>[\n{list}];\n"));
        println!("{} cases written to {}", cases.len(), dir.display());
    }

    // ------------------------------------------------------------------ canvas images

    /// The page drawn by the canvas as the editor draws it (`screen::draw_screen` with the frame, the status bar and
    /// the safe area off), on a screen of the case's logical size, rasterized at [`DPR`].
    fn render(project: &Project, page: &crate::model::Page, size: [f32; 2]) -> RgbaImage {
        use crate::screen::{Device, DeviceKind, ScreenArgs, ScreenChrome};
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0], size[1]));
        // A desktop has square corners without its frame.
        let device = Device { name: "T6", w: size[0], h: size[1], kind: DeviceKind::Desktop, island: false };
        let mut rt = crate::canvas::editor_runtime(project);
        rt.text_scale = Some(1.0);
        let mut textures: HashMap<egui::TextureId, egui::ColorImage> = HashMap::new();
        let mut last = None;
        // Fonts set in one pass apply from the next.
        for _ in 0..3 {
            let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(DPR);
            let out = ctx.run(input, |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                crate::screen::draw_screen(&painter, screen, &ScreenArgs {
                    chrome: Some(ScreenChrome { frame: false, status_bar: false, safe_area: false }),
                    project, root: &page.root, page: Some(page), rt: &rt, dark: false, preview: false, time: 0.0, anim_t0: 0.0,
                    s: 1.0, viewport: vec2(size[0], size[1]), scroll: 0.0, can_go_back: false, device: &device,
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
        assert_eq!(out.pixels_per_point, DPR);
        let mut jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
        // Meshes come in points; the rasterizer works in pixels.
        for job in &mut jobs {
            job.clip_rect = Rect::from_min_max(job.clip_rect.min * DPR, job.clip_rect.max * DPR);
            if let egui::epaint::Primitive::Mesh(mesh) = &mut job.primitive {
                for v in &mut mesh.vertices { v.pos = pos2(v.pos.x * DPR, v.pos.y * DPR); }
            }
        }
        crate::audit::rasterize(&jobs, &textures, (size[0] * DPR).round() as u32, (size[1] * DPR).round() as u32).expect("rasterize")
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

    struct Score {
        /// Pixels within [`TOLERANCE`], over the whole image.
        pixels: f64,
        /// The same over the pixels that are content in either image.
        content: f64,
        /// Regions of each colour (bounding boxes, IoU), both ways.
        layout: f64,
        boxes: Vec<(Bounds, bool)>,
    }

    fn compare(reference: &RgbaImage, canvas: &RgbaImage, background: [u8; 3]) -> Score {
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

    /// The reference, the canvas and their differences side by side: in the third, the reference faded, the pixels
    /// past the tolerance in red (darker for a larger difference), the reference's regions in green and the
    /// canvas's in magenta.
    fn heatmap(reference: &RgbaImage, canvas: &RgbaImage, score: &Score) -> RgbaImage {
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

    /// Each case drawn by the canvas and compared to its Flutter reference (golden/canvas/refs/): the score per case
    /// and per widget, the canvas images, the heatmaps and the tables in $T6_OUT (target/t6 by default).
    #[test]
    #[ignore]
    fn canvas_t6() {
        let (project, cases) = project();
        let refs = golden_dir().join("refs");
        let out = out_dir();
        let background = project.theme.color("Primary Background", false);
        let background = [background[0], background[1], background[2]];
        let mut rows: Vec<(&str, &str, Score)> = vec![];
        let mut missing = vec![];
        for (case, page) in cases.iter().zip(&project.pages) {
            let canvas = render(&project, page, case.size);
            let file = format!("{}/{}.png", case.widget, case.name);
            std::fs::create_dir_all(out.join("canvas").join(case.widget)).unwrap();
            canvas.save(out.join("canvas").join(&file)).unwrap();
            let Ok(reference) = image::open(refs.join(&file)) else { missing.push(file); continue };
            let reference = reference.to_rgba8();
            assert_eq!((reference.width(), reference.height()), (canvas.width(), canvas.height()), "{file}: the reference isn't the canvas's size");
            let score = compare(&reference, &canvas, background);
            std::fs::create_dir_all(out.join("diff").join(case.widget)).unwrap();
            heatmap(&reference, &canvas, &score).save(out.join("diff").join(&file)).unwrap();
            rows.push((case.widget, case.name, score));
        }
        let mut table = String::from("| Widget | Case | Pixels | Content | Layout |\n|---|---|---:|---:|---:|\n");
        for (widget, name, s) in &rows {
            table.push_str(&format!("| {widget} | {name} | {:.1} | {:.1} | {:.1} |\n", s.pixels, s.content, s.layout));
        }
        let mut widgets: Vec<&str> = rows.iter().map(|r| r.0).collect();
        widgets.dedup();
        let mut summary = String::from("| Widget | Cases | Pixels | Content | Layout |\n|---|---:|---:|---:|---:|\n");
        let mean = |rs: &[&(&str, &str, Score)], f: fn(&Score) -> f64| rs.iter().map(|r| f(&r.2)).sum::<f64>() / rs.len().max(1) as f64;
        let all: Vec<_> = rows.iter().collect();
        for widget in &widgets {
            let rs: Vec<_> = rows.iter().filter(|r| r.0 == *widget).collect();
            summary.push_str(&format!("| {widget} | {} | {:.1} | {:.1} | {:.1} |\n", rs.len(), mean(&rs, |s| s.pixels), mean(&rs, |s| s.content), mean(&rs, |s| s.layout)));
        }
        summary.push_str(&format!("| **all** | {} | {:.1} | {:.1} | {:.1} |\n", all.len(), mean(&all, |s| s.pixels), mean(&all, |s| s.content), mean(&all, |s| s.layout)));
        std::fs::write(out.join("t6.md"), format!("{summary}\n{table}")).unwrap();
        println!("{table}\n{summary}");
        println!("canvas images: {}\nheatmaps (reference | canvas | differences): {}", out.join("canvas").display(), out.join("diff").display());
        assert!(missing.is_empty(), "no reference for {missing:?}: run golden/canvas/run.sh (or flutter test --update-goldens in golden/canvas)");
    }
}
