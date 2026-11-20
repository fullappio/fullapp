# Native Rust migration

The migration starts from upstream commit `27c7667` and replaces the web frontend and Tauri shell with one native Cargo application. Media assets and font files remain data; all application behavior is implemented in Rust. No embedded webpage, DOM, JavaScript interpreter, server or browser-based renderer is involved.

## Feature map

| Original area | Rust implementation |
| --- | --- |
| Project and per-screenshot state | `src/model.rs`: serde structures, defaults, presets, localization and normalization |
| IndexedDB and project backup/import | `src/storage.rs`: atomic native workspace, embedded assets, additive legacy/native JSON import, portable backups |
| HTML/CSS controls and modal dialogs | `src/app/chrome.rs`, `theme.rs`, `inspector.rs`, `modals.rs`, `fonts.rs`, `pickers.rs`: original layout, SVG controls, modal dialogs, anchored/inline pickers and interactions |
| Canvas backgrounds | `src/render/mod.rs`: gradients, solid/image fills, fit modes, blur, overlay and noise |
| 2D device transformations | `src/render/raster.rs`: inverse-depth texture interpolation, rotation, perspective, rounded clipping and alpha compositing |
| Three.js mockups | `src/render/phone.rs`: embedded GLB loading, scene transforms, materials, calibrated screenshot plane, lighting and depth buffering |
| Headline/subheadline layout | `src/render/text.rs`: cosmic-text shaping, wrapping, bidi, font fallback, styles and decorations |
| Graphics, text elements, emoji, icons | `src/render/mod.rs`: layer composition; JSON catalogs in `assets`; SVG rasterization with resvg |
| Screenshot popouts | `src/render/mod.rs`, `src/app/inspector.rs`: source cropping, positioning, shadows and borders |
| Localized images and upload conflicts | `src/model.rs`, `src/app/imports.rs`: filename parsing, image fallback, replace/new/skip and per-language uploads |
| Google Fonts and local font picker | `src/services.rs`, `src/app/fonts.rs`: anchored Popular/System/All picker, catalog lookup, font installation and disk cache |
| Translation and magical titles | `src/services.rs`: native HTTPS requests to all three providers, structured validation and ID-addressed application |
| JSZip and PNG downloads | `src/render/mod.rs`: full-resolution PNG, streamed ZIP and progress; native save dialogs |
| Desktop shell | `src/main.rs`: eframe window, platform icon and display-free export subcommand |
| Editor lifecycle and commands | `src/app/mod.rs`, `commands.rs`, `history.rs`, `jobs.rs`, `preview.rs`: state, UI actions, undo/redo, autosave and revision-aware background rendering |
| Docker/nginx/Node/Tauri workflows | `.github/workflows/native.yml`: native Rust checks and platform binaries |

## Important behavior

- The preview is rendered at a reduced resolution and full exports use the selected output dimensions. Both execute the same composition pipeline.
- The display calibration, original GLB models, 35° camera at Z=6, device finishes, three directional lights, GGX material shading and sRGB output follow the upstream implementation. CPU rasterization and text shaping can still produce different antialiased edges from WebGL/Canvas.
- Render workers cache decoded images and loaded models. The decoded-image cache is limited to 48 entries and 128 MiB; individual images larger than that budget are rendered without being retained. UI changes are debounced; successful and failed background results carry a revision so an old render cannot replace or suppress a newer preview. Deleted screenshot and element textures are released.
- Import jobs address the project they started in. Entity IDs are regenerated for duplicated/imported projects. AI responses are discarded if the workspace changes while they run.
- Autosave serializes a snapshot off the UI thread, uses a temporary file in the destination directory and replaces the destination atomically. Shutdown joins an existing save before writing the final workspace. An unreadable original is never overwritten automatically.
- Undo history is grouped and limited by both entry count and embedded-asset size. Project deletion asks for confirmation; screen edits/deletion can be undone.
- Native project backups embed image/graphic/icon data but exclude credentials. Downloaded/local fonts are stored separately.
- Existing browser JSON records with `src`, `localizedImages`, `meta` project names, text layouts, elements and popouts are supported. Browser-only storage cannot be accessed directly from the desktop app.
- In the original application, background `Image` objects were serialized without their pixels; this data cannot be recovered from such a backup. Select the source background image again.
- Network access is only used for explicitly requested fonts/icons and AI operations. Editing, 2D/3D rendering, backups and export work offline once assets/fonts are present.

## Validation

`tests/native_pipeline.rs` checks localized filenames/fallback, old and native backup round trips, style transfer, native image/SVG loading, alpha compositing, localized text, popouts/elements, both embedded GLB models with screenshot textures and rotation, ZIP folder safety and exact PNG output dimensions.

The application module also checks construction of the inspector tabs/dialogs in headless egui frames, command undo/redo, duplicated entity IDs and import jobs completing after a project switch. `tests/network_services.rs` provides an opt-in live contract check for font catalog/font files/Lucide. It never calls a paid AI provider. Provider HTTP success, account quotas and model access still require verification with the user's own credentials.

Local verification completed:

- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `git diff --check` pass.
- The offline pipeline, UI construction and parity regression tests pass. The opt-in Google Fonts/Lucide network contract test has also been run in an isolated data directory. See [the visual parity report](PARITE_VISUELLE.md) for the current capture matrix and measured limits.
- `cargo build --release --locked` produces a stripped Linux x86-64 executable.
- A real native window starts under Xvfb/Mesa OpenGL with a three-screen workspace, accepts a normal window-close event and atomically saves the normalized workspace on shutdown. Missing runtime X11 libraries were extracted into a temporary test directory; no system installation was performed.
- The release binary exports that workspace without a display: three PNG files in a ZIP, each exactly 360 × 780 pixels.

The workflow builds/checks the same Cargo project on Linux, Windows and macOS; those platforms need their own CI execution to establish platform validation.

## Primary library documentation

- [eframe native application entry point](https://docs.rs/eframe/0.37.0/eframe/fn.run_native.html)
- [eframe application lifecycle](https://docs.rs/eframe/0.37.0/eframe/trait.App.html)
- [glTF scene and resource loading](https://docs.rs/gltf/1.4.1/gltf/fn.import_slice.html)
- [cosmic-text text shaping and layout](https://docs.rs/cosmic-text/0.14.2/cosmic_text/)

The 3D material equations are checked against the pinned upstream [Three.js r128 physical-lighting shader](https://github.com/mrdoob/three.js/blob/r128/src/renderers/shaders/ShaderChunk/lights_physical_pars_fragment.glsl.js) and [light definitions](https://github.com/mrdoob/three.js/blob/r128/src/renderers/shaders/ShaderChunk/lights_pars_begin.glsl.js), the version embedded by the original application.
