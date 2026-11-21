import 'package:firebase_core/firebase_core.dart';
import 'package:flutter/foundation.dart';
import 'package:firebase_crashlytics/firebase_crashlytics.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:firebase_analytics/firebase_analytics.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/settings_language/settings_language.dart';
import 'pages/user_player_media/user_player_media.dart';
import 'pages/onboard01/onboard01.dart';
import 'pages/user_vocals/user_vocals.dart';
import 'pages/user_link_account/user_link_account.dart';
import 'pages/onboard05/onboard05.dart';
import 'pages/privacy_policy/privacy_policy.dart';
import 'pages/user_clone/user_clone.dart';
import 'pages/user_record_audio/user_record_audio.dart';
import 'pages/settings_user/settings_user.dart';
import 'pages/user_record_text/user_record_text.dart';
import 'pages/user_record_video/user_record_video.dart';
import 'pages/index/index.dart';
import 'pages/onboard02/onboard02.dart';
import 'pages/terms_of_use/terms_of_use.dart';
import 'pages/settings_ticket/settings_ticket.dart';
import 'pages/user_library/user_library.dart';
import 'pages/settings_support/settings_support.dart';
import 'pages/onboard00/onboard00.dart';
import 'pages/onboard03/onboard03.dart';
import 'pages/user_sign_account/user_sign_account.dart';
import 'pages/user_upload/user_upload.dart';
import 'pages/onboard04/onboard04.dart';
import '/core/navigation.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    await Firebase.initializeApp();
    if (!kIsWeb) {
      FlutterError.onError = FirebaseCrashlytics.instance.recordFlutterFatalError;
      PlatformDispatcher.instance.onError = (error, stack) {
        FirebaseCrashlytics.instance.recordError(error, stack, fatal: true);
        return true;
      };
    }
  } catch (error) {
    debugPrint('Firebase initialization failed: $error');
  }
  await AppLanguage.initialize();
  await variableServices.initialize();
  await AppState.instance.initializePersistedState();
  runApp(
    MultiProvider(
      providers: [ChangeNotifierProvider.value(value: AppState.instance)],
      child: const MyApp(),
    ),
  );
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    final routes = <String, WidgetBuilder>{
      '/': (context) => const Index(),
      SettingsLanguage.routeName: (context) => const SettingsLanguage(),
      UserPlayerMedia.routeName: (context) => UserPlayerMedia(mediaID: RouteArguments.string(context, 'mediaID'), mediaType: RouteArguments.string(context, 'mediaType'), vocalID: RouteArguments.string(context, 'vocalID'), mediaIndex: RouteArguments.integer(context, 'mediaIndex'), nameV: RouteArguments.string(context, 'nameV'), imageV: RouteArguments.string(context, 'imageV'), imageUrl: RouteArguments.string(context, 'imageUrl')),
      Onboard01.routeName: (context) => const Onboard01(),
      UserVocals.routeName: (context) => const NavBarPage(initialPage: 'UserVocals'),
      UserLinkAccount.routeName: (context) => const UserLinkAccount(),
      Onboard05.routeName: (context) => const Onboard05(),
      PrivacyPolicy.routeName: (context) => const PrivacyPolicy(),
      UserClone.routeName: (context) => const NavBarPage(initialPage: 'UserClone'),
      UserRecordAudio.routeName: (context) => UserRecordAudio(vocalName: RouteArguments.string(context, 'vocalName'), vocalImage: RouteArguments.string(context, 'vocalImage'), vocalAuAu: RouteArguments.string(context, 'vocalAuAu'), vocalID: RouteArguments.string(context, 'vocalID'), vocalAuVi: RouteArguments.string(context, 'vocalAuVi'), vocalAuTx: RouteArguments.string(context, 'vocalAuTx'), vocalAuUn: RouteArguments.string(context, 'vocalAuUn'), vocalType: RouteArguments.string(context, 'vocalType')),
      SettingsUser.routeName: (context) => const SettingsUser(),
      UserRecordText.routeName: (context) => UserRecordText(vocalName: RouteArguments.string(context, 'vocalName'), vocalImage: RouteArguments.string(context, 'vocalImage'), vocalAuAu: RouteArguments.string(context, 'vocalAuAu'), vocalID: RouteArguments.string(context, 'vocalID'), vocalAuVi: RouteArguments.string(context, 'vocalAuVi'), vocalAuTx: RouteArguments.string(context, 'vocalAuTx'), vocalAuUn: RouteArguments.string(context, 'vocalAuUn'), vocalType: RouteArguments.string(context, 'vocalType')),
      UserRecordVideo.routeName: (context) => UserRecordVideo(vocalName: RouteArguments.string(context, 'vocalName'), vocalImage: RouteArguments.string(context, 'vocalImage'), vocalAuAu: RouteArguments.string(context, 'vocalAuAu'), vocalID: RouteArguments.string(context, 'vocalID'), vocalAuVi: RouteArguments.string(context, 'vocalAuVi'), vocalAuTx: RouteArguments.string(context, 'vocalAuTx'), vocalAuUn: RouteArguments.string(context, 'vocalAuUn'), vocalType: RouteArguments.string(context, 'vocalType')),
      Index.routeName: (context) => const Index(),
      Onboard02.routeName: (context) => const Onboard02(),
      TermsOfUse.routeName: (context) => const TermsOfUse(),
      SettingsTicket.routeName: (context) => const SettingsTicket(),
      UserLibrary.routeName: (context) => const NavBarPage(initialPage: 'UserLibrary'),
      SettingsSupport.routeName: (context) => const SettingsSupport(),
      Onboard00.routeName: (context) => const Onboard00(),
      Onboard03.routeName: (context) => const Onboard03(),
      UserSignAccount.routeName: (context) => const UserSignAccount(),
      UserUpload.routeName: (context) => UserUpload(mediaPath: RouteArguments.string(context, 'mediaPath'), mediaType: RouteArguments.string(context, 'mediaType'), mediaCredit: RouteArguments.integer(context, 'mediaCredit'), language: RouteArguments.string(context, 'language'), vocalType: RouteArguments.string(context, 'vocalType'), vocalID: RouteArguments.string(context, 'vocalID')),
      Onboard04.routeName: (context) => const Onboard04(),
    };
    return ValueListenableBuilder<ThemeMode>(
      valueListenable: themeModeNotifier,
      builder: (context, mode, _) => ValueListenableBuilder<Locale?>(
      valueListenable: AppLanguage.localeNotifier,
      builder: (context, locale, _) => MaterialApp(
      locale: locale,
      navigatorObservers: [routeObserver, FirebaseAnalyticsObserver(analytics: FirebaseAnalytics.instance)],
      supportedLocales: AppLanguage.supportedLocales,
      localeResolutionCallback: (device, supported) => AppLanguage.parseLocale(AppLanguage.resolveCode(device)),
      localizationsDelegates: const [AppLocalizations.delegate, FallbackMaterialLocalizationsDelegate(), FallbackCupertinoLocalizationsDelegate(), FallbackWidgetsLocalizationsDelegate()],
      builder: (context, child) => SplashScreen(child: child!),
      title: 'VocoStar',
      themeMode: mode,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: variableServices.loggedIn ? UserVocals.routeName : Index.routeName,
      onGenerateRoute: (settings) => pageRoute(settings, routes),
      onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: Index.routeName),
      ),
      ),
    );
  }
}

