
import 'dart:convert';

dynamic parseJson(String? textString) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  if (textString == null) return {};
  final trimmed = textString.trim();
  if (trimmed.isEmpty) return {};
  if (trimmed == 'null') return {};
  if (trimmed == 'undefined') return {};
  try {
    final decoded = jsonDecode(trimmed);
    if (decoded == null) return {};
    return decoded;
  } catch (e) {
    return {};
  }

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
