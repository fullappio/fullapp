import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/privacy_note.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/booking_page/booking_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Mes rendez-vous
class AppointmentsPage extends StatefulWidget {
  const AppointmentsPage({super.key});


  static String routeName = 'AppointmentsPage';
  static String routePath = '/rendez-vous';

  @override
  State<AppointmentsPage> createState() => _AppointmentsPageState();
}

class _AppointmentsPageState extends State<AppointmentsPage> {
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
    final hasBooking = context.select<AppState, bool>((s) => s.hasBooking);
    final bookedDate = context.select<AppState, String>((s) => s.bookedDate);
    final bookedTime = context.select<AppState, String>((s) => s.bookedTime);
    final bookedDoctor = context.select<AppState, String>((s) => s.bookedDoctor);
    final bookedSpecialty = context.select<AppState, String>((s) => s.bookedSpecialty);
    final bookedMode = context.select<AppState, String>((s) => s.bookedMode);
    final bookedAddress = context.select<AppState, String>((s) => s.bookedAddress);
    final defaultAppointment = context.select<AppState, bool>((s) => s.defaultAppointment);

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
                                  Icon(Icons.search_rounded, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.trouverUnMedecin,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                  Icon(Icons.calendar_today_outlined, color: Color(0xFF245C49), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.mesRendezVous,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
                        Column(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.start,
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: <Widget>[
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
                                          Text(AppLocalizations.of(context)!.votreAgendaSante,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(AppLocalizations.of(context)!.mesRendezVous,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(AppLocalizations.of(context)!.tousVosRendezVous,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                          ),
                                        ].divide(SizedBox(height: 7.0)),
                                      ),
                                    ),
                                    if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                                    Container(
                                      decoration: BoxDecoration(
                                        color: Color(0xFFFFFFFF),
                                        borderRadius: BorderRadius.circular(16.0),
                                      ),
                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                      child:
                                        FullButton(
                                          onPressed: () async {
                                            context.pushNamed(DoctorsPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.nouveauRendezVous,
                                          icon: Icon(Icons.add_rounded, size: 24.0),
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
                            Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                              children: <Widget>[
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFE4F1E9),
                                    borderRadius: BorderRadius.circular(7.0),
                                  ),
                                  padding: EdgeInsets.all(7.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Text(AppLocalizations.of(context)!.aVenir2,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(7.0),
                                  ),
                                  padding: EdgeInsets.all(7.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Text(AppLocalizations.of(context)!.historique,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                    ),
                                ),
                              ],
                            ),
                            if (hasBooking)
                            Container(
                              decoration: BoxDecoration(
                                color: Color(0xFFFFFFFF),
                                borderRadius: BorderRadius.circular(16.0),
                                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                              ),
                              padding: EdgeInsets.all(24.0),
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
                                          decoration: BoxDecoration(
                                            color: Color(0xFFE4F1E9),
                                            borderRadius: BorderRadius.circular(7.0),
                                          ),
                                          padding: EdgeInsets.all(7.0),
                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                          child:
                                            Text(AppLocalizations.of(context)!.confirme,
                                              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                            ),
                                        ),
                                        Spacer(flex: 1),
                                        Text(AppLocalizations.of(context)!.rendezVousDeDemonstration,
                                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                        ),
                                      ].divide(SizedBox(width: 8.0)),
                                    ),
                                    Text(AppLocalizations.of(context)!.bookedDateBookedTime(bookedDate.toString(), bookedTime.toString()),
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 21.0, fontWeight: FontWeight.w600),
                                    ),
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
                                              Text(AppLocalizations.of(context)!.bookedDoctor(bookedDoctor.toString()),
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context)!.bookedSpecialty(bookedSpecialty.toString()),
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 12.0)),
                                    ),
                                    Text(AppLocalizations.of(context)!.bookedModeBookedAddress(bookedAddress.toString(), bookedMode.toString()),
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                    ),
                                    Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                    Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                      children: <Widget>[
                                        FullButton(
                                          onPressed: () async {
                                            context.pushNamed(BookingPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.modifierLeCreneau,
                                          icon: Icon(Icons.edit_calendar_outlined, size: 24.0),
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
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.hasBooking = false;
                                            safeSetState(() {});
                                            ScaffoldMessenger.of(context).hideCurrentSnackBar();
                                            ScaffoldMessenger.of(context).showSnackBar(
                                              SnackBar(content: Text(AppLocalizations.of(context)!.rendezVousAnnuleSur), duration: Duration(milliseconds: 3000)),
                                            );
                                          },
                                          text: AppLocalizations.of(context)!.annuler,
                                          icon: Icon(Icons.close_rounded, size: 24.0),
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
                                  ].divide(SizedBox(height: 20.0)),
                                ),
                            ),
                            if (defaultAppointment)
                            Container(
                              decoration: BoxDecoration(
                                color: Color(0xFFFFFFFF),
                                borderRadius: BorderRadius.circular(16.0),
                                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                              ),
                              padding: EdgeInsets.all(24.0),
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
                                          decoration: BoxDecoration(
                                            color: Color(0xFFE4F1E9),
                                            borderRadius: BorderRadius.circular(7.0),
                                          ),
                                          padding: EdgeInsets.all(7.0),
                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                          child:
                                            Text(AppLocalizations.of(context)!.aVenir,
                                              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                            ),
                                        ),
                                        Spacer(flex: 1),
                                        Text(AppLocalizations.of(context)!.consultationAuCabinet,
                                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                      ].divide(SizedBox(width: 8.0)),
                                    ),
                                    Text(AppLocalizations.of(context)!.jeudi12Novembre2026,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 21.0, fontWeight: FontWeight.w600),
                                    ),
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(width: 58.0, height: 58.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                          child: Image.asset('assets/images/doctor_martin_ec38a7b666397cc0_5cd7e4f0e4fbe494.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context)!.drLeaBernard,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context)!.medecinGeneraliste,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 12.0)),
                                    ),
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                        Expanded(flex: 1, child:
                                          Text(AppLocalizations.of(context)!.text18RueDeLa,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 6.0)),
                                    ),
                                    Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                    Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                      children: <Widget>[
                                        FullButton(
                                          onPressed: () async {
                                            await showDialog(
                                              context: context,
                                              builder: (alertDialogContext) => AlertDialog(
                                                title: Text(AppLocalizations.of(context)!.avantVotreRendezVous),
                                                content: Text(AppLocalizations.of(context)!.pourVotreConsultationPensez),
                                                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                              ),
                                            );
                                          },
                                          text: AppLocalizations.of(context)!.preparerMaConsultation,
                                          icon: Icon(Icons.checklist_rounded, size: 24.0),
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
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.selectedDoctor = 'Dr Léa Bernard';
                                            safeSetState(() {});
                                            appState.selectedSpecialty = 'Médecin généraliste';
                                            safeSetState(() {});
                                            appState.selectedAddress = '18 rue de la Paix, 75002 Paris';
                                            safeSetState(() {});
                                            appState.selectedPrice = '30 €';
                                            safeSetState(() {});
                                            appState.selectedBio = 'Médecin généraliste depuis 12 ans, je vous accompagne dans votre suivi de santé, avec une attention particulière à la prévention et à l’écoute. Adultes et enfants à partir de 6 ans.';
                                            safeSetState(() {});
                                            appState.selectedExperience = '12 ans';
                                            safeSetState(() {});
                                            appState.selectedRating = '4,9';
                                            safeSetState(() {});
                                            appState.editingAppointment = true;
                                            safeSetState(() {});
                                            context.pushNamed(BookingPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.deplacer,
                                          icon: Icon(Icons.edit_calendar_outlined, size: 24.0),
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
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.defaultAppointment = false;
                                            safeSetState(() {});
                                            ScaffoldMessenger.of(context).hideCurrentSnackBar();
                                            ScaffoldMessenger.of(context).showSnackBar(
                                              SnackBar(content: Text(AppLocalizations.of(context)!.rendezVousDExemple), duration: Duration(milliseconds: 3000)),
                                            );
                                          },
                                          text: AppLocalizations.of(context)!.annuler,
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
                                  ].divide(SizedBox(height: 20.0)),
                                ),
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
                                      Text(AppLocalizations.of(context)!.consultationsPassees,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                      ),
                                    ].divide(SizedBox(height: 5.0)),
                                  ),
                                ),
                              ].divide(SizedBox(width: 8.0)),
                            ),
                            Container(
                              decoration: BoxDecoration(
                                color: Color(0xFFFFFFFF),
                                borderRadius: BorderRadius.circular(16.0),
                                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                              ),
                              padding: EdgeInsets.all(22.0),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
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
                                        Icon(Icons.task_alt_rounded, color: Color(0xFF245C49), size: 22.0),
                                    ),
                                    Expanded(flex: 1, child:
                                      Column(
                                        mainAxisSize: MainAxisSize.max,
                                        mainAxisAlignment: MainAxisAlignment.start,
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: <Widget>[
                                          Text(AppLocalizations.of(context)!.bilanAnnuelDrLea,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(AppLocalizations.of(context)!.text22Septembre2026Consultation,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                          ),
                                        ].divide(SizedBox(height: 7.0)),
                                      ),
                                    ),
                                    FullButton(
                                      onPressed: () async {
                                        context.pushNamed(HealthRecordPage.routeName);
                                      },
                                      text: AppLocalizations.of(context)!.documents,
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
                                  ].divide(SizedBox(width: 15.0)),
                                ),
                            ),
                            PrivacyNote(),
                            Container(
                              height: 6.0,
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                            ),
                            DemoNotice(),
                          ].divide(SizedBox(height: 24.0)),
                        ),
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: Color(0xFFF6F8F7),
                          ),
                          padding: EdgeInsets.all(28.0),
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
                                      Icon(Icons.search_rounded, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context)!.medecins,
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
                                context.pushNamed(AppointmentsPage.routeName);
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
                                      Icon(Icons.calendar_today_outlined, color: Color(0xFF245C49), size: 20.0),
                                      Text(AppLocalizations.of(context)!.rdv,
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
