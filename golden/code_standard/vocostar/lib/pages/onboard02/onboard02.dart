import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Questions
class Onboard02 extends StatefulWidget {
  const Onboard02({super.key});


  static String routeName = 'Onboard02';
  static String routePath = '/onboard02';

  @override
  State<Onboard02> createState() => _Onboard02State();
}

class _Onboard02State extends State<Onboard02> {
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
  List<String> selected = <String>[];
  int numselected = 0;
  int numtotal = 0;
  List<String> answer = <String>[];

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
    final appQuestions = context.select<AppState, List<dynamic>>((s) => s.appQuestions);
    final appReponse = context.select<AppState, List<dynamic>>((s) => s.appReponse);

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
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFF000000)),
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            HeaderOnBoarding(),
            Expanded(flex: 1, child:
              Container(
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
                                  Align(alignment: AlignmentDirectional(-1.0, 0.0), child:
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 50.0), child:
                                      Text((appQuestion['question'])?.toString() ?? '',
                                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 24.0, fontWeight: FontWeight.w600),
                                      ),
                                    ),
                                  ),
                                  Expanded(flex: 1, child:
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                                      ListView(
                                        padding: EdgeInsets.zero,
                                        primary: false,
                                        shrinkWrap: true,
                                        scrollDirection: Axis.vertical,
                                        children: (() {
                                          final items525 = (((() { final dynamic v_appReponse = appReponse; final dynamic v_item_PageView_dbwljbn6 = (appQuestion)?.toString() ?? ''; return (((v_appReponse) as List? ?? const []).where((e) => (((((v_item_PageView_dbwljbn6 as dynamic)?['name']).toString() == ((e as dynamic)?['question_name']).toString())).toString() == 'true')).toList()); })()) as List? ?? const []);
                                          return List<Widget>.generate(items525.length, (reponseIndex) {
                                            final reponse = items525[reponseIndex];
                                            return [
                                              Container(
                                                width: MediaQuery.sizeOf(context).width * 1.00,
                                                decoration: BoxDecoration(
                                                  color: context.appColors.secondaryBackground,
                                                  borderRadius: BorderRadius.circular(10.0),
                                                ),
                                                alignment: AlignmentDirectional(-1.0, -1.0),
                                                child:
                                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 15.0, 0.0, 15.0), child:
                                                    Row(
                                                      mainAxisSize: MainAxisSize.max,
                                                      mainAxisAlignment: MainAxisAlignment.start,
                                                      crossAxisAlignment: CrossAxisAlignment.center,
                                                      children: <Widget>[
                                                        Container(
                                                          width: 26.0,
                                                          height: 26.0,
                                                          decoration: BoxDecoration(
                                                            color: Colors.transparent,
                                                          ),
                                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                                          child:
                                                            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((reponse['img'])?.toString() ?? '').startsWith('http') ? NetworkImage((reponse['img'])?.toString() ?? '') : AssetImage((reponse['img'])?.toString() ?? '') as ImageProvider,
                                                              width: 26.0,
                                                              height: 26.0,
                                                              fit: BoxFit.contain,
                                                            )),
                                                        ),
                                                        Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 0.0, 0.0), child:
                                                          Text((reponse['name_language'])?.toString() ?? '',
                                                            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                                                          ),
                                                        ),
                                                      ],
                                                    ),
                                                  ),
                                              ),
                                            ].first;
                                          });
                                        })().divide(SizedBox(height: 10.0)),
                                      ),
                                    ),
                                  ),
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.end,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        [
                                          FullButton(
                                            onPressed: () async {
                                            },
                                            text: AppLocalizations.of(context)!.continueText2,
                                            options: FullButtonOptions(
                                              iconPadding: EdgeInsets.all(0.0),
                                              width: MediaQuery.sizeOf(context).width * 1.00,
                                              height: 60.0,
                                              padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                                              color: context.appColors.primary,
                                              textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.alternate, fontSize: 18.0),
                                              elevation: 0.0,
                                              borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                              borderRadius: BorderRadius.circular(10.0),
                                            ),
                                          ),
                                          FullButton(
                                            onPressed: () async {
                                            },
                                            text: AppLocalizations.of(context)!.continueText2,
                                            options: FullButtonOptions(
                                              iconPadding: EdgeInsets.all(0.0),
                                              width: MediaQuery.sizeOf(context).width * 1.00,
                                              height: 60.0,
                                              padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                                              color: context.appColors.secondaryBackground,
                                              textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.primaryText, fontSize: 18.0),
                                              elevation: 0.0,
                                              borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                              borderRadius: BorderRadius.circular(10.0),
                                            ),
                                          ),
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
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
