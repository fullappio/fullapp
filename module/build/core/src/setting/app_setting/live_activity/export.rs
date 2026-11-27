//! Live Activities in the exported app: what Settings › Live Activities adds to the code, as FlutterFlow does for its
//! « Start / Update / End Live Activity » actions.
//!
//! No package does it here (pub.dev's `live_activities` isn't in the offline cache): the app talks to its own native
//! code on the `live_activities` method channel.
//! - `lib/live_activities/live_activities.dart`: the activities set up (name, template, channel, accent, icon) and the
//!   `LiveActivities` service: `start(name, data)` → its id, `update(id, data)`, `end(id)`, `endAll()`.
//! - iOS (16.2+): the channel's handler in AppDelegate.swift (ActivityKit's `Activity.request`, `update`, `end`),
//!   `NSSupportsLiveActivities` in Info.plist, and the widget extension `ios/LiveActivitiesWidget/` (the attributes,
//!   the Lock Screen view and the Dynamic Island of each template, in the activity's accent, its icon in the
//!   extension's asset catalog), the extension being a « Widget Extension » target of Runner.xcodeproj that Runner
//!   embeds (`xcode_with_widget`, once). A new export into the same folder adds what the files lack (`patch_native`).
//! - Android: an ongoing notification per card in the activity's channel (Android Channel Name, else its name), its
//!   progress, countdown or line, coloured with the accent, asking to be promoted (a Live Update on Android 16);
//!   POST_NOTIFICATIONS in the manifest, asked for on Android 13+ when a card starts.
use super::{accent_rgba, activities, LiveActivity};
use crate::export::codegen::CodeFile;
use crate::core::model::Project;

/// The Dart file of the service.
pub const SERVICE: &str = "lib/live_activities/live_activities.dart";
pub const WIDGET_DIR: &str = "ios/LiveActivitiesWidget";
/// The method channel the app and its native code share.
pub const CHANNEL: &str = "live_activities";

