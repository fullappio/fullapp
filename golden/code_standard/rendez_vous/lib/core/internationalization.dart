import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// The app's language, which the app can change while it runs (Set App Language, a Language Selector).
///
/// The texts themselves are Flutter's localizations: `flutter gen-l10n` makes `AppLocalizations`
/// (lib/l10n/app_localizations.dart) from the .arb files of lib/l10n/, and a widget reads one with
/// `AppLocalizations.of(context)!.hello`.
abstract final class AppLanguage {
  /// The project's default language.
  static const defaultCode = 'en';

  /// The project's languages, in its order (Settings › Languages).
  static const List<String> codes = ['en', 'fr'];

  /// The language chosen in the app; null: the device's.
  static final localeNotifier = ValueNotifier<Locale?>(null);

  static List<Locale> get supportedLocales => codes.map(parseLocale).toList();

  /// `pt_BR` as a Locale.
  static Locale parseLocale(String code) {
    final parts = code.replaceAll('-', '_').split('_');
    return Locale.fromSubtags(languageCode: parts[0], scriptCode: parts.length > 1 && parts[1].length == 4 ? parts[1] : null, countryCode: parts.length > 1 && parts.last.length != 4 ? parts.last : null);
  }

  /// The project's language for `locale`: the same one, else one of its language, else the default.
  static String resolveCode(Locale? locale) {
    final code = locale?.toString() ?? defaultCode;
    if (codes.contains(code)) return code;
    return codes.firstWhere((key) => key.split('_').first == locale?.languageCode, orElse: () => defaultCode);
  }

  static late SharedPreferences _prefs;
  static const _storageKey = '__locale_key__';

  /// Keeps the language chosen for the next launches.
  static Future<bool> storeLocale(String code) => _prefs.setString(_storageKey, code);

  /// The language kept from the last launch (under its older key `ff_language` too).
  static Locale? getStoredLocale() {
    final code = _prefs.getString(_storageKey) ?? _prefs.getString('ff_language');
    return code != null && code.isNotEmpty ? parseLocale(code) : null;
  }

  /// The language at start (main.dart).
  static Future<void> initialize() async {
    _prefs = await SharedPreferences.getInstance();
    final saved = getStoredLocale();
    localeNotifier.value = saved != null ? parseLocale(resolveCode(saved)) : null;
  }
}

/// Changes the app's language (Set App Language, a Language Selector).
Future<void> setAppLanguage(BuildContext context, String language) async {
  final code = AppLanguage.resolveCode(AppLanguage.parseLocale(language));
  AppLanguage.localeNotifier.value = AppLanguage.parseLocale(code);
  await AppLanguage.storeLocale(code);
}

// Flutter's own texts (a date picker's, a text field's menu) in English when it has none in the app's language.
class FallbackMaterialLocalizationsDelegate extends LocalizationsDelegate<MaterialLocalizations> {
  const FallbackMaterialLocalizationsDelegate();
  @override
  bool isSupported(Locale locale) => true;
  @override
  Future<MaterialLocalizations> load(Locale locale) => GlobalMaterialLocalizations.delegate.load(GlobalMaterialLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override
  bool shouldReload(FallbackMaterialLocalizationsDelegate old) => false;
}

class FallbackCupertinoLocalizationsDelegate extends LocalizationsDelegate<CupertinoLocalizations> {
  const FallbackCupertinoLocalizationsDelegate();
  @override
  bool isSupported(Locale locale) => true;
  @override
  Future<CupertinoLocalizations> load(Locale locale) => GlobalCupertinoLocalizations.delegate.load(GlobalCupertinoLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override
  bool shouldReload(FallbackCupertinoLocalizationsDelegate old) => false;
}

class FallbackWidgetsLocalizationsDelegate extends LocalizationsDelegate<WidgetsLocalizations> {
  const FallbackWidgetsLocalizationsDelegate();
  @override
  bool isSupported(Locale locale) => true;
  @override
  Future<WidgetsLocalizations> load(Locale locale) => GlobalWidgetsLocalizations.delegate.load(GlobalWidgetsLocalizations.delegate.isSupported(locale) ? locale : const Locale('en'));
  @override
  bool shouldReload(FallbackWidgetsLocalizationsDelegate old) => false;
}
