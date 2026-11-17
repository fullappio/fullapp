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

class SpecialBWidget extends StatefulWidget {
  const SpecialBWidget({super.key});


  @override
  State<SpecialBWidget> createState() => _SpecialBWidgetState();
}

class _SpecialBWidgetState extends State<SpecialBWidget> {
  final Map<String, dynamic> _ffValues = {'98020': '', '98021': ''};
  final Map<String, FocusNode> _ffFocus = {'98020': FocusNode(), '98021': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, GlobalKey<FormState>> _ffFormKeys = {};
  final Map<String, FFSwipeableStackController> _ffSwipeableStackControllers = {};
  final Map<String, FlipCardController> _ffFlipCardControllers = {};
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
        Form(
          key: _ffFormKeys['9802'] ??= GlobalKey<FormState>(),
          autovalidateMode: AutovalidateMode.disabled,
          child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              TextFormField(
                initialValue: (_ffValues['98020'] ?? '').toString(),
                focusNode: _ffFocus['98020'],
                onChanged: (v) async {
safeSetState(() { _ffValues['98020'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Name',
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              TextFormField(
                initialValue: (_ffValues['98021'] ?? '').toString(),
                focusNode: _ffFocus['98021'],
                onChanged: (v) async {
safeSetState(() { _ffValues['98021'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Email',
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              FFButtonWidget(
                onPressed: () async {
                },
                text: 'Submit',
                options: FFButtonOptions(
                  iconPadding: EdgeInsets.all(0.0),
                  width: double.infinity,
                  height: 40.0,
                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  color: FlutterFlowTheme.of(context).primary,
                  textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                  elevation: 0.0,
                  borderRadius: BorderRadius.circular(8.0),
                ),
              ),
            ].divide(SizedBox(height: 12.0)),
          ),
        ),
        MouseRegion(cursor: SystemMouseCursors.help, opaque: false,
          child:
            [
              Text('Hover',
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
            ][0],
        ),
        Builder(builder: (context) {
          final draggableChild =
            Text('Card',
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            );
          return Draggable<double>(data: 1.00,
            feedback: Material(color: Colors.transparent, child: draggableChild),
            child: draggableChild,
          );
        }),
        [
          Container(),
          Container(),
        ][FFAppState().ready ? 0 : 1],
        DragTarget<Object>(
          onAcceptWithDetails: (details) {},
          builder: (context, candidates, rejected) =>
            Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: FlutterFlowTheme.of(context).primary), borderRadius: BorderRadius.circular(12.0))),
        ),
        Expanded(flex: 1, child:
          FFSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _ffSwipeableStackControllers['9807'] ??= FFSwipeableStackController(), children:
            [
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: FlutterFlowTheme.of(context).secondaryBackground,
                elevation: 4.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                child:
                  ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/71/600',
                    width: double.infinity,
                    height: double.infinity,
                    fit: BoxFit.cover,
                  )),
              ),
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: FlutterFlowTheme.of(context).secondaryBackground,
                elevation: 4.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                child:
                  ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/73/600',
                    width: double.infinity,
                    height: double.infinity,
                    fit: BoxFit.cover,
                  )),
              ),
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: FlutterFlowTheme.of(context).secondaryBackground,
                elevation: 4.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                child:
                  ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/75/600',
                    width: double.infinity,
                    height: double.infinity,
                    fit: BoxFit.cover,
                  )),
              ),
            ],
          ),
        ),
        SizedBox(
          width: 100.0,
          height: 100.0,
          child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _ffFlipCardControllers['9808'] ??= FlipCardController(),
            front:
              [
                Container(
                  width: double.infinity,
                  height: double.infinity,
                  decoration: BoxDecoration(
                    color: FlutterFlowTheme.of(context).primary,
                    borderRadius: BorderRadius.circular(8.0),
                  ),
                  alignment: AlignmentDirectional(0.0, 0.0),
                  child:
                    Text('Front',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                    ),
                ),
              ][0],
            back:
              [
                Container(
                  width: double.infinity,
                  height: double.infinity,
                  decoration: BoxDecoration(
                    color: FlutterFlowTheme.of(context).secondary,
                    borderRadius: BorderRadius.circular(8.0),
                  ),
                  alignment: AlignmentDirectional(0.0, 0.0),
                  child:
                    Text('Back',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                    ),
                ),
              ][0],
          ),
        ),
      ],
    );
  }
}
