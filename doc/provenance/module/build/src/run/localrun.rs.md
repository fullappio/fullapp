# module/build/src/run/localrun.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 18 — `pub const SDK_DOWNLOAD_BASE: &str = "https://storage.googleapis.com/flutter_infra_release/releases/stable/";`

```text
Where the original downloads Flutter SDKs from (text in the program at 0x3e1e190);
macOS archives are `macos/flutter_macos_<arch>_<version>-stable.zip` under it.
```

## ligne 135 — `pub logs_popped: bool,`

```text
The debug logs are in their own window (the original's "Open in separate window", 0x3e3c0c0).
```

## ligne 139 — `pub embed: bool,`

```text
Draw the Local Run window inside the main window (test scenes, so screenshots show it).
```

## ligne 354 — `pub fn parse_runtime_id(id: &str) -> Option<(String, String)> {`

```text
The original's runtime pattern (text at 0x3d76c90):
`com\.apple\.CoreSimulator\.SimRuntime\.([A-Za-z]+)-(\d+(?:-\d+)*)`. Gives ("iOS", "26.2") for
`com.apple.CoreSimulator.SimRuntime.iOS-26-2`.
```

## ligne 386 — `pub fn list_sims() -> Vec<Sim> {`

```text
iOS simulators from `xcrun simctl list devices available -j` (the original runs `xcrun` + `simctl`, texts at
0x3e66610 and 0x42414b0, and reads the "Booted" state, 0x4235900).
```

## ligne 417 — `pub fn default_sim(sims: &[Sim], sdk: &str) -> Option<Sim> {`

```text
The original's `_defaultIosSimulator`: an already booted iPhone first, then an iPhone whose name matches
`^iPhone \d+ Pro$` (text at 0x3c85040), then any iPhone; the newest iOS runtime wins, preferring the one
Xcode builds for. None gives "No iPhone simulator found. Add one in Xcode, or check that Xcode is installed."
```

## ligne 432 — `pub fn android_sdk() -> Option<PathBuf> {`

```text
The Android SDK as the original finds it: `ANDROID_HOME` (0x3d15c30), then `ANDROID_SDK_ROOT` (0x417a1f0),
then Android Studio's default folder (estimated: not in the original's text).
```

## ligne 443 — `pub fn format_android_emulator_name(avd: &str) -> String {`

```text
The original's `formatAndroidEmulatorName` (name at 0x3d5d040): AVD folder names use underscores
("Medium_Phone_API_36"), shown with spaces ("Medium Phone API 36"). The exact rule is estimated.
```

## ligne 449 — `pub fn running_emulator_serials(adb_output: &str) -> Vec<String> {`

```text
`adb devices` serials of running emulators: they start with "emulator-" (0x4229180).
```

## ligne 469 — `pub fn list_android_emulators(task: &Shared<Task>, ctx: &egui::Context) {`

```text
`listAndroidEmulators` (0x41133d0): `<sdk>/emulator/emulator -list-avds` (0x422b400).
```

## ligne 491 — `pub fn start_android_emulator(task: &Shared<Task>, ctx: &egui::Context, avd: String) {`

```text
`startAndroidEmulator` (0x428a6a0, "Start Android Emulator" 0x3d487a0): `emulator -avd <name>`, then wait for its
"emulator-" serial in `adb devices` (up to 90 s, estimated).
```

## ligne 526 — `fn close_android_emulator(task: &Shared<Task>, ctx: &egui::Context, serial: String) {`

```text
"Close emulator" (0x3f70740): `adb -s emulator-NNNN emu kill`; "Could not close the emulator." (0x411ca80).
```

## ligne 546 — `pub fn start_ios_simulator(task: &Shared<Task>, ctx: &egui::Context, sdk: String) {`

```text
"Start iOS Simulator" (0x40e3bb0): boot the default simulator and show the Simulator app.
```

## ligne 577 — `fn shutdown_ios_simulators(task: &Shared<Task>, ctx: &egui::Context) {`

```text
"Shut down simulator" (0x3c624c0) for every booted iOS simulator.
```

## ligne 797 — `pub fn open_in_xcode(dir: &Path, macos: bool) -> bool {`

