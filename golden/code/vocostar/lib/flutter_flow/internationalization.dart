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
  static final Map<String, dynamic> _catalog = jsonDecode('{"en":{"txt_0385c947bfc1be72":"[sub1]","txt_0388c947bfc3f449":"[sub2]","txt_038cc547bfc7d654":"[sub3]","txt_051c6946dbac44cf":"How do I cancel my subscription ?","txt_05b5a4358c87c0f4":"Continue with Apple","txt_05d340d5ab9891a7":"Generate the same AI voice change with a different voice","txt_08e6bd98452e6bb9":"Audio","txt_0cb57bee6598820b":"[textUp]","txt_0e8ed60ec0dbec3e":"[voiceName]","txt_0ec07d85cc342923":"[title]","txt_0f2baa0fa0ce10a9":"Frequently Asked Questions","txt_12c5c05b26c0867e":"AI Processing","txt_1313bdf15639e9f5":"UserLibrary","txt_15361efa1eef6aee":"Get Started","txt_15b1b362bdcb32bb":"[textBadge]","txt_183460e9b8037c73":"[textLeft]","txt_1d707488ea5b1812":"Terms of Service","txt_205b3e04ad286caa":"Already have an account?","txt_2492f5fb1b05b45e":"Text","txt_255857544a9d5ec0":"Reset","txt_2a98efdf3ecb9fbe":"[appBoard]","txt_2e1635fbc9edcc70":"UserVocals","txt_312f2c9bdec33b4a":"Continue\\n","txt_3539ec10443ffca5":"Can\'t find what your are looking for ?","txt_361591019b234231":"Let\'s make magic","txt_39c9cf3ad36d5bf0":"AI Voice Ready To Use","txt_40df9574f55c1d88":"[textButton]","txt_45cb501abd43ba52":"Generate","txt_485ed4fad94b1532":"SettingsLanguage","txt_48f728ea34f6f579":"PrivacyPolicy","txt_4919e69618bb2517":"UserClone","txt_4e537277e208a410":"onboard00","txt_4e537377e208a5c3":"onboard01","txt_4e537477e208a776":"onboard02","txt_4e537577e208a929":"onboard03","txt_4e537677e208aadc":"onboard04","txt_4e537777e208ac8f":"onboard05","txt_51a431d68ff7c47b":"Continue with Google","txt_5273182be44be9e0":"YOUR BALANCE: 1,250","txt_56485cc6bd478e7c":"SettingsTicket","txt_5a95b0e2ff60eae4":"Model Training","txt_5e2654fb8587f442":"Clone","txt_5f3d0cec385506e3":"[credits]","txt_635294187a8510e6":"PROCESSING","txt_63f245762426d9e6":"Select a Package","txt_651d87d8e899cfc7":"UserUpload","txt_66f6a66ebeba1e7f":"[timePosition]","txt_68f525fd860e1d23":"UserRecordAudio","txt_6ca122588afdb8d4":"[textDown]","txt_7328861264685b69":"Transform your voice into any celebrity or character. Clone it. Generate HD content. In seconds.","txt_74c298c5d18d98f4":"[name]","txt_7611ae363fb3ad11":"Your creations will appear here.","txt_76e6cb739d924a52":"[price]","txt_7ac5a095934e1210":"UserRecordText","txt_7c17f763ffe4940f":"SettingsSupport","txt_7c3121c1d03ef117":"No, You will not incur any changes if you decide to cancel your subscription","txt_7d00063d92ed2821":"Delete Account","txt_7e904338f58cb482":"[timeTotal]","txt_81353fe8cbd1341d":"The Payments processed through your App Store accounts, where you have already registered your payments details","txt_817829bd262b666a":"Ready for a custom experience? Let’s set up your profile.","txt_81ecf2d4386b8e84":"Continue","txt_82c9d9d1daf3793c":"The time depends on your internet speed","txt_83cf8e8f9081468b":"index","txt_85186a61e0d55bac":"Video","txt_8669cad2a6e8479f":"Rest assured that your credit card details are protected by the secure systems of the  Store. All payments are conducted through their secure payment system, ensuring the safety of your information.","txt_8a4ff2bd9c13498c":"Record","txt_8c3fbe096dee6a1e":"Are my credit card details kept secure ?","txt_8e5a41ace9214ae0":"For a hyper-realistic AI clone, record clear speech in a quiet environment without background noise.","txt_951ca1ae46f448e7":"[label]","txt_981a88f85a52c87c":"[textRight]","txt_a09c121fddea4dc5":"Maybe Later","txt_a50f9c537075782a":"How are the payments processed ? ","txt_a65ac4ab3b65494d":"UserPlayerMedia","txt_ab07cf2bfae8483f":"Privacy Policy","txt_b05d9dcc7254753f":"Unlock premium features and exclusive content","txt_b3fe05eacbd78ceb":"[parameter1]","txt_b9dd30cfeb887499":"[currentMediaName]","txt_bc1cc9b1e08c17cc":"TermsOfUse","txt_beb9cf855daef208":"[generator variable]","txt_bf3f8a57f63f997f":"YOUR VOICE UNLIMITED","txt_c27990a70d925184":"[text]","txt_c84410561a2a8073":"Create an account","txt_ca974356724f8230":"Log In","txt_cad9d25e55dae96a":"UserSignAccount","txt_cb02b3e1b18736c5":"UserLinkAccount","txt_cb9d8d82dc6a6857":"Option 1","txt_cb9d8e82dc6a6a0a":"Option 2","txt_cb9d8f82dc6a6bbd":"Option 3","txt_cca7b4e2a757f8ea":"UserRecordVideo","txt_d0302ca020813cab":"SettingsUser","txt_d0f1337e3780b6ee":"[number]","txt_d8bb09f23d25d567":"language...","txt_d9ad53251f2330a5":"Stop","txt_dc338f6f9a15cfb6":"Generate ","txt_df7b3f29f38ae8ec":"Performance processing","txt_e24c974413f3f66a":"BEST VALUE","txt_e2c6909e5f0c47a8":"Sign in account","txt_e5b2b88af6123e52":"[createdAt]","txt_e7bf71510ec1a643":"You can cancel your subscription at any time through the subscription settings in your user account. Access these settings directly in the app or via the app store where you downloaded VoooStar","txt_ecfc86f71872e232":"Get More Credits","txt_f0561c87ea5f069e":"Enable Notifications","txt_f1c3ea738d23c209":"[function call]","txt_f91b0146e84a20ea":"AI Architecture","txt_fce168264ebfce1f":"If I cancel my subscription, will I be charged ?","txt_fea8af66010f0fb7":"Clone Your Voice"}}');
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
