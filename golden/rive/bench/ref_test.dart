import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rive/rive.dart';

// Cases: file|artboard(or empty)|animations(comma, or '-' for none)|type(once/loop)|autoplay|fit|w|h|out[|seconds]
void main() {
  final cases = File(Platform.environment['CASES'] ?? 'cases.txt').readAsLinesSync().where((l) => l.trim().isNotEmpty && !l.startsWith('#'));
  for (final line in cases) {
    final f = line.split('|');
    testWidgets(f[8], (tester) async {
      final bytes = File(f[0]).readAsBytesSync();
      late RiveFile file;
      await tester.runAsync(() async {
        await RiveFile.initialize();
        file = RiveFile.import(ByteData.sublistView(bytes));
        // Embedded images and fonts decode asynchronously: let them finish.
        await Future<void>.delayed(const Duration(milliseconds: 300));
      });
      final names = (f[2] == '-' || f[2] == '!') ? <String>[] : f[2].split(',').map((s) => s.trim()).toList();
      final auto = f[4] == 'true';
      final controllers = names.map<RiveAnimationController>((n) => f[3] == 'loop' ? SimpleAnimation(n, autoplay: auto) : OneShotAnimation(n, autoplay: auto)).toList();
      final fit = BoxFit.values.firstWhere((b) => b.name == f[5]);
      final w = double.parse(f[6]), h = double.parse(f[7]);
      final key = GlobalKey();
      // '!': the artboard drawn as is by a Rive widget (no controller), for files without animations.
      final Widget child = f[2] == '!'
          ? Rive(artboard: (f[1].isEmpty ? file.mainArtboard : file.artboardByName(f[1])!).instance(), fit: fit)
          : RiveAnimation.direct(file, artboard: f[1].isEmpty ? null : f[1], fit: fit, controllers: controllers);
      await tester.pumpWidget(Directionality(textDirection: TextDirection.ltr, child: Center(child: RepaintBoundary(key: key, child: Container(width: w, height: h, child: child)))));
      await tester.pump();
      if (f.length > 9) { final ms = (double.parse(f[9]) * 1000).round(); var done = 0; while (done < ms) { final maxStep = f.length > 10 ? int.parse(f[10]) : 16; final step = (ms - done) < maxStep ? (ms - done) : maxStep; await tester.pump(Duration(milliseconds: step)); done += step; } }
      // A widget that threw (no artboard, no animation: FormatException in _init) draws the error widget: no reference.
      if (tester.takeException() != null) { File('out/${f[8]}.error').writeAsStringSync('threw'); return; }
      final boundary = key.currentContext!.findRenderObject() as RenderRepaintBoundary;
      await tester.runAsync(() async {
        final image = await boundary.toImage(pixelRatio: 1.0);
        final data = await image.toByteData(format: ui.ImageByteFormat.rawRgba);
        File('out/${f[8]}.rgba').writeAsBytesSync(data!.buffer.asUint8List());
        File('out/${f[8]}.size').writeAsStringSync('${image.width} ${image.height}');
      });
    });
  }
}
