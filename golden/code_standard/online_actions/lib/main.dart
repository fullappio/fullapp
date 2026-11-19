import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/action_utils.dart';
import 'backend/push_notifications/push_notifications_util.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/chat_room/chat_room.dart';
import 'pages/actions_page/actions_page.dart';
import 'backend/supabase/supabase.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await SupaFlow.initialize();
  await AppLocalizations.initialize();
  await variableServices.initialize();
  registerPushNotificationToken('users');
  final appState = AppState();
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
      valueListenable: AppLocalizations.localeNotifier,
      builder: (context, locale, _) => MaterialApp(
      locale: locale,
      navigatorObservers: [routeObserver],
      supportedLocales: AppLocalizations.supportedLocales,
      localeResolutionCallback: (device, supported) => AppLocalizations.parseLocale(AppLocalizations.resolveCode(device)),
      localizationsDelegates: [AppLocalizations.delegate, FallbackMaterialLocalizationsDelegate(), FallbackCupertinoLocalizationsDelegate(), FallbackWidgetsLocalizationsDelegate()],
      builder: (context, child) => ValueListenableBuilder<double?>(valueListenable: textScaleFactorNotifier, builder: (context, factor, _) => factor == null ? child! : MediaQuery(data: MediaQuery.of(context).copyWith(textScaler: TextScaler.linear(factor)), child: child!)),
      title: 'Online Actions',
      themeMode: mode,
      theme: ThemeData(brightness: Brightness.light),
      darkTheme: ThemeData(brightness: Brightness.dark),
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
