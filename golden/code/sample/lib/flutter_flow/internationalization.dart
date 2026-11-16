import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter/cupertino.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:shared_preferences/shared_preferences.dart';

// Original generator template, App ARM64 0x45bbde0 (key at 0x45bbeb5).
const _kLocaleStorageKey = '__locale_key__';

class FFLocalizations {
  FFLocalizations(this.locale);
  final Locale locale;
  static const defaultCode = 'en';
  static final Map<String, dynamic> _catalog = jsonDecode('{"en":{"txt_01c1bae457ea8dab":"Reserve","txt_1c212352885f2299":"\$220","txt_27da90b4f1e23a32":"Cities","txt_2cd077df53ce32ff":"5 night stay","txt_44fa1773e1e78784":"Saved","txt_459bebbce9d21971":"Harbor town","txt_4c0e564580804679":"Name, photo and bio","txt_4f522727851577e0":"Item 2","txt_4f52282785157993":"Item 3","txt_4f522a2785157cf9":"Item 1","txt_4f522d2785158212":"Item 4","txt_4f522e27851583c5":"Item 5","txt_536ee925ea81bc5d":"Alex Doe","txt_5be3c6d61cd9182f":"Notifications","txt_63182413f7631d4c":"Edit profile","txt_63d894b1ddb06289":"Description","txt_66d7241c6bfbd38c":"2 nights","txt_6abb1cd87fe0114e":"Home","txt_7d8777b634ebc3b5":"ProfilePage","txt_7eadb44a299e7abd":"Alpine lodge","txt_91c4ad0c3dd90096":"Search destinations","txt_925013b9f5b0ab3f":"SavedPage","txt_a0ec3917baf8a0a5":"\$99","txt_b061ff5a347a296e":"Profile","txt_b64127e4e4f0b575":"Log out","txt_b98988125d6a77ee":"Choose what you hear about","txt_cce8a8827a3a2882":"Old quarter","txt_d08a02ac13bd147c":"A short description","txt_da754fe70a0b1848":"Booked!","txt_dc71496dfa9818bc":"Explore","txt_e0b1d619f9ed880c":"Beaches","txt_e5a917d6f5df7eaf":"Wake up to quiet hills, walk the trails and come back to a warm fire. Saved {{favoriteCount}} times.","txt_e78f6cdc67ce34e3":"Mountains","txt_ebef21bf0a33b81f":"5 nights","txt_fa198e7bf05de4ac":"Hi {{userName}}, where to next?","txt_fb0165adbae66a28":"alex@example.com","txt_fd12fea8d31301e1":"3 nights"}}');
  static const List<String> _languageCodes = ["en"];
  static final localeNotifier = ValueNotifier<Locale?>(null);
  static late SharedPreferences _prefs;
  static List<String> languages() => List.of(_languageCodes);
  String get languageCode => locale.toString();
  String? get languageShortCode => _languagesWithShortCode.contains(languageCode) ? '${languageCode}_short' : null;
  int get languageIndex => languages().contains(languageCode) ? languages().indexOf(languageCode) : 0;
  String getVariableText({String? enText = ''}) => [enText][languageIndex] ?? '';
  // Preserve the exact set found at App ARM64 0x3f7a4a0, including 'gr'.
  static const Set<String> _languagesWithShortCode = {
    'ar', 'az', 'ca', 'cs', 'da', 'de', 'dv', 'en', 'es', 'et',
    'fi', 'fr', 'gr', 'he', 'hi', 'hu', 'it', 'km', 'ku', 'mn',
    'ms', 'no', 'pt', 'ro', 'ru', 'rw', 'sv', 'th', 'uk', 'vi',
  };
  static Future<bool> storeLocale(String locale) => _prefs.setString(_kLocaleStorageKey, locale);
  static Locale? getStoredLocale() {
    final locale = _prefs.getString(_kLocaleStorageKey);
    return locale != null && locale.isNotEmpty ? createLocale(locale) : null;
  }
  static Locale parseLocale(String code) {
    final parts = code.replaceAll('-', '_').split('_');
    return Locale.fromSubtags(languageCode: parts[0], scriptCode: parts.length > 1 && parts[1].length == 4 ? parts[1] : null, countryCode: parts.length > 1 && parts.last.length != 4 ? parts.last : null);
  }
  static List<Locale> get supportedLocales => languages().map(parseLocale).toList();
  static String resolveCode(Locale? locale) {
    final code = locale?.toString() ?? defaultCode;
    if (_catalog.containsKey(code)) return code;
    return languages().firstWhere((key) => key.split('_').first == locale?.languageCode, orElse: () => defaultCode);
  }
  static Future<void> initialize() async {
    _prefs = await SharedPreferences.getInstance();
    // Migration preserves projects exported by this rebuild before the native trace.
    if (false && getStoredLocale() == null) {
      final legacy = _prefs.getString('ff_language');
      if (legacy != null && legacy.isNotEmpty) { await storeLocale(legacy); }
    }
    final saved = false ? getStoredLocale() : null;
    localeNotifier.value = saved != null ? parseLocale(resolveCode(saved)) : (true ? null : parseLocale(defaultCode));
  }
  static FFLocalizations of(BuildContext context) => Localizations.of<FFLocalizations>(context, FFLocalizations) ?? FFLocalizations(parseLocale(defaultCode));
  static const delegate = FFLocalizationsDelegate();
  String getText(String key, {String fallback = '', Map<String, String> variables = const {}}) {
    String text = (_catalog[locale.toString()]?[key] ?? fallback).toString();
    for (final entry in variables.entries) { text = text.replaceAll(RegExp(r'\{\{\s*' + RegExp.escape(entry.key) + r'\s*\}\}'), entry.value); }
    return text;
  }
}

