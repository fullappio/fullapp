import 'dart:convert';
import 'package:file_saver/file_saver.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:http/http.dart' as http;
import 'package:image_picker/image_picker.dart' show XFile;
import 'package:path_provider/path_provider.dart';
import 'package:record/record.dart';
import 'package:url_launcher/url_launcher.dart';
import '/flutter_flow/inspector_runtime.dart';
import '/flutter_flow/lat_lng.dart';

/// The keys of the TabBars the Tab Bar action moves (their Column, under the DefaultTabController), by widget id.
final Map<String, GlobalKey> ffTabKeys = {};

GlobalKey ffTabKey(String id) => ffTabKeys.putIfAbsent(id, () => GlobalKey());

/// Tab Bar action: the TabBar's controller animates to the tab (the original's animateTo, 300 ms, ease).
void ffAnimateTab(String id, int index) {
  final context = ffTabKeys[id]?.currentContext;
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
class FFUploadedFile {
  const FFUploadedFile({this.name, this.bytes});
  final String? name;
  final List<int>? bytes;
}

/// The last audio recording.
FFUploadedFile? ffRecordedAudio;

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

/// The recorder of Start / Stop Audio Recording.
AudioRecorder? ffAudioRecorder;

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
  required Function(String?, FFUploadedFile) onRecordingComplete,
}) async {
  if (audioRecorder == null) {
    return;
  }
  final recordedPath = await audioRecorder.stop();
  if (recordedPath == null) {
    return;
  }
  final recordedFileBytes = FFUploadedFile(
    name: '$audioName.m4a',
    bytes: await XFile(recordedPath).readAsBytes(),
  );
  onRecordingComplete(recordedPath, recordedFileBytes);
}

const _kAlgoliaApplicationId = 'APPID';
const _kAlgoliaSearchKey = 'search-key';

/// Algolia Search: the hits of `term` in `index`.
Future<List<dynamic>> ffAlgoliaSearch({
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

/// Refresh Database Request: how many times each widget's request was refreshed (part of its request key).
final Map<String, int> ffBackendRefreshes = {};

void ffRefreshBackendRequest(String id) {
  ffBackendRefreshes[id] = (ffBackendRefreshes[id] ?? 0) + 1;
  ffClearQueryCacheNamed(id);
}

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
