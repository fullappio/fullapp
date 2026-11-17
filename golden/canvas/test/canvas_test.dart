// Gate T6 (PLAN_MIGRATION.md, phase 5): each case's page as Flutter draws it, the reference for the canvas.
// `flutter test --update-goldens` writes refs/<widget>/<case>.png; see README.md (run.sh does every step).
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:google_fonts/google_fonts.dart';
import 'package:provider/provider.dart';
import 'package:t6_canvas/app_state.dart';
import 'package:t6_canvas/t6_cases.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  // The theme's GoogleFonts.inter / interTight come from test_fonts/ (the files google_fonts would download),
  // never from the network and never as the test font.
  GoogleFonts.config.allowRuntimeFetching = false;

  for (final c in t6Cases) {
    testWidgets('${c.widget}/${c.name}', (tester) async {
      tester.view.physicalSize = Size(c.width * t6Dpr, c.height * t6Dpr);
      tester.view.devicePixelRatio = t6Dpr;
      addTearDown(tester.view.reset);
      // flutter_test draws shadows solid, without their blur, unless told otherwise (and checks it's set back
      // before the tear-downs run).
      debugDisableShadows = false;
      try {
        await render(tester, c);
      } finally {
        debugDisableShadows = true;
      }
    });
  }
}

Future<void> render(WidgetTester tester, T6Case c) async {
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
  await tester.pumpAndSettle();
  // At the device pixel ratio (a Finder would be captured at 1.0, in logical pixels).
  final boundary = tester.renderObject<RenderRepaintBoundary>(find.byKey(key));
  final image = await tester.runAsync(() => boundary.toImage(pixelRatio: t6Dpr));
  await expectLater(image!, matchesGoldenFile('../refs/${c.widget}/${c.name}.png'));
  image.dispose();
}
