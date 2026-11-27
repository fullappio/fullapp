# module/build/src/action/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 106 — `pub fn scroll_targets(project: &Project) -> std::collections::HashSet<String> {`

```text
Widgets a Scroll To action moves: they get a scroll controller in the export
(scrollActionHostTargeting 0x408c70).
```

## ligne 112 — `pub fn action_inputs(n: &Node, trigger: Trigger) -> Vec<(&'static str, &'static str, &'static str)> {`

```text
The action inputs a trigger offers (ActionInputsFrontendModule.hierarchyItems 0x11ef2a0;
labels from displayName 0x111d8dc, Dart names from generateBaseVariableCode 0x110a230):
group, label and the name the generated callback uses.
```

## ligne 133 — `pub fn action_input_errors(n: &Node) -> Vec<&'static str> {`

```text
ActionInputsModule.baseVariableErrorMessage (0x23f1868) for the inputs a widget's actions use.
```

## ligne 161 — `pub fn supports_item_branch(n: &Node) -> bool {`

```text
scrollTargetSupportsItemBranch (0x4094d0): a ListView with generated children that is
neither paginated (infinite scroll) nor reorderable.
```

## ligne 170 — `pub fn uses_positioned_list(project: &Project, n: &Node) -> bool {`

```text
nodeUsesPositionedList (0x408994): the list's scroll branch (0x4089dc) is "item", which a
Scroll To Index target that supports it always gets. Such a list is a ScrollablePositionedList.
```

## ligne 177 — `index_scroll_targets(project).contains(&id)`

```text
scrollBranch (0x4089dc): Scroll To Index first; else a binding on the visible items, unless
a Scroll To, Start at End or a binding on the scroll offset needs pixel scrolling.
```

## ligne 183 — `fn needs_pixel_scrolling(project: &Project, n: &Node) -> bool {`

```text
A list scrolled by pixels (scrollBranch 0x4089dc): a Scroll To target, Start at End, or a
binding on its scroll offset (nodeReadsPixelScrollState 0x3f0fcc).
```

## ligne 191 — `pub fn can_scroll_to_index(project: &Project, n: &Node) -> bool {`

```text
_supportsScrollToIndex (0xbfd8e4): the lists a Scroll To Index action may pick, those whose
scroll branch isn't "pixel" (a Scroll To target or Start at End, scrollBranch 0x4089dc).
```

## ligne 198 — `pub fn index_scroll_host(project: &Project, list: u64) -> Option<String> {`

```text
What holds a Scroll To Index action on this list (scrollActionHostTargeting 0x408c70): the
widget's name, or the page's for an On Page Load action. Start at End is then locked
(_startAtEndLockedTooltip 0xd64e7c).
```

## ligne 232 — `pub fn scroll_to_index_error(c: &ActionCall, project: &Project, owner: &Node) -> Option<&'static str> {`

```text
ScrollToIndexActionCodeGen errors (0x11cc2bc), in the original's order. `owner` is the page
or component holding the action: the list must be in it (haveSameContainingClass).
```

## ligne 262 — `pub fn shader_animation_targets(project: &Project) -> std::collections::HashSet<String> {`

```text
The shaders some Shader Animation action starts, stops or resets (shaderAnimationActionsByTarget
0x4711b4).
```

## ligne 319 — `pub const TRANSITION_DEFAULT: &str = "Fade";`

```text
TransitionInfo defaults (template at 0x3f05a2d): `transitionType = PageTransitionType.fade`,
`duration = const Duration(milliseconds: 300)`.
```

## ligne 324 — `pub fn api_succeeded(status: i32) -> bool {`

```text
ApiCallResponse.succeeded (template at 0x3ed2758): `statusCode >= 200 && statusCode < 300`.
```

## ligne 365 — `"Custom Class Actions",`

```text
getBaseActionHierarchy 0x2313478: a group of its own.
```

## ligne 387 — `a("clear_query_cache", "Clear Query Cache", "Backend/Database", "⟲", &[p("query", "Query Name", P::Text, ""), …`

```text
ClearQueryCacheActionClass 0x244b12c; generator _createClearQueryCacheActionCode 0x1141860.
```