/// The splash (App Assets): shown for 4000 ms at least, then the entry page.
class SplashScreen extends StatefulWidget {
  const SplashScreen({super.key, required this.child});
  final Widget child;

  @override
  State<SplashScreen> createState() => _SplashScreenState();
}

class _SplashScreenState extends State<SplashScreen> {
  bool _showSplashImage = true;

  @override
  void initState() {
    super.initState();
    Future.delayed(const Duration(milliseconds: 4000), () {
      if (mounted) setState(() => _showSplashImage = false);
    });
  }

  @override
  Widget build(BuildContext context) {
    if (!_showSplashImage) return widget.child;
    return Container(
      color: const Color(0xFF000000),
      child: Center(
        child: Image.asset('assets/images/logo_vocostar_158a2cc9e9d6108d_b9a27e74c2c1058b.png', width: 314.0, fit: BoxFit.cover),
      ),
    );
  }
}

class NavBarPage extends StatefulWidget {
  const NavBarPage({super.key, this.initialPage, this.disableResizeToAvoidBottomInset = false});
  final String? initialPage;
  final bool disableResizeToAvoidBottomInset;

  @override
  State<NavBarPage> createState() => _NavBarPageState();
}

class _NavBarPageState extends State<NavBarPage> {
  late String _currentPageName = widget.initialPage ?? 'UserClone';

  @override
  Widget build(BuildContext context) {
    final tabs = {
      'UserClone': const UserClone(),
      'UserVocals': const UserVocals(),
      'UserLibrary': const UserLibrary(),
    };
    return Scaffold(
      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,
      body: tabs[_currentPageName],
      bottomNavigationBar: SafeArea(top: false, child: Container(
        height: 77.0,
        margin: const EdgeInsets.symmetric(horizontal: 0, vertical: 0),
        decoration: BoxDecoration(color: const Color(0xFFEEEEEE), borderRadius: BorderRadius.circular(8.0), border: Border.all(color: const Color(0xFFEEEEEE)), boxShadow: [BoxShadow(color: Colors.black.withValues(alpha: 0.18), blurRadius: 0.0, offset: const Offset(0, -0.0))]),
        child: Row(mainAxisAlignment: MainAxisAlignment.start, children: [
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserClone'), child: AnimatedContainer(duration: const Duration(milliseconds: 50), margin: const EdgeInsets.all(10.0), padding: const EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserClone' ? const Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.people, size: 26.0, color: (_currentPageName == 'UserClone' ? const Color(0xFF000000) : const Color(0xFF000000)))),]))),),
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserVocals'), child: AnimatedContainer(duration: const Duration(milliseconds: 50), margin: const EdgeInsets.all(10.0), padding: const EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserVocals' ? const Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.graphic_eq, size: 26.0, color: (_currentPageName == 'UserVocals' ? const Color(0xFF000000) : const Color(0xFF000000)))),]))),),
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserLibrary'), child: AnimatedContainer(duration: const Duration(milliseconds: 50), margin: const EdgeInsets.all(10.0), padding: const EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserLibrary' ? const Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.folder_rounded, size: 26.0, color: (_currentPageName == 'UserLibrary' ? const Color(0xFF000000) : const Color(0xFF000000)))),]))),),
        ]),
      )),
    );
  }
}
