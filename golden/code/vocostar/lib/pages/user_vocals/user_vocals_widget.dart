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

class UserVocalsWidget extends StatefulWidget {
  const UserVocalsWidget({super.key});


  static String routeName = 'UserVocals';
  static String routePath = '/userVocals';

  @override
  State<UserVocalsWidget> createState() => _UserVocalsWidgetState();
}

class _UserVocalsWidgetState extends State<UserVocalsWidget> {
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
  String selectMenu = '';
  String selectLang = '';
  String vocalType = '';
  String page = '';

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
            HeaderWidget(clean: false, menuVIew: true),
            Expanded(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 1.00,
                height: MediaQuery.sizeOf(context).height * 1.00,
                decoration: BoxDecoration(
                  color: Color(0x00000000),
                ),
                padding: EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
                alignment: AlignmentDirectional(-1.0, -1.0),
                child:
                  Column(
                    mainAxisSize: MainAxisSize.min,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Flexible(flex: 1, child:
                            Container(
                              width: MediaQuery.sizeOf(context).width * 1.00,
                              height: 40.0,
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                ListView(
                                  padding: EdgeInsets.fromLTRB(0, 0, 40.0, 0),
                                  primary: false,
                                  shrinkWrap: true,
                                  scrollDirection: Axis.horizontal,
                                  children: (() {
                                    final items353 = (((() { final dynamic v_appMenu = FFAppState().appMenu; final dynamic v_page = page; return ((List.of(((((v_appMenu) as List? ?? const []).where((e) => (((((e as dynamic)?['app_page']) as List? ?? const []).map((x) => x.toString()).contains((v_page).toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['menu_index'])(a), ((e) => (e as dynamic)?['menu_index'])(b))))); })()) as List? ?? const []);
                                    return List<Widget>.generate(items353.length, (appCategoryIndex) {
                                      final appCategory = items353[appCategoryIndex];
                                      return [
                                        FFButtonWidget(
                                          onPressed: () async {
                                          },
                                          text: (appCategory['name_language'])?.toString() ?? '',
                                          options: FFButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            height: 35.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: FlutterFlowTheme.of(context).secondaryBackground,
                                            textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 14.0),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(8.0),
                                          ),
                                        ),
                                      ].first;
                                    });
                                  })().divide(SizedBox(width: 7.0)),
                                ),
                            ),
                          ),
                        ],
                      ),
                      Expanded(flex: 1, child:
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(5.0, 10.0, 5.0, 0.0), child:
                          GridView(
                            padding: EdgeInsets.zero,
                            gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 3, crossAxisSpacing: 7.0, mainAxisSpacing: 7.0, childAspectRatio: 1.00),
                            shrinkWrap: true,
                            children: (() {
                              final items357 = (((() { final dynamic v_appVocals = FFAppState().appVocals; final dynamic v_selectLang = selectLang; final dynamic v_selectMenu = selectMenu; final dynamic v_userVocals = FFAppState().userVocals; return ((((((v_selectMenu).toString() == ('foryou').toString())).toString() == 'true') ? (List.of((((((() { final seen = <String>{}; return ((v_appVocals) as List? ?? const []).where((e) => seen.add(((e as dynamic)?['id']).toString())).toList(); })()) as List? ?? const []).where((e) => ((((v_userVocals) as List? ?? const []).map((x) => x.toString()).contains(((e as dynamic)?['id']).toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['display_name'])(a), ((e) => (e as dynamic)?['display_name'])(b)))) : (((((v_selectMenu).toString() == ('all').toString())).toString() == 'true') ? v_appVocals : (((((((((((((((((v_selectMenu).toString() == ('artists').toString())).toString() == 'true') || ((((v_selectMenu).toString() == ('entertainers').toString())).toString() == 'true'))).toString() == 'true') || ((((v_selectMenu).toString() == ('icons').toString())).toString() == 'true'))).toString() == 'true') || ((((v_selectMenu).toString() == ('pro').toString())).toString() == 'true'))).toString() == 'true') || ((((v_selectMenu).toString() == ('celebrities').toString())).toString() == 'true'))).toString() == 'true') ? ((v_appVocals) as List? ?? const []).where((e) => (((((e as dynamic)?['star_category']).toString() == (v_selectMenu).toString())).toString() == 'true')).toList() : ((v_appVocals) as List? ?? const []).where((e) => (((((e as dynamic)?['language']).toString() == (v_selectLang).toString())).toString() == 'true')).toList())))); })()) as List? ?? const []);
                              return List<Widget>.generate(items357.length, (getAppVocaListIndex) {
                                final getAppVocaList = items357[getAppVocaListIndex];
                                return [
                                  CardVocalListWidget(vocalAuVi: getAppVocaList['audio_video'], vocalAuAu: getAppVocaList['audio_audio'], vocalType: FFLocalizations.of(context).getText('txt_dc548b3c9c97b99a', fallback: '[vocalType]', variables: {}), vocalAuTx: getAppVocaList['audio_text'], vocalAuUn: getAppVocaList['audio_unlock'], vocalID: (getAppVocaList['id'])?.toString() ?? '', vocalImage: (getAppVocaList['image'])?.toString() ?? '', vocalName: (getAppVocaList['display_name'])?.toString() ?? ''),
                                ].first;
                              });
                            })(),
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
