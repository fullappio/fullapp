import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'app_state.dart';
import 'flutter_flow/flutter_flow_theme.dart';
import 'flutter_flow/flutter_flow_util.dart';
import 'pages/home_page/home_page_widget.dart';
import 'pages/doctors_page/doctors_page_widget.dart';
import 'pages/doctor_detail_page/doctor_detail_page_widget.dart';
import 'pages/booking_page/booking_page_widget.dart';
import 'pages/confirmation_page/confirmation_page_widget.dart';
import 'pages/appointments_page/appointments_page_widget.dart';
import 'pages/health_record_page/health_record_page_widget.dart';
import 'pages/messages_page/messages_page_widget.dart';
import 'pages/profile_page/profile_page_widget.dart';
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
      title: 'médica · Votre espace santé',
      themeMode: ThemeMode.light,
      theme: ThemeData(brightness: Brightness.light),
      darkTheme: ThemeData(brightness: Brightness.dark),
      initialRoute: HomePageWidget.routeName,
      routes: {
        '/': (context) => HomePageWidget(),
        HomePageWidget.routeName: (context) => HomePageWidget(),
        DoctorsPageWidget.routeName: (context) => DoctorsPageWidget(),
        DoctorDetailPageWidget.routeName: (context) => DoctorDetailPageWidget(),
        BookingPageWidget.routeName: (context) => BookingPageWidget(),
        ConfirmationPageWidget.routeName: (context) => ConfirmationPageWidget(),
        AppointmentsPageWidget.routeName: (context) => AppointmentsPageWidget(),
        HealthRecordPageWidget.routeName: (context) => HealthRecordPageWidget(),
        MessagesPageWidget.routeName: (context) => MessagesPageWidget(),
        ProfilePageWidget.routeName: (context) => ProfilePageWidget(),
      },
      ),
      ),
    );
  }
}
