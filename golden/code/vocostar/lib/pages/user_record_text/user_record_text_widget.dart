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
import '/pages/settings_user/settings_user_widget.dart';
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

class UserRecordTextWidget extends StatefulWidget {
  const UserRecordTextWidget({super.key, this.vocalName, this.vocalAuVi, this.vocalImage, this.vocalType, this.vocalID, this.vocalAuAu, this.vocalAuTx, this.vocalAuUn});
  final String? vocalName;
  final String? vocalAuVi;
  final String? vocalImage;
  final String? vocalType;
  final String? vocalID;
  final String? vocalAuAu;
  final String? vocalAuTx;
  final String? vocalAuUn;


  static String routeName = 'UserRecordText';
  static String routePath = '/userRecordText';

  @override
  State<UserRecordTextWidget> createState() => _UserRecordTextWidgetState();
}

class _UserRecordTextWidgetState extends State<UserRecordTextWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'469': ''};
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
  bool isPlayVocal = false;
  bool isSend = false;
  bool view = false;
  String text = '';
  int textCredits = 0;
  int textCount = 0;
  int textLength = 0;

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
          elevation: 2.0,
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
            HeaderMediaWidget(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: FFLocalizations.of(context).getText('txt_fa04f4ef1995407e', fallback: 'text', variables: {}), vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
            Container(
              width: MediaQuery.sizeOf(context).width * 0.95,
              height: 120.0,
              decoration: BoxDecoration(
                color: FlutterFlowTheme.of(context).primaryBackground,
                borderRadius: BorderRadius.circular(10.0),
              ),
              padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                  Container(width: 100.0, height: 100.0, child:
                    custom_widgets.TextArea(width: 100.0, height: 100.0, minLines: 7, maxLines: 8, maxLength: null, initialValue: 'Enter the text to transform into speech', fontSize: 14.0, fontColor: null, fillColor: null, borderColor: null, borderWidth: 2.0, borderRadius: 10.0,
                      onChange: null,
                      onCountChange: null,
                    ),
                  ),
                ),
            ),
            Expanded(flex: 1, child:
              Align(alignment: AlignmentDirectional(0.0, -1.0), child:
                Container(
                  width: MediaQuery.sizeOf(context).width * 0.95,
                  height: 50.0,
                  decoration: BoxDecoration(
                    color: FlutterFlowTheme.of(context).secondaryBackground,
                  ),
                  padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    FlutterFlowDropDown<String>(
                      options: ['ar', 'zh', 'da', 'nl', 'en', 'fi', 'fr', 'de', 'el', 'he', 'hi', 'it', 'ja', 'ko', 'ms', 'no', 'pl', 'pt', 'ru', 'es', 'sw', 'sv', 'tr'],
                      onChanged: (val) async {
safeSetState(() { _ffValues['469'] = val; });
},
                      hintText: FFLocalizations.of(context).getText('txt_d8bb09f23d25d567', fallback: 'language...', variables: {}),
                      fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                      borderColor: FlutterFlowTheme.of(context).accent1,
                      borderRadius: 10.0,
                      elevation: 2.0,
                      borderWidth: 0.0,
                      margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                      optionLabels: [FFLocalizations.of(context).getText('txt_b884fa76bfc55429', fallback: 'Arabic', variables: {}), FFLocalizations.of(context).getText('txt_0e44968489e076a8', fallback: 'Chinese', variables: {}), FFLocalizations.of(context).getText('txt_d9c21e5f60d6bdd8', fallback: 'Danish', variables: {}), FFLocalizations.of(context).getText('txt_95d56e58f816d211', fallback: 'Dutch', variables: {}), FFLocalizations.of(context).getText('txt_4caed5b7a7e5d89b', fallback: 'English', variables: {}), FFLocalizations.of(context).getText('txt_c98b103772de63f4', fallback: 'Finnish', variables: {}), FFLocalizations.of(context).getText('txt_75a27f43413e02c5', fallback: 'French', variables: {}), FFLocalizations.of(context).getText('txt_63e71d20d1eaca93', fallback: 'German', variables: {}), FFLocalizations.of(context).getText('txt_cf00d48fd5953a03', fallback: 'Greek', variables: {}), FFLocalizations.of(context).getText('txt_6b61f8abf89586be', fallback: 'Hebrew', variables: {}), FFLocalizations.of(context).getText('txt_b6b268120592dc53', fallback: 'Hindi', variables: {}), FFLocalizations.of(context).getText('txt_d48cc52117f4d68b', fallback: 'Italian', variables: {}), FFLocalizations.of(context).getText('txt_dd35b688281b6dea', fallback: 'Japanese', variables: {}), FFLocalizations.of(context).getText('txt_94d61907ee22a8c1', fallback: 'Korean', variables: {}), FFLocalizations.of(context).getText('txt_c7eb080b96e244df', fallback: 'Malay', variables: {}), FFLocalizations.of(context).getText('txt_e0a782a8be8e018b', fallback: 'Norwegian', variables: {}), FFLocalizations.of(context).getText('txt_03f49e598ffb11cc', fallback: 'Polish', variables: {}), FFLocalizations.of(context).getText('txt_cf932840a69dbb7c', fallback: 'Portuguese', variables: {}), FFLocalizations.of(context).getText('txt_a30c12014e955946', fallback: 'Russian', variables: {}), FFLocalizations.of(context).getText('txt_f1868dc19e3917bb', fallback: 'Spanish', variables: {}), FFLocalizations.of(context).getText('txt_be90de083557ef3e', fallback: 'Swahili', variables: {}), FFLocalizations.of(context).getText('txt_ae185e6af80ec81e', fallback: 'Swedish', variables: {}), FFLocalizations.of(context).getText('txt_9d2d00982edafabb', fallback: 'Turkish', variables: {})],
                      textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                ),
              ),
            ),
            Container(
              decoration: BoxDecoration(
                color: Colors.transparent,
              ),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 20.0), child:
                  FFButtonWidget(
                    onPressed: () async {
                    },
                    text: FFLocalizations.of(context).getText('txt_45cb501abd43ba52', fallback: 'Generate', variables: {}),
                    icon: Icon(Icons.auto_awesome, size: 23.0),
                    options: FFButtonOptions(
                      iconColor: FlutterFlowTheme.of(context).alternate,
                      iconPadding: EdgeInsets.all(0.0),
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: 60.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      color: FlutterFlowTheme.of(context).primary,
                      textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).alternate),
                      elevation: 0.0,
                      borderRadius: BorderRadius.circular(8.0),
                    ),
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
