# Mechanics sheet — screen designer rebuild

Source program: the designer's Flutter (Dart AOT) library `App.framework/App` (sha256 24bc4834…),
arm64 slice. Addresses are in that slice (`sub_XXXX` = function entry).

## 0. How the code was read
Dart AOT code carries **no function names** and reaches every constant through the object
pool register (x27), so strings and numbers have no direct code references. To decompile it:
1. The global object pool was decoded from the isolate snapshot: 89,321 entries starting at
   0x1723ea8 (length varint `69 39 85` just before it). Each entry is one type byte
   (0x10 = immediate, 0x11/0x01 = object, 0x02 = native) followed by a varint; pool entry *i*
   is read by code as `[x27 + 16 + 8·i]`. This yields every unboxed double constant and the
   code addresses that load it (`ldr dN, [x27,#…]` / `add x17, x27, #…; ldr dN, [x17,#…]`).
2. Boxed doubles (used by generic calls like `clamp`) live in a list of 874 values at
   0x145b09a (signed varints of the IEEE bits; e.g. 0.1 and 1e-10 found with
   ev_60bba875…, ev_479c2339…). Their object numbers start at 104630: with that base all
   114 `num.clamp` call sites (`bl 0x13df4f4`) read as lower < upper, and no other base does.
3. Functions found that way were read with native_function_pseudocode and with a
   disassembler on the extracted arm64 slice (floating-point steps are clearer there).
Anything not found this way is marked **estimated**.

## 1. What the program does (command set)
Agent/command names embedded in the library (ev_b9e955ee…, e.g. `frame.create` @0x19c9ad0,
`history.undo` @0x19568a0, `history.redo` @0x1af9180, `theme.apply` @0x1d0d300,
`variant.select` @0x19d6fc0):

* design: list, open, rename, current
* frame: create (from prompt or blank), delete, duplicate, move, rename, reorder, resize,
  select, focus, edit (prompt), regenerate, paste, comment
* node: add/insert, delete, duplicate, move, reorder, reparent, replace, wrap (in Row/Column),
  select, set properties, width/height, paste, comment
* component: create, list, edit, duplicate, delete, rename, detach, instance, swap, use
* variant: select, continue; "Add variant" @0x1c297f0, "Add toggle"
* theme: get, edit, apply, tokens; "Preset Themes", "Remix Colors", "Copy Theme"
* history: get, undo, redo
* export: png ("Export as PNG", "Export Frames as PNGs", "Copy as PNG"), "Copy DSL"

## 2. Keyboard shortcuts (ev_30f4b639…)
| Keys | Action |
|---|---|
| Ctrl/Cmd+Z @0x1c19010 | undo |
| Ctrl/Cmd+Shift+Z @0x1d6df50 | redo |
| Ctrl/Cmd+C / X / V @0x1cecca0 / 0x1a71ba0 / 0x1d14fe0 | copy / cut / paste node or frame |
| Ctrl/Cmd+D @0x1d38110 | duplicate |
| Ctrl/Cmd+A @0x19384a0 | select all |
| Ctrl/Cmd+K @0x1a730c0 | command palette ("Search for actions, frames, projects, settings...") |
| Ctrl/Cmd+Enter @0x1a2dde0 | send prompt |
| Ctrl/Cmd+= and Ctrl/Cmd+- @0x19386e0 / 0x197ded0 | zoom in / out |

## 3. Canvas
* Zoom menu entries: "Zoom In" @0x19ab700, "Zoom Out", "Fit to Screen" @0x1a6da70,
  "Fit All Frames", "100%" @0x1c92430, "200%" @0x1d640d0, "50%".
* **Zoom range 0.05 – 4.5 (5 % – 450 %)** — sub_b9800 calls `clamp(z, 0.05, 4.5)` (boxed
  pool entries PP+0x92c0 / PP+0x26fb8) and then maps the zoom on a log scale to 0…255:
  `round(255 · (ln z − ln 0.05) / (ln 4.5 − ln 0.05))` (static fields THR+0x70→+0x2628/+0x2630,
  255.0 at PP+0x73b0). sub_ffffd0 (agent-follow zoom) clamps to the same 0.05 – 4.5
  (ev_e98599cd…, ev_cddd0f31…).
* **Fit to rect** — sub_1000570 (ev_4d922b9b…), used by Fit to Screen / Fit All Frames:
  - `padding = min(max(0, shortestSide(view) × 0.32), 96)` (0.32 @PP+0x36210, 96.0 @PP+0xda88
    and boxed 96 @PP+0x16f68);
  - `availW = max(1, viewW − 2·padding)`, `availH = max(1, viewH − 2·padding)`;
  - `zoom = min(availW / rectW, availH / rectH)` then `clamp(0.05, min(4.5, 1.05))`
    (fmov 4.5 @0x10008a4, 1.05 @PP+0x57b90) → a fit never zooms past **105 %**;
  - the zoom counts as changed only if `|Δ| ≥ 0.02` (PP+0x57ab0) **and** `|new/old − 1| ≥ 0.07`
    (PP+0x57a20), otherwise the current zoom is kept; if the zoom is unchanged and the centre
    moves less than **8 px** (fmov 8.0 @0x100097c) the camera does not move at all.
* Agent-follow camera (sub_fff3f0 → sub_ffffd0): target zoom = `min(fitX, fitY) × 0.92`
  (PP+0x579c8) clamped to 0.05 – 4.5; same 0.02 / 0.07 hysteresis. (Not used in the rebuild:
  there is no live AI cursor.)
