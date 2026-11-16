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

class ButtonLanguageWidget extends StatefulWidget {
  const ButtonLanguageWidget({super.key, required this.showIcon, required this.textDown, required this.textUp});

  final bool? showIcon;
  final String? textDown;
  final String? textUp;

  @override
  State<ButtonLanguageWidget> createState() => _ButtonLanguageWidgetState();
}

class _ButtonLanguageWidgetState extends State<ButtonLanguageWidget> {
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
        color: Color(0x00000000),
      ),
      alignment: AlignmentDirectional(0.0, 0.0),
      child:
        Container(
          width: double.infinity,
          height: 65.0,
          decoration: BoxDecoration(
            color: FlutterFlowTheme.of(context).secondaryBackground,
            borderRadius: BorderRadius.circular(10.0),
            border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).accent1, width: 1.0)),
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Padding(padding: EdgeInsets.all(8.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                        Text((widget.textUp ?? ''),
                          style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 16.0),
                        ),
                      ),
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                        Text((widget.textDown ?? ''),
                          style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 16.0),
                        ),
                      ),
                    ],
                  ),
                  Expanded(flex: 1, child:
                    Icon(Icons.check_sharp, color: FlutterFlowTheme.of(context).primaryText, size: 18.0),
                  ),
                ],
              ),
            ),
        ),
    );
  }
}
