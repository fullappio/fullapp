// Dumps Flutter's TextPainter / ui.Paragraph metrics for the golden text cases.
// `flutter test` runs flutter_tester with --use-test-fonts, which disables system font fallback.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:text_ref/dump.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  final fonts = Platform.environment['TEXT_FONTS'] ?? '../../../assets';
  // The glyph scaler is the platform's (CoreText on macOS, FreeType on Linux): its numbers differ by ~1e-4 px, so
  // each OS has its own references; macOS keeps the plain names.
  final os = Platform.isMacOS ? '' : '.${Platform.operatingSystem}';
  for (final (cases, out) in [('../cases.json', '../flutter$os.json'), ('../cases_settings.json', '../flutter_settings$os.json')]) {
    test('dump $cases', () async {
      File(out).writeAsStringSync(await dumpAll(cases, fonts));
    });
  }
}
