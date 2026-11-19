//! The product's name and site, the folders it keeps the person's data in, and the move of the data the earlier
//! name (FlowCraft Studio) left (phase 6 of PLAN_CODE_PROPRE.md).
//!
//! Nothing is lost: at start, each folder of the earlier name is moved to the new one when the new one isn't there
//! yet (or, when both are, what the new one lacks is moved into it), a link with the earlier name is left to the new
//! folder (paths recorded elsewhere, an agent's configuration, a Flutter package_config, keep working), and the
//! recorded paths of the settings files are rewritten. A project's code folder gets the same in its own folders
//! (`flowcraft/` → `fullapp/`, `.flowcraft/` → `.fullapp/`) the first time it is used.

use std::path::{Path, PathBuf};

/// The product's name, everywhere the person sees it.
pub const NAME: &str = "FullApp";
/// The product's site.
pub const SITE: &str = "https://fullapp.dev";
/// eframe's application id: it names the folder of the window and preference settings (`app.ron`).
pub const APP_ID: &str = "FullApp";
/// In a project's code folder: the agent's copy of the builder's project (`fullapp/project.json`, `fullapp/dsl/`).
pub const AGENT_DIR: &str = "fullapp";
/// In a project's code folder: what FullApp records for itself (`.fullapp/generated.json`, `owner`…).
pub const RECORDS_DIR: &str = ".fullapp";

/// The earlier name's folders and keys, only to read and move what they hold.
pub mod old {
    pub const APP_ID: &str = "FlowCraft Studio";
    pub const AGENT_DIR: &str = "flowcraft";
    pub const RECORDS_DIR: &str = ".flowcraft";
}

/// Folders under the home folder, earlier name → new name. The data folder (projects, downloaded Flutter SDKs, the
/// custom code checks) is under Application Support on a Mac and in a dot folder elsewhere, the caches (fonts,
/// FlutterFlow assets) and the code folders of the projects are under the home folder.
pub const HOME_FOLDERS: [(&str, &str); 4] = [
    ("Library/Application Support/FlowCraft Studio", "Library/Application Support/FullApp"),
    (".flowcraft-studio", ".fullapp"),
    ("Library/Caches/flowcraft-studio", "Library/Caches/fullapp"),
    ("FlowCraft Projects", "FullApp Projects"),
];

/// Settings files that record paths, under the new data folders: their paths of the earlier folders are rewritten.
const PATH_FILES: [&str; 3] = ["Library/Application Support/FullApp/projects/dashboard.json", ".fullapp/projects/dashboard.json", "app.ron"];

/// Keys of eframe's settings named after the earlier name.
const KEYS: [(&str, &str); 1] = [("flowcraft.agent_window_decorations", "fullapp.agent_window_decorations")];

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// The data folder: projects, downloaded Flutter SDKs, the custom code checks.
pub fn data_dir() -> PathBuf {
    if cfg!(target_os = "macos") { home().join(HOME_FOLDERS[0].1) } else { home().join(HOME_FOLDERS[1].1) }
}

/// Where downloaded Flutter SDKs go (the original keeps its own under Application Support; this is so everywhere).
pub fn sdk_dir() -> PathBuf {
    home().join(HOME_FOLDERS[0].1)
}

/// The caches: Google Fonts, the assets of imported FlutterFlow projects.
pub fn cache_dir() -> PathBuf {
    home().join(HOME_FOLDERS[2].1)
}

/// The folder the projects' Flutter code goes to (`localrun::project_folder`).
pub fn code_root() -> PathBuf {
    home().join(HOME_FOLDERS[3].1)
}

/// Move the earlier name's data at start, before eframe reads its settings. Returns what was done, one line each.
pub fn migrate_user_data() -> Vec<String> {
    let settings = (eframe::storage_dir(old::APP_ID), eframe::storage_dir(APP_ID));
    migrate_home(&home(), settings.0.as_deref(), settings.1.as_deref())
}