* Zoom In / Zoom Out step ×1.25 — **estimated**: no step constant was found next to the zoom
  clamp (only one caller, sub_b92e8, which passes the zoom through unchanged).
* Frames (screens) sit side by side with a **30 px** gap: the original's own `frame.list`
  gives x = 0, 470, 940, 1410, 1880, 2350, 2820 for 440-wide frames (§10). (An earlier
  estimate of 32 px from a 56 % capture is replaced.)
* **Default frame size 440 × 956** — the canvas-frame reader sub_108d600 (ev_3bc1f5e9…) reads
  10 fields; when width/height are missing it uses 440.0 (PP+0x54d08) and 956.0 (PP+0x54d20),
  x/y default to 0. Two other readers of the same width/height keys (PP+0x5fc8 / PP+0x5ff0),
  sub_c7c30 and sub_108b2e8, default to 390 × 844 (PP+0x10a00 / PP+0x10a18).
  The rebuild's default phone frame is therefore 440 × 956.
* Device presets (names @ev_134c3eb7…): small phone, phone, phone pro, phone max, tablet mini,
  tablet 11", tablet 12.9", laptop 13", laptop 14", laptop 16", desktop, custom. The preset
  table holds no sizes as numbers in the snapshot; except phone max (440 × 956, see above) the
  sizes are **estimated** from the public sizes of those device classes:
  375×667, 402×874, 402×874, 744×1133, 834×1194, 1024×1366, 1280×832, 1512×982, 1728×1117,
  1440×1024. Shown here with neutral names.

## 3b. Readable colours
* sub_abd12c (ev_5d6bfb01…): given a background and a list of candidate colours it returns the
  first candidate whose contrast `(Lmax + 0.05) / (Lmin + 0.05)` (0.05 @PP+0x9838) reaches the
  minimum, default **4.5** (fmov 4.5 @0xabd170, WCAG AA).
* Luminance constants in the pool: 0.03928, 12.92, 0.055, 1.055, 2.4, 0.2126, 0.7152, 0.0722
  (pool indices 22688, 6557, 6558, 6559, 6560, 16102–16104) — Flutter's `computeLuminance`.
* The rebuild applies this to every `on_*` token after Remix Colors and colour prompts: if
  `on_X` falls under 4.5:1 on `X`, it becomes the first of (current, white, near-black) that
  passes.

## 4. Box sizing rules (ev_b97fa3e3…, ev_a5e7cc6d…)
Each box has Width and Height, each **Hug**, **Fixed** or **Fill**.
* Rows default to width Fill (main size max) — @0x19ee890.
* Columns default to height Hug (main size min) — @0x1c48380.
* Text: Hug sizes to the text, Fixed sizes the text box, Fill takes the parent's width.
* Switching a child to Fill inside a hugging parent freezes that parent first (parent becomes
  Fixed at its measured size) — @0x1c34ab0.
* Switching a parent to Hug while children are Fill freezes those children first — @0x1d2f6a0.
* Switching to Fixed without typing a value freezes the current measured size — @0x1c67e80.
* Fill on the scroll axis of a scrolling parent is blocked ("Column Scroll-Axis Fill Is Blocked").
* A direct body child of the screen may be Fill without a wrapper.
* Fill children share the free main-axis space equally (flex 1) — **estimated** weighting.

Layout properties (labels seen in the panel): Box Layout (Align, Padding with all / vertical-
horizontal / each-side modes, Margin, Expanded), Horizontal Layout (Main Axis start / center /
end / space-between), Vertical Layout (Cross Axis start / center / end / stretch), Spacing (gap),
Size, Appearance (Background, Corner Radius, Border, Shadow, Opacity), Text (style, color, align).

## 5. Theme (schema_version 2, ev_e83bf274… @0x19a1db0)
* fonts: primary, secondary, mono
* colours, light and dark: primary, on_primary, primary_container, on_primary_container,
  secondary, on_secondary, secondary_container, on_secondary_container, accent, on_accent,
  accent_container, on_accent_container, background, on_background, secondary_background,
  surface, on_surface, surface_variant, on_surface_variant, primary_text, secondary_text,
  hint, outline, divider, success, on_success, warning, on_warning, error, on_error, info,
  on_info, transparent, full_contrast
* text styles (size / weight / line height) of the first embedded pack:
  display_large 96/900/0.85, display_medium 72/900/0.85, display_small 56/900/0.9,
  headline_large 40/900/0.95, headline_medium 32/900/1.0, headline_small 24/700/1.15,
  title_large 22/600/1.25, title_medium 18/600/1.44, title_small 16/600/1.5,
  body_large 18/400/1.44, body_medium 16/400/1.5, body_small 14/400/1.5,
  label_large 14/600/1.43, label_medium 13/600/1.4, label_small 12/600/1.33
  (the rebuild's default preset uses the calmer scale of the 4th pack: display 57/45/36,
  headline 34/28/24, title 22/18/14, body 17/15/13, label 15/14/12 — @0x1ce8530)
* spacing: none 0, xs 4, sm 8, md 16, lg 24, xl 32, xxl 48, xxxl 64
* radii: none 0, xs 4, sm 10, md 16, lg 20, xl 30, xxl 40, full 9999
* shadows: none; xs/sm = 1px spread at 12 % ink; md dy1 blur2 12 %; lg dy4 blur12 16 %;
  xl dy8 blur24 16 %; xxl dy12 blur32 20 %
* The embedded packs imitate real brands, so the rebuild ships its own preset colours with the
  same token names and scales.

