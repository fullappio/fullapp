import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class DemoNotice extends StatefulWidget {
  const DemoNotice({super.key});


  @override
  State<DemoNotice> createState() => _DemoNoticeState();
}

class _DemoNoticeState extends State<DemoNotice> {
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
      decoration: BoxDecoration(
        color: Colors.transparent,
        borderRadius: BorderRadius.circular(16.0),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Icon(Icons.info_outline_rounded, color: Color(0xFF7B8882), size: 15.0),
            Expanded(flex: 1, child:
              Text(AppLocalizations.of(context).getText('txt_e933be8cc62e9e1b', fallback: 'Espace de démonstration · praticiens, documents et rendez-vous fictifs.', variables: {}),
                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
              ),
            ),
          ].divide(SizedBox(width: 8.0)),
        ),
    );
  }
}
