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

class CardCloneListWidget extends StatefulWidget {
  const CardCloneListWidget({super.key, required this.vocalType, required this.name, required this.job, required this.vocalID, required this.image, required this.progress, required this.createdAt, required this.audio, required this.unaudio});

  final String? vocalType;
  final String? name;
  final bool? job;
  final String? vocalID;
  final String? image;
  final double? progress;
  final DateTime? createdAt;
  final String? audio;
  final String? unaudio;

  @override
  State<CardCloneListWidget> createState() => _CardCloneListWidgetState();
}

class _CardCloneListWidgetState extends State<CardCloneListWidget> {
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
          height: 90.0,
          decoration: BoxDecoration(
            color: FlutterFlowTheme.of(context).primaryBackground,
            borderRadius: BorderRadius.circular(10.0),
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Container(
                  width: 90.0,
                  height: 90.0,
                  decoration: BoxDecoration(
                    color: Colors.transparent,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                  alignment: AlignmentDirectional(0.0, 0.0),
                  child:
                    Stack(
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      children: <Widget>[
                        Container(
                          width: 90.0,
                          height: 90.0,
                          decoration: BoxDecoration(
                            color: FlutterFlowTheme.of(context).secondaryBackground,
                            borderRadius: BorderRadius.circular(10.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Padding(padding: EdgeInsets.all(2.0), child:
                              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                                width: 90.0,
                                height: 90.0,
                                fit: BoxFit.cover,
                              )),
                            ),
                        ),
                        Lottie.network('projects/vocal-transform-z2j7dp/assets/tz2t86q76ja6/voiceanim.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
                      ],
                    ),
                ),
                Expanded(flex: 1, child:
                  [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), child:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Expanded(flex: 1, child:
                            Container(
                              decoration: BoxDecoration(
                                color: FlutterFlowTheme.of(context).secondaryBackground,
                                borderRadius: BorderRadius.circular(10.0),
                                border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).accent1, width: 1.0)),
                              ),
                              alignment: AlignmentDirectional(0.0, 0.0),
                              child:
                                Row(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                  crossAxisAlignment: CrossAxisAlignment.center,
                                  children: <Widget>[
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
                                      Column(
                                        mainAxisSize: MainAxisSize.max,
                                        mainAxisAlignment: MainAxisAlignment.center,
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: <Widget>[
                                          Text((widget.name ?? ''),
                                            style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 15.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(((widget.createdAt ?? DateTime.now())).toString(),
                                            style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 13.0),
                                          ),
                                        ],
                                      ),
                                    ),
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 5.0, 5.0), child:
                                      Icon(Icons.more_vert_outlined, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                                    ),
                                  ],
                                ),
                            ),
                          ),
                        ],
                      ),
                    ),
                    Container(
                      decoration: BoxDecoration(
                        color: FlutterFlowTheme.of(context).secondaryBackground,
                        borderRadius: BorderRadius.circular(10.0),
                      ),
                      padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text('PROCESSING',
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: 16.0, fontWeight: FontWeight.w600),
                              ),
                              LinearPercentIndicator(percent: 0.50, lineHeight: 12.0, animation: true, animateFromLastPercent: true, progressColor: FlutterFlowTheme.of(context).tertiary, backgroundColor: FlutterFlowTheme.of(context).primaryBackground, barRadius: Radius.circular(6.0), padding: EdgeInsets.zero),
                            ],
                          ),
                        ),
                    ),
                  ][true ? 0 : 1],
                ),
              ],
            ),
        ),
    );
  }
}
