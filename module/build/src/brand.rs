pub use fullapp_build_core::brand::*;
use std::path::PathBuf;

/// La version de travail : « FullApp Dev », séparée de « FullApp Studio ».
pub const DEV: bool = option_env!("FULLAPP_DEV").is_some();
pub const NAME: &str = if DEV { "FullApp Dev" } else { "FullApp" };
pub const SITE: &str = "https://fullapp.dev";
pub const REPOSITORY: &str = "https://github.com/Mabzadev/fullapp";
pub const ISSUES: &str = "https://github.com/Mabzadev/fullapp/issues";
pub const RELEASES: &str = "https://github.com/Mabzadev/fullapp/releases";
pub const APP_ID: &str = if DEV { "FullAppDev" } else { "FullApp" };
const CODE_DIR: &str = "FullApp Projects";

pub(crate) fn use_audit_data_dir(directory: PathBuf) {
    let _ = AUDIT_DATA_DIR.set(directory);
}

pub fn sdk_dir() -> PathBuf {
    home().join(SUPPORT_DIR)
}

pub fn code_root() -> PathBuf {
    home().join(CODE_DIR)
}

const MARK: egui::Vec2 = egui::vec2(662.5, 687.5);

pub fn paint_mark(painter: &egui::Painter, r: egui::Rect, color: egui::Color32) {
    let k = (r.width() / MARK.x).min(r.height() / MARK.y);
    let origin = r.center() - MARK * k / 2.0;
    let at = |x: f32, y: f32| origin + egui::vec2(x, y) * k;
    let seam = 1.0 / k;
    for (x0, y0, x1, y1) in [(0.0, 0.0, 662.5, 179.2), (0.0, 179.2 - seam, 262.5, 458.3), (262.5 - seam, 279.2, 587.5, 458.3)] {
        painter.rect_filled(egui::Rect::from_min_max(at(x0, y0), at(x1, y1)), 0.0, color);
    }
    painter.add(egui::Shape::convex_polygon(vec![at(0.0, 458.3 - seam), at(237.5, 458.3 - seam), at(237.5, 458.3), at(0.0, 687.5)], color, egui::Stroke::NONE));
}

#[cfg(test)]
fn render_icon(svg: &str, size: u32) -> Vec<u8> {
    let data = std::fs::read(crate::repo::root().join("asset/icon").join(svg)).unwrap();
    let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default()).unwrap();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
    let scale = size as f32 / tree.size().width();
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.encode_png().unwrap()
}

