import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/card_vocal_list.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class UserVocals extends StatefulWidget {
  const UserVocals({super.key});


  static String routeName = 'UserVocals';
  static String routePath = '/userVocals';

  @override
  State<UserVocals> createState() => _UserVocalsState();
}

class _UserVocalsState extends State<UserVocals> {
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
  String selectMenu = '';
  String selectLang = '';
  String vocalType = '';
  String page = '';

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
    final appMenu = context.select<AppState, List<dynamic>>((s) => s.appMenu);
    final appVocals = context.select<AppState, List<dynamic>>((s) => s.appVocals);
    final userVocals = context.select<AppState, List<String>>((s) => s.userVocals);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: context.appColors.alternate,
          automaticallyImplyLeading: false,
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
            HeaderWidget(clean: false, menuVIew: true),
            Expanded(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 1.00,
                height: MediaQuery.sizeOf(context).height * 1.00,
                decoration: BoxDecoration(
                  color: Color(0x00000000),
                ),
                padding: EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
                alignment: AlignmentDirectional(-1.0, -1.0),
                child:
                  Column(
                    mainAxisSize: MainAxisSize.min,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Flexible(flex: 1, child:
                            Container(
                              width: MediaQuery.sizeOf(context).width * 1.00,
                              height: 40.0,
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                ListView(
                                  padding: EdgeInsets.fromLTRB(0, 0, 40.0, 0),
                                  primary: false,
                                  shrinkWrap: true,
                                  scrollDirection: Axis.horizontal,
                                  children: (() {
                                    final items353 = (((() { final dynamic v_appMenu = appMenu; final dynamic v_page = page; return ((List.of(((((v_appMenu) as List? ?? const []).where((e) => (((((e as dynamic)?['app_page']) as List? ?? const []).map((x) => x.toString()).contains((v_page).toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['menu_index'])(a), ((e) => (e as dynamic)?['menu_index'])(b))))); })()) as List? ?? const []);
                                    return List<Widget>.generate(items353.length, (appCategoryIndex) {
                                      final appCategory = items353[appCategoryIndex];
                                      return [
                                        FullButton(
                                          onPressed: () async {
                                          },
                                          text: (appCategory['name_language'])?.toString() ?? '',
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            height: 35.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: context.appColors.secondaryBackground,
                                            textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText, fontSize: 14.0),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(8.0),
                                          ),
                                        ),
                                      ].first;
                                    });
                                  })().divide(SizedBox(width: 7.0)),
                                ),
                            ),
                          ),
                        ],
                      ),
                      Expanded(flex: 1, child:
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(5.0, 10.0, 5.0, 0.0), child:
                          GridView(
                            padding: EdgeInsets.zero,
                            gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 3, crossAxisSpacing: 7.0, mainAxisSpacing: 7.0, childAspectRatio: 1.00),
                            shrinkWrap: true,
                            children: (() {
                              final items357 = (((() { final dynamic v_appVocals = appVocals; final dynamic v_selectLang = selectLang; final dynamic v_selectMenu = selectMenu; final dynamic v_userVocals = userVocals; return ((((((v_selectMenu).toString() == ('foryou').toString())).toString() == 'true') ? (List.of((((((() { final seen = <String>{}; return ((v_appVocals) as List? ?? const []).where((e) => seen.add(((e as dynamic)?['id']).toString())).toList(); })()) as List? ?? const []).where((e) => ((((v_userVocals) as List? ?? const []).map((x) => x.toString()).contains(((e as dynamic)?['id']).toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['display_name'])(a), ((e) => (e as dynamic)?['display_name'])(b)))) : (((((v_selectMenu).toString() == ('all').toString())).toString() == 'true') ? v_appVocals : (((((((((((((((((v_selectMenu).toString() == ('artists').toString())).toString() == 'true') || ((((v_selectMenu).toString() == ('entertainers').toString())).toString() == 'true'))).toString() == 'true') || ((((v_selectMenu).toString() == ('icons').toString())).toString() == 'true'))).toString() == 'true') || ((((v_selectMenu).toString() == ('pro').toString())).toString() == 'true'))).toString() == 'true') || ((((v_selectMenu).toString() == ('celebrities').toString())).toString() == 'true'))).toString() == 'true') ? ((v_appVocals) as List? ?? const []).where((e) => (((((e as dynamic)?['star_category']).toString() == (v_selectMenu).toString())).toString() == 'true')).toList() : ((v_appVocals) as List? ?? const []).where((e) => (((((e as dynamic)?['language']).toString() == (v_selectLang).toString())).toString() == 'true')).toList())))); })()) as List? ?? const []);
                              return List<Widget>.generate(items357.length, (getAppVocaListIndex) {
                                final getAppVocaList = items357[getAppVocaListIndex];
                                return [
                                  CardVocalList(vocalAuVi: getAppVocaList['audio_video'], vocalAuAu: getAppVocaList['audio_audio'], vocalType: AppLocalizations.of(context)!.vocalType, vocalAuTx: getAppVocaList['audio_text'], vocalAuUn: getAppVocaList['audio_unlock'], vocalID: (getAppVocaList['id'])?.toString() ?? '', vocalImage: (getAppVocaList['image'])?.toString() ?? '', vocalName: (getAppVocaList['display_name'])?.toString() ?? ''),
                                ].first;
                              });
                            })(),
                          ),
                        ),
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
