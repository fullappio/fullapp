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
    final name = context.select<AppState, String>((s) => s.name);

    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        FullEmbed(kind: 'Live broadcast', url: '', height: 200.0),
        FullAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
        FullChat(hintText: 'Type message here', bubbleColor: context.appColors.primary, height: 420.0),
        FullChat(ai: true, hintText: 'Ask me anything...', bubbleColor: context.appColors.primary, height: 420.0),
        ListTile(leading: CircleAvatar(child: Text((name).toString().characters.take(1).toString())), title: Text(name, style: context.appTextStyles.titleMedium), subtitle: Text('See you tomorrow!'), trailing: const Text('12:30'), tileColor: context.appColors.secondaryBackground),
      ],
    );
  }
}
