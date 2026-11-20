import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/card_vocal_list.dart';
import '/components/header_widget.dart';
import '/pages/onboard00/onboard00.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';

class UserVocals extends StatefulWidget {
  const UserVocals({super.key});


  static String routeName = 'UserVocals';
  static String routePath = '/userVocals';

  @override
  State<UserVocals> createState() => _UserVocalsState();
}

class _UserVocalsState extends State<UserVocals> {
  String selectMenu = '';
  String selectLang = '';
  String vocalType = '';
  String page = '';

  @override
  void initState() {
    super.initState();
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      if (((() { final dynamic vUserBoardingView = appState.userBoardingView; final dynamic computed = ((vUserBoardingView).toString() == ('false').toString()); return computed; })()) == true) {
        context.goNamed(Onboard00.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
        AppEventService.instance.triggerAppEvent(GetAppOnBoarding(timestamp: DateTime.now(), waitForCompletion: true,), context: context,);
      } else {
        AppEventService.instance.triggerAppEvent(GetAppDatabase(timestamp: DateTime.now(), waitForCompletion: true,), context: context,);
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
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: context.appColors.alternate,
          automaticallyImplyLeading: false,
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
            const HeaderWidget(clean: false, menuVIew: true),
            Expanded(flex: 1, child:
              _buildAppcategoryItemNameContainer(context),
            ),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildAppcategoryItemNameContainer(BuildContext context) {
    final appVocals = context.select<AppState, List<dynamic>>((s) => s.appVocals);
    final userVocals = context.select<AppState, List<String>>((s) => s.userVocals);

    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: MediaQuery.sizeOf(context).height * 1.00,
      decoration: const BoxDecoration(
        color: Color(0x00000000),
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.min,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            _buildAppcategoryItemNameRow(context),
            Expanded(flex: 1, child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 10.0, 5.0, 0.0), child:
                GridView(
                  padding: EdgeInsets.zero,
                  gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 3, crossAxisSpacing: 7.0, mainAxisSpacing: 7.0, childAspectRatio: 1.00),
                  shrinkWrap: true,
                  children: (() {
                    final items357 = (((() { final dynamic vAppVocals = appVocals; final dynamic vSelectLang = selectLang; final dynamic vSelectMenu = selectMenu; final dynamic vUserVocals = userVocals; return ((((((vSelectMenu).toString() == ('foryou').toString())).toString() == 'true') ? (List.of((((((() { final seen = <String>{}; return ((vAppVocals) as List? ?? const []).where((e) => seen.add(((e as dynamic)?['id']).toString())).toList(); })()) as List? ?? const []).where((e) => ((((vUserVocals) as List? ?? const []).map((x) => x.toString()).contains(((e as dynamic)?['id']).toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['display_name'])(a), ((e) => (e as dynamic)?['display_name'])(b)))) : (((((vSelectMenu).toString() == ('all').toString())).toString() == 'true') ? vAppVocals : (((((((((((((((((vSelectMenu).toString() == ('artists').toString())).toString() == 'true') || ((((vSelectMenu).toString() == ('entertainers').toString())).toString() == 'true'))).toString() == 'true') || ((((vSelectMenu).toString() == ('icons').toString())).toString() == 'true'))).toString() == 'true') || ((((vSelectMenu).toString() == ('pro').toString())).toString() == 'true'))).toString() == 'true') || ((((vSelectMenu).toString() == ('celebrities').toString())).toString() == 'true'))).toString() == 'true') ? ((vAppVocals) as List? ?? const []).where((e) => (((((e as dynamic)?['star_category']).toString() == (vSelectMenu).toString())).toString() == 'true')).toList() : ((vAppVocals) as List? ?? const []).where((e) => (((((e as dynamic)?['language']).toString() == (vSelectLang).toString())).toString() == 'true')).toList())))); })()) as List? ?? const []);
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
    );
  }

  Widget _buildAppcategoryItemNameRow(BuildContext context) {
    final appMenu = context.select<AppState, List<dynamic>>((s) => s.appMenu);

    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Flexible(flex: 1, child:
          Container(
            width: MediaQuery.sizeOf(context).width * 1.00,
            height: 40.0,
            decoration: const BoxDecoration(
              color: Colors.transparent,
            ),
            alignment: const AlignmentDirectional(-1.0, -1.0),
            child:
              ListView(
                padding: const EdgeInsets.fromLTRB(0, 0, 40.0, 0),
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.horizontal,
                children: (() {
                  final items353 = (((() { final dynamic vAppMenu = appMenu; final dynamic vPage = page; return ((List.of(((((vAppMenu) as List? ?? const []).where((e) => (((((e as dynamic)?['app_page']) as List? ?? const []).map((x) => x.toString()).contains((vPage).toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['menu_index'])(a), ((e) => (e as dynamic)?['menu_index'])(b))))); })()) as List? ?? const []);
                  return List<Widget>.generate(items353.length, (appCategoryIndex) {
                    final appCategory = items353[appCategoryIndex];
                    return [
                      SizedBox(height: 35.0, child: ElevatedButton(
                        onPressed: () async {
                          selectMenu = (() { final dynamic computed = (appCategory as dynamic)?['name']; return computed; })();
                          safeSetState(() {});
                          selectLang = (() { final dynamic computed = (appCategory as dynamic)?['extra']; return computed; })();
                          safeSetState(() {});
                        },
                        style: ElevatedButton.styleFrom(
                          backgroundColor: context.appColors.secondaryBackground,
                          foregroundColor: context.appColors.secondaryText,
                          elevation: 0.0,
                          padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                        ),
                        child: Text((appCategory['name_language'])?.toString() ?? '', style: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText, fontSize: 14.0)),
                      )),
                    ].first;
                  });
                })().divide(const SizedBox(width: 7.0)),
              ),
          ),
        ),
      ],
    );
  }
}
