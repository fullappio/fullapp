import '/core/app_theme.dart';
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_web_view.dart';

class PrivacyPolicy extends StatelessWidget {
  const PrivacyPolicy({super.key});


  static String routeName = 'PrivacyPolicy';
  static String routePath = '/privacyPolicy';

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: const SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderWidget(clean: false, menuVIew: false),
            Expanded(flex: 1, child:
              SingleChildScrollView(
                child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
                    ],
                  ),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
