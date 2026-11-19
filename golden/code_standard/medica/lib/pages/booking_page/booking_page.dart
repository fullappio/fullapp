import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/functions/index.dart' as functions;
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/doctor_detail_page/doctor_detail_page.dart';
import '/pages/confirmation_page/confirmation_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Prendre rendez-vous
class BookingPage extends StatefulWidget {
  const BookingPage({super.key});


  static String routeName = 'BookingPage';
  static String routePath = '/reserver';

  @override
  State<BookingPage> createState() => _BookingPageState();
}

class _BookingPageState extends State<BookingPage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    final selectedDoctor = context.select<AppState, String>((s) => s.selectedDoctor);
    final selectedSpecialty = context.select<AppState, String>((s) => s.selectedSpecialty);
    final selectedPrice = context.select<AppState, String>((s) => s.selectedPrice);
    final consultationMode = context.select<AppState, String>((s) => s.consultationMode);
    final selectedDate = context.select<AppState, String>((s) => s.selectedDate);
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);
    final selectedAddress = context.select<AppState, String>((s) => s.selectedAddress);
    final patientName = context.select<AppState, String>((s) => s.patientName);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: Color(0xFFF6F8F7),
        body: SafeArea(
          top: true,
          child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
            Container(
              width: 226.0,
              height: double.infinity,
              decoration: BoxDecoration(
                color: Color(0xFFFFFFFF),
                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              padding: EdgeInsets.all(18.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Container(
                      decoration: BoxDecoration(
                        color: Color(0xFFFFFFFF),
                      ),
                      padding: EdgeInsets.all(10.0),
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      child:
                        MedicaBrand(),
                    ),
                    Container(
                      height: 19.0,
                      decoration: BoxDecoration(
                        color: Colors.transparent,
                      ),
                    ),
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(14.0, 0.0, 0.0, 5.0), child:
                      Text(AppLocalizations.of(context)!.votreEspace,
                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0, fontWeight: FontWeight.w600),
                      ),
                    ),
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        InkWell(
                          onTap: () async {
                            context.pushNamed(HomePage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.space_dashboard_outlined, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.accueil,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(DoctorsPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFE4F1E9),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.search_rounded, color: Color(0xFF245C49), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.trouverUnMedecin,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(AppointmentsPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.calendar_today_outlined, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.mesRendezVous,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(HealthRecordPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.folder_outlined, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.dossierMedical,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(MessagesPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.chat_bubble_outline_rounded, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.messages,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                  Container(
                                    decoration: BoxDecoration(
                                      color: Color(0xFFE4F1E9),
                                      borderRadius: BorderRadius.circular(5.0),
                                    ),
                                    padding: EdgeInsets.all(4.0),
                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                    child:
                                      Text(AppLocalizations.of(context)!.text1,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 10.0, fontWeight: FontWeight.w600),
                                      ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                      ].divide(SizedBox(height: 7.0)),
                    ),
                    Spacer(flex: 1),
                    PatientHelp(),
                    Container(
                      height: 6.0,
                      decoration: BoxDecoration(
                        color: Colors.transparent,
                      ),
                    ),
                    InkWell(
                      onTap: () async {
                        context.pushNamed(ProfilePage.routeName);
                      },
                      child:
                      Container(
                        decoration: BoxDecoration(
                          color: Color(0xFFFFFFFF),
                          borderRadius: BorderRadius.circular(16.0),
                        ),
                        padding: EdgeInsets.all(13.0),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Icon(Icons.settings_outlined, color: Color(0xFF7B8882), size: 20.0),
                              Text(AppLocalizations.of(context)!.monProfil,
                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                              ),
                            ].divide(SizedBox(width: 12.0)),
                          ),
                      ),
                    ),
                    Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Container(
                          width: 28.0,
                          height: 28.0,
                          decoration: BoxDecoration(
                            color: Color(0xFFE4F1E9),
                            borderRadius: BorderRadius.circular(12.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Icon(Icons.favorite_border_rounded, color: Color(0xFF245C49), size: 22.0),
                        ),
                        Text(AppLocalizations.of(context)!.prenezSoinDeVous,
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0),
                        ),
                      ].divide(SizedBox(width: 7.0)),
                    ),
                  ].divide(SizedBox(height: 10.0)),
                ),
            ),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Container(
                    height: 77.0,
                    decoration: BoxDecoration(
                      color: Color(0xFFFFFFFF),
                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(24.0, 16.0, 24.0, 16.0),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Text(AppLocalizations.of(context)!.monEspaceSante,
                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                          ),
                          Spacer(flex: 1),
                          if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(16.0),
                            ),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                  Text(AppLocalizations.of(context)!.parisFrance,
                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                  ),
                                ].divide(SizedBox(width: 6.0)),
                              ),
                          ),
                          FullIconButton(
                            borderRadius: 0.0,
                            buttonSize: 36.0,
                            fillColor: Color(0xFFF6F8F7),
                            icon: Icon(Icons.notifications_none_rounded, color: Color(0xFF203D32), size: 22.0),
                            onPressed: () async {
                              await showDialog(
                                context: context,
                                builder: (alertDialogContext) => AlertDialog(
                                  title: Text(AppLocalizations.of(context)!.vosNotifications),
                                  content: Text(AppLocalizations.of(context)!.retrouvezLeDetailDe),
                                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                ),
                              );
                            },
                          ),
                          if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                          InkWell(
                            onTap: () async {
                              context.pushNamed(ProfilePage.routeName);
                            },
                            child:
                            Container(
                              decoration: BoxDecoration(
                                color: Color(0xFFFFFFFF),
                                borderRadius: BorderRadius.circular(16.0),
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                PatientIdentity(),
                            ),
                          ),
                        ].divide(SizedBox(width: 18.0)),
                      ),
                  ),
                  Expanded(flex: 1, child:
                    ListView(
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      children: <Widget>[
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: Color(0xFFF6F8F7),
                          ),
                          padding: EdgeInsets.all(28.0),
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                InkWell(
                                  onTap: () async {
                                    context.pushNamed(DoctorDetailPage.routeName);
                                  },
                                  child:
                                  Text(AppLocalizations.of(context)!.retourAuProfil,
                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
                                  ),
                                ),
                                Column(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.start,
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: <Widget>[
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context)!.reservation,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context)!.votreProchainRendezVous,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context)!.choisissezLesModalitesQui,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                    Container(
                                      height: 5.0,
                                      decoration: BoxDecoration(
                                        color: Colors.transparent,
                                      ),
                                    ),
                                  ],
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(18.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(28.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.start,
                                      children: <Widget>[
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Container(
                                              width: 44.0,
                                              height: 44.0,
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(12.0),
                                              ),
                                              alignment: AlignmentDirectional(0.0, 0.0),
                                              child:
                                                Icon(Icons.medical_services_outlined, color: Color(0xFF245C49), size: 22.0),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.selectedDoctor(selectedDoctor.toString()),
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(AppLocalizations.of(context)!.selectedSpecialtySelectedPrice(selectedPrice.toString(), selectedSpecialty.toString()),
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                ].divide(SizedBox(height: 6.0)),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.text1LeTypeDe,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                                  ),
                                                ].divide(SizedBox(height: 5.0)),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(consultationMode, 'Au cabinet'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.consultationMode = 'Au cabinet';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.auCabinet,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(consultationMode, 'Au cabinet'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.consultationMode = 'Au cabinet';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.auCabinet,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(consultationMode, 'En vidéo'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.consultationMode = 'En vidéo';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.enVideo,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(consultationMode, 'En vidéo'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.consultationMode = 'En vidéo';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.enVideo,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ],
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.text2LaDate,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                                  ),
                                                ].divide(SizedBox(height: 5.0)),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedDate, 'Mercredi 11 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Mercredi 11 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.mer11Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedDate, 'Mercredi 11 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Mercredi 11 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.mer11Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedDate, 'Jeudi 12 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Jeudi 12 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.jeu12Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedDate, 'Jeudi 12 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Jeudi 12 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.jeu12Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    width: 100.0,
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 5.5,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(34.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedDate, 'Vendredi 13 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Vendredi 13 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.ven13Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedDate, 'Vendredi 13 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Vendredi 13 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.ven13Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedDate, 'Lundi 16 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Lundi 16 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.lun16Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedDate, 'Lundi 16 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedDate = 'Lundi 16 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.lun16Nov,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ],
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.text3LeCreneau,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                                  ),
                                                ].divide(SizedBox(height: 5.0)),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '09:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '09:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text0900,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '09:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '09:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text0900,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '09:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '09:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text0930,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '09:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '09:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text0930,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '10:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '10:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1030,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '10:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '10:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1030,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '11:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '11:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1100,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '11:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '11:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1100,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '14:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '14:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1400,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '14:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '14:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1400,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '15:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '15:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1530,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '15:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '15:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1530,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '16:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '16:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1600,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '16:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '16:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1600,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(selectedTime, '17:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '17:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1700,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(selectedTime, '17:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.selectedTime = '17:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context)!.text1700,
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                                    elevation: 0.0,
                                                    borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ],
                                        ),
                                        Container(
                                          decoration: BoxDecoration(
                                            color: Color(0xFFE4F1E9),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          padding: EdgeInsets.all(20.0),
                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                          child:
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                Text(AppLocalizations.of(context)!.votreSelection,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(AppLocalizations.of(context)!.selectedDateASelectedTime(selectedDate.toString(), selectedTime.toString()),
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(AppLocalizations.of(context)!.consultationModeSelectedAddress(consultationMode.toString(), selectedAddress.toString()),
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                ),
                                              ].divide(SizedBox(height: 9.0)),
                                            ),
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 20.0),
                                            Expanded(flex: 1, child:
                                              Text(AppLocalizations.of(context)!.pour(patientName.toString()),
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 10.0)),
                                        ),
                                        Text(AppLocalizations.of(context)!.laConfirmationEnregistreCe,
                                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.bookedDoctor = functions.identityValue(appState.selectedDoctor);
                                            safeSetState(() {});
                                            appState.bookedSpecialty = functions.identityValue(appState.selectedSpecialty);
                                            safeSetState(() {});
                                            appState.bookedDate = functions.identityValue(appState.selectedDate);
                                            safeSetState(() {});
                                            appState.bookedTime = functions.identityValue(appState.selectedTime);
                                            safeSetState(() {});
                                            appState.bookedMode = functions.identityValue(appState.consultationMode);
                                            safeSetState(() {});
                                            appState.bookedAddress = functions.identityValue(appState.selectedAddress);
                                            safeSetState(() {});
                                            appState.bookedPrice = functions.identityValue(appState.selectedPrice);
                                            safeSetState(() {});
                                            appState.hasBooking = true;
                                            safeSetState(() {});
                                            if (appState.editingAppointment == true) {
                                              appState.defaultAppointment = false;
                                              safeSetState(() {});
                                            }
                                            appState.editingAppointment = false;
                                            safeSetState(() {});
                                            context.pushNamed(ConfirmationPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.confirmerLeRendezVous,
                                          icon: Icon(Icons.check_rounded, size: 24.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 23.0)),
                                    ),
                                ),
                                Container(
                                  height: 6.0,
                                  decoration: BoxDecoration(
                                    color: Colors.transparent,
                                  ),
                                ),
                                DemoNotice(),
                              ].divide(SizedBox(height: 24.0)),
                            ),
                        ),
                      ],
                    ),
                  ),
                  if (responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false))
                  Container(
                    decoration: BoxDecoration(
                      color: Color(0xFFFFFFFF),
                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                    ),
                    padding: EdgeInsets.all(8.0),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(HomePage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.home_outlined, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context)!.accueil,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(DoctorsPage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFE4F1E9),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.search_rounded, color: Color(0xFF245C49), size: 20.0),
                                      Text(AppLocalizations.of(context)!.medecins,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(AppointmentsPage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.calendar_today_outlined, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context)!.rdv,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(HealthRecordPage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.folder_outlined, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context)!.dossier,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(ProfilePage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.person_outline_rounded, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context)!.profil,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                        ].divide(SizedBox(width: 4.0)),
                      ),
                  ),
                ],
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
