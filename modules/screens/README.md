# AppScreen

Native App Store screenshot studio, written entirely in Rust with **eframe / egui**. The desktop application replaces the original JavaScript, HTML Canvas, Three.js and Tauri implementation. No Node.js, WebView, browser, web server or JavaScript runtime is needed.

## Run

Install Rust **1.95 or newer**, then:

```sh
cargo run --release --locked
```

On Debian/Ubuntu, install the native build prerequisites:

```sh
sudo apt-get install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev libxkbcommon-x11-0 libxcursor1 libwayland-dev libegl1-mesa-dev libgl1
```

The desktop editor needs an X11 or Wayland session and OpenGL. Headless export needs neither a display nor a running desktop. On Windows use the Rust MSVC toolchain and Visual Studio C++ build tools; on macOS install the Xcode command-line tools. The CI builds Linux, macOS and Windows executables.

## Install on macOS / build a DMG

On a Mac with Rust and the Xcode command-line tools:

```sh
cargo run --release --locked --example package_macos
```

This builds the native application and writes `dist/AppScreen-2.0.0-macos-arm64.dmg` on Apple Silicon, or the `x86_64` variant on Intel. Open the DMG and drag **AppScreen.app** into **Applications**. The bundle includes its icon, licenses and model credits. No Rust installation is needed to run the packaged app.

Use `-- --universal` to build one DMG for both architectures, or `-- --target aarch64-apple-darwin` / `-- --target x86_64-apple-darwin` for a specific architecture. The macOS CI also packages a DMG and its SHA-256 checksum.

