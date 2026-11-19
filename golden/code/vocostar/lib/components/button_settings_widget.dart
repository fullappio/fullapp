import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/services.dart';

class ButtonSettingsWidget extends StatefulWidget {
  const ButtonSettingsWidget({super.key, required this.text, required this.firstIcon, required this.lastIcon});

  final String? text;
  final String? firstIcon;
  final String? lastIcon;

  @override
  State<ButtonSettingsWidget> createState() => _ButtonSettingsWidgetState();
}

class _ButtonSettingsWidgetState extends State<ButtonSettingsWidget> {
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
      width: double.infinity,
      height: 50.0,
      decoration: BoxDecoration(
        color: FlutterFlowTheme.of(context).secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).accent1, width: 1.0)),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsets.all(8.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Padding(padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child:
                Icon((<String, IconData>{'input_rounded': Icons.input_rounded, 'fas:language:f1ab': FontAwesomeIcons.language.data, 'fas:solidFileAlt:f15c': FontAwesomeIcons.solidFileAlt.data, 'privacy_tip_outlined': Icons.privacy_tip_outlined, 'support_agent': Icons.support_agent, 'settings_sharp': Icons.settings_sharp}[(widget.firstIcon ?? '')] ?? Icons.settings_sharp), color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                Text((widget.text ?? ''),
                  style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 14.0, fontWeight: FontWeight.w600),
                ),
              ),
              Expanded(flex: 1, child:
                Align(alignment: AlignmentDirectional(0.9, 0.0), child:
                  Icon((<String, IconData>{'arrow_forward_ios_rounded': Icons.arrow_forward_ios_rounded}[(widget.lastIcon ?? '')] ?? Icons.arrow_forward_ios), color: FlutterFlowTheme.of(context).primaryText, size: 18.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
