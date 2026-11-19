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

class SpecialG extends StatefulWidget {
  const SpecialG({super.key});


  @override
  State<SpecialG> createState() => _SpecialGState();
}

class _SpecialGState extends State<SpecialG> {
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
        FullEmbed(kind: 'Live broadcast', url: '', height: 200.0),
        FullAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
        FullChat(hintText: 'Type message here', bubbleColor: AppTheme.of(context).primary, height: 420.0),
        FullChat(ai: true, hintText: 'Ask me anything...', bubbleColor: AppTheme.of(context).primary, height: 420.0),
        ListTile(leading: CircleAvatar(child: Text((AppState().name).toString().characters.take(1).toString())), title: Text(AppState().name, style: AppTheme.of(context).titleMedium), subtitle: Text('See you tomorrow!'), trailing: const Text('12:30'), tileColor: AppTheme.of(context).secondaryBackground),
      ],
    );
  }
}
