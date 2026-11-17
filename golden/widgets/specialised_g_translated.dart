import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_g_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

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
  void initState() {
    super.initState();
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<FFAppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: FlutterFlowTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text(FFLocalizations.of(context).getText('txt_8ac5bd1190a37aa4', fallback: 'Page Title', variables: {}), style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            FFEmbed(kind: 'Live broadcast', url: '', height: 200.0),
            FFEmbed(kind: 'Live broadcast', url: '', height: 320.5),
            FFEmbed(kind: 'Live broadcast', url: '', height: (FFAppState().value).toDouble()),
            FFEmbed(kind: 'Live broadcast', url: '', height: double.infinity),
            FlutterFlowAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
            FlutterFlowAdBanner(width: 320.0, height: 90.0, showsTestAd: true),
            FFChat(hintText: 'Type message here', bubbleColor: FlutterFlowTheme.of(context).primary, height: 420.0),
            FFChat(hintText: 'Say hi', bubbleColor: Color(0xFF123456), height: 600.0),
            FFChat(hintText: FFAppState().name, bubbleColor: FFAppState().tint, height: 420.0),
            FFChat(ai: true, hintText: 'Ask me anything...', bubbleColor: FlutterFlowTheme.of(context).primary, height: 420.0),
            FFChat(ai: true, hintText: 'Ask the agent', bubbleColor: Colors.transparent, height: 250.0),
            ListTile(leading: CircleAvatar(child: Text('S')), title: Text(FFLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(FFLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: FlutterFlowTheme.of(context).secondaryBackground),
            ListTile(leading: CircleAvatar(child: Text('É')), title: Text(FFLocalizations.of(context).getText('txt_7d42b57feff24fb4', fallback: 'Élise O\'Neil', variables: {}), style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(FFLocalizations.of(context).getText('txt_3dab774db3ea2793', fallback: 'It\'s \$5, see you', variables: {})), trailing: const Text('12:30'), tileColor: FlutterFlowTheme.of(context).primary),
            ListTile(leading: CircleAvatar(child: Text('')), title: Text('', style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(''), trailing: const Text('12:30'), tileColor: FlutterFlowTheme.of(context).secondaryBackground),
            ListTile(leading: CircleAvatar(child: Text((FFAppState().name).toString().characters.take(1).toString())), title: Text(FFAppState().name, style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text((FFAppState().count).toString()), trailing: const Text('12:30'), tileColor: FFAppState().tint),
            ListTile(leading: CircleAvatar(child: Text('S')), title: Text(FFLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(FFLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: Colors.transparent),
            ListTile(leading: CircleAvatar(child: Text('H')), title: Text(FFLocalizations.of(context).getText('txt_26cb57da078ccf59', fallback: 'Hi ${FFAppState().name}', variables: {'name': (FFAppState().name).toString()}), style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(FFLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: Color(0x80ABCDEF)),
          ],
        ),
        ),
      ),
    );
  }
}
