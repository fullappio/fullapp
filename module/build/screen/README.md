# FullApp Screens

Native App Store screenshot studio for the **Screen** tab in FullApp. The editor uses egui 0.33 and the CPU renderer can export without a display.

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
- Blank screens, screenshot duplication/reordering, style transfer and apply-to-all within the active FullApp project.
- FullApp light and dark themes, persistent inspector tab and preview zoom, neighboring screenshot previews, canvas snapping, undo/redo and native file dialogs.
- Automatic local saving, portable JSON backups, import of the original browser IndexedDB JSON backups, and headless ZIP export.
- Anchored font pickers with Popular/System/All categories, search, font previews and downloadable Google Fonts.
- Anthropic, OpenAI and Gemini translation and vision-based title generation with the provider/model selectors from the original application.

PNG and ZIP export use the **same Rust composition engine as the preview**, at the selected output resolution. Rendering and network work happen outside the UI thread. The native GLB rasterizer follows the original camera, display calibration, device finishes, three directional lights, GGX material shading and sRGB output. Font rasterization and antialiasing can vary between the native renderer and a browser.

## Local storage and backups

FullApp stores the active Screens project in `<project>.screens/screens.json` next to `<project>.json`. Save and autosave write image bodies into `assets/` in the sidecar directory and use relative references in the manifest. Move or copy the full sidecar directory with the FullApp project to retain those images.

Use **Import AppScreen backup** in the Screen toolbar to open a native AppScreen export or browser IndexedDB JSON backup. If the backup contains several projects, choose the one to load. Import replaces the active Screen document and supports Undo. **Export AppScreen backup** writes a portable JSON backup with embedded assets. Legacy Lucide icons missing their embedded SVG are fetched at import.

Set `APPSCREEN_DATA_DIR` to override the user-local cache and settings directory. Downloaded fonts live there. Install the same fonts on another machine to reproduce exported text.

## Fonts and languages

Liberation Sans/Serif and DejaVu Sans are embedded as offline fallbacks. Noto Color Emoji is bundled for systems without a color emoji font. The text renderer uses shaping, bidirectional layout and system fallback fonts for scripts such as Arabic and CJK. Install an appropriate font for scripts missing on your machine. Emoji appearance depends on installed emoji fonts.

Click the font field in the Text or Elements inspector to open its searchable picker. The System category uses system font families; Popular and All provide Google Fonts. Downloading fonts/icons needs internet access; installed/embedded assets render offline.

## AI

In **Agents and API keys → Screen**, choose the provider, model and key. Select the source language in the translation/title-generation dialog. Alternatively set `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` or `GEMINI_API_KEY`. Keys are stored in plaintext in the user-local Screens settings file, with owner-only permissions on Unix. Each provider retains its own key and model. Settings changes are applied with Save Settings; Cancel discards them.

**Translate all** sends the source text and text-element content to the selected provider. **AI titles** sends the screenshot images and the optional app context. Both show a confirmation before a request; your provider may charge for usage. If the project changes while a request is running, the result is discarded rather than overwriting edits. No AI request is made on launch.

## Headless export

FullApp can render a Screens sidecar or AppScreen JSON backup without a display.

```sh
fullapp screens export project.json screenshots.zip all
fullapp screens export project.json screenshots-fr.zip fr
```

For backups containing several projects, the first project is exported. The ZIP contains one folder per selected language and numbered PNG files with sanitized names.

## Development

```sh
cargo fmt -p fullapp-build --check
CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 cargo test -p fullapp-build screen
```

The default tests are offline and exercise real model loading, native egui panels, JSON compatibility, localized rendering, import handling, undo/redo, PNG dimensions and ZIP contents. Optional Google Fonts/Lucide compatibility tests use no paid AI APIs:

```sh
APPSCREEN_DATA_DIR="$(mktemp -d)" cargo test -p fullapp-build --test screen_network_services -- --ignored
```

The upstream AppScreen implementation and its standalone tooling are archived at commit `eb383b5`. See [the migration map](doc/MIGRATION.md) for the original implementation layout and verification scope.

The module, export tools and tests are Rust. Required non-code resources live in `src/screen/asset/`: fonts, icons, decorations, model files and JSON catalogs. See [maintenance notes](doc/MAINTENANCE.md) for module responsibilities and cleanup validation.

## Credits and licenses

Based on [YUZU-Hub/appscreen](https://github.com/YUZU-Hub/appscreen), by Stefan and YuzuHub. Source code: MIT.

- iPhone 15 Pro Max model: [MajdyModels](https://sketchfab.com/majdymodels), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- Samsung Galaxy S25 Ultra model: [mistJS](https://sketchfab.com/mistjs), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- [Lucide icons](https://lucide.dev/license): ISC. The original icon/emoji catalogs are retained as data assets.
- DejaVu Sans: see [its bundled license](assets/fonts/LICENSE-DejaVu.txt).
- Liberation Sans and Serif: see [their bundled license](assets/fonts/LICENSE-Liberation.txt).
- Noto Color Emoji: see [its bundled license](assets/fonts/LICENSE-NotoEmoji.txt).

## Visual comparison

The historical parity pass used real framebuffer captures of standalone AppScreen and browser captures of upstream `27c7667` at 1440 × 900. The comparison inputs, pixel regressions and reproduction commands are documented in [doc/PARITE_VISUELLE.md](doc/PARITE_VISUELLE.md).
