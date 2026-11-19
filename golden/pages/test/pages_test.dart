// The page bench (golden/pages/README.md): each page of a project as its exported app shows it, on each device of
// the bench. `cargo test pages_export -- --ignored` copies this file into each project's app (target/pages/<project>/)
// with lib/pages_bench.dart, the list; `flutter test --update-goldens` there writes, for each page and device,
// golden/pages/refs/<project>/<device>/<page>.png (the screen) and <page>.json (each node's box, the app's errors).
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:google_fonts/google_fonts.dart';
import 'package:pages_bench/main.dart' show pagesBenchApp;
import 'package:pages_bench/pages_bench.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  // Every network address serves the bench's stand-in picture (the canvas reads the same file:
  // media::set_test_network_fallback), so that a project's photos are drawn in both.
  HttpOverrides.global = _BenchHttpOverrides();
  // The theme's GoogleFonts.inter / interTight (any weight) come from test_fonts/, never from the network.
  GoogleFonts.config.allowRuntimeFetching = false;
  // No « DEBUG » banner: the app as it runs on a phone (a release build), as the canvas shows it.
  WidgetsApp.debugAllowBannerOverride = false;
  benchMocks();
  setUpAll(() async {
    final loader = FontLoader('MaterialIcons')..addFont(rootBundle.load('fonts/MaterialIcons-Regular.otf'));
    await loader.load();
    // Every other font the app declares (FontManifest.json: Font Awesome's, a project's icon font): the app loads
    // them itself, flutter test doesn't, and their icons were drawn as empty boxes (VocoStar's rows, its crown).
    final manifest = jsonDecode(await rootBundle.loadString('FontManifest.json')) as List<dynamic>;
    for (final entry in manifest.cast<Map<String, dynamic>>()) {
      final family = entry['family'] as String;
      if (family == 'MaterialIcons') continue;
      final fonts = FontLoader(family);
      for (final font in (entry['fonts'] as List<dynamic>).cast<Map<String, dynamic>>()) {
        fonts.addFont(rootBundle.load(font['asset'] as String));
      }
      await fonts.load();
    }
    // Emoji, as in T6 (golden/canvas/test/canvas_test.dart).
    for (final family in ['Inter', 'InterTight']) {
      await (FontLoader(family)..addFont(rootBundle.load('test_fonts/TwemojiMozilla.ttf'))).load();
    }
  });

  for (final device in benchDevices) {
    for (final page in benchPages) {
      testWidgets('${device.slug}/${page.name}', (tester) async {
        tester.view.physicalSize = Size(device.width * benchDpr, device.height * benchDpr);
        tester.view.devicePixelRatio = benchDpr;
        // The system's insets the canvas shows on this device: the status bar (or the island) and the home
        // indicator, as MediaQuery.padding (taken by the page's SafeArea and its AppBar).
        final padding = FakeViewPadding(top: device.top * benchDpr, bottom: device.bottom * benchDpr);
        tester.view.padding = padding;
        tester.view.viewPadding = padding;
        addTearDown(tester.view.reset);
        // The app's errors while the page is built, laid out and painted (an overflow, a missing picture…): kept,
        // written with the boxes; the canvas must show the same.
        final errors = <String>[];
        void record(Object error) {
          // Without the render objects' hash codes (#1a2b3), which change from run to run.
          final line = '$error'.split('\n').firstWhere((l) => l.trim().isNotEmpty, orElse: () => '').trim().replaceAll(RegExp(r'#[0-9a-f]{5}\b'), '');
          // A plugin's platform side doesn't exist under flutter test (the app on a phone has it): not the app's error.
          if (error is MissingPluginException || line.contains('MissingPluginException') || line.contains('channel-error')) return;
          // Overflows are read from the page as it ends (`_overflows`): one reported while the page was still
          // settling (a picture not loaded yet) and gone since isn't on the screen.
          if (line.contains(' overflowed by ')) return;
          if (!errors.contains(line)) errors.add(line);
        }
        final reported = FlutterError.onError;
        FlutterError.onError = (details) => record(details.exception);
        debugDisableShadows = false;
        debugDefaultTargetPlatformOverride = device.platform;
        try {
          // The page's own asynchronous errors (a plugin call that fails) are recorded too, not thrown at the test.
          await _guarded(record, () async {
            // The first page's errors (the app starts on it) aren't this page's.
            final shown = await _show(tester, page, errors.clear);
            await _image(tester, device, page);
            await _boxes(tester, device, page, shown, errors);
            // Timers a page started (its On Page Load actions) end with it.
            await tester.pumpWidget(const SizedBox());
            await tester.pump(const Duration(minutes: 1));
          });
        } catch (_) {
          debugPrint('${device.slug}/${page.name}: the app\'s errors: ${errors.join(' | ')}');
          rethrow;
        } finally {
          FlutterError.onError = reported;
          debugDisableShadows = true;
          debugDefaultTargetPlatformOverride = null;
        }
      });
    }
  }
}