Future<void> setAppLanguage(BuildContext context, String language) async {
  final code = FFLocalizations.resolveCode(FFLocalizations.parseLocale(language));
  FFLocalizations.localeNotifier.value = FFLocalizations.parseLocale(code);
  if (false) { await FFLocalizations.storeLocale(code); }
}

// Original public helper at App ARM64 0x3f7a4a0. The rebuild's parseLocale
// above additionally supports region tags for its language selector.
Locale createLocale(String language) => language.contains('_')
    ? Locale.fromSubtags(languageCode: language.split('_').first, scriptCode: language.split('_').last)
    : Locale(language);

// Framework controls fall back to English when a selected app language has no SDK translation.
class FFMaterialDelegate extends LocalizationsDelegate<MaterialLocalizations> {
  const FFMaterialDelegate();
  @override bool isSupported(Locale locale) => true;
  @override Future<MaterialLocalizations> load(Locale locale) => GlobalMaterialLocalizations.delegate.load(GlobalMaterialLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(FFMaterialDelegate old) => false;
}
class FFCupertinoDelegate extends LocalizationsDelegate<CupertinoLocalizations> {
  const FFCupertinoDelegate();
  @override bool isSupported(Locale locale) => true;
  @override Future<CupertinoLocalizations> load(Locale locale) => GlobalCupertinoLocalizations.delegate.load(GlobalCupertinoLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(FFCupertinoDelegate old) => false;
}
class FFWidgetsDelegate extends LocalizationsDelegate<WidgetsLocalizations> {
  const FFWidgetsDelegate();
  @override bool isSupported(Locale locale) => true;
  @override Future<WidgetsLocalizations> load(Locale locale) => GlobalWidgetsLocalizations.delegate.load(GlobalWidgetsLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(FFWidgetsDelegate old) => false;
}
// Original public delegate APIs and support check, App ARM64 0x3f7a4a0.
bool _isSupportedLocale(Locale locale) {
  final language = locale.toString();
  return FFLocalizations.languages().contains(language.endsWith('_') ? language.substring(0, language.length - 1) : language);
}
class FallbackMaterialLocalizationDelegate extends LocalizationsDelegate<MaterialLocalizations> {
  const FallbackMaterialLocalizationDelegate();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<MaterialLocalizations> load(Locale locale) => SynchronousFuture<MaterialLocalizations>(const DefaultMaterialLocalizations());
  @override bool shouldReload(FallbackMaterialLocalizationDelegate old) => false;
}
class FallbackCupertinoLocalizationDelegate extends LocalizationsDelegate<CupertinoLocalizations> {
  const FallbackCupertinoLocalizationDelegate();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<CupertinoLocalizations> load(Locale locale) => SynchronousFuture<CupertinoLocalizations>(const DefaultCupertinoLocalizations());
  @override bool shouldReload(FallbackCupertinoLocalizationDelegate old) => false;
}
class FFLocalizationsDelegate extends LocalizationsDelegate<FFLocalizations> {
  const FFLocalizationsDelegate();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<FFLocalizations> load(Locale locale) => SynchronousFuture<FFLocalizations>(FFLocalizations(locale));
  @override bool shouldReload(FFLocalizationsDelegate old) => false;
}
