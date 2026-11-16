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
  static final Map<String, dynamic> _catalog = jsonDecode('{"en":{"txt_0312976fe9da5951":"Button","txt_07d38007b49acdd1":", ","txt_0bcf244d67e407c2":"Expandable header","txt_0f0202c2780ce439":"Subtitle","txt_1c524cbff63c52a0":"Select Location","txt_1c9bbc2f71cbc400":"In order to stream a video, this app requires permission to access the camera.","txt_2063a9d17c280fe5":"Info","txt_26273c258ddde0e1":"Select...","txt_268ecd1cef45a9a8":"Are you sure?","txt_2ceb11be2290bb1b":"Cancel","txt_3ca5029ac693b7d5":"HomePage","txt_3d58dee72d4e0c27":"Hello World","txt_3d66648413e57b96":"This app requires access to your photo library to pick pictures.","txt_422eedcc902aa1e8":"Edit Column 3","txt_422eeecc902aa39b":"Edit Column 2","txt_422eefcc902aa54e":"Edit Column 1","txt_432c79116878088e":", unlike plain text.","txt_4f522727851577e0":"Item 2","txt_4f52282785157993":"Item 3","txt_4f522a2785157cf9":"Item 1","txt_57e1992de1077b80":"This app requires permissions to record audio.","txt_5e0082de787e0365":"# Header 1\\n## Header 2\\n### Header 3\\n\\n*This text will be italic*\\n\\n**This text will be bold**","txt_666973b7f5d01698":"Front","txt_682511a6ccfc208e":", and ","txt_75d83fc3f0cfab40":"Header","txt_8ac5bd1190a37aa4":"Page Title","txt_9571e1041fbab355":"Label here...","txt_99f110d27e30b289":"Title","txt_af0f1565450c9aba":"italics","txt_af63ac4c86019afc":"1","txt_b3d4f79d9d8b71e5":"Submit","txt_b6372d0575d2999f":"underline","txt_b85774dc5d18ff0f":"Confirm","txt_c16e00a7a8b2fde2":"Back","txt_cb9d8d82dc6a6857":"Option 1","txt_cb9d8e82dc6a6a0a":"Option 2","txt_cb9d8f82dc6a6bbd":"Option 3","txt_cd32ea9bc6b26ff6":"bold","txt_d1f44f1a8bc20e67":"Email","txt_e14769c289d22dcc":"Edit Header 2","txt_e1476ac289d22f7f":"Edit Header 3","txt_e1476cc289d232e5":"Edit Header 1","txt_e240a335b3a7d81a":"Message...","txt_e5a8a25ed5bc6b1b":"RichText allows for various styles and features to be customized within one set of text, such as ","txt_ef49aec68fd1dc66":"Name"}}');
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