/// The app's boundary: a key of each test's own (a page whose layout failed leaves its tree half-built).
var _boundary = GlobalKey();

/// Runs `body` in a zone of its own: what it throws is the test's, the errors of the futures it leaves behind go to
/// `record`.
Future<void> _guarded(void Function(Object) record, Future<void> Function() body) {
  final done = Completer<void>();
  runZonedGuarded(() async {
    try {
      await body();
      done.complete();
    } catch (error, stack) {
      if (!done.isCompleted) done.completeError(error, stack);
    }
  }, (error, stack) => record(error));
  return done.future;
}

/// The fonts google_fonts is loading, at most 30 s: a family missing from test_fonts/ (no network here) fails the
/// page with that reason instead of keeping it waiting until its test's time runs out.
Future<void> _fonts(WidgetTester tester) async {
  await tester.runAsync(() => GoogleFonts.pendingFonts().timeout(const Duration(seconds: 30),
      onTimeout: () => throw StateError('google_fonts: a family the page uses is not in test_fonts/')));
}

/// Settles the frames; a page with an endless animation (a progress indicator…) is taken as it stands.
Future<void> _settle(WidgetTester tester) async {
  try {
    await tester.pumpAndSettle(const Duration(milliseconds: 100), EnginePhase.sendSemanticsUpdate, const Duration(seconds: 10));
  } on FlutterError {
    await tester.pump(const Duration(milliseconds: 500));
  }
}

/// The app as its main() starts it, then the page: its route replacing the first page's (no page to go back to, as
/// on the canvas), `leaving` called as the first page goes. Returns the route shown.
Future<String> _show(WidgetTester tester, BenchPage page, void Function() leaving) async {
  final app = await tester.runAsync(() => pagesBenchApp());
  _boundary = GlobalKey();
  await tester.pumpWidget(RepaintBoundary(key: _boundary, child: app!));
  await _fonts(tester);
  await _settle(tester);
  final initial = tester.widget<MaterialApp>(find.byType(MaterialApp, skipOffstage: false)).initialRoute;
  if (initial != page.route) {
    final navigator = tester.state<NavigatorState>(find.byType(Navigator, skipOffstage: false).first);
    leaving();
    unawaited(navigator.pushNamedAndRemoveUntil(page.route, (_) => false));
    await _settle(tester);
  }
  await _fonts(tester);
  await _settle(tester);
  // Pictures decode outside the test's fake async zone: wait for them (as T6 does).
  final images = find.byType(Image, skipOffstage: false).evaluate().toList();
  if (images.isNotEmpty) {
    await tester.runAsync(() async {
      for (final element in images) {
        await precacheImage((element.widget as Image).image, element, onError: (error, stack) {
          FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, context: ErrorDescription('image failed to precache')));
        });
      }
    });
    await _settle(tester);
  }
  return page.route;
}

String _ref(BenchDevice device, BenchPage page, String ext) => '$benchRefs/${device.slug}/${page.name}.$ext';

Future<void> _image(WidgetTester tester, BenchDevice device, BenchPage page) async {
  final boundary = tester.renderObject<RenderRepaintBoundary>(find.byKey(_boundary, skipOffstage: false));
  final image = await tester.runAsync(() => boundary.toImage(pixelRatio: benchDpr));
  await expectLater(image!, matchesGoldenFile(Uri.file(_ref(device, page, 'png')).toString()));
  image.dispose();
}

/// Each node's outer box (the first render box under its `KeyedSubtree`, as T6), in dp from the screen's top left;
/// the nodes not built and those built several times; the app's errors. Written with --update-goldens, else
/// compared to the file.
Future<void> _boxes(WidgetTester tester, BenchDevice device, BenchPage page, String route, List<String> errors) async {
  final boxes = <String>[];
  final absent = <int>[];
  final repeated = <int>[];
  for (final MapEntry(key: id, value: kind) in page.nodes.entries) {
    final finder = find.byKey(ValueKey('$id'), skipOffstage: false);
    final count = finder.evaluate().length;
    if (count == 0) {
      absent.add(id);
      continue;
    }
    if (count > 1) {
      repeated.add(id);
      continue;
    }
    Rect r;
    try {
      r = tester.getRect(finder);
    } catch (_) {
      // Under a sliver (no render box of its own): no box.
      absent.add(id);
      continue;
    }
    String n(double v) => v.isFinite ? v.toString() : '0.0';
    boxes.add('    {"id": $id, "kind": "$kind", "rect": [${n(r.left)}, ${n(r.top)}, ${n(r.width)}, ${n(r.height)}]}');
  }
  final json = '{\n'
      '  "project": ${jsonEncode(benchProject)},\n'
      '  "device": ${jsonEncode(device.name)},\n'
      '  "page": ${jsonEncode(page.name)},\n'
      '  "route": ${jsonEncode(route)},\n'
      '  "missing_pictures": ${jsonEncode(benchMissingPictures)},\n'
      '  "errors": ${jsonEncode(errors)},\n'
      '  "overflows": ${jsonEncode(_overflows(tester))},\n'
      '  "absent": ${jsonEncode(absent)},\n'
      '  "repeated": ${jsonEncode(repeated)},\n'
      '  "boxes": [\n${boxes.join(',\n')}\n  ]\n'
      '}\n';
  final file = File(_ref(device, page, 'json'));
  if (autoUpdateGoldenFiles) {
    file.parent.createSync(recursive: true);
    file.writeAsStringSync(json);
  } else {
    expect(file.existsSync(), isTrue, reason: '${file.path}: run golden/pages/run.sh');
    expect(json, file.readAsStringSync(), reason: file.path);
  }
}

