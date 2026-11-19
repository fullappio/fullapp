import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/info_library.dart';
import '/components/card_media_list.dart';
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class UserLibrary extends StatefulWidget {
  const UserLibrary({super.key});


  static String routeName = 'UserLibrary';
  static String routePath = '/userLibrary';

  @override
  State<UserLibrary> createState() => _UserLibraryState();
}

class _UserLibraryState extends State<UserLibrary> {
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
    final appUserMedias = context.select<AppState, List<dynamic>>((s) => s.appUserMedias);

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
            Container(
              width: MediaQuery.sizeOf(context).width * 1.00,
              height: 40.0,
              decoration: BoxDecoration(
                color: Colors.transparent,
              ),
              padding: EdgeInsets.all(10.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                ListView(
                  padding: EdgeInsets.zero,
                  primary: false,
                  shrinkWrap: true,
                  scrollDirection: Axis.horizontal,
                  children: (() {
                    final items560 = (((() { final dynamic v_appMenu = appMenu; return ((List.of(((((v_appMenu) as List? ?? const []).where((e) => (((((e as dynamic)?['app_page']) as List? ?? const []).map((x) => x.toString()).contains(('userLibrary').toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['menu_index'])(a), ((e) => (e as dynamic)?['menu_index'])(b))))); })()) as List? ?? const []);
                    return List<Widget>.generate(items560.length, (menuIndex) {
                      final menu = items560[menuIndex];
                      return [
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 2.0, 0.0), child:
                          FullButton(
                            onPressed: () async {
                            },
                            text: (menu['name_language'])?.toString() ?? '',
                            options: FullButtonOptions(
                              iconPadding: EdgeInsets.all(0.0),
                              height: 40.0,
                              padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                              color: context.appColors.secondaryBackground,
                              textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText, fontSize: 14.0),
                              elevation: 0.0,
                              borderRadius: BorderRadius.circular(10.0),
                            ),
                          ),
                        ),
                      ].first;
                    });
                  })().divide(SizedBox(width: 7.0)),
                ),
            ),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Expanded(flex: 1, child:
                    [
                      Container(
                        decoration: BoxDecoration(
                          color: Colors.transparent,
                        ),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                            ListView(
                              padding: EdgeInsets.fromLTRB(0, 0, 0, 150.0),
                              primary: false,
                              shrinkWrap: true,
                              scrollDirection: Axis.vertical,
                              children: (() {
                                final items563 = (((() { final dynamic v_appUserMedias = appUserMedias; final dynamic v_selectMenu = selectMenu; return ((((((v_selectMenu).toString() == ('all').toString())).toString() == 'true') ? v_appUserMedias : ((v_appUserMedias) as List? ?? const []).where((e) => (((((e as dynamic)?['media_type']).toString() == (v_selectMenu).toString())).toString() == 'true')).toList())); })()) as List? ?? const []);
                                return List<Widget>.generate(items563.length, (getUserMediaIndex) {
                                  final getUserMedia = items563[getUserMediaIndex];
                                  return [
                                    CardMediaList(name: (getUserMedia['vocal_display'])?.toString() ?? '', mediaType: (getUserMedia['media_type'])?.toString() ?? '', job: ((getUserMedia['job']) as bool?) ?? false, vocalID: (getUserMedia['vocal_id'])?.toString() ?? '', output: null, image: (getUserMedia['vocal_image'])?.toString() ?? '', vocalType: (getUserMedia['vocal_type'])?.toString() ?? '', progress: ((getUserMedia['progress']) as num?)?.toDouble() ?? 0.0, createdAt: DateTime.now(), mediaID: (getUserMedia['id'])?.toString() ?? ''),
                                  ].first;
                                });
                              })().divide(SizedBox(height: 10.0)),
                            ),
                          ),
                      ),
                      InfoLibrary(),
                    ][0],
                  ),
                ],
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
