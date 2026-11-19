import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/action_utils.dart';
import 'backend/push_notifications/push_notifications_util.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/chat_room/chat_room.dart';
import 'pages/actions_page/actions_page.dart';
import 'backend/supabase/supabase.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await SupaFlow.initialize();
  await AppLanguage.initialize();
  await variableServices.initialize();
  registerPushNotificationToken('users');
  await AppState.instance.initializePersistedState();
  runApp(
    MultiProvider(
      providers: [ChangeNotifierProvider.value(value: AppState.instance)],
      child: MyApp(),
    ),
  );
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
      valueListenable: AppLanguage.localeNotifier,
      builder: (context, locale, _) => MaterialApp(
      locale: locale,
      navigatorObservers: [routeObserver],
      supportedLocales: AppLanguage.supportedLocales,
      localeResolutionCallback: (device, supported) => AppLanguage.parseLocale(AppLanguage.resolveCode(device)),
      localizationsDelegates: [AppLocalizations.delegate, FallbackMaterialLocalizationsDelegate(), FallbackCupertinoLocalizationsDelegate(), FallbackWidgetsLocalizationsDelegate()],
      builder: (context, child) => ValueListenableBuilder<double?>(valueListenable: textScaleFactorNotifier, builder: (context, factor, _) => factor == null ? child! : MediaQuery(data: MediaQuery.of(context).copyWith(textScaler: TextScaler.linear(factor)), child: child!)),
      title: 'Online Actions',
      themeMode: mode,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: HomePage.routeName,
      routes: {
        '/': (context) => HomePage(),
        HomePage.routeName: (context) => HomePage(),
        ChatRoom.routeName: (context) => ChatRoom(),
        ActionsPage.routeName: (context) => ActionsPage(),
      },
      ),
      ),
    );
  }
}