## ligne 390 — `a("cloud_function_call", "Cloud Function", "Backend/Database", "☁", &[p("name", "Cloud Function Name", P::Text…`

```text
CustomCloudFunctionCallActionClass 0x244c9a4, SupabaseEdgeFunctionCallActionClass 0x2454ddc,
SupabaseRpcCallActionClass 0x24551c4 (crate::action::online): the function, its arguments as `arg:<name>`. Their
labels are the original's action summaries ("Cloud Function", "Edge Function", "Supabase RPC"). The outputs are
the bases the original's Add Action closure names a new action with (new_output_name); a call left without one
is exported under this name.
```

## ligne 398 — `a("cancel_streaming_response", "Cancel Streaming Response Subscription", "Backend/Database", "⨯", &[p("key", "…`

```text
CancelStreamingResponseSubscriptionActionClass 0x244ad50 ("Stream Subscription Key").
```

## ligne 447 — `a("scroll_to", "Scroll To", "Widgets", "↕", &[`

```text
ScrollToPercentageClass (scrollToPercentageProperties 0xc26128): the scrollable to move,
"Offset Type", "Scroll To (0-1)" or "Scroll To (px)", "Pixel offset", "Duration (ms)", "Curve".
```

## ligne 457 — `a("scroll_to_index", "Scroll To Index", "Widgets", "↧", &[`

```text
ScrollToIndexClass (0xc24720, properties 0xc24770): "Index", "Alignment" (Unset,
FF_SCROLL_ALIGN_START, FF_SCROLL_ALIGN_CENTER), "Animate", "Duration (ms)", "Curve".
A new action (FFScrollToIndex factory 0x11e12c0): index 0, alignment START, animate on,
250 ms.
```

## ligne 470 — `a("data_table", "Data Table", "Widgets", "▤", &[`

```text
DataTableActionClass: "Action Type" (Control Page, Update Sorting, Update Rows Per Page;
actionSummary 0x23c5908), "Page Update Type" with "Row Index" (0xc0e334), "Column Index" and
"Is Ascending" (0xc0e0d0), "Rows Per Page" (0xc0df3c). A new action is Control Page / Next
(initializeAction 0x11df9d8); sorting starts at column 0, ascending (0xc0e7f8).
```

## ligne 488 — `a("shader_animation", "Shader Animation", "Widgets", "✦", &[p("widget", "Choose Shader Widget", P::Widget(&[Ki…`

```text
FFShaderAnimationAction (shaderAnimationProperties 0xbf8df0); the type labels are the
enum's names (START / STOP / RESET_SHADER_ANIMATION) in words.
```

## ligne 510 — `a("add_local_app_event_handler", "Add Local App Event Handler", "Utilities", "⚡", &[p("event", "Event name", P…`

```text
AddLocalAppEventHandlerActionClass 0x2448bd4 / CancelLocalAppEventHandlerActionClass 0x244ac04.
```

## ligne 513 — `a("call_number", "Call Number", "Utilities", "📞", &[p("number", "Phone number", P::Text, "")], None),`

```text
Labels from the original's action classes (flutter_webapp/src/actions/actions/*,
hierarchyItemsInternal): CallNumber 0x244aaf0, SendEmail 0x24533b8, SendSMS 0x24534c4,
DatePicker 0x244e398, StartPeriodic 0x2454578, StopPeriodic 0x2454918,
BarcodeScanner 0x244a548, BiometricVerification 0x244a62c, PlaySound 0x24513f8,
StopSound 0x2454a4c, ClearSignature 0x244b28c, UploadSignature 0x2456614.
```

## ligne 534 — `a("upload_signature", "Upload Signature", "Media", "✍", &[p("widget", "Signature to Upload", P::Widget(&[Kind:…`

```text
UploadSignatureActionClass: "Signature to Upload", "Crop Exported Image". A new action leaves it off: its
initializeAction (0x11e2fc8, 0x50 bytes like the 52 others that only create the empty message) and
FFUploadSignature (no factory with defaults, unlike FFScrollToIndex 0x11e12c0) set no value.
```

