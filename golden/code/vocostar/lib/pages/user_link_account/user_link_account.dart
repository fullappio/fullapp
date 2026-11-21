import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/custom_code/actions/index.dart' as actions;
import '/components/header_widget.dart';
import '/pages/user_vocals/user_vocals.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import '/core/navigation.dart';
import '/core/widgets/full_button.dart';

class UserLinkAccount extends StatefulWidget {
  const UserLinkAccount({super.key});


  static String routeName = 'UserLinkAccount';
  static String routePath = '/userLinkAccount';

  @override
  State<UserLinkAccount> createState() => _UserLinkAccountState();
}

class _UserLinkAccountState extends State<UserLinkAccount> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
  }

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
          backgroundColor: context.appColors.alternate,
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: true,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        SingleChildScrollView(
          child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                const HeaderWidget(menuVIew: false, clean: false),
                Align(alignment: const AlignmentDirectional(0.0, -1.0), child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 30.0, 0.0, 70.0), child:
                    Text(AppLocalizations.of(context)!.createAnAccount,
                      style: context.appTextStyles.displaySmall.override(color: context.appColors.primaryText, fontSize: 32.0),
                    ),
                  ),
                ),
                const _ContinueWithAppleContainer(),
              ],
            ),
        ),
        ),
      ),
    );
  }
}

class _ContinueWithAppleContainer extends StatelessWidget {
  const _ContinueWithAppleContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      constraints: const BoxConstraints(maxWidth: 560.0),
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
      ),
      padding: const EdgeInsets.all(10.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        const _ContinueWithAppleColumn(),
    );
  }
}

class _ContinueWithAppleColumn extends StatelessWidget {
  const _ContinueWithAppleColumn();

  @override
  Widget build(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
      Padding(padding: const EdgeInsets.all(24.0), child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
              SizedBox(width: double.infinity, height: 60.0, child: FullButton(
                onPressed: () async {
                  logFirebaseEvent('Button_ON_TAP');
                  logFirebaseEvent('Button_custom_action');
                  await actions.signlinkWithApple('link', variableServices.authToken);
                  logFirebaseEvent('Button_navigate_to');
                  if (!context.mounted) return;
                  context.goNamed(UserVocals.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.primary,
                  foregroundColor: context.appColors.alternate,
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: context.appColors.primary, width: 1.0)),
                ),
                icon: Icon(FontAwesomeIcons.apple.data, size: 24.0),
                loadingColor: context.appColors.alternate,
                child: Text(AppLocalizations.of(context)!.continueWithApple, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
              )),
            ),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
              SizedBox(width: double.infinity, height: 60.0, child: FullButton(
                onPressed: () async {
                  logFirebaseEvent('Button_ON_TAP');
                  logFirebaseEvent('Button_custom_action');
                  await actions.signlinkWithGoogle('link', variableServices.authToken);
                  logFirebaseEvent('Button_navigate_to');
                  if (!context.mounted) return;
                  context.goNamed(UserVocals.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.primary,
                  foregroundColor: context.appColors.alternate,
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: context.appColors.primary, width: 1.0)),
                ),
                icon: Icon(FontAwesomeIcons.google.data, size: 24.0),
                loadingColor: context.appColors.alternate,
                child: Text(AppLocalizations.of(context)!.continueWithGoogle, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
              )),
            ),
          ],
        ),
      ),
    );
  }
}
