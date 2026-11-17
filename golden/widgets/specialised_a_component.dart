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

class SpecialCardWidget extends StatefulWidget {
  const SpecialCardWidget({super.key});


  @override
  State<SpecialCardWidget> createState() => _SpecialCardWidgetState();
}

class _SpecialCardWidgetState extends State<SpecialCardWidget> {
  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, FlutterFlowTimerController> _ffTimerControllers = {};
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
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        CircularPercentIndicator(percent: 0.50, radius: 60.0, lineWidth: 12.0, animation: true, animateFromLastPercent: true, center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall), progressColor: FlutterFlowTheme.of(context).primary, backgroundColor: FlutterFlowTheme.of(context).accent4),
        FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _ffTimerControllers['8603'] ??= FlutterFlowTimerController()),
        FFTooltipOnFocus(builder: (tooltipController) =>
        AlignedTooltip(
          controller: tooltipController,
          content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).bodyLarge)),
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
        ),
        ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 4.0, sigmaY: 4.0),
          child:
            const SizedBox(),
        ),
        Transform.rotate(angle: 0.00000,
          child:
            const SizedBox(),
        ),
        AspectRatio(aspectRatio: 1.000,
          child:
            const SizedBox(),
        ),
      ],
    );
  }
}
