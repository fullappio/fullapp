# module/build/src/action/online.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::export::codegen::{camel, dart_str, pascal, CodeFile};`

```text
The actions that call the project's own online services from the exported app (RESTE_A_FAIRE.md § 1, « Impossible
hors ligne »: the editor can't call them, the exported app does): Custom
Cloud Function Call, Supabase Edge Function Call and Supabase Rpc Call, Delete Data, the upload of Upload Signature,
streaming API responses (the API Call's "Streaming Response Actions") and Cancel Streaming Response Subscription,
Generate Current Page Link and Group Chat Action.

The editor can't reach these services offline (its preview simulates them), but the exported app calls the
project's Firebase or Supabase as FlutterFlow's code does. Their Dart is the original's generators', read in its
object pool, where each generator's pieces follow one another in the order it loads them
(evidence/page-overview-deep20261111/snapshot/text/pp.txt; MECHANICS.md, "Actions calling online services"). A
project without the service an action needs gets a validation error, as the original gives one.
```

## ligne 197 — `"cloud_function_call" => {`

```text
getCustomCloudFunctionCallErrors (pool 0xda368…0xda390).
```

## ligne 237 — `"delete_data" => {`

```text
DeleteData errors (pool 0xd9f58…0xd9f70); the Supabase one is written as the Firebase one.
```

## ligne 250 — `"upload_signature" => {`

```text
UploadSignatureActionCodeGen errors (pool 0xd95c0…0xd95e0).
```

## ligne 278 — `"group_chat" => {`

```text
The original's chat checks, then those of the action (pool 0xda4b0…0xda4c8).
```

## ligne 357 — `let host = crate::setting::general::app_details::url_host(p).trim().trim_end_matches('/').to_string();`

```text
App Details (7.2.44) always has a URL scheme and host (the project's name and `<name>.com` until set); only a
project whose routing was turned off (an older FlutterFlow project's « Enable Routing ») has none.
```

## ligne 404 — `"cloud_function_call" => {`

```text
createCustomCloudFunctionCallCallCode (pool 0x6b838…0x6b900).
```

## ligne 428 — `"supabase_edge_function_call" | "supabase_rpc_call" if !supabase(p) => vec![],`

```text
The Supabase Edge Function generator (pool 0x6b770…0x6b7c8): functions.invoke with the body.
Without Supabase there's no client to call (the action's error says so).
```

## ligne 452 — `"supabase_rpc_call" => {`

```text
The Supabase RPC generator (pool 0x6b628…0x6b650): SupaFlow.client.rpc with the params.
```

## ligne 459 — `"delete_data" => {`

```text
The Delete Data generator (pool 0x6b270…0x6b290).
```

## ligne 470 — `"upload_signature" => {`

```text
createUploadSignatureActionCode (0x1166948): the PNG, "Signature is empty." when there's none, the upload to
Firebase Storage under the user's folder (getSignatureStoragePath) with its messages.
```

## ligne 477 — `let png = match crate::studio::find_node(p, id.parse().unwrap_or(0)).filter(|_| c.get("crop") != "true") {`

```text
Without Crop Exported Image, the PNG has the signature's size (pool 0x69fe0…0x69ff0: `.toPngBytes(` …
`).round()`): a fixed size, else the screen's width and the default height.
```

## ligne 496 — `"cancel_streaming_response" => {`

```text
cancelStreamingResponseSubscriptionCode (pool 0x6bbf0).
```

## ligne 503 — `"api_call" => {`

```text
The API call action of a defined call: `<Name>Call.call(...)`; a streaming one listens to its Server-Sent
Events (pool 0x6b528…0x6b5a8) and registers the subscription under its key.
```

## ligne 543 — `"generate_current_page_link" => {`

```text
generateCurrentPageLink (pool 0x6b060…0x6b070): without FlutterFlow Dynamic Links, the app's deep link to the
page shown (its route, query and fragment).
```

## ligne 557 — `"group_chat" => {`

```text
The chat action generator (pool 0x6bb38…0x6bb90): ChatManager.createChat / addGroupMembers /
removeGroupMembers.
```

## ligne 577 — `if creates && c.get("navigate") == "true" && !g.in_action_block {`

```text
Navigate to Chat Page (pool 0x6bba8…0x6bbd8): the new chat becomes the chat page's, which opens.
```

## ligne 737 — `let mut t = String::from("// The responses of the custom cloud function calls.\n");`

```text
The response classes (pool 0x3d9e0…0x3da18), one per cloud function.
```

## ligne 996 — `const API_STREAMING: &str = r#"import 'dart:async';`

```text
`lib/backend/api_requests/api_streaming.dart`, the original's (pool 0xb0898 and the template after it).
```

## ligne 1111 — `pub const API_MANAGER_STREAMING: &str = r#"`

```text
The streaming parts of ApiManager (pool 0xb0908), added to api_calls.dart when an API call processes a streaming
response: the instance, the active subscriptions by key, adding and cancelling one.
```

## ligne 1873 — `let names: Vec<String> = [9301u64, 9302, 9303, 9304, 9305, 9306].iter().filter_map(|id| p.pages[0].root.find(*…`

```text
Problems name the widget whose action it is, as FlutterFlow's ("Alert Dialog action for Button…", 7.2.41:
shots/chasse-bugs/ff/C4-1); they named the page.
```
