import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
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
  final Map<String, PageController> _pageControllers = {};

  @override
  void dispose() {
    for (final controller in _pageControllers.values) { controller.dispose(); }
    super.dispose();
  }
  List<String> selected = <String>[];
  int numselected = 0;
  int numtotal = 0;
  List<String> answer = <String>[];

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
    final appQuestions = context.select<AppState, List<dynamic>>((s) => s.appQuestions);
    final appReponse = context.select<AppState, List<dynamic>>((s) => s.appReponse);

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
                                  ].first;
                                });
                              })().divide(const SizedBox(height: 10.0)),
                            ),
                          ),
                        ),
                        const _ContinueColumn(),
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

class _ContinueColumn extends StatelessWidget {
  const _ContinueColumn();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.end,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          [
            SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton(
              onPressed: () async {
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: context.appColors.alternate,
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
              ),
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
    );
  }
}
