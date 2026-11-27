# module/build/src/import/flutterflow/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 643 — `const FF_ASSET_BUCKET: &str = "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/";`

```text
FlutterFlow keeps a project's uploaded files at storage.googleapis.com under this bucket, by
their path ("projects/<id>/assets/<key>/<name>"; checked: VocoStar's process.json, logoVocostar.png).
```

## ligne 762 — `fn describe_variable(&self, v: &Value) -> Option<String> {`

```text
A value as FlutterFlow's panel describes it (03b-…-generate-dynamic-children.png: « Sorted appMenu → List
Contains Item by Item in List → menu_index »): the variable's name (an app state field by its current name, the
item of a list « <list> item », « Item in List » inside a filter or a sort), then its operations: a field « →
name », a filter by its condition's last step, « Sorted … by <key> ».
```

## ligne 1135 — `fn asset(&self, path: &str) -> String {`

```text
An asset path of the original ("projects/<id>/assets/<key>/logo.png") as a file on this
computer when one of that name was found; web addresses stay as they are.
```

## ligne 1152 — `if let Some(at) = path.find("https://").or_else(|| path.find("http://")) { return self.asset(&path[at..]); }`

```text
A network picture's address as an old template kept it: a web address after the words of a search
(« 400x400?futuris» then « https://images.unsplash.com/… »), or the search alone of FlutterFlow's former
random pictures (« 500x500?paris cafe#4 »: source.unsplash.com/random/500x500?paris cafe#4). FlutterFlow
loads it from the network, never from the project's files.
```

## ligne 1437 — `let generator = text_of(var, "nodeKeyRef.key").and_then(|k| self.generator_name(&k)).unwrap_or_else(|| "item".…`

```text
As the original's builder labels it: "[appOnBoard item -> title]" (the generator's
name, then the field; VocoStar onboard00 capture, 2026-11-15).
```

## ligne 1673 — `let branches: Vec<&Value> = entry.get("children").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap…`

```text
The branch the canvas shows: the first whose visibility's mostRecentInputValue is
true (not its uiBuilderValue nor the ELSE's inputValue). Checked on VocoStar's 17
builders against the person's FlutterFlow captures: UserClone "Stop",
UserRecordAudio Reset/Generate, UserRecordVideo Stop, the PROCESSING cards and
onboard05's 1×1 container.
```

## ligne 1859 — `if at(v, "visibility.visibleValue").is_some() { p.spec.insert("conditional_visibility".into(), "1".into()); }`

```text
A visibility setting of any kind: the Widget Tree's eye (FlutterFlow 7.2.44, VocoStar captures 05 and 07).
```

## ligne 2042 — `*p.align_mut() = Align9 { x: -1, y: -1 };`

```text
No child alignment: Flutter's Container hands its own size to the child (top
left, stretched where the box is sized), as the original shows it (VocoStar
UserVocals capture: the chips row at the top of its box, 2026-11-15).
```

## ligne 2102 — `match ["pathValue.variable.uiBuilderValue.serializedValue", "pathValue.variable.defaultValue.serializedValue",…`

```text
A path from a variable: the original's builder draws nothing until it has one
(VocoStar onboard00 and UserClone captures, 2026-11-15).
Its UI Builder value is what the builder shows meanwhile (VocoStar CardVocalList).
Else the last picture typed before the binding (`mostRecentInputValue`), which FlutterFlow's builder
keeps showing (UpHomes' and Meal Planner's photos of a bound document).
```

## ligne 2183 — `let w = v.get("wrap").cloned().unwrap_or(Value::Null);`

```text
FFWrap (ff_protos, evidence/scaffold-deep/snapshot/text/classes.txt and objs.txt): spacingValue,
runSpacingValue, childAlignment and runAlignment (FFWrapAlignment), crossAxisAlignment
(FFWrapCrossAlignment), direction (FFAxis), verticalDirection, clipBehavior (FFClip).
```

## ligne 2277 — `p.spec.insert("view".into(), if initially { "Expanded" } else { "Collapsed" }.into());`

```text
The builder shows it as it starts (collapsed unless Initially Expanded), its header
at the start of the row (VocoStar SettingsSupport capture, 2026-11-15).
```

## ligne 2288 — `let side = |k: &str| num(&pv, &format!("margin.{k}Value.inputValue")).unwrap_or(0.0);`

```text
Its margin as written: "margin: {}" is none (a new PageView's 40 below is only
the palette default; VocoStar onboard00 measured 40 dp too short without this).
```

## ligne 2431 — `let project_id = archive.and_then(|a| a.file_stem()).map(|s| s.to_string_lossy().split("_yamls").next().unwrap…`

```text
Its Media: this project's uploaded files (another project's, used by reference, and fonts,
which the original lists apart, aren't), and the files of its Media Assets downloaded from
FlutterFlow into "<project id>_media" beside the archive (the archive doesn't name the ones
no widget uses: VocoStar's 001-003.mp4, valid.json, progressbar.json).
```

## ligne 2662 — `if let Some(c) = colour(&bar, "appBar.backgroundColorValue") { app_bar.fill = c; }`

```text
No height of its own: the 110 dp bar in calendar-0.png is the Pixel 9's 54 dp
safe area over the default 56 dp toolbar, not a "Large Header" height.
```

## ligne 3182 — `for (k, v) in [(&crate::core::project_setting::navbar::MARGIN, "0,0"), (&crate::core::project_setting::navbar:…`

```text
As the original's canvas draws it (VocoStar UserVocals capture, 2026-11-15): across the
whole width, 77 dp tall, corners of 8, the selected item inset by its item padding (10).
```
