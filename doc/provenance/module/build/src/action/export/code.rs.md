# module/build/src/action/export/code.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 89 — `"algolia_search" => {`

```text
AlgoliaSearchActionCodeGen's errors (pool 0xd7cb8…0xd7d00).
```

## ligne 207 — `v.extend(crate::setting::integration::gemini_errors(p).into_iter().map(String::from));`

```text
The original 7.2.44 has no Gemini settings page: the keys are Dev Environments values (crate::setting::integration).
```

## ligne 237 — `"create_document" => {`

```text
The Firestore backend calls (pool 0x6b5b8…0x6b5e8): XRecord.collection.doc(), set(createXRecordData(…)),
getDocumentFromData; update(…) and delete() on the document's reference.
```

## ligne 302 — `"insert_row" | "update_row" | "delete_row" | "query_rows" => {`

```text
The Supabase row calls (pool 0x6b4a0…0x6b4d0): XTable().insert / update(data:, matchingRows:) /
delete(matchingRows:) / queryRows(queryFn:, limit:).
```

## ligne 333 — `"refresh_database_request" => {`

```text
The refresh of a widget's request (RefreshRequest, pool 0x6eac8…0x6eb48): its request starts again.
```

## ligne 345 — `"simple_search" if !c.get("fields").trim().is_empty() && (crate::core::bindings::bound(c.get("list")).is_some(…`

```text
createSimpleSearchCode (pool 0x6a718…0x6a7a8): TextSearch over the list's strings.
Documents (a query's, a collection's): each searched in the fields the action names, the documents kept.
```

## ligne 367 — `kind if AUTH.contains(&kind) => {`

```text
The authentication generator (pool 0x6f178…0x6f3d8): authManager calls, `if (user == null) { return; }`, then
the page to go to.
```

## ligne 433 — `"expand_image" => {`

```text
The Expand Image generator (pool 0x6b1a8…0x6b1e0): FlutterFlowExpandedImageView in a fading route.
```

## ligne 441 — `"map_launcher" => vec![format!("await launchMap(location: LatLng({}, {}), title: {},);", number(c, "latitude",…`

```text
The Launch Map generator (pool 0x6ad20…0x6ad78): launchMap(location:, title:).
```

## ligne 443 — `"tab_bar" => {`

```text
The Tab Bar generator (pool 0x6ac60…0x6acc8): the controller animates to the tab.
```

## ligne 449 — `"clear_text_fields" | "reset_form_fields" | "set_form_field" | "multiselect" => {`

```text
Clear Text Fields/Pin Codes, Set Form Field, Reset Form Fields (pool 0x6ba40…0x6baf0, 0x6ef58…0x6f0a0): the
value the page keeps, and the field's key so that it shows it.
```

## ligne 487 — `"color_picker" => {`

```text
The Color Picker generator (pool 0x6b948…0x6b9b8): showFFColorPicker with the theme's colours.
```

## ligne 492 — `"walkthrough" => {`

```text
Start Walkthrough (pool 0x69ce8…0x69d18): createPageWalkthrough, then show; Next and Skip on its controller.
```

## ligne 503 — `"google_map" => {`

```text
The Google Map generator (pool 0x6e778…0x6e788): the map's controller moves the camera.
```

## ligne 508 — `"update_text_scaling" => vec![format!("setTextScaleFactorSetting(context, {});", number(c, "factor", p, 1.0))]…`

```text
Update Text Scaling Factor (pool 0x6a370): setTextScaleFactorSetting.
```

## ligne 510 — `"update_app_badge_count" => vec![format!("if (isiOS) {{ FlutterAppBadger.updateBadgeCount({}); }}", crate::edi…`

```text
Update App Badge Count (pool 0x6a390…0x6a3a0): iOS only.
```

## ligne 512 — `"download_file" => {`

```text
Download File (pool 0x6af20…0x6af58): downloadFile(filename:, url:).
```

## ligne 519 — `"firebase_analytics" => {`

```text
Google Analytics Event (pool 0x6b170…0x6b180): logFirebaseEvent.
```

## ligne 529 — `"upload_save_media" => {`

```text
The Upload Data generator (pool 0x6a0b0…0x6a360): selectMedia(WithSourceBottomSheet), the upload of each file,
its messages; the uploaded URL kept for Clear Uploaded Data.
```

## ligne 567 — `"clear_uploaded_data" if !media_to_firebase(p) && !supabase(p) => vec![],`

```text
Clear Uploaded Data (pool 0x6ba00…0x6ba18): the uploads kept are forgotten.
```

## ligne 570 — `"start_audio_recording" => vec![g.names.apply("«audio_recorder» ??= AudioRecorder();"), g.names.apply("await s…`

```text
Start / Stop Audio Recording (pool 0x6a5c0…0x6a6c8): the recorder, then its file.
```

## ligne 576 — `"trigger_push_notification" => {`

```text
Trigger Push Notification (pool 0x6a3b0…0x6a3e0): triggerPushNotification, the users being every user.
```
