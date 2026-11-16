import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class PatientIdentityWidget extends StatefulWidget {
  const PatientIdentityWidget({super.key});


  @override
  State<PatientIdentityWidget> createState() => _PatientIdentityWidgetState();
}

class _PatientIdentityWidgetState extends State<PatientIdentityWidget> {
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
  void initState() { super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 38.0,
          height: 38.0,
          decoration: BoxDecoration(
            color: Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(22.0),
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Text(FFLocalizations.of(context).getText('txt_090f3207b5a6b762', fallback: 'CD', variables: {}),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
            ),
        ),
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(FFLocalizations.of(context).getText('txt_ebb5b16c3f2c8201', fallback: '${FFAppState().patientName}', variables: {'patientName': (FFAppState().patientName).toString()}),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 13.0, fontWeight: FontWeight.w600),
            ),
            Text(FFLocalizations.of(context).getText('txt_9470975a2210931b', fallback: 'Espace patient', variables: {}),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
            ),
          ].divide(SizedBox(height: 3.0)),
        ),
        Icon(Icons.keyboard_arrow_down_rounded, color: Color(0xFF7B8882), size: 18.0),
      ].divide(SizedBox(width: 10.0)),
    );
  }
}
