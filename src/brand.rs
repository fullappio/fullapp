//! The product's name and site, and the folders it keeps the person's data in.

use std::path::{Path, PathBuf};

/// The product's name, everywhere the person sees it.
pub const NAME: &str = "FullApp";
/// The product's site.
pub const SITE: &str = "https://fullapp.dev";
/// eframe's application id: it names the folder of the window and preference settings (`app.ron`).
pub const APP_ID: &str = "FullApp";
/// In a project's code folder: the agent's copy of the builder's project (`fullapp/project.json`, `fullapp/dsl/`).
pub const AGENT_DIR: &str = "fullapp";

/// Folders under the home folder. The data folder (projects, downloaded Flutter SDKs, the custom code checks) is under
/// Application Support on a Mac and in a dot folder elsewhere, the caches (fonts, FlutterFlow assets) and the code
/// folders of the projects are under the home folder.
const SUPPORT_DIR: &str = "Library/Application Support/FullApp";
const DOT_DIR: &str = ".fullapp";
const CACHE_DIR: &str = "Library/Caches/fullapp";
const CODE_DIR: &str = "FullApp Projects";

static AUDIT_DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub(crate) fn use_audit_data_dir(directory: PathBuf) {
    let _ = AUDIT_DATA_DIR.set(directory);
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// The data folder: projects, downloaded Flutter SDKs, the custom code checks.
pub fn data_dir() -> PathBuf {
    if let Some(directory) = AUDIT_DATA_DIR.get() { return directory.clone(); }
    if cfg!(target_os = "macos") { home().join(SUPPORT_DIR) } else { home().join(DOT_DIR) }
}

/// Where downloaded Flutter SDKs go (the original keeps its own under Application Support; this is so everywhere).
pub fn sdk_dir() -> PathBuf {
    home().join(SUPPORT_DIR)
}

/// The caches: Google Fonts, the assets of imported FlutterFlow projects.
pub fn cache_dir() -> PathBuf {
    home().join(CACHE_DIR)
}

/// The folder the projects' Flutter code goes to (`localrun::project_folder`).
pub fn code_root() -> PathBuf {
    home().join(CODE_DIR)
}

/// The mark, the icon's three blocks (`assets/icon/fullapp.svg`), painted in the middle of `r` as wide as it is: the
/// top block and the left tile in `color`, the right tile in `accent`.
pub fn paint_mark(painter: &egui::Painter, r: egui::Rect, color: egui::Color32, accent: egui::Color32) {
    // the blocks in the SVG's units: the mark is 462 × 428, its corners 48
    let k = r.width().min(r.height()) / 462.0;
    let origin = r.center() - egui::vec2(231.0, 214.0) * k;
    for (x, y, w, h, fill) in [(0.0, 0.0, 462.0, 148.0, color), (0.0, 214.0, 206.0, 214.0, color), (256.0, 214.0, 206.0, 214.0, accent)] {
        let block = egui::Rect::from_min_size(origin + egui::vec2(x, y) * k, egui::vec2(w, h) * k);
        painter.rect_filled(block, 48.0 * k, fill);
    }
}

/// The icon at `size`, drawn from `assets/icon/<svg>` (the mark: a screen of blocks, the top one the full width).
#[cfg(test)]
fn render_icon(svg: &str, size: u32) -> Vec<u8> {
    let data = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icon").join(svg)).unwrap();
    let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default()).unwrap();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
    let scale = size as f32 / tree.size().width();
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.encode_png().unwrap()
}

/// The icon's PNG at 256 px, for the window (taskbar) on Linux and Windows.
pub const WINDOW_ICON: &[u8] = include_bytes!("../assets/icon/fullapp_256.png");

#[cfg(test)]
mod tests {
    use super::*;

