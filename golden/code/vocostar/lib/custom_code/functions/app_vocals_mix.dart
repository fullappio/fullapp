
import 'dart:convert';
import '/backend/schema/structs/app_vocals_struct.dart';

List<AppVocalsStruct> appVocalsMix(List<AppVocalsStruct> inputList, String? userLang) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  // 1. Sécurité : liste vide → retour immédiat
  if (inputList.isEmpty) return [];

  // 2. Langue cible
  final String targetLang = (userLang ?? '').isNotEmpty ? userLang! : 'en';

  // 3. Helper : extrait l'URL pour la langue cible depuis un champ String JSON
  String extractUrl(String? jsonStr) {
    if (jsonStr == null || jsonStr.isEmpty) return '';

    // Tentative 1 : JSON standard {"en":"https://...","fr":"https://..."}
    try {
      final dynamic parsed = jsonDecode(jsonStr);
      if (parsed is Map<String, dynamic>) {
        return parsed[targetLang]?.toString() ?? parsed['en']?.toString() ?? '';
      }
    } catch (_) {}

    // Tentative 2 : regex pour notation JS {key: "value"} (clés non quotées)
    final regexTarget = RegExp('(?:^|[{,])\\s*$targetLang\\s*:\\s*"([^"]*)"');
    final regexFallback = RegExp('(?:^|[{,])\\s*en\\s*:\\s*"([^"]*)"');

    return regexTarget.firstMatch(jsonStr)?.group(1) ??
        regexFallback.firstMatch(jsonStr)?.group(1) ??
        '';
  }

  // 4. Reconstruction via fromSerializableMap (structs import API sans copyWith)
  final List<AppVocalsStruct> mixedList = inputList
      .map(
        (row) => AppVocalsStruct.fromSerializableMap({
          ...row.toSerializableMap(),
          'audio_video': extractUrl(row.audioVideo),
          'audio_unlock': extractUrl(row.audioUnlock),
          'audio_audio': extractUrl(row.audioAudio),
          'audio_text': extractUrl(row.audioText),
        }),
      )
      .toList();

  // 5. Mélange aléatoire
  mixedList.shuffle();

  // 6. Retour à FlutterFlow
  return mixedList;

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
