import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/action_utils.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import '/core/navigation.dart';
import '/core/widgets/full_ad_banner.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  adMobInitialize();
  usePathUrlStrategy();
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
      '/': (context) => const HomePage(),
      HomePage.routeName: (context) => const HomePage(),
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
      title: 'All Widgets',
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
