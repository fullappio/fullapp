import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_g.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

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
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    final value = context.select<AppState, double>((s) => s.value);
    final name = context.select<AppState, String>((s) => s.name);
    final tint = context.select<AppState, Color>((s) => s.tint);
    final count = context.select<AppState, int>((s) => s.count);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text(AppLocalizations.of(context).getText('txt_8ac5bd1190a37aa4', fallback: 'Page Title', variables: {}), style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            FullEmbed(kind: 'Live broadcast', url: '', height: 200.0),
            FullEmbed(kind: 'Live broadcast', url: '', height: 320.5),
            FullEmbed(kind: 'Live broadcast', url: '', height: (value).toDouble()),
            FullEmbed(kind: 'Live broadcast', url: '', height: double.infinity),
            FullAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
            FullAdBanner(width: 320.0, height: 90.0, showsTestAd: true),
            FullChat(hintText: 'Type message here', bubbleColor: context.appColors.primary, height: 420.0),
            FullChat(hintText: 'Say hi', bubbleColor: Color(0xFF123456), height: 600.0),
            FullChat(hintText: name, bubbleColor: tint, height: 420.0),
            FullChat(ai: true, hintText: 'Ask me anything...', bubbleColor: context.appColors.primary, height: 420.0),
            FullChat(ai: true, hintText: 'Ask the agent', bubbleColor: Colors.transparent, height: 250.0),
            ListTile(leading: CircleAvatar(child: Text('S')), title: Text(AppLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: context.appTextStyles.titleMedium), subtitle: Text(AppLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: context.appColors.secondaryBackground),
            ListTile(leading: CircleAvatar(child: Text('É')), title: Text(AppLocalizations.of(context).getText('txt_7d42b57feff24fb4', fallback: 'Élise O\'Neil', variables: {}), style: context.appTextStyles.titleMedium), subtitle: Text(AppLocalizations.of(context).getText('txt_3dab774db3ea2793', fallback: 'It\'s \$5, see you', variables: {})), trailing: const Text('12:30'), tileColor: context.appColors.primary),
            ListTile(leading: CircleAvatar(child: Text('')), title: Text('', style: context.appTextStyles.titleMedium), subtitle: Text(''), trailing: const Text('12:30'), tileColor: context.appColors.secondaryBackground),
            ListTile(leading: CircleAvatar(child: Text((name).toString().characters.take(1).toString())), title: Text(name, style: context.appTextStyles.titleMedium), subtitle: Text((count).toString()), trailing: const Text('12:30'), tileColor: tint),
            ListTile(leading: CircleAvatar(child: Text('S')), title: Text(AppLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: context.appTextStyles.titleMedium), subtitle: Text(AppLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: Colors.transparent),
            ListTile(leading: CircleAvatar(child: Text('H')), title: Text(AppLocalizations.of(context).getText('txt_26cb57da078ccf59', fallback: 'Hi $name', variables: {'name': (name).toString()}), style: context.appTextStyles.titleMedium), subtitle: Text(AppLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: Color(0x80ABCDEF)),
          ],
        ),
        ),
      ),
    );
  }
}
