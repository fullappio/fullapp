import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/widgets/full_animated_widget.dart';

/// Loading
class Onboard05 extends StatefulWidget {
  const Onboard05({super.key});


  static String routeName = 'Onboard05';
  static String routePath = '/onboard05';

  @override
  State<Onboard05> createState() => _Onboard05State();
}

class _Onboard05State extends State<Onboard05> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  bool ready = false;
  int load = 0;
  bool view = false;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<AppState>();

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
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            FullAnimatedWidget(id: '378', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                FullAnimatedWidget(id: '374', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                  Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                    Lottie.asset('assets/files/ff_c_j_u_seivx_bd277489815e7299_3d26331bab0c82b8.json', width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.contain, animate: true),
                  ),
                ),
                Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                  Lottie.asset('assets/files/m_sen_v2c_l_gf_0097144a4eed579d_b7ac5bdbb7c868b6.json', width: MediaQuery.sizeOf(context).width * 0.70, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.contain, animate: true, repeat: false),
                ),
              ][0],
            ),
            FullAnimatedWidget(id: '385', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                Text(AppLocalizations.of(context).getText('txt_f91b0146e84a20ea', fallback: 'AI Architecture', variables: {}),
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText, fontSize: 18.0),
                ),
                Text(AppLocalizations.of(context).getText('txt_5a95b0e2ff60eae4', fallback: 'Model Training', variables: {}),
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText, fontSize: 18.0),
                ),
                Text(AppLocalizations.of(context).getText('txt_df7b3f29f38ae8ec', fallback: 'Performance processing', variables: {}),
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText, fontSize: 18.0),
                ),
                FullAnimatedWidget(id: '382', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                  Text(AppLocalizations.of(context).getText('txt_39c9cf3ad36d5bf0', fallback: 'AI Voice Ready To Use', variables: {}),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText, fontSize: 18.0),
                  ),
                ),
              ][0],
            ),
            FullAnimatedWidget(id: '390', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                Lottie.asset('assets/files/rl_f_q_b6_q0k_h_2f73ed773e039a8a_59b9e7d22f2bcc5a.json', width: 150.0, height: 30.0, fit: BoxFit.contain, animate: true),
                Container(
                  width: 1.0,
                  height: 1.0,
                  decoration: BoxDecoration(
                    color: AppTheme.of(context).primaryBackground,
                  ),
                ),
              ][0],
            ),
            Expanded(flex: 1, child:
              FullAnimatedWidget(id: '392', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.end,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton(
                        onPressed: () async {
                        },
                        style: ElevatedButton.styleFrom(
                          backgroundColor: AppTheme.of(context).primary,
                          foregroundColor: AppTheme.of(context).alternate,
                          elevation: 0.0,
                          padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: Color(0x00000000), width: 1.0)),
                        ),
                        child: Text(AppLocalizations.of(context).getText('txt_81ecf2d4386b8e84', fallback: 'Continue', variables: {}), style: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate, fontSize: 18.0)),
                      )),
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
