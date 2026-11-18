// Gate T6 (PLAN_MIGRATION.md, phase 5): each case's page as Flutter draws it, the reference for the canvas.
// `flutter test --update-goldens` writes refs/<widget>/<case>.png and refs/<widget>/<case>.boxes.json (each node's
// box); see README.md (run.sh does every step).
import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:google_fonts/google_fonts.dart';
import 'package:provider/provider.dart';
import 'package:t6_canvas/app_state.dart';
import 'package:t6_canvas/t6_cases.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  // Network pictures and files (Image.network, Lottie.network…) of the host `t6.flowcraft.test` are the files of
  // images/ (the canvas reads the same ones: media::set_test_network); any other host answers 404.
  HttpOverrides.global = _T6HttpOverrides();
  // The theme's GoogleFonts.inter / interTight come from test_fonts/ (the files google_fonts would download),
  // never from the network and never as the test font.
  GoogleFonts.config.allowRuntimeFetching = false;
  // Icons are drawn with the SDK's Material Icons font (bundled by `uses-material-design`), which flutter_test
  // doesn't load by itself (it would draw each glyph as a box).
  setUpAll(() async {
    final loader = FontLoader('MaterialIcons')..addFont(rootBundle.load('fonts/MaterialIcons-Regular.otf'));
    await loader.load();
    // Emoji: flutter_test has no system fallback, where the app finds its colour emoji font. The bench's emoji font
    // (test_fonts/TwemojiMozilla.ttf from run.sh: COLRv0, drawn in colour by CoreText and FreeType alike) is loaded
    // under the fallback names of GoogleFonts.inter() / interTight() (`fontFamilyFallback: ['Inter']`), so a theme
    // text's emoji are drawn with it; the canvas names the same file after those families
    // (layout::text::app::set_test_fonts).
    for (final family in ['Inter', 'InterTight']) {
      await (FontLoader(family)..addFont(rootBundle.load('test_fonts/TwemojiMozilla.ttf'))).load();
    }
  });

  for (final c in t6Cases) {
    testWidgets('${c.widget}/${c.name}', (tester) async {
      tester.view.physicalSize = Size(c.width * t6Dpr, c.height * t6Dpr);
      tester.view.devicePixelRatio = t6Dpr;
      addTearDown(tester.view.reset);
      // flutter_test draws shadows solid, without their blur, unless told otherwise; the platform is the one the
      // case's device emulates (iOS on an iPhone, Android otherwise). Both are checked to be set back before the
      // tear-downs run.
      debugDisableShadows = false;
      debugDefaultTargetPlatformOverride = c.platform;
      try {
        await render(tester, c);
        await boxes(tester, c);
      } finally {
        debugDisableShadows = true;
        debugDefaultTargetPlatformOverride = null;
      }
    });
  }
}

/// Each node's outer box: the first render box under its `KeyedSubtree(key: ValueKey('<id>'))`, so with the Align,
/// Padding and SizedBox the export writes around the widget (Expanded is only parent data), in dp from the page's
/// top-left corner. Written to refs/<widget>/<case>.boxes.json with --update-goldens, else compared to it.
Future<void> boxes(WidgetTester tester, T6Case c) async {
  final lines = <String>[];
  for (final MapEntry(key: id, value: kind) in c.nodes.entries) {
    // Offstage too: a list's item scrolled out of view but still built (in the cache extent) has its box.
    final finder = find.byKey(ValueKey('$id'), skipOffstage: false);
    expect(finder, findsOneWidget, reason: 'node $id ($kind)');
    final r = tester.getRect(finder);
    lines.add('  {"id": $id, "kind": "$kind", "rect": [${r.left}, ${r.top}, ${r.width}, ${r.height}]}');
  }
  final json = '[\n${lines.join(',\n')}\n]\n';
  final file = File('refs/${c.widget}/${c.name}.boxes.json');
  if (autoUpdateGoldenFiles) {
    file.parent.createSync(recursive: true);
    file.writeAsStringSync(json);
  } else {
    expect(file.existsSync(), isTrue, reason: '${file.path}: run flutter test --update-goldens');
    expect(json, file.readAsStringSync(), reason: file.path);
  }
}