/// The Rows, Columns and Flexes that overflow once the page has settled, as Flutter reports them
/// (`DebugOverflowIndicatorMixin`): « A RenderFlex overflowed by 20 pixels on the right. », from the children's
/// boxes past the flex's own (main axis; right for a Row, bottom for a Column).
List<String> _overflows(WidgetTester tester) {
  String pixels(double v) => v > 10.0 ? v.toStringAsFixed(0) : v > 1.0 ? v.toStringAsFixed(1) : v.toStringAsPrecision(3);
  final out = <String>[];
  for (final r in tester.allRenderObjects.whereType<RenderFlex>()) {
    if (!r.attached || !r.hasSize) continue;
    var end = 0.0;
    var child = r.firstChild;
    while (child != null) {
      final data = child.parentData! as FlexParentData;
      if (child.hasSize) {
        end = r.direction == Axis.horizontal ? (data.offset.dx + child.size.width > end ? data.offset.dx + child.size.width : end)
            : (data.offset.dy + child.size.height > end ? data.offset.dy + child.size.height : end);
      }
      child = data.nextSibling;
    }
    final overflow = end - (r.direction == Axis.horizontal ? r.size.width : r.size.height);
    if (overflow > precisionErrorTolerance) {
      out.add('A RenderFlex overflowed by ${pixels(overflow)} pixels on the ${r.direction == Axis.horizontal ? 'right' : 'bottom'}.');
    }
  }
  return out;
}

/// The bench's network: images/standin.png for every address.
class _BenchHttpOverrides extends HttpOverrides {
  @override
  HttpClient createHttpClient(SecurityContext? context) => _BenchClient();
}

class _BenchClient implements HttpClient {
  @override
  bool autoUncompress = true;

  @override
  Future<HttpClientRequest> getUrl(Uri url) => openUrl('GET', url);

  /// As dart:io's: an address without a host (a relative path resolved against `Uri.base`, a file) is refused.
  @override
  Future<HttpClientRequest> openUrl(String method, Uri url) async {
    if (url.host.isEmpty) throw ArgumentError('No host specified in URI $url');
    return _BenchRequest(url);
  }

  @override
  void close({bool force = false}) {}

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}

class _BenchHeaders implements HttpHeaders {
  @override
  void add(String name, Object value, {bool preserveHeaderCase = false}) {}

  @override
  void set(String name, Object value, {bool preserveHeaderCase = false}) {}

  @override
  void forEach(void Function(String name, List<String> values) action) {}

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}

class _BenchRequest implements HttpClientRequest {
  _BenchRequest(this.uri);

  @override
  final Uri uri;

  @override
  final HttpHeaders headers = _BenchHeaders();

  @override
  bool followRedirects = true;

  @override
  int maxRedirects = 5;

  @override
  int contentLength = -1;

  @override
  bool persistentConnection = true;

  @override
  Future<void> addStream(Stream<List<int>> stream) => stream.drain<void>();

  @override
  Future<HttpClientResponse> close() async {
    final file = File('$benchImages/standin.png');
    return _BenchResponse(file.readAsBytesSync(), 200);
  }

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}

class _BenchResponse extends StreamView<List<int>> implements HttpClientResponse {
  _BenchResponse(this.bytes, this.statusCode) : super(Stream<List<int>>.value(bytes));

  final List<int> bytes;

  @override
  final int statusCode;

  @override
  String get reasonPhrase => 'OK';

  @override
  int get contentLength => bytes.length;

  @override
  HttpClientResponseCompressionState get compressionState => HttpClientResponseCompressionState.notCompressed;

  @override
  bool get isRedirect => false;

  @override
  bool get persistentConnection => false;

  @override
  List<RedirectInfo> get redirects => const [];

  @override
  final HttpHeaders headers = _BenchHeaders();

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}