## 6. Components, variants and toggles (studio-intro.png, studio-*.mp4 frames)
* A component has parameters (name + preview value, e.g. `name`, `price`) and variant axes.
* A variant axis has options (e.g. Chart Type: bar / line); a toggle is a two-option axis
  (Is Positive: false / true). One option per axis is marked "default".
* The canvas shows one dashed group per axis with every option side by side, other axes at
  their default; "Add variant" and "Add toggle" bars sit under the groups.
* "Currently Editing" picks the axis option that property edits apply to; edits on a default
  option change the base component.

## 7. Prompting
* Prompt placeholders: "Describe a new screen to add or click a frame to edit...",
  "Describe changes to <name>...", chips show the frame / node in context.
* Generation runs in the cloud with an account in the original. The rebuild generates with
  the person's own coding agents through their subscriptions (section 14), or an API key, or
  the offline templates chosen from the prompt's words.
* Prompt history is kept per design ("Browse recent edit prompts").

## 8. Rebuild-only choices (estimated)
* Undo history keeps 100 steps; edits made during one drag or typing burst count as one step.
* Designs are saved as JSON in the user's application-support folder.

## 9. Interface measured on a capture of the original
A real window of the original was captured (app/shots/original/start.png, evidence
ev_a8df07f5…). The rebuild's layout follows it:
* No title bar: the window buttons sit at the top of the 260 px left panel, then a sidebar
  toggle and a search button. Below: project switcher (logo, name, up/down chevron), a 3-icon
  tab bar (Frames, Components, Theme), "Frames (n)" with a collapse chevron and 30 px rows
  (selected row #E1E2E2 with a bin icon), then "Layers (n)" with 24 px indent per level;
  component instances are pink (#C26CA7, filled when selected) with a diamond icon.
* Canvas #F4F4F4 without grid; toolbar floating top-right: undo, redo, brightness, zoom box
  (70×32), model picker (62×32), black Share button (74×32), comments.
* Frame titles 13 px above each frame; the selected one is #4449C5 with export-image and
  regenerate icons and a 2 px #2B6DF9 outline; a selected instance is outlined pink.
* Prompt box 578×92, 24 px above the bottom: "+", phone/desktop toggle, context chips
  ("Ordonnances", "@med_item"), microphone, send. Minimap 157×115 at the bottom right.
* Right panel 270 px: icon + name header, grey section bands (#F4F4F4). For an instance:
  Edit / Detach, Layout → Dimensions W/H, Appearance → Visible (True/False) and Opacity
  slider + %, Style Dimensions (one control per variant axis), Parameters (one field each).
* The original opens straight into the last project; the rebuild does the same. Its first
  project is no longer a redraw: it is the person's real "MediConnect" project read out of the
  original (§10).
* Frame selected (capture shots/original/views/reopened3.png): header "# <name>", then
  **Frame Size** (a dropdown "<device> (W×H)", "Custom (440×1281)" for Dossier Patient),
  **Fill** (Type: Color; Background: swatch, token name, 100 %, ×) and **Export** (Export as
  PNG, Export Agent Prompt, a copy action, each with a one-line description). The selected
  frame gets 8 white square handles with a blue ring at its corners and side middles.
* Not visible in the capture, so kept from the earlier evidence: the component studio
  (studio-intro.png, bundled studio videos) and the theme editor (theme schema in the library).


## 10. The person's project, read from the original itself
The original runs a local script server (`designer_mcp` helper, tools `create_session` and
`call_design_script` with Lua modules frame, node, component, theme, capture…). With an editor
open on "MediConnect", read-only calls gave:
* `frame.list` → 7 frames: Connexion (x 0), Tableau de bord (470), Dossier Patient (940,
  440×1281), Consultation (1410), Ordonnances (1880), Calendrier (2350), Paramètres (2820), all
  y 0, 440×956 except Dossier Patient.
* `frame.implementation(id)` → each frame's full layout tree (DslDocument with editor ids),
  saved as data/screens/frame*.json. Paddings keep their per-side spacing tokens there
  (`topToken`/`leftToken`…), which `node.properties` loses.
* `component.node_query` / `component.get` → the 18 components (11 project ones, 7 standard
  std.*) with props, prop bindings (direct, visibility_when_present) and variant axes; saved
  in data/mediconnect.json with the theme (`theme.get`).
* `component.capture(key, {props})` → a 440-wide 1:1 picture of each component and variant
  (shots/original/components/*.png); `capture.frame` → each frame (shots/original/frames).

Project theme: spacing none 0, xs 2, sm 4, md 8, lg 12, xl 16, xxl 48, xxxl 64; radii none 0,
xs 2, sm 0, md 2, lg 4, xl 24, xxl 32, full 9999; Inter; text styles headline_large 32/700/1.1,
headline_medium 26/700/1.1, title_large 20/600/1.2, title_medium 16/600/1.2, title_small
14/500/1.43, body_large 16/400/1.4, body_medium 14/400/1.4, body_small 12/400/1.3, label_large
14/600/1.2, label_medium 12/600/1.2, label_small 10/700/1.1; colours as in the theme JSON
(primary #111827, accent #3B82F6, surface #F9FAFB, outline #94A3B8, error #EF4444…).
Explicit radii are drawn as given (a 4 px corner measures 4 px on the captures).

tools/convert_original.py turns these into data/mediconnect_design.json, which the rebuild
ships. Layout rules it applies (checked against the frame captures):
* `expanded` makes its child take the remaining main-axis space; `spacer` likewise.
* Rows take the full width unless `main_size: min`, and centre their children across unless
  told otherwise; columns start-align. A box takes the full width when something inside does.
* `grid` (columns 2, spacing 12) = square cells; a cell's content is centred vertically
  (Dossier Patient: cells 158 px, 170 px pitch on the capture).
* `$child` in a component is a slot: the instance's own children go there (Bottom Nav,
  Settings Group).
* Variant overrides add up: each one changes only what differs from the base (an outline +
  large + full-width button has the outline's border, the large size's padding and full
  width).
* Line chart with labels: y axis from 0 to 1.25 × the highest value, points 12 px in from each
  side, labels on a 22 px band under the plot, dots when `show_dots` (measured on the Dossier
  Patient capture).
* Standard components rebuilt from their templates plus the captures (1:1): button medium
  78×22 (padding 20/4, radius 2), small 72×19 (16/2.5), large 32 high (24/9, radius 4);
  variants primary / secondary / outline (1 px outline border, dark text) / ghost /
  destructive (error); text field: 12 px label 6 px above a 34 px box with a 1 px outline
  border, 16 px icon, hint in the hint colour; ghost = no border; nav item: 24 px icon over a
  10 px label, secondary text colour, primary text when selected; switch 52×32 (on: filled
  track, light thumb; off: surface track with a 2 px #79747E ring and a small grey thumb);
  checkbox 20×20 square; accordion rows 53 px with 16 px padding, open item on surface.
* Measured variant looks: med item and appointment card "urgent" turn the 4×32 bar from
  accent to error; date pill "active" is primary with on_primary texts; the date pill's box
  has 8 px padding (its read-back padding had lost its tokens).
* Avatars are drawn round whatever radius they carry (Dossier Patient capture).
* Design text uses Inter (SIL OFL 1.1, bundled in assets/fonts) at the nearest of its 400 /
  500 / 600 / 700 cuts, as the project's theme asks for google:Inter.
* Icons: Material icon names are drawn with the nearest symbol of the bundled fonts
  (an approximation: the shapes differ from Material's).


## 11. Dragging and selecting, as the original behaves
Watched on the running original with real mouse drags (captures in
shots/original/behaviour/, each change undone right after with its undo button):
* Hovering a frame outlines it (2 px #2B6DF9), turns its title blue with the picture and
  regenerate icons, and lights its row in the Frames list; hovering a row in the list lights
  the frame on the canvas (t1_before, f_mid2).
* Press-drag on empty canvas draws a selection rectangle (fill blue at ~7 %, 1 px #75A8F6
  border); the frames it touches light up and are selected on release (a_mid2, m_mid2). With
  several frames selected the right panel reads "N frames" with Frame Size, Alignment (left,
  centre, right, top, middle, bottom), Distribution (across, down, tidy) and Export; the prompt
  reads "Describe changes to apply to N frames..." and shows no chip (m_after).
* Nothing selected: header "Properties", a centred "No selection / Select a node to view
  properties", and no Layers list (a_after).
* Press-drag on a frame's title moves the frame (several if several are selected); its title
  sits on a #E0E0EE label while moving (b_mid2).
* The selected frame's 8 handles resize it; the handles hide while dragging (d_mid2).
* Press-drag on a layer inside a frame moves that layer: a small ghost (22×18, #C6DAF9 with a
  #6CA2F8 ring) follows the pointer, the box it would land in is tinted blue and outlined, and
  a 3 px blue line marks the slot between its children; nothing happens when it is released
  where no box takes it (c_mid2, c_mid3).
* In the Layers list a dragged row fades, a white label with its icon and name follows the
  pointer, a 2 px #4448C3 line marks the slot (at that depth) and its parent row is tinted
  #E7E7F5; over the middle of a box's row the layer drops inside it; the canvas outlines the
  target box (e_mid2, e_mid3). The list starts with the frame's body ("Scaffold"); the selected
  layer row is indigo (#4449C5) with white text.
* Frames-list rows and the Components list don't drag (f_mid2, g_mid3).
* Rebuild-only choices: space + drag or the middle button pans; a frame can't be resized below
  40 px; a layer only moves within its own frame.
* The keyboard test sent Cmd+Y on the Swiss French (QWERTZ) layout, which is redo; Cmd+Z works
  the same in both apps.


## 12. Camera glide between frames
Picking a frame in the Frames list, filmed on the original (60 fps screen recording,
Calendrier → Ordonnances, then the same pick in the rebuild):
* The camera **fits the picked frame to the screen** and glides there in **0.34 s** with an
  **ease-out cubic**, 1 − (1 − t)³: a quarter of the way after two frames, 87.5 % at half
  time, still at the end (best fit over 16 recorded frames: 4.7 px rms; the motion is visible
  for ≈ 0.32 s). The rebuild films at the same timing (≈ 0.30 s of motion).
* The fit leaves room for the floating chrome: zoom = (canvas height − 168 − 2·96) / frame
  height (168 = top bar 52 + prompt box with margin 116; 96 = fit padding), capped as in §3;
  the frame is centred in the whole canvas. Checked on three captures: 440×956 at 56 % in a
  900 px window, at 48 % in 816 px, 440×1281 at 38 % in 844 px.
* A new pick during a glide starts a fresh glide from where the camera is.
* The spring found in the code (sub_fff034 driven by sub_ffe968: stiffness 121, damping 22,
  dt 1/60 s first then ≤ 1/30 s, arrival 0.35 px & 2.5 px/s, zoom 0.001 & 0.006 /s) moves the
  camera when it follows the AI agent (sub_fff3f0 → sub_ffffd0); frame picks don't use it.
  The first rebuild used it for frame picks and was ≈ 2.5× slower than the original.
* Rebuild: zoom presets and buttons glide the same way; wheel, pinch, drag-pan and the
  minimap stop a glide at once; picture exports and a design's first view don't glide.


## 13. Side panels, pixel for pixel
Measured on 1:1 captures of the original window (1440 px wide) and of the rebuild in the same
state, compared row by row (shots/original/panels: o_* = original, m_* = rebuild).
* Fonts: the original's interface font is **Geist** (flutter_assets/assets/fonts) and its icons
  **Lucide** (packages/lucide_icons_flutter); both are bundled here (SIL OFL / ISC). Sizes found by
  matching ink widths: list rows Geist 400 11.6 px, list and section titles 500 11.5 px, labels
  400 11.5 px #464646, header title 500 13 px, descriptions 400 10.5 px on 15 px lines, project
  name 500 12.5 px; text #0B0B0E.
* Left panel 0..258, border #E9E9EA at x 259. Window buttons 12 px at x 28 / 48 / 68, y 24 (drawn
  by the panel; grey when the window is in the background). Sidebar / search icons x 104.5 /
  134.5. Project row centre y 62, mark 18 px at x 19, name at x 43, ⇕ after it. Line at y 88.
  Tab track y 97..123, x 6..253, #EFEFEF r 8, white 80 px cell, icons at x 47 / 129 / 211.
  "Frames (n)" centred y 151; rows 30 px from y 169, highlight 1 px inside (x 8..250, #E1E2E2,
  r 6), phone icon centre x 22, name x 35, bin x 235.5 (#B1B1B1). 16 px under the rows a
  #E6E7E7 line, then "Layers (n)" 10 px lower; only the layer rows scroll, and a layer picked
  on the canvas is scrolled to the middle. Layer rows: chevron centre 20 + 12·depth, icon 20 px
  after it, name 33 px after it; the frame's body heads the list ("Scaffold"); selected row
  #4449C5 with white text; instances #C26CA7. Layers (n) counts every node except Expanded
  wrappers (Connexion 38, Tableau de bord 49, Dossier Patient 66, Ordonnances 45,
  Calendrier 39), slot children included.
* Components tab: "Project" and "Standard" groups (26 px subheads, 10.5 px #8E8E93), sorted by
  name, repeated names numbered "(1)", "(2)".
* Right panel border at x 1170, content from x 1181 to 1429 (10 px in). Header 50 px: icon
  centre x +18.5, title x +31.5, panel toggle 27.5 px from the right; with nothing selected
  "Properties" (11.5 px) and a centred "No selection / Select a node to view properties".
* Section bands 34 px: #DBDBDC line, 32 px #F4F4F4, #DBDBDC line (the first under the header
  has no top line); title 10 px in; content 10 px under the band; frame sections end 10 px
  above the next band, layer sections 18 px.
* Fields 30 px, radius 8, on the panel colour: dropdowns border #E7E8E8 (frame panel) /
  #E1E2E2 (layer panel), text 11 px in, chevron 16 px from the right; label 14 px then 6 px.
  Export buttons 32 px #EFEFEF r 6 with a 2-line description 7 px in.
* Layer panel (Text, Row captures): Create Component (30 px, border #D7D8D8, 10 px under the
  header, band 11 px under it); Positioning (Align); Content (80 px text box); Layout
  (Dimensions with W / H boxes 121 px wide and a dark dot; Row/Column: Alignment 3×3 box and Gap;
  Options; Padding and Margin: slider (6 px #E1E2E2 track, 16 px knob with a 2 px #464646 ring)
  plus a 96 px box; Text: Clip); Typography (Style, Font, Font Size, Font Weight, Font Style,
  Line Height, Text Align, Max Lines, Overflow, Color, Decoration, Weight); Appearance (Visible,
  Opacity, Corner Radius); then Fill, Border and Shadow bands that open with "+".
* Result of the comparison (pixels differing by more than 24 levels): frame selected — left
  panel 3.2 %, right panel 3.8 %; text selected — right 2.3 %, left 3.7 %; components list
  4.5 %. Every row, band, field and icon sits within 1 px of the original; what differs is
  text and icon anti-aliasing (Flutter and egui rasterise differently) and the project mark
  (the person's own logo image is not copied).


## 14. AI generation with Claude Code and Codex
What the original does with its agent (design.create, frame.create_from_prompt, frame.edit,
node.edit, component.edit in its script API; the "Agent Session Idle" pill at the top left of
the canvas) is done here by the person's own agents, found and checked automatically:
* Detection (on start, every 2 minutes, and every 4 s for 3 minutes after "Connect"): the
  tools are looked for on PATH and in /opt/homebrew/bin, /usr/local/bin, ~/.local/bin,
  ~/.claude/local (an app opened from the Dock has no shell PATH). `claude auth status`
  (JSON: loggedIn, subscriptionType, shown as "Connected · Max") and `codex login status`
  ("Logged in using ChatGPT", shown as "Connected · ChatGPT"). Nothing else is read and no
  credential is kept.
* Models: Claude Code: Default, Opus 5.5, Sonnet 5.5, Haiku 5.5, Fable 5.2. Codex: the list
  `codex debug models` gives (visibility "list"). The choice is kept in the settings.
* Automatic = Claude Code if connected, else Codex, else the API key, else offline templates;
  each can also be chosen alone. "Connect" opens Terminal on `claude auth login` or
  `codex login` (sign-in in the browser); the new connection is picked up by itself.
* A request runs the agent without tools in an empty scratch folder: Claude Code in print
  mode with JSON output, no tools, no MCP servers, no saved session, no user settings and the
  design rules as system prompt (request on stdin); Codex with `exec`, read-only sandbox,
  ephemeral session, its last message written to a file. 10-minute limit; "Stop" ends it.
* What is asked: nothing selected: new screen(s); a frame: the whole screen changed; several
  frames: each in turn; a layer: only that layer; in the studio: the component or its layer;
  the home prompt: a new app with its colours and 3 screens; the frame title's refresh icon:
  the frame generated again. Every request carries the design's colour tokens, text styles and
  shared components (name, parameters, variants) so the agent reuses them; replies are JSON,
  filled with each kind's defaults; component references by name become instances.
* Measured live on this computer: Claude Code (Sonnet 5.5) made a "Profil du médecin" screen
  reusing Section Header, Date Pill and Stat Mini in about 90 s; Codex (default model) changed
  a button's icon in about 20 s. Material icon names are drawn with the matching Lucide icon
  (248 names mapped).
* Placement: the picker sits in the prompt box at the bottom ("Claude · Sonnet 5.5") and
  the same menu opens from the top-bar picker. The side panels carry no agent rows (the
  original's left panel has none either).


## 15. Making a page: the skeleton, as the original does it
Filmed on the original at 60 fps (one screen asked from the prompt box with nothing
selected; the test page and the component it made were deleted afterwards with the
original's own frame.delete / component.delete), then measured pixel by pixel:
* At once a frame named "New Screen <n>" (one past the highest n already used; the
  original's was "New Screen 2" after the person's "New Screen 1") takes the next place on
  the right (x = right edge + 30) and appears in the Frames list. The camera does not move
  when that place is on screen; when it is not, the rebuild slides it into view at the same
  zoom (fits it when it is too big).
* Its card fades in (0.36 s, linear) while growing from 90 % to 100 % around its centre
  (0.4 s, decelerating: the card edge travelled 31, 29, 26, 24 ... 1, 0 px at 1/60 s).
* Skeleton (frame units, 440 x 956 frame at 73 %): card #FCFCFC; the screen's name in grey
  at (16, 18); a header bar 42 high at y 52; a picture block 178 high at y 120; two text
  lines 16 high at y 316 and 340 (the second 49 % as long); two buttons 46 high side by side
  (12 apart) at y 380; a bar 44 high 35 above the bottom. Blocks #E3E3E3 with 8 corners.
* The blocks breathe: full grey until 0.7 s, then to 30 % and back, 1.5 s each way, eased
  (measured grey 236 -> 246 -> 236 at 8.85 s, 10.45 s, 11.9 s; dark plateau 0.25 s).
* When the reply arrives the skeleton is replaced by the screen in one frame (no fade), it
  keeps its "New Screen <n>" name, and neither the selection nor the camera changes.
* A new design (home prompt) shows three skeletons; the reply names its screens. Stopped or
  failed requests take their skeletons away. A frame or layer being changed shows a
  breathing white veil and a dark "Regenerating..." label with a spinner (queued ones
  "Waiting..."); the original has a RegeneratingOverlay but it was not filmed (estimated).
* Skeleton frames are not saved as screens: a design reopened after a crash mid-generation
  drops them.

## 16. One design system for every page
The original's generated page (46 layers) was built from the project's own pieces: 19
component instances (Stat Mini x3, Section Header x2, Date Pill x5, Schedule Slot x8 - a
component it created for the repeated slot - and the standard Button) and colour tokens
("background"). The rebuild does the same in two steps:
* What the agent is told: a style guide built from the design itself - colour tokens only,
  text styles only, the spacing scale (theme scale plus the values the screens use at least
  twice), the corner scale and the corners the screens use most, shadows only if the screens
  have them - and two of the design's own screens (those with the most shared components) as
  references to copy: same header, section titles, cards, rows, bottom navigation.
* What is done to the reply before it is shown: every colour becomes a token (hex -> nearest
  token, everyday tokens first on ties; names like "muted" -> secondary_text), every gap,
  padding and margin snaps to the spacing scale, every corner to the corner scale, shadows
  go when the design has none, every font size becomes the nearest text style, and loose
  buttons, text fields, switches and checkboxes become the design's shared Button
  (primary / secondary / outline / ghost / destructive, full width kept), TextField, Switch
  and Checkbox. The offline templates go through the same step.
* So a page changed or added later still follows the theme: changing a token or a text
  style in the Theme tab changes every page at once.


## 17. Themes: the original's presets, fonts and Theme tab
Read from the original on 2026-11-19 (captures shots/original/theme, its script API
theme.get()). The person's MediConnect in the original now has a forest-green theme
(primary #228B22 on cream #FEFEF8, Source Sans 3 / Cabin / JetBrains Mono); the rebuild's
bundled copy takes exactly that theme, and a saved MediConnect still on one of the rebuild's
old stand-in presets (Slate, Fern...) is moved to it once.
* A theme = three fonts (primary, secondary, mono), 34 colour tokens for light and for dark,
  15 text styles (font role, size, weight, line height), spacing none..xxxl, radii
  none..full, the Corner Radius slider value (radius_scale), 7 shadow tokens (colour
  #RRGGBBAA, dx, dy, blur, spread). Old saves get "Sans" -> Inter, "Serif" -> Lora,
  "Mono" -> JetBrains Mono, "Rounded" -> Quicksand.
* Preset Themes (15): Bold & Vibrant, Soft & Organic, Sharp & Professional, Playful & Chunky,
  Luxe & Editorial, Retro & Nostalgic, Clean & Technical, Warm & Cozy, Futuristic &
  Immersive, Scandinavian & Functional, Brutalist & Raw, Pastel & Dreamy, Industrial &
  Utilitarian, Art Deco & Elegant, Nature & Grounded. Each was picked in a temporary
  design in the original and read whole with theme.get() (data/theme_presets.json); the
  temporary design was deleted afterwards ("Project Deleted"). The list shows "Generated
  Theme" first (the theme the design was made with; picking it brings it back), then the
  presets with their primary and secondary colours as two dots and a check on the current
  one; the field says "Custom" once a value is edited.
* Fonts: the original downloads Google fonts at run time (google_fonts, cached in its
  Application Support folder). The rebuild does the same through Google Fonts' public CSS
  service (weights 400/500/600/700, else 400), keeps them in its data folder's fonts/, and
  draws every text with its style's font; until a font is there, and offline, Inter is used.
  The font menu: a "Search fonts..." box, Inter, Roboto, Open Sans, Lato, Poppins,
  Montserrat, Noto Sans, Source Sans 3, Merriweather, Work Sans, Sora, JetBrains Mono, Geist,
  then the 1,709 families the original offers, each written in its own font once on this
  computer (the first 13 are fetched when the menu opens).
* Sliders, measured by clicking each at 0, 1/8 ... 1 and reading theme.get():
  Spacing: every step = base (0, 4, 8, 16, 24, 32, 48, 64) x 4 x value, rounded; the
  position is md / 64. Corner Radius: base (0, 2, 4, 8, 12, 16, 24) x 4 x value, "full"
  9999 stays. Text Size: multiplier 0.5 + 1.5 x value (0.5x .. 2.0x), every size rescaled.
  Words (fifths of the track): Compact, Tight, Default, Relaxed, Spacious; Sharp, Subtle,
  Default, Rounded, Pill; the text slider shows "1.0x".
* Look (pixels of the captures): sections divided by #E1E2E2 lines; titles Geist 500 11.5
  #0B0B0E with a grey count "(15)" #9A9A9A and a #A1A1A1 chevron at x 243; the first title
  at y 150, the others 25 px under their line, a closed section 49 px tall. Fields 30 px,
  #E7E8E8 border, radius 8, 38 px apart, from x 95 (labels #464646 at x 10, cut with "...");
  colour fields: 16 px swatch (solid half + checkered half when see-through), #RRGGBB, the
  opacity % in #AEAEAE; groups Brand 12, Surfaces & Content 12, Status 8, Utility 2; a click
  opens a picker (saturation square, hue bar, opacity bar, hex row). Sliders: 6 px #E1E2E2
  track filled #464646, 15 px knob; the word in Geist Mono on a #F4F4F4 chip at the right.
  Constants open in place: Spacing / Radii as label + number rows; Typography as rows
  "> name ... 113px" opening font (primary/secondary/mono), size, weight ("400 - Regular"),
  height; Shadows as rows with a small white square wearing the shadow, opening colour,
  dx, dy, blur, spread. Colors says "(Dark)" and edits the dark set when the design is dark.
* The field borders, separators and rows fall on the same pixels as the original's at
  1440 x 900 (column scans of both captures), within 1 px for text.


## 18. Home, Style Explorer and apps made side by side
Filmed on the original on 2026-11-19 with one "Explore Styles" generation the person allowed
(the design it created, "YogaBook", was deleted afterwards from the home list).
* Home (captures t0_start, x0_home): a 288 px sidebar (window buttons, the app's name, New
  Design, Search with its shortcut keys, Integrations, My Designs with how long ago each was
  changed: "1m", "28m", "8/13"; hovering a row shows its trash, then a red "Delete" to
  confirm) and, centred, a 338 x 24 switch "Explore Styles" | "Instant Generation" (white
  half on #EFEFEF), a 750 x 114 prompt box (#F5F5F5, radius 14, "What kind of app do you want
  to design today?", "+", phone / desktop, send) and suggestion chips in a monospace font.
  The rebuild uses its own name and suggestions (no brand names); Integrations opens the AI
  connections; the bottom row has settings and the light / dark interface.
* Explore Styles (the default) opens the Style Explorer at once: a sidebar ("Style Explorer",
  "Browse and refine style directions...", "N variants across M generations", six numbered
  tips, the groups "Original styles" with their count) and eight skeleton phone cards
  (300 x 655, 33 px apart; three skeleton layouts) that fill as the proposals arrive. The
  original's eight came in about 20 s; each was the app's main screen in a different style
  (three of its preset themes and five named styles such as "De Stijl" or "Munich 1972"),
  saved as frames named after the style.
* Hovering a proposal shows a frosted strip at the top with the style's name and a refresh
  icon (Regenerate), and a frosted panel at the bottom with More Like This (a new group of
  nearby variations), Remix Colors (the palette shifts at once), Prompt for Changes and a
  black "Use This Style" button.
* The rebuild: 16 style directions written for it, each on one of the 15 preset themes;
  eight per generation, four for More Like This. Use This Style makes a design with that
  theme and that screen as "Home", then plans the app and makes its other screens.
* Instant Generation and Use This Style: skeletons appear at once (4, or 3 beside the chosen
  screen); a short plan names the app, picks its preset theme (when none is chosen), its tab
  bar and 4 to 6 screens with a one-line brief; the skeletons are renamed / added / taken
  away to match, then every screen is asked for at the same time and fills its skeleton when
  it is ready (the agent pill says "N Active Agents", as the original's "1 Active Agent").
  Up to eight requests run side by side; each reply goes into its own design even if the
  person opened another one meanwhile.
* Speed, measured on this computer for one proposal-sized screen: Claude Code (Haiku 5.5)
  about 55 to 66 s, of which 47 to 60 s of thinking (11 000 to 15 000 thinking tokens even at
  low effort or with thinking settings off), Sonnet 5.5 at low effort about 50 s, Codex at
  low effort about 21 s. Quick work (proposals, plans, pages) therefore runs at low effort
  and, in Automatic mode, on Codex when it is connected; a chosen agent is kept. Live runs in
  the rebuild with Codex: eight proposals in about 33 s; Use This Style to a 6-screen app in
  about 45 s (plan about 12 s, then five screens side by side).
* Replies are read leniently: scale tokens ("md", "lg") and "full" for sizes and corners,
  "16px", whole numbers written as 2.0, [vertical, horizontal] paddings; a missing comma, a
  trailing comma or a reply cut short is mended (the complete part is kept).

### What the AI is told
The original's own generation prompts run on its servers; what its app carries are
component usage notes, layout notes and style packs. The rebuild's instructions (prompts.rs)
are its own, one per task: a screen, an app plan, a style proposal, a change to a layer. All
share the node format and these rules: a Container holds one child and several children go
in a Row / Column / Stack / Wrap; the root is a full-size Column on "background" with room for
the status bar; header, scrolling body, then the bottom navigation, identical on every tab
with only the selected item moving; charts, pictures and lists always bounded; switches at
the right end of full-width rows; touch targets of at least 44 px; theme colour tokens and
text styles only, the theme's spacing scale; one focal point and one primary action per
screen; realistic short content in the request's language, no brands; reuse the design's
shared components; 25 to 60 nodes (30 to 45 for a proposal); JSON minified on one line.


## 19. Free photos (Pixabay)
The original's proposals show real photos from Pixabay, a free stock-photo library. The
rebuild does the same with the person's own free key (Settings > "Free photos (Pixabay)";
it is kept in the settings file on this computer, never in the project).
* What is searched: an Image layer's name, without words such as "image", "photo", "hero"
  (a plain "Image" stays a placeholder); the AI is asked to name each picture in 2 to 5
  English words; French words are searched as French. Only those words go to Pixabay.
* Which photo: the first hit for the layer's shape (horizontal when wider than 1.2, vertical
  when narrower than 0.83, else any), safe search on; drawn "cover" (cropped around its
  centre) inside the layer's corners.
* Pixabay's rules kept: a search is reused for 24 h (data folder images/search-*.json, with
  only the photo's id and address), photos are downloaded once and kept (images/px-<id>.jpg)
  instead of being loaded from Pixabay each time, at most 4 downloads at a time, and
  "Photos: Pixabay" is written at the bottom of the canvas and of the Style Explorer
  whenever one of its photos is shown.
* Without a key, offline, or when nothing matches, the grey picture placeholder stays. A
  refused key is said once ("Pixabay refused the key in Settings...") and no more searches
  are made until the key changes; photos already on this computer are still shown.
* A new key is checked at once with one small search; under the field the Settings window
  says "Not set", "Checking the key with Pixabay…", "Working: Pixabay accepted the key" or
  "Refused by Pixabay: check the key", with a link to get a free key. Words that say where
  a picture sits ("main", "banner", "header", "card"...) are left out of searches.
* Checked: the key first given was refused by Pixabay ("Invalid API key"; its second part
  has 24 characters where Pixabay's have 25), so the refusal path was checked live and the
  drawing of a stored photo with a local test picture; a search with a valid key is
  unverified until the person's key is set.


## 20. Pictures attached on the home page
In the original, the home prompt's "+" opens a small menu above it (180 px, white, shadow)
with "Attach image" and "Slides"; "Attach image" opens the system's file window for pictures
(captures z1_plus, z2_open; it was cancelled, nothing was sent).
* The rebuild's "+" menu: "Attach image" (the system file window, titled "Attach image",
  pictures only, several at once) and "Blank design". Pictures can also be dropped on the
  page (the box's border turns to the accent colour: "Drop pictures to attach them").
  "Slides" is not reproduced.
* Up to six PNG, JPEG, GIF or WebP pictures (what the AI services read); others are refused
  with a message. Each is copied into the data folder's attachments/ and shown as a 52 px
  thumbnail in the prompt box (which grows by 64 px), with a × to take it away.
* They go with what the prompt starts: the eight style proposals, the app's plan and every
  page. Codex gets them attached (--image=<file>); Claude Code gets copies in its scratch
  folder and only the Read tool to open them (copies removed afterwards); an API key sends
  them as base64 image blocks. The AI is told to follow their look, layout and content,
  colours still from the theme's tokens. Checked live: Codex and Claude both described a
  test picture correctly.


## 21. Deleting a project
As in the original (§18): hovering a row of My Designs shows its trash in place of the time;
a click turns it into a red "Delete" (76 x 24, #FBE4E1, text #D04530) and a second click
deletes the project, with the "Project Deleted" message.
* The trash stays while the pointer is anywhere on the row, the trash included (it used to
  vanish under the pointer, so the click opened the project instead: the person's report).
* A click elsewhere or Escape takes the red "Delete" back. Right-clicking a row offers Open
  and "Delete project...". The project menu in the editor has "Delete Project...", which goes
  to the start page with that project's red "Delete" waiting.
* The bundled MediConnect project is put in once only (the settings remember it): deleted,
  it no longer comes back at the next start. With every project deleted the app opens on the
  start page. Checked live on the test copy (delete, restart, Escape, editor menu).
