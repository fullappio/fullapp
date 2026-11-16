import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/home_page/home_page_widget.dart';
import '/pages/confirmation_page/confirmation_page_widget.dart';
import '/pages/prise_rendez_vous_page/prise_rendez_vous_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class MesRendezVousPageWidget extends StatefulWidget {
  const MesRendezVousPageWidget({super.key});


  static String routeName = 'MesRendezVousPage';
  static String routePath = '/mesRendezVous';

  @override
  State<MesRendezVousPageWidget> createState() => _MesRendezVousPageWidgetState();
}

class _MesRendezVousPageWidgetState extends State<MesRendezVousPageWidget> {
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
        backgroundColor: FlutterFlowTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).primary,
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(FFLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}), style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Padding(padding: EdgeInsets.all(16.0), child:
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  Text(FFLocalizations.of(context).getText('txt_bc62a52d12cd0220', fallback: 'À venir', variables: {}),
                    style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: FlutterFlowTheme.of(context).secondaryBackground,
                    elevation: 1.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(FFLocalizations.of(context).getText('txt_b7aa23be5702d605', fallback: 'Consultation — Lun. 10 nov. • 09:30', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                          subtitle: Text(FFLocalizations.of(context).getText('txt_f1a8890a1369db17', fallback: 'Confirmé', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                          trailing: Icon(Icons.event, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                          tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: FlutterFlowTheme.of(context).secondaryBackground,
                    elevation: 1.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(FFLocalizations.of(context).getText('txt_62fdc5360761f62d', fallback: 'Bilan complet — Jeu. 20 nov. • 14:00', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                          subtitle: Text(FFLocalizations.of(context).getText('txt_098a5a8b3f7ab919', fallback: 'En attente de confirmation', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                          trailing: Icon(Icons.event, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                          tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                  Text(FFLocalizations.of(context).getText('txt_be9d49f35ddcc911', fallback: 'Passés', variables: {}),
                    style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: FlutterFlowTheme.of(context).alternate,
                    elevation: 0.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(FFLocalizations.of(context).getText('txt_0eb7f473a02b60af', fallback: 'Consultation — Mar. 14 oct. • 11:00', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                          subtitle: Text(FFLocalizations.of(context).getText('txt_64141b025d76e08c', fallback: 'Terminé', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                          trailing: Icon(Icons.history, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                          tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                ].divide(SizedBox(height: 12.0)),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
              },
              text: FFLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: Color(0xFF574DCF),
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
