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

class PatientHelpWidget extends StatefulWidget {
  const PatientHelpWidget({super.key});


  @override
  State<PatientHelpWidget> createState() => _PatientHelpWidgetState();
}

class _PatientHelpWidgetState extends State<PatientHelpWidget> {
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
    Container(
      decoration: BoxDecoration(
        color: Color(0xFFF0F5EF),
        borderRadius: BorderRadius.circular(13.0),
      ),
      padding: EdgeInsets.all(16.0),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Container(
              width: 36.0,
              height: 36.0,
              decoration: BoxDecoration(
                color: Color(0xFFFFFFFF),
                borderRadius: BorderRadius.circular(12.0),
              ),
              alignment: AlignmentDirectional(0.0, 0.0),
              child:
                Icon(Icons.support_agent_rounded, color: Color(0xFF245C49), size: 22.0),
            ),
            Text(FFLocalizations.of(context).getText('txt_3a53e9eb1bbce9f1', fallback: 'À vos côtés,\nà chaque étape.', variables: {}),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 15.0, fontWeight: FontWeight.w600),
            ),
            Text(FFLocalizations.of(context).getText('txt_3e8074d74f684fe5', fallback: 'Une question sur votre espace ?', variables: {}),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
            ),
            FFButtonWidget(
              onPressed: () async {
                await showDialog(
                  context: context,
                  builder: (alertDialogContext) => AlertDialog(
                    title: Text(FFLocalizations.of(context).getText('txt_34bb66981864eaf0', fallback: 'Nous sommes là pour vous', variables: {})),
                    content: Text(FFLocalizations.of(context).getText('txt_93dc6c97ec5183db', fallback: 'Cette application de démonstration ne dispose pas de service client connecté. Pour une urgence médicale en France, appelez le 15 ou le 112.', variables: {})),
                    actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                  ),
                );
              },
              text: FFLocalizations.of(context).getText('txt_a640456cfc838679', fallback: 'Nous contacter', variables: {}),
              icon: Icon(Icons.arrow_outward_rounded, size: 24.0),
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                width: double.infinity,
                height: 44.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: Color(0xFFFFFFFF),
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
                elevation: 0.0,
                borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                borderRadius: BorderRadius.circular(10.0),
              ),
            ),
          ].divide(SizedBox(height: 12.0)),
        ),
    );
  }
}