## ligne 538 — `a("delete_data", "Delete Data", "Media", "🗑", &[p("destination", "Destination", P::Choice(crate::action::onlin…`

```text
DeleteDataActionClass 0x244e614: the storage the file is in and its URL.
```

## ligne 549 — `a("generate_current_page_link", "Generate Current Page Link", "Share", "🔗", &[`

```text
GenerateCurrentPageLinkActionClass 0x244fc5c: "Generate Short Link" (FlutterFlow Dynamic Links), its Link Preview
Properties, iOS Settings and Campaign (optional); off, the app's ordinary deep link to the page.
```

## ligne 563 — `a("group_chat", "Group Chat Action", "Widgets", "💬", &[`

```text
ChatActionActionClass 0x244b020: "Chat Action Type", "Select User" (Single or Multiple Users), "Chat Document
Variable" (to add or remove members); a new group chat is the output.
```

## ligne 599 — `a("class_call_method", "Call Method", "Custom Class Actions", "ƒ", &[], Some("")),`

```text
CustomInterfaceMethodCallActionClass.hierarchyItemsInternal 0x244c680; settings in
custom_classes::editor_ui (0x204f5d8).
```

## ligne 611 — `pub const RANDOM_CHARS: &str = "abcdefghijklmnopqrstuvwxyz1234567890";`

```text
generateRandomAlphaNumericString's characters (pool 0x79b8).
```

## ligne 662 — `const NUMBERED_OUTPUTS: &[&str] = &["stripe_payment", "braintree", "razorpay", "admob"];`

```text
The actions whose output getActionOutputVariableName (0x11dd390) numbers, and the name of AdMob's (it has no
output setting here).
```

## ligne 672 — `pub fn numbered_outputs(list: &[Action]) -> std::collections::HashMap<usize, String> {`

```text
getActionOutputVariableName (0x11dd390) over a flow: a Stripe, Braintree, Razorpay or AdMob action alone of its
class keeps its output name; with others, each is `"$base${rank + 1}"` (trimmed), its rank among them in the flow.
Keyed by the call's address while the flow is exported (crate::export::codegen::Gen::output_names).
```

## ligne 898 — `"navigate_to" if project.page(c.get("page").parse().unwrap_or(0)).is_none() => v.push("Navigate action for {ow…`

```text
FlutterFlow 7.2.41 (pp+0xdafa0, seen with a deleted page: shots/chasse-bugs/ff/C6-5): the same message
whether the page was deleted or never chosen (it clears a deleted page's action).
```

## ligne 907 — `"data_table" if !project.roots().into_iter()`

```text
dataTableActionErrors 0x11b99a0, in the original's order.
```

## ligne 917 — `"clear_query_cache" if query_cache_id(project, c.get("query")).is_none() => v.push("Clear query cache action c…`

```text
_clearQueryCacheErrors 0x11b59d4.
```

## ligne 919 — `"clear_signatures" if c.get("widget").trim().is_empty() => v.push("{owner} has a Clear Signatures action but n…`

```text
ClearSignatureActionCodeGen.projectErrorsInternal 0x11b5ccc.
"{owner}" is replaced by the page or component name where the issue is listed.
```

## ligne 943 — `Action::Conditional { condition, else_ifs, then, otherwise } => {`

```text
FlutterFlow's two errors of a Conditional Action (7.2.41, pp+0x99d70 and the one after it; seen:
shots/chasse-bugs/ff/C3-2, C3-3): a check left unset, and no action in either branch.
```

## ligne 1303 — `"call_number" | "send_email" | "send_sms" => pv.snack = Some((format!("{label} doesn't work in Run Mode."), ti…`

```text
createCallNumberCode 0x1140844 / createSendEmailCode 0x115a850 / createSendSMSCode
0x115ac88: outside a mobile build these actions only show this snack bar.
```

## ligne 1779 — `"shader_animation" if c.get("widget").is_empty() => vec![],`

```text
createShaderAnimationActionCode (0x113b7dc): the shader's running flag; Reset turns it
off, then on again after the next frame.
```

## ligne 1888 — `"scroll_to" => {`

```text
scrollToPercentageActionCode (0x1159d5c): animateTo on the target's controller.
```

