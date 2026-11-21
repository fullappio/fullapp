import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/components/button_settings.dart';
import '/components/button_settings_large.dart';
import '/components/header_widget.dart';
import '/pages/settings_language/settings_language.dart';
import '/pages/user_link_account/user_link_account.dart';
import '/pages/privacy_policy/privacy_policy.dart';
import '/pages/index/index.dart';
import '/pages/terms_of_use/terms_of_use.dart';
import '/pages/settings_support/settings_support.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';

class SettingsUser extends StatefulWidget {
  const SettingsUser({super.key});


  static String routeName = 'SettingsUser';
  static String routePath = '/settingsUser';

  @override
  State<SettingsUser> createState() => _SettingsUserState();
}

class _SettingsUserState extends State<SettingsUser> {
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
            HeaderWidget(menuVIew: false, clean: false),
            _DeleteAccountListView(),
          ],
        ),
        ),
      ),
    );
  }
}

class _DeleteAccountListView extends StatelessWidget {
  const _DeleteAccountListView();

  @override
  Widget build(BuildContext context) {
    final userPremium = context.select<AppState, bool>((s) => s.userPremium);
    final userCredits = context.select<AppState, int>((s) => s.userCredits);

    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0), child:
      ListView(
        padding: EdgeInsets.zero,
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        primary: true,
        children: <Widget>[
          if ((() { final dynamic vUserPremium = userPremium; return (((vUserPremium).toString() == (false).toString())); })())
          InkWell(
            onTap: () async {
              // Navigate To (disabled)
            },
            child:
            ButtonSettingsLarge(textLeft: AppLocalizations.of(context)!.remainingCredits, textRight: (userCredits).toString(), textButton: AppLocalizations.of(context)!.upgradePlan, icon: 'custom:MyFlutterApp:e801:crownn', showLeft: true),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(UserLinkAccount.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            },
            child:
            ButtonSettings(firstIcon: 'input_rounded', text: AppLocalizations.of(context)!.createAccount, lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(SettingsLanguage.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            },
            child:
            ButtonSettings(firstIcon: 'fas:language:f1ab', text: AppLocalizations.of(context)!.language2, lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(TermsOfUse.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            },
            child:
            ButtonSettings(firstIcon: 'fas:solidFileAlt:f15c', text: AppLocalizations.of(context)!.termsOfUse, lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(PrivacyPolicy.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            },
            child:
            ButtonSettings(firstIcon: 'privacy_tip_outlined', text: AppLocalizations.of(context)!.privacyPolicy2, lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(SettingsSupport.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            },
            child:
            ButtonSettings(firstIcon: 'support_agent', text: AppLocalizations.of(context)!.support, lastIcon: 'arrow_forward_ios_rounded'),
          ),
          const _DeleteAccountText(),
        ].divide(const SizedBox(height: 10.0)),
      ),
    );
  }
}

class _DeleteAccountText extends StatelessWidget {
  const _DeleteAccountText();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        var confirmDialogResponse = await showDialog<bool>(
          context: context,
          builder: (alertDialogContext) => AlertDialog(
            title: Text(AppLocalizations.of(context)!.tyString11),
            content: Text(AppLocalizations.of(context)!.tyString),
            actions: [
              TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text(AppLocalizations.of(context)!.tyString5)),
              TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text(AppLocalizations.of(context)!.tyString4)),
            ],
          ),
        ) ?? false;
        if (confirmDialogResponse == true) {
          await actions.userCleanManager(variableServices.authToken, 'user', variableServices.authUserId);
          // ignore: unused_local_variable
          final apiResult = await AuthLogoutCall.call(bearerAuth: variableServices.authToken);
          if (!context.mounted) return;
          context.goNamed(Index.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
        }
      },
      child:
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
        Text(AppLocalizations.of(context)!.deleteAccount,
          textAlign: TextAlign.center,
          style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText),
        ),
      ),
    );
  }
}
