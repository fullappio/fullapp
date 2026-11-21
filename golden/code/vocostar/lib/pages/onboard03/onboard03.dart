import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/pages/onboard04/onboard04.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';

/// Rating
class Onboard03 extends StatefulWidget {
  const Onboard03({super.key});


  static String routeName = 'Onboard03';
  static String routePath = '/onboard03';

  @override
  State<Onboard03> createState() => _Onboard03State();
}

class _Onboard03State extends State<Onboard03> {
  @override
  void initState() {
    super.initState();
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      appState.userBoardingProgress = appState.userBoardingProgress + 5;
      appState.userCategories = <String>[];
      appState.userVocals = <String>[];
      AppEventService.instance.triggerAppEvent(GetAppPaywall(timestamp: DateTime.now(), waitForCompletion: false,), context: context,);
      AppEventService.instance.triggerAppEvent(GetAppDatabase(timestamp: DateTime.now(), waitForCompletion: false,), context: context,);
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.alternate,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: const SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderOnBoarding(),
            Expanded(flex: 1, child:
              _XStack(),
            ),
            Expanded(flex: 1, child:
              _ReadyForAColumn(),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

class _XStack extends StatelessWidget {
  const _XStack();

  @override
  Widget build(BuildContext context) {
    return Stack(
      alignment: const AlignmentDirectional(-1.0, -1.0),
      children: <Widget>[
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
              fit: BoxFit.cover,
            )),
        ),
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.x,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF), fontSize: 32.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.x,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF989898), fontSize: 16.0),
              ),
            ].divide(const SizedBox(height: 15.0)).addToEnd(const SizedBox(height: 10.0)),
          ),
        ),
      ],
    );
  }
}

class _ReadyForAColumn extends StatelessWidget {
  const _ReadyForAColumn();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          Text(AppLocalizations.of(context)!.readyForACustom,
            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0),
          ),
          Expanded(flex: 1, child:
            Align(alignment: const AlignmentDirectional(0.0, 1.0), child:
              SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton(
                onPressed: () async {
                  logFirebaseEvent('ButtonWelcomeContinue_ON_TAP');
                  logFirebaseEvent('ButtonWelcomeContinue_firebase_analytics');
                  logFirebaseEvent('onboarding_answer', parameters: {'answer': AppLocalizations.of(context)!.continueText2, 'question': 'Ready for a custom experience ? ', 'step01': 'Step00', 'type': 'single'});
                  logFirebaseEvent('ButtonWelcomeContinue_navigate_to');
                  context.pushNamed(Onboard04.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.tertiary,
                  foregroundColor: context.appColors.alternate,
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
                ),
                child: Text(AppLocalizations.of(context)!.continueText2, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate, fontSize: 18.0)),
              )),
            ),
          ),
        ],
      ),
    );
  }
}
