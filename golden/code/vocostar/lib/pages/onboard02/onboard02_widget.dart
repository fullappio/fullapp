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
import '/pages/user_record_video/user_record_video_widget.dart';
import '/pages/index/index_widget.dart';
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

/// Questions
class Onboard02Widget extends StatefulWidget {
  const Onboard02Widget({super.key});


  static String routeName = 'Onboard02';
  static String routePath = '/onboard02';

  @override
  State<Onboard02Widget> createState() => _Onboard02WidgetState();
}

class _Onboard02WidgetState extends State<Onboard02Widget> {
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
  List<String> selected = <String>[];
  int numselected = 0;
  int numtotal = 0;
  List<String> answer = <String>[];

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
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFF000000)),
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
            HeaderOnBoardingWidget(),
            Expanded(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 1.00,
                height: MediaQuery.sizeOf(context).height * 1.00,
                child: Stack(
                  children: [
                    PageView(
                      controller: _ffPageControllers['539'] ??= PageController(initialPage: 0),
                      scrollDirection: Axis.horizontal,
                      children:
                        (() {
                          final items539 = ((FFAppState().appQuestions) as List? ?? const []);
                          return List<Widget>.generate(items539.length, (appQuestionIndex) {
                            final appQuestion = items539[appQuestionIndex];
                            return [
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Align(alignment: AlignmentDirectional(-1.0, 0.0), child:
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 50.0), child:
                                      Text((appQuestion['question'])?.toString() ?? '',
                                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 24.0, fontWeight: FontWeight.w600),
                                      ),
                                    ),
                                  ),
                                  Expanded(flex: 1, child:
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                                      ListView(
                                        padding: EdgeInsets.zero,
                                        primary: false,
                                        shrinkWrap: true,
                                        scrollDirection: Axis.vertical,
                                        children: (() {
                                          final items525 = (((() { final dynamic v_appReponse = FFAppState().appReponse; final dynamic v_item_PageView_dbwljbn6 = (appQuestion)?.toString() ?? ''; return (((v_appReponse) as List? ?? const []).where((e) => (((((v_item_PageView_dbwljbn6 as dynamic)?['name']).toString() == ((e as dynamic)?['question_name']).toString())).toString() == 'true')).toList()); })()) as List? ?? const []);
                                          return List<Widget>.generate(items525.length, (reponseIndex) {
                                            final reponse = items525[reponseIndex];
                                            return [
                                              Container(
                                                width: MediaQuery.sizeOf(context).width * 1.00,
                                                decoration: BoxDecoration(
                                                  color: FlutterFlowTheme.of(context).secondaryBackground,
                                                  borderRadius: BorderRadius.circular(10.0),
                                                ),
                                                alignment: AlignmentDirectional(-1.0, -1.0),
                                                child:
                                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 15.0, 0.0, 15.0), child:
                                                    Row(
                                                      mainAxisSize: MainAxisSize.max,
                                                      mainAxisAlignment: MainAxisAlignment.start,
                                                      crossAxisAlignment: CrossAxisAlignment.center,
                                                      children: <Widget>[
                                                        Container(
                                                          width: 26.0,
                                                          height: 26.0,
                                                          decoration: BoxDecoration(
                                                            color: Colors.transparent,
                                                          ),
                                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                                          child:
                                                            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((reponse['img'])?.toString() ?? '').startsWith('http') ? NetworkImage((reponse['img'])?.toString() ?? '') : AssetImage((reponse['img'])?.toString() ?? '') as ImageProvider,
                                                              width: 26.0,
                                                              height: 26.0,
                                                              fit: BoxFit.contain,
                                                            )),
                                                        ),
                                                        Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 0.0, 0.0), child:
                                                          Text((reponse['name_language'])?.toString() ?? '',
                                                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                                                          ),
                                                        ),
                                                      ],
                                                    ),
                                                  ),
                                              ),
                                            ].first;
                                          });
                                        })().divide(SizedBox(height: 10.0)),
                                      ),
                                    ),
                                  ),
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.end,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        [
                                          FFButtonWidget(
                                            onPressed: () async {
                                            },
                                            text: FFLocalizations.of(context).getText('txt_81ecf2d4386b8e84', fallback: 'Continue', variables: {}),
                                            options: FFButtonOptions(
                                              iconPadding: EdgeInsets.all(0.0),
                                              width: MediaQuery.sizeOf(context).width * 1.00,
                                              height: 60.0,
                                              padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                                              color: FlutterFlowTheme.of(context).primary,
                                              textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).alternate, fontSize: 18.0),
                                              elevation: 0.0,
                                              borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                              borderRadius: BorderRadius.circular(10.0),
                                            ),
                                          ),
                                          FFButtonWidget(
                                            onPressed: () async {
                                            },
                                            text: FFLocalizations.of(context).getText('txt_81ecf2d4386b8e84', fallback: 'Continue', variables: {}),
                                            options: FFButtonOptions(
                                              iconPadding: EdgeInsets.all(0.0),
                                              width: MediaQuery.sizeOf(context).width * 1.00,
                                              height: 60.0,
                                              padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                                              color: FlutterFlowTheme.of(context).secondaryBackground,
                                              textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0),
                                              elevation: 0.0,
                                              borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                              borderRadius: BorderRadius.circular(10.0),
                                            ),
                                          ),
                                        ][0],
                                      ],
                                    ),
                                  ),
                                ],
                              ),
                            ].first;
                          });
                        })(),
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
