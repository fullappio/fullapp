use super::*;

fn backend_file(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut t = String::from(&names.apply("import 'package:cloud_firestore/cloud_firestore.dart';\n\nextension «map_without_nulls» on Map<String, dynamic> {\n  Map<String, dynamic> get withoutNulls =>\n      Map.fromEntries(entries.where((e) => e.value != null));\n}\n"));
    for col in &p.collections {
        let class = record_class(&col.name);
        t.push_str(&format!("\nclass {class} {{\n  {class}._(this.reference, this.snapshotData);\n\n  final DocumentReference reference;\n  final Map<String, dynamic> snapshotData;\n\n  static CollectionReference get collection =>\n      FirebaseFirestore.instance.collection({});\n\n  static {class} getDocumentFromData(\n          Map<String, dynamic> data, DocumentReference reference) =>\n      {class}._(reference, data);\n\n  static Future<{class}> getDocumentOnce(DocumentReference ref) => ref.get().then(\n      (s) => {class}._(ref, (s.data() as Map<String, dynamic>?) ?? {{}}));\n\n  static Stream<{class}> getDocument(DocumentReference ref) => ref.snapshots().map(\n      (s) => {class}._(ref, (s.data() as Map<String, dynamic>?) ?? {{}}));\n\n  dynamic operator [](String field) => snapshotData[field];\n", dart_str(&col.name)));
        for f in &col.fields {
            let name = record_field(&f.name);
            let key = dart_str(&f.name);
            let ty = record_type(f.ty);
            if f.is_list {
                t.push_str(&format!("  late final List<{ty}> {name} =\n      (snapshotData[{key}] as List?)?.whereType<{ty}>().toList() ?? [];\n"));
            } else if f.ty == VarType::DateTime {
                t.push_str(&format!("  DateTime? get {name} => (snapshotData[{key}] as Timestamp?)?.toDate();\n"));
            } else if ty == "dynamic" {
                t.push_str(&format!("  dynamic get {name} => snapshotData[{key}];\n"));
            } else {
                t.push_str(&format!("  {ty}? get {name} => snapshotData[{key}] as {ty}?;\n"));
            }
        }
        t.push_str("}\n");
        let args: Vec<String> = col.fields.iter().map(|f| {
            let ty = record_type(f.ty);
            let ty = if f.is_list { format!("List<{ty}>?") } else if ty == "dynamic" { "dynamic".into() } else { format!("{ty}?") };
            format!("  {ty} {},\n", record_field(&f.name))
        }).collect();
        let entries: Vec<String> = col.fields.iter().map(|f| format!("    {}: {},\n", dart_str(&f.name), record_field(&f.name))).collect();
        if args.is_empty() {
            t.push_str(&format!("\nMap<String, dynamic> create{class}Data() => <String, dynamic>{{}};\n"));
        } else {
            t.push_str(&format!("\nMap<String, dynamic> create{class}Data({{\n{}}}) =>\n    <String, dynamic>{{\n{}    }}.withoutNulls;\n", args.join(""), entries.join("")));
        }
    }
    t
}

pub fn record_type(ty: VarType) -> &'static str {
    match ty {
        VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath | VarType::Enum => "String",
        VarType::Integer => "int",
        VarType::Double => "double",
        VarType::Boolean => "bool",
        VarType::DocumentReference => "DocumentReference",
        _ => "dynamic",
    }
}

pub fn custom_code_uploads(p: &Project) -> bool {
    static WORD: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\bUploadedFile\b").unwrap());
    p.custom_code.iter().any(|f| !f.exclude && WORD.is_match(&f.source))
}

pub fn export_files(p: &Project) -> Vec<CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut v = vec![];
    let mut add = |cond: bool, path: &str, text: String| if cond { v.push(CodeFile { path: path.into(), text }) };
    add(uses_records(p), "lib/backend/backend.dart", backend_file(p));
    if uses_auth(p) {
        let users = dart_str(setting::auth::USERS_COLLECTION.str(p).trim());
        let util = match auth_type(p) {
            Some("Supabase") => SUPABASE_AUTH.into(),
            Some("Appwrite") => crate::setting::integration::appwrite::auth_util(p),
            _ => FIREBASE_AUTH.replace("USERS_COLLECTION", &users),
        };
        add(true, "lib/auth/auth_util.dart", util);
    } else {
        add(true, "lib/auth/auth_stub.dart", AUTH_STUB.into());
    }
    add(uses_cloud_calls(p), "lib/backend/cloud_functions/cloud_functions.dart", CLOUD_FUNCTIONS.into());
    add(uses(p, &["expand_image"]), &names.apply("lib/«support_dir»/«expanded_image_view_file»"), names.apply(EXPANDED_IMAGE));
    add(uses(p, &["map_launcher", "download_file", "start_audio_recording", "stop_audio_recording", "algolia_search", "update_text_scaling", "refresh_database_request", "tab_bar", "google_map", "walkthrough"]) || custom_code_uploads(p), &names.apply("lib/«support_dir»/action_utils.dart"), action_utils(p));
    if uses(p, &["walkthrough"]) {
        add(true, "lib/walkthroughs/walkthroughs.dart", walkthroughs_file(p));
    }
    add(uses(p, &["firebase_analytics"]) && firebase(p), "lib/backend/firebase_analytics/analytics.dart", ANALYTICS.into());
    if exports_push_util(p) {
        add(true, "lib/backend/push_notifications/push_notifications_util.dart", push_util_dart(p));
    }
    if exports_firebase_push_functions(p) {
        add(
            true,
            "functions/push_notifications.js",
            crate::setting::app_setting::push::functions_js(
                p,
                firebase_push_functions_js(setting::auth::USERS_COLLECTION.str(p)),
            ),
        );
    }
    if crate::setting::integration::payment::model::enabled(p, crate::setting::integration::payment::model::Provider::Stripe) || uses(p, &["stripe_payment"]) {
        let with_payment = uses(p, &["stripe_payment"]) && firebase(p);
        add(true, "lib/backend/stripe/payment_manager.dart", crate::setting::integration::payment::model::stripe_dart(p, with_payment));
        add(with_payment, "functions/stripe.js", crate::setting::integration::payment::model::stripe_js(p, STRIPE_JS));
    }
    if uses(p, &["braintree"]) && firebase(p) {
        add(true, "lib/backend/braintree/payment_manager.dart", crate::setting::integration::payment::model::braintree_dart(p, BRAINTREE_DART));
        add(true, "functions/braintree.js", crate::setting::integration::payment::model::braintree_js(p, BRAINTREE_JS));
    }
    add(uses(p, &["razorpay"]), "lib/backend/razorpay/razorpay_payment.dart", crate::setting::integration::payment::model::razorpay_dart(p, RAZORPAY));
    add(uses(p, &["razorpay"]) && firebase(p), "functions/razorpay.js", crate::setting::integration::payment::model::razorpay_js(p));
    add(uses(p, &["revenuecat"]), &names.apply("lib/«support_dir»/revenue_cat_util.dart"), REVENUE_CAT.into());
    add(uses(p, &["admob"]), &names.apply("lib/«support_dir»/admob_util.dart"), ADMOB.into());
    add(uses(p, &["gemini"]), "lib/backend/gemini/gemini.dart", GEMINI.replace("WEB_KEY", &dart_str(&crate::setting::integration::gemini_key(p, &setting::gemini::API_KEY))).replace("ANDROID_KEY", &dart_str(&crate::setting::integration::gemini_key(p, &setting::gemini::ANDROID_KEY))).replace("IOS_KEY", &dart_str(&crate::setting::integration::gemini_key(p, &setting::gemini::IOS_KEY))));
    if uses(p, &["onesignal"]) && firebase(p) {
        let j = |k: &setting::Key| serde_json::to_string(k.str(p)).unwrap();
        add(true, "functions/onesignal.js", ONESIGNAL_JS.replace("APP_ID", &j(&setting::onesignal::APP_ID)).replace("API_KEY", &j(&setting::onesignal::API_KEY)));
    }
    if uses(p, &["ai_agent", "image_gen", "video_gen", "text_to_speech", "speech_to_text"]) && firebase(p) {
        add(true, "lib/backend/ai_agents/ai_agent.dart", AI_AGENT.into());
        let agents: String = p.ai_agents.iter().map(|a| format!("exports.{} = agentFunction({});\n", agent_function(&a.name), serde_json::to_string(&serde_json::json!({"provider": a.provider, "model": a.model, "system": a.system_message, "temperature": a.temperature, "maxTokens": a.max_tokens})).unwrap())).collect();
        add(true, "functions/ai_agents.js", format!("{AI_JS}{agents}"));
    }
    if uses(p, &["upload_save_media", "clear_uploaded_data"]) && !media_to_firebase(p) && supabase(p) {
        add(true, "lib/backend/supabase/storage/upload_files.dart", names.apply(SUPABASE_UPLOADS));
    }
    v
}

pub fn firebase_push_functions_js(users_collection: &str) -> String {
    PUSH_FUNCTIONS.replace("USERS_COLLECTION", &dart_str(users_collection.trim()))
}

pub fn function_modules(p: &Project) -> Vec<&'static str> {
    let mut v = vec![];
    let fb = firebase(p);
    if exports_firebase_push_functions(p) {
        v.push("push_notifications");
    }
    for (kinds, module) in [(&["stripe_payment"][..], "stripe"), (&["braintree"][..], "braintree"), (&["razorpay"][..], "razorpay"), (&["onesignal"][..], "onesignal"), (&["ai_agent", "image_gen", "video_gen", "text_to_speech", "speech_to_text"][..], "ai_agents")] {
        if fb && uses(p, kinds) {
            v.push(module);
        }
    }
    v
}

pub fn function_dependencies(p: &Project) -> Vec<(&'static str, &'static str)> {
    let m = function_modules(p);
    let mut v = vec![];
    if m.contains(&"stripe") { v.push(("stripe", "^8.0.1")); }
    if m.contains(&"braintree") { v.push(("braintree", "^3.6.0")); }
    if m.contains(&"onesignal") { v.push(("axios", "^1.4.0")); }
    v
}

