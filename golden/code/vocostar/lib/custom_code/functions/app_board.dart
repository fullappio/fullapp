
import 'dart:convert';
import '/backend/schema/structs/app_board_struct.dart';

List<AppBoardStruct> appBoard(List<AppBoardStruct> inputList, String userLang) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  // 1. Sécurité : liste vide → retour immédiat
  if (inputList.isEmpty) return [];

  // 2. Langue cible
  final String targetLang = userLang.isNotEmpty ? userLang : 'en';

  // 3. Helper : extrait la valeur localisée depuis un champ JSON multilingue
  //
  //    Format D1 réel (non-quoté) : {de: Texte, en: Text, fr: Texte}
  //    Format JSON standard       : {"de": "Texte", "en": "Text"}
  //
  //    Priorité : langue cible → anglais (fallback) → '' (vide)
  String extractLang(String? jsonStr) {
    if (jsonStr == null || jsonStr.isEmpty) return '';

    // Tentative 1 : parsing JSON standard
    try {
      final dynamic parsed = jsonDecode(jsonStr);
      if (parsed is Map<String, dynamic>) {
        return parsed[targetLang]?.toString() ?? parsed['en']?.toString() ?? '';
      }
    } catch (_) {}

    // Tentative 2 : regex valeurs QUOTÉES  {key: "value"}
    final regexQuotedTarget =
        RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*"([^"]*)"');
    final regexQuotedFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*"([^"]*)"');

    final quotedMatch = regexQuotedTarget.firstMatch(jsonStr)?.group(1) ??
        regexQuotedFallback.firstMatch(jsonStr)?.group(1);
    if (quotedMatch != null) return quotedMatch.trim();

    // Tentative 3 : regex valeurs NON-QUOTÉES  {key: value, key: value}
    final regexUnquotedTarget =
        RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*([^,}]+)');
    final regexUnquotedFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*([^,}]+)');

    return regexUnquotedTarget.firstMatch(jsonStr)?.group(1)?.trim() ??
        regexUnquotedFallback.firstMatch(jsonStr)?.group(1)?.trim() ??
        '';
  }

  // 4. Reconstruction : title et text passent du JSON multilangue
  //    → valeur unique dans la langue de l'utilisateur
  final List<AppBoardStruct> newList = inputList
      .map(
        (row) => AppBoardStruct.fromSerializableMap({
          ...row.toSerializableMap(),
          'title': extractLang(row.title),
          'text': extractLang(row.text),
        }),
      )
      .toList();

  // 5. Retour à FlutterFlow (ordre préservé via index)
  return newList;

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
