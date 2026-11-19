import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter/cupertino.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:shared_preferences/shared_preferences.dart';

// Original generator template, App ARM64 0x45bbde0 (key at 0x45bbeb5).
const _kLocaleStorageKey = '__locale_key__';

class AppLocalizations {
  AppLocalizations(this.locale);
  final Locale locale;
  static const defaultCode = 'en';
  static final Map<String, dynamic> _catalog = jsonDecode('{"en":{"txt_1c9bbc2f71cbc400":"In order to stream a video, this app requires permission to access the camera.","txt_1d318e9d0ccba86b":"Chat","txt_233f78792e4de7ba":"Integrations","txt_2df075aface0dab8":"Share","txt_3011ca19bf83690f":"One","txt_37d209ecc2ca2c65":"Stream","txt_3d58dee72d4e0c27":"Hello World","txt_3d66648413e57b96":"This app requires access to your photo library to pick pictures.","txt_57e1992de1077b80":"This app requires permissions to record audio.","txt_5d929ff1619ac0c9":"Search","txt_5e27738a2e8eb763":"Sign in","txt_656dfdc68a98502e":"Functions","txt_6d1df319e235a369":"Two","txt_72f2a02e2a5a4ee3":"Media","txt_803ce7e1a2294d50":"Files","txt_8ac5bd1190a37aa4":"Page Title","txt_9571e1041fbab355":"Label here...","txt_9cdd467fc69da2d2":"Firestore","txt_a3b6d53b60aaa982":"Widgets","txt_d9ad53251f2330a5":"Stop","txt_fde4c496049e1577":"Supabase"}}');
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
    localeNotifier.value = null;
  }
  static AppLocalizations of(BuildContext context) => Localizations.of<AppLocalizations>(context, AppLocalizations) ?? AppLocalizations(parseLocale(defaultCode));
  static const delegate = AppLocalizationsDelegate();
  String getText(String key, {String fallback = '', Map<String, String> variables = const {}}) {
    String text = (_catalog[locale.toString()]?[key] ?? fallback).toString();
    for (final entry in variables.entries) { text = text.replaceAll(RegExp(r'\{\{\s*' + RegExp.escape(entry.key) + r'\s*\}\}'), entry.value); }
    return text;
  }
}

Future<void> setAppLanguage(BuildContext context, String language) async {
  final code = AppLocalizations.resolveCode(AppLocalizations.parseLocale(language));
  AppLocalizations.localeNotifier.value = AppLocalizations.parseLocale(code);
}

// Original public helper at App ARM64 0x3f7a4a0. The rebuild's parseLocale
// above additionally supports region tags for its language selector.
Locale createLocale(String language) => language.contains('_')
    ? Locale.fromSubtags(languageCode: language.split('_').first, scriptCode: language.split('_').last)
    : Locale(language);

// Framework controls fall back to English when a selected app language has no SDK translation.
class FallbackMaterialLocalizationsDelegate extends LocalizationsDelegate<MaterialLocalizations> {
  const FallbackMaterialLocalizationsDelegate();
  @override bool isSupported(Locale locale) => true;
  @override Future<MaterialLocalizations> load(Locale locale) => GlobalMaterialLocalizations.delegate.load(GlobalMaterialLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(FallbackMaterialLocalizationsDelegate old) => false;
}
class FallbackCupertinoLocalizationsDelegate extends LocalizationsDelegate<CupertinoLocalizations> {
  const FallbackCupertinoLocalizationsDelegate();
  @override bool isSupported(Locale locale) => true;
  @override Future<CupertinoLocalizations> load(Locale locale) => GlobalCupertinoLocalizations.delegate.load(GlobalCupertinoLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(FallbackCupertinoLocalizationsDelegate old) => false;
}
class FallbackWidgetsLocalizationsDelegate extends LocalizationsDelegate<WidgetsLocalizations> {
  const FallbackWidgetsLocalizationsDelegate();
  @override bool isSupported(Locale locale) => true;
  @override Future<WidgetsLocalizations> load(Locale locale) => GlobalWidgetsLocalizations.delegate.load(GlobalWidgetsLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override bool shouldReload(FallbackWidgetsLocalizationsDelegate old) => false;
}
// Original public delegate APIs and support check, App ARM64 0x3f7a4a0.
bool _isSupportedLocale(Locale locale) {
  final language = locale.toString();
  return AppLocalizations.languages().contains(language.endsWith('_') ? language.substring(0, language.length - 1) : language);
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
class AppLocalizationsDelegate extends LocalizationsDelegate<AppLocalizations> {
  const AppLocalizationsDelegate();
  @override bool isSupported(Locale locale) => _isSupportedLocale(locale);
  @override Future<AppLocalizations> load(Locale locale) => SynchronousFuture<AppLocalizations>(AppLocalizations(locale));
  @override bool shouldReload(AppLocalizationsDelegate old) => false;
}
