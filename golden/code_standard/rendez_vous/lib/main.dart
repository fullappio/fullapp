import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/confirmation_page/confirmation_page.dart';
import 'pages/mes_rendez_vous_page/mes_rendez_vous_page.dart';
import 'pages/prise_rendez_vous_page/prise_rendez_vous_page.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await AppLanguage.initialize();
  await variableServices.initialize();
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
      title: 'My App',
      themeMode: mode,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: HomePage.routeName,
      routes: {
        '/': (context) => HomePage(),
        HomePage.routeName: (context) => HomePage(),
        ConfirmationPage.routeName: (context) => ConfirmationPage(),
        MesRendezVousPage.routeName: (context) => MesRendezVousPage(),
        PriseRendezVousPage.routeName: (context) => PriseRendezVousPage(),
      },
      ),
      ),
    );
  }
}
