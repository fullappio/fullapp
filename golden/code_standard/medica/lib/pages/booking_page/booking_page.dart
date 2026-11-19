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
    context.watch<AppState>();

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
                      Text(AppLocalizations.of(context).getText('txt_d3452dd9fa08061e', fallback: 'VOTRE ESPACE', variables: {}),
                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0, fontWeight: FontWeight.w600),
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
                                    Text(AppLocalizations.of(context).getText('txt_e627415befeda34d', fallback: 'Accueil', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                    Text(AppLocalizations.of(context).getText('txt_64c2fc1ad97325d7', fallback: 'Trouver un médecin', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
                                    Text(AppLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                    Text(AppLocalizations.of(context).getText('txt_a6ec1011a988841a', fallback: 'Dossier médical', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                    Text(AppLocalizations.of(context).getText('txt_bdeedc1c60306b35', fallback: 'Messages', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                      Text(AppLocalizations.of(context).getText('txt_af63ac4c86019afc', fallback: '1', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 10.0, fontWeight: FontWeight.w600),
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
                              Text(AppLocalizations.of(context).getText('txt_b1ae6414f46b7471', fallback: 'Mon profil', variables: {}),
                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                        Text(AppLocalizations.of(context).getText('txt_10096c05bd266a4c', fallback: 'Prenez soin de vous.', variables: {}),
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0),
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
                          Text(AppLocalizations.of(context).getText('txt_3b2b8e62d458bc42', fallback: 'Mon espace santé', variables: {}),
                            style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                  Text(AppLocalizations.of(context).getText('txt_1c20bf2f3b78a59f', fallback: 'Paris, France', variables: {}),
                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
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
                                  title: Text(AppLocalizations.of(context).getText('txt_e63a284fae88b2c3', fallback: 'Vos notifications', variables: {})),
                                  content: Text(AppLocalizations.of(context).getText('txt_43d07bb517fec0d3', fallback: 'Retrouvez le détail de vos rendez-vous et leur statut dans la rubrique « Mes rendez-vous ». Les rappels de cette démonstration sont locaux.', variables: {})),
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
                                  Text(AppLocalizations.of(context).getText('txt_21631f9c84ece3c8', fallback: '←  Retour au profil', variables: {}),
                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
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
                                              Text(AppLocalizations.of(context).getText('txt_5c52dcc34e87b28e', fallback: 'RÉSERVATION', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_5ebe120020561e59', fallback: 'Votre prochain rendez-vous', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_c8dfa1a39dbd195d', fallback: 'Choisissez les modalités qui vous conviennent.', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                                  Text(AppLocalizations.of(context).getText('txt_d32d3957b7dddfbf', fallback: '${AppState().selectedDoctor}', variables: {'selectedDoctor': (AppState().selectedDoctor).toString()}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(AppLocalizations.of(context).getText('txt_bb2aa614ce7c3b91', fallback: '${AppState().selectedSpecialty} · ${AppState().selectedPrice}', variables: {'selectedPrice': (AppState().selectedPrice).toString(), 'selectedSpecialty': (AppState().selectedSpecialty).toString()}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                                  Text(AppLocalizations.of(context).getText('txt_298cb892155aae0b', fallback: '1. Le type de consultation', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                                if (functions.sameValue(AppState().consultationMode, 'Au cabinet'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().consultationMode = 'Au cabinet';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_069dd5809f80cb6f', fallback: 'Au cabinet', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().consultationMode, 'Au cabinet'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().consultationMode = 'Au cabinet';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_069dd5809f80cb6f', fallback: 'Au cabinet', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().consultationMode, 'En vidéo'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().consultationMode = 'En vidéo';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_2fff85e13f4caaaa', fallback: 'En vidéo', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().consultationMode, 'En vidéo'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().consultationMode = 'En vidéo';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_2fff85e13f4caaaa', fallback: 'En vidéo', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                  Text(AppLocalizations.of(context).getText('txt_25f12834f3f333c8', fallback: '2. La date', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                                if (functions.sameValue(AppState().selectedDate, 'Mercredi 11 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Mercredi 11 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_b5eea95d5bc112ea', fallback: 'Mer. 11 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedDate, 'Mercredi 11 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Mercredi 11 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_b5eea95d5bc112ea', fallback: 'Mer. 11 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedDate, 'Jeudi 12 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Jeudi 12 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_0219fd07882e26b1', fallback: 'Jeu. 12 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedDate, 'Jeudi 12 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Jeudi 12 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_0219fd07882e26b1', fallback: 'Jeu. 12 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    width: 100.0,
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedDate, 'Vendredi 13 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Vendredi 13 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_93261aa9f9720e3f', fallback: 'Ven. 13 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedDate, 'Vendredi 13 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Vendredi 13 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_93261aa9f9720e3f', fallback: 'Ven. 13 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedDate, 'Lundi 16 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Lundi 16 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_83a8029056f83190', fallback: 'Lun. 16 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedDate, 'Lundi 16 novembre 2026'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedDate = 'Lundi 16 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_83a8029056f83190', fallback: 'Lun. 16 nov.', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                  Text(AppLocalizations.of(context).getText('txt_aad5b4f703185d0b', fallback: '3. Le créneau', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                                if (functions.sameValue(AppState().selectedTime, '09:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '09:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_24579260b47062c8', fallback: '09:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '09:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '09:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_24579260b47062c8', fallback: '09:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '09:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '09:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_24620460b4797903', fallback: '09:30', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '09:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '09:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_24620460b4797903', fallback: '09:30', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '10:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '10:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_d97fc0768ad55c41', fallback: '10:30', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '10:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '10:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_d97fc0768ad55c41', fallback: '10:30', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '11:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '11:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_6c07067f6a6d69ef', fallback: '11:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '11:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '11:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_6c07067f6a6d69ef', fallback: '11:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '14:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '14:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_e576665581966736', fallback: '14:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '14:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '14:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_e576665581966736', fallback: '14:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '15:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '15:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_77f0345e61231ea0', fallback: '15:30', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '15:30'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '15:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_77f0345e61231ea0', fallback: '15:30', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '16:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '16:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_d866b264e06197cc', fallback: '16:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '16:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '16:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_d866b264e06197cc', fallback: '16:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(AppState().selectedTime, '17:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '17:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_2458ba6d97a20a59', fallback: '17:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(AppState().selectedTime, '17:00'))
                                                FullButton(
                                                  onPressed: () async {
                                                    AppState().selectedTime = '17:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: AppLocalizations.of(context).getText('txt_2458ba6d97a20a59', fallback: '17:00', variables: {}),
                                                  options: FullButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                Text(AppLocalizations.of(context).getText('txt_62dcba3af8739e28', fallback: 'Votre sélection', variables: {}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(AppLocalizations.of(context).getText('txt_4d8b52c6518ef0b5', fallback: '${AppState().selectedDate} à ${AppState().selectedTime}', variables: {'selectedDate': (AppState().selectedDate).toString(), 'selectedTime': (AppState().selectedTime).toString()}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(AppLocalizations.of(context).getText('txt_d53164b40b39457d', fallback: '${AppState().consultationMode} · ${AppState().selectedAddress}', variables: {'consultationMode': (AppState().consultationMode).toString(), 'selectedAddress': (AppState().selectedAddress).toString()}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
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
                                              Text(AppLocalizations.of(context).getText('txt_141e724eb4466e61', fallback: 'Pour ${AppState().patientName}', variables: {'patientName': (AppState().patientName).toString()}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 10.0)),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_dc04fbaf8ba983c1', fallback: 'La confirmation enregistre ce rendez-vous sur cet appareil. Aucun cabinet médical ne sera contacté.', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            AppState().bookedDoctor = functions.identityValue(AppState().selectedDoctor);
                                            safeSetState(() {});
                                            AppState().bookedSpecialty = functions.identityValue(AppState().selectedSpecialty);
                                            safeSetState(() {});
                                            AppState().bookedDate = functions.identityValue(AppState().selectedDate);
                                            safeSetState(() {});
                                            AppState().bookedTime = functions.identityValue(AppState().selectedTime);
                                            safeSetState(() {});
                                            AppState().bookedMode = functions.identityValue(AppState().consultationMode);
                                            safeSetState(() {});
                                            AppState().bookedAddress = functions.identityValue(AppState().selectedAddress);
                                            safeSetState(() {});
                                            AppState().bookedPrice = functions.identityValue(AppState().selectedPrice);
                                            safeSetState(() {});
                                            AppState().hasBooking = true;
                                            safeSetState(() {});
                                            if (AppState().editingAppointment == true) {
                                              AppState().defaultAppointment = false;
                                              safeSetState(() {});
                                            }
                                            AppState().editingAppointment = false;
                                            safeSetState(() {});
                                            context.pushNamed(ConfirmationPage.routeName);
                                          },
                                          text: AppLocalizations.of(context).getText('txt_5dd951c28f067d5f', fallback: 'Confirmer le rendez-vous', variables: {}),
                                          icon: Icon(Icons.check_rounded, size: 24.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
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
                                      Text(AppLocalizations.of(context).getText('txt_e627415befeda34d', fallback: 'Accueil', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
                                      Text(AppLocalizations.of(context).getText('txt_a9c9e2f5edf08684', fallback: 'Médecins', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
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
                                      Text(AppLocalizations.of(context).getText('txt_a062b219ff0c8b6f', fallback: 'RDV', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
                                      Text(AppLocalizations.of(context).getText('txt_2f697540e39c2b0a', fallback: 'Dossier', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
                                      Text(AppLocalizations.of(context).getText('txt_a02d94fa5282edbf', fallback: 'Profil', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
