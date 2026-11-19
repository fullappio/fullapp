import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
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
      title: 'médica · Votre espace santé',
      themeMode: ThemeMode.light,
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      initialRoute: HomePage.routeName,
      routes: {
        '/': (context) => HomePage(),
        HomePage.routeName: (context) => HomePage(),
        DoctorsPage.routeName: (context) => DoctorsPage(),
        DoctorDetailPage.routeName: (context) => DoctorDetailPage(),
        BookingPage.routeName: (context) => BookingPage(),
        ConfirmationPage.routeName: (context) => ConfirmationPage(),
        AppointmentsPage.routeName: (context) => AppointmentsPage(),
        HealthRecordPage.routeName: (context) => HealthRecordPage(),
        MessagesPage.routeName: (context) => MessagesPage(),
        ProfilePage.routeName: (context) => ProfilePage(),
      },
      ),
      ),
    );
  }
}