fn action_utils(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut imports: BTreeSet<&str> = ["import 'dart:convert';", "import 'package:flutter/foundation.dart';", "import 'package:flutter/material.dart';"].into_iter().collect();
    let mut body = names.apply(ACTION_UTILS_HEAD);
    if uses(p, &["download_file"]) {
        imports.extend(["import 'package:file_saver/file_saver.dart';", "import 'package:http/http.dart' as http;"]);
        body.push_str(DOWNLOAD_FILE);
    }
    if uses(p, &["start_audio_recording", "stop_audio_recording"]) {
        imports.extend(["import 'package:image_picker/image_picker.dart' show XFile;", "import 'package:path_provider/path_provider.dart';", "import 'package:record/record.dart';"]);
        body.push_str(&names.apply(AUDIO_RECORDING));
    }
    if uses(p, &["algolia_search"]) {
        imports.extend(["import 'dart:convert';", "import 'package:http/http.dart' as http;"]);
        body.push_str(&names.apply(ALGOLIA).replace("APP_ID", &dart_str(&setting::algolia::APP_ID.get(p))).replace("SEARCH_KEY", &dart_str(&setting::algolia::SEARCH_KEY.get(p))));
    }
    if uses(p, &["update_text_scaling"]) && setting::display::PERSIST_TEXT_SCALE.on(p) {
        imports.insert("import 'package:shared_preferences/shared_preferences.dart';");
        body.push_str("\nconst _textScaleFactorKey = 'textScaleFactor';\n\n/// Persist Text Scaling Factor: the factor kept from the last launch, saved at each change.\nFuture<void> initializeTextScaleFactor() async {\n  final prefs = await SharedPreferences.getInstance();\n  textScaleFactorNotifier.value = prefs.getDouble(_textScaleFactorKey);\n  textScaleFactorNotifier.addListener(() {\n    final factor = textScaleFactorNotifier.value;\n    if (factor != null) prefs.setDouble(_textScaleFactorKey, factor);\n  });\n}\n");
    }
    if uses(p, &["refresh_database_request"]) {
        imports.insert("import '/«support_dir»/inspector_runtime.dart';");
        body.push_str(&names.apply(REFRESH));
    }
    if uses(p, &["map_launcher"]) {
        imports.extend(["import 'package:url_launcher/url_launcher.dart';", "import '/«support_dir»/lat_lng.dart';"]);
        body.push_str(LAUNCH_MAP);
    }
    let mut sorted: Vec<String> = imports.into_iter().map(|i| names.apply(i)).collect();
    sorted.sort_by_key(|i| (!i.contains("'dart:"), i.contains("'/"), i.clone()));
    format!("{}\n{body}", sorted.join("\n"))
}

fn walkthroughs_file(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut t = String::from(&names.apply("import 'package:flutter/material.dart';\nimport 'package:tutorial_coach_mark/tutorial_coach_mark.dart';\n\n/// The keys of the widgets the walkthroughs point at, by widget id.\nfinal Map<String, GlobalKey> «walkthrough_keys» = {};\n\n/// The walkthroughs being shown, by name.\nfinal Map<String, TutorialCoachMark?> «walkthrough_controllers» = {};\n\nGlobalKey «walkthrough_key»(String id) => «walkthrough_keys».putIfAbsent(id, () => GlobalKey());\n"));
    let mut imports = String::new();
    for tour in crate::setting::visual::tours(p) {
        let steps: Vec<String> = tour.steps.iter().filter(|s| s.target != 0 && !s.disabled).map(|s| {
            let align = match s.placement.as_str() { "Top" => "ContentAlign.top", "Left" => "ContentAlign.left", "Right" => "ContentAlign.right", _ => "ContentAlign.bottom" };
            let shape = if s.shape == "Circle" { "ShapeLightFocus.Circle" } else { "ShapeLightFocus.RRect" };
            let skip = match s.skip_alignment.as_str() { "Top Left" => "Alignment.topLeft", "Top Center" => "Alignment.topCenter", "Top Right" => "Alignment.topRight",
                "Bottom Left" => "Alignment.bottomLeft", "Bottom Center" => "Alignment.bottomCenter", _ => "Alignment.bottomRight" };
            let color = crate::setting::control::color_of(p, &s.overlay).map(|c| { let [r, g, b, a] = c.to_srgba_unmultiplied(); format!("        color: const Color(0x{a:02X}{r:02X}{g:02X}{b:02X}),\n") }).unwrap_or_default();
            let content = match p.components.iter().find(|c| c.id == s.content) {
                Some(c) => {
                    let line = format!("import '/{}';\n", names.component_path(&c.name));
                    if !imports.contains(&line) { imports.push_str(&line); }
                    format!("{}()", names.component_class(&c.name))
                }
                None => format!("Column(\n              mainAxisSize: MainAxisSize.min,\n              crossAxisAlignment: CrossAxisAlignment.start,\n              children: [\n                Text({}, style: const TextStyle(color: Colors.white, fontSize: 20, fontWeight: FontWeight.bold)),\n                Text({}, style: const TextStyle(color: Colors.white)),\n              ],\n            )", dart_str(&s.title), dart_str(&s.description)),
            };
            format!("      TargetFocus(\n        identify: '{}',\n        keyTarget: {walkthrough_key}('{}'),\n        shape: {shape},\n        paddingFocus: {:.1},\n{color}        alignSkip: {skip},\n        contents: [\n          TargetContent(\n            align: {align},\n            builder: (context, controller) => {content},\n          ),\n        ],\n      ),\n", s.id, s.target, s.padding, walkthrough_key = names.walkthrough_key)
        }).collect();
        t.push_str(&format!("\nTutorialCoachMark create{}Walkthrough(BuildContext context) => TutorialCoachMark(\n    targets: [\n{}    ],\n    hideSkip: {},\n    textSkip: {},\n    opacityShadow: {:.2},\n  );\n", pascal(&tour.name), steps.join(""), !tour.skip, dart_str(if tour.skip_label.is_empty() { "SKIP" } else { &tour.skip_label }), tour.opacity as f64 / 100.0));
    }
    t.replacen("import 'package:tutorial_coach_mark/tutorial_coach_mark.dart';\n", &format!("import 'package:tutorial_coach_mark/tutorial_coach_mark.dart';\n{imports}"), 1)
}

const ACTION_UTILS_HEAD: &str = r#"
/// The keys of the TabBars the Tab Bar action moves (their Column, under the DefaultTabController), by widget id.
final Map<String, GlobalKey> «tab_keys» = {};

GlobalKey «tab_key»(String id) => «tab_keys».putIfAbsent(id, () => GlobalKey());

/// Tab Bar action: the TabBar's controller animates to the tab (the original's animateTo, 300 ms, ease).
void «animate_tab»(String id, int index) {
  final context = «tab_keys»[id]?.currentContext;
  if (context == null) return;
  final controller = DefaultTabController.of(context);
  controller.animateTo(index.clamp(0, controller.length - 1), duration: const Duration(milliseconds: 300), curve: Curves.ease);
}

/// Update Text Scaling Factor: the factor the app's text is scaled by (null: the device's).
final ValueNotifier<double?> textScaleFactorNotifier = ValueNotifier(null);

void setTextScaleFactorSetting(BuildContext context, double textScaleFactor) =>
    textScaleFactorNotifier.value = textScaleFactor;

void incrementTextScaleFactorSetting(BuildContext context, double incrementValue) =>
    textScaleFactorNotifier.value = (textScaleFactorNotifier.value ??
            MediaQuery.textScalerOf(context).scale(1.0)) +
        incrementValue;

/// A file the app holds in memory (an audio recording, a picked picture): its bytes, and a picture's size and blur
/// hash.
class «uploaded_file» {
  const «uploaded_file»({this.name, this.bytes, this.height, this.width, this.blurHash});
  final String? name;
  final Uint8List? bytes;
  final double? height;
  final double? width;
  final String? blurHash;

  @override
  String toString() => '«uploaded_file»(name: $name, bytes: ${bytes?.length ?? 0}, height: $height, width: $width, blurHash: $blurHash)';

  String serialize() => jsonEncode({'name': name, 'bytes': bytes, 'height': height, 'width': width, 'blurHash': blurHash});

  static «uploaded_file» deserialize(String val) {
    final serializedData = jsonDecode(val) as Map<String, dynamic>;
    final data = {
      'name': serializedData['name'] ?? '',
      'bytes': serializedData['bytes'] ?? Uint8List.fromList([]),
      'height': serializedData['height'],
      'width': serializedData['width'],
      'blurHash': serializedData['blurHash'],
    };
    return «uploaded_file»(
      name: data['name'] as String,
      bytes: Uint8List.fromList(data['bytes'].cast<int>().toList()),
      height: data['height'] as double?,
      width: data['width'] as double?,
      blurHash: data['blurHash'] as String?,
    );
  }

  @override
  int get hashCode => Object.hash(name, bytes, height, width, blurHash);

  @override
  bool operator ==(other) => other is «uploaded_file» && name == other.name && bytes == other.bytes && height == other.height && width == other.width && blurHash == other.blurHash;
}

/// The last audio recording.
«uploaded_file»? «recorded_audio»;
"#;

const DOWNLOAD_FILE: &str = r#"
/// Downloads/saves a file from a URL (the original's downloadFile, on file_saver).
Future downloadFile({
  required String filename,
  String? url,
}) async {
  if (url == null || url.isEmpty) {
    throw 'No file/url to download';
  }
  final response = await http.get(Uri.parse(url));
  final bytes = response.bodyBytes;
  final dot = filename.lastIndexOf('.');
  final baseFilename = dot > 0 ? filename.substring(0, dot) : filename;
  final fileExtension = dot > 0 ? filename.substring(dot + 1) : '';
  await FileSaver.instance.saveFile(
    name: baseFilename,
    bytes: bytes,
    ext: fileExtension,
    mimeType: MimeType.other,
  );
}
"#;

const AUDIO_RECORDING: &str = r#"
/// The recorder of Start / Stop Audio Recording.
AudioRecorder? «audio_recorder»;

Future<void> startAudioRecording(
  BuildContext context, {
  required AudioRecorder audioRecorder,
}) async {
  if (await audioRecorder.hasPermission()) {
    final String path;
    final AudioEncoder encoder;
    if (kIsWeb) {
      // The web: the recorder keeps the audio in a blob.
      path = '';
      encoder = AudioEncoder.opus;
    } else {
      final dir = await getApplicationDocumentsDirectory();
      path = '${dir.path}/audio_${DateTime.now().millisecondsSinceEpoch}.m4a';
      encoder = AudioEncoder.aacLc;
    }
    await audioRecorder.start(
      RecordConfig(encoder: encoder),
      path: path,
    );
  } else {
    if (!context.mounted) {
      return;
    }
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('You have not provided permission to record audio.')),
    );
  }
}

Future<void> stopAudioRecording({
  required AudioRecorder? audioRecorder,
  required String audioName,
  required Function(String?, «uploaded_file») onRecordingComplete,
}) async {
  if (audioRecorder == null) {
    return;
  }
  final recordedPath = await audioRecorder.stop();
  if (recordedPath == null) {
    return;
  }
  final recordedFileBytes = «uploaded_file»(
    name: '$audioName.m4a',
    bytes: await XFile(recordedPath).readAsBytes(),
  );
  onRecordingComplete(recordedPath, recordedFileBytes);
}
"#;

