import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/button_settings.dart';
import '/components/button_settings_large.dart';
import '/components/header_widget.dart';
import '/pages/settings_language/settings_language.dart';
import '/pages/user_link_account/user_link_account.dart';
import '/pages/privacy_policy/privacy_policy.dart';
import '/pages/terms_of_use/terms_of_use.dart';
import '/pages/settings_support/settings_support.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

class SettingsUser extends StatelessWidget {
  const SettingsUser({super.key});


  static String routeName = 'SettingsUser';
  static String routePath = '/settingsUser';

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
    final userCredits = context.select<AppState, int>((s) => s.userCredits);

    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0), child:
      ListView(
        padding: EdgeInsets.zero,
        primary: false,
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        children: <Widget>[
          ButtonSettingsLarge(textButton: AppLocalizations.of(context)!.upgradePlan, showLeft: true, textLeft: AppLocalizations.of(context)!.remainingCredits, icon: 'custom:MyFlutterApp:e801:crownn', textRight: (userCredits).toString()),
          InkWell(
            onTap: () async {
              context.pushNamed(UserLinkAccount.routeName);
            },
            child:
            ButtonSettings(text: AppLocalizations.of(context)!.createAccount, firstIcon: 'input_rounded', lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(SettingsLanguage.routeName);
            },
            child:
            ButtonSettings(text: AppLocalizations.of(context)!.language2, firstIcon: 'fas:language:f1ab', lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(TermsOfUse.routeName);
            },
            child:
            ButtonSettings(text: AppLocalizations.of(context)!.termsOfUse, firstIcon: 'fas:solidFileAlt:f15c', lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(PrivacyPolicy.routeName);
            },
            child:
            ButtonSettings(text: AppLocalizations.of(context)!.privacyPolicy2, firstIcon: 'privacy_tip_outlined', lastIcon: 'arrow_forward_ios_rounded'),
          ),
          InkWell(
            onTap: () async {
              context.pushNamed(SettingsSupport.routeName);
            },
            child:
            ButtonSettings(text: AppLocalizations.of(context)!.support, firstIcon: 'support_agent', lastIcon: 'arrow_forward_ios_rounded'),
          ),
          Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
            Text(AppLocalizations.of(context)!.deleteAccount,
              textAlign: TextAlign.center,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText),
            ),
          ),
        ].divide(const SizedBox(height: 10.0)),
      ),
    );
  }
}