```text
Open the exported project in Xcode as the original's `_openXcode` does: `ios/Runner.xcodeproj` (text at
0x3f82d40; the original has no `.xcworkspace` text), with "Opening in Xcode..." (0x3d4d710) on screen.
```

## ligne 1259 — `for os in ["ios", "macos"] {`

```text
.ff_podfile_lock_hash (0x3fa4250, next to "Podfile.lock" 0x3fbc830): when the Podfile changed since
the last export, CocoaPods starts over instead of failing on an old Podfile.lock.
```

## ligne 1295 — `if code == 0 && format {`

```text
Formatting doesn't hold up the run: the original formats in the background and only warns when it
fails ("[CLI WARN] Background formatting failed: " 0x427e200, "...error: " 0x4028ed0).
```

## ligne 1431 — `let mut generation = 0u32;`

```text
each successful reload or restart is a new generation of the app, as the original logs it:
"Hot reload completed (generation=" (0x4299590), "Hot restart completed (generation=" (0x3d418c0)
```

## ligne 1610 — `let busy: Vec<Shared<Vec<String>>> = local.sessions.iter().filter(|s| matches!(s.status.lock().unwrap().as_str…`

```text
"[CLI INFO] Hot reload already in progress, skipping" (0x3e3f740): wait for the reload that's running;
the change is picked up on a later check because the exported hash isn't updated yet.
```

## ligne 1841 — `fn setup_tab(local: &mut LocalRun, editor: &mut Editor, ui: &mut Ui, ctx: &egui::Context) {`

```text
The setup steps, one after the other (the original's "Local Run setup", 0x41d9e60).
```

## ligne 2236 — `pub const PHASES: [(&str, &str); 5] = [`

```text
Where a run is: Export → Packages → Build → Running (read from its log).
The steps of a run, with the original's texts: "Exporting project..." (0x4000b80), "Running pub get"
(0x4253bb0), "Building the app" (0x405f3c0), installing, "Running on devices" (0x3d50ee0).
```

## ligne 2247 — `pub fn phase(lines: &[String], status: &str) -> usize {`

```text
Where a run is, read from its log the way the original does: each line lower-cased and matched against
"launching" (0x3d2c400), "building" (0x3f4bd50), "running gradle" (0x41dddc0), "running xcode build"
(0x42420e0) and "installing " (0x3df2ce0).
```

## ligne 2271 — `fn status_text(st: &str) -> &str {`

```text
The tab text of a run's state; "Reloading your app" (0x3fcc090) and "Restarting..." (0x4241000) as in the original.
```

## ligne 2663 — `const DEVICE_FILTERS: [&str; 5] = ["All devices", "iOS", "Android", "macOS", "Web"];`

```text
---------------------------------------------------------------- Local Run panel and top bar (the original's
LocalRunPanelV2 and _localRunTopBarControls, texts at 0x3ebd960 and 0x414e490)
```

## ligne 2672 — `pub fn devtools_url(lines: &[String]) -> Option<String> {`

```text
"Open DevTools" (0x3dddcc0): the address flutter run prints for DevTools.
```

## ligne 2684 — `pub fn line_level(l: &str) -> (bool, bool, bool) {`

```text
The level of a log line. The original tags its own lines "[CLI INFO]", "[CLI WARN]" and "[CLI ERROR]"
(e.g. 0x3d2fe30, 0x3d447a0, 0x40cb730); Flutter's own lines are classed by their words.
```

## ligne 2708 — `pub fn status_line(lr: &LocalRun) -> (String, Color32) {`

```text
"Local Run Status: " (0x3d82ef0) with the original's wording.
```

## ligne 3417 — `fn logs_view(lr: &mut LocalRun, ui: &mut Ui, popped: bool) {`

```text
The debug logs: one tab per device (the original's DebugLogsDeviceV2, 0x3e98830), a level menu, a filter,
copy and clear. `popped` when drawn in the separate Debug Logs window.
```

## ligne 3484 — `fn logs_window(local: &mut LocalRun, editor: &mut Editor, ctx: &egui::Context) {`

```text
The separate Debug Logs window (the original's DebugLogsWindowV2 on the "flutterflow/debug_logs_window"
channel, 0x421d840), opened with "Open in separate window".
```