/// [`migrate_user_data`] for the home folder `home` and eframe's settings folders (earlier, new).
pub fn migrate_home(home: &Path, old_settings: Option<&Path>, new_settings: Option<&Path>) -> Vec<String> {
    let mut done = vec![];
    let mut pairs: Vec<(PathBuf, PathBuf)> = HOME_FOLDERS.iter().map(|(o, n)| (home.join(o), home.join(n))).collect();
    if let (Some(o), Some(n)) = (old_settings, new_settings) {
        pairs.push((o.to_path_buf(), n.to_path_buf()));
    }
    for (from, to) in &pairs {
        if let Some(line) = move_folder(from, to) {
            done.push(line);
        }
    }
    let mut files: Vec<PathBuf> = PATH_FILES[..2].iter().map(|f| home.join(f)).collect();
    if let Some(n) = new_settings {
        files.push(n.join(PATH_FILES[2]));
    }
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        let mut new = text.clone();
        for (o, n) in HOME_FOLDERS {
            new = new.replace(&format!("/{o}/"), &format!("/{n}/")).replace(&format!("/{o}\""), &format!("/{n}\""));
        }
        for (o, n) in KEYS {
            new = new.replace(&format!("\"{o}\""), &format!("\"{n}\""));
        }
        if new != text && std::fs::write(&file, new).is_ok() {
            done.push(format!("paths of the earlier name rewritten in {}", file.display()));
        }
    }
    done
}

/// Move `from` to `to`: whole when `to` isn't there, else what `to` lacks, entry by entry. Then a link named `from`
/// points to `to` (not on Windows). `None` when there was nothing to move.
fn move_folder(from: &Path, to: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(from).ok()?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return None;
    }
    if to.exists() {
        merge(from, to);
        // what both had stays in the earlier folder, which keeps its name
        if std::fs::read_dir(from).is_ok_and(|mut d| d.next().is_none()) {
            let _ = std::fs::remove_dir(from);
            link(to, from);
        }
        return Some(format!("{} merged into {}", from.display(), to.display()));
    }
    if let Some(parent) = to.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::rename(from, to).ok()?;
    link(to, from);
    Some(format!("{} moved to {}", from.display(), to.display()))
}

/// Move into `to` the entries of `from` that `to` doesn't have, and merge the folders both have.
fn merge(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else { return };
    for e in entries.flatten() {
        let target = to.join(e.file_name());
        if !target.exists() {
            let _ = std::fs::rename(e.path(), &target);
        } else if e.path().is_dir() && target.is_dir() {
            merge(&e.path(), &target);
            let _ = std::fs::remove_dir(e.path());
        }
    }
}

#[cfg(unix)]
fn link(target: &Path, name: &Path) {
    let _ = std::os::unix::fs::symlink(target, name);
}

#[cfg(not(unix))]
fn link(_: &Path, _: &Path) {}

