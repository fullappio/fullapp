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

class CardTokenWidget extends StatefulWidget {
  const CardTokenWidget({super.key, required this.amount, required this.bonus, required this.hasBonus, required this.isPopular, required this.price});

  final double? amount;
  final double? bonus;
  final bool? hasBonus;
  final bool? isPopular;
  final String? price;

  @override
  State<CardTokenWidget> createState() => _CardTokenWidgetState();
}

class _CardTokenWidgetState extends State<CardTokenWidget> {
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
        color: Colors.transparent,
      ),
      alignment: AlignmentDirectional(0.0, 0.0),
      child:
        Container(
          decoration: BoxDecoration(
            color: FlutterFlowTheme.of(context).secondaryBackground,
            borderRadius: BorderRadius.circular(10.0),
            border: Border.fromBorderSide(BorderSide(color: Colors.transparent, width: 2.0)),
          ),
          padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 7.0, 15.0, 7.0), child:
              Stack(
                alignment: AlignmentDirectional(-1.0, -1.0),
                children: <Widget>[
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text('[function call]',
                                style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 20.0, fontWeight: FontWeight.w600),
                              ),
                            ].divide(SizedBox(height: 4.0)),
                          ),
                          Container(
                            decoration: BoxDecoration(
                              color: Colors.transparent,
                              borderRadius: BorderRadius.circular(9999.0),
                            ),
                            alignment: AlignmentDirectional(0.0, 0.0),
                            child:
                              Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 8.0, 16.0, 8.0), child:
                                Text('BEST VALUE',
                                  style: FlutterFlowTheme.of(context).labelSmall.override(color: FlutterFlowTheme.of(context).primary),
                                ),
                              ),
                          ),
                        ],
                      ),
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text((widget.price ?? ''),
                                style: FlutterFlowTheme.of(context).headlineMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 14.0),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ],
                  ),
                  Icon(Icons.diamond_rounded, color: FlutterFlowTheme.of(context).primary, size: 65.0),
                ],
              ),
            ),
        ),
    );
  }
}
