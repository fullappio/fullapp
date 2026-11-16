import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/flutter_flow/flutter_flow_focusable_action_detector.dart';
import '/flutter_flow/flutter_flow_styled_border.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'9101': true, '9102': true, '9103': true, '9104': false, '9105': true, '9106': true, '9107': true, '9108': false, '9109': true, '9110': true, '9111': true, '9112': false, '9113': true, '9114': true};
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
          title: Text('Page Title', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            Checkbox(value: (_ffValues['9101'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _ffValues['9101'] = v; });
if (v == true) {
  ScaffoldMessenger.of(context).hideCurrentSnackBar();
  ScaffoldMessenger.of(context).showSnackBar(
    SnackBar(content: Text('On'), duration: Duration(milliseconds: 4000)),
  );
}
if (v == false) {
  context.safePop();
}
}, activeColor: FlutterFlowTheme.of(context).primary, checkColor: FlutterFlowTheme.of(context).info, side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)), visualDensity: VisualDensity.compact, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
            Checkbox(value: (_ffValues['9102'] as bool? ?? true), onChanged: (FFAppState().flag) ? null : (v) async {
safeSetState(() { _ffValues['9102'] = v; });
}, activeColor: Color(0xFFFF5722), fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? FlutterFlowTheme.of(context).alternate : states.contains(WidgetState.selected) ? Color(0xFFFF5722) : null), checkColor: Color(0x80112233), side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).secondary), shape: const CircleBorder(), visualDensity: VisualDensity.standard, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
            Checkbox(value: FFAppState().flag, onChanged: (v) async {
safeSetState(() { _ffValues['9103'] = v; });
}, activeColor: FFAppState().tint, fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? FlutterFlowTheme.of(context).secondaryText : states.contains(WidgetState.selected) ? FFAppState().tint : null), checkColor: FFAppState().tint, side: BorderSide(width: 2, color: FFAppState().tint), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((FFAppState().value).toDouble())), visualDensity: VisualDensity.compact, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
            Checkbox(value: (_ffValues['9104'] as bool? ?? false), onChanged: (v) async {
safeSetState(() { _ffValues['9104'] = v; });
context.safePop();
}, activeColor: FlutterFlowTheme.of(context).primary, checkColor: FlutterFlowTheme.of(context).info, side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)), visualDensity: VisualDensity.compact, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
            Switch.adaptive(value: (_ffValues['9105'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _ffValues['9105'] = v; });
if (v == true) {
  ScaffoldMessenger.of(context).hideCurrentSnackBar();
  ScaffoldMessenger.of(context).showSnackBar(
    SnackBar(content: Text('On'), duration: Duration(milliseconds: 4000)),
  );
}
if (v == false) {
  ScaffoldMessenger.of(context).hideCurrentSnackBar();
  ScaffoldMessenger.of(context).showSnackBar(
    SnackBar(content: Text('Off'), duration: Duration(milliseconds: 2000)),
  );
}
}, activeColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground),
            Switch(value: (_ffValues['9106'] as bool? ?? true), onChanged: (FFAppState().flag) ? null : (v) async {
safeSetState(() { _ffValues['9106'] = v; });
}, thumbColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).alternate : Color(0xFF445566)) : (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).primary : null)), trackColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).secondaryText : null) : (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).primary : FlutterFlowTheme.of(context).alternate))),
            Switch.adaptive(value: FFAppState().flag, onChanged: (v) async {
safeSetState(() { _ffValues['9107'] = v; });
}, activeColor: FFAppState().tint, activeTrackColor: FFAppState().tint, inactiveTrackColor: FFAppState().tint, inactiveThumbColor: FFAppState().tint),
            Switch.adaptive(value: (_ffValues['9108'] as bool? ?? false), onChanged: (v) async {
safeSetState(() { _ffValues['9108'] = v; });
}, activeColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground),
            Material(color: Colors.transparent, child:
            CheckboxListTile(
              value: (_ffValues['9109'] as bool? ?? true),
              onChanged: (v) async {
safeSetState(() { _ffValues['9109'] = v; });
if (v == true) {
  context.safePop();
}
},
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              activeColor: FlutterFlowTheme.of(context).primary,
              checkColor: FlutterFlowTheme.of(context).info,
              side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),
              checkboxShape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)),
              visualDensity: VisualDensity.compact,
              dense: false,
              controlAffinity: ListTileControlAffinity.trailing,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(8.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(8.0), bottomRight: Radius.circular(8.0))),
            )),
            Material(color: Colors.transparent, child:
            CheckboxListTile(
              value: (_ffValues['9110'] as bool? ?? true),
              onChanged: (FFAppState().flag) ? null : (v) async {
safeSetState(() { _ffValues['9110'] = v; });
},
              title: Text('It\'s done', style: FlutterFlowTheme.of(context).headlineSmall.override(color: Color(0xFFFF5722), fontSize: 22.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis),
              activeColor: FlutterFlowTheme.of(context).primary,
              checkColor: FlutterFlowTheme.of(context).info,
              side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),
              checkboxShape: const CircleBorder(),
              visualDensity: VisualDensity.standard,
              fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? FlutterFlowTheme.of(context).alternate : states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).primary : null),
              dense: true,
              controlAffinity: ListTileControlAffinity.leading,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular((FFAppState().value).toDouble()), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(0.0))),
            )),
            Material(color: Colors.transparent, child:
            CheckboxListTile(
              value: FFAppState().flag,
              onChanged: (v) async {
safeSetState(() { _ffValues['9111'] = v; });
},
              title: Text(FFAppState().name, style: FlutterFlowTheme.of(context).titleLarge.override(fontSize: FFAppState().value, color: FFAppState().tint, color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text(FFAppState().name, style: FlutterFlowTheme.of(context).labelMedium.override(lineHeight: FFAppState().value, letterSpacing: FFAppState().value, color: FlutterFlowTheme.of(context).secondaryText, fontSize: 12.0)),
              tileColor: FFAppState().tint,
              activeColor: FFAppState().tint,
              checkColor: FFAppState().tint,
              side: BorderSide(width: 2, color: FFAppState().tint),
              checkboxShape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)),
              visualDensity: VisualDensity.compact,
              dense: false,
              controlAffinity: ListTileControlAffinity.trailing,
              contentPadding: EdgeInsetsDirectional.fromSTEB(16.0, 4.0, 8.0, 2.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(8.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(8.0), bottomRight: Radius.circular(8.0))),
            )),
            Material(color: Colors.transparent, child:
            SwitchListTile.adaptive(
              value: (_ffValues['9112'] as bool? ?? false),
              onChanged: (v) async {
safeSetState(() { _ffValues['9112'] = v; });
if (v == false) {
  context.safePop();
}
},
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              activeThumbColor: FlutterFlowTheme.of(context).alternate,
              activeTrackColor: FlutterFlowTheme.of(context).primary,
              dense: false,
              controlAffinity: ListTileControlAffinity.trailing,
            )),
            Material(color: Colors.transparent, child:
            SwitchListTile(
              value: (_ffValues['9113'] as bool? ?? true),
              onChanged: (FFAppState().flag) ? null : (v) async {
safeSetState(() { _ffValues['9113'] = v; });
},
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text(FFAppState().name, style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              thumbColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).alternate : null) : (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).accent1)), trackColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? null : Color(0xFF445566)) : (states.contains(WidgetState.selected) ? FlutterFlowTheme.of(context).primary : Color(0x80112233))),
              dense: false,
              controlAffinity: ListTileControlAffinity.leading,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),
            )),
            Material(color: Colors.transparent, child:
            SwitchListTile.adaptive(
              value: (_ffValues['9114'] as bool? ?? true),
              onChanged: (v) async {
safeSetState(() { _ffValues['9114'] = v; });
},
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(lineHeight: FFAppState().value, letterSpacing: FFAppState().value, color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(fontSize: FFAppState().value, color: FFAppState().tint, color: FlutterFlowTheme.of(context).secondaryText)),
              tileColor: FFAppState().tint,
              activeThumbColor: FlutterFlowTheme.of(context).alternate,
              activeTrackColor: FFAppState().tint,
              inactiveThumbColor: FFAppState().tint,
              inactiveTrackColor: FFAppState().tint,
              dense: false,
              controlAffinity: ListTileControlAffinity.trailing,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(0.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular((FFAppState().value).toDouble()))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}
