import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'flutter_flow/flutter_flow_theme.dart';
import 'flutter_flow/flutter_flow_util.dart';
import 'pages/home_page/home_page_widget.dart';
import 'pages/saved_page/saved_page_widget.dart';
import 'pages/profile_page/profile_page_widget.dart';
import 'pages/destination_details/destination_details_widget.dart';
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
      title: 'My App',
      themeMode: mode,
      theme: ThemeData(brightness: Brightness.light),
      darkTheme: ThemeData(brightness: Brightness.dark),
      initialRoute: HomePageWidget.routeName,
      routes: {
        '/': (context) => NavBarPage(initialPage: 'HomePage'),
        HomePageWidget.routeName: (context) => NavBarPage(initialPage: 'HomePage'),
        SavedPageWidget.routeName: (context) => NavBarPage(initialPage: 'SavedPage'),
        ProfilePageWidget.routeName: (context) => NavBarPage(initialPage: 'ProfilePage'),
        DestinationDetailsWidget.routeName: (context) => DestinationDetailsWidget(),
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
      'HomePage': HomePageWidget(),
      'SavedPage': SavedPageWidget(),
      'ProfilePage': ProfilePageWidget(),
    };
    return Scaffold(
      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,
      body: tabs[_currentPageName],
      bottomNavigationBar: responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false) ? BottomNavigationBar(type: BottomNavigationBarType.fixed, currentIndex: ['HomePage', 'SavedPage', 'ProfilePage'].indexOf(_currentPageName).clamp(0, 2), onTap: (index) => safeSetState(() => _currentPageName = ['HomePage', 'SavedPage', 'ProfilePage'][index]), backgroundColor: Color(0xFFF1F4F8), selectedItemColor: Color(0xFF4B39EF), unselectedItemColor: Color(0xFF57636C), showSelectedLabels: false, showUnselectedLabels: false, iconSize: 24.0, selectedFontSize: 12.0, unselectedFontSize: 12.0, elevation: 0.0, items: [BottomNavigationBarItem(icon: Icon(Icons.home), label: 'Home'), BottomNavigationBarItem(icon: Icon(Icons.favorite), label: 'Saved'), BottomNavigationBarItem(icon: Icon(Icons.person), label: 'Profile')]) : null,
    );
  }
}
