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
  static final Map<String, dynamic> _catalog = jsonDecode('{"en":{"txt_0312976fe9da5951":"Button","txt_098a5a8b3f7ab919":"En attente de confirmation","txt_0bcf244d67e407c2":"Expandable header","txt_0cda61ebf7ac832b":"Bilan complet","txt_0da7c24afa41c0f8":"30 min • Premier rendez-vous ou suivi","txt_0eb7f473a02b60af":"Consultation — Mar. 14 oct. • 11:00","txt_0f0202c2780ce439":"Subtitle","txt_102586e68d384e11":"Nom complet","txt_1227fe84d5200aff":"4. Vos coordonnées","txt_169996f3e7741304":"Consultation","txt_1929a600a0a29a3a":"Consultation (30 min)","txt_1d9e74f0e4c1879a":"Shown when it is false","txt_1f2b56e5531f19a5":"Prendre rendez-vous","txt_2056cbfbb09c3050":"1. Choisissez un service","txt_232d5092c1676fd8":"Motif, précisions…","txt_24579260b47062c8":"09:00","txt_2458ba6d97a20a59":"17:00","txt_24620460b4797903":"09:30","txt_2a0027959ce14785":"<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>","txt_3ca5029ac693b7d5":"HomePage","txt_3d58dee72d4e0c27":"Hello World","txt_422eedcc902aa1e8":"Edit Column 3","txt_422eeecc902aa39b":"Edit Column 2","txt_422eefcc902aa54e":"Edit Column 1","txt_43d6b78b31a004a0":"Urgence","txt_48dba5acac51701b":"Téléphone","txt_50395a0acd8b2739":"2. Choisissez une date","txt_57e1a3368fa6b4a6":"Votre demande a bien été enregistrée. Vous recevrez un rappel avant votre rendez-vous.","txt_5842d8fe7282a548":"Shown when the condition is true","txt_5dd951c28f067d5f":"Confirmer le rendez-vous","txt_61b542a967b29513":"60 min • Examen approfondi","txt_62fdc5360761f62d":"Bilan complet — Jeu. 20 nov. • 14:00","txt_638a2eaab2180a89":"Nos services","txt_63f5b9c451b08734":"Confirmation","txt_64141b025d76e08c":"Terminé","txt_69e54cdedb237632":"Ex. : 06 12 34 56 78","txt_6c07067f6a6d69ef":"11:00","txt_77f0345e61231ea0":"15:30","txt_7b2bc77ef679636e":"Nouveau rendez-vous","txt_7e367b726b216cc9":"Urgence (15 min)","txt_7faca0a36ba047d3":"Sélectionnez un service","txt_8499df1552595cc4":"Retour à l\'accueil","txt_886fd9a750aec541":"15 min • Créneau prioritaire","txt_8fcc9759add654c5":"Bienvenue !","txt_9836be19fa8f043c":"Sam","txt_99f110d27e30b289":"Title","txt_a2d1dc045ecac767":"Tooltip message","txt_a6f032f3b43d1e42":"Ex. : Marie Dupont","txt_a92d314acd3eca3c":"Rendez-vous confirmé !","txt_ad3e3c8146fc920f":"Status","txt_b3d4f79d9d8b71e5":"Submit","txt_b7aa23be5702d605":"Consultation — Lun. 10 nov. • 09:30","txt_bc10059b390b79f5":"3. Choisissez un créneau","txt_bc62a52d12cd0220":"À venir","txt_be9d49f35ddcc911":"Passés","txt_c296940649d5a349":"See you tomorrow!","txt_c3cb58bb965cdfa4":"Réservez votre rendez-vous en quelques secondes.","txt_c9f8207ee4ad6ad1":"Notes (optionnel)","txt_ca7fed2bef53cb99":"Role","txt_cae8e52cccffb842":"Ex. : marie@exemple.fr","txt_cb9d8d82dc6a6857":"Option 1","txt_cb9d8e82dc6a6a0a":"Option 2","txt_cb9d8f82dc6a6bbd":"Option 3","txt_d1f44f1a8bc20e67":"Email","txt_d8714464e06ae467":"16:30","txt_d982c6768ad79c4a":"10:00","txt_e13cac9bfef73a14":"Mes rendez-vous","txt_e576665581966736":"14:00","txt_e8bc9d5d54d92050":"Bilan complet (60 min)","txt_ef49aec68fd1dc66":"Name","txt_f1a8890a1369db17":"Confirmé"},"fr":{"txt_0312976fe9da5951":"Button","txt_098a5a8b3f7ab919":"En attente de confirmation","txt_0bcf244d67e407c2":"Expandable header","txt_0cda61ebf7ac832b":"Bilan complet","txt_0da7c24afa41c0f8":"30 min • Premier rendez-vous ou suivi","txt_0eb7f473a02b60af":"Consultation — Mar. 14 oct. • 11:00","txt_0f0202c2780ce439":"Subtitle","txt_102586e68d384e11":"Nom complet","txt_1227fe84d5200aff":"4. Vos coordonnées","txt_169996f3e7741304":"Consultation","txt_1929a600a0a29a3a":"Consultation (30 min)","txt_1d9e74f0e4c1879a":"Shown when it is false","txt_1f2b56e5531f19a5":"Prendre rendez-vous","txt_2056cbfbb09c3050":"1. Choisissez un service","txt_232d5092c1676fd8":"Motif, précisions…","txt_24579260b47062c8":"09:00","txt_2458ba6d97a20a59":"17:00","txt_24620460b4797903":"09:30","txt_2a0027959ce14785":"<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>","txt_3ca5029ac693b7d5":"HomePage","txt_3d58dee72d4e0c27":"Hello World","txt_422eedcc902aa1e8":"Edit Column 3","txt_422eeecc902aa39b":"Edit Column 2","txt_422eefcc902aa54e":"Edit Column 1","txt_43d6b78b31a004a0":"Urgence","txt_48dba5acac51701b":"Téléphone","txt_50395a0acd8b2739":"2. Choisissez une date","txt_57e1a3368fa6b4a6":"Votre demande a bien été enregistrée. Vous recevrez un rappel avant votre rendez-vous.","txt_5842d8fe7282a548":"Shown when the condition is true","txt_5dd951c28f067d5f":"Confirmer le rendez-vous","txt_61b542a967b29513":"60 min • Examen approfondi","txt_62fdc5360761f62d":"Bilan complet — Jeu. 20 nov. • 14:00","txt_638a2eaab2180a89":"Nos services","txt_63f5b9c451b08734":"Confirmation","txt_64141b025d76e08c":"Terminé","txt_69e54cdedb237632":"Ex. : 06 12 34 56 78","txt_6c07067f6a6d69ef":"11:00","txt_77f0345e61231ea0":"15:30","txt_7b2bc77ef679636e":"Nouveau rendez-vous","txt_7e367b726b216cc9":"Urgence (15 min)","txt_7faca0a36ba047d3":"Sélectionnez un service","txt_8499df1552595cc4":"Retour à l\'accueil","txt_886fd9a750aec541":"15 min • Créneau prioritaire","txt_8fcc9759add654c5":"Bienvenue !","txt_9836be19fa8f043c":"Sam","txt_99f110d27e30b289":"Title","txt_a2d1dc045ecac767":"Tooltip message","txt_a6f032f3b43d1e42":"Ex. : Marie Dupont","txt_a92d314acd3eca3c":"Rendez-vous confirmé !","txt_ad3e3c8146fc920f":"Status","txt_b3d4f79d9d8b71e5":"Submit","txt_b7aa23be5702d605":"Consultation — Lun. 10 nov. • 09:30","txt_bc10059b390b79f5":"3. Choisissez un créneau","txt_bc62a52d12cd0220":"À venir","txt_be9d49f35ddcc911":"Passés","txt_c296940649d5a349":"See you tomorrow!","txt_c3cb58bb965cdfa4":"Réservez votre rendez-vous en quelques secondes.","txt_c9f8207ee4ad6ad1":"Notes (optionnel)","txt_ca7fed2bef53cb99":"Role","txt_cae8e52cccffb842":"Ex. : marie@exemple.fr","txt_cb9d8d82dc6a6857":"Option 1","txt_cb9d8e82dc6a6a0a":"Option 2","txt_cb9d8f82dc6a6bbd":"Option 3","txt_d1f44f1a8bc20e67":"Email","txt_d8714464e06ae467":"16:30","txt_d982c6768ad79c4a":"10:00","txt_e13cac9bfef73a14":"Mes rendez-vous","txt_e576665581966736":"14:00","txt_e8bc9d5d54d92050":"Bilan complet (60 min)","txt_ef49aec68fd1dc66":"Name","txt_f1a8890a1369db17":"Confirmé"}}');
  static const List<String> _languageCodes = ["en","fr"];
  static final localeNotifier = ValueNotifier<Locale?>(null);
  static late SharedPreferences _prefs;
  static List<String> languages() => List.of(_languageCodes);
  String get languageCode => locale.toString();
  String? get languageShortCode => _languagesWithShortCode.contains(languageCode) ? '${languageCode}_short' : null;
  int get languageIndex => languages().contains(languageCode) ? languages().indexOf(languageCode) : 0;
  String getVariableText({String? enText = '', String? frText = ''}) => [enText, frText][languageIndex] ?? '';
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
    if (getStoredLocale() == null) {
      final legacy = _prefs.getString('ff_language');
      if (legacy != null && legacy.isNotEmpty) { await storeLocale(legacy); }
    }
    final saved = getStoredLocale();
    localeNotifier.value = saved != null ? parseLocale(resolveCode(saved)) : null;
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
  await AppLocalizations.storeLocale(code);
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
