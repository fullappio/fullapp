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
import '/pages/doctor_detail_page/doctor_detail_page_widget.dart';
import '/pages/booking_page/booking_page_widget.dart';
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

/// Trouver un médecin
class DoctorsPageWidget extends StatefulWidget {
  const DoctorsPageWidget({super.key});


  static String routeName = 'DoctorsPage';
  static String routePath = '/medecins';

  @override
  State<DoctorsPageWidget> createState() => _DoctorsPageWidgetState();
}

class _DoctorsPageWidgetState extends State<DoctorsPageWidget> {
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
                                              Text(FFLocalizations.of(context).getText('txt_cf05f71cee90eb38', fallback: 'ANNUAIRE MÉDICAL', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_e227d677e2c4fbb6', fallback: 'Trouver votre médecin', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_c386e51d89633c14', fallback: 'Un praticien à votre écoute, près de chez vous.', variables: {}),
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
                                  padding: EdgeInsets.all(22.0),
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
                                            Expanded(flex: 1, child:
                                              Container(width: double.infinity, height: 52.0, child:
                                                custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'searchQuery', hint: 'Rechercher un nom ou une spécialité'),
                                              ),
                                            ),
                                            if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFFFFFFF),
                                                borderRadius: BorderRadius.circular(10.0),
                                                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                              ),
                                              padding: EdgeInsets.all(16.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Row(
                                                  mainAxisSize: MainAxisSize.max,
                                                  mainAxisAlignment: MainAxisAlignment.start,
                                                  crossAxisAlignment: CrossAxisAlignment.center,
                                                  children: <Widget>[
                                                    Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 18.0),
                                                    Text(FFLocalizations.of(context).getText('txt_cbb57d0e13c03ee0', fallback: 'Paris', variables: {}),
                                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                    ),
                                                  ].divide(SizedBox(width: 7.0)),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(FFAppState().specialtyFilter, 'Tous'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Tous';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_5a86d6fb3a24f4d0', fallback: 'Tous', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().specialtyFilter, 'Tous'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Tous';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_5a86d6fb3a24f4d0', fallback: 'Tous', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(FFAppState().specialtyFilter, 'Généraliste'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Généraliste';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_e4184c2057ec0b00', fallback: 'Généraliste', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().specialtyFilter, 'Généraliste'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Généraliste';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_e4184c2057ec0b00', fallback: 'Généraliste', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(FFAppState().specialtyFilter, 'Cardiologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Cardiologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_056867b3faf1370d', fallback: 'Cardiologie', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().specialtyFilter, 'Cardiologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Cardiologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_056867b3faf1370d', fallback: 'Cardiologie', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(FFAppState().specialtyFilter, 'Dermatologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Dermatologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_d657d64dd1771d5d', fallback: 'Dermatologie', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(FFAppState().specialtyFilter, 'Dermatologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    FFAppState().specialtyFilter = 'Dermatologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(FFLocalizations.of(context).getText('txt_d657d64dd1771d5d', fallback: 'Dermatologie', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ],
                                        ),
                                      ].divide(SizedBox(height: 18.0)),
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
                                          Text(FFLocalizations.of(context).getText('txt_f0e9957666dc4a7b', fallback: 'Les praticiens de votre quartier', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(FFLocalizations.of(context).getText('txt_5486e1b42ca2dcd8', fallback: 'Disponibilités et avis affichés à titre d’exemple', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                          ),
                                        ].divide(SizedBox(height: 5.0)),
                                      ),
                                    ),
                                  ].divide(SizedBox(width: 8.0)),
                                ),
                                if (functions.doctorMatches('Dr Léa Bernard Médecin généraliste Paris', 'Généraliste', FFAppState().searchQuery, FFAppState().specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(22.0),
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
                                            Container(width: 68.0, height: 68.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                              child: Image.asset('assets/images/doctor_lea_1d7c830b55cbb775.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(FFLocalizations.of(context).getText('txt_0aba37148db604d4', fallback: 'Dr Léa Bernard', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(FFLocalizations.of(context).getText('txt_885a01a92d5f2c28', fallback: 'Médecin généraliste', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.star_rounded, color: Color(0xFFD7A447), size: 15.0),
                                                      Text(FFLocalizations.of(context).getText('txt_786ceaafaaa0e46b', fallback: '4,9 · 128 avis fictifs', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                      ),
                                                    ].divide(SizedBox(width: 5.0)),
                                                  ),
                                                ].divide(SizedBox(height: 7.0)),
                                              ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(FFLocalizations.of(context).getText('txt_abb6d49c65ce0cd4', fallback: 'Conventionné', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                            Expanded(flex: 1, child:
                                              Text(FFLocalizations.of(context).getText('txt_b7f2ea1a3af80341', fallback: '18 rue de la Paix, 75002 Paris', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 7.0)),
                                        ),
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
                                                Text(FFLocalizations.of(context).getText('txt_3285c631ac379649', fallback: 'Demain à 09:00', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Spacer(flex: 1),
                                            Text(FFLocalizations.of(context).getText('txt_fab4866084dc5e9e', fallback: '30 €', variables: {}),
                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().selectedDoctor = 'Dr Léa Bernard';
                                            safeSetState(() {});
                                            FFAppState().selectedSpecialty = 'Médecin généraliste';
                                            safeSetState(() {});
                                            FFAppState().selectedAddress = '18 rue de la Paix, 75002 Paris';
                                            safeSetState(() {});
                                            FFAppState().selectedPrice = '30 €';
                                            safeSetState(() {});
                                            FFAppState().selectedBio = 'Médecin généraliste depuis 12 ans, je vous accompagne dans votre suivi de santé, avec une attention particulière à la prévention et à l’écoute. Adultes et enfants à partir de 6 ans.';
                                            safeSetState(() {});
                                            FFAppState().selectedExperience = '12 ans';
                                            safeSetState(() {});
                                            FFAppState().selectedRating = '4,9';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorDetailPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_c4069254c82815e7', fallback: 'Consulter le profil', variables: {}),
                                          icon: Icon(Icons.arrow_forward_rounded, size: 24.0),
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
                                      ].divide(SizedBox(height: 18.0)),
                                    ),
                                ),
                                if (functions.doctorMatches('Dr Thomas Martin Cardiologue Paris', 'Cardiologie', FFAppState().searchQuery, FFAppState().specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(22.0),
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
                                            Container(width: 68.0, height: 68.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                              child: Image.asset('assets/images/doctor_martin_ec38a7b666397cc0.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(FFLocalizations.of(context).getText('txt_baf2c17f7833e354', fallback: 'Dr Thomas Martin', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(FFLocalizations.of(context).getText('txt_050937b3faa050f9', fallback: 'Cardiologue', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.star_rounded, color: Color(0xFFD7A447), size: 15.0),
                                                      Text(FFLocalizations.of(context).getText('txt_9eda473729cb8820', fallback: '4,8 · 94 avis fictifs', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                      ),
                                                    ].divide(SizedBox(width: 5.0)),
                                                  ),
                                                ].divide(SizedBox(height: 7.0)),
                                              ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(FFLocalizations.of(context).getText('txt_abb6d49c65ce0cd4', fallback: 'Conventionné', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                            Expanded(flex: 1, child:
                                              Text(FFLocalizations.of(context).getText('txt_ca4df8a4ff05fcb9', fallback: '42 boulevard Haussmann, 75009 Paris', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 7.0)),
                                        ),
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
                                                Text(FFLocalizations.of(context).getText('txt_32b9ee2539e47f45', fallback: 'Jeudi à 10:30', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Spacer(flex: 1),
                                            Text(FFLocalizations.of(context).getText('txt_9bb512e0c6205b42', fallback: '70 €', variables: {}),
                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().selectedDoctor = 'Dr Thomas Martin';
                                            safeSetState(() {});
                                            FFAppState().selectedSpecialty = 'Cardiologue';
                                            safeSetState(() {});
                                            FFAppState().selectedAddress = '42 boulevard Haussmann, 75009 Paris';
                                            safeSetState(() {});
                                            FFAppState().selectedPrice = '70 €';
                                            safeSetState(() {});
                                            FFAppState().selectedBio = 'Spécialiste en cardiologie, je propose des consultations de suivi, des bilans cardiovasculaires et des consultations de prévention. Apportez vos examens récents lors du rendez-vous.';
                                            safeSetState(() {});
                                            FFAppState().selectedExperience = '15 ans';
                                            safeSetState(() {});
                                            FFAppState().selectedRating = '4,8';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorDetailPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_c4069254c82815e7', fallback: 'Consulter le profil', variables: {}),
                                          icon: Icon(Icons.arrow_forward_rounded, size: 24.0),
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
                                      ].divide(SizedBox(height: 18.0)),
                                    ),
                                ),
                                if (functions.doctorMatches('Dr Sarah Moreau Dermatologue Paris', 'Dermatologie', FFAppState().searchQuery, FFAppState().specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(22.0),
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
                                            Container(width: 68.0, height: 68.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                              child: Image.asset('assets/images/doctor_sarah_647eff7260592840.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(FFLocalizations.of(context).getText('txt_5ca6da724d7dd35b', fallback: 'Dr Sarah Moreau', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(FFLocalizations.of(context).getText('txt_d665e64dd18375e9', fallback: 'Dermatologue', variables: {}),
                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.star_rounded, color: Color(0xFFD7A447), size: 15.0),
                                                      Text(FFLocalizations.of(context).getText('txt_878040bb6beaf07c', fallback: '4,9 · 86 avis fictifs', variables: {}),
                                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                      ),
                                                    ].divide(SizedBox(width: 5.0)),
                                                  ),
                                                ].divide(SizedBox(height: 7.0)),
                                              ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(FFLocalizations.of(context).getText('txt_abb6d49c65ce0cd4', fallback: 'Conventionné', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                            Expanded(flex: 1, child:
                                              Text(FFLocalizations.of(context).getText('txt_e5ddfdbd5657d474', fallback: '7 rue Monge, 75005 Paris', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 7.0)),
                                        ),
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
                                                Text(FFLocalizations.of(context).getText('txt_bc379cc5effa68b6', fallback: 'Vendredi à 14:00', variables: {}),
                                                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Spacer(flex: 1),
                                            Text(FFLocalizations.of(context).getText('txt_5e919864ae80a477', fallback: '60 €', variables: {}),
                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().selectedDoctor = 'Dr Sarah Moreau';
                                            safeSetState(() {});
                                            FFAppState().selectedSpecialty = 'Dermatologue';
                                            safeSetState(() {});
                                            FFAppState().selectedAddress = '7 rue Monge, 75005 Paris';
                                            safeSetState(() {});
                                            FFAppState().selectedPrice = '60 €';
                                            safeSetState(() {});
                                            FFAppState().selectedBio = 'Je vous reçois pour le suivi dermatologique, les contrôles de grains de beauté et les affections courantes de la peau. Une consultation adaptée à chaque âge.';
                                            safeSetState(() {});
                                            FFAppState().selectedExperience = '9 ans';
                                            safeSetState(() {});
                                            FFAppState().selectedRating = '4,9';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorDetailPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_c4069254c82815e7', fallback: 'Consulter le profil', variables: {}),
                                          icon: Icon(Icons.arrow_forward_rounded, size: 24.0),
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
                                      ].divide(SizedBox(height: 18.0)),
                                    ),
                                ),
                                if (functions.noDoctors(FFAppState().searchQuery, FFAppState().specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                  ),
                                  padding: EdgeInsets.all(28.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.start,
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
                                            Icon(Icons.search_off_rounded, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Text(FFLocalizations.of(context).getText('txt_067ea2ce43558bbb', fallback: 'Aucun médecin trouvé', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 20.0, fontWeight: FontWeight.w600),
                                        ),
                                        Text(FFLocalizations.of(context).getText('txt_0d44721c5ccb5a53', fallback: 'Essayez un autre nom ou une autre spécialité.', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().searchQuery = '';
                                            safeSetState(() {});
                                            FFAppState().specialtyFilter = 'Tous';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorsPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_2324c906eaa8fddd', fallback: 'Réinitialiser les filtres', variables: {}),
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
                                      ].divide(SizedBox(height: 14.0)),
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