## ligne 1914 — `"scroll_to_index" => {`

```text
scrollToIndexActionCode (0x1159960): jumpTo, or scrollTo when animated, on the list's
ItemScrollController once it is attached; Center aligns at 0.5, anything else at 0.0.
```

## ligne 1939 — `"data_table" => {`

```text
createDataTableActionCode (0x1146208): the table's controller pages, sorts or sets the
rows per page; nothing when the table is gone.
```

## ligne 2033 — `"clear_query_cache" => {`

```text
_createClearQueryCacheActionCode 0x1141860: nothing when no cached query has that name;
otherwise clear<Name>Cache() or clear<Name>CacheKey(<key>). The rebuild keeps one
cache map, so it clears the entries of that query (and key).
```

## ligne 2042 — `"trigger_app_event" => {`

```text
triggerAppEventCode 0x11629a8: nothing when the event does not exist; otherwise
AppEventService.instance.triggerAppEvent(<Event>(data:, timestamp:, waitForCompletion:)).
```

## ligne 2056 — `"add_local_app_event_handler" => {`

```text
addLocalAppEventHandlerCode 0x1134ec0: subscription to localEventsStream filtered by type.
```

## ligne 2068 — `"cancel_local_app_event_handler" => vec![format!("_eventSubscriptions['{}']?.cancel();", crate::export::codege…`

```text
cancelLocalAppEventHandlerCode 0x1140a74: <subscription>?.cancel();
```

## ligne 2070 — `"start_periodic_action" => {`

```text
createPeriodicActionCode 0x115d9e4: InstantTimer.periodic(duration, callback, startImmediately).
```

## ligne 2082 — `"stop_periodic_action" => vec![format!("{periodic_timers}['{}']?.cancel();", ident(c.get("name")), periodic_ti…`

```text
createStopPeriodicActionCode 0x115e0e0: <timer>?.cancel();
```

## ligne 2084 — `"scan_barcode" => {`

```text
createBarcodeScanActionCode 0x113e08c.
```

## ligne 2089 — `"biometric_verification" => {`

```text
createBiometricVerificationActionCode 0x113e26c.
```

## ligne 2103 — `"play_sound" => {`

```text
createPlaySoundActionCode 0x115587c (just_audio, player "soundPlayer"; a named one is its own player, which
Stop Sound names).
```

## ligne 2121 — `"stop_sound" => vec![format!("{}?.stop();", sound_player(c.get("name")))],`

```text
StopSoundActionCodeGen::generateCode 0x115e2cc: <player>?.stop();
```

## ligne 2133 — `"clear_signatures" => vec![format!("safeSetState(() {{ _signatures['{}']?.clear(); }});", c.get("widget"))],`

```text
createClearSignatureCode 0x1141cc0: safeSetState(() { <signature>Controller?.clear(); });
```

## ligne 2367 — `index_lists: Vec<u64>,`

```text
The lists Scroll To Index may pick (_supportsScrollToIndex 0xbfd8e4).
```

## ligne 2429 — `const NODE_W: f32 = 235.0;`

```text
The cards of FlutterFlow 7.2.44's Action Flow Editor at 100 % (evidence/vocostar-panels-20261120/flutterflow/06b):
235 × 78, « Action 2 », the action's name, its target in orange.
```

## ligne 2580 — `let cr = egui::CornerRadius::same((8.0 * z).min(255.0) as u8);`

```text
FlutterFlow 7.2.44's card (06b): « Action 2 » or « Conditional Action 1 » small and grey, then the action's name
(or the condition, « creditcheck == true ») in bold, then its target in orange; ↑ ↓ ⋮ at the top right.
```

## ligne 2725 — `ed.zoom = 1.0;`

```text
At 100 %, the first action at the top (FlutterFlow 7.2.44 opens the flow so: 06b); wide flows scroll.
```

## ligne 2771 — `let z = cv.zoom;`

```text
The trigger's card, only while the flow is empty: FlutterFlow 7.2.44 starts with the first action (06b).
```

## ligne 3109 — `fn pick_categories() -> Vec<(&'static str, char, Vec<PickItem>)> {`

