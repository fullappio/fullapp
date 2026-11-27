import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/pages/onboard01/onboard01.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';
import '/core/widgets/full_button.dart';

/// OnBoard
class Onboard00 extends StatefulWidget {
  const Onboard00({super.key});


  static String routeName = 'Onboard00';
  static String routePath = '/onboard00';

  @override
  State<Onboard00> createState() => _Onboard00State();
}

class _Onboard00State extends State<Onboard00> {
  final Map<String, PageController> _pageControllers = {};

  @override
  void dispose() {
    for (final controller in _pageControllers.values) { controller.dispose(); }
    super.dispose();
  }

  @override
  void initState() {
    super.initState();
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      logFirebaseEvent('onboarding_answer', parameters: {'answer': AppLocalizations.of(context)!.continueText2, 'question': 'Let\'s start', 'step00': 'Step00', 'type': 'single'});
      appState.userBoardingProgress = 5;
      await _pageControllers['613']?.nextPage(duration: const Duration(milliseconds: 300), curve: Curves.ease);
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
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const HeaderOnBoarding(),
            Flexible(flex: 1, child:
              _buildPageboard(context),
            ),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildPageboard(BuildContext context) {
    final appBoard = context.select<AppState, (List<dynamic>,)>((s) => (s.appBoard,)).$1;

    return SizedBox(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: MediaQuery.sizeOf(context).height * 1.00,
      child: Stack(
        children: [
          PageView(
            controller: _pageControllers['613'] ??= PageController(initialPage: 0),
            scrollDirection: Axis.horizontal,
            children:
              (() {
                final items613 = (((() { final dynamic vAppBoard = appBoard; return ((List.of(((((vAppBoard) as List? ?? const []).where((e) => ((((((e as dynamic)?['space'])).toString() == ('onboarding').toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => ((e as dynamic)?['index']))(a), ((e) => ((e as dynamic)?['index']))(b))))); })()) as List? ?? const []);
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
                            alignment: const AlignmentDirectional(-1.0, -1.0),
                            children: <Widget>[
                              Container(
                                width: MediaQuery.sizeOf(context).width * 1.00,
                                decoration: const BoxDecoration(
                                  color: Colors.transparent,
                                ),
                                alignment: const AlignmentDirectional(-1.0, -1.0),
                                child:
                                  ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((appOnBoard['image'])?.toString() ?? '').startsWith('http') ? NetworkImage((appOnBoard['image'])?.toString() ?? '') : AssetImage((appOnBoard['image'])?.toString() ?? '') as ImageProvider,
                                    fit: BoxFit.cover,
                                  )),
                              ),
                              Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
                                Column(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.start,
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: <Widget>[
                                    Text((appOnBoard['title'])?.toString() ?? '',
                                      style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF), fontSize: 32.0, fontWeight: FontWeight.w600),
                                    ),
                                    Text((appOnBoard['text'])?.toString() ?? '',
                                      style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF989898), fontSize: 16.0),
                                    ),
                                  ].divide(const SizedBox(height: 15.0)).addToEnd(const SizedBox(height: 10.0)),
                                ),
                              ),
                            ],
                          ),
                        ),
                        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Align(alignment: const AlignmentDirectional(0.0, 1.0), child:
                                SizedBox(width: double.infinity, height: 60.0, child: FullButton(
                                  onPressed: () async {
                                    final appState = context.read<AppState>();
                                    logFirebaseEvent('ButtonOnboardingSignup_ON_TAP');
                                    logFirebaseEvent('ButtonOnboardingSignup_conditional');
                                    if (((() { final dynamic vAppBoard = appState.appBoard; final dynamic computed = ((appOnBoardIndex).toString() == ((() { final dynamic var1 = (((((vAppBoard) as List? ?? const []).where((e1) => (((((e1 as dynamic)?['space']).toString() == ('onboarding').toString())).toString() == 'true')).toList()) as List? ?? const []).length); return (var1 - 1); })()).toString()); return computed; })()) == true) {
                                      logFirebaseEvent('ButtonOnboardingSignup_navigate_to');
                                      context.pushNamed(Onboard01.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                                    } else {
                                      logFirebaseEvent('ButtonOnboardingSignup_update_app_state');
                                      logFirebaseEvent('ButtonOnboardingSignup_update_app_state');
                                      appState.userBoardingProgress = appState.userBoardingProgress + 5;
                                      logFirebaseEvent('ButtonOnboardingSignup_page_view');
                                      await _pageControllers['613']?.nextPage(duration: const Duration(milliseconds: 300), curve: Curves.ease);
                                    }
                                  },
                                  style: ElevatedButton.styleFrom(
                                    backgroundColor: context.appColors.tertiary,
                                    foregroundColor: context.appColors.alternate,
                                    elevation: 0.0,
                                    padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
                                  ),
                                  loadingColor: context.appColors.alternate,
                                  child: Text(AppLocalizations.of(context)!.continueText2, style: context.appTextStyles.titleMedium.override(color: context.appColors.alternate, fontWeight: FontWeight.w500)),
                                )),
                              ),
                            ].divide(const SizedBox(height: 10.0)),
                          ),
                        ),
                      ].divide(const SizedBox(height: 10.0)),
                    ),
                  ].first;
                });
              })(),
          ),
        ],
      ),
    );
  }
}
