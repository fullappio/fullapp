
import 'dart:convert';
import '/backend/schema/structs/app_category_struct.dart';

List<AppCategoryStruct> appCategories(List<AppCategoryStruct> inputList, String userLang) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  // 1. Sécurité : liste vide → retour immédiat
  if (inputList.isEmpty) return [];

  // 2. Langue cible : utilise userLang directement
  //    Toute langue passée en paramètre fonctionnera automatiquement.
  final String targetLang = userLang.isNotEmpty ? userLang : 'en';

  // 3. Helper : extrait le nom localisé depuis un champ String
  //
  //    Format D1 réel (non-quoté) : {de: Action, en: Action, es: Acción}
  //    Format JSON standard       : {"de": "Action", "en": "Action"}
  //
  //    Stratégie :
  //      1. jsonDecode (JSON valide avec guillemets)
  //      2. Regex valeurs quotées   : lang: "value"
  //      3. Regex valeurs non-quotées: lang: value  ← format D1 typique
  //
  //    Priorité : langue cible → anglais (fallback) → '' (vide)
  String extractLang(String? jsonStr) {
    if (jsonStr == null || jsonStr.isEmpty) return '';

    // Tentative 1 : parsing JSON standard (clés et valeurs quotées)
    try {
      final dynamic parsed = jsonDecode(jsonStr);
      if (parsed is Map<String, dynamic>) {
        return parsed[targetLang]?.toString() ?? parsed['en']?.toString() ?? '';
      }
    } catch (_) {
      // Pas du JSON valide → fallback regex
    }

    // Tentative 2 : regex pour valeurs QUOTÉES {key: "value"}
    final regexQuotedTarget =
        RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*"([^"]*)"');
    final regexQuotedFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*"([^"]*)"');

    final quotedMatch = regexQuotedTarget.firstMatch(jsonStr)?.group(1) ??
        regexQuotedFallback.firstMatch(jsonStr)?.group(1);
    if (quotedMatch != null) return quotedMatch.trim();

    // Tentative 3 : regex pour valeurs NON-QUOTÉES {key: value, key: value}
    //    Capture tout jusqu'à la virgule ou l'accolade fermante
    final regexUnquotedTarget =
        RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*([^,}]+)');
    final regexUnquotedFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*([^,}]+)');

    return regexUnquotedTarget.firstMatch(jsonStr)?.group(1)?.trim() ??
        regexUnquotedFallback.firstMatch(jsonStr)?.group(1)?.trim() ??
        '';
  }

  // 4. Reconstruction immuable via copyWith
  //    nameLanguage passe du JSON multilangue → nom unique (langue user)
  //    Ex: "{de: Action, en: Action, fr: Action}" → "Action"
  final List<AppCategoryStruct> newList = inputList
      .map(
        (row) => AppCategoryStruct.fromSerializableMap({
          ...row.toSerializableMap(),
          'name_language': extractLang(row.nameLanguage),
        }),
      )
      .toList();

  // 5. Retour à FlutterFlow (ordre préservé — pas de shuffle pour les catégories)
  return newList;

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
