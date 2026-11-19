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
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class UserRecordAudioWidget extends StatefulWidget {
  const UserRecordAudioWidget({super.key, this.vocalName, this.vocalType, this.vocalImage, this.vocalID, this.vocalAuTx, this.vocalAuAu, this.vocalAuUn, this.vocalAuVi});
  final String? vocalName;
  final String? vocalType;
  final String? vocalImage;
  final String? vocalID;
  final String? vocalAuTx;
  final String? vocalAuAu;
  final String? vocalAuUn;
  final String? vocalAuVi;


  static String routeName = 'UserRecordAudio';
  static String routePath = '/userRecordAudio';

  @override
  State<UserRecordAudioWidget> createState() => _UserRecordAudioWidgetState();
}

class _UserRecordAudioWidgetState extends State<UserRecordAudioWidget> {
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
  bool isPlayVocal = false;
  bool isSend = false;
  bool view = false;
  int audioCount = 0;
  bool isRecordingAudio = false;
  bool isDeleteAudio = false;
  String audioPath = '';
  bool isAudioReady = false;
  bool audioError = false;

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
        appBar: PreferredSize(preferredSize: Size.fromHeight(1.0), child: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).alternate,
          automaticallyImplyLeading: false,
          title: Text('', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
          toolbarHeight: 1.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderMediaWidget(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: FFLocalizations.of(context).getText('txt_ed4dde8cf0d45559', fallback: 'audio', variables: {}), vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
            Container(
              width: MediaQuery.sizeOf(context).width * 1.00,
              height: 120.0,
              decoration: BoxDecoration(
                color: FlutterFlowTheme.of(context).secondaryBackground,
                borderRadius: BorderRadius.circular(10.0),
                border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).accent1, width: 2.0)),
              ),
              padding: EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Container(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, child:
                  custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: Color(0x00000000), recordingColor: Color(0x00000000), backgroundColor: Color(0x00000000), fontSize: 18.0, iconSize: 45.0, chronoSize: 24.0, isRecordingAudio: false, isDeleteAudio: false,
                    onRecordComplete: null,
                    onAudioAutoStop: null,
                    onAudioError: null,
                  ),
                ),
            ),
            Expanded(flex: 1, child:
              Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.end,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.center,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Flexible(flex: 1, child:
                          Container(
                            height: 100.0,
                            decoration: BoxDecoration(
                              color: Colors.transparent,
                            ),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              [
                                Row(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.start,
                                  crossAxisAlignment: CrossAxisAlignment.center,
                                  children: <Widget>[
                                    Flexible(flex: 1, child:
                                      [
                                        FFButtonWidget(
                                          onPressed: () async {
                                          },
                                          text: FFLocalizations.of(context).getText('txt_8a4ff2bd9c13498c', fallback: 'Record', variables: {}),
                                          icon: Icon(Icons.fiber_manual_record_sharp, size: 24.0),
                                          options: FFButtonOptions(
                                            iconColor: FlutterFlowTheme.of(context).error,
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: MediaQuery.sizeOf(context).width * 1.00,
                                            height: 60.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: FlutterFlowTheme.of(context).primary,
                                            textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).alternate),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                        FFButtonWidget(
                                          onPressed: () async {
                                          },
                                          text: FFLocalizations.of(context).getText('txt_d9ad53251f2330a5', fallback: 'Stop', variables: {}),
                                          icon: Icon(Icons.stop_sharp, size: 26.0),
                                          options: FFButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: MediaQuery.sizeOf(context).width * 1.00,
                                            height: 60.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: FlutterFlowTheme.of(context).primaryText,
                                            textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primaryBackground),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ][0],
                                    ),
                                  ],
                                ),
                                Row(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.spaceAround,
                                  crossAxisAlignment: CrossAxisAlignment.center,
                                  children: <Widget>[
                                    FFButtonWidget(
                                      onPressed: () async {
                                        await Future.delayed(const Duration(milliseconds: 600));
                                      },
                                      text: FFLocalizations.of(context).getText('txt_255857544a9d5ec0', fallback: 'Reset', variables: {}),
                                      icon: Icon(FontAwesomeIcons.redoAlt.data, size: 16.0),
                                      options: FFButtonOptions(
                                        iconColor: FlutterFlowTheme.of(context).secondaryText,
                                        iconPadding: EdgeInsets.all(0.0),
                                        width: 160.0,
                                        height: 60.0,
                                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                        color: FlutterFlowTheme.of(context).secondaryBackground,
                                        textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).secondaryText),
                                        elevation: 0.0,
                                        borderSide: BorderSide(color: FlutterFlowTheme.of(context).secondaryBackground, width: 1.0),
                                        borderRadius: BorderRadius.circular(10.0),
                                      ),
                                    ),
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 0.0, 0.0), child:
                                      FFButtonWidget(
                                        onPressed: () async {
                                        },
                                        text: FFLocalizations.of(context).getText('txt_dc338f6f9a15cfb6', fallback: 'Generate ', variables: {}),
                                        icon: Icon(Icons.auto_awesome_sharp, size: 23.0),
                                        options: FFButtonOptions(
                                          iconColor: FlutterFlowTheme.of(context).alternate,
                                          iconPadding: EdgeInsets.all(0.0),
                                          width: 160.0,
                                          height: 60.0,
                                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                          color: FlutterFlowTheme.of(context).primary,
                                          textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).alternate),
                                          elevation: 0.0,
                                          borderRadius: BorderRadius.circular(10.0),
                                        ),
                                      ),
                                    ),
                                  ],
                                ),
                              ][0],
                          ),
                        ),
                      ],
                    ),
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
