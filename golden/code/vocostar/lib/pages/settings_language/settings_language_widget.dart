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
import '/pages/user_player_media/user_player_media_widget.dart';
import '/pages/onboard01/onboard01_widget.dart';
import '/pages/user_vocals/user_vocals_widget.dart';
import '/pages/user_link_account/user_link_account_widget.dart';
import '/pages/onboard05/onboard05_widget.dart';
import '/pages/privacy_policy/privacy_policy_widget.dart';
import '/pages/user_clone/user_clone_widget.dart';
import '/pages/user_record_audio/user_record_audio_widget.dart';
import '/pages/settings_user/settings_user_widget.dart';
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

class SettingsLanguageWidget extends StatefulWidget {
  const SettingsLanguageWidget({super.key});


  static String routeName = 'SettingsLanguage';
  static String routePath = '/settingsLanguage';

  @override
  State<SettingsLanguageWidget> createState() => _SettingsLanguageWidgetState();
}

class _SettingsLanguageWidgetState extends State<SettingsLanguageWidget> {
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
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 20.0, 10.0, 0.0), child:
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'en');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_4caed5b7a7e5d89b', fallback: 'English', variables: {}), textUp: FFLocalizations.of(context).getText('txt_4caed5b7a7e5d89b', fallback: 'English', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'es');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_3e84f6c8e798ab63', fallback: 'Espanol', variables: {}), textUp: FFLocalizations.of(context).getText('txt_8ecfdf9c54faf2b1', fallback: 'Español', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'fr');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_75a27f43413e02c5', fallback: 'French', variables: {}), textUp: FFLocalizations.of(context).getText('txt_d927ee610628dc33', fallback: 'Français', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'de');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_63e71d20d1eaca93', fallback: 'German', variables: {}), textUp: FFLocalizations.of(context).getText('txt_20f54720bc79dfe3', fallback: 'Deutsch', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'pt');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_cf932840a69dbb7c', fallback: 'Portuguese', variables: {}), textUp: FFLocalizations.of(context).getText('txt_44d76c429c878cc9', fallback: 'Português', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'ko');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_94d61907ee22a8c1', fallback: 'Korean', variables: {}), textUp: FFLocalizations.of(context).getText('txt_83f6e478ddc07548', fallback: '한국인', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'ja');
                    },
                    child:
                    ButtonLanguageWidget(showIcon: false, textDown: FFLocalizations.of(context).getText('txt_6fb266bc89ae9dd4', fallback: 'Japonese', variables: {}), textUp: FFLocalizations.of(context).getText('txt_ee9ee2b5c854ef87', fallback: '日本語', variables: {})),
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
