
import 'dart:convert';
import '/backend/schema/structs/app_question_struct.dart';

List<AppQuestionStruct> appQuestions(List<AppQuestionStruct> inputList, String userLang) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  // 1. Sécurité : liste vide → retour immédiat
  if (inputList.isEmpty) return [];

  // 2. Langue cible
  final String targetLang = userLang.isNotEmpty ? userLang : 'en';

  // 3. Helper : extrait le texte localisé depuis un champ String JSON
  String extractLang(String? jsonStr) {
    if (jsonStr == null || jsonStr.isEmpty) return '';

    // Tentative 1 : JSON standard {"en":"...","fr":"..."}
    try {
      final dynamic parsed = jsonDecode(jsonStr);
      if (parsed is Map<String, dynamic>) {
        return parsed[targetLang]?.toString() ?? parsed['en']?.toString() ?? '';
      }
    } catch (_) {}

    // Tentative 2 : regex pour valeurs QUOTÉES {key: "value"}
    final regexQuotedTarget =
        RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*"([^"]*)"');
    final regexQuotedFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*"([^"]*)"');

    final quotedMatch = regexQuotedTarget.firstMatch(jsonStr)?.group(1) ??
        regexQuotedFallback.firstMatch(jsonStr)?.group(1);
    if (quotedMatch != null) return quotedMatch.trim();

    // Tentative 3 : regex pour valeurs NON-QUOTÉES {key: value}
    final regexUnquotedTarget =
        RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*([^,}]+)');
    final regexUnquotedFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*([^,}]+)');

    return regexUnquotedTarget.firstMatch(jsonStr)?.group(1)?.trim() ??
        regexUnquotedFallback.firstMatch(jsonStr)?.group(1)?.trim() ??
        '';
  }

  // 4. Reconstruction immuable via copyWith
  final List<AppQuestionStruct> newList = inputList
      .map(
        (row) => AppQuestionStruct.fromSerializableMap({
          ...row.toSerializableMap(),
          'question': extractLang(row.question),
        }),
      )
      .toList();

  // 5. Retour à FlutterFlow
  return newList;

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
