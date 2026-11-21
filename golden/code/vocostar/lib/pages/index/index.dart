import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_widget.dart';
import '/pages/user_vocals/user_vocals.dart';
import '/pages/onboard00/onboard00.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';

/// Home
class Index extends StatefulWidget {
  const Index({super.key});


  static String routeName = 'Index';
  static String routePath = '/index';

  @override
  State<Index> createState() => _IndexState();
}

class _IndexState extends State<Index> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }
  bool mainView = false;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      logFirebaseEvent('onboarding_answer', parameters: {'answer': AppLocalizations.of(context)!.continueText2, 'question': 'Let\'s start', 'step00': 'Step00', 'type': 'single'});
      if (((appState.authUserId).isNotEmpty) && ((appState.authAccessToken).isNotEmpty)) {
        // Custom Action userAuthenticate: excluded from compilation, not called
        // ignore: unused_local_variable
        dynamic userAuthBack;
        variableServices.signIn(token: appState.authAccessToken, refreshToken: appState.authRefreshToken, expiry: appState.authExpiresIn, userId: appState.authUserId, userData: appState.authUserData);
        if ((appState.userBoardingView) == false) {
          AppEventService.instance.triggerAppEvent(GetAppOnBoarding(timestamp: DateTime.now(), waitForCompletion: true,), context: context,);
          context.goNamed(Onboard00.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
        } else {
          context.goNamed(UserVocals.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
        }
      } else {
        mainView = true;
        safeSetState(() {});
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: PopScope(
        canPop: false,
        child: Scaffold(
        backgroundColor: const Color(0xFF000000),
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0x00010000),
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
        Visibility(visible: (() { final dynamic vMainView = mainView; return (((vMainView).toString() == ('true').toString())); })(), child:
          const Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                HeaderWidget(menuVIew: false, clean: true),
                Expanded(flex: 1, child:
                  _YourVoiceUnlimitedStack(),
                ),
                _GetStartedColumn(),
              ],
            ),
          ),
        ),
        ),
      ),
      ),
    );
  }
}

class _YourVoiceUnlimitedStack extends StatelessWidget {
  const _YourVoiceUnlimitedStack();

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
              fit: BoxFit.contain,
            )),
        ),
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.yourVoiceUnlimited,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF), fontSize: 36.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.transformYourVoiceInto,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF989898), fontSize: 18.0),
              ),
            ].divide(const SizedBox(height: 7.0)),
          ),
        ),
      ],
    );
  }
}

class _GetStartedColumn extends StatelessWidget {
  const _GetStartedColumn();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          const _Buttononboardingsignup(),
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.alreadyHaveAnAccount,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF989898)),
              ),
              Text(AppLocalizations.of(context)!.logIn,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary, fontWeight: FontWeight.w600),
              ),
            ].divide(const SizedBox(width: 10.0)),
          ),
        ].divide(const SizedBox(height: 10.0)),
      ),
    );
  }
}

class _Buttononboardingsignup extends StatelessWidget {
  const _Buttononboardingsignup();

  @override
  Widget build(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(0.0, 1.0), child:
      SizedBox(width: double.infinity, height: 60.0, child: ElevatedButton.icon(
        onPressed: () async {
          final appState = context.read<AppState>();
          logFirebaseEvent('ButtonOnboardingSignup_ON_TAP');
          logFirebaseEvent('ButtonOnboardingSignup_custom_action');
          // Custom Action userAuthenticate: excluded from compilation, not called
          dynamic userAuth;
          logFirebaseEvent('ButtonOnboardingSignup_conditional');
          if (userAuth == true) {
            logFirebaseEvent('ButtonOnboardingSignup_custom_auth_login');
            variableServices.signIn(token: appState.authAccessToken, refreshToken: appState.authRefreshToken, expiry: appState.authExpiresIn, userId: appState.authUserId, userData: appState.authUserData);
            logFirebaseEvent('ButtonOnboardingSignup_conditional');
            if ((appState.userBoardingView) == false) {
              logFirebaseEvent('ButtonOnboardingSignup_trigger_app_event');
              AppEventService.instance.triggerAppEvent(GetAppOnBoarding(timestamp: DateTime.now(), waitForCompletion: true,), context: context,);
              logFirebaseEvent('ButtonOnboardingSignup_navigate_to');
              context.pushNamed(Onboard00.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            } else {
              logFirebaseEvent('ButtonOnboardingSignup_navigate_to');
              context.goNamed(UserVocals.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            }
          }
        },
        style: ElevatedButton.styleFrom(
          backgroundColor: context.appColors.tertiary,
          foregroundColor: context.appColors.alternate,
          elevation: 0.0,
          padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
        ),
        icon: const Icon(Icons.navigate_next_rounded, size: 24.0),
        label: Text(AppLocalizations.of(context)!.getStarted, style: context.appTextStyles.titleMedium.override(color: context.appColors.alternate, fontWeight: FontWeight.w500)),
      )),
    );
  }
}