Test builds use an ad-hoc signature and are not notarized by Apple. If macOS blocks the first launch, follow [Apple’s instructions](https://support.apple.com/102445) in **System Settings → Privacy & Security → Open Anyway**. Developer ID signing and notarization require your own Apple Developer credentials.

## Workflow

1. Import images with **Add Screenshots**, drop files into the window, or choose **Blank Screen**.
2. Select an App Store, Android or social size, or enter custom dimensions.
3. Edit **Background**, **Device**, **Text**, **Elements** and **Popouts** in the inspector.
4. Drag an element or popout in the preview to select and move it. In 3D mode, drag to rotate; hold Alt to move the device.
5. Use the language flag to manage project languages, **Manage Translations...** in a screenshot menu for localized images, and the translation buttons beside text fields for localized text.
6. Export the current composition to PNG, or every screen to a ZIP with the current language or all languages.

## Features

- All 14 original output presets, plus the original custom-size controls (100–4000 pixels per side).
- Multi-stop gradients with editable stop positions, gradient presets, solid colors, image cover/contain/stretch, blur, color overlays and deterministic noise.
- 2D positioning, scaling, rotation, perspective, rounded corners, configurable shadows and borders, and all eight position presets.
- The original embedded iPhone 15 Pro Max and Samsung Galaxy S25 Ultra GLB models, with native perspective-correct rendering, depth buffering, screenshot textures, device finishes and rotation.
- Headlines and subheadlines with independently selected fonts, weights, colors, italics, underline, strikethrough, opacity, wrapping, line spacing and top/bottom positioning.
- Shared or per-language text layouts, localized images, regional filename detection and duplicate replace/new/skip handling.
- Text, imported raster/SVG graphics, searchable Lucide icons and emoji, with ordering and three composition layers.
- Laurel, laurel-and-star, circle and ribbon text decorations; icon stroke/color/shadow controls.
- Screenshot popouts with interactive source cropping, rotation, rounding, opacity, borders and shadows.
- Multiple projects, naming, duplication, deletion, blank screens, screenshot duplication/reordering, style transfer and apply-to-all.
- Dark/light/system theme, persistent inspector tab, neighboring screenshot previews, canvas snapping, undo/redo and native file dialogs/clipboard.
- Automatic local saving, portable JSON backups, import of the original browser IndexedDB JSON backups, and headless ZIP export.
- Anchored font pickers with Popular/System/All categories, search, font previews and downloadable Google Fonts.
- Anthropic, OpenAI and Gemini translation and vision-based title generation with the provider/model selectors from the original application.

PNG and ZIP export use the **same Rust composition engine as the preview**, at the selected output resolution. Rendering and network work happen outside the UI thread. The native GLB rasterizer follows the original camera, display calibration, device finishes, three directional lights, GGX material shading and sRGB output. Font rasterization and antialiasing can vary between the native renderer and a browser.

## Local storage and backups

The workspace contains all projects and their embedded image assets. It is automatically written atomically to the OS application-data directory:

- Linux: `~/.local/share/appscreen/workspace.json`
- macOS: `~/Library/Application Support/com.yuzu.appscreen/workspace.json`
- Windows: `%LOCALAPPDATA%\yuzu\appscreen\data\workspace.json`

Set `APPSCREEN_DATA_DIR` to override the storage directory. Downloaded fonts and icons are cached alongside the workspace. A workspace that cannot be read is preserved and autosave is disabled; archive or repair that file before restarting.

Use the project backup export button for a portable backup of all projects. Importing adds projects without replacing existing ones. API keys are excluded from these backups. Local font files are stored separately; install the same fonts on another machine before exporting there.

To migrate browser data, export its JSON backup using the original application's project menu, then import that file into the native application. The native app cannot directly open a browser's IndexedDB profile. Browser background images that were never serialized by the original app need to be selected again. Old Lucide icon assets are downloaded during backup import when their SVG was not embedded.

## Fonts and languages

Liberation Sans/Serif and DejaVu Sans are embedded as offline fallbacks. Noto Color Emoji is bundled for systems without a color emoji font. The text renderer uses shaping, bidirectional layout and system fallback fonts for scripts such as Arabic and CJK. Install an appropriate font for scripts missing on your machine. Emoji appearance depends on installed emoji fonts.

Click the font field in the Text or Elements inspector to open its searchable picker. The System category uses system font families; Popular and All provide Google Fonts. Downloading fonts/icons needs internet access; installed/embedded assets render offline.

## AI

In Settings, choose the provider, model and key. Select the source language in the translation/title-generation dialog. Alternatively set `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` or `GEMINI_API_KEY`. Keys saved in the workspace are plaintext local settings, protected by owner-only permissions on Unix, not an encrypted keychain. Each provider retains its own key and model. Settings changes are applied with Save Settings; Cancel discards them.

**Translate all** sends the source text and text-element content to the selected provider. **AI titles** sends the screenshot images and the optional app context. Both show a confirmation before a request; your provider may charge for usage. If the project changes while a request is running, the result is discarded rather than overwriting edits. No AI request is made on launch.

## Headless export

The same binary can render a JSON project/backup without a display:

```sh
cargo run --release --locked -- export project.json screenshots.zip all
cargo run --release --locked -- export project.json screenshots-fr.zip fr
```

For backups containing several projects, the first project is exported. The ZIP contains one folder per selected language and numbered PNG files with sanitized names.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

The default tests are offline and exercise real model loading, native egui panels, JSON compatibility, localized rendering, import handling, undo/redo, PNG dimensions and ZIP contents. Optional Google Fonts/Lucide compatibility tests use no paid AI APIs:

```sh
APPSCREEN_DATA_DIR="$(mktemp -d)" cargo test --test network_services -- --ignored
```

See [the migration map](docs/MIGRATION.md) for the implementation layout and verification scope.

The application, export tools, macOS packager and tests are Rust. Required non-code resources live in `assets/`: fonts, icons, decorations, model files and JSON catalogs. See [maintenance notes](docs/MAINTENANCE.md) for module responsibilities and cleanup validation.

## Credits and licenses

Based on [YUZU-Hub/appscreen](https://github.com/YUZU-Hub/appscreen), by Stefan and YuzuHub. Source code: MIT.

- iPhone 15 Pro Max model: [MajdyModels](https://sketchfab.com/majdymodels), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- Samsung Galaxy S25 Ultra model: [mistJS](https://sketchfab.com/mistjs), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- [Lucide icons](https://lucide.dev/license): ISC. The original icon/emoji catalogs are retained as data assets.
- DejaVu Sans: see [its bundled license](assets/fonts/LICENSE-DejaVu.txt).
- Liberation Sans, Serif and Mono: see [their bundled license](assets/fonts/LICENSE-Liberation.txt).
- Noto Color Emoji: see [its bundled license](assets/fonts/LICENSE-NotoEmoji.txt).

## Visual comparison

The parity pass uses real framebuffer captures of the native app and browser captures of upstream `27c7667` at 1440 × 900. The comparison inputs, pixel regressions and reproduction commands are documented in [docs/PARITE_VISUELLE.md](docs/PARITE_VISUELLE.md).
