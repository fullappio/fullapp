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

class HeaderOnBoardingWidget extends StatefulWidget {
  const HeaderOnBoardingWidget({super.key});


  @override
  State<HeaderOnBoardingWidget> createState() => _HeaderOnBoardingWidgetState();
}

class _HeaderOnBoardingWidgetState extends State<HeaderOnBoardingWidget> {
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
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: 40.0,
          decoration: BoxDecoration(
            color: Colors.transparent,
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                  Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.center,
                        crossAxisAlignment: CrossAxisAlignment.end,
                        children: <Widget>[
                          Container(
                            width: MediaQuery.sizeOf(context).width * 0.90,
                            height: 30.0,
                            decoration: BoxDecoration(
                              color: Colors.transparent,
                            ),
                            alignment: AlignmentDirectional(0.0, 0.0),
                            child:
                              LinearPercentIndicator(percent: 0.50, lineHeight: 12.0, animation: true, animateFromLastPercent: true, progressColor: FlutterFlowTheme.of(context).tertiary, backgroundColor: Color(0xFF747474), barRadius: Radius.circular(6.0), padding: EdgeInsets.zero),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
              ],
            ),
        ),
    );
  }
}