    /// The icon files, drawn again from their SVG: `cargo test write_the_icons -- --ignored`. The Dock's four
    /// (`assets/dock/`, light and dark, beta), the PNGs of every size, the macOS `.icns` and the Windows `.ico`.
    #[test]
    #[ignore = "writes the icon files from assets/icon/*.svg"]
    fn write_the_icons() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for (svg, png) in [("dock_light.svg", "DockIconLight"), ("dock_dark.svg", "DockIconDark"), ("dock_beta_light.svg", "BetaDockIconLight"), ("dock_beta_dark.svg", "BetaDockIconDark")] {
            std::fs::write(root.join(format!("assets/dock/{png}.png")), render_icon(svg, 1024)).unwrap();
        }
        let png = |size: u32| render_icon("fullapp.svg", size);
        for size in [16, 32, 48, 64, 128, 256, 512, 1024] {
            std::fs::write(root.join(format!("assets/icon/fullapp_{size}.png")), png(size)).unwrap();
        }
        // .icns: "icns", its length, then each image as its type, its length (with the 8 bytes of both) and a PNG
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
        std::fs::write(root.join("assets/icon/fullapp.icns"), icns).unwrap();
        // .ico: its header, one entry per size (PNG images, as Windows Vista and later read them), then the images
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
        std::fs::write(root.join("assets/icon/fullapp.ico"), ico).unwrap();
    }

    /// The icon files are the ones their SVG draws (`write_the_icons` was run after the SVG changed), at their sizes.
    #[test]
    fn the_icon_files_follow_their_svg() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for size in [16, 32, 48, 64, 128, 256, 512, 1024] {
            let file = image::load_from_memory(&std::fs::read(root.join(format!("assets/icon/fullapp_{size}.png"))).unwrap()).unwrap();
            assert_eq!((file.width(), file.height()), (size, size));
        }
        let drawn = image::load_from_memory(&render_icon("dock_light.svg", 1024)).unwrap().to_rgba8();
        let file = image::load_from_memory(include_bytes!("../assets/dock/DockIconLight.png")).unwrap().to_rgba8();
        let differ = drawn.pixels().zip(file.pixels()).filter(|(a, b)| a.0.iter().zip(b.0).any(|(x, y)| x.abs_diff(y) > 2)).count();
        assert!(differ < 100, "{differ} pixels differ: run write_the_icons");
        let icns = std::fs::read(root.join("assets/icon/fullapp.icns")).unwrap();
        assert!(icns.starts_with(b"icns") && u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize == icns.len());
        let ico = std::fs::read(root.join("assets/icon/fullapp.ico")).unwrap();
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

    /// The product's earlier name, put together here so that this file doesn't say it either.
    const EARLIER: [&str; 2] = ["flow", "craft"];

    /// `text` says the earlier name, in any case, its two words joined or split by a space, `_` or `-`.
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

    /// No file under version control says the product's earlier name: the program, its tests and test data, the
    /// references, the plans and the history. "FlutterFlow Studio" names only the original in the program's texts,
    /// never this product.
    #[test]
    fn no_file_says_the_earlier_name() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let listed = std::process::Command::new("git").args(["ls-files", "-z"]).current_dir(root).output();
        let files: Vec<PathBuf> = match listed {
            Ok(out) if out.status.success() => out.stdout.split(|b| *b == 0).filter(|f| !f.is_empty()).map(|f| root.join(String::from_utf8_lossy(f).as_ref())).collect(),
            // not a git checkout (a source archive): every file but the build output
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
            // "FlutterFlow Studio" in the program's texts names the original, never this product
            if name.starts_with("src/") && name.ends_with(".rs") && name != "src/brand.rs" {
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

    /// What FullApp writes for the person and the agent says its name only: a turn's folder (the exported code,
    /// AGENTS.md, CLAUDE.md, GEMINI.md, the agents' settings, fullapp/project.json, README.md,
    /// dsl/README.md, FORMATS.md, the pages as Dart), the MCP server's tools, and the T5 references of the code.
    #[test]
    fn what_is_written_for_the_person_and_the_agent_has_no_earlier_name() {
        let mut wrong = vec![];
        {
            let project = crate::model::project_from_template("Travel App", "Trips");
            let dir = std::env::temp_dir().join(format!("fullapp-brand-turn-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            crate::ai_builder::prepare_turn(&dir, &project, None).unwrap();
            let mut files = vec![];
            files_under(&dir, &mut files);
            assert!(files.iter().any(|f| f.ends_with("fullapp/dsl/README.md")) && files.iter().any(|f| f.ends_with("AGENTS.md")), "{files:?}");
            // the paths of this computer (the program, the turn's folder) are not what FullApp writes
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
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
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