/// A project's code folder (Local Run's, the agent's): its folders of the earlier name renamed, the first time.
pub fn migrate_folder(dir: &Path) {
    for (o, n) in [(old::AGENT_DIR, AGENT_DIR), (old::RECORDS_DIR, RECORDS_DIR)] {
        let (from, to) = (dir.join(o), dir.join(n));
        if from.is_dir() && !to.exists() {
            let _ = std::fs::rename(&from, &to);
        }
    }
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

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fullapp-brand-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Where the earlier name may still be written in the program, and why; the count of its lines in each file.
    /// Anything else (a text shown, a file written for the person or the agent, a comment) says FullApp.
    const EARLIER_NAME_KEPT: [(&str, usize, &str); 14] = [
        ("src/brand.rs", 0, "this file: the earlier name's folders and keys, to move what they hold"),
        ("src/bin_earlier_name.rs", 0, "the program's earlier name, an alias until the next version"),
        ("src/ai_builder.rs", 14, "the instructions of earlier versions, recognised to be rewritten, and their test"),
        ("src/project_settings.rs", 3, "the blocks earlier versions wrote in AndroidManifest.xml, Info.plist and Podfile, taken out"),
        ("src/file_editor.rs", 1, "the FILE SETTINGS blocks earlier versions wrote in native files, taken out"),
        ("src/project_yaml.rs", 2, "the format key of an archive written by an earlier version, read"),
        ("src/project_yaml_read.rs", 1, "the format key of an archive written by an earlier version, read"),
        ("src/dsl/workspace.rs", 1, "an agent folder of an earlier version (flowcraft/), read"),
        ("src/model.rs", 3, "a FlutterFlow project named \"FlowCraft chasse bugs\": how FlutterFlow names its package"),
        ("src/diagnostics.rs", 2, "the same project's name, in the test of the package name"),
        ("src/general_settings.rs", 1, "the same project's name, in a comment on the package name"),
        ("src/canvas_t6.rs", 1, "a barcode's text in the T6 bench, drawn in the reference images made on the Mac"),
        ("src/panel_parity.rs", 1, "a barcode's text typed in the panel bench, in its reference captures"),
        ("src/mcp.rs", 0, "nothing: the server's earlier name is flutterflow_ai (mcp::OLD_SERVER)"),
    ];

    fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() { files_under(&path, out) } else { out.push(path) }
        }
    }

    /// No text of the program says the earlier name (FlowCraft) outside of EARLIER_NAME_KEPT, and none names this
    /// product "FlutterFlow Studio" (which stays only where it is the original's name).
    #[test]
    fn the_earlier_name_is_only_where_it_must_stay() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = vec![];
        files_under(&root.join("src"), &mut files);
        let mut wrong = vec![];
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let name = file.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            let lines: Vec<(usize, &str)> = text.lines().enumerate().filter(|(_, l)| l.to_lowercase().contains("flowcraft")).collect();
            match EARLIER_NAME_KEPT.iter().find(|(f, _, _)| *f == name) {
                Some((_, 0, _)) => {}
                Some((_, n, _)) if lines.len() == *n => {}
                _ => wrong.extend(lines.iter().map(|(i, l)| format!("{name}:{}: {}", i + 1, l.trim()))),
            }
            // "FlutterFlow Studio" in the program's texts names the original, never this product
            for (i, l) in text.lines().enumerate() {
                let code = l.split("//").next().unwrap_or("");
                if code.contains("FlutterFlow Studio") && !code.contains("Installed by FlutterFlow Studio") && name != "src/brand.rs" {
                    wrong.push(format!("{name}:{}: {}", i + 1, l.trim()));
                }
            }
        }
        assert!(wrong.is_empty(), "the earlier name, or FlutterFlow Studio for this product:\n{}", wrong.join("\n"));
    }

    /// What FullApp writes for the person and the agent says its name only: a turn's folder (the exported code in
    /// both styles, AGENTS.md, CLAUDE.md, GEMINI.md, the agents' settings, fullapp/project.json, README.md,
    /// dsl/README.md, FORMATS.md, the pages as Dart), the MCP server's tools, and the T5 references of the code.
    #[test]
    fn what_is_written_for_the_person_and_the_agent_has_no_earlier_name() {
        let mut wrong = vec![];
        for standard in [false, true] {
            let mut project = crate::model::project_from_template("Travel App", "Trips");
            if standard { crate::codegen::CodeStyle::Standard.set(&mut project); }
            let dir = std::env::temp_dir().join(format!("fullapp-brand-turn-{standard}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            crate::ai_builder::prepare_turn(&dir, &project, None).unwrap();
            let mut files = vec![];
            files_under(&dir, &mut files);
            assert!(files.iter().any(|f| f.ends_with("fullapp/dsl/README.md")) && files.iter().any(|f| f.ends_with("AGENTS.md")), "{files:?}");
            for file in files {
                let shown = file.strip_prefix(&dir).unwrap().display().to_string();
                if shown.to_lowercase().contains("flowcraft") { wrong.push(shown.clone()); }
                if std::fs::read_to_string(&file).is_ok_and(|t| t.to_lowercase().contains("flowcraft")) { wrong.push(format!("in {shown}")); }
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
        let mut references = vec![];
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        files_under(&root.join("golden/code"), &mut references);
        files_under(&root.join("golden/code_standard"), &mut references);
        assert!(references.len() > 100);
        for file in references {
            if std::fs::read(&file).is_ok_and(|t| String::from_utf8_lossy(&t).to_lowercase().contains("flowcraft")) {
                wrong.push(file.display().to_string());
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The earlier name's data, projects, SDKs, caches, code folders and settings, is found under the new name,
    /// with the recorded paths and keys rewritten; links of the earlier name lead to it; a second start does nothing.
    #[test]
    fn the_earlier_names_data_is_moved_and_nothing_is_lost() {
        let home = scratch("home");
        let old_support = home.join("Library/Application Support/FlowCraft Studio");
        std::fs::create_dir_all(old_support.join("projects")).unwrap();
        std::fs::create_dir_all(old_support.join("flutter_3.38.9/bin")).unwrap();
        std::fs::write(old_support.join("projects/shop.json"), "{\"name\":\"Shop\"}").unwrap();
        let pinned = format!("{{\"pinned\":[\"{}/projects/shop.json\"]}}", old_support.display());
        std::fs::write(old_support.join("projects/dashboard.json"), &pinned).unwrap();
        std::fs::create_dir_all(home.join(".flowcraft-studio/projects")).unwrap();
        std::fs::write(home.join(".flowcraft-studio/projects/notes.json"), "{}").unwrap();
        std::fs::create_dir_all(home.join("Library/Caches/flowcraft-studio/google_fonts")).unwrap();
        std::fs::create_dir_all(home.join("FlowCraft Projects/shop/flowcraft/dsl")).unwrap();
        std::fs::create_dir_all(home.join("FlowCraft Projects/shop/.flowcraft")).unwrap();
        std::fs::write(home.join("FlowCraft Projects/shop/.flowcraft/owner"), "shop").unwrap();
        // eframe's settings: a window key of the earlier name and a recorded path
        let (old_settings, new_settings) = (home.join("settings-old"), home.join("settings-new"));
        std::fs::create_dir_all(&old_settings).unwrap();
        let ron = format!("{{\"flowcraft.agent_window_decorations\":\"[0,28]\",\"recent\":\"{}/FlowCraft Projects/shop\"}}", home.display());
        std::fs::write(old_settings.join("app.ron"), &ron).unwrap();

        let done = migrate_home(&home, Some(&old_settings), Some(&new_settings));
        assert_eq!(done.len(), 7, "{done:#?}");
        let support = home.join("Library/Application Support/FullApp");
        assert_eq!(std::fs::read_to_string(support.join("projects/shop.json")).unwrap(), "{\"name\":\"Shop\"}");
        assert!(support.join("flutter_3.38.9/bin").is_dir());
        assert_eq!(std::fs::read_to_string(support.join("projects/dashboard.json")).unwrap(), format!("{{\"pinned\":[\"{}/projects/shop.json\"]}}", support.display()));
        assert!(home.join(".fullapp/projects/notes.json").is_file());
        assert!(home.join("Library/Caches/fullapp/google_fonts").is_dir());
        assert!(home.join("FullApp Projects/shop/flowcraft/dsl").is_dir(), "a code folder's own folders move when it is used");
        let app = std::fs::read_to_string(new_settings.join("app.ron")).unwrap();
        assert!(app.contains("\"fullapp.agent_window_decorations\"") && app.contains("/FullApp Projects/shop\"") && !app.to_lowercase().contains("flowcraft"), "{app}");
        // the earlier paths still lead to the data (a configuration that recorded them keeps working)
        #[cfg(unix)]
        {
            assert!(std::fs::symlink_metadata(&old_support).unwrap().file_type().is_symlink());
            assert!(old_support.join("projects/shop.json").is_file());
            assert!(home.join("FlowCraft Projects/shop/.flowcraft/owner").is_file());
        }
        // the second start finds nothing to move
        assert!(migrate_home(&home, Some(&old_settings), Some(&new_settings)).is_empty());

        // a code folder of the earlier name: its agent and record folders renamed, the first time only
        let shop = home.join("FullApp Projects/shop");
        migrate_folder(&shop);
        assert!(shop.join("fullapp/dsl").is_dir() && !shop.join("flowcraft").exists());
        assert_eq!(std::fs::read_to_string(shop.join(".fullapp/owner")).unwrap(), "shop");
        std::fs::create_dir_all(shop.join("flowcraft")).unwrap();
        migrate_folder(&shop);
        assert!(shop.join("flowcraft").is_dir(), "a folder already of the new name isn't replaced");
        let _ = std::fs::remove_dir_all(&home);
    }

    /// When both names have a data folder (an earlier version started after this one), what the new one lacks is
    /// moved into it, and what both have stays where it is.
    #[test]
    fn both_folders_are_merged_without_overwriting() {
        let home = scratch("merge");
        let (old, new) = (home.join(".flowcraft-studio/projects"), home.join(".fullapp/projects"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("a.json"), "old a").unwrap();
        std::fs::write(old.join("b.json"), "old b").unwrap();
        std::fs::write(new.join("b.json"), "new b").unwrap();
        migrate_home(&home, None, None);
        assert_eq!(std::fs::read_to_string(new.join("a.json")).unwrap(), "old a");
        assert_eq!(std::fs::read_to_string(new.join("b.json")).unwrap(), "new b");
        assert_eq!(std::fs::read_to_string(old.join("b.json")).unwrap(), "old b", "nothing is overwritten or lost");
        let _ = std::fs::remove_dir_all(&home);
    }
}
