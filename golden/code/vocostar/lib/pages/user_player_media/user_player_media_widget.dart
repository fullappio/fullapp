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
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class UserPlayerMediaWidget extends StatefulWidget {
  const UserPlayerMediaWidget({super.key, this.nameV, this.vocalID, this.imageV, this.mediaID, this.imageUrl, this.mediaType, this.mediaIndex});
  final String? nameV;
  final String? vocalID;
  final String? imageV;
  final String? mediaID;
  final String? imageUrl;
  final String? mediaType;
  final int? mediaIndex;


  static String routeName = 'UserPlayerMedia';
  static String routePath = '/userPlayerMedia';

  @override
  State<UserPlayerMediaWidget> createState() => _UserPlayerMediaWidgetState();
}

class _UserPlayerMediaWidgetState extends State<UserPlayerMediaWidget> {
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
  List<dynamic> userListVocal = <dynamic>[];
  int mediaindex = 0;
  bool player = false;
  double progressUpdate = 0.0;
  String timePosition = '';
  String timeTotal = '';
  String currentMediaName = '';
  String currentMediaImage = 'false';
  String currentMedia = '';
  dynamic selectMedia = null;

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
        backgroundColor: Color(0xFF010000),
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: true,
          elevation: 4.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          decoration: BoxDecoration(
            color: Color(0xFF000000),
          ),
          alignment: AlignmentDirectional(-1.0, -1.0),
          child:
            Stack(
              alignment: AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Container(
                  width: MediaQuery.sizeOf(context).width * 1.00,
                  height: MediaQuery.sizeOf(context).height * 1.00,
                  child: Stack(
                    children: [
                      PageView(
                        controller: _ffPageControllers['304'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children:
                          (() {
                            final items304 = (((() { final dynamic v_userListVocal = userListVocal; return (v_userListVocal); })()) as List? ?? const []);
                            return List<Widget>.generate(items304.length, (userVocalIndex) {
                              // ignore: unused_local_variable
                              final userVocal = items304[userVocalIndex];
                              return [
                                Container(
                                  width: MediaQuery.sizeOf(context).width * 1.00,
                                  height: MediaQuery.sizeOf(context).height * 1.00,
                                  child:
                                    Stack(
                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                      children: <Widget>[
                                        Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                                          Container(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                                            custom_widgets.AppMediaPlayer(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, path: '', isVideo: false, image: '', autoPlay: true, looping: true, player: false,
                                              onPlayStateChanged: null,
                                              onProgressUpdate: null,
                                              onPositionUpdate: null,
                                              onTotalUpdate: null,
                                            ),
                                          ),
                                        ),
                                      ],
                                    ),
                                ),
                              ].first;
                            });
                          })(),
                      ),
                    ],
                  ),
                ),
                Container(
                  width: MediaQuery.sizeOf(context).width * 1.00,
                  height: 60.0,
                  decoration: BoxDecoration(
                    color: Colors.transparent,
                  ),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    HeaderWidget(clean: false, menuVIew: false),
                ),
                FFAnimatedWidget(id: '331', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                  Padding(padding: EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 20.0, 0.0), child:
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.end,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: <Widget>[
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Text(FFLocalizations.of(context).getText('txt_ef49aec68fd1dc66', fallback: 'Name', variables: {}),
                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 20.0, fontWeight: FontWeight.w600),
                                  ),
                                ],
                              ),
                              Container(
                                height: 80.0,
                                child:
                                  Stack(
                                    alignment: AlignmentDirectional(0.0, 1.0),
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Container(width: 70.0, height: 70.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                          child: Image.network('https://picsum.photos/seed/1/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                                        ),
                                      ),
                                      Container(
                                        width: 20.0,
                                        height: 20.0,
                                        decoration: BoxDecoration(
                                          color: Color(0xFF000000),
                                          borderRadius: BorderRadius.circular(20.0),
                                        ),
                                      ),
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                                        Icon(FontAwesomeIcons.plusCircle.data, color: FlutterFlowTheme.of(context).primary, size: 24.0),
                                      ),
                                    ],
                                  ),
                              ),
                            ],
                          ),
                        ),
                        Row(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.center,
                          crossAxisAlignment: CrossAxisAlignment.center,
                          children: <Widget>[
                            Expanded(flex: 1, child:
                              Container(
                                height: 5.0,
                                decoration: BoxDecoration(
                                  color: Colors.transparent,
                                ),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Container(width: MediaQuery.sizeOf(context).width * 1.00, height: 5.0, child:
                                    custom_widgets.AppBarProgress(width: MediaQuery.sizeOf(context).width * 1.00, height: 5.0, progressColor: Color(0x00000000), backgroundColor: Color(0x00000000), value: 0.0),
                                  ),
                              ),
                            ),
                          ],
                        ),
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 5.0, 0.0, 0.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Text(FFLocalizations.of(context).getText('txt_c1611c0558728a2a', fallback: 'Position', variables: {}),
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                              ),
                              Text(FFLocalizations.of(context).getText('txt_7e904338f58cb482', fallback: '[timeTotal]', variables: {}),
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                              ),
                            ],
                          ),
                        ),
                        Row(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.center,
                          crossAxisAlignment: CrossAxisAlignment.center,
                          children: <Widget>[
                            Icon(Icons.delete, color: Color(0xFFFFFFFF), size: 26.0),
                            Icon(Icons.skip_previous_rounded, color: Color(0xFFFFFFFF), size: 40.0),
                            [
                              FlutterFlowIconButton(
                                borderRadius: 50.0,
                                buttonSize: 60.0,
                                fillColor: Color(0xFFFFFFFF),
                                icon: Icon(Icons.stop_sharp, color: FlutterFlowTheme.of(context).alternate, size: 40.0),
                                onPressed: () async {
                                },
                              ),
                              FlutterFlowIconButton(
                                borderRadius: 50.0,
                                buttonSize: 60.0,
                                fillColor: Color(0xFFFFFFFF),
                                icon: Icon(Icons.play_arrow, color: FlutterFlowTheme.of(context).alternate, size: 40.0),
                                onPressed: () async {
                                },
                              ),
                            ][0],
                            Icon(Icons.skip_next_rounded, color: Color(0xFFFFFFFF), size: 40.0),
                            Icon(Icons.share, color: Color(0xFFFFFFFF), size: 26.0),
                          ].divide(SizedBox(width: 40.0)),
                        ),
                      ].addToEnd(SizedBox(height: 20.0)),
                    ),
                  ),
                ),
              ],
            ),
        ),
        ),
      ),
    );
  }
}
