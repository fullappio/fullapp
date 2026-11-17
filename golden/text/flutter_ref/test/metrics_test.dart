// Dumps Flutter's TextPainter / ui.Paragraph metrics for the golden text cases.
// `flutter test` runs flutter_tester with --use-test-fonts, which disables system font fallback.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:text_ref/dump.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  final fonts = Platform.environment['TEXT_FONTS'] ?? '../../../assets';
  for (final (cases, out) in [('../cases.json', '../flutter.json'), ('../cases_settings.json', '../flutter_settings.json')]) {
    test('dump $cases', () async {
      File(out).writeAsStringSync(await dumpAll(cases, fonts));
    });
  }
}