Future<void> render(WidgetTester tester, T6Case c) async {
  // A network picture that fails (the bench's network answers 404 for a file it doesn't serve) is the app's error:
  // reported to the console (in debug an Image without errorBuilder rethrows it there), the Image then showing its
  // errorBuilder or its debug error widget. Only that exception is let through.
  final reported = FlutterError.onError;
  FlutterError.onError = (details) {
    if (details.exception is! NetworkImageLoadException) reported?.call(details);
  };
  try {
    await _render(tester, c);
  } finally {
    FlutterError.onError = reported;
  }
}

/// `pumpAndSettle`; a page whose animation never ends (data_table_2's progress row: an indeterminate
/// CircularProgressIndicator) is taken as it is when it times out.
Future<void> _settle(WidgetTester tester) async {
  try {
    await tester.pumpAndSettle();
  } on FlutterError catch (e) {
    if (!e.message.contains('pumpAndSettle timed out')) rethrow;
  }
}

Future<void> _render(WidgetTester tester, T6Case c) async {
  final key = GlobalKey();
  // As the generated main.dart shows a page: its app state, the light theme.
  await tester.pumpWidget(RepaintBoundary(
    key: key,
    child: ChangeNotifierProvider.value(
      value: FFAppState(),
      child: MaterialApp(
        debugShowCheckedModeBanner: false,
        theme: ThemeData(brightness: Brightness.light),
        home: c.build(),
      ),
    ),
  ));
  await tester.runAsync(() => GoogleFonts.pendingFonts());
  await _settle(tester);
  // Pictures (Image.asset) decode outside the test's fake async zone: wait for them, so that each image has its
  // own size as in the running app once loaded (a case without pictures is left as it is).
  final images = find.byType(Image).evaluate().toList();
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
  // At the device pixel ratio (a Finder would be captured at 1.0, in logical pixels).
  final boundary = tester.renderObject<RenderRepaintBoundary>(find.byKey(key));
  final image = await tester.runAsync(() => boundary.toImage(pixelRatio: t6Dpr));
  await expectLater(image!, matchesGoldenFile('../refs/${c.widget}/${c.name}.png'));
  image.dispose();
}

/// The bench's network: `https://t6.flowcraft.test/<file>` is `images/<file>`.
class _T6HttpOverrides extends HttpOverrides {
  @override
  HttpClient createHttpClient(SecurityContext? context) => _T6Client();
}

class _T6Client implements HttpClient {
  @override
  bool autoUncompress = true;

  @override
  Future<HttpClientRequest> getUrl(Uri url) async => _T6Request(url);

  @override
  Future<HttpClientRequest> openUrl(String method, Uri url) async => _T6Request(url);

  @override
  void close({bool force = false}) {}

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}

class _T6Headers implements HttpHeaders {
  @override
  void add(String name, Object value, {bool preserveHeaderCase = false}) {}

  @override
  void set(String name, Object value, {bool preserveHeaderCase = false}) {}

  @override
  void forEach(void Function(String name, List<String> values) action) {}

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}

class _T6Request implements HttpClientRequest {
  _T6Request(this.uri);

  @override
  final Uri uri;

  @override
  final HttpHeaders headers = _T6Headers();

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
    final file = File('images/${uri.pathSegments.join('/')}');
    final found = uri.host == 't6.flowcraft.test' && file.existsSync();
    return _T6Response(found ? file.readAsBytesSync() : <int>[], found ? 200 : 404);
  }

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}

class _T6Response extends StreamView<List<int>> implements HttpClientResponse {
  _T6Response(this.bytes, this.statusCode) : super(Stream<List<int>>.value(bytes));

  final List<int> bytes;

  @override
  final int statusCode;

  @override
  String get reasonPhrase => statusCode == 200 ? 'OK' : 'Not Found';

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
  final HttpHeaders headers = _T6Headers();

  @override
  dynamic noSuchMethod(Invocation invocation) => null;
}
