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
//!   extension's asset catalog). The extension is added to Runner.xcodeproj as a Widget Extension target once, in
//!   Xcode, pointing at that folder (FullApp doesn't edit the Xcode project).
//! - Android: an ongoing notification per card in the activity's channel (Android Channel Name, else its name), its
//!   progress, countdown or line, coloured with the accent, asking to be promoted (a Live Update on Android 16);
//!   POST_NOTIFICATIONS in the manifest, asked for on Android 13+ when a card starts.
use super::{accent_rgba, activities, LiveActivity};
use crate::codegen::CodeFile;
use crate::model::Project;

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
// Add this folder to Runner.xcodeproj as a Widget Extension target (iOS 16.2), with "Supports Live Activities".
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
fn main_activity(package_line: &str) -> String {
    format!(r#"{package_line}

import android.Manifest
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

class MainActivity : FlutterActivity() {{
    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {{
        super.configureFlutterEngine(flutterEngine)
        // Live Activities (Settings > Live Activities): the `{CHANNEL}` channel of lib/live_activities/live_activities.dart.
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
    }}
}}

/// A live activity on Android: an ongoing notification in the activity's channel, promoted to a Live Update on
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

// ------------------------------------------------------------------------------------------------ the export

/// Adds the live activities to the exported files (crate::codegen::files): the service, the native code and the
/// extension, the keys of Info.plist and the manifest. Nothing without an activity.
pub fn patch(p: &Project, files: &mut Vec<CodeFile>) {
    let list = activities(p);
    if list.is_empty() { return; }
    for f in files.iter_mut() {
        match f.path.as_str() {
            "ios/Runner/Info.plist" if !f.text.contains("NSSupportsLiveActivities") => {
                if let Some(i) = f.text.rfind("</dict>") { f.text.insert_str(i, "    <key>NSSupportsLiveActivities</key><true/>\n"); }
            }
            "ios/Runner/AppDelegate.swift" if !f.text.contains("LiveActivitiesHandler") => {
                f.text = f.text.replacen("import UIKit\n", "import UIKit\nimport ActivityKit\n", 1);
                let register = "    if let controller = window?.rootViewController as? FlutterViewController {\n      LiveActivitiesHandler.register(with: controller.binaryMessenger)\n    }\n";
                if let Some(i) = f.text.find("    return super.application(") { f.text.insert_str(i, register); }
                f.text.push_str(&app_delegate_handler());
            }
            "android/app/src/main/AndroidManifest.xml" if !f.text.contains("POST_NOTIFICATIONS") => {
                if let Some(i) = f.text.find("    <application") {
                    f.text.insert_str(i, "    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />\n    <uses-permission android:name=\"android.permission.POST_PROMOTED_NOTIFICATIONS\" />\n");
                }
            }
            path if path.ends_with("/MainActivity.kt") && f.text.contains("class MainActivity : FlutterActivity()\n") => {
                let package = f.text.lines().find(|l| l.trim_start().starts_with("package ")).unwrap_or("").to_string();
                f.text = main_activity(&package);
            }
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

/// The icons' images (path in the app's folder, bytes): in the extension's asset catalog and among Android's
/// drawables (crate::codegen::write writes them with the project's media).
pub fn binary_files(p: &Project) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![];
    for (i, a) in activities(p).iter().enumerate() {
        let Some(name) = icon_name(i, a) else { continue };
        let Ok(bytes) = std::fs::read(crate::media::local_path(&a.icon)) else { continue };
        let ext = icon_extension(a);
        out.push((format!("{WIDGET_DIR}/Assets.xcassets/{name}.imageset/icon.{ext}"), bytes.clone()));
        out.push((format!("android/app/src/main/res/drawable-nodpi/{name}.{ext}"), bytes));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::{store, LiveActivity, Template, ENABLED};
    use crate::model::Project;

    /// A blank « mytesta » with two live activities, every field set on the first.
    pub fn sample() -> Project {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        p.settings.insert(ENABLED.into(), "true".into());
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

    fn file<'a>(files: &'a [crate::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn the_activities_reach_the_exported_code() {
        let p = sample();
        let files = crate::codegen::all_files(&p);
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
        assert!(crate::project_settings::required_permissions(&p).contains(&"Notifications"), "POST_NOTIFICATIONS stays in the manifest");
        let bytes = super::binary_files(&p);
        assert!(bytes.iter().any(|(path, _)| path == "ios/LiveActivitiesWidget/Assets.xcassets/live_activity_icon_0.imageset/icon.png"));
        assert!(bytes.iter().any(|(path, _)| path == "android/app/src/main/res/drawable-nodpi/live_activity_icon_0.png"));
    }

    #[test]
    fn without_activities_nothing_is_added() {
        let mut p = sample();
        p.settings.insert(ENABLED.into(), "false".into());
        let files = crate::codegen::all_files(&p);
        assert!(!files.iter().any(|f| f.path == super::SERVICE || f.path.starts_with(super::WIDGET_DIR)));
        assert!(!file(&files, "ios/Runner/Info.plist").contains("NSSupportsLiveActivities"));
        assert!(!file(&files, "ios/Runner/AppDelegate.swift").contains("ActivityKit"));
        assert!(super::binary_files(&p).is_empty());
    }

    #[test]
    #[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_live_activities_sample() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        std::fs::write(out, crate::model::project_to_json(&sample())).unwrap();
    }
}
