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
        '/': (context) => UserVocalsWidget(),
        SettingsLanguageWidget.routeName: (context) => SettingsLanguageWidget(),
        UserPlayerMediaWidget.routeName: (context) => UserPlayerMediaWidget(),
        Onboard01Widget.routeName: (context) => Onboard01Widget(),
        UserVocalsWidget.routeName: (context) => UserVocalsWidget(),
        UserLinkAccountWidget.routeName: (context) => UserLinkAccountWidget(),
        Onboard05Widget.routeName: (context) => Onboard05Widget(),
        PrivacyPolicyWidget.routeName: (context) => PrivacyPolicyWidget(),
        UserCloneWidget.routeName: (context) => UserCloneWidget(),
        UserRecordAudioWidget.routeName: (context) => UserRecordAudioWidget(),
        SettingsUserWidget.routeName: (context) => SettingsUserWidget(),
        UserRecordTextWidget.routeName: (context) => UserRecordTextWidget(),
        UserRecordVideoWidget.routeName: (context) => UserRecordVideoWidget(),
        IndexWidget.routeName: (context) => IndexWidget(),
        Onboard02Widget.routeName: (context) => Onboard02Widget(),
        TermsOfUseWidget.routeName: (context) => TermsOfUseWidget(),
        SettingsTicketWidget.routeName: (context) => SettingsTicketWidget(),
        UserLibraryWidget.routeName: (context) => UserLibraryWidget(),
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