const ALGOLIA: &str = r#"
const _kAlgoliaApplicationId = APP_ID;
const _kAlgoliaSearchKey = SEARCH_KEY;

/// Algolia Search: the hits of `term` in `index`.
Future<List<dynamic>> «algolia_search»({
  required String index,
  required String term,
  int maxResults = 20,
}) async {
  final response = await http.post(
    Uri.https('$_kAlgoliaApplicationId-dsn.algolia.net', '/1/indexes/${Uri.encodeComponent(index)}/query'),
    headers: {
      'X-Algolia-Application-Id': _kAlgoliaApplicationId,
      'X-Algolia-API-Key': _kAlgoliaSearchKey,
      'Content-Type': 'application/json',
    },
    body: jsonEncode({'query': term, 'hitsPerPage': maxResults}),
  );
  if (response.statusCode < 200 || response.statusCode >= 300) {
    throw StateError('Algolia returned HTTP ${response.statusCode}');
  }
  return (jsonDecode(response.body) as Map)['hits'] as List<dynamic>;
}
"#;

const REFRESH: &str = r#"
/// Refresh Database Request: how many times each widget's request was refreshed (part of its request key).
final Map<String, int> «backend_refreshes» = {};

void «refresh_backend_request»(String id) {
  «backend_refreshes»[id] = («backend_refreshes»[id] ?? 0) + 1;
  «clear_query_cache_named»(id);
}
"#;

const LAUNCH_MAP: &str = r#"
/// Launch Map: the place in the device's maps app (Apple Maps on iOS, Google Maps elsewhere).
Future launchMap({
  LatLng? location,
  String? address,
  required String title,
}) async {
  final query = address ??
      (location != null ? '${location.latitude},${location.longitude}' : title);
  final isApple = !kIsWeb && defaultTargetPlatform == TargetPlatform.iOS;
  final uri = isApple
      ? Uri.https('maps.apple.com', '/', {'q': title, 'll': query})
      : Uri.https('www.google.com', '/maps/search/', {'api': '1', 'query': query});
  await launchUrl(uri, mode: LaunchMode.externalApplication);
}
"#;

const CLOUD_FUNCTIONS: &str = r#"import 'package:cloud_functions/cloud_functions.dart';
import 'package:flutter/foundation.dart';

/// Calls a callable Cloud Function of the project and returns its data as a map.
Future<Map<String, dynamic>> makeCloudCall(
  String callName,
  Map<String, dynamic> input,
) async {
  try {
    final response = await FirebaseFunctions.instance
        .httpsCallable(callName, options: HttpsCallableOptions(timeout: const Duration(seconds: 300)))
        .call(input);
    return response.data is Map
        ? Map<String, dynamic>.from(response.data as Map)
        : {'data': response.data};
  } on FirebaseFunctionsException catch (e) {
    if (kDebugMode) {
      debugPrint('Cloud call error!\nCode: ${e.code}\nDetails: ${e.details}\nMessage: ${e.message}');
    }
    return {};
  } catch (e) {
    if (kDebugMode) {
      debugPrint('Cloud call error: $e');
    }
    return {};
  }
}
"#;

const FIREBASE_AUTH: &str = r#"import 'dart:async';

import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

/// The signed-in user (Firebase Auth), as the original's auth_util.
final authManager = FirebaseAuthManager();

String get currentUserUid => FirebaseAuth.instance.currentUser?.uid ?? '';
String get currentUserEmail => FirebaseAuth.instance.currentUser?.email ?? '';
DocumentReference? get currentUserReference => currentUserUid.isEmpty
    ? null
    : FirebaseFirestore.instance.collection(USERS_COLLECTION).doc(currentUserUid);
String get currentUserDisplayName => FirebaseAuth.instance.currentUser?.displayName ?? '';
String get currentUserPhoto => FirebaseAuth.instance.currentUser?.photoURL ?? '';
String get currentUserPhoneNumber => FirebaseAuth.instance.currentUser?.phoneNumber ?? '';
bool get currentUserEmailVerified => FirebaseAuth.instance.currentUser?.emailVerified ?? false;
Future<String> get currentJwtToken async => await FirebaseAuth.instance.currentUser?.getIdToken() ?? '';

/// The signed-in user's document of the users collection (the original's currentUserDocument), kept up to date once
/// it is first read.
Map<String, dynamic>? _currentUserDocument;
bool _watchingUserDocument = false;
StreamSubscription<DocumentSnapshot<Map<String, dynamic>>>? _userDocumentSubscription;
Map<String, dynamic>? get currentUserDocument {
  if (!_watchingUserDocument) {
    _watchingUserDocument = true;
    FirebaseAuth.instance.authStateChanges().listen((user) {
      _userDocumentSubscription?.cancel();
      _currentUserDocument = null;
      if (user == null) return;
      _userDocumentSubscription = FirebaseFirestore.instance.collection(USERS_COLLECTION).doc(user.uid).snapshots().listen((s) => _currentUserDocument = s.data());
    });
  }
  return _currentUserDocument;
}

class FirebaseAuthManager {
  String? _phoneVerificationId;
  ConfirmationResult? _webPhoneConfirmation;

  Future<User?> _signIn(BuildContext context, Future<UserCredential> Function() signIn) async {
    try {
      final credential = await signIn();
      final user = credential.user;
      if (user != null && credential.additionalUserInfo?.isNewUser == true) {
        await FirebaseFirestore.instance.collection(USERS_COLLECTION).doc(user.uid).set({
          'email': user.email,
          'display_name': user.displayName,
          'photo_url': user.photoURL,
          'uid': user.uid,
          'created_time': FieldValue.serverTimestamp(),
        }, SetOptions(merge: true));
      }
      return user;
    } on FirebaseAuthException catch (e) {
      _error(context, e);
      return null;
    }
  }

  void _error(BuildContext context, FirebaseAuthException e) {
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).hideCurrentSnackBar();
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Error: ${e.message ?? e.code}')));
  }

  Future<User?> signInWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => FirebaseAuth.instance.signInWithEmailAndPassword(email: email.trim(), password: password));

  Future<User?> createAccountWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => FirebaseAuth.instance.createUserWithEmailAndPassword(email: email.trim(), password: password));

  Future<User?> signInAnonymously(BuildContext context) =>
      _signIn(context, () => FirebaseAuth.instance.signInAnonymously());

  Future<User?> _signInWithProvider(BuildContext context, AuthProvider provider) => _signIn(
      context, () => kIsWeb ? FirebaseAuth.instance.signInWithPopup(provider) : FirebaseAuth.instance.signInWithProvider(provider));

  Future<User?> signInWithGoogle(BuildContext context) => _signInWithProvider(context, GoogleAuthProvider());
  Future<User?> signInWithApple(BuildContext context) => _signInWithProvider(context, AppleAuthProvider());
  Future<User?> signInWithGithub(BuildContext context) => _signInWithProvider(context, GithubAuthProvider());

  Future<User?> signInWithJwtToken(BuildContext context, String jwtToken) =>
      _signIn(context, () => FirebaseAuth.instance.signInWithCustomToken(jwtToken));

  Future signOut() => FirebaseAuth.instance.signOut();

  Future resetPassword({required String email, required BuildContext context}) async {
    try {
      await FirebaseAuth.instance.sendPasswordResetEmail(email: email);
    } on FirebaseAuthException catch (e) {
      _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password reset email sent')));
  }

  Future updateEmail({required String email, required BuildContext context}) async {
    try {
      await FirebaseAuth.instance.currentUser?.verifyBeforeUpdateEmail(email);
    } on FirebaseAuthException catch (e) {
      _error(context, e);
    }
  }

  Future sendEmailVerification() async => FirebaseAuth.instance.currentUser?.sendEmailVerification();

  Future updatePassword({required String newPassword, required BuildContext context}) async {
    try {
      await FirebaseAuth.instance.currentUser?.updatePassword(newPassword);
    } on FirebaseAuthException catch (e) {
      _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password updated successfully')));
  }

  Future deleteUser(BuildContext context) async {
    try {
      await FirebaseAuth.instance.currentUser?.delete();
    } on FirebaseAuthException catch (e) {
      _error(context, e);
    }
  }

  Future beginPhoneAuth({
    required BuildContext context,
    required String phoneNumber,
    required void Function(BuildContext) onCodeSent,
  }) async {
    if (kIsWeb) {
      _webPhoneConfirmation = await FirebaseAuth.instance.signInWithPhoneNumber(phoneNumber);
      if (context.mounted) onCodeSent(context);
      return;
    }
    final completer = Completer<bool>();
    await FirebaseAuth.instance.verifyPhoneNumber(
      phoneNumber: phoneNumber,
      verificationCompleted: (_) {},
      verificationFailed: (e) {
        if (!completer.isCompleted) completer.complete(false);
        _error(context, e);
      },
      codeSent: (verificationId, _) {
        _phoneVerificationId = verificationId;
        if (!completer.isCompleted) completer.complete(true);
        if (context.mounted) onCodeSent(context);
      },
      codeAutoRetrievalTimeout: (_) {},
    );
    await completer.future;
  }

  Future<User?> verifySmsCode({required BuildContext context, required String smsCode}) {
    final confirmation = _webPhoneConfirmation;
    if (confirmation != null) {
      return _signIn(context, () => confirmation.confirm(smsCode));
    }
    return _signIn(
        context,
        () => FirebaseAuth.instance.signInWithCredential(
            PhoneAuthProvider.credential(verificationId: _phoneVerificationId ?? '', smsCode: smsCode)));
  }
}
"#;

const AUTH_STUB: &str = r#"/// No authentication is set up: the signed-in user is nobody (Settings › Authentication).
String get currentUserUid => '';
String get currentUserEmail => '';
dynamic get currentUserReference => null;
Map<String, dynamic>? get currentUserDocument => null;
String get currentUserDisplayName => '';
String get currentUserPhoto => '';
String get currentUserPhoneNumber => '';
bool get currentUserEmailVerified => false;
Future<String> get currentJwtToken async => '';
"#;

const SUPABASE_AUTH: &str = r#"import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '/backend/supabase/supabase.dart';

/// The signed-in user (Supabase Auth), as the original's auth_util.
final authManager = SupabaseAuthManager();

String get currentUserUid => Supabase.instance.client.auth.currentUser?.id ?? '';
String get currentUserEmail => Supabase.instance.client.auth.currentUser?.email ?? '';
// Firestore's user document and reference don't exist with Supabase: none.
dynamic get currentUserReference => null;
Map<String, dynamic>? get currentUserDocument => null;
String get currentUserDisplayName => (Supabase.instance.client.auth.currentUser?.userMetadata?['full_name'] ?? '').toString();
String get currentUserPhoto => (Supabase.instance.client.auth.currentUser?.userMetadata?['avatar_url'] ?? '').toString();
String get currentUserPhoneNumber => Supabase.instance.client.auth.currentUser?.phone ?? '';
bool get currentUserEmailVerified => Supabase.instance.client.auth.currentUser?.emailConfirmedAt != null;
Future<String> get currentJwtToken async => Supabase.instance.client.auth.currentSession?.accessToken ?? '';

class SupabaseAuthManager {
  GoTrueClient get _auth => Supabase.instance.client.auth;
  String _phone = '';

  void _error(BuildContext context, Object e) {
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).hideCurrentSnackBar();
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Error: ${e is AuthException ? e.message : e}')));
  }

  Future<User?> _signIn(BuildContext context, Future<AuthResponse> Function() signIn) async {
    try {
      return (await signIn()).user;
    } catch (e) {
      _error(context, e);
      return null;
    }
  }

  /// Opens the provider's page; Supabase comes back to the app by its deep link
  /// (SupaFlow.authRedirect) and signs the user in. On the web the page itself
  /// leaves for the provider and comes back signed in.
  Future<User?> _oauth(BuildContext context, OAuthProvider provider) async {
    final before = _auth.currentSession?.accessToken;
    final signedIn = kIsWeb
        ? null
        : _auth.onAuthStateChange
            .firstWhere((state) => state.event == AuthChangeEvent.signedIn && state.session != null && state.session!.accessToken != before)
            .timeout(const Duration(minutes: 5));
    try {
      final launched = await _auth.signInWithOAuth(provider, redirectTo: SupaFlow.authRedirect);
      if (!launched || signedIn == null) {
        signedIn?.ignore();
        return null;
      }
      return (await signedIn).session?.user;
    } catch (e) {
      signedIn?.ignore();
      _error(context, e);
      return null;
    }
  }

  Future<User?> signInWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => _auth.signInWithPassword(email: email.trim(), password: password));

  Future<User?> createAccountWithEmail(BuildContext context, String email, String password) async {
    try {
      final response = await _auth.signUp(email: email.trim(), password: password, emailRedirectTo: SupaFlow.authRedirect);
      if (response.session == null && response.user != null) {
        // The project confirms addresses: the user signs in from the link of the email.
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Check your email to confirm your account.')));
        }
        return null;
      }
      return response.user;
    } catch (e) {
      _error(context, e);
      return null;
    }
  }

  Future<User?> signInAnonymously(BuildContext context) => _signIn(context, () => _auth.signInAnonymously());
  Future<User?> signInWithGoogle(BuildContext context) => _oauth(context, OAuthProvider.google);
  Future<User?> signInWithApple(BuildContext context) => _oauth(context, OAuthProvider.apple);
  Future<User?> signInWithGithub(BuildContext context) => _oauth(context, OAuthProvider.github);

  Future signOut() => _auth.signOut();

  Future resetPassword({required String email, required BuildContext context}) async {
    try {
      await _auth.resetPasswordForEmail(email.trim(), redirectTo: SupaFlow.authRedirect);
    } catch (e) {
      _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password reset email sent')));
  }

  Future updateEmail({required String email, required BuildContext context}) async {
    try {
      await _auth.updateUser(UserAttributes(email: email.trim()), emailRedirectTo: SupaFlow.authRedirect);
    } catch (e) {
      _error(context, e);
    }
  }

  Future sendEmailVerification() async {
    final email = _auth.currentUser?.email;
    if (email == null || email.isEmpty) return;
    await _auth.resend(type: OtpType.signup, email: email, emailRedirectTo: SupaFlow.authRedirect);
  }

  Future updatePassword({required String newPassword, required BuildContext context}) async {
    try {
      await _auth.updateUser(UserAttributes(password: newPassword));
    } catch (e) {
      _error(context, e);
    }
  }

  Future beginPhoneAuth({
    required BuildContext context,
    required String phoneNumber,
    required void Function(BuildContext) onCodeSent,
  }) async {
    try {
      _phone = phoneNumber;
      await _auth.signInWithOtp(phone: phoneNumber);
    } catch (e) {
      _error(context, e);
      return;
    }
    if (context.mounted) onCodeSent(context);
  }

  Future<User?> verifySmsCode({required BuildContext context, required String smsCode}) =>
      _signIn(context, () => _auth.verifyOTP(type: OtpType.sms, phone: _phone, token: smsCode));
}
"#;

