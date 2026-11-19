import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class MedicaBrand extends StatefulWidget {
  const MedicaBrand({super.key});


  @override
  State<MedicaBrand> createState() => _MedicaBrandState();
}

class _MedicaBrandState extends State<MedicaBrand> {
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
    Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 36.0,
          height: 36.0,
          decoration: BoxDecoration(
            color: Color(0xFF245C49),
            borderRadius: BorderRadius.circular(11.0),
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Icon(Icons.add_rounded, color: Color(0xFFFFFFFF), size: 25.0),
        ),
        Text(AppLocalizations.of(context).getText('txt_d6112e7f7e9aead7', fallback: 'médica', variables: {}),
          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 28.0, fontWeight: FontWeight.w600),
        ),
      ].divide(SizedBox(width: 10.0)),
    );
  }
}
