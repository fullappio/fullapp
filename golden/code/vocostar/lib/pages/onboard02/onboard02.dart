import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/components/header_on_boarding.dart';
import '/pages/onboard03/onboard03.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';
import '/core/widgets/full_button.dart';

/// Questions
class Onboard02 extends StatefulWidget {
  const Onboard02({super.key});


  static String routeName = 'Onboard02';
  static String routePath = '/onboard02';

  @override
  State<Onboard02> createState() => _Onboard02State();
}

class _Onboard02State extends State<Onboard02> {
  final Map<String, PageController> _pageControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final controller in _pageControllers.values) { controller.dispose(); }
    super.dispose();
  }
  List<String> selected = <String>[];
  int numselected = 0;
  int numtotal = 0;
  List<String> answer = <String>[];

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      appState.userBoardingProgress = appState.userBoardingProgress + 5;
      // ignore: unused_local_variable
      final getcategories = await GetAppCategoriesCall.call(bearerAuth: variableServices.authToken);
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
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const HeaderOnBoarding(),
            Expanded(flex: 1, child:
              _buildAppQuestionItemPageView(context),
            ),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildAppQuestionItemPageView(BuildContext context) {
    final appQuestions = context.select<AppState, (List<dynamic>,)>((s) => (s.appQuestions,)).$1;
    final appReponse = context.select<AppState, (List<dynamic>,)>((s) => (s.appReponse,)).$1;

    return SizedBox(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: MediaQuery.sizeOf(context).height * 1.00,
      child: Stack(
        children: [
          PageView(
            controller: _pageControllers['539'] ??= PageController(initialPage: 0),
            scrollDirection: Axis.horizontal,
            children:
              (() {
                final items539 = ((appQuestions) as List? ?? const []);
                return List<Widget>.generate(items539.length, (appQuestionIndex) {
                  final appQuestion = items539[appQuestionIndex];
                  return [
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Align(alignment: const AlignmentDirectional(-1.0, 0.0), child:
                          Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 50.0), child:
                            Text((appQuestion['question'])?.toString() ?? '',
                              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 24.0, fontWeight: FontWeight.w600),
                            ),
                          ),
                        ),
                        Expanded(flex: 1, child:
                          Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                            ListView(
                              padding: EdgeInsets.zero,
                              shrinkWrap: false,
                              scrollDirection: Axis.vertical,
                              reverse: false,
                              primary: true,
                              children: (() {
                                final items525 = (((() { final dynamic vAppReponse = appReponse; final dynamic vItemPageViewDbwljbn6 = (appQuestion)?.toString() ?? ''; return (((vAppReponse) as List? ?? const []).where((e) => ((((((vItemPageViewDbwljbn6 as dynamic)?['name'])).toString() == (((e as dynamic)?['question_name'])).toString())).toString() == 'true')).toList()); })()) as List? ?? const []);
                                return List<Widget>.generate(items525.length, (reponseIndex) {
                                  final reponse = items525[reponseIndex];
                                  return [
                                    InkWell(
                                      onTap: () async {
                                        final appState = context.read<AppState>();
                                        if (((() { final dynamic vUserCategories = appState.userCategories; final dynamic computed = ((((vUserCategories) as List? ?? const []).map((x) => x.toString()).contains(((reponse as dynamic)?['name']).toString())).toString() == ('').toString()); return computed; })()) == true) {
                                          appState.userCategories = appState.userCategories.toList()..add((() { final dynamic computed = (reponse as dynamic)?['name']; return computed; })());
                                          selected.add((() { final dynamic computed = (reponse as dynamic)?['name']; return computed; })());
                                          safeSetState(() {});
                                          numselected = (() { final dynamic vUserCategories = appState.userCategories; final dynamic computed = (((vUserCategories) as List? ?? const []).length); return computed; })();
                                          safeSetState(() {});
                                          answer.add((() { final dynamic computed = (reponse as dynamic)?['name']; return computed; })());
                                          safeSetState(() {});
                                        } else {
                                          appState.userCategories = appState.userCategories.toList()..remove((() { final dynamic computed = (reponse as dynamic)?['name']; return computed; })());
                                          selected.remove((() { final dynamic computed = (reponse as dynamic)?['name']; return computed; })());
                                          safeSetState(() {});
                                          numselected = (() { final dynamic vUserCategories = appState.userCategories; final dynamic computed = (((vUserCategories) as List? ?? const []).length); return computed; })();
                                          safeSetState(() {});
                                          answer.remove((() { final dynamic computed = (reponse as dynamic)?['name']; return computed; })());
                                          safeSetState(() {});
                                        }
                                      },
                                      child:
                                      Container(
                                        width: MediaQuery.sizeOf(context).width * 1.00,
                                        decoration: BoxDecoration(
                                          color: context.appColors.secondaryBackground,
                                          borderRadius: BorderRadius.circular(10.0),
                                        ),
                                        alignment: const AlignmentDirectional(-1.0, -1.0),
                                        child:
                                          Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 15.0, 0.0, 15.0), child:
                                            Row(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.center,
                                              children: <Widget>[
                                                Container(
                                                  width: 26.0,
                                                  height: 26.0,
                                                  decoration: const BoxDecoration(
                                                    color: Colors.transparent,
                                                  ),
                                                  alignment: const AlignmentDirectional(-1.0, -1.0),
                                                  child:
                                                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((reponse['img'])?.toString() ?? '').startsWith('http') ? NetworkImage((reponse['img'])?.toString() ?? '') : AssetImage((reponse['img'])?.toString() ?? '') as ImageProvider,
                                                      width: 26.0,
                                                      height: 26.0,
                                                      fit: BoxFit.contain,
                                                    )),
                                                ),
                                                Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 0.0, 0.0), child:
                                                  Text((reponse['name_language'])?.toString() ?? '',
                                                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ),
                                      ),
                                    ),
                                  ].first;
                                });
                              })().divide(const SizedBox(height: 10.0)),
                            ),
                          ),
                        ),
                        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.end,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              [
                                SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: FullButton(
                                  onPressed: () async {
                                    final appState = context.read<AppState>();
                                    logFirebaseEvent('ButtonPreferencesContinue_ON_TAP');
                                    logFirebaseEvent('ButtonPreferencesContinue_conditional');
                                    if (((() { final dynamic vAppQuestions = appState.appQuestions; final dynamic computed = ((appQuestionIndex).toString() == ((() { final dynamic var1 = (((vAppQuestions) as List? ?? const []).length); return (var1 - 1); })()).toString()); return computed; })()) == true) {
                                      logFirebaseEvent('ButtonPreferencesContinue_firebase_analytics');
                                      logFirebaseEvent('onboarding_answer', parameters: {'answer': (() { final dynamic vSelected = selected; final dynamic computed = functions.parseListString(vSelected); return computed; })(), 'question': (() { final dynamic computed = (appQuestion as dynamic)?['name']; return computed; })(), 'step': (() { final dynamic computed = ['Step02 ', (appQuestion as dynamic)?['index_order']].join(); return computed; })(), 'type': 'multi'});
                                      logFirebaseEvent('ButtonPreferencesContinue_custom_action');
                                      await actions.userCustomVocals(variableServices.authToken, appState.userCategories);
                                      logFirebaseEvent('ButtonPreferencesContinue_navigate_to');
                                      if (!context.mounted) return;
                                      context.pushNamed(Onboard03.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                                    } else {
                                      logFirebaseEvent('ButtonPreferencesContinue_update_app_state');
                                      logFirebaseEvent('ButtonPreferencesContinue_update_app_state');
                                      appState.userBoardingProgress = appState.userBoardingProgress + 5;
                                      logFirebaseEvent('ButtonPreferencesContinue_firebase_analytics');
                                      logFirebaseEvent('onboarding_answer', parameters: {'answer': (() { final dynamic vSelected = selected; final dynamic computed = functions.parseListString(vSelected); return computed; })(), 'question': (() { final dynamic computed = (appQuestion as dynamic)?['name']; return computed; })(), 'step': (() { final dynamic computed = ['Step02 ', (appQuestion as dynamic)?['index_order']].join(); return computed; })(), 'type': 'multi'});
                                      logFirebaseEvent('ButtonPreferencesContinue_update_page_state');
                                      logFirebaseEvent('ButtonPreferencesContinue_update_page_state');
                                      numtotal = (() { final dynamic vUserCategories = appState.userCategories; final dynamic computed = (((vUserCategories) as List? ?? const []).length); return computed; })();
                                      safeSetState(() {});
                                      logFirebaseEvent('ButtonPreferencesContinue_update_page_state');
                                      answer = <String>[];
                                      safeSetState(() {});
                                      logFirebaseEvent('ButtonPreferencesContinue_page_view');
                                      await _pageControllers['539']?.nextPage(duration: const Duration(milliseconds: 300), curve: Curves.ease);
                                    }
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
                                SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton(
                                  onPressed: () async {
                                  },
                                  style: ElevatedButton.styleFrom(
                                    backgroundColor: context.appColors.secondaryBackground,
                                    foregroundColor: context.appColors.primaryText,
                                    elevation: 0.0,
                                    padding: const EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
                                  ),
                                  child: Text(AppLocalizations.of(context)!.continueText2, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryText, fontSize: 18.0)),
                                )),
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
    );
  }
}
