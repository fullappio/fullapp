import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/saved_page/saved_page.dart';
import 'pages/profile_page/profile_page.dart';
import 'pages/destination_details/destination_details.dart';
import '/core/navigation.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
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
      '/': (context) => const NavBarPage(initialPage: 'HomePage'),
      HomePage.routeName: (context) => const NavBarPage(initialPage: 'HomePage'),
      SavedPage.routeName: (context) => const NavBarPage(initialPage: 'SavedPage'),
      ProfilePage.routeName: (context) => const NavBarPage(initialPage: 'ProfilePage'),
      DestinationDetails.routeName: (context) => const DestinationDetails(),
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
      title: 'My App',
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

class NavBarPage extends StatefulWidget {
  const NavBarPage({super.key, this.initialPage, this.disableResizeToAvoidBottomInset = false});
  final String? initialPage;
  final bool disableResizeToAvoidBottomInset;

  @override
  State<NavBarPage> createState() => _NavBarPageState();
}

class _NavBarPageState extends State<NavBarPage> {
  late String _currentPageName = widget.initialPage ?? 'HomePage';

  @override
  Widget build(BuildContext context) {
    final tabs = {
      'HomePage': const HomePage(),
      'SavedPage': const SavedPage(),
      'ProfilePage': const ProfilePage(),
    };
    return Scaffold(
      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,
      body: tabs[_currentPageName],
      bottomNavigationBar: BottomNavigationBar(type: BottomNavigationBarType.fixed, currentIndex: ['HomePage', 'SavedPage', 'ProfilePage'].indexOf(_currentPageName).clamp(0, 2), onTap: (index) => safeSetState(() => _currentPageName = ['HomePage', 'SavedPage', 'ProfilePage'][index]), backgroundColor: const Color(0xFFF1F4F8), selectedItemColor: const Color(0xFF4B39EF), unselectedItemColor: const Color(0xFF57636C), showSelectedLabels: false, showUnselectedLabels: false, iconSize: 24.0, selectedFontSize: 12.0, unselectedFontSize: 12.0, elevation: 0.0, items: const [BottomNavigationBarItem(icon: Icon(Icons.home), label: 'Home'), BottomNavigationBarItem(icon: Icon(Icons.favorite), label: 'Saved'), BottomNavigationBarItem(icon: Icon(Icons.person), label: 'Profile')]),
    );
  }
}
