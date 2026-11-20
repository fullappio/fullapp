//! Build a native macOS application bundle and a compressed drag-to-Applications DMG.
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

const NAME: &str = "AppScreen";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const TARGETS: &[&str] = &["aarch64-apple-darwin", "x86_64-apple-darwin"];

#[derive(Default)]
struct Options {
    target: Option<String>,
    universal: bool,
    skip_build: bool,
}

fn run(
    program: &str,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
    root: &Path,
) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .current_dir(root)
        .env("MACOSX_DEPLOYMENT_TARGET", "12.0")
        .status()
        .with_context(|| format!("Could not start {program}"))?;
    ensure!(status.success(), "{program} failed with {status}");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "Build an installable macOS disk image. Run on macOS:\n\ncargo run --release --locked --example package_macos -- [--target aarch64-apple-darwin|x86_64-apple-darwin] [--universal] [--skip-build]\n\nDefault: current Mac architecture. --universal builds Apple Silicon and Intel.\nThe app is signed ad hoc; no Apple Developer credentials or notarization are used."
        );
        return Ok(());
    }
    let mut options = Options::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--target" => {
                options.target = Some(args.next().context("Missing --target value")?.clone())
            }
            "--universal" => options.universal = true,
            "--skip-build" => options.skip_build = true,
            _ => bail!("Unknown option {arg}; use --help"),
        }
    }
    ensure!(
        std::env::consts::OS == "macos",
        "DMG creation requires macOS with the Xcode command-line tools (hdiutil and codesign)."
    );
    ensure!(
        !(options.universal && options.target.is_some()),
        "Choose --universal or --target"
    );
    if let Some(target) = &options.target {
        ensure!(
            TARGETS.contains(&target.as_str()),
            "Unsupported macOS target: {target}"
        );
    }
    package(options)
}

