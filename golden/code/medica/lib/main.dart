import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'backend/stripe/payment_manager.dart';
import 'core/app_theme.dart';
import 'core/util.dart';
import 'pages/home_page/home_page.dart';
import 'pages/doctors_page/doctors_page.dart';
import 'pages/doctor_detail_page/doctor_detail_page.dart';
import 'pages/booking_page/booking_page.dart';
import 'pages/confirmation_page/confirmation_page.dart';
import 'pages/appointments_page/appointments_page.dart';
import 'pages/health_record_page/health_record_page.dart';
import 'pages/messages_page/messages_page.dart';
import 'pages/profile_page/profile_page.dart';
import '/core/navigation.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await initializeStripe();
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
      HomePage.routeName: (context) => HomePage(param1: RouteArguments.string(context, 'param1')),
      DoctorsPage.routeName: (context) => const DoctorsPage(),
      DoctorDetailPage.routeName: (context) => const DoctorDetailPage(),
      BookingPage.routeName: (context) => const BookingPage(),
      ConfirmationPage.routeName: (context) => const ConfirmationPage(),
      AppointmentsPage.routeName: (context) => const AppointmentsPage(),
      HealthRecordPage.routeName: (context) => const HealthRecordPage(),
      MessagesPage.routeName: (context) => const MessagesPage(),
      ProfilePage.routeName: (context) => const ProfilePage(),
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
      title: 'médica · Votre espace santé',
      themeMode: ThemeMode.light,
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
