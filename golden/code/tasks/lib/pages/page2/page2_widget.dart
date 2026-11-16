import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/component1_widget.dart';
import '/pages/tasks_page/tasks_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class Page2Widget extends StatefulWidget {
  const Page2Widget({super.key});


  static String routeName = 'Page2';
  static String routePath = '/page2';

  @override
  State<Page2Widget> createState() => _Page2WidgetState();
}

class _Page2WidgetState extends State<Page2Widget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'131': '', '132': ''};
  final Map<String, FocusNode> _ffFocus = {'131': FocusNode(), '132': FocusNode()};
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
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(24.0, 80.0, 24.0, 24.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('Welcome back',
                style: FlutterFlowTheme.of(context).headlineMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Text('Sign in to continue.',
                style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
              ),
              TextFormField(
                initialValue: (_ffValues['131'] ?? '').toString(),
                focusNode: _ffFocus['131'],
                onChanged: (v) async {
safeSetState(() { _ffValues['131'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Email',
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              TextFormField(
                initialValue: (_ffValues['132'] ?? '').toString(),
                focusNode: _ffFocus['132'],
                onChanged: (v) async {
safeSetState(() { _ffValues['132'] = v; });
},
                obscureText: true,
                decoration: InputDecoration(
                  labelText: 'Password',
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              FFButtonWidget(
                onPressed: () async {
                  ScaffoldMessenger.of(context).hideCurrentSnackBar();
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Signed in'), duration: Duration(milliseconds: 3000)),
                  );
                },
                text: 'Sign In',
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
              Text('Forgot password?',
                textAlign: TextAlign.center,
                style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
              ),
            ].divide(SizedBox(height: 16.0)),
          ),
        ),
        ),
      ),
    );
  }
}