fn dart(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// The icon's name in the iOS asset catalog and among Android's drawables (`live_activity_icon_<n>`), when it has one.
pub fn icon_name(index: usize, a: &LiveActivity) -> Option<String> {
    (!a.icon.trim().is_empty()).then(|| format!("live_activity_icon_{index}"))
}
fn icon_extension(a: &LiveActivity) -> String {
    let e = std::path::Path::new(&a.icon).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if e == "jpg" || e == "jpeg" { "jpg".into() } else { "png".into() }
}
/// An activity's accent as Flutter's ARGB integer, None when unset.
pub fn accent_argb(p: &Project, a: &LiveActivity) -> Option<u32> {
    accent_rgba(p, &a.accent).map(|c| (c[3] as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32)
}

/// lib/live_activities/live_activities.dart.
pub fn service(p: &Project) -> String {
    let list = activities(p);
    let mut configs = String::new();
    for (i, a) in list.iter().enumerate() {
        // Two activities of one name (an error of the issues panel): the first is the one the service starts.
        if list[..i].iter().any(|b| b.name == a.name) { continue; }
        let template = a.template.name().to_lowercase();
        let mut fields = format!("    name: {},\n    template: LiveActivityTemplate.{template},\n    channelName: {},\n", dart(&a.name), dart(a.channel_name()));
        if !a.description.trim().is_empty() { fields.push_str(&format!("    description: {},\n", dart(&a.description))); }
        if let Some(c) = accent_argb(p, a) { fields.push_str(&format!("    accentColor: Color(0x{c:08X}),\n")); }
        if let Some(icon) = icon_name(i, a) { fields.push_str(&format!("    icon: {},\n", dart(&icon))); }
        configs.push_str(&format!("  {}: LiveActivityConfig(\n{fields}  ),\n", dart(&a.name)));
    }
    format!(r#"// The live activities of Settings > Live Activities, and the service that shows them: ActivityKit on iOS 16.2
// and later (the LiveActivitiesWidget extension), an ongoing notification on Android (a Live Update on Android 16).
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

/// What a live activity's card shows. The data each one reads:
/// - progress: `title`, `status`, `progress` (0 to 1)
/// - countdown: `title`, `status`, `endTime` (a DateTime)
/// - score: `homeName`, `homeScore`, `awayName`, `awayScore`, `status`
/// - queue: `position`, `title`, `wait`
enum LiveActivityTemplate {{ progress, countdown, score, queue }}

class LiveActivityConfig {{
  const LiveActivityConfig({{
    required this.name,
    required this.template,
    required this.channelName,
    this.description,
    this.accentColor,
    this.icon,
  }});

  final String name;
  final LiveActivityTemplate template;

  /// Android's notification channel.
  final String channelName;
  final String? description;
  final Color? accentColor;

  /// The icon's name in the iOS extension's asset catalog and among Android's drawables.
  final String? icon;
}}

/// The live activities set up for the app, by name.
final Map<String, LiveActivityConfig> liveActivityConfigs = {{
{configs}}};

/// Starts, updates and ends the app's live activities.
class LiveActivities {{
  LiveActivities._();

  static const MethodChannel _channel = MethodChannel('{CHANNEL}');
  static final Map<String, LiveActivityConfig> _started = {{}};

  /// Whether this platform shows live activities (iOS and Android).
  static bool get isSupported =>
      !kIsWeb &&
      (defaultTargetPlatform == TargetPlatform.iOS ||
          defaultTargetPlatform == TargetPlatform.android);

  /// Starts the card of the live activity named [name] with [data]; its id, or null when it couldn't start (an
  /// unknown name, live activities turned off on the device, another platform).
  static Future<String?> start(String name, Map<String, Object?> data) async {{
    final config = liveActivityConfigs[name];
    if (config == null || !isSupported) {{
      return null;
    }}
    try {{
      final id = await _channel.invokeMethod<String>('start', _arguments(config, null, data));
      if (id != null) {{
        _started[id] = config;
      }}
      return id;
    }} on PlatformException catch (e) {{
      debugPrint('Live activity "$name" did not start: ${{e.message}}');
      return null;
    }}
  }}

  /// Shows [data] on the started card [id].
  static Future<void> update(String id, Map<String, Object?> data) async {{
    final config = _started[id];
    if (config == null || !isSupported) {{
      return;
    }}
    await _channel.invokeMethod<void>('update', _arguments(config, id, data));
  }}

  /// Ends the card [id], showing [data] last when given.
  static Future<void> end(String id, {{Map<String, Object?>? data}}) async {{
    final config = _started.remove(id);
    if (config == null || !isSupported) {{
      return;
    }}
    await _channel.invokeMethod<void>('end', _arguments(config, id, data ?? const {{}}));
  }}

  /// Ends every card the app started.
  static Future<void> endAll() async {{
    _started.clear();
    if (!isSupported) {{
      return;
    }}
    await _channel.invokeMethod<void>('endAll');
  }}

  static Map<String, Object?> _arguments(
    LiveActivityConfig config,
    String? id,
    Map<String, Object?> data,
  ) =>
      {{
        'id': id,
        'name': config.name,
        'template': config.template.name,
        'channel': config.channelName,
        'accentColor': config.accentColor?.toARGB32(),
        'icon': config.icon,
        'data': data.map((key, value) => MapEntry(
              key,
              value is DateTime
                  ? value.millisecondsSinceEpoch.toString()
                  : '${{value ?? ''}}',
            )),
      }};
}}
"#)
}

// ------------------------------------------------------------------------------------------------ iOS

/// The attributes both the app and its widget extension declare (ActivityKit matches them by type).
const ATTRIBUTES: &str = r#"@available(iOS 16.1, *)
struct LiveActivityAttributes: ActivityAttributes {
  public struct ContentState: Codable, Hashable {
    /// What the card shows (lib/live_activities/live_activities.dart lists each template's keys).
    var values: [String: String]
  }

  var name: String
  /// progress, countdown, score or queue.
  var template: String
  /// The accent as ARGB, 0 for the default.
  var accentColor: Int
  /// The icon's name in the extension's asset catalog, "" for none.
  var icon: String
}
"#;

/// What AppDelegate.swift adds: the channel's handler on ActivityKit.
fn app_delegate_handler() -> String {
    format!(r#"
// Live Activities (Settings > Live Activities): the `{CHANNEL}` channel of lib/live_activities/live_activities.dart.
{ATTRIBUTES}
enum LiveActivitiesHandler {{
  static func register(with messenger: FlutterBinaryMessenger) {{
    let channel = FlutterMethodChannel(name: "{CHANNEL}", binaryMessenger: messenger)
    channel.setMethodCallHandler {{ call, result in handle(call, result: result) }}
  }}

  static func handle(_ call: FlutterMethodCall, result: @escaping FlutterResult) {{
    guard #available(iOS 16.2, *) else {{
      result(nil)
      return
    }}
    let args = call.arguments as? [String: Any] ?? [:]
    let id = args["id"] as? String
    let state = LiveActivityAttributes.ContentState(values: args["data"] as? [String: String] ?? [:])
    switch call.method {{
    case "start":
      guard ActivityAuthorizationInfo().areActivitiesEnabled else {{
        result(nil)
        return
      }}
      let attributes = LiveActivityAttributes(
        name: args["name"] as? String ?? "",
        template: args["template"] as? String ?? "progress",
        accentColor: (args["accentColor"] as? NSNumber)?.intValue ?? 0,
        icon: args["icon"] as? String ?? "")
      do {{
        let activity = try Activity.request(
          attributes: attributes, content: ActivityContent(state: state, staleDate: nil), pushType: nil)
        result(activity.id)
      }} catch {{
        result(FlutterError(code: "start_failed", message: error.localizedDescription, details: nil))
      }}
    case "update":
      Task {{
        for activity in Activity<LiveActivityAttributes>.activities where activity.id == id {{
          await activity.update(ActivityContent(state: state, staleDate: nil))
        }}
        result(nil)
      }}
    case "end":
      Task {{
        for activity in Activity<LiveActivityAttributes>.activities where activity.id == id {{
          await activity.end(ActivityContent(state: state, staleDate: nil), dismissalPolicy: .default)
        }}
        result(nil)
      }}
    case "endAll":
      Task {{
        for activity in Activity<LiveActivityAttributes>.activities {{
          await activity.end(nil, dismissalPolicy: .immediate)
        }}
        result(nil)
      }}
    default:
      result(FlutterMethodNotImplemented)
    }}
  }}
}}
"#)
}

/// ios/LiveActivitiesWidget/LiveActivitiesWidget.swift: the extension's bundle, the attributes and each template's
/// Lock Screen view and Dynamic Island.
pub fn widget_swift() -> String {
    format!(r#"// The app's live activities (Settings > Live Activities): the Lock Screen and Dynamic Island of each template.
// The LiveActivitiesWidget target of Runner.xcodeproj (iOS 16.2), embedded in the app.
import ActivityKit
import SwiftUI
import WidgetKit

{ATTRIBUTES}
@main
struct LiveActivitiesWidgetBundle: WidgetBundle {{
  var body: some Widget {{
    LiveActivitiesWidget()
  }}
}}

extension Color {{
  init(argb: Int) {{
    self.init(
      .sRGB,
      red: Double((argb >> 16) & 0xFF) / 255,
      green: Double((argb >> 8) & 0xFF) / 255,
      blue: Double(argb & 0xFF) / 255,
      opacity: Double((argb >> 24) & 0xFF) / 255)
  }}
}}

struct LiveActivityCard {{
  let attributes: LiveActivityAttributes
  let state: LiveActivityAttributes.ContentState

  var accent: Color {{ attributes.accentColor == 0 ? Color(argb: 0xFF538FFA) : Color(argb: attributes.accentColor) }}
  func value(_ key: String, _ fallback: String = "") -> String {{ state.values[key] ?? fallback }}
  var title: String {{ value("title", attributes.name) }}
  var progress: Double {{ min(max(Double(value("progress")) ?? 0, 0), 1) }}
  var endTime: Date {{
    Date(timeIntervalSince1970: (Double(value("endTime")) ?? Date().timeIntervalSince1970 * 1000) / 1000)
  }}

  @ViewBuilder var icon: some View {{
    if attributes.icon.isEmpty {{
      RoundedRectangle(cornerRadius: 6).fill(accent).frame(width: 24, height: 24)
    }} else {{
      Image(attributes.icon).resizable().scaledToFit().frame(width: 24, height: 24)
    }}
  }}

  @ViewBuilder var countdown: some View {{
    Text(timerInterval: Date()...max(endTime, Date()), countsDown: true)
      .monospacedDigit().font(.title2.bold()).foregroundColor(accent).multilineTextAlignment(.trailing)
  }}

  /// The Lock Screen's card.
  @ViewBuilder var lockScreen: some View {{
    switch attributes.template {{
    case "countdown":
      HStack(spacing: 12) {{
        icon
        VStack(alignment: .leading) {{
          Text(title).font(.headline)
          Text(value("status")).font(.subheadline).foregroundColor(.secondary)
        }}
        Spacer()
        countdown.frame(maxWidth: 96)
      }}
    case "score":
      HStack {{
        VStack(alignment: .leading) {{
          Text(value("homeName")).font(.caption).foregroundColor(.secondary)
          Text(value("homeScore", "0")).font(.title.bold())
        }}
        Spacer()
        Text(value("status")).font(.caption.bold()).foregroundColor(accent)
          .padding(.horizontal, 8).padding(.vertical, 2).background(Capsule().fill(accent.opacity(0.25)))
        Spacer()
        VStack(alignment: .trailing) {{
          Text(value("awayName")).font(.caption).foregroundColor(.secondary)
          Text(value("awayScore", "0")).font(.title.bold())
        }}
      }}
    case "queue":
      HStack(spacing: 12) {{
        Text(value("position")).font(.title.bold()).foregroundColor(accent)
          .frame(width: 48, height: 48).background(RoundedRectangle(cornerRadius: 10).fill(accent.opacity(0.2)))
        VStack(alignment: .leading) {{
          Text(title).font(.headline)
          Text(value("wait")).font(.subheadline).foregroundColor(.secondary)
        }}
        Spacer()
      }}
    default:
      VStack(alignment: .leading, spacing: 10) {{
        HStack(spacing: 12) {{
          icon
          VStack(alignment: .leading) {{
            Text(title).font(.headline)
            Text(value("status")).font(.subheadline).foregroundColor(.secondary)
          }}
          Spacer()
        }}
        ProgressView(value: progress).tint(accent)
      }}
    }}
  }}

  /// The Dynamic Island's compact trailing part.
  @ViewBuilder var compact: some View {{
    switch attributes.template {{
    case "countdown": countdown.frame(maxWidth: 56).font(.caption.bold())
    case "score": Text("\(value("homeScore", "0"))-\(value("awayScore", "0"))").font(.caption.bold()).foregroundColor(accent)
    case "queue": Text(value("position")).font(.caption.bold()).foregroundColor(accent)
    default: ProgressView(value: progress).progressViewStyle(.circular).tint(accent)
    }}
  }}
}}

struct LiveActivitiesWidget: Widget {{
  var body: some WidgetConfiguration {{
    ActivityConfiguration(for: LiveActivityAttributes.self) {{ context in
      LiveActivityCard(attributes: context.attributes, state: context.state).lockScreen
        .padding(16)
        .activityBackgroundTint(Color.black.opacity(0.8))
        .activitySystemActionForegroundColor(.white)
    }} dynamicIsland: {{ context in
      let card = LiveActivityCard(attributes: context.attributes, state: context.state)
      return DynamicIsland {{
        DynamicIslandExpandedRegion(.leading) {{ card.icon }}
        DynamicIslandExpandedRegion(.trailing) {{ card.compact }}
        DynamicIslandExpandedRegion(.bottom) {{ card.lockScreen }}
      }} compactLeading: {{
        card.icon
      }} compactTrailing: {{
        card.compact
      }} minimal: {{
        card.icon
      }}
      .keylineTint(card.accent)
    }}
  }}
}}
"#)
}

const WIDGET_PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>$(DEVELOPMENT_LANGUAGE)</string>
    <key>CFBundleDisplayName</key><string>LiveActivitiesWidget</string>
    <key>CFBundleExecutable</key><string>$(EXECUTABLE_NAME)</string>
    <key>CFBundleIdentifier</key><string>$(PRODUCT_BUNDLE_IDENTIFIER)</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>$(PRODUCT_NAME)</string>
    <key>CFBundlePackageType</key><string>$(PRODUCT_BUNDLE_PACKAGE_TYPE)</string>
    <key>CFBundleShortVersionString</key><string>$(FLUTTER_BUILD_NAME)</string>
    <key>CFBundleVersion</key><string>$(FLUTTER_BUILD_NUMBER)</string>
    <key>NSSupportsLiveActivities</key><true/>
    <key>NSExtension</key>
    <dict>
        <key>NSExtensionPointIdentifier</key><string>com.apple.widgetkit-extension</string>
    </dict>
</dict>
</plist>
"#;

// ------------------------------------------------------------------------------------------------ Android

/// MainActivity.kt with the channel's handler and the ongoing notifications.
/// What MainActivity.kt imports for the live activities.
const KOTLIN_IMPORTS: [&str; 11] = ["android.Manifest", "android.app.Activity", "android.app.Notification", "android.app.NotificationChannel",
    "android.app.NotificationManager", "android.content.Context", "android.content.pm.PackageManager", "android.os.Build",
    "io.flutter.embedding.android.FlutterActivity", "io.flutter.embedding.engine.FlutterEngine", "io.flutter.plugin.common.MethodChannel"];

/// The channel's handler, in `configureFlutterEngine` after `super`.
fn kotlin_register() -> String {
    format!(r#"        // Live Activities (Settings > Live Activities): the `{CHANNEL}` channel of lib/live_activities/live_activities.dart.
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "{CHANNEL}").setMethodCallHandler {{ call, result ->
            val args = call.arguments as? Map<*, *> ?: emptyMap<Any, Any>()
            when (call.method) {{
                "start" -> result.success(LiveActivityNotifications.show(this, null, args))
                "update" -> {{
                    (args["id"] as? String)?.let {{ LiveActivityNotifications.show(this, it, args) }}
                    result.success(null)
                }}
                "end" -> {{
                    LiveActivityNotifications.end(this, args["id"] as? String)
                    result.success(null)
                }}
                "endAll" -> {{
                    LiveActivityNotifications.endAll(this)
                    result.success(null)
                }}
                else -> result.notImplemented()
            }}
        }}
"#)
}

/// The ongoing notifications, after the activity.
fn kotlin_object() -> String {
    format!(r#"/// A live activity on Android: an ongoing notification in the activity's channel, promoted to a Live Update on
/// Android 16.
object LiveActivityNotifications {{
    private var next = 7300
    private val ids = mutableMapOf<String, Int>()

    fun show(activity: Activity, id: String?, args: Map<*, *>): String {{
        if (Build.VERSION.SDK_INT >= 33 &&
            activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {{
            activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 7300)
        }}
        val key = id ?: "live_activity_$next"
        val notificationId = ids.getOrPut(key) {{ next++ }}
        val manager = activity.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val channelName = (args["channel"] as? String)?.takeIf {{ it.isNotBlank() }} ?: "Live Activities"
        val channelId = "live_activity_" + channelName.lowercase().replace(Regex("[^a-z0-9]+"), "_")
        val builder = if (Build.VERSION.SDK_INT >= 26) {{
            manager.createNotificationChannel(NotificationChannel(channelId, channelName, NotificationManager.IMPORTANCE_DEFAULT))
            Notification.Builder(activity, channelId)
        }} else {{
            @Suppress("DEPRECATION")
            Notification.Builder(activity)
        }}
        val data = args["data"] as? Map<*, *> ?: emptyMap<Any, Any>()
        fun value(name: String, fallback: String = "") = data[name]?.toString()?.takeIf {{ it.isNotEmpty() }} ?: fallback
        val name = args["name"] as? String ?: ""
        val icon = activity.resources.getIdentifier(args["icon"] as? String ?: "", "drawable", activity.packageName)
        builder.setSmallIcon(if (icon != 0) icon else activity.applicationInfo.icon)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setShowWhen(false)
        (args["accentColor"] as? Number)?.let {{ builder.setColor(it.toInt()) }}
        when (args["template"] as? String) {{
            "countdown" -> {{
                builder.setContentTitle(value("title", name)).setContentText(value("status"))
                value("endTime").toLongOrNull()?.let {{ end ->
                    builder.setWhen(end).setShowWhen(true).setUsesChronometer(true)
                    if (Build.VERSION.SDK_INT >= 24) builder.setChronometerCountDown(true)
                }}
            }}
            "score" -> builder
                .setContentTitle("${{value("homeName")}} ${{value("homeScore", "0")}} - ${{value("awayScore", "0")}} ${{value("awayName")}}")
                .setContentText(value("status"))
            "queue" -> builder
                .setContentTitle("${{value("position")}} · ${{value("title", name)}}")
                .setContentText(value("wait"))
            else -> {{
                val progress = ((value("progress").toDoubleOrNull() ?: 0.0).coerceIn(0.0, 1.0) * 100).toInt()
                builder.setContentTitle(value("title", name)).setContentText(value("status")).setProgress(100, progress, false)
            }}
        }}
        // Android 16 shows a promoted ongoing notification as a Live Update (Notification.EXTRA_REQUEST_PROMOTED_ONGOING).
        builder.extras.putBoolean("android.requestPromotedOngoing", true)
        manager.notify(notificationId, builder.build())
        return key
    }}

    fun end(context: Context, id: String?) {{
        val notificationId = ids.remove(id ?: return) ?: return
        (context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager).cancel(notificationId)
    }}

    fun endAll(context: Context) {{
        val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        ids.values.forEach {{ manager.cancel(it) }}
        ids.clear()
    }}
}}
"#)
}

/// MainActivity.kt with the channel's handler and the ongoing notifications.
fn main_activity(package_line: &str) -> String {
    let imports: String = KOTLIN_IMPORTS.iter().map(|i| format!("import {i}\n")).collect();
    format!("{package_line}\n\n{imports}\nclass MainActivity : FlutterActivity() {{\n    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {{\n        super.configureFlutterEngine(flutterEngine)\n{}    }}\n}}\n\n{}", kotlin_register(), kotlin_object())
}

/// A MainActivity.kt with the live activities added (idempotent): the plain one `flutter create` writes is replaced;
/// one that already configures its engine gets the handler after `super` and the imports it lacks. Another shape is
/// left as it is.
pub fn activity_with_channel(text: &str) -> String {
    if text.contains("LiveActivityNotifications") { return text.to_string(); }
    let package = text.lines().find(|l| l.trim_start().starts_with("package ")).unwrap_or("").trim().to_string();
    let plain = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("package ") && !l.starts_with("import ") && !l.starts_with("//"))
        .collect::<Vec<_>>().join(" ");
    if matches!(plain.as_str(), "class MainActivity : FlutterActivity()" | "class MainActivity: FlutterActivity()" | "class MainActivity : FlutterActivity() { }" | "class MainActivity : FlutterActivity() {}") {
        return main_activity(&package);
    }
    let sup = "super.configureFlutterEngine(flutterEngine)\n";
    let mut out = text.to_string();
    if let Some(i) = out.find(sup) {
        out.insert_str(i + sup.len(), &kotlin_register());
    } else if let Some(i) = out.find("class MainActivity : FlutterActivity() {\n") {
        let at = i + "class MainActivity : FlutterActivity() {\n".len();
        out.insert_str(at, &format!("    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {{\n        super.configureFlutterEngine(flutterEngine)\n{}    }}\n\n", kotlin_register()));
    } else {
        return out;
    }
    let missing: String = KOTLIN_IMPORTS.iter().filter(|i| !out.contains(&format!("import {i}\n"))).collect::<std::collections::BTreeSet<_>>()
        .into_iter().map(|i| format!("import {i}\n")).collect();
    let after_package = if package.is_empty() { 0 } else { out.find(&package).map(|i| i + package.len() + 1).unwrap_or(0) };
    out.insert_str(after_package.min(out.len()), &format!("\n{missing}"));
    out.push('\n');
    out.push_str(&kotlin_object());
    out
}

// ------------------------------------------------------------------------------------------------ the export

/// Adds the live activities to the exported files (crate::export::codegen::files): the service, the native code and the
/// extension, the keys of Info.plist and the manifest. Nothing without an activity.
pub fn patch(p: &Project, files: &mut Vec<CodeFile>) {
    let list = activities(p);
    if list.is_empty() { return; }
    for f in files.iter_mut() {
        match f.path.as_str() {
            "ios/Runner/Info.plist" => f.text = plist_with_support(&f.text),
            "ios/Runner/AppDelegate.swift" => f.text = delegate_with_handler(&f.text),
            "android/app/src/main/AndroidManifest.xml" => f.text = manifest_with_permissions(&f.text),
            path if path.ends_with("/MainActivity.kt") => f.text = activity_with_channel(&f.text),
            _ => {}
        }
    }
    files.push(CodeFile { path: SERVICE.into(), text: service(p) });
    files.push(CodeFile { path: format!("{WIDGET_DIR}/LiveActivitiesWidget.swift"), text: widget_swift() });
    files.push(CodeFile { path: format!("{WIDGET_DIR}/Info.plist"), text: WIDGET_PLIST.into() });
    files.push(CodeFile { path: format!("{WIDGET_DIR}/Assets.xcassets/Contents.json"), text: "{\n  \"info\" : {\n    \"author\" : \"xcode\",\n    \"version\" : 1\n  }\n}\n".into() });
    for (i, a) in list.iter().enumerate() {
        let Some(name) = icon_name(i, a) else { continue };
        let file = format!("icon.{}", icon_extension(a));
        files.push(CodeFile { path: format!("{WIDGET_DIR}/Assets.xcassets/{name}.imageset/Contents.json"),
            text: format!("{{\n  \"images\" : [\n    {{\n      \"filename\" : \"{file}\",\n      \"idiom\" : \"universal\"\n    }}\n  ],\n  \"info\" : {{\n    \"author\" : \"xcode\",\n    \"version\" : 1\n  }}\n}}\n") });
    }
}

/// Info.plist with `NSSupportsLiveActivities` (idempotent).
pub fn plist_with_support(text: &str) -> String {
    let mut out = text.to_string();
    if out.contains("NSSupportsLiveActivities") { return out; }
    if let Some(i) = out.rfind("</dict>") { out.insert_str(i, "    <key>NSSupportsLiveActivities</key><true/>\n"); }
    out
}
/// AppDelegate.swift with ActivityKit, the channel registered at launch and its handler (idempotent).
pub fn delegate_with_handler(text: &str) -> String {
    if text.contains("LiveActivitiesHandler") { return text.to_string(); }
    let mut out = if text.contains("import ActivityKit") { text.to_string() } else { text.replacen("import UIKit\n", "import UIKit\nimport ActivityKit\n", 1) };
    let register = "    if let controller = window?.rootViewController as? FlutterViewController {\n      LiveActivitiesHandler.register(with: controller.binaryMessenger)\n    }\n";
    if let Some(i) = out.find("    return super.application(") {
        out.insert_str(i, register);
    } else if let Some(i) = out.find("GeneratedPluginRegistrant.register(with: self)\n") {
        out.insert_str(i + "GeneratedPluginRegistrant.register(with: self)\n".len(), register);
    }
    out.push_str(&app_delegate_handler());
    out
}
/// AndroidManifest.xml asking for the notifications (and their promotion to a Live Update), idempotent.
pub fn manifest_with_permissions(text: &str) -> String {
    let mut out = text.to_string();
    for perm in ["android.permission.POST_NOTIFICATIONS", "android.permission.POST_PROMOTED_NOTIFICATIONS"] {
        if out.contains(&format!("\"{perm}\"")) { continue; }
        if let Some(i) = out.find("<application") {
            let line = out[..i].rfind('\n').map(|n| n + 1).unwrap_or(i);
            out.insert_str(line, &format!("    <uses-permission android:name=\"{perm}\" />\n"));
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ Xcode

/// The ids of what the widget extension adds to Runner.xcodeproj (24 hex digits, as Xcode's; « 7A11AC » for Live
/// Activities, none of the scaffold's).
mod xid {
    pub const SWIFT_BUILD: &str = "7A11AC000000000000000001";
    pub const ASSETS_BUILD: &str = "7A11AC000000000000000002";
    pub const APPEX_BUILD: &str = "7A11AC000000000000000003";
    pub const PROXY: &str = "7A11AC000000000000000004";
    pub const EMBED: &str = "7A11AC000000000000000005";
    pub const SWIFT_FILE: &str = "7A11AC000000000000000006";
    pub const ASSETS_FILE: &str = "7A11AC000000000000000007";
    pub const PLIST_FILE: &str = "7A11AC000000000000000008";
    pub const APPEX_FILE: &str = "7A11AC000000000000000009";
    pub const FRAMEWORKS: &str = "7A11AC00000000000000000A";
    pub const GROUP: &str = "7A11AC00000000000000000B";
    pub const TARGET: &str = "7A11AC00000000000000000C";
    pub const RESOURCES: &str = "7A11AC00000000000000000D";
    pub const SOURCES: &str = "7A11AC00000000000000000E";
    pub const DEPENDENCY: &str = "7A11AC00000000000000000F";
    pub const DEBUG: &str = "7A11AC000000000000000010";
    pub const RELEASE: &str = "7A11AC000000000000000011";
    pub const PROFILE: &str = "7A11AC000000000000000012";
    pub const CONFIGS: &str = "7A11AC000000000000000013";
}
/// Runner's ids in the project `flutter create` writes (platform_scaffold).
const RUNNER_TARGET: &str = "97C146ED1CF9000F007C117D";
const PROJECT_OBJECT: &str = "97C146E61CF9000F007C117D";
const GENERATED_XCCONFIG: &str = "9740EEB31CF90195004384FC";

/// One build configuration of the extension: iOS 16.2, its Info.plist, `<bundle>.LiveActivitiesWidget`; the
/// versions from Flutter's Generated.xcconfig (the app's), without the app's pods. The deployment target's key is
/// quoted (the same setting for Xcode): platform_settings sets the app's minimum on every unquoted one.
fn widget_config(id: &str, name: &str, bundle: &str) -> String {
    let debug = name == "Debug";
    format!("\t\t{id} /* {name} */ = {{\n\t\t\tisa = XCBuildConfiguration;\n\t\t\tbaseConfigurationReference = {GENERATED_XCCONFIG} /* Generated.xcconfig */;\n\t\t\tbuildSettings = {{\n\t\t\t\tAPPLICATION_EXTENSION_API_ONLY = YES;\n\t\t\t\tCLANG_ENABLE_MODULES = YES;\n\t\t\t\tCODE_SIGN_STYLE = Automatic;\n\t\t\t\tCURRENT_PROJECT_VERSION = \"$(FLUTTER_BUILD_NUMBER)\";\n\t\t\t\tGENERATE_INFOPLIST_FILE = NO;\n\t\t\t\tINFOPLIST_FILE = LiveActivitiesWidget/Info.plist;\n\t\t\t\t\"IPHONEOS_DEPLOYMENT_TARGET\" = 16.2;\n\t\t\t\tLD_RUNPATH_SEARCH_PATHS = (\n\t\t\t\t\t\"$(inherited)\",\n\t\t\t\t\t\"@executable_path/Frameworks\",\n\t\t\t\t\t\"@executable_path/../../Frameworks\",\n\t\t\t\t);\n\t\t\t\tMARKETING_VERSION = \"$(FLUTTER_BUILD_NAME)\";\n\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = {bundle}.LiveActivitiesWidget;\n\t\t\t\tPRODUCT_NAME = \"$(TARGET_NAME)\";\n\t\t\t\tSDKROOT = iphoneos;\n\t\t\t\tSKIP_INSTALL = YES;\n\t\t\t\tSWIFT_EMIT_LOC_STRINGS = YES;\n\t\t\t\tSWIFT_OPTIMIZATION_LEVEL = \"{}\";\n\t\t\t\tSWIFT_VERSION = 5.0;\n\t\t\t\tTARGETED_DEVICE_FAMILY = \"1,2\";\n\t\t\t}};\n\t\t\tname = {name};\n\t\t}};\n", if debug { "-Onone" } else { "-O" })
}

/// Runner.xcodeproj with the « LiveActivitiesWidget » Widget Extension target: its files and group, its sources,
/// resources and frameworks phases, its three configurations, its product embedded by Runner (« Embed Foundation
/// Extensions », before Thin Binary) and built first (a target dependency). Unchanged when it has it already.
pub fn xcode_with_widget(pbx: &str, bundle: &str) -> String {
    use xid::*;
    if pbx.contains("LiveActivitiesWidget.appex") { return pbx.to_string(); }
    let section = |name: &str, body: String| (format!("/* Begin {name} section */"), body);
    let inserts = [
        section("PBXBuildFile", format!("\t\t{SWIFT_BUILD} /* LiveActivitiesWidget.swift in Sources */ = {{isa = PBXBuildFile; fileRef = {SWIFT_FILE} /* LiveActivitiesWidget.swift */; }};\n\t\t{ASSETS_BUILD} /* Assets.xcassets in Resources */ = {{isa = PBXBuildFile; fileRef = {ASSETS_FILE} /* Assets.xcassets */; }};\n\t\t{APPEX_BUILD} /* LiveActivitiesWidget.appex in Embed Foundation Extensions */ = {{isa = PBXBuildFile; fileRef = {APPEX_FILE} /* LiveActivitiesWidget.appex */; settings = {{ATTRIBUTES = (RemoveHeadersOnCopy, ); }}; }};\n")),
        section("PBXContainerItemProxy", format!("\t\t{PROXY} /* PBXContainerItemProxy */ = {{\n\t\t\tisa = PBXContainerItemProxy;\n\t\t\tcontainerPortal = {PROJECT_OBJECT} /* Project object */;\n\t\t\tproxyType = 1;\n\t\t\tremoteGlobalIDString = {TARGET};\n\t\t\tremoteInfo = LiveActivitiesWidget;\n\t\t}};\n")),
        section("PBXCopyFilesBuildPhase", format!("\t\t{EMBED} /* Embed Foundation Extensions */ = {{\n\t\t\tisa = PBXCopyFilesBuildPhase;\n\t\t\tbuildActionMask = 2147483647;\n\t\t\tdstPath = \"\";\n\t\t\tdstSubfolderSpec = 13;\n\t\t\tfiles = (\n\t\t\t\t{APPEX_BUILD} /* LiveActivitiesWidget.appex in Embed Foundation Extensions */,\n\t\t\t);\n\t\t\tname = \"Embed Foundation Extensions\";\n\t\t\trunOnlyForDeploymentPostprocessing = 0;\n\t\t}};\n")),
        section("PBXFileReference", format!("\t\t{SWIFT_FILE} /* LiveActivitiesWidget.swift */ = {{isa = PBXFileReference; lastKnownFileType = sourcecode.swift; path = LiveActivitiesWidget.swift; sourceTree = \"<group>\"; }};\n\t\t{ASSETS_FILE} /* Assets.xcassets */ = {{isa = PBXFileReference; lastKnownFileType = folder.assetcatalog; path = Assets.xcassets; sourceTree = \"<group>\"; }};\n\t\t{PLIST_FILE} /* Info.plist */ = {{isa = PBXFileReference; lastKnownFileType = text.plist.xml; path = Info.plist; sourceTree = \"<group>\"; }};\n\t\t{APPEX_FILE} /* LiveActivitiesWidget.appex */ = {{isa = PBXFileReference; explicitFileType = \"wrapper.app-extension\"; includeInIndex = 0; path = LiveActivitiesWidget.appex; sourceTree = BUILT_PRODUCTS_DIR; }};\n")),
        section("PBXFrameworksBuildPhase", format!("\t\t{FRAMEWORKS} /* Frameworks */ = {{\n\t\t\tisa = PBXFrameworksBuildPhase;\n\t\t\tbuildActionMask = 2147483647;\n\t\t\tfiles = (\n\t\t\t);\n\t\t\trunOnlyForDeploymentPostprocessing = 0;\n\t\t}};\n")),
        section("PBXGroup", format!("\t\t{GROUP} /* LiveActivitiesWidget */ = {{\n\t\t\tisa = PBXGroup;\n\t\t\tchildren = (\n\t\t\t\t{SWIFT_FILE} /* LiveActivitiesWidget.swift */,\n\t\t\t\t{ASSETS_FILE} /* Assets.xcassets */,\n\t\t\t\t{PLIST_FILE} /* Info.plist */,\n\t\t\t);\n\t\t\tpath = LiveActivitiesWidget;\n\t\t\tsourceTree = \"<group>\";\n\t\t}};\n")),
        section("PBXNativeTarget", format!("\t\t{TARGET} /* LiveActivitiesWidget */ = {{\n\t\t\tisa = PBXNativeTarget;\n\t\t\tbuildConfigurationList = {CONFIGS} /* Build configuration list for PBXNativeTarget \"LiveActivitiesWidget\" */;\n\t\t\tbuildPhases = (\n\t\t\t\t{SOURCES} /* Sources */,\n\t\t\t\t{FRAMEWORKS} /* Frameworks */,\n\t\t\t\t{RESOURCES} /* Resources */,\n\t\t\t);\n\t\t\tbuildRules = (\n\t\t\t);\n\t\t\tdependencies = (\n\t\t\t);\n\t\t\tname = LiveActivitiesWidget;\n\t\t\tproductName = LiveActivitiesWidget;\n\t\t\tproductReference = {APPEX_FILE} /* LiveActivitiesWidget.appex */;\n\t\t\tproductType = \"com.apple.product-type.app-extension\";\n\t\t}};\n")),
        section("PBXResourcesBuildPhase", format!("\t\t{RESOURCES} /* Resources */ = {{\n\t\t\tisa = PBXResourcesBuildPhase;\n\t\t\tbuildActionMask = 2147483647;\n\t\t\tfiles = (\n\t\t\t\t{ASSETS_BUILD} /* Assets.xcassets in Resources */,\n\t\t\t);\n\t\t\trunOnlyForDeploymentPostprocessing = 0;\n\t\t}};\n")),
        section("PBXSourcesBuildPhase", format!("\t\t{SOURCES} /* Sources */ = {{\n\t\t\tisa = PBXSourcesBuildPhase;\n\t\t\tbuildActionMask = 2147483647;\n\t\t\tfiles = (\n\t\t\t\t{SWIFT_BUILD} /* LiveActivitiesWidget.swift in Sources */,\n\t\t\t);\n\t\t\trunOnlyForDeploymentPostprocessing = 0;\n\t\t}};\n")),
        section("PBXTargetDependency", format!("\t\t{DEPENDENCY} /* PBXTargetDependency */ = {{\n\t\t\tisa = PBXTargetDependency;\n\t\t\ttarget = {TARGET} /* LiveActivitiesWidget */;\n\t\t\ttargetProxy = {PROXY} /* PBXContainerItemProxy */;\n\t\t}};\n")),
        section("XCBuildConfiguration", format!("{}{}{}", widget_config(DEBUG, "Debug", bundle), widget_config(RELEASE, "Release", bundle), widget_config(PROFILE, "Profile", bundle))),
        section("XCConfigurationList", format!("\t\t{CONFIGS} /* Build configuration list for PBXNativeTarget \"LiveActivitiesWidget\" */ = {{\n\t\t\tisa = XCConfigurationList;\n\t\t\tbuildConfigurations = (\n\t\t\t\t{DEBUG} /* Debug */,\n\t\t\t\t{RELEASE} /* Release */,\n\t\t\t\t{PROFILE} /* Profile */,\n\t\t\t);\n\t\t\tdefaultConfigurationIsVisible = 0;\n\t\t\tdefaultConfigurationName = Release;\n\t\t}};\n")),
    ];
    let mut out = String::with_capacity(pbx.len() + 9000);
    // Where we are: the object being read (Runner's target, the project, the main group, Products).
    let mut object = String::new();
    let mut in_list = String::new();
    for line in pbx.split_inclusive('\n') {
        let t = line.trim();
        out.push_str(line);
        if let Some((_, body)) = inserts.iter().find(|(begin, _)| begin == t) { out.push_str(body); }
        // The objects are two tabs in (`objects = {`); what is deeper belongs to them.
        if t.ends_with("= {") && line.starts_with("\t\t") && !line.starts_with("\t\t\t") { object = t.to_string(); }
        if t.ends_with("= (") { in_list = t.split(' ').next().unwrap_or("").to_string(); }
        if t == ");" { in_list.clear(); }
        let runner = object.starts_with(&format!("{RUNNER_TARGET} /* Runner */"));
        if runner && in_list == "buildPhases" && t.contains("/* Embed Frameworks */,") {
            out.push_str(&format!("\t\t\t\t{EMBED} /* Embed Foundation Extensions */,\n"));
        }
        if runner && t == "dependencies = (" {
            out.push_str(&format!("\t\t\t\t{DEPENDENCY} /* PBXTargetDependency */,\n"));
        }
        if object.starts_with(&format!("{PROJECT_OBJECT} /* Project object */")) && t == "targets = (" {
            out.push_str(&format!("\t\t\t\t{TARGET} /* LiveActivitiesWidget */,\n"));
        }
        if t == "TargetAttributes = {" {
            out.push_str(&format!("\t\t\t\t\t{TARGET} = {{\n\t\t\t\t\t\tCreatedOnToolsVersion = 15.0;\n\t\t\t\t\t}};\n"));
        }
        if object.ends_with("/* Products */ = {") && t == "children = (" {
            out.push_str(&format!("\t\t\t\t{APPEX_FILE} /* LiveActivitiesWidget.appex */,\n"));
        }
        if object.starts_with("97C146E51CF9000F007C117D = {") && t == "children = (" {
            out.push_str(&format!("\t\t\t\t{GROUP} /* LiveActivitiesWidget */,\n"));
        }
    }
    // Sections the project lacked: before XCBuildConfiguration (their order doesn't matter to Xcode).
    for (begin, body) in &inserts {
        if !pbx.contains(begin.as_str()) {
            let name = begin.trim_start_matches("/* Begin ").trim_end_matches(" section */");
            if let Some(i) = out.find("/* Begin XCBuildConfiguration section */") {
                out.insert_str(i, &format!("{begin}\n{body}/* End {name} section */\n\n"));
            }
        }
    }
    out
}

/// At the end of the export (crate::export::codegen::export_report): the live activities in the native files that were
/// already there and that the export kept (edited by hand), each once.
pub fn patch_native(p: &Project, dir: &std::path::Path) -> std::io::Result<()> {
    if activities(p).is_empty() { return Ok(()); }
    let edit = |path: std::path::PathBuf, f: &dyn Fn(&str) -> String| -> std::io::Result<()> {
        let Ok(text) = std::fs::read_to_string(&path) else { return Ok(()) };
        let patched = f(&text);
        if patched != text { std::fs::write(path, patched)?; }
        Ok(())
    };
    edit(dir.join("ios/Runner/Info.plist"), &plist_with_support)?;
    edit(dir.join("ios/Runner/AppDelegate.swift"), &delegate_with_handler)?;
    edit(dir.join("android/app/src/main/AndroidManifest.xml"), &manifest_with_permissions)?;
    let mut activities_kt = vec![];
    fn find(dir: &std::path::Path, depth: usize, out: &mut Vec<std::path::PathBuf>) {
        if depth == 0 { return; }
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() { find(&path, depth - 1, out); } else if path.file_name().is_some_and(|n| n == "MainActivity.kt") { out.push(path); }
        }
    }
    find(&dir.join("android/app/src/main/kotlin"), 12, &mut activities_kt);
    for path in activities_kt { edit(path, &activity_with_channel)?; }
    Ok(())
}

/// Once the platform folders are written, before platform_settings sets the iOS minimum (crate::export::codegen::export_report):
/// the widget extension in the Xcode project, once (what platform_settings then writes is recorded with it, so a new
/// export doesn't take the project for a hand edit).
pub fn patch_xcode(p: &Project, dir: &std::path::Path) -> std::io::Result<()> {
    if activities(p).is_empty() { return Ok(()); }
    let path = dir.join("ios/Runner.xcodeproj/project.pbxproj");
    let Ok(pbx) = std::fs::read_to_string(&path) else { return Ok(()) };
    let patched = xcode_with_widget(&pbx, &crate::setting::general::app_details::ios_bundle(p));
    if patched != pbx { std::fs::write(path, patched)?; }
    Ok(())
}

/// The icons' images (path in the app's folder, bytes): in the extension's asset catalog and among Android's
/// drawables (crate::export::codegen::write writes them with the project's media).
pub fn binary_files(p: &Project) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![];
    for (i, a) in activities(p).iter().enumerate() {
        let Some(name) = icon_name(i, a) else { continue };
        let Ok(bytes) = std::fs::read(crate::render::media::local_path(&a.icon)) else { continue };
        let ext = icon_extension(a);
        out.push((format!("{WIDGET_DIR}/Assets.xcassets/{name}.imageset/icon.{ext}"), bytes.clone()));
        out.push((format!("android/app/src/main/res/drawable-nodpi/{name}.{ext}"), bytes));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::{store, LiveActivity, Template};
    use crate::core::project_setting as setting;
    use crate::core::model::Project;

    /// A blank « mytesta » with two live activities, every field set on the first.
    pub fn sample() -> Project {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        setting::live_activities::ENABLED.set(&mut p, true);
        let icon = std::env::temp_dir().join("fullapp-live-activity-icon.png");
        let png: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89,
            0, 0, 0, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0x00, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D, 0x1D,
            0, 0, 0, 0, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82];
        std::fs::write(&icon, png).unwrap();
        store(&mut p, &[
            LiveActivity { name: "Order 'tracker' $1".into(), template: Template::Progress, channel: "Orders".into(), description: "Food on its way".into(),
                accent: "#FF0000".into(), icon: icon.to_string_lossy().into_owned() },
            LiveActivity { name: "Match".into(), template: Template::Score, accent: "Error".into(), ..Default::default() },
            LiveActivity { name: "Pizza".into(), template: Template::Countdown, ..Default::default() },
            LiveActivity { name: "Line".into(), template: Template::Queue, ..Default::default() },
        ]);
        p
    }

    fn file<'a>(files: &'a [crate::export::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn the_activities_reach_the_exported_code() {
        let p = sample();
        let files = crate::export::codegen::all_files(&p);
        let service = file(&files, super::SERVICE);
        assert!(service.contains("LiveActivityConfig(\n    name: 'Order \\'tracker\\' \\$1',\n    template: LiveActivityTemplate.progress,\n    channelName: 'Orders',\n    description: 'Food on its way',\n    accentColor: Color(0xFFFF0000),\n    icon: 'live_activity_icon_0',\n  ),"), "{service}");
        assert!(service.contains("LiveActivityConfig(\n    name: 'Match',\n    template: LiveActivityTemplate.score,\n    channelName: 'Match',\n    accentColor: Color(0xFFFF5963),\n  ),"), "{service}");
        assert!(service.contains("MethodChannel('live_activities')"));
        let plist = file(&files, "ios/Runner/Info.plist");
        assert!(plist.contains("<key>NSSupportsLiveActivities</key><true/>"), "{plist}");
        let delegate = file(&files, "ios/Runner/AppDelegate.swift");
        assert!(delegate.contains("import ActivityKit") && delegate.contains("LiveActivitiesHandler.register(with: controller.binaryMessenger)") && delegate.contains("Activity.request("), "{delegate}");
        assert!(delegate.find("LiveActivitiesHandler.register").unwrap() < delegate.find("return super.application(").unwrap());
        let widget = file(&files, "ios/LiveActivitiesWidget/LiveActivitiesWidget.swift");
        assert!(widget.contains("ActivityConfiguration(for: LiveActivityAttributes.self)") && widget.contains("DynamicIsland {") && widget.contains("case \"countdown\""));
        assert!(file(&files, "ios/LiveActivitiesWidget/Info.plist").contains("com.apple.widgetkit-extension"));
        assert!(file(&files, "ios/LiveActivitiesWidget/Assets.xcassets/live_activity_icon_0.imageset/Contents.json").contains("\"filename\" : \"icon.png\""));
        let manifest = file(&files, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("android.permission.POST_NOTIFICATIONS"), "{manifest}");
        let activity = files.iter().find(|f| f.path.ends_with("/MainActivity.kt")).unwrap();
        assert!(activity.text.contains("MethodChannel(flutterEngine.dartExecutor.binaryMessenger, \"live_activities\")") && activity.text.contains("NotificationChannel(channelId, channelName"), "{}", activity.text);
        assert!(activity.text.starts_with("package "), "{}", activity.text);
        assert!(crate::setting::project_setup::permission::model::required_permissions(&p).contains(&"Notifications"), "POST_NOTIFICATIONS stays in the manifest");
        let bytes = super::binary_files(&p);
        assert!(bytes.iter().any(|(path, _)| path == "ios/LiveActivitiesWidget/Assets.xcassets/live_activity_icon_0.imageset/icon.png"));
        assert!(bytes.iter().any(|(path, _)| path == "android/app/src/main/res/drawable-nodpi/live_activity_icon_0.png"));
    }

    #[test]
    fn without_activities_nothing_is_added() {
        let mut p = sample();
        setting::live_activities::ENABLED.set(&mut p, false);
        let files = crate::export::codegen::all_files(&p);
        assert!(!files.iter().any(|f| f.path == super::SERVICE || f.path.starts_with(super::WIDGET_DIR)));
        assert!(!file(&files, "ios/Runner/Info.plist").contains("NSSupportsLiveActivities"));
        assert!(!file(&files, "ios/Runner/AppDelegate.swift").contains("ActivityKit"));
        assert!(super::binary_files(&p).is_empty());
    }

    /// The checks Xcode's reader would fail on: every object defined once, every id named somewhere defined, the
    /// brackets balanced.
    fn check_pbxproj(pbx: &str) {
        let def = regex::Regex::new(r"(?m)^\t\t([0-9A-F]{24})(?: /\*[^*]*\*/)? = \{").unwrap();
        let mut defined = std::collections::BTreeSet::new();
        for c in def.captures_iter(pbx) { assert!(defined.insert(c[1].to_string()), "{} defined twice", &c[1]); }
        for m in regex::Regex::new(r"\b[0-9A-F]{24}\b").unwrap().find_iter(pbx) {
            assert!(defined.contains(m.as_str()), "{} is named but not defined", m.as_str());
        }
        for (open, close) in [('{', '}'), ('(', ')')] {
            assert_eq!(pbx.matches(open).count(), pbx.matches(close).count(), "{open}{close} unbalanced");
        }
    }
    fn object<'a>(pbx: &'a str, id: &str) -> &'a str {
        // At a line's start, two tabs in: the object itself, not a list naming it.
        let start = pbx.find(&format!("\n\t\t{id} /*")).or_else(|| pbx.find(&format!("\n\t\t{id} = {{"))).unwrap_or_else(|| panic!("no {id}")) + 1;
        let end = pbx[start..].find("\n\t\t};\n").map(|e| start + e).unwrap_or(pbx.len());
        &pbx[start..end]
    }

    #[test]
    fn the_widget_extension_is_a_target_of_the_xcode_project_once() {
        use super::xid::*;
        let p = sample();
        let pbx = crate::export::platform_scaffold::files(&p).into_iter().find(|(path, _)| path == "ios/Runner.xcodeproj/project.pbxproj").map(|(_, b)| String::from_utf8(b).unwrap()).unwrap();
        check_pbxproj(&pbx);
        let bundle = crate::setting::general::app_details::ios_bundle(&p);
        let out = super::xcode_with_widget(&pbx, &bundle);
        check_pbxproj(&out);
        assert_eq!(super::xcode_with_widget(&out, &bundle), out, "a new export adds nothing");
        let target = object(&out, TARGET);
        assert!(target.contains("productType = \"com.apple.product-type.app-extension\";") && target.contains(SOURCES) && target.contains(RESOURCES) && target.contains(FRAMEWORKS) && target.contains(CONFIGS), "{target}");
        assert_eq!(out.matches(&format!("PRODUCT_BUNDLE_IDENTIFIER = {bundle}.LiveActivitiesWidget;")).count(), 3);
        assert_eq!(out.matches("\"IPHONEOS_DEPLOYMENT_TARGET\" = 16.2;").count(), 3);
        assert_eq!(out.matches("INFOPLIST_FILE = LiveActivitiesWidget/Info.plist;").count(), 3);
        for c in [DEBUG, RELEASE, PROFILE] { assert!(object(&out, CONFIGS).contains(c)); assert!(object(&out, c).contains("SWIFT_VERSION = 5.0;")); }
        let runner = object(&out, super::RUNNER_TARGET);
        let (embed, thin) = (runner.find(EMBED).expect("Runner embeds the extension"), runner.find("/* Thin Binary */").unwrap());
        assert!(embed < thin, "embedded before Thin Binary (Xcode's build cycle otherwise)");
        assert!(runner.contains(&format!("{DEPENDENCY} /* PBXTargetDependency */")), "{runner}");
        assert!(object(&out, EMBED).contains("dstSubfolderSpec = 13;") && object(&out, EMBED).contains(APPEX_BUILD));
        assert!(object(&out, super::PROJECT_OBJECT).contains(&format!("{TARGET} /* LiveActivitiesWidget */,")));
        assert!(object(&out, "97C146EF1CF9000F007C117D").contains(APPEX_FILE) && object(&out, "97C146E51CF9000F007C117D").contains(GROUP));
        let group = object(&out, GROUP);
        assert!(group.contains(SWIFT_FILE) && group.contains(ASSETS_FILE) && group.contains(PLIST_FILE) && group.contains("path = LiveActivitiesWidget;"));
    }

    #[test]
    fn native_files_get_the_additions_once_whatever_they_hold() {
        let plist = "<plist>\n<dict>\n    <key>A</key><true/>\n</dict>\n</plist>\n";
        let once = super::plist_with_support(plist);
        assert!(once.contains("NSSupportsLiveActivities") && super::plist_with_support(&once) == once);
        let delegate = "import Flutter\nimport UIKit\n\n@main\n@objc class AppDelegate: FlutterAppDelegate {\n  override func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {\n    GeneratedPluginRegistrant.register(with: self)\n    // mine\n    return super.application(application, didFinishLaunchingWithOptions: launchOptions)\n  }\n}\n";
        let once = super::delegate_with_handler(delegate);
        assert!(once.contains("// mine") && once.contains("import ActivityKit") && once.contains("LiveActivitiesHandler.register(with: controller.binaryMessenger)"), "{once}");
        assert_eq!(super::delegate_with_handler(&once), once);
        let manifest = "<manifest>\n    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />\n    <application>\n    </application>\n</manifest>\n";
        let once = super::manifest_with_permissions(manifest);
        assert_eq!(once.matches("POST_NOTIFICATIONS").count(), 1);
        assert!(once.contains("POST_PROMOTED_NOTIFICATIONS") && super::manifest_with_permissions(&once) == once);
        // flutter create's activity is replaced; one of the person's keeps its code and gets the handler.
        let plain = "package com.mycompany.mytesta\n\nimport io.flutter.embedding.android.FlutterActivity\n\nclass MainActivity: FlutterActivity()\n";
        let once = super::activity_with_channel(plain);
        assert!(once.starts_with("package com.mycompany.mytesta\n") && once.contains("object LiveActivityNotifications") && once.contains("super.configureFlutterEngine(flutterEngine)\n        // Live Activities"), "{once}");
        assert_eq!(super::activity_with_channel(&once), once);
        let own = "package com.x\n\nimport io.flutter.embedding.android.FlutterActivity\nimport io.flutter.embedding.engine.FlutterEngine\n\nclass MainActivity : FlutterActivity() {\n    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {\n        super.configureFlutterEngine(flutterEngine)\n        mine()\n    }\n}\n";
        let once = super::activity_with_channel(own);
        assert!(once.contains("        mine()") && once.contains("\"live_activities\").setMethodCallHandler") && once.contains("import android.app.NotificationChannel\n"), "{once}");
        assert_eq!(once.matches("import io.flutter.embedding.engine.FlutterEngine\n").count(), 1, "{once}");
        assert_eq!(super::activity_with_channel(&once), once);
    }

    #[test]
    fn a_new_export_into_the_same_folder_adds_the_extension_once() {
        let p = sample();
        let dir = std::env::temp_dir().join(format!("fullapp-live-activities-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::export::codegen::export_report(&p, &dir).unwrap();
        let pbx_path = dir.join("ios/Runner.xcodeproj/project.pbxproj");
        let first = std::fs::read_to_string(&pbx_path).unwrap();
        check_pbxproj(&first);
        assert_eq!(first.matches("/* LiveActivitiesWidget */ = {").count(), 2, "the target and its group");
        assert!(dir.join("ios/LiveActivitiesWidget/LiveActivitiesWidget.swift").exists());
        // An AppDelegate of the person's, without the live activities: the next export adds them, the project stays.
        std::fs::write(dir.join("ios/Runner/AppDelegate.swift"), "import Flutter\nimport UIKit\n\n@main\n@objc class AppDelegate: FlutterAppDelegate {\n  override func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {\n    GeneratedPluginRegistrant.register(with: self)\n    return super.application(application, didFinishLaunchingWithOptions: launchOptions) // mine\n  }\n}\n").unwrap();
        let (_, kept) = crate::export::codegen::export_report(&p, &dir).unwrap();
        assert!(!kept.iter().any(|k| k.ends_with("project.pbxproj")), "not taken for a hand edit: {kept:?}");
        assert_eq!(std::fs::read_to_string(&pbx_path).unwrap(), first, "exported again: the project is unchanged");
        assert!(first.contains("\"IPHONEOS_DEPLOYMENT_TARGET\" = 16.2;") && first.contains(&format!("IPHONEOS_DEPLOYMENT_TARGET = {};", crate::setting::platform_settings::minimum_ios(&p))), "the app keeps its minimum");
        let delegate = std::fs::read_to_string(dir.join("ios/Runner/AppDelegate.swift")).unwrap();
        assert!(delegate.contains("// mine") && delegate.matches("enum LiveActivitiesHandler").count() == 1, "{delegate}");
        assert!(std::fs::read_to_string(dir.join("ios/Runner/Info.plist")).unwrap().matches("NSSupportsLiveActivities").count() == 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_live_activities_sample() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        std::fs::write(out, crate::core::model::project_to_json(&sample())).unwrap();
    }
}
