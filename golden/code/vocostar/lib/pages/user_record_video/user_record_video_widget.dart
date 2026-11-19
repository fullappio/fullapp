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
import '/pages/user_record_text/user_record_text_widget.dart';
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

class UserRecordVideoWidget extends StatefulWidget {
  const UserRecordVideoWidget({super.key, this.vocalName, this.vocalAuVi, this.vocalImage, this.vocalType, this.vocalID, this.vocalAuUn, this.vocalAuAu, this.vocalAuTx});
  final String? vocalName;
  final String? vocalAuVi;
  final String? vocalImage;
  final String? vocalType;
  final String? vocalID;
  final String? vocalAuUn;
  final String? vocalAuAu;
  final String? vocalAuTx;


  static String routeName = 'UserRecordVideo';
  static String routePath = '/userRecordVideo';

  @override
  State<UserRecordVideoWidget> createState() => _UserRecordVideoWidgetState();
}

class _UserRecordVideoWidgetState extends State<UserRecordVideoWidget> {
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
  int videoCount = 0;
  bool isRecordingVideo = false;
  bool isSwitchCamera = false;
  bool isDeleteVideo = false;
  String videoPath = '';
  bool isVideoReady = false;
  bool videoError = false;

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
        backgroundColor: Color(0xFF000000),
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).alternate,
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text('', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: true,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          child:
            Stack(
              alignment: AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Align(alignment: AlignmentDirectional(0.0, -1.0), child:
                  Container(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                    custom_widgets.CameraRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, maxWidth: 1.0, maxHeight: 1.0, isRecordingVideo: false, isSwitchCamera: false, isDeleteVideo: false, timerBottomPadding: 100.0, timerFontSize: 16.0, timerColor: Color(0x00000000),
                      onRecordComplete: null,
                      onVideoAutoStop: null,
                      onVideoError: null,
                    ),
                  ),
                ),
                HeaderMediaWidget(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: FFLocalizations.of(context).getText('txt_c36a8b51a75fc34c', fallback: 'video', variables: {}), vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.end,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 20.0), child:
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.center,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Flexible(flex: 1, child:
                            Container(
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                [
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.end,
                                    children: <Widget>[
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
                                                icon: Icon(Icons.stop, size: 24.0),
                                                options: FFButtonOptions(
                                                  iconPadding: EdgeInsets.all(0.0),
                                                  width: MediaQuery.sizeOf(context).width * 1.00,
                                                  height: 60.0,
                                                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                  color: FlutterFlowTheme.of(context).secondaryBackground,
                                                  textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primaryText),
                                                  elevation: 0.0,
                                                  borderRadius: BorderRadius.circular(10.0),
                                                ),
                                              ),
                                            ][0],
                                          ),
                                          Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
                                            FlutterFlowIconButton(
                                              borderColor: FlutterFlowTheme.of(context).secondaryBackground,
                                              borderWidth: 1.0,
                                              borderRadius: 10.0,
                                              buttonSize: 60.0,
                                              fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                                              icon: Icon(Icons.flip_camera_android_rounded, color: FlutterFlowTheme.of(context).primaryText, size: 30.0),
                                              onPressed: () async {
                                                await Future.delayed(const Duration(milliseconds: 500));
                                              },
                                            ),
                                          ),
                                        ],
                                      ),
                                    ],
                                  ),
                                  Row(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.center,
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
                                          borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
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
                    ),
                  ],
                ),
              ],
            ),
        ),
        ),
      ),
    );
  }
}
