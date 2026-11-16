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
import '/pages/health_record_page/health_record_page_widget.dart';
import '/pages/messages_page/messages_page_widget.dart';
import '/pages/profile_page/profile_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

/// Mes rendez-vous
class AppointmentsPageWidget extends StatefulWidget {
  const AppointmentsPageWidget({super.key});


  static String routeName = 'AppointmentsPage';
  static String routePath = '/rendez-vous';

  @override
  State<AppointmentsPageWidget> createState() => _AppointmentsPageWidgetState();
}

class _AppointmentsPageWidgetState extends State<AppointmentsPageWidget> {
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
                                    Text(FFLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
                                          Text(FFLocalizations.of(context).getText('txt_b8ab7df827a29809', fallback: 'VOTRE AGENDA SANTÉ', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(FFLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(FFLocalizations.of(context).getText('txt_31fa81c6ea01c5a5', fallback: 'Tous vos rendez-vous, au même endroit.', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                        FFButtonWidget(
                                          onPressed: () async {
                                            context.pushNamed(DoctorsPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_7b2bc77ef679636e', fallback: 'Nouveau rendez-vous', variables: {}),
                                          icon: Icon(Icons.add_rounded, size: 24.0),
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
                                    Text(FFLocalizations.of(context).getText('txt_bc62a52d12cd0220', fallback: 'À venir', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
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
                                    Text(FFLocalizations.of(context).getText('txt_79678171a348e6e8', fallback: 'Historique', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                    ),
                                ),
                              ],
                            ),
                            if (FFAppState().hasBooking)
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
                                            Text(FFLocalizations.of(context).getText('txt_050ada9192472bb7', fallback: 'CONFIRMÉ', variables: {}),
                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                            ),
                                        ),
                                        Spacer(flex: 1),
                                        Text(FFLocalizations.of(context).getText('txt_285744f22103f04c', fallback: 'Rendez-vous de démonstration', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                        ),
                                      ].divide(SizedBox(width: 8.0)),
                                    ),
                                    Text(FFLocalizations.of(context).getText('txt_76947afb29ce190d', fallback: '${FFAppState().bookedDate} · ${FFAppState().bookedTime}', variables: {'bookedDate': (FFAppState().bookedDate).toString(), 'bookedTime': (FFAppState().bookedTime).toString()}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 21.0, fontWeight: FontWeight.w600),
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
                                              Text(FFLocalizations.of(context).getText('txt_b759b2461fe2509a', fallback: '${FFAppState().bookedDoctor}', variables: {'bookedDoctor': (FFAppState().bookedDoctor).toString()}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_f1361d778ee68cef', fallback: '${FFAppState().bookedSpecialty}', variables: {'bookedSpecialty': (FFAppState().bookedSpecialty).toString()}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 12.0)),
                                    ),
                                    Text(FFLocalizations.of(context).getText('txt_5d16a178934e38c9', fallback: '${FFAppState().bookedMode} · ${FFAppState().bookedAddress}', variables: {'bookedAddress': (FFAppState().bookedAddress).toString(), 'bookedMode': (FFAppState().bookedMode).toString()}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                    ),
                                    Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                    Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                      children: <Widget>[
                                        FFButtonWidget(
                                          onPressed: () async {
                                            context.pushNamed(BookingPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_e8e037727978d1ff', fallback: 'Modifier le créneau', variables: {}),
                                          icon: Icon(Icons.edit_calendar_outlined, size: 24.0),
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
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().hasBooking = false;
                                            safeSetState(() {});
                                            ScaffoldMessenger.of(context).hideCurrentSnackBar();
                                            ScaffoldMessenger.of(context).showSnackBar(
                                              SnackBar(content: Text(FFLocalizations.of(context).getText('txt_29b6fd25a0d358ef', fallback: 'Rendez-vous annulé sur cet appareil.', variables: {})), duration: Duration(milliseconds: 3000)),
                                            );
                                          },
                                          text: FFLocalizations.of(context).getText('txt_5ee26933a140671a', fallback: 'Annuler', variables: {}),
                                          icon: Icon(Icons.close_rounded, size: 24.0),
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
                                  ].divide(SizedBox(height: 20.0)),
                                ),
                            ),
                            if (FFAppState().defaultAppointment)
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
                                            Text(FFLocalizations.of(context).getText('txt_11947ed204cbb2c0', fallback: 'À VENIR', variables: {}),
                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                            ),
                                        ),
                                        Spacer(flex: 1),
                                        Text(FFLocalizations.of(context).getText('txt_c450e88614eba4b2', fallback: 'Consultation au cabinet', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                      ].divide(SizedBox(width: 8.0)),
                                    ),
                                    Text(FFLocalizations.of(context).getText('txt_47d7456646175a6a', fallback: 'Jeudi 12 novembre 2026 · 14:30', variables: {}),
                                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 21.0, fontWeight: FontWeight.w600),
                                    ),
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(width: 58.0, height: 58.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                          child: Image.asset('assets/images/doctor_martin_ec38a7b666397cc0.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(FFLocalizations.of(context).getText('txt_0aba37148db604d4', fallback: 'Dr Léa Bernard', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(FFLocalizations.of(context).getText('txt_885a01a92d5f2c28', fallback: 'Médecin généraliste', variables: {}),
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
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
                                          Text(FFLocalizations.of(context).getText('txt_b7f2ea1a3af80341', fallback: '18 rue de la Paix, 75002 Paris', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 6.0)),
                                    ),
                                    Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                    Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                      children: <Widget>[
                                        FFButtonWidget(
                                          onPressed: () async {
                                            await showDialog(
                                              context: context,
                                              builder: (alertDialogContext) => AlertDialog(
                                                title: Text(FFLocalizations.of(context).getText('txt_0eb53eee35fcc33f', fallback: 'Avant votre rendez-vous', variables: {})),
                                                content: Text(FFLocalizations.of(context).getText('txt_180a9eed2df0bd15', fallback: 'Pour votre consultation, pensez à votre carte Vitale, une pièce d’identité, vos ordonnances et vos examens récents. Notez les questions à aborder avec votre médecin.', variables: {})),
                                                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                              ),
                                            );
                                          },
                                          text: FFLocalizations.of(context).getText('txt_c3faddd0813b2e7e', fallback: 'Préparer ma consultation', variables: {}),
                                          icon: Icon(Icons.checklist_rounded, size: 24.0),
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
                                            FFAppState().editingAppointment = true;
                                            safeSetState(() {});
                                            context.pushNamed(BookingPageWidget.routeName);
                                          },
                                          text: FFLocalizations.of(context).getText('txt_b4cd851e001359a0', fallback: 'Déplacer', variables: {}),
                                          icon: Icon(Icons.edit_calendar_outlined, size: 24.0),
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
                                        FFButtonWidget(
                                          onPressed: () async {
                                            FFAppState().defaultAppointment = false;
                                            safeSetState(() {});
                                            ScaffoldMessenger.of(context).hideCurrentSnackBar();
                                            ScaffoldMessenger.of(context).showSnackBar(
                                              SnackBar(content: Text(FFLocalizations.of(context).getText('txt_8813f262fc29cd9e', fallback: 'Rendez-vous d’exemple annulé.', variables: {})), duration: Duration(milliseconds: 3000)),
                                            );
                                          },
                                          text: FFLocalizations.of(context).getText('txt_5ee26933a140671a', fallback: 'Annuler', variables: {}),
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
                                      Text(FFLocalizations.of(context).getText('txt_b2c2d95604ad5556', fallback: 'Consultations passées', variables: {}),
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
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
                                          Text(FFLocalizations.of(context).getText('txt_ba0eb7980c6bd702', fallback: 'Bilan annuel · Dr Léa Bernard', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(FFLocalizations.of(context).getText('txt_abac56451035477e', fallback: '22 septembre 2026 · Consultation terminée', variables: {}),
                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                          ),
                                        ].divide(SizedBox(height: 7.0)),
                                      ),
                                    ),
                                    FFButtonWidget(
                                      onPressed: () async {
                                        context.pushNamed(HealthRecordPageWidget.routeName);
                                      },
                                      text: FFLocalizations.of(context).getText('txt_889fce46bd2236e5', fallback: 'Documents', variables: {}),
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
                                  ].divide(SizedBox(width: 15.0)),
                                ),
                            ),
                            PrivacyNoteWidget(),
                            Container(
                              height: 6.0,
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                            ),
                            DemoNoticeWidget(),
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
                                      Text(FFLocalizations.of(context).getText('txt_a062b219ff0c8b6f', fallback: 'RDV', variables: {}),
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