```text
The original's 13 action categories and their items, in its order (rubriques20261114/orig/
04-actions/18..80), each mapped to this app's catalog.
```

## ligne 3165 — `pub fn action_count(list: &[Action]) -> usize {`

```text
The original's inline "Define Action" panel (rubriques20261114/orig/04-actions): the
"Open Action Flow Editor" card, "+ Add Action", then the trigger, "Action 1" (✎, ⋮ Copy / Copy
AI Selector / Cut / Disable / Delete), the action dropdown with its categorized picker, and the
chosen action's settings. `triggers`: (trigger, label, available here). Returns the trigger to
open in the full Action Flow Editor.
The actions of a flow as the original counts them (« 5 actions »): every action, those inside conditions, loops and
branches too, not the conditions themselves.
```

## ligne 3181 — `fn trigger_cards(editor: &mut Editor, ui: &mut Ui, target: FlowTarget, triggers: &[(Trigger, &'static str, boo…`

```text
The Actions tab once the widget or page has actions, as FlutterFlow 7.2.44 shows it (the user's VocoStar,
evidence/vocostar-panels-20261120/flutterflow 02, 04b, 06, 07b): a card per trigger with its count of actions and a
⋮ menu, then « Add New Trigger » (the triggers not used yet); a widget whose actions are all its callbacks (a custom
widget's, 05b) shows « Open Action Flow Editor · 5 actions configured » and « Add Action ». The trigger to open in
the Action Flow Editor, or None while the tab has no action (the caller draws its empty state).
```

## ligne 3251 — `let sub = if count == 0 { "Multiple actions, conditions, and loops".to_string() } else if count == 1 { "1 acti…`

```text
"Open Action Flow Editor" and what it holds.
As FlutterFlow 7.2.44 draws it (crate::editor::property::page_tabs, 02-onglets-page/01: the card 56 high, the button 13 under it).
```

## ligne 3266 — `ui.add_space(10.0);`

```text
Spacing measured on orig/04-actions/18-open-navigation: trigger box 497..529, the action box
581..613, the search box 32 tall, menu rows every 32 px.
```

## ligne 3372 — `for (category, kind, list) in [("Firebase Cloud Function", "cloud_function_call", &functions), ("Supabase Edge…`

```text
Each cloud or edge function of the project (orig/04-actions/38, 40: empty without any).
```

## ligne 3554 — `let inputs: Vec<(String, String, String)> = match ed.target {`

```text
The trigger's action inputs (ActionInputsFrontendModule.hierarchyItems 0x11ef2a0).
```

## ligne 3761 — `let animate = c.params.get("animate").map(String::as_str).unwrap_or("true") == "true";`

```text
scrollToIndexProperties (0xc24770): Duration and Curve only while Animate is on,
and only the lists that support it as targets.
```

## ligne 3770 — `if d.id == "data_table" {`

```text
_dataTableActionProperties (0xc0de5c): only the chosen type's settings.
```

## ligne 4088 — `fn page_triggers_other_than_load_and_dispose_hold_no_actions() {`

```text
A page's On Phone Shake and On Shortcut Press keep no actions: they showed On Page Load's (VocoStar's
UserLibrary, evidence/vocostar-panels-20261120/pairs/02), and editing them replaced it.
```

## ligne 4366 — `let mut row = Node::new(Kind::Row);`

```text
Row / Column start and end spacing, Main Axis Size, TextField decoration, ChoiceChips
looks, the AppBar's heights and an Empty List Widget (captures of 13 November 2026).
```

## ligne 4409 — `let mut image = Node::new(Kind::Image);`

```text
The widgets captured on the test page ModulesTest, with their settings changed.
```

## ligne 4606 — `let mut table = Node::new(Kind::PaginatedDataTable);`

```text
A paginated data table for the Data Table action (FullDataTable, 0x464bc0).
```

## ligne 4608 — `let mut table_rows = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems"…`

```text
Its rows come from the indexItems list (data: <list>, PaginatedDataTableCodeGen 0x464bc0).
```

## ligne 4613 — `let mut table_values = Node::new(Kind::Text);`

```text
A text showing the table's rows per page and selected rows (stateVariables 0x490ffc).
```

