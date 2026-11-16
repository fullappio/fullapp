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

class CardVocalListWidget extends StatefulWidget {
  const CardVocalListWidget({super.key, required this.vocalAuVi, required this.vocalAuAu, required this.vocalType, required this.vocalAuTx, required this.vocalAuUn, required this.vocalID, required this.vocalImage, required this.vocalName});

  final String? vocalAuVi;
  final String? vocalAuAu;
  final String? vocalType;
  final String? vocalAuTx;
  final String? vocalAuUn;
  final String? vocalID;
  final String? vocalImage;
  final String? vocalName;

  @override
  State<CardVocalListWidget> createState() => _CardVocalListWidgetState();
}

class _CardVocalListWidgetState extends State<CardVocalListWidget> {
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
          width: 100.0,
          height: 100.0,
          child:
            Stack(
              alignment: AlignmentDirectional(0.0, 0.0),
              children: <Widget>[
                Container(
                  decoration: BoxDecoration(
                    color: Colors.transparent,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                  alignment: AlignmentDirectional(0.0, 0.0),
                  child:
                    ClipRRect(borderRadius: BorderRadius.circular(24.0), child: Image.network('https://picsum.photos/seed/1/600',
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: MediaQuery.sizeOf(context).height * 1.00,
                      fit: BoxFit.cover,
                    )),
                ),
                Padding(padding: EdgeInsetsDirectional.fromSTEB(7.0, 0.0, 0.0, 3.0), child:
                  Text((widget.voiceName ?? ''),
                    style: FlutterFlowTheme.of(context).bodyLarge.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                  ),
                ),
              ],
            ),
        ),
    );
  }
}
