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

class UserCloneWidget extends StatefulWidget {
  const UserCloneWidget({super.key});


  static String routeName = 'UserClone';
  static String routePath = '/userClone';

  @override
  State<UserCloneWidget> createState() => _UserCloneWidgetState();
}

class _UserCloneWidgetState extends State<UserCloneWidget> {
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
          backgroundColor: FlutterFlowTheme.of(context).alternate,
          automaticallyImplyLeading: false,
          title: Text('', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: true,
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
            Align(alignment: AlignmentDirectional(0.0, -0.5), child:
              HeaderWidget(clean: false, menuVIew: true),
            ),
            Container(
              width: MediaQuery.sizeOf(context).width * 1.00,
              decoration: BoxDecoration(
                color: FlutterFlowTheme.of(context).secondaryBackground,
                borderRadius: BorderRadius.circular(10.0),
                border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).accent1, width: 2.0)),
              ),
              padding: EdgeInsets.all(10.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: EdgeInsets.all(20.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text('Clone Your Voice',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0, fontWeight: FontWeight.w600),
                      ),
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                        Text('For a hyper-realistic AI clone, record clear speech in a quiet environment without background noise.',
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 12.0),
                        ),
                      ),
                    ],
                  ),
                ),
            ),
            Container(
              decoration: BoxDecoration(
                color: FlutterFlowTheme.of(context).primaryBackground,
                borderRadius: BorderRadius.circular(10.0),
                border: Border.fromBorderSide(BorderSide(color: FlutterFlowTheme.of(context).accent1, width: 2.0)),
              ),
              padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 10.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Container(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, child:
                  custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: Color(0x00000000), recordingColor: Color(0x00000000), backgroundColor: Color(0x00000000), fontSize: 18.0, iconSize: 70.0, chronoSize: 24.0, isRecordingAudio: false, isDeleteAudio: false,
                    onRecordComplete: null,
                    onAudioAutoStop: null,
                    onAudioError: null,
                  ),
                ),
            ),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
              [
                FFButtonWidget(
                  onPressed: () async {
                  },
                  text: 'Record',
                  icon: Icon(Icons.fiber_manual_record_rounded, size: 24.0),
                  options: FFButtonOptions(
                    iconColor: FlutterFlowTheme.of(context).error,
                    iconPadding: EdgeInsets.all(0.0),
                    width: MediaQuery.sizeOf(context).width * 1.00,
                    height: 60.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    color: FlutterFlowTheme.of(context).tertiary,
                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).alternate),
                    elevation: 0.0,
                    borderRadius: BorderRadius.circular(8.0),
                  ),
                ),
                [
                  Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Expanded(flex: 1, child:
                        FFButtonWidget(
                          onPressed: () async {
                          },
                          text: 'Stop',
                          icon: Icon(Icons.stop_sharp, size: 24.0),
                          options: FFButtonOptions(
                            iconPadding: EdgeInsets.all(0.0),
                            width: MediaQuery.sizeOf(context).width * 1.00,
                            height: 60.0,
                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                            color: FlutterFlowTheme.of(context).primaryText,
                            textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primaryBackground),
                            elevation: 0.0,
                            borderRadius: BorderRadius.circular(8.0),
                          ),
                        ),
                      ),
                    ],
                  ),
                  Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      FFButtonWidget(
                        onPressed: () async {
                          await Future.delayed(const Duration(milliseconds: 600));
                        },
                        text: 'Reset',
                        options: FFButtonOptions(
                          iconPadding: EdgeInsets.all(0.0),
                          width: MediaQuery.sizeOf(context).width * 0.45,
                          height: 60.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          color: FlutterFlowTheme.of(context).secondaryBackground,
                          textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primaryText),
                          elevation: 0.0,
                          borderRadius: BorderRadius.circular(10.0),
                        ),
                      ),
                      FFButtonWidget(
                        onPressed: () async {
                        },
                        text: 'Clone',
                        icon: Icon(Icons.auto_awesome, size: 24.0),
                        options: FFButtonOptions(
                          iconPadding: EdgeInsets.all(0.0),
                          width: MediaQuery.sizeOf(context).width * 0.45,
                          height: 60.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          color: FlutterFlowTheme.of(context).primary,
                          textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).alternate),
                          elevation: 0.0,
                          borderRadius: BorderRadius.circular(10.0),
                        ),
                      ),
                    ],
                  ),
                ][0],
              ][0],
            ),
            Expanded(flex: 1, child:
              Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    Expanded(flex: 1, child:
                      Container(
                        decoration: BoxDecoration(
                          color: Colors.transparent,
                        ),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                            ListView(
                              padding: EdgeInsets.fromLTRB(0, 0, 0, 120.0),
                              primary: false,
                              shrinkWrap: true,
                              scrollDirection: Axis.vertical,
                              children: <Widget>[
                                CardCloneListWidget(vocalType: '[vocalType]', name: '', job: false, vocalID: '', image: '', progress: 0.0, createdAt: DateTime.now(), audio: '', unaudio: ''),
                              ].divide(SizedBox(height: 10.0)),
                            ),
                          ),
                      ),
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
