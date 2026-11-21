import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '/core/widgets/full_animated_widget.dart';
import '/core/widgets/full_button.dart';

/// Loading
class Onboard05 extends StatefulWidget {
  const Onboard05({super.key});


  static String routeName = 'Onboard05';
  static String routePath = '/onboard05';

  @override
  State<Onboard05> createState() => _Onboard05State();
}

class _Onboard05State extends State<Onboard05> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }
  bool ready = false;
  int load = 0;
  bool view = false;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: const Color(0xFF000000),
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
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
            if ((() { final dynamic vView = view; return (((vView).toString() == ('true').toString())); })())
            const _ConditionalBuilder(),
            if ((() { final dynamic vView = view; return (((vView).toString() == ('true').toString())); })())
            const _AiArchitectureConditionalBuilder(),
            if ((() { final dynamic vView = view; return (((vView).toString() == ('true').toString())); })())
            FullAnimatedWidget(id: '390', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
              [
                Lottie.asset('assets/files/rl_f_q_b6_q0k_h_faecf979d3721b79_250ee0cc55b8bc7d.json', width: 150.0, height: 30.0, fit: BoxFit.contain, animate: true),
                Container(
                  width: 1.0,
                  height: 1.0,
                  decoration: BoxDecoration(
                    color: context.appColors.primaryBackground,
                  ),
                ),
              ][0],
            ),
            if ((() { final dynamic vLoad = load; return (((vLoad).toString() == ('110').toString())); })())
            const Expanded(flex: 1, child:
              _ContinueColumn(),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

class _ConditionalBuilder extends StatelessWidget {
  const _ConditionalBuilder();

  @override
  Widget build(BuildContext context) {
    return FullAnimatedWidget(id: '378', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      [
        FullAnimatedWidget(id: '374', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
          Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
            Lottie.asset('assets/files/ff_c_j_u_seivx_76fe7c4b6d67d2c3_501fc62ea11675f2.json', width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.contain, animate: true),
          ),
        ),
        Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
          Lottie.asset('assets/files/m_sen_v2c_l_gf_dc5b38ace3ecdf54_83c25a1c94e82f9b.json', width: MediaQuery.sizeOf(context).width * 0.70, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.contain, animate: true, repeat: false),
        ),
      ][0],
    );
  }
}

class _AiArchitectureConditionalBuilder extends StatelessWidget {
  const _AiArchitectureConditionalBuilder();

  @override
  Widget build(BuildContext context) {
    return FullAnimatedWidget(id: '385', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      [
        Text(AppLocalizations.of(context)!.aiArchitecture,
          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0),
        ),
        Text(AppLocalizations.of(context)!.modelTraining,
          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0),
        ),
        Text(AppLocalizations.of(context)!.performanceProcessing,
          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0),
        ),
        FullAnimatedWidget(id: '382', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
          Text(AppLocalizations.of(context)!.aiVoiceReadyTo,
            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0),
          ),
        ),
      ][0],
    );
  }
}

class _ContinueColumn extends StatelessWidget {
  const _ContinueColumn();

  @override
  Widget build(BuildContext context) {
    return FullAnimatedWidget(id: '392', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.end,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: FullButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                logFirebaseEvent('ButtonWelcomeContinue_ON_TAP');
                logFirebaseEvent('ButtonWelcomeContinue_custom_action');
                await actions.userUpdateMe(variableServices.authToken, variableServices.authUserData?['fcmToken'], AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], true, appState.userVocals, appState.userCategories);
                logFirebaseEvent('ButtonWelcomeContinue_navigate_to');
                // Navigate To (disabled)
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: context.appColors.alternate,
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
              ),
              loadingColor: context.appColors.alternate,
              child: Text(AppLocalizations.of(context)!.continueText2, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate, fontSize: 18.0)),
            )),
          ],
        ),
      ),
    );
  }
}
