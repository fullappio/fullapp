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
import '/pages/onboard02/onboard02_widget.dart';
import '/pages/terms_of_use/terms_of_use_widget.dart';
import '/pages/settings_ticket/settings_ticket_widget.dart';
import '/pages/user_library/user_library_widget.dart';
import '/pages/settings_support/settings_support_widget.dart';
import '/pages/onboard03/onboard03_widget.dart';
import '/pages/user_sign_account/user_sign_account_widget.dart';
import '/pages/user_upload/user_upload_widget.dart';
import '/pages/onboard04/onboard04_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

/// OnBoard
class Onboard00Widget extends StatefulWidget {
  const Onboard00Widget({super.key});


  static String routeName = 'Onboard00';
  static String routePath = '/onboard00';

  @override
  State<Onboard00Widget> createState() => _Onboard00WidgetState();
}

class _Onboard00WidgetState extends State<Onboard00Widget> {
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
        backgroundColor: Color(0xFF000000),
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0x00010000),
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
            HeaderOnBoardingWidget(),
            Flexible(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 1.00,
                height: MediaQuery.sizeOf(context).height * 1.00,
                child: Stack(
                  children: [
                    PageView(
                      controller: _ffPageControllers['613'] ??= PageController(initialPage: 0),
                      scrollDirection: Axis.horizontal,
                      children:
                        (() {
                          final items613 = (((() { final dynamic v_appBoard = FFAppState().appBoard; return ((List.of(((((v_appBoard) as List? ?? const []).where((e) => (((((e as dynamic)?['space']).toString() == ('onboarding').toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['index'])(a), ((e) => (e as dynamic)?['index'])(b))))); })()) as List? ?? const []);
                          return List<Widget>.generate(items613.length, (appOnBoardIndex) {
                            final appOnBoard = items613[appOnBoardIndex];
                            return [
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.end,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Expanded(flex: 1, child:
                                    Stack(
                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                      children: <Widget>[
                                        Container(
                                          width: MediaQuery.sizeOf(context).width * 1.00,
                                          decoration: BoxDecoration(
                                            color: Colors.transparent,
                                          ),
                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                          child:
                                            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((appOnBoard['image'])?.toString() ?? '').startsWith('http') ? NetworkImage((appOnBoard['image'])?.toString() ?? '') : AssetImage((appOnBoard['image'])?.toString() ?? '') as ImageProvider,
                                              fit: BoxFit.cover,
                                            )),
                                        ),
                                        Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text((appOnBoard['title'])?.toString() ?? '',
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 32.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text((appOnBoard['text'])?.toString() ?? '',
                                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFF989898), fontSize: 16.0),
                                              ),
                                            ].divide(SizedBox(height: 15.0)).addToEnd(SizedBox(height: 10.0)),
                                          ),
                                        ),
                                      ],
                                    ),
                                  ),
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Align(alignment: AlignmentDirectional(0.0, 1.0), child:
                                          FFButtonWidget(
                                            onPressed: () async {
                                            },
                                            text: FFLocalizations.of(context).getText('txt_81ecf2d4386b8e84', fallback: 'Continue', variables: {}),
                                            options: FFButtonOptions(
                                              iconPadding: EdgeInsets.all(0.0),
                                              width: double.infinity,
                                              height: 60.0,
                                              padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                              color: FlutterFlowTheme.of(context).tertiary,
                                              textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).alternate, fontWeight: FontWeight.w500),
                                              elevation: 0.0,
                                              borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                              borderRadius: BorderRadius.circular(10.0),
                                            ),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 10.0)),
                                    ),
                                  ),
                                ].divide(SizedBox(height: 10.0)),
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
