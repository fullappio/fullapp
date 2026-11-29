import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/pages/login_page/login_page.dart';
import '/pages/sign_up_page/sign_up_page.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class HomePage extends StatelessWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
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
            Text('Signed in',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            Text(currentUserEmail,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            Text(currentUserUid,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            const _LogOutButton(),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                context.pushNamed(SignUpPage.routeName);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Save my account', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}

class _LogOutButton extends StatelessWidget {
  const _LogOutButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        await authManager.signOut();
        if (!context.mounted) return;
        context.goNamed(LoginPage.routeName);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Log Out', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}
