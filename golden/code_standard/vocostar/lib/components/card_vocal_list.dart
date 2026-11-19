import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class CardVocalList extends StatefulWidget {
  const CardVocalList({super.key, required this.vocalAuVi, required this.vocalAuAu, required this.vocalType, required this.vocalAuTx, required this.vocalAuUn, required this.vocalID, required this.vocalImage, required this.vocalName});

  final String? vocalAuVi;
  final String? vocalAuAu;
  final String? vocalType;
  final String? vocalAuTx;
  final String? vocalAuUn;
  final String? vocalID;
  final String? vocalImage;
  final String? vocalName;

  @override
  State<CardVocalList> createState() => _CardVocalListState();
}

class _CardVocalListState extends State<CardVocalList> {
  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: 100.0,
      height: 100.0,
      child:
        Stack(
          alignment: AlignmentDirectional(0.0, 0.0),
          children: <Widget>[
            Align(alignment: AlignmentDirectional(0.0, 0.0), child:
              Container(
                decoration: BoxDecoration(
                  color: Colors.transparent,
                  borderRadius: BorderRadius.circular(10.0),
                ),
                alignment: AlignmentDirectional(-1.0, -1.0),
                child:
                  ClipRRect(borderRadius: BorderRadius.circular(10.0), child: Image(image: ((widget.vocalImage ?? '')).startsWith('http') ? NetworkImage((widget.vocalImage ?? '')) : AssetImage((widget.vocalImage ?? '')) as ImageProvider,
                    width: MediaQuery.sizeOf(context).width * 1.00,
                    height: MediaQuery.sizeOf(context).height * 1.00,
                    fit: BoxFit.cover,
                  )),
              ),
            ),
            Align(alignment: AlignmentDirectional(-1.0, 1.0), child:
              Padding(padding: EdgeInsetsDirectional.fromSTEB(7.0, 0.0, 0.0, 3.0), child:
                Text((widget.vocalName ?? ''),
                  style: context.appTextStyles.bodyLarge.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          ],
        ),
    );
  }
}
