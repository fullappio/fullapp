import '/core/app_theme.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

class SettingsTicket extends StatefulWidget {
  const SettingsTicket({super.key});


  static String routeName = 'SettingsTicket';
  static String routePath = '/settingsTicket';

  @override
  State<SettingsTicket> createState() => _SettingsTicketState();
}

class _SettingsTicketState extends State<SettingsTicket> {
  String messageText = '';

  @override
  void initState() {
    super.initState();
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      await actions.supportInit();
      await actions.supportFetchMessages();
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.secondaryBackground,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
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
            const HeaderWidget(clean: false, menuVIew: false),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Expanded(flex: 1, child:
                    SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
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
