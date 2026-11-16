import '/components/empty_badge_widget.dart';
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

class ProductCardWidget extends StatefulWidget {
  const ProductCardWidget({super.key, required this.title, required this.price, required this.count, required this.featured, required this.tags, required this.tint, required this.content, this.onBuy});

  final String? title;
  final double? price;
  final int? count;
  final bool? featured;
  final List<String>? tags;
  final Color? tint;
  final Widget? content;
  final Future Function()? onBuy;

  @override
  State<ProductCardWidget> createState() => _ProductCardWidgetState();
}

class _ProductCardWidgetState extends State<ProductCardWidget> {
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
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text('Card',
          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
        ),
        widget.content ?? const SizedBox.shrink(),
        widget.oldFooter ?? const SizedBox.shrink(),
        EmptyBadgeWidget(),
      ],
    );
  }
}