const EXPANDED_IMAGE: &str = r#"import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

/// The original's «expanded_image_view»: the image full screen, zoomable, closed by its button.
class «expanded_image_view» extends StatelessWidget {
  const «expanded_image_view»({
    super.key,
    required this.image,
    this.allowRotation = false,
    this.useHeroAnimation = true,
    this.tag,
  });

  final Widget image;
  final bool allowRotation;
  final bool useHeroAnimation;
  final Object? tag;

  @override
  Widget build(BuildContext context) {
    final screenSize = MediaQuery.sizeOf(context);
    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle.light,
      child: Scaffold(
        backgroundColor: Colors.black,
        body: Stack(
          children: [
            SizedBox(
              height: screenSize.height,
              width: screenSize.width,
              child: InteractiveViewer(
                minScale: 1.0,
                maxScale: 5.0,
                child: Center(
                  child: useHeroAnimation && tag != null
                      ? Hero(tag: tag!, child: image)
                      : image,
                ),
              ),
            ),
            Align(
              alignment: AlignmentDirectional.topStart,
              child: SafeArea(
                child: Padding(
                  padding: const EdgeInsetsDirectional.fromSTEB(8, 4, 0, 0),
                  child: IconButton(
                    color: Colors.white,
                    onPressed: () => Navigator.pop(context),
                    icon: const Icon(Icons.arrow_back_ios),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
"#;

const ANALYTICS: &str = r#"import 'dart:math';

import 'package:firebase_analytics/firebase_analytics.dart';

const kMaxEventNameLength = 40;
const kMaxParameterLength = 100;

/// The original's logFirebaseEvent (lib/backend/firebase_analytics/analytics.dart).
void logFirebaseEvent(String eventName, {Map<String?, dynamic>? parameters}) {
  // https://firebase.google.com/docs/reference/cpp/group/event-names
  assert(eventName.length <= kMaxEventNameLength);

  parameters ??= {};
  // Firebase Analytics only accepts strings and numbers, at most 100 characters.
  final params = <String, Object>{};
  parameters.forEach((key, value) {
    if (key == null || value == null) return;
    final v = value is num ? value : value.toString();
    params[key] = v is String ? v.substring(0, min(v.length, kMaxParameterLength)) : v;
  });
  FirebaseAnalytics.instance.logEvent(name: eventName, parameters: params);
}
"#;

const PUSH_UTIL: &str = r#"import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/foundation.dart';
export 'package:cloud_firestore/cloud_firestore.dart' show DocumentReference, FirebaseFirestore;

const kUserPushNotificationsCollectionName = 'ff_push_notifications';

/// The original's triggerPushNotification: a document of ff_push_notifications, which the project's
/// sendPushNotificationsTrigger Cloud Function sends (functions/push_notifications.js). No user: every user.
void triggerPushNotification({
  required String notificationTitle,
  required String notificationText,
  String? notificationImageUrl,
  String? notificationSound,
  required List<DocumentReference> userRefs,
  required String initialPageName,
  required Map<String, dynamic> parameterData,
}) {
  if ((kIsWeb || !(defaultTargetPlatform == TargetPlatform.android || defaultTargetPlatform == TargetPlatform.iOS)) && kReleaseMode) {
    return;
  }
  FirebaseFirestore.instance.collection(kUserPushNotificationsCollectionName).doc().set({
    'notification_title': notificationTitle,
    'notification_text': notificationText,
    if (notificationImageUrl != null) 'notification_image_url': notificationImageUrl,
    if (notificationSound != null) 'notification_sound': notificationSound,
    'user_refs': userRefs.map((u) => u.path).join(','),
    'initial_page_name': initialPageName,
    'parameter_data': parameterData.toString(),
    'timestamp': FieldValue.serverTimestamp(),
  });
}

/// Keeps the signed-in user's device token in their fcm_tokens, where the Cloud Function finds it.
/// Without a Firebase app (its configuration not generated yet) there is no signed-in user to keep a token for:
/// FirebaseAuth.instance threw before runApp, and the app stayed a blank page.
void registerPushNotificationToken(String usersCollection) {
  if (Firebase.apps.isEmpty) return;
  FirebaseAuth.instance.authStateChanges().listen((user) async {
    if (user == null || kIsWeb) return;
    await FirebaseMessaging.instance.requestPermission();
    if (defaultTargetPlatform == TargetPlatform.iOS) {
      final apns = await FirebaseMessaging.instance.getAPNSToken();
      if (apns == null) return;
    }
    final token = await FirebaseMessaging.instance.getToken();
    if (token == null) return;
    await FirebaseFirestore.instance.collection(usersCollection).doc(user.uid).collection('fcm_tokens').doc(token).set({
      'fcm_token': token,
      'device_type': defaultTargetPlatform == TargetPlatform.iOS ? 'iOS' : 'Android',
      'created_at': FieldValue.serverTimestamp(),
    });
  });
}
"#;

fn push_util_dart(p: &Project) -> String {
    use crate::setting::app_setting::push;
    let default_topic = dart_str(setting::push::DEFAULT_TOPIC.get(p).trim());
    let auto_prompt = push::auto_prompt(p);
    match push_export_mode(p) {
        Some(PushExportMode::FirebaseFull) => {
            let mut out = push::util_dart(p, PUSH_UTIL);
            let users_col = dart_str(setting::auth::USERS_COLLECTION.str(p).trim());
            let perm_line = if auto_prompt || uses(p, &["register_push_token"]) {
                "    if (askPermission) {\n      await FirebaseMessaging.instance.requestPermission();\n    }\n"
            } else {
                ""
            };
            out.push_str(&format!(
                r#"
class AppPushService {{
  static const String usersCollection = {users_col};
  static const String defaultTopic = {default_topic};

  static Future<String?> registerDeviceToken({{
    bool askPermission = true,
    String? topic,
  }}) async {{
    if (Firebase.apps.isEmpty || kIsWeb) return null;
{perm_line}    if (defaultTargetPlatform == TargetPlatform.iOS) {{
      final apns = await FirebaseMessaging.instance.getAPNSToken();
      if (apns == null) return null;
    }}
    final token = await FirebaseMessaging.instance.getToken();
    if (token == null || token.isEmpty) return null;
    final user = FirebaseAuth.instance.currentUser;
    if (user != null) {{
      await FirebaseFirestore.instance
          .collection(usersCollection)
          .doc(user.uid)
          .collection('fcm_tokens')
          .doc(token)
          .set({{
        'fcm_token': token,
        'device_type': defaultTargetPlatform == TargetPlatform.iOS ? 'iOS' : 'Android',
        'created_at': FieldValue.serverTimestamp(),
      }});
    }}
    final targetTopic = (topic != null && topic.isNotEmpty) ? topic : defaultTopic;
    if (targetTopic.isNotEmpty) {{
      await FirebaseMessaging.instance.subscribeToTopic(targetTopic);
    }}
    return token;
  }}

  static Future<void> unregisterDeviceToken() async {{
    if (Firebase.apps.isEmpty || kIsWeb) return;
    final token = await FirebaseMessaging.instance.getToken();
    final user = FirebaseAuth.instance.currentUser;
    if (user != null && token != null && token.isNotEmpty) {{
      await FirebaseFirestore.instance
          .collection(usersCollection)
          .doc(user.uid)
          .collection('fcm_tokens')
          .doc(token)
          .delete();
    }}
    await FirebaseMessaging.instance.deleteToken();
  }}

  static Future<void> subscribeToTopic(String topic) async {{
    if (Firebase.apps.isEmpty || kIsWeb || topic.isEmpty) return;
    await FirebaseMessaging.instance.subscribeToTopic(topic);
  }}

  static Future<void> unsubscribeFromTopic(String topic) async {{
    if (Firebase.apps.isEmpty || kIsWeb || topic.isEmpty) return;
    await FirebaseMessaging.instance.unsubscribeFromTopic(topic);
  }}

  static Future<void> cancelScheduledNotification(String notificationId) async {{
    if (Firebase.apps.isEmpty || notificationId.isEmpty) return;
    await FirebaseFirestore.instance
        .collection(kUserPushNotificationsCollectionName)
        .doc(notificationId)
        .delete();
  }}
}}
"#
            ));
            out
        }
        Some(PushExportMode::FirebaseFcmOnly) => format!(
            r#"import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/foundation.dart';

class AppPushService {{
  static const String defaultTopic = {default_topic};
  static bool _autoRegistered = false;

  static void initializeAutoRegistration() {{
    if (_autoRegistered || Firebase.apps.isEmpty || kIsWeb) return;
    _autoRegistered = true;
    registerDeviceToken(askPermission: {auto_prompt});
  }}

  static Future<String?> registerDeviceToken({{
    bool askPermission = true,
    String? topic,
  }}) async {{
    if (Firebase.apps.isEmpty || kIsWeb) return null;
    if (askPermission) {{
      await FirebaseMessaging.instance.requestPermission();
    }}
    if (defaultTargetPlatform == TargetPlatform.iOS) {{
      final apns = await FirebaseMessaging.instance.getAPNSToken();
      if (apns == null) return null;
    }}
    final token = await FirebaseMessaging.instance.getToken();
    if (token == null || token.isEmpty) return null;
    final targetTopic = (topic != null && topic.isNotEmpty) ? topic : defaultTopic;
    if (targetTopic.isNotEmpty) {{
      await FirebaseMessaging.instance.subscribeToTopic(targetTopic);
    }}
    return token;
  }}

  static Future<void> unregisterDeviceToken() async {{
    if (Firebase.apps.isEmpty || kIsWeb) return;
    await FirebaseMessaging.instance.deleteToken();
  }}

  static Future<void> subscribeToTopic(String topic) async {{
    if (Firebase.apps.isEmpty || kIsWeb || topic.isEmpty) return;
    await FirebaseMessaging.instance.subscribeToTopic(topic);
  }}

  static Future<void> unsubscribeFromTopic(String topic) async {{
    if (Firebase.apps.isEmpty || kIsWeb || topic.isEmpty) return;
    await FirebaseMessaging.instance.unsubscribeFromTopic(topic);
  }}

  static Future<void> triggerPushNotification({{
    required String notificationTitle,
    required String notificationText,
    String? notificationImageUrl,
    List<String> userIds = const [],
    String initialPageName = '',
    DateTime? scheduledTime,
  }}) async {{
    debugPrint(
      'FCM Only push trigger (dispatch from your backend): $notificationTitle - $notificationText (users: $userIds, page: $initialPageName, scheduled: $scheduledTime)',
    );
  }}

  static Future<void> cancelScheduledNotification(String notificationId) async {{
    debugPrint('FCM Only cancel scheduled push: $notificationId');
  }}
}}
"#
        ),
        Some(PushExportMode::Supabase) => {
            let use_fcm = push::uses_fcm_transport(p);
            let fcm_imports = if use_fcm {
                "import 'package:firebase_core/firebase_core.dart';\nimport 'package:firebase_messaging/firebase_messaging.dart';\n"
            } else {
                ""
            };
            let register_body = if use_fcm {
                r#"    if (kIsWeb || Firebase.apps.isEmpty) return null;
    if (askPermission) {
      await FirebaseMessaging.instance.requestPermission();
    }
    if (defaultTargetPlatform == TargetPlatform.iOS) {
      final apns = await FirebaseMessaging.instance.getAPNSToken();
      if (apns == null) return null;
    }
    final token = await FirebaseMessaging.instance.getToken();
    if (token == null || token.isEmpty) return null;
    _lastToken = token;
    final targetTopic = (topic != null && topic.isNotEmpty) ? topic : defaultTopic;
    if (targetTopic.isNotEmpty) {
      await FirebaseMessaging.instance.subscribeToTopic(targetTopic);
    }
    final userId = SupaFlow.currentUser?.id;
    if (SupaFlow.ready && userId != null && userId.isNotEmpty) {
      await SupaFlow.client.from('push_tokens').upsert({
        'user_id': userId,
        'token': token,
        'platform': _platform,
        if (targetTopic.isNotEmpty) 'topics': <String>[targetTopic],
      }, onConflict: 'token');
    }
    return token;"#
            } else {
                r#"    final token = _lastToken;
    if (token == null || token.isEmpty) return null;
    final targetTopic = (topic != null && topic.isNotEmpty) ? topic : defaultTopic;
    final userId = SupaFlow.currentUser?.id;
    if (SupaFlow.ready && userId != null && userId.isNotEmpty) {
      await SupaFlow.client.from('push_tokens').upsert({
        'user_id': userId,
        'token': token,
        'platform': _platform,
        if (targetTopic.isNotEmpty) 'topics': <String>[targetTopic],
      }, onConflict: 'token');
    }
    return token;"#
            };
            let unregister_token = if use_fcm {
                "    final token = _lastToken ?? (!kIsWeb && Firebase.apps.isNotEmpty ? await FirebaseMessaging.instance.getToken() : null);\n"
            } else {
                "    final token = _lastToken;\n"
            };
            let unregister_fcm = if use_fcm {
                "    if (!kIsWeb && Firebase.apps.isNotEmpty) {\n      await FirebaseMessaging.instance.deleteToken();\n    }\n"
            } else {
                ""
            };
            let sub_fcm = if use_fcm {
                "    if (!kIsWeb && Firebase.apps.isNotEmpty) {\n      await FirebaseMessaging.instance.subscribeToTopic(topic);\n    }\n"
            } else {
                ""
            };
            let unsub_fcm = if use_fcm {
                "    if (!kIsWeb && Firebase.apps.isNotEmpty) {\n      await FirebaseMessaging.instance.unsubscribeFromTopic(topic);\n    }\n"
            } else {
                ""
            };
            format!(
                r#"{fcm_imports}import 'package:flutter/foundation.dart';
import '/backend/supabase/supabase.dart';

class AppPushService {{
  static const String defaultTopic = {default_topic};
  static String? _lastToken;
  static bool _autoRegistered = false;

  static String get _platform => kIsWeb
      ? 'web'
      : defaultTargetPlatform == TargetPlatform.iOS
          ? 'ios'
          : defaultTargetPlatform == TargetPlatform.android
              ? 'android'
              : 'other';

  static void initializeAutoRegistration() {{
    if (_autoRegistered || !SupaFlow.ready) return;
    _autoRegistered = true;
    SupaFlow.client.auth.onAuthStateChange.listen((state) {{
      if (state.session?.user != null) {{
        registerDeviceToken(askPermission: {auto_prompt});
      }}
    }});
    if (SupaFlow.currentUser != null) {{
      registerDeviceToken(askPermission: {auto_prompt});
    }}
  }}

  static Future<String?> setDeviceToken(String token, {{String? topic}}) async {{
    _lastToken = token;
    return registerDeviceToken(askPermission: false, topic: topic);
  }}

  static Future<String?> registerDeviceToken({{
    bool askPermission = true,
    String? topic,
  }}) async {{
{register_body}
  }}

  static Future<void> unregisterDeviceToken() async {{
{unregister_token}    if (SupaFlow.ready && token != null && token.isNotEmpty) {{
      await SupaFlow.client.from('push_tokens').delete().eq('token', token);
    }}
    _lastToken = null;
{unregister_fcm}  }}

  static Future<void> subscribeToTopic(String topic) async {{
    if (topic.isEmpty) return;
{sub_fcm}    final token = _lastToken;
    if (SupaFlow.ready && token != null && token.isNotEmpty) {{
      final rows = await SupaFlow.client.from('push_tokens').select('topics').eq('token', token);
      final current = rows.isNotEmpty && rows.first['topics'] is List
          ? List<String>.from((rows.first['topics'] as List).map((e) => e.toString()))
          : <String>[];
      if (!current.contains(topic)) {{
        current.add(topic);
        await SupaFlow.client.from('push_tokens').update({{'topics': current}}).eq('token', token);
      }}
    }}
  }}

  static Future<void> unsubscribeFromTopic(String topic) async {{
    if (topic.isEmpty) return;
{unsub_fcm}    final token = _lastToken;
    if (SupaFlow.ready && token != null && token.isNotEmpty) {{
      final rows = await SupaFlow.client.from('push_tokens').select('topics').eq('token', token);
      if (rows.isNotEmpty && rows.first['topics'] is List) {{
        final current = List<String>.from((rows.first['topics'] as List).map((e) => e.toString()));
        current.remove(topic);
        await SupaFlow.client.from('push_tokens').update({{'topics': current}}).eq('token', token);
      }}
    }}
  }}

  static Future<void> triggerPushNotification({{
    required String notificationTitle,
    required String notificationText,
    String? notificationImageUrl,
    List<String> userIds = const [],
    String initialPageName = '',
    DateTime? scheduledTime,
  }}) async {{
    if (!SupaFlow.ready) return;
    await SupaFlow.client.functions.invoke(
      'send-push-notification',
      body: <String, dynamic>{{
        'title': notificationTitle,
        'body': notificationText,
        if (notificationImageUrl != null && notificationImageUrl.isNotEmpty) 'image_url': notificationImageUrl,
        if (userIds.isNotEmpty) 'users': userIds,
        if (initialPageName.isNotEmpty) 'page': initialPageName,
        if (scheduledTime != null) 'scheduled_time': scheduledTime.toUtc().toIso8601String(),
      }},
    );
  }}

  static Future<void> cancelScheduledNotification(String notificationId) async {{
    if (!SupaFlow.ready || notificationId.isEmpty) return;
    await SupaFlow.client.from('push_notifications').delete().eq('id', notificationId);
  }}
}}
"#
            )
        }
        Some(PushExportMode::Appwrite) => {
            let use_fcm = push::uses_fcm_transport(p);
            let fcm_imports = if use_fcm {
                "import 'package:firebase_core/firebase_core.dart';\nimport 'package:firebase_messaging/firebase_messaging.dart';\n"
            } else {
                ""
            };
            let register_body = if use_fcm {
                r#"    if (kIsWeb || Firebase.apps.isEmpty) return null;
    if (askPermission) {
      await FirebaseMessaging.instance.requestPermission();
    }
    if (defaultTargetPlatform == TargetPlatform.iOS) {
      final apns = await FirebaseMessaging.instance.getAPNSToken();
      if (apns == null) return null;
    }
    final token = await FirebaseMessaging.instance.getToken();
    if (token == null || token.isEmpty) return null;
    _lastToken = token;
    final targetTopic = (topic != null && topic.isNotEmpty) ? topic : defaultTopic;
    if (targetTopic.isNotEmpty) {
      await FirebaseMessaging.instance.subscribeToTopic(targetTopic);
    }
    if (AppwriteBackend.configured) {
      try {
        final target = await AppwriteBackend.account.createPushTarget(
          targetId: ID.unique(),
          identifier: token,
        );
        _targetId = target.$id;
      } catch (_) {}
    }
    return token;"#
            } else {
                r#"    final token = _lastToken;
    if (token == null || token.isEmpty) return null;
    if (AppwriteBackend.configured) {
      try {
        final target = await AppwriteBackend.account.createPushTarget(
          targetId: ID.unique(),
          identifier: token,
        );
        _targetId = target.$id;
      } catch (_) {}
    }
    return token;"#
            };
            let unregister_fcm = if use_fcm {
                "    if (!kIsWeb && Firebase.apps.isNotEmpty) {\n      await FirebaseMessaging.instance.deleteToken();\n    }\n"
            } else {
                ""
            };
            let sub_fcm = if use_fcm {
                "    if (!kIsWeb && Firebase.apps.isNotEmpty) {\n      await FirebaseMessaging.instance.subscribeToTopic(topic);\n    }\n"
            } else {
                ""
            };
            let unsub_fcm = if use_fcm {
                "    if (!kIsWeb && Firebase.apps.isNotEmpty) {\n      await FirebaseMessaging.instance.unsubscribeFromTopic(topic);\n    }\n"
            } else {
                ""
            };
            format!(
                r#"import 'dart:convert';
{fcm_imports}import 'package:flutter/foundation.dart';
import '/backend/appwrite/appwrite.dart';

class AppPushService {{
  static const String defaultTopic = {default_topic};
  static String? _lastToken;
  static String? _targetId;
  static bool _autoRegistered = false;

  static void initializeAutoRegistration() {{
    if (_autoRegistered || !AppwriteBackend.configured) return;
    _autoRegistered = true;
    Future<void>(() async {{
      try {{
        await AppwriteBackend.account.get();
        await registerDeviceToken(askPermission: {auto_prompt});
      }} catch (_) {{}}
    }});
  }}

  static Future<String?> setDeviceToken(String token, {{String? topic}}) async {{
    _lastToken = token;
    return registerDeviceToken(askPermission: false, topic: topic);
  }}

  static Future<String?> registerDeviceToken({{
    bool askPermission = true,
    String? topic,
  }}) async {{
{register_body}
  }}

  static Future<void> unregisterDeviceToken() async {{
    if (AppwriteBackend.configured && _targetId != null && _targetId!.isNotEmpty) {{
      try {{
        await AppwriteBackend.account.deletePushTarget(targetId: _targetId!);
      }} catch (_) {{}}
    }}
    _targetId = null;
    _lastToken = null;
{unregister_fcm}  }}

  static Future<void> subscribeToTopic(String topic) async {{
    if (topic.isEmpty) return;
{sub_fcm}    if (AppwriteBackend.configured) {{
      await AppwriteBackend.executeFunction(
        'send-push-notification',
        body: jsonEncode(<String, dynamic>{{
          'action': 'subscribe',
          'topic': topic,
          if (_targetId != null) 'target_id': _targetId,
        }}),
      );
    }}
  }}

  static Future<void> unsubscribeFromTopic(String topic) async {{
    if (topic.isEmpty) return;
{unsub_fcm}    if (AppwriteBackend.configured) {{
      await AppwriteBackend.executeFunction(
        'send-push-notification',
        body: jsonEncode(<String, dynamic>{{
          'action': 'unsubscribe',
          'topic': topic,
          if (_targetId != null) 'target_id': _targetId,
        }}),
      );
    }}
  }}

  static Future<void> triggerPushNotification({{
    required String notificationTitle,
    required String notificationText,
    String? notificationImageUrl,
    List<String> userIds = const [],
    String initialPageName = '',
    DateTime? scheduledTime,
  }}) async {{
    if (!AppwriteBackend.configured) return;
    await AppwriteBackend.executeFunction(
      'send-push-notification',
      body: jsonEncode(<String, dynamic>{{
        'title': notificationTitle,
        'body': notificationText,
        if (notificationImageUrl != null && notificationImageUrl.isNotEmpty) 'image_url': notificationImageUrl,
        if (userIds.isNotEmpty) 'users': userIds,
        if (initialPageName.isNotEmpty) 'page': initialPageName,
        if (scheduledTime != null) 'scheduled_time': scheduledTime.toUtc().toIso8601String(),
      }}),
    );
  }}

  static Future<void> cancelScheduledNotification(String notificationId) async {{
    if (!AppwriteBackend.configured || notificationId.isEmpty) return;
    await AppwriteBackend.executeFunction(
      'send-push-notification',
      body: jsonEncode(<String, dynamic>{{'action': 'cancel', 'id': notificationId}}),
    );
  }}
}}
"#
            )
        }
        None => String::new(),
    }
}

const PUSH_FUNCTIONS: &str = r#"const functions = require("firebase-functions/v1");
const admin = require("firebase-admin");

if (!admin.apps.length) admin.initializeApp();
const firestore = admin.firestore();
const kUsersCollection = USERS_COLLECTION;

// The original's sendPushNotificationsTrigger: a new ff_push_notifications document is sent to its users' devices.
exports.sendPushNotificationsTrigger = functions.firestore
  .document("ff_push_notifications/{id}")
  .onCreate(async (snapshot) => {
    const data = snapshot.data();
    const title = data.notification_title || "";
    const body = data.notification_text || "";
    if (title === "" || body === "") {
      await snapshot.ref.update({ status: "failed" });
      return;
    }
    const userRefs = (data.user_refs || "").split(",").filter((r) => r !== "");
    const tokenDocs = userRefs.length
      ? (await Promise.all(userRefs.map((r) => firestore.doc(r).collection("fcm_tokens").get()))).flatMap((s) => s.docs)
      : (await firestore.collectionGroup("fcm_tokens").get()).docs.filter((d) => d.ref.parent.parent.parent.id === kUsersCollection);
    const tokens = [...new Set(tokenDocs.map((d) => d.data().fcm_token).filter((t) => t))];
    for (let i = 0; i < tokens.length; i += 500) {
      await admin.messaging().sendEachForMulticast({
        tokens: tokens.slice(i, i + 500),
        notification: { title, body, ...(data.notification_image_url && { imageUrl: data.notification_image_url }) },
        data: { initialPageName: data.initial_page_name || "", parameterData: data.parameter_data || "" },
        android: { notification: { sound: data.notification_sound || "default" } },
        apns: { payload: { aps: { sound: data.notification_sound || "default" } } },
      });
    }
    await snapshot.ref.update({ status: "succeeded", num_sent: tokens.length });
  });
"#;

const STRIPE_JS: &str = r#"const functions = require("firebase-functions/v1");
const stripeModule = require("stripe");

// Credentials (Settings › Stripe)
const kStripeSecretKey = SECRET_KEY;

const secretKey = () => kStripeSecretKey;

/**
 * The original's Stripe Cloud Functions (pool 0xb1ac0…0xb1ae0).
 */
exports.initStripePayment = functions.https.onCall(async (data, context) => {
  if (!context.auth) {
    return "Unauthenticated calls are not allowed.";
  }
  return await initPayment(data, true);
});

exports.initStripeTestPayment = functions.https.onCall(async (data, context) => {
  if (!context.auth) {
    return "Unauthenticated calls are not allowed.";
  }
  return await initPayment(data, false);
});

async function initPayment(data, isProd) {
  try {
    const stripe = new stripeModule.Stripe(secretKey(isProd), {
      apiVersion: "2020-08-27",
    });

    const customers = await stripe.customers.list({
      email: data.email,
      limit: 1,
    });
    var customer = customers.data[0];
    if (!customer) {
      customer = await stripe.customers.create({
        email: data.email,
        ...(data.name && { name: data.name }),
      });
    }

    const ephemeralKey = await stripe.ephemeralKeys.create(
      { customer: customer.id },
      { apiVersion: "2020-08-27" }
    );
    const paymentIntent = await stripe.paymentIntents.create({
      amount: data.amount,
      currency: data.currency,
      customer: customer.id,
      ...(data.description && { description: data.description }),
    });

    return {
      paymentId: paymentIntent.id,
      paymentIntent: paymentIntent.client_secret,
      ephemeralKey: ephemeralKey.secret,
      customer: customer.id,
      success: true,
    };
  } catch (error) {
    console.log(`Error: ${error}`);
    return { success: false, error: userFacingMessage(error) };
  }
}

/**
 * Sanitize the error message for the user.
 */
function userFacingMessage(error) {
  return error.type
    ? error.message
    : "An error occurred, developers have been alerted";
}
"#;

const BRAINTREE_DART: &str = r#"import '../cloud_functions/cloud_functions.dart';

final _isProd = PROD;

// The Braintree tokenization key (Settings › Braintree).
const _kTokenizationKey = TOKENIZATION_KEY;

String braintreeClientToken() => _kTokenizationKey;

class PaymentResponse {
  const PaymentResponse({this.transactionId, this.errorMessage});
  final String? transactionId;
  final String? errorMessage;
}

/// The original's processBraintreePayment: the project's processBraintreePayment Cloud Function (functions/braintree.js).
Future<PaymentResponse> processBraintreePayment(
  double amount,
  String nonce, [
  String? deviceData,
]) async {
  final response = await makeCloudCall(
    _isProd ? 'processBraintreePayment' : 'processBraintreeTestPayment',
    {
      'amount': amount,
      'paymentNonce': nonce,
      if (deviceData != null) 'deviceData': deviceData,
    },
  );
  if (response.containsKey('error') || !response.containsKey('transactionId')) {
    return PaymentResponse(errorMessage: (response['error'] ?? 'Error processing payment.').toString());
  }
  return PaymentResponse(transactionId: response['transactionId'] as String?);
}
"#;

const BRAINTREE_JS: &str = r#"const functions = require("firebase-functions/v1");
const braintree = require("braintree");

// Credentials (Settings › Braintree)
const kMerchantId = MERCHANT_ID;
const kPublicKey = PUBLIC_KEY;
const kPrivateKey = PRIVATE_KEY;

/**
 * The original's Braintree Cloud Functions (pool 0xb1ae8…0xb1b30).
 */
exports.processBraintreePayment = functions.https.onCall(
  async (data, context) => {
    if (!context.auth) {
      return "Unauthenticated calls are not allowed.";
    }
    return await processTransaction(data.amount, data.paymentNonce, data.deviceData, true);
  }
);

exports.processBraintreeTestPayment = functions.https.onCall(
  async (data, context) => {
    if (!context.auth) {
      return "Unauthenticated calls are not allowed.";
    }
    return await processTransaction(data.amount, data.paymentNonce, data.deviceData, false);
  }
);

async function processTransaction(amount, paymentNonce, deviceData, isProd) {
  const gateway = new braintree.BraintreeGateway({
    environment: IS_PROD ? braintree.Environment.Production : braintree.Environment.Sandbox,
    merchantId: kMerchantId,
    publicKey: kPublicKey,
    privateKey: kPrivateKey,
  });
  return await gateway.transaction
    .sale({
      amount,
      paymentMethodNonce: paymentNonce,
      deviceData,
      options: {
        submitForSettlement: true,
      },
    })
    .then(
      (result) => {
        return result.success
          ? { transactionId: result.transaction.id }
          : { error: "Error processing payment." };
      },
      async (error) => {
        console.log(`Error: ${error}`);
        return { error: userFacingMessage(error) };
      }
    );
}

/**
 * Sanitize the error message for the user.
 */
function userFacingMessage(error) {
  return error.type
    ? error.message
    : "An error occurred, developers have been alerted";
}
"#;

const RAZORPAY: &str = r#"import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:razorpay_flutter/razorpay_flutter.dart';

// The Razorpay key id (Settings › Razorpay).
const _kRazorpayKeyId = KEY_ID;

/// The original's processRazorpayPayment: Razorpay's checkout, the payment id given to onReceivedResponse.
Future processRazorpayPayment(
  BuildContext context, {
  required num amount,
  required String currency,
  String? receipt,
  String? description,
  String? userName,
  String? userEmail,
  String? userContact,
  required void Function(String paymentId) onReceivedResponse,
}) async {
  if (kIsWeb) {
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Razorpay payments are not supported on the web in this app.')));
    return;
  }
  final razorpay = Razorpay();
  razorpay.on(Razorpay.EVENT_PAYMENT_SUCCESS, (PaymentSuccessResponse response) {
    onReceivedResponse(response.paymentId ?? '');
    razorpay.clear();
  });
  razorpay.on(Razorpay.EVENT_PAYMENT_ERROR, (PaymentFailureResponse response) {
    if (context.mounted) {
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Error: ${response.message ?? response.code}')));
    }
    razorpay.clear();
  });
  razorpay.open({
    'key': _kRazorpayKeyId,
    'amount': amount.round(),
    'currency': currency,
    if (description != null) 'description': description,
    'prefill': {
      if (userContact != null) 'contact': userContact,
      if (userEmail != null) 'email': userEmail,
    },
  });
}
"#;

const REVENUE_CAT: &str = r#"import 'package:flutter/foundation.dart';
import 'package:purchases_flutter/purchases_flutter.dart';

/// The offerings RevenueCat returned last.
Offerings? offerings;

/// The original's revenue_cat util, as the RevenueCat actions call it (pool 0x6aa48…0x6ab28).
Future loadOfferings() async {
  try {
    offerings = await Purchases.getOfferings();
  } catch (e) {
    debugPrint('Unable to load offerings: $e');
  }
}

/// Purchases the package of the current offering; whether it went through.
Future<bool> purchasePackage(String package) async {
  if (offerings == null) {
    await loadOfferings();
  }
  final match = offerings?.current?.availablePackages.where((p) => p.identifier == package).firstOrNull;
  if (match == null) {
    return false;
  }
  try {
    await Purchases.purchase(PurchaseParams.package(match));
    return true;
  } catch (e) {
    debugPrint('Unable to purchase package: $e');
    return false;
  }
}

Future restorePurchases() async {
  try {
    await Purchases.restorePurchases();
  } catch (e) {
    debugPrint('Unable to restore purchases: $e');
  }
}

Future<bool?> isEntitled(String entitlementId) async {
  try {
    final info = await Purchases.getCustomerInfo();
    return info.entitlements.active.containsKey(entitlementId);
  } catch (_) {
    return null;
  }
}
"#;

const ADMOB: &str = r#"import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:google_mobile_ads/google_mobile_ads.dart';

InterstitialAd? _interstitialAd;
Completer<bool>? _interstitialLoaded;
bool _initialized = false;

/// The original's admob util (loadInterstitialAd, showInterstitialAd).
void loadInterstitialAd(String androidAdUnitId, String iosAdUnitId, bool showTestAds) {
  if (kIsWeb) return;
  final loaded = Completer<bool>();
  _interstitialLoaded = loaded;
  final adUnitId = showTestAds
      ? (defaultTargetPlatform == TargetPlatform.iOS ? 'ca-app-pub-3940256099942544/4411468910' : 'ca-app-pub-3940256099942544/1033173712')
      : (defaultTargetPlatform == TargetPlatform.iOS ? iosAdUnitId : androidAdUnitId);
  Future<void>(() async {
    if (!_initialized) {
      await MobileAds.instance.initialize();
      _initialized = true;
    }
    await InterstitialAd.load(
      adUnitId: adUnitId,
      request: const AdRequest(),
      adLoadCallback: InterstitialAdLoadCallback(
        onAdLoaded: (ad) {
          _interstitialAd = ad;
          loaded.complete(true);
        },
        onAdFailedToLoad: (error) {
          debugPrint('Interstitial ad failed to load: $error');
          loaded.complete(false);
        },
      ),
    );
  });
}

Future<bool> showInterstitialAd() async {
  final loaded = await (_interstitialLoaded?.future ?? Future.value(false));
  final ad = _interstitialAd;
  if (!loaded || ad == null) {
    return false;
  }
  _interstitialAd = null;
  await ad.show();
  return true;
}
"#;

const GEMINI: &str = r#"import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:google_generative_ai/google_generative_ai.dart';

// API keys can be restricted per platform in the Google Cloud console.
// Android and iOS use their own keys when configured. All other platforms,
// including desktop, use the web key.
const _kGeminiWebApiKey = WEB_KEY;
const _kGeminiAndroidApiKey = ANDROID_KEY;
const _kGeminiIosApiKey = IOS_KEY;

String get _kGeminiApiKey {
  if (!kIsWeb && defaultTargetPlatform == TargetPlatform.android && _kGeminiAndroidApiKey.isNotEmpty) {
    return _kGeminiAndroidApiKey;
  }
  if (!kIsWeb && defaultTargetPlatform == TargetPlatform.iOS && _kGeminiIosApiKey.isNotEmpty) {
    return _kGeminiIosApiKey;
  }
  return _kGeminiWebApiKey;
}

/// The original's geminiGenerateText (lib/backend/gemini/gemini.dart).
Future<String?> geminiGenerateText(
  BuildContext context,
  String prompt,
) async {
  final model = GenerativeModel(model: 'gemini-1.5-pro', apiKey: _kGeminiApiKey);
  final content = [Content.text(prompt)];

  try {
    final response = await model.generateContent(content);
    return response.text;
  } catch (e) {
    if (context.mounted) {
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
    }
    return null;
  }
}

Future<String?> geminiCountTokens(
  BuildContext context,
  String prompt,
) async {
  final model = GenerativeModel(model: 'gemini-1.5-pro', apiKey: _kGeminiApiKey);
  final content = [Content.text(prompt)];

  try {
    final response = await model.countTokens(content);
    return response.totalTokens.toString();
  } catch (e) {
    if (context.mounted) {
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
    }
    return null;
  }
}
"#;

const AI_AGENT: &str = r#"import 'package:flutter/material.dart';

import '../cloud_functions/cloud_functions.dart';

void _error(BuildContext context, Object message) {
  if (!context.mounted) return;
  ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message.toString())));
}

/// The original's callAiAgent: the agent's Cloud Function (functions/ai_agents.js) answers the prompt.
Future<String?> callAiAgent({
  required BuildContext context,
  required String prompt,
  required String threadId,
  required String agentCloudFunctionName,
  required String provider,
  required String responseType,
}) async {
  final response = await makeCloudCall(agentCloudFunctionName, {
    'prompt': prompt,
    'threadId': threadId,
    'provider': provider,
    'responseType': responseType,
  });
  if (response['error'] != null || response['text'] == null) {
    _error(context, response['error'] ?? 'The AI agent did not answer.');
    return null;
  }
  return response['text'] as String;
}

Future<String?> _media(BuildContext context, String function, Map<String, dynamic> input) async {
  final response = await makeCloudCall(function, input);
  if (response['error'] != null || response['url'] == null) {
    _error(context, response['error'] ?? 'The agent did not answer.');
    return null;
  }
  return response['url'] as String;
}

/// The original's media agents: an image, a video or speech made by the project's Cloud Functions, and the URL of the
/// file they stored in Firebase Storage; a transcription of an audio file.
Future<String?> callImageGenAgent({required BuildContext context, required String prompt}) =>
    _media(context, 'generateImage', {'prompt': prompt});

Future<String?> callVideoGenAgent({required BuildContext context, required String prompt}) =>
    _media(context, 'generateVideo', {'prompt': prompt});

Future<String?> callTtsAgent({required BuildContext context, required String text}) =>
    _media(context, 'generateSpeech', {'text': text});

Future<String?> callSttAgent({required BuildContext context, required String audioUrl}) async {
  final response = await makeCloudCall('transcribeAudio', {'audioUrl': audioUrl});
  if (response['error'] != null || response['text'] == null) {
    _error(context, response['error'] ?? 'The agent did not answer.');
    return null;
  }
  return response['text'] as String;
}
"#;

const AI_JS: &str = r#"const functions = require("firebase-functions/v1");
const admin = require("firebase-admin");

if (!admin.apps.length) admin.initializeApp();

// The providers' keys: firebase functions:secrets:set OPENAI_API_KEY / ANTHROPIC_API_KEY / GEMINI_API_KEY.
const secrets = ["OPENAI_API_KEY", "ANTHROPIC_API_KEY", "GEMINI_API_KEY"];
const callable = (handler) =>
  functions.runWith({ secrets, timeoutSeconds: 540 }).https.onCall(async (data, context) => {
    if (!context.auth) {
      return { error: "Unauthenticated calls are not allowed." };
    }
    try {
      return await handler(data);
    } catch (e) {
      console.log(`Error: ${e}`);
      return { error: `${e}` };
    }
  });

async function json(url, options) {
  const response = await fetch(url, options);
  const body = await response.json();
  if (!response.ok) throw new Error(JSON.stringify(body));
  return body;
}

async function store(bytes, contentType, extension) {
  const file = admin.storage().bucket().file(`generated/${Date.now()}.${extension}`);
  await file.save(Buffer.from(bytes), { contentType });
  await file.makePublic();
  return file.publicUrl();
}

const openAi = (path, body) =>
  fetch(`https://api.openai.com/v1/${path}`, {
    method: "POST",
    headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}`, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });

/** An AI agent of the project: its provider answers the prompt with the agent's settings. */
function agentFunction(agent) {
  return callable(async (data) => {
    if (agent.provider === "ANTHROPIC") {
      const body = await json("https://api.anthropic.com/v1/messages", {
        method: "POST",
        headers: { "x-api-key": process.env.ANTHROPIC_API_KEY, "anthropic-version": "2023-06-01", "content-type": "application/json" },
        body: JSON.stringify({ model: agent.model, max_tokens: agent.maxTokens, temperature: agent.temperature, system: agent.system, messages: [{ role: "user", content: data.prompt }] }),
      });
      return { text: body.content.map((c) => c.text || "").join("") };
    }
    if (agent.provider === "GOOGLE") {
      const body = await json(`https://generativelanguage.googleapis.com/v1beta/models/${agent.model}:generateContent?key=${process.env.GEMINI_API_KEY}`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ systemInstruction: { parts: [{ text: agent.system }] }, contents: [{ role: "user", parts: [{ text: data.prompt }] }], generationConfig: { temperature: agent.temperature, maxOutputTokens: agent.maxTokens } }),
      });
      return { text: body.candidates[0].content.parts.map((p) => p.text || "").join("") };
    }
    const response = await openAi("chat/completions", { model: agent.model, temperature: agent.temperature, max_tokens: agent.maxTokens, messages: [{ role: "system", content: agent.system }, { role: "user", content: data.prompt }] });
    const body = await response.json();
    if (!response.ok) throw new Error(JSON.stringify(body));
    return { text: body.choices[0].message.content };
  });
}

exports.generateImage = callable(async (data) => {
  const response = await openAi("images/generations", { model: "gpt-image-1", prompt: data.prompt });
  const body = await response.json();
  if (!response.ok) throw new Error(JSON.stringify(body));
  return { url: await store(Buffer.from(body.data[0].b64_json, "base64"), "image/png", "png") };
});

exports.generateSpeech = callable(async (data) => {
  const response = await openAi("audio/speech", { model: "gpt-4o-mini-tts", voice: "alloy", input: data.text });
  if (!response.ok) throw new Error(await response.text());
  return { url: await store(await response.arrayBuffer(), "audio/mpeg", "mp3") };
});

exports.transcribeAudio = callable(async (data) => {
  const audio = await fetch(data.audioUrl);
  const form = new FormData();
  form.append("model", "whisper-1");
  form.append("file", new Blob([await audio.arrayBuffer()]), "audio.m4a");
  const body = await json("https://api.openai.com/v1/audio/transcriptions", { method: "POST", headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}` }, body: form });
  return { text: body.text };
});

exports.generateVideo = callable(async (data) => {
  const create = await json("https://api.openai.com/v1/videos", {
    method: "POST",
    headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}`, "Content-Type": "application/json" },
    body: JSON.stringify({ model: "sora-2", prompt: data.prompt }),
  });
  let video = create;
  while (video.status === "queued" || video.status === "in_progress") {
    await new Promise((r) => setTimeout(r, 5000));
    video = await json(`https://api.openai.com/v1/videos/${create.id}`, { headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}` } });
  }
  if (video.status !== "completed") throw new Error(`Video generation ${video.status}`);
  const content = await fetch(`https://api.openai.com/v1/videos/${create.id}/content`, { headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}` } });
  return { url: await store(await content.arrayBuffer(), "video/mp4", "mp4") };
});

"#;

const ONESIGNAL_JS: &str = r#"const functions = require("firebase-functions/v1");
const axios = require("axios");

// Credentials (Settings › OneSignal)
const kOneSignalAppId = APP_ID;
const kOneSignalApiKey = API_KEY;
const kOneSignalUsageHeader = "FlutterFlow | Partner Integration";

/**
 * The original's OneSignal Cloud Functions: the signed-in user added to the app's OneSignal users (with their email and
 * SMS subscriptions and tags), or deleted.
 */
exports.addUser = functions.https.onCall(async (data, context) => {
  if (!context.auth || context.auth.uid != data.user_id) {
    return "Unauthenticated calls are not allowed.";
  }
  const user = {
    identity: { external_id: data.user_id },
    properties: { tags: data.tags || {} },
    subscriptions: data.subscriptions || [],
  };
  const response = await axios.post(`https://api.onesignal.com/apps/${kOneSignalAppId}/users`, user, {
    headers: { Authorization: `Key ${kOneSignalApiKey}`, "OneSignal-Usage": kOneSignalUsageHeader },
  });
  return response.data;
});

exports.deleteUser = functions.https.onCall(async (data, context) => {
  if (!context.auth || context.auth.uid != data.user_id) {
    return "Unauthenticated calls are not allowed.";
  }
  const url = `https://api.onesignal.com/apps/${kOneSignalAppId}/users/by/external_id/${data.user_id}`;
  await axios.delete(url, {
    headers: { Authorization: `Key ${kOneSignalApiKey}`, "OneSignal-Usage": kOneSignalUsageHeader },
  });
  return "User deleted.";
});
"#;

const SUPABASE_UPLOADS: &str = r#"import '/backend/supabase/supabase.dart';
import '/«support_dir»/upload_data.dart';

/// The original's uploadSupabaseStorageFiles (pool, the Supabase storage template).
Future<List<String>> uploadSupabaseStorageFiles({
  required String bucketName,
  required List<SelectedFile> selectedFiles,
}) =>
    Future.wait(
      selectedFiles.map(
        (media) => uploadSupabaseStorageFile(
          bucketName: bucketName,
          selectedFile: media,
        ),
      ),
    );

Future<String> uploadSupabaseStorageFile({
  required String bucketName,
  required SelectedFile selectedFile,
}) async {
  final storageBucket = SupaFlow.client.storage.from(bucketName);
  await storageBucket.uploadBinary(
    selectedFile.storagePath,
    selectedFile.bytes,
    fileOptions: const FileOptions(contentType: null, upsert: true),
  );
  // A private bucket gives a signed URL, a public one its public URL (Project Settings › Backend › Supabase).
  return SupaFlow.fileUrl(selectedFile.storagePath, bucket: bucketName);
}
"#;

pub const MEDIA_UPLOAD: &str = r#"
/// The URLs of the uploaded files, by the Upload/Save Media action's output (Clear Uploaded Data forgets them).
final Map<String, String> «uploaded_file_urls» = {};

enum MediaSource { photoGallery, videoGallery, camera }

class SelectedFile {
  const SelectedFile({required this.storagePath, required this.bytes, this.originalFilename = ''});
  final String storagePath;
  final Uint8List bytes;
  final String originalFilename;
}

String _uploadPathPrefix() => 'users/${«upload_user_id»()}/uploads';

Future<List<SelectedFile>?> selectMedia({
  double? maxWidth,
  double? maxHeight,
  int? imageQuality,
  bool isVideo = false,
  MediaSource mediaSource = MediaSource.camera,
  bool multiImage = false,
}) async {
  final picker = ImagePicker();
  final source = mediaSource == MediaSource.camera ? ImageSource.camera : ImageSource.gallery;
  final List<XFile> picked;
  if (isVideo) {
    final video = await picker.pickVideo(source: source);
    picked = video == null ? [] : [video];
  } else if (multiImage) {
    picked = await picker.pickMultiImage(maxWidth: maxWidth, maxHeight: maxHeight, imageQuality: imageQuality);
  } else {
    final image = await picker.pickImage(source: source, maxWidth: maxWidth, maxHeight: maxHeight, imageQuality: imageQuality);
    picked = image == null ? [] : [image];
  }
  if (picked.isEmpty) {
    return null;
  }
  return Future.wait(picked.map((file) async {
    final extension = file.name.contains('.') ? file.name.split('.').last : (isVideo ? 'mp4' : 'jpg');
    return SelectedFile(
      storagePath: '${_uploadPathPrefix()}/${DateTime.now().microsecondsSinceEpoch}.$extension',
      bytes: await file.readAsBytes(),
      originalFilename: file.name,
    );
  }));
}

Future<List<SelectedFile>?> selectMediaWithSourceBottomSheet({
  required BuildContext context,
  double? maxWidth,
  double? maxHeight,
  int? imageQuality,
  required bool allowPhoto,
  bool allowVideo = false,
}) async {
  final choice = await showModalBottomSheet<MediaSource>(
    context: context,
    builder: (context) => SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const ListTile(title: Text('Choose Source', textAlign: TextAlign.center)),
          if (allowPhoto)
            ListTile(title: Text(allowVideo ? 'Gallery (Photo)' : 'Gallery'), onTap: () => Navigator.pop(context, MediaSource.photoGallery)),
          if (allowVideo)
            ListTile(title: Text(allowPhoto ? 'Gallery (Video)' : 'Gallery'), onTap: () => Navigator.pop(context, MediaSource.videoGallery)),
          ListTile(title: const Text('Camera'), onTap: () => Navigator.pop(context, MediaSource.camera)),
        ],
      ),
    ),
  );
  if (choice == null) {
    return null;
  }
  return selectMedia(
    maxWidth: maxWidth,
    maxHeight: maxHeight,
    imageQuality: imageQuality,
    isVideo: choice == MediaSource.videoGallery || (choice == MediaSource.camera && allowVideo && !allowPhoto),
    mediaSource: choice,
  );
}

bool validateFileFormat(String filePath, BuildContext context) {
  const allowed = ['jpg', 'jpeg', 'png', 'gif', 'webp', 'heic', 'mp4', 'mov', 'm4v'];
  if (allowed.contains(filePath.split('.').last.toLowerCase())) {
    return true;
  }
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text('Invalid file format: ${filePath.split('.').last}')));
  return false;
}
"#;
