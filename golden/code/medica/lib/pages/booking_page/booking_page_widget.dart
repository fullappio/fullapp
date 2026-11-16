import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/medica_brand_widget.dart';
import '/components/patient_identity_widget.dart';
import '/components/privacy_note_widget.dart';
import '/components/patient_help_widget.dart';
import '/components/demo_notice_widget.dart';
import '/pages/home_page/home_page_widget.dart';
import '/pages/doctors_page/doctors_page_widget.dart';
import '/pages/doctor_detail_page/doctor_detail_page_widget.dart';
import '/pages/confirmation_page/confirmation_page_widget.dart';
import '/pages/appointments_page/appointments_page_widget.dart';
import '/pages/health_record_page/health_record_page_widget.dart';
import '/pages/messages_page/messages_page_widget.dart';
import '/pages/profile_page/profile_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

/// Prendre rendez-vous
class BookingPageWidget extends StatefulWidget {
  const BookingPageWidget({super.key});


  static String routeName = 'BookingPage';
  static String routePath = '/reserver';

  @override
  State<BookingPageWidget> createState() => _BookingPageWidgetState();
}

class _BookingPageWidgetState extends State<BookingPageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<FFAppState>();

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
                        MedicaBrandWidget(),
                    ),
                    Container(
                      height: 19.0,
                      decoration: BoxDecoration(
                        color: Colors.transparent,
                      ),
                    ),
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(14.0, 0.0, 0.0, 5.0), child:
                      Text(FFLocalizations.of(context).getText('txt_d3452dd9fa08061e', fallback: 'VOTRE ESPACE', variables: {}),
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0, fontWeight: FontWeight.w600),
                      ),
                    ),
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        InkWell(
                          onTap: () async {
                            context.pushNamed(HomePageWidget.routeName);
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
                                    Text(FFLocalizations.of(context).getText('txt_e627415befeda34d', fallback: 'Accueil', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(DoctorsPageWidget.routeName);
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
                                    Text(FFLocalizations.of(context).getText('txt_64c2fc1ad97325d7', fallback: 'Trouver un médecin', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(AppointmentsPageWidget.routeName);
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
                                    Text(FFLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(HealthRecordPageWidget.routeName);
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
                                    Text(FFLocalizations.of(context).getText('txt_a6ec1011a988841a', fallback: 'Dossier médical', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(MessagesPageWidget.routeName);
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
                                    Text(FFLocalizations.of(context).getText('txt_bdeedc1c60306b35', fallback: 'Messages', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                      Text(FFLocalizations.of(context).getText('txt_af63ac4c86019afc', fallback: '1', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 10.0, fontWeight: FontWeight.w600),
                                      ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                      ].divide(SizedBox(height: 7.0)),
                    ),
                    Spacer(flex: 1),
                    PatientHelpWidget(),
                    Container(
                      height: 6.0,
                      decoration: BoxDecoration(
                        color: Colors.transparent,
                      ),
                    ),
                    InkWell(
                      onTap: () async {
                        context.pushNamed(ProfilePageWidget.routeName);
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
                              Text(FFLocalizations.of(context).getText('txt_b1ae6414f46b7471', fallback: 'Mon profil', variables: {}),
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                        Text(FFLocalizations.of(context).getText('txt_10096c05bd266a4c', fallback: 'Prenez soin de vous.', variables: {}),
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0),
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
                          Text(FFLocalizations.of(context).getText('txt_3b2b8e62d458bc42', fallback: 'Mon espace santé', variables: {}),
                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                  Text(FFLocalizations.of(context).getText('txt_1c20bf2f3b78a59f', fallback: 'Paris, France', variables: {}),
                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                  ),
                                ].divide(SizedBox(width: 6.0)),
                              ),
                          ),
                          FlutterFlowIconButton(
                            borderRadius: 0.0,
                            buttonSize: 36.0,
                            fillColor: Color(0xFFF6F8F7),
                            icon: Icon(Icons.notifications_none_rounded, color: Color(0xFF203D32), size: 22.0),
                            onPressed: () async {
                              await showDialog(
                                context: context,
                                builder: (alertDialogContext) => AlertDialog(
                                  title: Text(FFLocalizations.of(context).getText('txt_e63a284fae88b2c3', fallback: 'Vos notifications', variables: {})),
                                  content: Text(FFLocalizations.of(context).getText('txt_43d07bb517fec0d3', fallback: 'Retrouvez le détail de vos rendez-vous et leur statut dans la rubrique « Mes rendez-vous ». Les rappels de cette démonstration sont locaux.', variables: {})),
                                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                ),
                              );
                            },
                          ),
                          if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                          InkWell(
                            onTap: () async {
                              context.pushNamed(ProfilePageWidget.routeName);
                            },
                            child:
                            Container(
                              decoration: BoxDecoration(
                                color: Color(0xFFFFFFFF),
                                borderRadius: BorderRadius.circular(16.0),
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                PatientIdentityWidget(),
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
                                    context.pushNamed(DoctorDetailPageWidget.routeName);
                                  },
                                  child:
                                  Text(FFLocalizations.of(context).getText('txt_21631f9c84ece3c8', fallback: '←  Retour au profil', variables: {}),
                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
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
                                              Text(FFLocalizations.of(context).getText('txt_5c52dcc34e87b28e', fallback: 'RÉSERVATION', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_5ebe120020561e59', fallback: 'Votre prochain rendez-vous', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_c8dfa1a39dbd195d', fallback: 'Choisissez les modalités qui vous conviennent.', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                                  Text(FFLocalizations.of(context).getText('txt_d32d3957b7dddfbf', fallback: '${FFAppState().selectedDoctor}', variables: {'selectedDoctor': (FFAppState().selectedDoctor).toString()}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(FFLocalizations.of(context).getText('txt_bb2aa614ce7c3b91', fallback: '${FFAppState().selectedSpecialty} · ${FFAppState().selectedPrice}', variables: {'selectedPrice': (FFAppState().selectedPrice).toString(), 'selectedSpecialty': (FFAppState().selectedSpecialty).toString()}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                                  Text(FFLocalizations.of(context).getText('txt_298cb892155aae0b', fallback: '1. Le type de consultation', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                                if (functions.sameValue(FFAppState().consultationMode, 'Au cabinet'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().consultationMode = 'Au cabinet';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_069dd5809f80cb6f', fallback: 'Au cabinet', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().consultationMode, 'Au cabinet'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().consultationMode = 'Au cabinet';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_069dd5809f80cb6f', fallback: 'Au cabinet', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().consultationMode, 'En vidéo'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().consultationMode = 'En vidéo';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_2fff85e13f4caaaa', fallback: 'En vidéo', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().consultationMode, 'En vidéo'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().consultationMode = 'En vidéo';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_2fff85e13f4caaaa', fallback: 'En vidéo', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                  Text(FFLocalizations.of(context).getText('txt_25f12834f3f333c8', fallback: '2. La date', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                                if (functions.sameValue(FFAppState().selectedDate, 'Mercredi 11 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Mercredi 11 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_b5eea95d5bc112ea', fallback: 'Mer. 11 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedDate, 'Mercredi 11 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Mercredi 11 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_b5eea95d5bc112ea', fallback: 'Mer. 11 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedDate, 'Jeudi 12 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Jeudi 12 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_0219fd07882e26b1', fallback: 'Jeu. 12 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedDate, 'Jeudi 12 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Jeudi 12 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_0219fd07882e26b1', fallback: 'Jeu. 12 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    width: 100.0,
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedDate, 'Vendredi 13 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Vendredi 13 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_93261aa9f9720e3f', fallback: 'Ven. 13 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedDate, 'Vendredi 13 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Vendredi 13 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_93261aa9f9720e3f', fallback: 'Ven. 13 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedDate, 'Lundi 16 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Lundi 16 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_83a8029056f83190', fallback: 'Lun. 16 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedDate, 'Lundi 16 novembre 2026'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedDate = 'Lundi 16 novembre 2026';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_83a8029056f83190', fallback: 'Lun. 16 nov.', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                  Text(FFLocalizations.of(context).getText('txt_aad5b4f703185d0b', fallback: '3. Le créneau', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '09:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '09:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_24579260b47062c8', fallback: '09:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '09:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '09:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_24579260b47062c8', fallback: '09:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '09:30'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '09:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_24620460b4797903', fallback: '09:30', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '09:30'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '09:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_24620460b4797903', fallback: '09:30', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '10:30'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '10:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_d97fc0768ad55c41', fallback: '10:30', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '10:30'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '10:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_d97fc0768ad55c41', fallback: '10:30', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '11:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '11:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_6c07067f6a6d69ef', fallback: '11:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '11:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '11:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_6c07067f6a6d69ef', fallback: '11:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '14:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '14:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_e576665581966736', fallback: '14:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '14:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '14:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_e576665581966736', fallback: '14:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '15:30'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '15:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_77f0345e61231ea0', fallback: '15:30', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '15:30'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '15:30';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_77f0345e61231ea0', fallback: '15:30', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '16:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '16:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_d866b264e06197cc', fallback: '16:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '16:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '16:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_d866b264e06197cc', fallback: '16:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                if (functions.sameValue(FFAppState().selectedTime, '17:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '17:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_2458ba6d97a20a59', fallback: '17:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFF245C49),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                    elevation: 0.0,
                                                    borderRadius: BorderRadius.circular(10.0),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().selectedTime, '17:00'))
                                                FFButtonWidget(
                                                  onPressed: () async {
                                                    FFAppState().selectedTime = '17:00';
                                                    safeSetState(() {});
                                                  },
                                                  text: FFLocalizations.of(context).getText('txt_2458ba6d97a20a59', fallback: '17:00', variables: {}),
                                                  options: FFButtonOptions(
                                                    iconPadding: EdgeInsets.all(0.0),
                                                    height: 44.0,
                                                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                    color: Color(0xFFFFFFFF),
                                                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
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
                                                Text(FFLocalizations.of(context).getText('txt_62dcba3af8739e28', fallback: 'Votre sélection', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(FFLocalizations.of(context).getText('txt_4d8b52c6518ef0b5', fallback: '${FFAppState().selectedDate} à ${FFAppState().selectedTime}', variables: {'selectedDate': (FFAppState().selectedDate).toString(), 'selectedTime': (FFAppState().selectedTime).toString()}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(FFLocalizations.of(context).getText('txt_d53164b40b39457d', fallback: '${FFAppState().consultationMode} · ${FFAppState().selectedAddress}', variables: {'consultationMode': (FFAppState().consultationMode).toString(), 'selectedAddress': (FFAppState().selectedAddress).toString()}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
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
                                              Text(FFLocalizations.of(context).getText('txt_141e724eb4466e61', fallback: 'Pour ${FFAppState().patientName}', variables: {'patientName': (FFAppState().patientName).toString()}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 10.0)),
                                        ),
                                        Text(FFLocalizations.of(context).getText('txt_dc04fbaf8ba983c1', fallback: 'La confirmation enregistre ce rendez-vous sur cet appareil. Aucun cabinet médical ne sera contacté.', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().bookedDoctor = functions.identityValue(FFAppState().selectedDoctor);
                                            safeSetState(() {});
                                            FFAppState().bookedSpecialty = functions.identityValue(FFAppState().selectedSpecialty);
                                            safeSetState(() {});
                                            FFAppState().bookedDate = functions.identityValue(FFAppState().selectedDate);
                                            safeSetState(() {});
                                            FFAppState().bookedTime = functions.identityValue(FFAppState().selectedTime);
                                            safeSetState(() {});
                                            FFAppState().bookedMode = functions.identityValue(FFAppState().consultationMode);
                                            safeSetState(() {});
                                            FFAppState().bookedAddress = functions.identityValue(FFAppState().selectedAddress);
                                            safeSetState(() {});
                                            FFAppState().bookedPrice = functions.identityValue(FFAppState().selectedPrice);
                                            safeSetState(() {});
                                            FFAppState().hasBooking = true;
                                            safeSetState(() {});
                                            if (FFAppState().editingAppointment == true) {
                                              FFAppState().defaultAppointment = false;
                                              safeSetState(() {});
                                            }
                                            FFAppState().editingAppointment = false;
                                            safeSetState(() {});
                                            context.pushNamed(ConfirmationPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_5dd951c28f067d5f', fallback: 'Confirmer le rendez-vous', variables: {}),
                                          icon: Icon(Icons.check_rounded, size: 24.0),
                                          options: FFButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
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
                                DemoNoticeWidget(),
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
                                context.pushNamed(HomePageWidget.routeName);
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
                                      Text(FFLocalizations.of(context).getText('txt_e627415befeda34d', fallback: 'Accueil', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(DoctorsPageWidget.routeName);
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
                                      Text(FFLocalizations.of(context).getText('txt_a9c9e2f5edf08684', fallback: 'Médecins', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(AppointmentsPageWidget.routeName);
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
                                      Text(FFLocalizations.of(context).getText('txt_a062b219ff0c8b6f', fallback: 'RDV', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(HealthRecordPageWidget.routeName);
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
                                      Text(FFLocalizations.of(context).getText('txt_2f697540e39c2b0a', fallback: 'Dossier', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(ProfilePageWidget.routeName);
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
                                      Text(FFLocalizations.of(context).getText('txt_a02d94fa5282edbf', fallback: 'Profil', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
