import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'backend/stripe/payment_manager.dart';
import 'core/action_utils.dart';
import 'backend/push_notifications/push_notifications_util.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/chat_room/chat_room.dart';
import 'pages/actions_page/actions_page.dart';
import 'backend/supabase/supabase.dart';
import '/core/navigation.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await initializeStripe();
  usePathUrlStrategy();
  try {
    await SupaFlow.initialize();
  } catch (e) {
    debugPrint('Supabase could not start: $e');
  }
  await AppLanguage.initialize();
  await variableServices.initialize();
  registerPushNotificationToken('users');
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
      '/': (context) => const HomePage(),
      HomePage.routeName: (context) => const HomePage(),
      ChatRoom.routeName: (context) => const ChatRoom(),
      ActionsPage.routeName: (context) => const ActionsPage(),
    };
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
      builder: (context, child) => ValueListenableBuilder<double?>(valueListenable: textScaleFactorNotifier, builder: (context, factor, _) => factor == null ? child! : MediaQuery(data: MediaQuery.of(context).copyWith(textScaler: TextScaler.linear(factor)), child: child!)),
      title: 'Online Actions',
      themeMode: mode,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: HomePage.routeName,
      onGenerateRoute: (settings) => pageRoute(settings, routes),
      onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: HomePage.routeName),
      ),
      ),
    );
  }
}
