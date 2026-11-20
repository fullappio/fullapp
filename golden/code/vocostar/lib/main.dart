import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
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
    return ValueListenableBuilder<ThemeMode>(
      valueListenable: themeModeNotifier,
      builder: (context, mode, _) => ValueListenableBuilder<Locale?>(
      valueListenable: AppLanguage.localeNotifier,
      builder: (context, locale, _) => MaterialApp(
      locale: locale,
      navigatorObservers: [routeObserver],
      supportedLocales: AppLanguage.supportedLocales,
      localeResolutionCallback: (device, supported) => AppLanguage.parseLocale(AppLanguage.resolveCode(device)),
      localizationsDelegates: const [AppLocalizations.delegate, FallbackMaterialLocalizationsDelegate(), FallbackCupertinoLocalizationsDelegate(), FallbackWidgetsLocalizationsDelegate()],
      title: 'VocoStar',
      themeMode: mode,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: UserVocals.routeName,
      onGenerateRoute: (settings) => pageRoute(settings, {
        '/': (context) => const NavBarPage(initialPage: 'UserVocals'),
        SettingsLanguage.routeName: (context) => const SettingsLanguage(),
        UserPlayerMedia.routeName: (context) => UserPlayerMedia(nameV: RouteArguments.value(context, 'nameV'), vocalID: RouteArguments.value(context, 'vocalID'), imageV: RouteArguments.value(context, 'imageV'), mediaID: RouteArguments.value(context, 'mediaID'), imageUrl: RouteArguments.value(context, 'imageUrl'), mediaType: RouteArguments.value(context, 'mediaType'), mediaIndex: RouteArguments.value(context, 'mediaIndex')),
        Onboard01.routeName: (context) => const Onboard01(),
        UserVocals.routeName: (context) => const NavBarPage(initialPage: 'UserVocals'),
        UserLinkAccount.routeName: (context) => const UserLinkAccount(),
        Onboard05.routeName: (context) => const Onboard05(),
        PrivacyPolicy.routeName: (context) => const PrivacyPolicy(),
        UserClone.routeName: (context) => const NavBarPage(initialPage: 'UserClone'),
        UserRecordAudio.routeName: (context) => UserRecordAudio(vocalName: RouteArguments.value(context, 'vocalName'), vocalType: RouteArguments.value(context, 'vocalType'), vocalImage: RouteArguments.value(context, 'vocalImage'), vocalID: RouteArguments.value(context, 'vocalID'), vocalAuTx: RouteArguments.value(context, 'vocalAuTx'), vocalAuAu: RouteArguments.value(context, 'vocalAuAu'), vocalAuUn: RouteArguments.value(context, 'vocalAuUn'), vocalAuVi: RouteArguments.value(context, 'vocalAuVi')),
        SettingsUser.routeName: (context) => const SettingsUser(),
        UserRecordText.routeName: (context) => UserRecordText(vocalName: RouteArguments.value(context, 'vocalName'), vocalAuVi: RouteArguments.value(context, 'vocalAuVi'), vocalImage: RouteArguments.value(context, 'vocalImage'), vocalType: RouteArguments.value(context, 'vocalType'), vocalID: RouteArguments.value(context, 'vocalID'), vocalAuAu: RouteArguments.value(context, 'vocalAuAu'), vocalAuTx: RouteArguments.value(context, 'vocalAuTx'), vocalAuUn: RouteArguments.value(context, 'vocalAuUn')),
        UserRecordVideo.routeName: (context) => UserRecordVideo(vocalName: RouteArguments.value(context, 'vocalName'), vocalAuVi: RouteArguments.value(context, 'vocalAuVi'), vocalImage: RouteArguments.value(context, 'vocalImage'), vocalType: RouteArguments.value(context, 'vocalType'), vocalID: RouteArguments.value(context, 'vocalID'), vocalAuUn: RouteArguments.value(context, 'vocalAuUn'), vocalAuAu: RouteArguments.value(context, 'vocalAuAu'), vocalAuTx: RouteArguments.value(context, 'vocalAuTx')),
        Index.routeName: (context) => const Index(),
        Onboard02.routeName: (context) => const Onboard02(),
        TermsOfUse.routeName: (context) => const TermsOfUse(),
        SettingsTicket.routeName: (context) => const SettingsTicket(),
        UserLibrary.routeName: (context) => const NavBarPage(initialPage: 'UserLibrary'),
        SettingsSupport.routeName: (context) => const SettingsSupport(),
        Onboard00.routeName: (context) => const Onboard00(),
        Onboard03.routeName: (context) => const Onboard03(),
        UserSignAccount.routeName: (context) => const UserSignAccount(),
        UserUpload.routeName: (context) => UserUpload(mediaPath: RouteArguments.value(context, 'mediaPath'), vocalType: RouteArguments.value(context, 'vocalType'), mediaType: RouteArguments.value(context, 'mediaType'), vocalID: RouteArguments.value(context, 'vocalID'), language: RouteArguments.value(context, 'language'), mediaCredit: RouteArguments.value(context, 'mediaCredit')),
        Onboard04.routeName: (context) => const Onboard04(),
      }),
      ),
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
      bottomNavigationBar: responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false) ? SafeArea(top: false, child: Container(
        height: 77.0,
        margin: const EdgeInsets.symmetric(horizontal: 0, vertical: 0),
        decoration: BoxDecoration(color: const Color(0xFFEEEEEE), borderRadius: BorderRadius.circular(8.0), border: Border.all(color: const Color(0xFFEEEEEE)), boxShadow: [BoxShadow(color: Colors.black.withValues(alpha: 0.18), blurRadius: 0.0, offset: const Offset(0, -0.0))]),
        child: Row(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: [
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserClone'), child: AnimatedContainer(duration: const Duration(milliseconds: 50), margin: const EdgeInsets.all(10.0), padding: const EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserClone' ? const Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.people, size: 26.0, color: (_currentPageName == 'UserClone' ? const Color(0xFF000000) : const Color(0xFF000000)))),]))),),
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserVocals'), child: AnimatedContainer(duration: const Duration(milliseconds: 50), margin: const EdgeInsets.all(10.0), padding: const EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserVocals' ? const Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.graphic_eq, size: 26.0, color: (_currentPageName == 'UserVocals' ? const Color(0xFF000000) : const Color(0xFF000000)))),]))),),
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserLibrary'), child: AnimatedContainer(duration: const Duration(milliseconds: 50), margin: const EdgeInsets.all(10.0), padding: const EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserLibrary' ? const Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.folder_rounded, size: 26.0, color: (_currentPageName == 'UserLibrary' ? const Color(0xFF000000) : const Color(0xFF000000)))),]))),),
        ]),
      )) : null,
    );
  }
}
