import '/components/empty_badge.dart';
import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class ProductCard extends StatefulWidget {
  const ProductCard({super.key, required this.title, required this.price, required this.count, required this.featured, required this.tags, required this.tint, required this.content, this.onBuy});

  final String? title;
  final double? price;
  final int? count;
  final bool? featured;
  final List<String>? tags;
  final Color? tint;
  final Widget? content;
  final Future Function()? onBuy;

  @override
  State<ProductCard> createState() => _ProductCardState();
}

class _ProductCardState extends State<ProductCard> {
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() { super.initState(); variableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text('Card',
          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
        ),
        widget.content ?? const SizedBox.shrink(),
        const SizedBox.shrink(),
        EmptyBadge(),
      ],
    );
  }
}
