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
import '/pages/booking_page/booking_page_widget.dart';
import '/pages/confirmation_page/confirmation_page_widget.dart';
import '/pages/appointments_page/appointments_page_widget.dart';
import '/pages/messages_page/messages_page_widget.dart';
import '/pages/profile_page/profile_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

/// Dossier médical
class HealthRecordPageWidget extends StatefulWidget {
  const HealthRecordPageWidget({super.key});


  static String routeName = 'HealthRecordPage';
  static String routePath = '/dossier';

  @override
  State<HealthRecordPageWidget> createState() => _HealthRecordPageWidgetState();
}

class _HealthRecordPageWidgetState extends State<HealthRecordPageWidget> {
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
                                    Text(FFLocalizations.of(context).getText('txt_64c2fc1ad97325d7', fallback: 'Trouver un médecin', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                  Icon(Icons.folder_outlined, color: Color(0xFF245C49), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(FFLocalizations.of(context).getText('txt_a6ec1011a988841a', fallback: 'Dossier médical', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
                                              Text(FFLocalizations.of(context).getText('txt_d071357fb28e81bc', fallback: 'VOTRE SANTÉ EN UN REGARD', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_a08be4ae66a66fa8', fallback: 'Mon dossier médical', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_9db6ba0e265231e5', fallback: 'Vos informations et vos documents, toujours à portée de main.', variables: {}),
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
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(24.0),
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
                                            Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(FFLocalizations.of(context).getText('txt_ebb5b16c3f2c8201', fallback: '${FFAppState().patientName}', variables: {'patientName': (FFAppState().patientName).toString()}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 20.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_930230d3a169fc8e', fallback: 'Né(e) le ${FFAppState().patientBirth} · Profil de démonstration', variables: {'patientBirth': (FFAppState().patientBirth).toString()}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                            context.pushNamed(ProfilePageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_b1ae6414f46b7471', fallback: 'Mon profil', variables: {}),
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
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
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
                                        Text(FFLocalizations.of(context).getText('txt_fee892ab1e1b436d', fallback: 'Informations de santé', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                        ),
                                        Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFF6F8F7),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(FFLocalizations.of(context).getText('txt_e3a13f7db4262988', fallback: 'Groupe sanguin : non renseigné', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFF6F8F7),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(FFLocalizations.of(context).getText('txt_b7f0ef52504b225c', fallback: 'Allergies : à compléter', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFF6F8F7),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(FFLocalizations.of(context).getText('txt_64d579c80a922839', fallback: 'Médecin traitant : Dr Léa Bernard', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ],
                                        ),
                                        Text(FFLocalizations.of(context).getText('txt_c00dd8516f9fcb53', fallback: 'Ces informations sont des exemples. Faites confirmer votre dossier par votre professionnel de santé.', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                      ].divide(SizedBox(height: 17.0)),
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
                                          Text(FFLocalizations.of(context).getText('txt_ae0e6176d950e612', fallback: 'Mes documents', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(FFLocalizations.of(context).getText('txt_d899060374534e3d', fallback: '3 documents d’exemple', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                          ),
                                        ].divide(SizedBox(height: 5.0)),
                                      ),
                                    ),
                                  ].divide(SizedBox(width: 8.0)),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(14.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(21.0),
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
                                            color: Color(0xFFEFF2EA),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.science_outlined, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(FFLocalizations.of(context).getText('txt_86d871bbb2e37711', fallback: 'Bilan biologique', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_6c42a496ef3e219f', fallback: 'Résultats d’analyse · 22 septembre 2026', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                        FlutterFlowIconButton(
                                          borderRadius: 0.0,
                                          buttonSize: 38.0,
                                          fillColor: Color(0xFFE4F1E9),
                                          icon: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0),
                                          onPressed: () async {
                                            await showDialog(
                                              context: context,
                                              builder: (alertDialogContext) => AlertDialog(
                                                title: Text(FFLocalizations.of(context).getText('txt_86d871bbb2e37711', fallback: 'Bilan biologique', variables: {})),
                                                content: Text(FFLocalizations.of(context).getText('txt_cf626ca2049cf249', fallback: 'Exemple de document : bilan biologique du 22 septembre 2026. Aucun résultat clinique réel n’est enregistré. Pour interpréter des résultats, consultez votre professionnel de santé.', variables: {})),
                                                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                              ),
                                            );
                                          },
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(14.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(21.0),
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
                                            color: Color(0xFFEFF2EA),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.description_outlined, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(FFLocalizations.of(context).getText('txt_b08bbd654cd880fb', fallback: 'Ordonnance de suivi', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_ff4b2fe0c79435ec', fallback: 'Ordonnance · 22 septembre 2026', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                        FlutterFlowIconButton(
                                          borderRadius: 0.0,
                                          buttonSize: 38.0,
                                          fillColor: Color(0xFFE4F1E9),
                                          icon: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0),
                                          onPressed: () async {
                                            await showDialog(
                                              context: context,
                                              builder: (alertDialogContext) => AlertDialog(
                                                title: Text(FFLocalizations.of(context).getText('txt_b08bbd654cd880fb', fallback: 'Ordonnance de suivi', variables: {})),
                                                content: Text(FFLocalizations.of(context).getText('txt_12c829312228fd7e', fallback: 'Exemple d’ordonnance. Ce document ne contient aucune prescription valide et ne peut pas être utilisé en pharmacie.', variables: {})),
                                                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                              ),
                                            );
                                          },
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(14.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(21.0),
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
                                            color: Color(0xFFEFF2EA),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.article_outlined, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(FFLocalizations.of(context).getText('txt_b3be497ca04d9da7', fallback: 'Compte rendu de consultation', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_7f30069e8d1586a7', fallback: 'Compte rendu · 22 septembre 2026', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                        FlutterFlowIconButton(
                                          borderRadius: 0.0,
                                          buttonSize: 38.0,
                                          fillColor: Color(0xFFE4F1E9),
                                          icon: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0),
                                          onPressed: () async {
                                            await showDialog(
                                              context: context,
                                              builder: (alertDialogContext) => AlertDialog(
                                                title: Text(FFLocalizations.of(context).getText('txt_b3be497ca04d9da7', fallback: 'Compte rendu de consultation', variables: {})),
                                                content: Text(FFLocalizations.of(context).getText('txt_88e6da20d2867a81', fallback: 'Exemple de compte rendu : consultation de suivi annuel. Les notes cliniques et les recommandations seraient affichées ici dans une version reliée à votre cabinet.', variables: {})),
                                                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                              ),
                                            );
                                          },
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFE4F1E9),
                                    borderRadius: BorderRadius.circular(14.0),
                                  ),
                                  padding: EdgeInsets.all(21.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Icon(Icons.lock_outline_rounded, color: Color(0xFF245C49), size: 22.0),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(FFLocalizations.of(context).getText('txt_5d7c8150690404fc', fallback: 'Vous gardez le contrôle', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_9e7fb8d6dc3faf41', fallback: 'Cette démonstration conserve vos modifications uniquement dans ce navigateur.', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 15.0)),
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
                                      Text(FFLocalizations.of(context).getText('txt_a9c9e2f5edf08684', fallback: 'Médecins', variables: {}),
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
                                      Icon(Icons.folder_outlined, color: Color(0xFF245C49), size: 20.0),
                                      Text(FFLocalizations.of(context).getText('txt_2f697540e39c2b0a', fallback: 'Dossier', variables: {}),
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
