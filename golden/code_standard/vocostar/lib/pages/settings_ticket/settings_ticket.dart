import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class SettingsTicket extends StatefulWidget {
  const SettingsTicket({super.key});


  static String routeName = 'SettingsTicket';
  static String routePath = '/settingsTicket';

  @override
  State<SettingsTicket> createState() => _SettingsTicketState();
}

class _SettingsTicketState extends State<SettingsTicket> {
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
  String messageText = '';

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
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).secondaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderWidget(clean: false, menuVIew: false),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Expanded(flex: 1, child:
                    Container(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                      custom_widgets.SupportChatWidget(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, welcomeMessage: 'Hello! How can we help you today?', inputHintText: 'Type your message...', agentTypingText: 'Support is typing...', onlineText: 'Online', resolveText: 'Resolve', todayText: 'Today', yesterdayText: 'Yesterday', galleryText: 'Photo library', cameraText: 'Camera'),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
