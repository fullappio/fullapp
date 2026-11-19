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

/// Loading
class Onboard05Widget extends StatefulWidget {
  const Onboard05Widget({super.key});


  static String routeName = 'Onboard05';
  static String routePath = '/onboard05';

  @override
  State<Onboard05Widget> createState() => _Onboard05WidgetState();
}

class _Onboard05WidgetState extends State<Onboard05Widget> {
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
  bool ready = false;
  int load = 0;
  bool view = false;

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
            FFAnimatedWidget(id: '378', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                FFAnimatedWidget(id: '374', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                  Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                    Lottie.asset('assets/files/ff_c_j_u_seivx_bd277489815e7299_3d26331bab0c82b8.json', width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.contain, animate: true),
                  ),
                ),
                Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                  Lottie.asset('assets/files/m_sen_v2c_l_gf_0097144a4eed579d_b7ac5bdbb7c868b6.json', width: MediaQuery.sizeOf(context).width * 0.70, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.contain, animate: true, repeat: false),
                ),
              ][0],
            ),
            FFAnimatedWidget(id: '385', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                Text(FFLocalizations.of(context).getText('txt_f91b0146e84a20ea', fallback: 'AI Architecture', variables: {}),
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0),
                ),
                Text(FFLocalizations.of(context).getText('txt_5a95b0e2ff60eae4', fallback: 'Model Training', variables: {}),
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0),
                ),
                Text(FFLocalizations.of(context).getText('txt_df7b3f29f38ae8ec', fallback: 'Performance processing', variables: {}),
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0),
                ),
                FFAnimatedWidget(id: '382', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                  Text(FFLocalizations.of(context).getText('txt_39c9cf3ad36d5bf0', fallback: 'AI Voice Ready To Use', variables: {}),
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0),
                  ),
                ),
              ][0],
            ),
            FFAnimatedWidget(id: '390', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                Lottie.asset('assets/files/rl_f_q_b6_q0k_h_2f73ed773e039a8a_59b9e7d22f2bcc5a.json', width: 150.0, height: 30.0, fit: BoxFit.contain, animate: true),
                Container(
                  width: 1.0,
                  height: 1.0,
                  decoration: BoxDecoration(
                    color: FlutterFlowTheme.of(context).primaryBackground,
                  ),
                ),
              ][0],
            ),
            Expanded(flex: 1, child:
              FFAnimatedWidget(id: '392', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.end,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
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
                    ],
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
