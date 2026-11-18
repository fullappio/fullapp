import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'flutter_flow/flutter_flow_theme.dart';
import 'flutter_flow/flutter_flow_util.dart';
import 'pages/settings_language/settings_language_widget.dart';
import 'pages/user_player_media/user_player_media_widget.dart';
import 'pages/onboard01/onboard01_widget.dart';
import 'pages/user_vocals/user_vocals_widget.dart';
import 'pages/user_link_account/user_link_account_widget.dart';
import 'pages/onboard05/onboard05_widget.dart';
import 'pages/privacy_policy/privacy_policy_widget.dart';
import 'pages/user_clone/user_clone_widget.dart';
import 'pages/user_record_audio/user_record_audio_widget.dart';
import 'pages/settings_user/settings_user_widget.dart';
import 'pages/user_record_text/user_record_text_widget.dart';
import 'pages/user_record_video/user_record_video_widget.dart';
import 'pages/index/index_widget.dart';
import 'pages/onboard02/onboard02_widget.dart';
import 'pages/terms_of_use/terms_of_use_widget.dart';
import 'pages/settings_ticket/settings_ticket_widget.dart';
import 'pages/user_library/user_library_widget.dart';
import 'pages/settings_support/settings_support_widget.dart';
import 'pages/onboard00/onboard00_widget.dart';
import 'pages/onboard03/onboard03_widget.dart';
import 'pages/user_sign_account/user_sign_account_widget.dart';
import 'pages/user_upload/user_upload_widget.dart';
import 'pages/onboard04/onboard04_widget.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'flutter_flow/internationalization.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await FFLocalizations.initialize();
  await ffVariableServices.initialize();
  final appState = FFAppState();
  await appState.initializePersistedState();
  runApp(ChangeNotifierProvider(create: (context) => appState, child: MyApp()));
}

class MyApp extends StatefulWidget {
  @override
  State<MyApp> createState() => _MyAppState();
}

class _MyAppState extends State<MyApp> {
  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder<ThemeMode>(
      valueListenable: themeModeNotifier,
      builder: (context, mode, _) => ValueListenableBuilder<Locale?>(
      valueListenable: FFLocalizations.localeNotifier,
      builder: (context, locale, _) => MaterialApp(
      locale: locale,
      navigatorObservers: [ffRouteObserver],
      supportedLocales: FFLocalizations.supportedLocales,
      localeResolutionCallback: (device, supported) => FFLocalizations.parseLocale(FFLocalizations.resolveCode(device)),
      localizationsDelegates: [FFLocalizations.delegate, FFMaterialDelegate(), FFCupertinoDelegate(), FFWidgetsDelegate()],
      title: 'VocoStar',
      themeMode: mode,
      theme: ThemeData(brightness: Brightness.light),
      darkTheme: ThemeData(brightness: Brightness.dark),
      initialRoute: UserVocalsWidget.routeName,
      routes: {
        '/': (context) => NavBarPage(initialPage: 'UserVocals'),
        SettingsLanguageWidget.routeName: (context) => SettingsLanguageWidget(),
        UserPlayerMediaWidget.routeName: (context) => UserPlayerMediaWidget(),
        Onboard01Widget.routeName: (context) => Onboard01Widget(),
        UserVocalsWidget.routeName: (context) => NavBarPage(initialPage: 'UserVocals'),
        UserLinkAccountWidget.routeName: (context) => UserLinkAccountWidget(),
        Onboard05Widget.routeName: (context) => Onboard05Widget(),
        PrivacyPolicyWidget.routeName: (context) => PrivacyPolicyWidget(),
        UserCloneWidget.routeName: (context) => NavBarPage(initialPage: 'UserClone'),
        UserRecordAudioWidget.routeName: (context) => UserRecordAudioWidget(),
        SettingsUserWidget.routeName: (context) => SettingsUserWidget(),
        UserRecordTextWidget.routeName: (context) => UserRecordTextWidget(),
        UserRecordVideoWidget.routeName: (context) => UserRecordVideoWidget(),
        IndexWidget.routeName: (context) => IndexWidget(),
        Onboard02Widget.routeName: (context) => Onboard02Widget(),
        TermsOfUseWidget.routeName: (context) => TermsOfUseWidget(),
        SettingsTicketWidget.routeName: (context) => SettingsTicketWidget(),
        UserLibraryWidget.routeName: (context) => NavBarPage(initialPage: 'UserLibrary'),
        SettingsSupportWidget.routeName: (context) => SettingsSupportWidget(),
        Onboard00Widget.routeName: (context) => Onboard00Widget(),
        Onboard03Widget.routeName: (context) => Onboard03Widget(),
        UserSignAccountWidget.routeName: (context) => UserSignAccountWidget(),
        UserUploadWidget.routeName: (context) => UserUploadWidget(),
        Onboard04Widget.routeName: (context) => Onboard04Widget(),
      },
      ),
      ),
    );
  }
}

class NavBarPage extends StatefulWidget {
  NavBarPage({Key? key, this.initialPage, this.disableResizeToAvoidBottomInset = false}) : super(key: key);
  final String? initialPage;
  final bool disableResizeToAvoidBottomInset;

  @override
  _NavBarPageState createState() => _NavBarPageState();
}

class _NavBarPageState extends State<NavBarPage> {
  late String _currentPageName = widget.initialPage ?? 'UserClone';

  @override
  Widget build(BuildContext context) {
    final tabs = {
      'UserClone': UserCloneWidget(),
      'UserVocals': UserVocalsWidget(),
      'UserLibrary': UserLibraryWidget(),
    };
    return Scaffold(
      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,
      body: tabs[_currentPageName],
      bottomNavigationBar: responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false) ? SafeArea(top: false, child: Container(
        height: 77.0,
        margin: EdgeInsets.symmetric(horizontal: 12, vertical: 5),
        decoration: BoxDecoration(color: Color(0xFFEEEEEE), borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0xFFEEEEEE)), boxShadow: [BoxShadow(color: Colors.black.withValues(alpha: 0.18), blurRadius: 0.0, offset: Offset(0, -0.0))]),
        child: Row(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: [
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserClone'), child: AnimatedContainer(duration: Duration(milliseconds: 50), margin: EdgeInsets.all(10.0), padding: EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserClone' ? Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.people, size: 26.0, color: (_currentPageName == 'UserClone' ? Color(0xFF000000) : Color(0xFF000000)))),]))),),
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserVocals'), child: AnimatedContainer(duration: Duration(milliseconds: 50), margin: EdgeInsets.all(10.0), padding: EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserVocals' ? Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.graphic_eq, size: 26.0, color: (_currentPageName == 'UserVocals' ? Color(0xFF000000) : Color(0xFF000000)))),]))),),
Expanded(child: InkWell(enableFeedback: false, onTap: () => safeSetState(() => _currentPageName = 'UserLibrary'), child: AnimatedContainer(duration: Duration(milliseconds: 50), margin: EdgeInsets.all(10.0), padding: EdgeInsets.all(0.0), decoration: BoxDecoration(color: (_currentPageName == 'UserLibrary' ? Color(0xFFFFC800) : Colors.transparent), borderRadius: BorderRadius.circular(8.0)), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: EdgeInsets.symmetric(horizontal: 16, vertical: 2), decoration: BoxDecoration(color: Colors.transparent, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.folder_rounded, size: 26.0, color: (_currentPageName == 'UserLibrary' ? Color(0xFF000000) : Color(0xFF000000)))),]))),),
        ]),
      )) : null,
    );
  }
}
