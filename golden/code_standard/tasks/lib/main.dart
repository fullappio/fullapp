import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/util.dart';
import 'pages/tasks_page/tasks_page.dart';
import 'pages/page2/page2.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await AppLocalizations.initialize();
  await variableServices.initialize();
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
      title: 'My App',
      themeMode: mode,
      theme: ThemeData(brightness: Brightness.light),
      darkTheme: ThemeData(brightness: Brightness.dark),
      initialRoute: TasksPage.routeName,
      routes: {
        '/': (context) => TasksPage(),
        TasksPage.routeName: (context) => TasksPage(),
        Page2.routeName: (context) => Page2(),
      },
      ),
      ),
    );
  }
}
