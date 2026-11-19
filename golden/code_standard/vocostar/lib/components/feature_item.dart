import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class FeatureItem extends StatefulWidget {
  const FeatureItem({super.key, required this.icon, required this.label});

  final String? icon;
  final String? label;

  @override
  State<FeatureItem> createState() => _FeatureItemState();
}

class _FeatureItemState extends State<FeatureItem> {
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
          width: 32.0,
          height: 32.0,
          decoration: BoxDecoration(
            color: AppTheme.of(context).primary,
            borderRadius: BorderRadius.circular(9999.0),
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Icon(Icons.check_rounded, color: AppTheme.of(context).alternate, size: 18.0),
        ),
        Text((widget.label ?? ''),
          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
        ),
      ].divide(SizedBox(width: 16.0)),
    );
  }
}