fn package(options: Options) -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let metadata = Command::new("cargo")
        .args(["metadata", "--locked", "--no-deps", "--format-version", "1"])
        .current_dir(&root)
        .output()?;
    ensure!(
        metadata.status.success(),
        "Could not locate Cargo build output: {}",
        String::from_utf8_lossy(&metadata.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout)?;
    let target_dir = PathBuf::from(
        metadata["target_directory"]
            .as_str()
            .context("Missing target directory")?,
    );
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    let work = tempfile::tempdir_in(&dist)?;
    let stage = work.path().join("volume");
    fs::create_dir(&stage)?;
    let mut binaries = vec![];
    let targets = if options.universal {
        TARGETS
            .iter()
            .map(|s| Some((*s).to_owned()))
            .collect::<Vec<_>>()
    } else {
        vec![options.target.clone()]
    };
    for target in &targets {
        if !options.skip_build {
            if let Some(target) = target {
                run("rustup", ["target", "add", target], &root)?;
            }
            let mut args = vec!["build", "--release", "--locked", "--bin", "appscreen"];
            if let Some(target) = target {
                args.extend(["--target", target]);
            }
            run("cargo", args, &root)?;
        }
        let directory = target
            .as_ref()
            .map_or_else(|| target_dir.clone(), |target| target_dir.join(target));
        let binary = directory.join("release/appscreen");
        validate_macho(&binary)?;
        binaries.push(binary);
    }
    let app = stage.join(format!("{NAME}.app"));
    let contents = app.join("Contents");
    let macos = contents.join("MacOS");
    let resources = contents.join("Resources");
    fs::create_dir_all(&macos)?;
    fs::create_dir_all(&resources)?;
    let executable = macos.join("appscreen");
    if options.universal {
        run(
            "lipo",
            [
                OsStr::new("-create"),
                binaries[0].as_os_str(),
                binaries[1].as_os_str(),
                OsStr::new("-output"),
                executable.as_os_str(),
            ],
            &root,
        )?;
        run(
            "lipo",
            [
                OsStr::new("-verify_arch"),
                OsStr::new("arm64"),
                OsStr::new("x86_64"),
                executable.as_os_str(),
            ],
            &root,
        )?;
    } else {
        fs::copy(&binaries[0], &executable)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755))?;
    }
    fs::write(contents.join("Info.plist"), info_plist())?;
    fs::write(contents.join("PkgInfo"), b"APPL????")?;
    fs::copy(
        root.join("assets/app-icon.icns"),
        resources.join("AppScreen.icns"),
    )?;
    fs::copy(root.join("LICENSE"), resources.join("LICENSE.txt"))?;
    for license in [
        "LICENSE-DejaVu.txt",
        "LICENSE-Liberation.txt",
        "LICENSE-NotoEmoji.txt",
    ] {
        fs::copy(
            root.join("assets/fonts").join(license),
            resources.join(license),
        )?;
    }
    fs::write(
        resources.join("Credits.txt"),
        "AppScreen — native Rust screenshot studio\nBased on YUZU-Hub/appscreen by Stefan and YuzuHub.\nhttps://github.com/YUZU-Hub/appscreen\n\niPhone 15 Pro Max GLB model by MajdyModels: https://sketchfab.com/majdymodels\nSamsung Galaxy S25 Ultra model by mistJS: https://sketchfab.com/mistjs\nBoth models: CC BY 4.0, https://creativecommons.org/licenses/by/4.0/\nNative rendering integration adapted for Rust.\n\nLucide icons: ISC, https://lucide.dev/license\nDejaVu Sans: see LICENSE-DejaVu.txt\nLiberation Sans/Serif/Mono: see LICENSE-Liberation.txt\nNoto Color Emoji: see LICENSE-NotoEmoji.txt\n",
    )?;
    run(
        "plutil",
        [OsStr::new("-lint"), contents.join("Info.plist").as_os_str()],
        &root,
    )?;
    run(
        "codesign",
        [
            OsStr::new("--force"),
            OsStr::new("--sign"),
            OsStr::new("-"),
            app.as_os_str(),
        ],
        &root,
    )?;
    run(
        "codesign",
        [
            OsStr::new("--verify"),
            OsStr::new("--deep"),
            OsStr::new("--strict"),
            app.as_os_str(),
        ],
        &root,
    )?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("/Applications", stage.join("Applications"))?;
    fs::write(
        stage.join("Installation.txt"),
        "Installation\n\n1. Drag AppScreen.app into Applications.\n2. Open AppScreen from Applications, then eject this disk image.\n\nThis test build is ad-hoc signed and is not notarized by Apple.\nIf macOS blocks its first launch, review the app in System Settings > Privacy & Security > Open Anyway.\nApple instructions: https://support.apple.com/102445\n\nProjects are saved in your user application-data directory, not inside this disk image.\n",
    )?;
    let arch = if options.universal {
        "universal"
    } else {
        options
            .target
            .as_deref()
            .map(|t| {
                if t.starts_with("aarch64") {
                    "arm64"
                } else {
                    "x86_64"
                }
            })
            .unwrap_or(if std::env::consts::ARCH == "aarch64" {
                "arm64"
            } else {
                "x86_64"
            })
    };
    let filename = format!("{NAME}-{VERSION}-macos-{arch}.dmg");
    let dmg = dist.join(&filename);
    // Write and verify a temporary DMG before replacing a previous successful artifact.
    let temporary_dmg = work.path().join(&filename);
    run(
        "hdiutil",
        [
            OsStr::new("create"),
            OsStr::new("-volname"),
            OsStr::new(NAME),
            OsStr::new("-fs"),
            OsStr::new("HFS+"),
            OsStr::new("-srcfolder"),
            stage.as_os_str(),
            OsStr::new("-format"),
            OsStr::new("UDZO"),
            temporary_dmg.as_os_str(),
        ],
        &root,
    )?;
    run(
        "hdiutil",
        [OsStr::new("verify"), temporary_dmg.as_os_str()],
        &root,
    )?;
    fs::rename(temporary_dmg, &dmg)?;
    let hash = Sha256::digest(fs::read(&dmg)?);
    fs::write(
        dist.join(format!("{filename}.sha256")),
        format!("{hash:x}  {filename}\n"),
    )?;
    println!(
        "\nDMG ready: {}\nSHA-256: {hash:x}\nSignature: ad hoc; not notarized.",
        dmg.display()
    );
    Ok(())
}

fn validate_macho(path: &Path) -> Result<()> {
    let mut header = [0u8; 4];
    fs::File::open(path)
        .with_context(|| format!("Missing macOS binary: {}", path.display()))?
        .read_exact(&mut header)?;
    ensure!(
        matches!(header, [0xcf, 0xfa, 0xed, 0xfe] | [0xfe, 0xed, 0xfa, 0xcf]),
        "{} is not a 64-bit Mach-O binary",
        path.display()
    );
    Ok(())
}
fn info_plist() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>appscreen</string>
<key>CFBundleIdentifier</key><string>com.yuzu.appscreen</string>
<key>CFBundleName</key><string>AppScreen</string>
<key>CFBundleDisplayName</key><string>AppScreen</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{VERSION}</string>
<key>CFBundleVersion</key><string>{VERSION}</string>
<key>CFBundleIconFile</key><string>AppScreen.icns</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.graphics-design</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
"#
    )
}
