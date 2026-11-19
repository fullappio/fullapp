import '/core/app_theme.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_chat.dart';

class ChatRoom extends StatelessWidget {
  const ChatRoom({super.key});


  static String routeName = 'ChatRoom';
  static String routePath = '/chatRoom';

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            FullChat(hintText: 'Type message here', bubbleColor: context.appColors.primary, height: 420.0),
          ],
        ),
        ),
      ),
    );
  }
}
