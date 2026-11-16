import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/component1_widget.dart';
import '/pages/page2/page2_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class TasksPageWidget extends StatefulWidget {
  const TasksPageWidget({super.key});


  static String routeName = 'TasksPage';
  static String routePath = '/tasksPage';

  @override
  State<TasksPageWidget> createState() => _TasksPageWidgetState();
}

class _TasksPageWidgetState extends State<TasksPageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'119': false, '120': false, '121': false, '1641': '', '1639': ''};
  final Map<String, FocusNode> _ffFocus = {'1639': FocusNode()};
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
      await actions.customAction1(context);
      await actions.customAction1(context);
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
          title: Text('My Tasks', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsets.all(16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('${FFAppState().doneCount} done today',
                style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Material(color: Colors.transparent, child:
              CheckboxListTile(
                value: (_ffValues['119'] as bool? ?? false),
                onChanged: (v) async {
safeSetState(() { _ffValues['119'] = v; });
},
                title: Text('Buy groceries', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                subtitle: Text('Today', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                activeColor: FlutterFlowTheme.of(context).primary,
                checkColor: FlutterFlowTheme.of(context).info,
                side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),
                checkboxShape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)),
                visualDensity: VisualDensity.compact,
                dense: false,
                controlAffinity: ListTileControlAffinity.trailing,
              )),
              if (responsiveVisibility(context: context, phone: false, tablet: true, tabletLandscape: true, desktop: false))
              Material(color: Colors.transparent, child:
              CheckboxListTile(
                value: (_ffValues['120'] as bool? ?? false),
                onChanged: (v) async {
safeSetState(() { _ffValues['120'] = v; });
},
                title: Text('Call the plumber', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                subtitle: Text('Tomorrow', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                activeColor: FlutterFlowTheme.of(context).primary,
                checkColor: FlutterFlowTheme.of(context).info,
                side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),
                checkboxShape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)),
                visualDensity: VisualDensity.compact,
                dense: false,
                controlAffinity: ListTileControlAffinity.trailing,
              )),
              Material(color: Colors.transparent, child:
              CheckboxListTile(
                value: (_ffValues['121'] as bool? ?? false),
                onChanged: (v) async {
safeSetState(() { _ffValues['121'] = v; });
},
                title: Text('Plan weekend', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                subtitle: Text('Friday', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                activeColor: FlutterFlowTheme.of(context).primary,
                checkColor: FlutterFlowTheme.of(context).info,
                side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),
                checkboxShape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)),
                visualDensity: VisualDensity.compact,
                dense: false,
                controlAffinity: ListTileControlAffinity.trailing,
              )),
              FFButtonWidget(
                onPressed: () async {
                  context.pushNamed(TasksPageWidget.routeName);
                  FFAppState().doneCount = 0;
                  safeSetState(() {});
                },
                text: 'Mark one done',
                options: FFButtonOptions(
                  iconPadding: EdgeInsets.all(0.0),
                  width: double.infinity,
                  height: 48.0,
                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  color: FlutterFlowTheme.of(context).primary,
                  textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                  elevation: 0.0,
                  borderRadius: BorderRadius.circular(12.0),
                ),
              ),
              FlutterFlowDropDown<String>(
                options: ['Option 1', 'Option 2', 'Option 3'],
                onChanged: (val) async {
safeSetState(() { _ffValues['1641'] = val; });
},
                width: 200.0,
                hintText: 'Please select...',
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                borderColor: FlutterFlowTheme.of(context).alternate,
                borderRadius: 8.0,
                elevation: 2.0,
                borderWidth: 0.0,
                margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Text('Hello World',
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                ],
              ),
              TextFormField(
                initialValue: (_ffValues['1639'] ?? '').toString(),
                focusNode: _ffFocus['1639'],
                onChanged: (v) async {
safeSetState(() { _ffValues['1639'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Label here...',
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: FlutterFlowTheme.of(context).secondaryBackground,
                ),
              ),
            ].divide(SizedBox(height: 8.0)),
          ),
        ),
        ),
      ),
    );
  }
}
