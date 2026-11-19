import '/components/product_card.dart';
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

class Shell extends StatefulWidget {
  const Shell({super.key});


  @override
  State<Shell> createState() => _ShellState();
}

class _ShellState extends State<Shell> {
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
        ProductCard(title: 'Product', price: 9.5, count: 1, featured: false, tags: <String>['new'], tint: Color(0xFFFF5722), content: SizedBox(height: 40.0, child: ElevatedButton(
            onPressed: () async {
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.of(context).primary,
              foregroundColor: Color(0xFFFFFFFF),
              elevation: 0.0,
              padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            ),
            child: Text('Button', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
          )), onBuy: null),
        Container(width: 220.0, height: 100.0, child:
          custom_widgets.RatingCard(width: 220.0, height: 100.0, caption: 'Shell', stars: 0, ratio: 0.0, enabled: false, note: null, labels: [],
            onRate: () async {
            },
            onClear: null,
          ),
        ),
      ],
    );
  }
}