## ligne 4622 — `project.app_state.push(crate::core::model::Variable::new("columnCount", crate::core::model::VarType::Integer, …`

```text
A table whose columns follow the columnCount App State value (areDataTableColumnsDynamic
0x3f7c00); its first header and cell show the Dynamic Column Index (0x464bc0).
```

## ligne 4638 — `let mut shader_wrapper = Node::new(Kind::ShaderWrapper);`

```text
Shader Wrapper and Shader Fill (material_palette, 0x473dfc / 0x46fee4): the default
Ripple over a text, a tappable preset with explicit timing, and the default fill.
```

## ligne 4651 — `tappable_shader.props.shader_mut().tap.duration_ms = Some(800.0);`

```text
Tap Animation (generateShaderTapConfigProp 0x471d68).
```

## ligne 4659 — `let frag = crate::repo::root().join("target/test-scratch/glow.frag");`

```text
Custom shaders from a project .frag file (0x473f74 / 0x46ffd8); the file is our own.
```

## ligne 4673 — `for style in [crate::editor::property::inspector::FocusBorderStyle::Unset, crate::editor::property::inspector:…`

```text
Buttons with a keyboard focus border, solid and dashed (FullFocusIndicator, 0x1fb460).
```

## ligne 4680 — `focused.inspector.focus_order = Some(1.0);`

```text
Focus order, traversal group and Exclude Focus (0x1faad4, 0x18b50c).
```

## ligne 4687 — `let mut focus_button = Node::new(Kind::Button);`

```text
A button with a focus border (ButtonCodeGen 0x41f93c).
```

## ligne 4692 — `let mut focus_rich = Node::new(Kind::RichText);`

```text
A Rich Text span with a focus border (WidgetSpan, 0x46e2b4).
```

## ligne 4699 — `let mut selectable = Node::new(Kind::Text);`

```text
A selectable text (SelectionArea, textCodeBuild 0x41c35c).
```

## ligne 4703 — `let mut animated = Node::new(Kind::Text);`

```text
A text whose style changes are animated (AnimatedDefaultTextStyle, 0x41ccc4).
```

## ligne 4707 — `let mut gradient_text = Node::new(Kind::Text);`

```text
Text gradients (GradientText, linear and radial) and auto size (AutoSizeText), 0x41c35c.
```

## ligne 4718 — `*auto_text.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);`

```text
Text Overflow Replacement (0x41d310).
```

## ligne 4721 — `let mut values_list = Node::new(Kind::ListView);`

```text
Texts bound to list values (ListViewCodeGen.stateVariables 0x4907fc): the visible items
of a generated list and the scroll offset and direction of the Start at End log list.
```

## ligne 4752 — `let grip = crate::core::model::Component { id: crate::core::model::new_id(), name: "DragGrip".into(), root: No…`

```text
Reorderable generated ListViews (ListViewCodeGen 0x45b400): the whole item dragged and
Start at End, then a component as the drag handle, each with an On Reorder action.
```

## ligne 4774 — `for trigger in [crate::core::model::Trigger::OnScrolledToEnd, crate::core::model::Trigger::OnScrolledToStart, …`

```text
On Scrolled To End / Start and On Scroll Direction Changed (_wrapInScrollNotificationListener 0x45d174).
```

## ligne 4851 — `for focused in [false, true] {`

```text
Password fields with the eye icon (0x47f494), one whose icon has a focus border (0x4805f8).
```

## ligne 4866 — `let mut radio = Node::new(Kind::RadioButton);`

```text
A Radio Button with a dashed focus border around the radio only (0x46ca64).
```

## ligne 4892 — `if d.id == "shader_animation" {`

```text
Reset: the flag goes off, then on after the next frame (0x113b7dc).
```

## ligne 4959 — `let target = project.pages[1].id;`

```text
A Navigate To goes to a page that exists (FlutterFlow can't generate one to no page: shots/chasse-bugs/ff/C6).
```

## ligne 4971 — `crate::core::project_setting::app::TEXT_SELECTION.set(&mut project, true);`

```text
Enable Text Selection: pages in SelectionArea, RichText registered with it (0x46df44).
```
