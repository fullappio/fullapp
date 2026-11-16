import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/home_page/home_page_widget.dart';
import '/pages/mes_rendez_vous_page/mes_rendez_vous_page_widget.dart';
import '/pages/prise_rendez_vous_page/prise_rendez_vous_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class ConfirmationPageWidget extends StatefulWidget {
  const ConfirmationPageWidget({super.key});


  static String routeName = 'ConfirmationPage';
  static String routePath = '/confirmation';

  @override
  State<ConfirmationPageWidget> createState() => _ConfirmationPageWidgetState();
}

class _ConfirmationPageWidgetState extends State<ConfirmationPageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'353': false, '354': true};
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
          automaticallyImplyLeading: false,
          title: Text(FFLocalizations.of(context).getText('txt_63f5b9c451b08734', fallback: 'Confirmation', variables: {}), style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsets.all(24.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Icon(Icons.check_circle, color: FlutterFlowTheme.of(context).success, size: 96.0),
              Text(FFLocalizations.of(context).getText('txt_a92d314acd3eca3c', fallback: 'Rendez-vous confirmé !', variables: {}),
                textAlign: TextAlign.center,
                style: FlutterFlowTheme.of(context).headlineMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Text(FFLocalizations.of(context).getText('txt_57e1a3368fa6b4a6', fallback: 'Votre demande a bien été enregistrée. Vous recevrez un rappel avant votre rendez-vous.', variables: {}),
                textAlign: TextAlign.center,
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              AlignedTooltip(
                content: Padding(padding: const EdgeInsets.all(4.0), child: Text(FFLocalizations.of(context).getText('txt_a2d1dc045ecac767', fallback: 'Tooltip message', variables: {}), style: FlutterFlowTheme.of(context).bodyMedium)),
                triggerMode: TooltipTriggerMode.tap,
                preferredDirection: AxisDirection.down,
                backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
                elevation: 4.0,
                borderRadius: BorderRadius.circular(8.0),
                offset: 4.0,
                tailBaseWidth: 24.0,
                tailLength: 12.0,
                waitDuration: const Duration(milliseconds: 100),
                showDuration: const Duration(milliseconds: 1500),
                child: const SizedBox(),
              ),
              FFButtonWidget(
                onPressed: () async {
                  context.pushNamed(HomePageWidget.routeName);
                },
                text: FFLocalizations.of(context).getText('txt_8499df1552595cc4', fallback: 'Retour à l\'accueil', variables: {}),
                icon: Icon(Icons.home, size: 24.0),
                options: FFButtonOptions(
                  iconPadding: EdgeInsets.all(0.0),
                  width: double.infinity,
                  height: 52.0,
                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  color: FlutterFlowTheme.of(context).primary,
                  textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                  elevation: 0.0,
                  borderRadius: BorderRadius.circular(12.0),
                ),
              ),
              Material(color: Colors.transparent, child:
              SwitchListTile.adaptive(
                value: (_ffValues['353'] as bool? ?? false),
                onChanged: (v) async {
safeSetState(() { _ffValues['353'] = v; });
},
                title: Text(FFLocalizations.of(context).getText('txt_99f110d27e30b289', fallback: 'Title', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                subtitle: Text(FFLocalizations.of(context).getText('txt_0f0202c2780ce439', fallback: 'Subtitle', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                activeThumbColor: FlutterFlowTheme.of(context).primary,
                activeTrackColor: FlutterFlowTheme.of(context).primary,
                inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground,
                inactiveTrackColor: FlutterFlowTheme.of(context).alternate,
                dense: false,
                controlAffinity: ListTileControlAffinity.trailing,
              )),
              Switch.adaptive(value: (_ffValues['354'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _ffValues['354'] = v; });
}, activeColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground),
              Container(width: 220.0, height: 100.0, child:
                custom_widgets.CustomWidget1(width: 220.0, height: 100.0),
              ),
            ].divide(SizedBox(height: 16.0)),
          ),
        ),
        ),
      ),
    );
  }
}
