import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class PrivacyNote extends StatefulWidget {
  const PrivacyNote({super.key});


  @override
  State<PrivacyNote> createState() => _PrivacyNoteState();
}

class _PrivacyNoteState extends State<PrivacyNote> {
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
        Icon(Icons.lock_outline_rounded, color: Color(0xFF7B8882), size: 13.0),
        Text(AppLocalizations.of(context).getText('txt_c903791ce4bc90bf', fallback: 'Votre santé mérite toute notre attention.', variables: {}),
          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
        ),
      ].divide(SizedBox(width: 7.0)),
    );
  }
}
