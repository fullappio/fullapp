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
  static final Map<String, dynamic> _catalog = jsonDecode('{"en":{"txt_051c6946dbac44cf":"How do I cancel my subscription ?","txt_05b5a4358c87c0f4":"Continue with Apple","txt_05d340d5ab9891a7":"Generate the same AI voice change with a different voice","txt_08e6bd98452e6bb9":"Audio","txt_09612b07b5ecb5a5":"[]","txt_0d54da184d52af43":"[app_question item -> question]","txt_0f2baa0fa0ce10a9":"Frequently Asked Questions","txt_10bda981fe095518":"badge","txt_12c5c05b26c0867e":"AI Processing","txt_15361efa1eef6aee":"Get Started","txt_1d707488ea5b1812":"Terms of Service","txt_205b3e04ad286caa":"Already have an account?","txt_2492f5fb1b05b45e":"Text","txt_255857544a9d5ec0":"Reset","txt_30658fd5b4a8fa27":"[vocalName]","txt_312f2c9bdec33b4a":"Continue\\n","txt_3177a03c22edac24":"[menu item -> name_language]","txt_3539ec10443ffca5":"Can\'t find what your are looking for ?","txt_361591019b234231":"Let\'s make magic","txt_382a2aa3984474dd":"Create","txt_39c9cf3ad36d5bf0":"AI Voice Ready To Use","txt_40df9574f55c1d88":"[textButton]","txt_45cb501abd43ba52":"Generate","txt_51a431d68ff7c47b":"Continue with Google","txt_5273182be44be9e0":"YOUR BALANCE: 1,250","txt_572abb5432c8d438":"xffg","txt_5a95b0e2ff60eae4":"Model Training","txt_5e2654fb8587f442":"Clone","txt_635294187a8510e6":"PROCESSING","txt_63f245762426d9e6":"Select a Package","txt_6fba7be94326e4b4":"textRight","txt_7328861264685b69":"Transform your voice into any celebrity or character. Clone it. Generate HD content. In seconds.","txt_7611ae363fb3ad11":"Your creations will appear here.","txt_7c3121c1d03ef117":"No, You will not incur any changes if you decide to cancel your subscription","txt_7d00063d92ed2821":"Delete Account","txt_7e904338f58cb482":"[timeTotal]","txt_8031a80d73f6ebe0":"number","txt_81353fe8cbd1341d":"The Payments processed through your App Store accounts, where you have already registered your payments details","txt_817829bd262b666a":"Ready for a custom experience? Let’s set up your profile.","txt_81ecf2d4386b8e84":"Continue","txt_82c9d9d1daf3793c":"The time depends on your internet speed","txt_85186a61e0d55bac":"Video","txt_8669cad2a6e8479f":"Rest assured that your credit card details are protected by the secure systems of the  Store. All payments are conducted through their secure payment system, ensuring the safety of your information.","txt_8a4ff2bd9c13498c":"Record","txt_8c3fbe096dee6a1e":"Are my credit card details kept secure ?","txt_8e5a41ace9214ae0":"For a hyper-realistic AI clone, record clear speech in a quiet environment without background noise.","txt_91ebe324f123efd3":"textUp","txt_92a414b01aa218e7":"Keep Original Accent","txt_a09c121fddea4dc5":"Maybe Later","txt_a50f9c537075782a":"How are the payments processed ? ","txt_a7be82ffb2619d55":"credits","txt_ab07cf2bfae8483f":"Privacy Policy","txt_af63f54c86021707":"x","txt_b05d9dcc7254753f":"Unlock premium features and exclusive content","txt_b6d0b61921c7f30c":"sub1","txt_b6d0b81921c7f672":"sub3","txt_b6d0b91921c7f825":"sub2","txt_b9c85264a27b0ce3":"[appOnBoard item -> title]","txt_bb4d017034be5ad3":"\$4.99","txt_bf3f8a57f63f997f":"YOUR VOICE UNLIMITED","txt_c0672135930a14f0":"Library","txt_c1611c0558728a2a":"Position","txt_c1833a3c49052dab":"textLeft","txt_c47a25825d2ecfc7":"[reponse item -> name_language]","txt_c4bcadba8e631b86":"name","txt_c84410561a2a8073":"Create an account","txt_ca974356724f8230":"Log In","txt_cb9d8d82dc6a6857":"Option 1","txt_cb9d8e82dc6a6a0a":"Option 2","txt_cb9d8f82dc6a6bbd":"Option 3","txt_d39ae89c04b9191c":"[appCategory item -> name_language]","txt_d8bb09f23d25d567":"language...","txt_d9ad53251f2330a5":"Stop","txt_da31296c0c1b6029":"title","txt_dc338f6f9a15cfb6":"Generate ","txt_df7b3f29f38ae8ec":"Performance processing","txt_e24c974413f3f66a":"BEST VALUE","txt_e2c6909e5f0c47a8":"Sign in account","txt_e5b2b88af6123e52":"[createdAt]","txt_e7bf71510ec1a643":"You can cancel your subscription at any time through the subscription settings in your user account. Access these settings directly in the app or via the app store where you downloaded VoooStar","txt_e98ef8827765fb26":"textDown","txt_ecfc86f71872e232":"Get More Credits","txt_ef49aec68fd1dc66":"Name","txt_ef6de8c46e3424b2":"voiceName","txt_f0561c87ea5f069e":"Enable Notifications","txt_f91b0146e84a20ea":"AI Architecture","txt_f9634e8349925344":"[appOnBoard item -> text]","txt_fce168264ebfce1f":"If I cancel my subscription, will I be charged ?","txt_fea8af66010f0fb7":"Clone Your Voice"}}');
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
