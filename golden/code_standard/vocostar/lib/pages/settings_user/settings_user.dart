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
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class SettingsUser extends StatefulWidget {
  const SettingsUser({super.key});


  static String routeName = 'SettingsUser';
  static String routePath = '/settingsUser';

  @override
  State<SettingsUser> createState() => _SettingsUserState();
}

class _SettingsUserState extends State<SettingsUser> {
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
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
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
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0), child:
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  ButtonSettingsLarge(textButton: AppLocalizations.of(context).getText('txt_801dbf3053a1f9e2', fallback: 'Upgrade plan', variables: {}), showLeft: true, textLeft: AppLocalizations.of(context).getText('txt_dbec36be4fdb5ac9', fallback: 'Remaining Credits : ', variables: {}), icon: 'custom:MyFlutterApp:e801:crownn', textRight: (AppState().userCredits).toString()),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(UserLinkAccount.routeName);
                    },
                    child:
                    ButtonSettings(text: AppLocalizations.of(context).getText('txt_321c03399a143242', fallback: 'Create Account', variables: {}), firstIcon: 'input_rounded', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(SettingsLanguage.routeName);
                    },
                    child:
                    ButtonSettings(text: AppLocalizations.of(context).getText('txt_efcf950b3cc4fc3b', fallback: 'Language', variables: {}), firstIcon: 'fas:language:f1ab', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(TermsOfUse.routeName);
                    },
                    child:
                    ButtonSettings(text: AppLocalizations.of(context).getText('txt_cae799b026a32126', fallback: 'Terms of use', variables: {}), firstIcon: 'fas:solidFileAlt:f15c', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(PrivacyPolicy.routeName);
                    },
                    child:
                    ButtonSettings(text: AppLocalizations.of(context).getText('txt_ef4999e4b768721f', fallback: 'Privacy policy', variables: {}), firstIcon: 'privacy_tip_outlined', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(SettingsSupport.routeName);
                    },
                    child:
                    ButtonSettings(text: AppLocalizations.of(context).getText('txt_3736464cf8d6fa08', fallback: 'Support', variables: {}), firstIcon: 'support_agent', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                    Text(AppLocalizations.of(context).getText('txt_7d00063d92ed2821', fallback: 'Delete Account', variables: {}),
                      textAlign: TextAlign.center,
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText),
                    ),
                  ),
                ].divide(SizedBox(height: 10.0)),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
