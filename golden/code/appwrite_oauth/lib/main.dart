import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'auth/appwrite_auth/appwrite_auth.dart' show restoreAppwriteSession;
import 'backend/appwrite/appwrite.dart' show AppwriteBackend;
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/login_page/login_page.dart';
import 'pages/sign_up_page/sign_up_page.dart';
import '/core/navigation.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  usePathUrlStrategy();
  await AppwriteBackend.initialize();
  await restoreAppwriteSession();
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
      '/': (context) => const LoginPage(),
      HomePage.routeName: (context) => const HomePage(),
      LoginPage.routeName: (context) => const LoginPage(),
      SignUpPage.routeName: (context) => const SignUpPage(),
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
      title: 'appwrite_oauth',
      themeMode: mode,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: variableServices.loggedIn ? HomePage.routeName : LoginPage.routeName,
      onGenerateRoute: (settings) => pageRoute(settings, routes),
      onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: LoginPage.routeName),
      ),
      ),
    );
  }
}
