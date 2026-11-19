import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/saved_page/saved_page.dart';
import 'pages/profile_page/profile_page.dart';
import 'pages/destination_details/destination_details.dart';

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
        '/': (context) => NavBarPage(initialPage: 'HomePage'),
        HomePage.routeName: (context) => NavBarPage(initialPage: 'HomePage'),
        SavedPage.routeName: (context) => NavBarPage(initialPage: 'SavedPage'),
        ProfilePage.routeName: (context) => NavBarPage(initialPage: 'ProfilePage'),
        DestinationDetails.routeName: (context) => DestinationDetails(),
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
  late String _currentPageName = widget.initialPage ?? 'HomePage';

  @override
  Widget build(BuildContext context) {
    final tabs = {
      'HomePage': HomePage(),
      'SavedPage': SavedPage(),
      'ProfilePage': ProfilePage(),
    };
    return Scaffold(
      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,
      body: tabs[_currentPageName],
      bottomNavigationBar: responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false) ? BottomNavigationBar(type: BottomNavigationBarType.fixed, currentIndex: ['HomePage', 'SavedPage', 'ProfilePage'].indexOf(_currentPageName).clamp(0, 2), onTap: (index) => safeSetState(() => _currentPageName = ['HomePage', 'SavedPage', 'ProfilePage'][index]), backgroundColor: Color(0xFFF1F4F8), selectedItemColor: Color(0xFF4B39EF), unselectedItemColor: Color(0xFF57636C), showSelectedLabels: false, showUnselectedLabels: false, iconSize: 24.0, selectedFontSize: 12.0, unselectedFontSize: 12.0, elevation: 0.0, items: [BottomNavigationBarItem(icon: Icon(Icons.home), label: 'Home'), BottomNavigationBarItem(icon: Icon(Icons.favorite), label: 'Saved'), BottomNavigationBarItem(icon: Icon(Icons.person), label: 'Profile')]) : null,
    );
  }
}
