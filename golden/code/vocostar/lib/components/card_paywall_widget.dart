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

class CardPaywallWidget extends StatefulWidget {
  const CardPaywallWidget({super.key, required this.badge, required this.number, required this.textBadge, required this.title, required this.sub1, required this.selected, required this.credits, required this.sub2, required this.sub3});

  final bool? badge;
  final String? number;
  final String? textBadge;
  final String? title;
  final String? sub1;
  final bool? selected;
  final String? credits;
  final String? sub2;
  final String? sub3;

  @override
  State<CardPaywallWidget> createState() => _CardPaywallWidgetState();
}

class _CardPaywallWidgetState extends State<CardPaywallWidget> {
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
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 90.0,
      decoration: BoxDecoration(
        color: (((widget.selected ?? false) == true) ? Color(0xFFFFF1CB) : FlutterFlowTheme.of(context).secondaryBackground),
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).primaryBackground, width: 2.0)),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
          Row(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Expanded(flex: 1, child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text((widget.title ?? ''),
                      style: FlutterFlowTheme.of(context).titleMedium.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 18.0),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Text((widget.number ?? ''),
                          style: FlutterFlowTheme.of(context).bodySmall.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                        Text((widget.credits ?? ''),
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                      ].divide(SizedBox(width: 4.0)),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Text((widget.sub1 ?? ''),
                          style: FlutterFlowTheme.of(context).bodySmall.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                        Text((widget.sub2 ?? ''),
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                        Text((widget.sub3 ?? ''),
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                      ].divide(SizedBox(width: 4.0)),
                    ),
                  ].divide(SizedBox(height: 3.0)),
                ),
              ),
              Expanded(flex: 1, child:
                Column(
                  mainAxisSize: MainAxisSize.min,
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: <Widget>[
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.end,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Expanded(flex: 1, child:
                          Container(
                            height: 30.0,
                            decoration: BoxDecoration(
                              color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).tertiary : FlutterFlowTheme.of(context).primaryBackground),
                              borderRadius: BorderRadius.circular(10.0),
                            ),
                            alignment: AlignmentDirectional(0.0, 0.0),
                            child:
                              Text((widget.textBadge ?? ''),
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryText), fontSize: 12.0, fontWeight: FontWeight.w600),
                              ),
                          ),
                        ),
                        Stack(
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          children: <Widget>[
                            Container(
                              width: 25.0,
                              height: 25.0,
                              decoration: BoxDecoration(
                                color: (((widget.selected ?? false) == true) ? FlutterFlowTheme.of(context).alternate : FlutterFlowTheme.of(context).primaryBackground),
                                borderRadius: BorderRadius.circular(24.0),
                                border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).primaryBackground, width: 3.0)),
                              ),
                            ),
                            Icon(Icons.check_circle, color: FlutterFlowTheme.of(context).tertiary, size: 25.0),
                          ],
                        ),
                      ].divide(SizedBox(width: 10.0)),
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
