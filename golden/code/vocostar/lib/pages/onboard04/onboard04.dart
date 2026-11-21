import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/pages/onboard05/onboard05.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';

/// Notifications
class Onboard04 extends StatefulWidget {
  const Onboard04({super.key});


  static String routeName = 'Onboard04';
  static String routePath = '/onboard04';

  @override
  State<Onboard04> createState() => _Onboard04State();
}

class _Onboard04State extends State<Onboard04> {
  List<String> selected = <String>[];
  int numselected = 0;
  int numtotal = 0;

  @override
  void initState() {
    super.initState();
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      appState.userBoardingProgress = appState.userBoardingProgress + 5;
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
        backgroundColor: const Color(0xFF000000),
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: true,
          leading: IconButton(icon: const Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: const IconThemeData(color: Color(0xFF000000)),
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: true,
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
            _MaybeLaterColumn(),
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

class _MaybeLaterColumn extends StatelessWidget {
  const _MaybeLaterColumn();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.end,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 40.0, child: ElevatedButton(
            onPressed: () async {
              logFirebaseEvent('ButtonPreferencesContinue_ON_TAP');
              logFirebaseEvent('ButtonPreferencesContinue_firebase_analytics');
              logFirebaseEvent('onboarding_answer', parameters: {'answer': AppLocalizations.of(context)!.maybeLater, 'question': 'Notifications ?', 'step03': 'Step00', 'type': 'single'});
              logFirebaseEvent('ButtonPreferencesContinue_navigate_to');
              context.pushNamed(Onboard05.routeName, transition: const TransitionInfo(hasTransition: false, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: context.appColors.secondaryBackground,
              foregroundColor: context.appColors.secondaryText,
              elevation: 0.0,
              padding: const EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: context.appColors.accent1, width: 1.0)),
            ),
            child: Text(AppLocalizations.of(context)!.maybeLater, style: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText, fontSize: 18.0)),
          )),
          SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
            onPressed: () async {
              logFirebaseEvent('ButtonPreferencesContinue_ON_TAP');
              logFirebaseEvent('ButtonPreferencesContinue_firebase_analytics');
              logFirebaseEvent('onboarding_answer', parameters: {'answer': AppLocalizations.of(context)!.enableNotifications, 'question': 'Notifications ?', 'step03': 'Step00', 'type': 'single'});
              logFirebaseEvent('ButtonPreferencesContinue_custom_action');
              // Custom Action userFCMToken: excluded from compilation, not called
              logFirebaseEvent('ButtonPreferencesContinue_navigate_to');
              context.pushNamed(Onboard05.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: context.appColors.primary,
              foregroundColor: context.appColors.alternate,
              elevation: 0.0,
              padding: const EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
            ),
            icon: Icon(FontAwesomeIcons.solidBell.data, size: 24.0),
            label: Text(AppLocalizations.of(context)!.enableNotifications, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate, fontSize: 18.0)),
          )),
        ].divide(const SizedBox(height: 10.0)).addToEnd(const SizedBox(height: 15.0)),
      ),
    );
  }
}
