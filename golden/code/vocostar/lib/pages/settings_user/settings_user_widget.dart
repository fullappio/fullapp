import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/header_media_widget.dart';
import '/components/button_settings_widget.dart';
import '/components/info_library_widget.dart';
import '/components/card_vocal_media_widget.dart';
import '/components/feature_item_widget.dart';
import '/components/paycreditv1_widget.dart';
import '/components/card_hot_replay_widget.dart';
import '/components/card_paywall_widget.dart';
import '/components/button_settings_large_widget.dart';
import '/components/card_token_widget.dart';
import '/components/card_media_list_widget.dart';
import '/components/card_vocal_list_widget.dart';
import '/components/button_language_widget.dart';
import '/components/card_clone_list_widget.dart';
import '/components/header_on_boarding_widget.dart';
import '/components/header_widget.dart';
import '/components/menu_bottom_widget.dart';
import '/pages/settings_language/settings_language_widget.dart';
import '/pages/user_player_media/user_player_media_widget.dart';
import '/pages/onboard01/onboard01_widget.dart';
import '/pages/user_vocals/user_vocals_widget.dart';
import '/pages/user_link_account/user_link_account_widget.dart';
import '/pages/onboard05/onboard05_widget.dart';
import '/pages/privacy_policy/privacy_policy_widget.dart';
import '/pages/user_clone/user_clone_widget.dart';
import '/pages/user_record_audio/user_record_audio_widget.dart';
import '/pages/user_record_text/user_record_text_widget.dart';
import '/pages/user_record_video/user_record_video_widget.dart';
import '/pages/index/index_widget.dart';
import '/pages/onboard02/onboard02_widget.dart';
import '/pages/terms_of_use/terms_of_use_widget.dart';
import '/pages/settings_ticket/settings_ticket_widget.dart';
import '/pages/user_library/user_library_widget.dart';
import '/pages/settings_support/settings_support_widget.dart';
import '/pages/onboard00/onboard00_widget.dart';
import '/pages/onboard03/onboard03_widget.dart';
import '/pages/user_sign_account/user_sign_account_widget.dart';
import '/pages/user_upload/user_upload_widget.dart';
import '/pages/onboard04/onboard04_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class SettingsUserWidget extends StatefulWidget {
  const SettingsUserWidget({super.key});


  static String routeName = 'SettingsUser';
  static String routePath = '/settingsUser';

  @override
  State<SettingsUserWidget> createState() => _SettingsUserWidgetState();
}

class _SettingsUserWidgetState extends State<SettingsUserWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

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
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                  ButtonSettingsLargeWidget(textButton: FFLocalizations.of(context).getText('txt_801dbf3053a1f9e2', fallback: 'Upgrade plan', variables: {}), showLeft: true, textLeft: FFLocalizations.of(context).getText('txt_dbec36be4fdb5ac9', fallback: 'Remaining Credits : ', variables: {}), icon: 'custom:MyFlutterApp:e801:crownn', textRight: (FFAppState().userCredits).toString()),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(UserLinkAccountWidget.routeName);
                    },
                    child:
                    ButtonSettingsWidget(text: FFLocalizations.of(context).getText('txt_321c03399a143242', fallback: 'Create Account', variables: {}), firstIcon: 'input_rounded', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(SettingsLanguageWidget.routeName);
                    },
                    child:
                    ButtonSettingsWidget(text: FFLocalizations.of(context).getText('txt_efcf950b3cc4fc3b', fallback: 'Language', variables: {}), firstIcon: 'fas:language:f1ab', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(TermsOfUseWidget.routeName);
                    },
                    child:
                    ButtonSettingsWidget(text: FFLocalizations.of(context).getText('txt_cae799b026a32126', fallback: 'Terms of use', variables: {}), firstIcon: 'fas:solidFileAlt:f15c', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(PrivacyPolicyWidget.routeName);
                    },
                    child:
                    ButtonSettingsWidget(text: FFLocalizations.of(context).getText('txt_ef4999e4b768721f', fallback: 'Privacy policy', variables: {}), firstIcon: 'privacy_tip_outlined', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(SettingsSupportWidget.routeName);
                    },
                    child:
                    ButtonSettingsWidget(text: FFLocalizations.of(context).getText('txt_3736464cf8d6fa08', fallback: 'Support', variables: {}), firstIcon: 'support_agent', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                  Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                    Text(FFLocalizations.of(context).getText('txt_7d00063d92ed2821', fallback: 'Delete Account', variables: {}),
                      textAlign: TextAlign.center,
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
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
