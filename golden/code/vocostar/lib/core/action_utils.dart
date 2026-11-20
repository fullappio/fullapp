import 'package:file_saver/file_saver.dart';
import 'package:flutter/material.dart';
import 'package:http/http.dart' as http;
import '/core/queries.dart';

/// The keys of the TabBars the Tab Bar action moves (their Column, under the DefaultTabController), by widget id.
final Map<String, GlobalKey> tabKeys = {};

GlobalKey tabKey(String id) => tabKeys.putIfAbsent(id, () => GlobalKey());

/// Tab Bar action: the TabBar's controller animates to the tab (the original's animateTo, 300 ms, ease).
void animateTab(String id, int index) {
  final context = tabKeys[id]?.currentContext;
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

/// A file the app holds in memory (an audio recording).
class UploadedFile {
  const UploadedFile({this.name, this.bytes});
  final String? name;
  final List<int>? bytes;
}

/// The last audio recording.
UploadedFile? lastRecordedAudio;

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

/// Refresh Database Request: how many times each widget's request was refreshed (part of its request key).
final Map<String, int> backendRefreshes = {};

void refreshBackendRequest(String id) {
  backendRefreshes[id] = (backendRefreshes[id] ?? 0) + 1;
  clearQueryCacheNamed(id);
}