pub const WINDOW_ICON: &[u8] = include_bytes!("../../../asset/icon/fullapp_256.png");

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "writes the icon files from asset/icon/*.svg"]
    fn write_the_icons() {
        let root = crate::repo::root();
        for (svg, png) in [("dock_light.svg", "DockIconLight"), ("dock_dark.svg", "DockIconDark"), ("dock_beta_light.svg", "BetaDockIconLight"), ("dock_beta_dark.svg", "BetaDockIconDark")] {
            std::fs::write(root.join(format!("asset/dock/{png}.png")), render_icon(svg, 1024)).unwrap();
        }
        let png = |size: u32| render_icon("fullapp.svg", size);
        for size in [16, 32, 48, 64, 128, 256, 512, 1024] {
            std::fs::write(root.join(format!("asset/icon/fullapp_{size}.png")), png(size)).unwrap();
        }
        let mut body = vec![];
        for (kind, size) in [("ic11", 32), ("ic12", 64), ("ic07", 128), ("ic13", 256), ("ic08", 256), ("ic14", 512), ("ic09", 512), ("ic10", 1024)] {
            let data = png(size);
            body.extend_from_slice(kind.as_bytes());
            body.extend_from_slice(&(data.len() as u32 + 8).to_be_bytes());
            body.extend_from_slice(&data);
        }
        let mut icns = b"icns".to_vec();
        icns.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
        icns.extend_from_slice(&body);
        std::fs::write(root.join("asset/icon/fullapp.icns"), icns).unwrap();
        let sizes = [16u32, 32, 48, 256];
        let images: Vec<Vec<u8>> = sizes.iter().map(|s| png(*s)).collect();
        let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
        let mut offset = 6 + 16 * sizes.len() as u32;
        for (size, data) in sizes.iter().zip(&images) {
            let side = if *size >= 256 { 0 } else { *size as u8 };
            ico.extend_from_slice(&[side, side, 0, 0, 1, 0, 32, 0]);
            ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
            ico.extend_from_slice(&offset.to_le_bytes());
            offset += data.len() as u32;
        }
        for data in images { ico.extend_from_slice(&data); }
        std::fs::write(root.join("asset/icon/fullapp.ico"), ico).unwrap();
    }

    #[test]
    fn the_icon_files_follow_their_svg() {
        let root = crate::repo::root();
        for size in [16, 32, 48, 64, 128, 256, 512, 1024] {
            let file = image::load_from_memory(&std::fs::read(root.join(format!("asset/icon/fullapp_{size}.png"))).unwrap()).unwrap();
            assert_eq!((file.width(), file.height()), (size, size));
        }
        let drawn = image::load_from_memory(&render_icon("dock_light.svg", 1024)).unwrap().to_rgba8();
        let file = image::load_from_memory(include_bytes!("../../../asset/dock/DockIconLight.png")).unwrap().to_rgba8();
        let differ = drawn.pixels().zip(file.pixels()).filter(|(a, b)| a.0.iter().zip(b.0).any(|(x, y)| x.abs_diff(y) > 2)).count();
        assert!(differ < 100, "{differ} pixels differ: run write_the_icons");
        let icns = std::fs::read(root.join("asset/icon/fullapp.icns")).unwrap();
        assert!(icns.starts_with(b"icns") && u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize == icns.len());
        let ico = std::fs::read(root.join("asset/icon/fullapp.ico")).unwrap();
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 4, 0]);
        let window = image::load_from_memory(WINDOW_ICON).unwrap();
        assert_eq!((window.width(), window.height()), (256, 256));
    }

    fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() { files_under(&path, out) } else { out.push(path) }
        }
    }

    const EARLIER: [&str; 2] = ["flow", "craft"];

    fn says_the_earlier_name(text: &str) -> bool {
        let text = text.to_lowercase();
        let (first, second) = (EARLIER[0], EARLIER[1]);
        text.match_indices(first).any(|(i, _)| {
            let rest = &text[i + first.len()..];
            rest.starts_with(second) || [' ', '_', '-'].iter().any(|c| rest.strip_prefix(*c).is_some_and(|r| r.starts_with(second)))
        })
    }

    #[test]
    fn the_earlier_name_is_recognised_in_every_spelling() {
        let name = EARLIER.concat();
        for sep in ["", " ", "_", "-"] {
            for text in [format!("{}{sep}{}", EARLIER[0], EARLIER[1]), format!("A {}{sep}{} B", EARLIER[0].to_uppercase(), EARLIER[1])] {
                assert!(says_the_earlier_name(&text), "{text}");
            }
        }
        assert!(says_the_earlier_name(&format!("x/{name}-studio")));
        assert!(!says_the_earlier_name("FlutterFlow, a flow, a craft, flow__craft"));
    }

    #[test]
    fn no_file_says_the_earlier_name() {
        let root = crate::repo::root();
        let listed = std::process::Command::new("git").args(["ls-files", "-z"]).current_dir(root).output();
        let files: Vec<PathBuf> = match listed {
            Ok(out) if out.status.success() => out.stdout.split(|b| *b == 0).filter(|f| !f.is_empty()).map(|f| root.join(String::from_utf8_lossy(f).as_ref())).collect(),
            _ => {
                let mut all = vec![];
                for e in std::fs::read_dir(root).into_iter().flatten().flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if ["target", ".git", "shots", "evidence", ".claude"].contains(&name.as_str()) { continue; }
                    if e.path().is_dir() { files_under(&e.path(), &mut all) } else { all.push(e.path()) }
                }
                all
            }
        };
        assert!(files.len() > 1000, "{} files", files.len());
        let mut wrong = vec![];
        for file in &files {
            let name = file.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if says_the_earlier_name(&name) { wrong.push(name.clone()); }
            let Ok(bytes) = std::fs::read(file) else { continue };
            let text = String::from_utf8_lossy(&bytes);
            for (i, l) in text.lines().enumerate().filter(|(_, l)| says_the_earlier_name(l)) {
                wrong.push(format!("{name}:{}: {}", i + 1, l.trim().chars().take(160).collect::<String>()));
            }
            if (name.starts_with("module/build/src/") || name.starts_with("module/build/core/src/")) && name.ends_with(".rs") && !name.ends_with("/src/brand.rs") {
                for (i, l) in text.lines().enumerate() {
                    let code = l.split("//").next().unwrap_or("");
                    if code.contains("FlutterFlow Studio") && !code.contains("Installed by FlutterFlow Studio") {
                        wrong.push(format!("{name}:{}: {}", i + 1, l.trim()));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "the earlier name, or FlutterFlow Studio for this product:\n{}", wrong.join("\n"));
    }

    #[test]
    fn what_is_written_for_the_person_and_the_agent_has_no_earlier_name() {
        let mut wrong = vec![];
        {
            let project = crate::core::model::project_from_template("Travel App", "Trips");
            let dir = std::env::temp_dir().join(format!("fullapp-brand-turn-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            crate::ai::builder::prepare_turn(&dir, &project, None).unwrap();
            let mut files = vec![];
            files_under(&dir, &mut files);
            assert!(files.iter().any(|f| f.ends_with("fullapp/dsl/README.md")) && files.iter().any(|f| f.ends_with("AGENTS.md")), "{files:?}");
            let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
            let here = dir.display().to_string();
            for file in files {
                let shown = file.strip_prefix(&dir).unwrap().display().to_string();
                if says_the_earlier_name(&shown) { wrong.push(shown.clone()); }
                if std::fs::read_to_string(&file).is_ok_and(|t| says_the_earlier_name(&t.replace(&exe, "").replace(&here, ""))) { wrong.push(format!("in {shown}")); }
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
        let mut references = vec![];
        let root = crate::repo::root();
        files_under(&root.join("golden/code"), &mut references);
        assert!(references.len() > 100);
        for file in references {
            if std::fs::read(&file).is_ok_and(|t| says_the_earlier_name(&String::from_utf8_lossy(&t))) {
                wrong.push(file.display().to_string());
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
