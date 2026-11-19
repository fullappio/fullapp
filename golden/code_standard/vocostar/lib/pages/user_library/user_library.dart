import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/info_library.dart';
import '/components/card_media_list.dart';
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

class UserLibrary extends StatefulWidget {
  const UserLibrary({super.key});


  static String routeName = 'UserLibrary';
  static String routePath = '/userLibrary';

  @override
  State<UserLibrary> createState() => _UserLibraryState();
}

class _UserLibraryState extends State<UserLibrary> {
  String selectMenu = '';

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
            const _MenuItemNameContainer(),
            Expanded(flex: 1, child:
              _buildColumn2(context),
            ),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildColumn2(BuildContext context) {
    final appUserMedias = context.select<AppState, List<dynamic>>((s) => s.appUserMedias);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Expanded(flex: 1, child:
          [
            Container(
              decoration: const BoxDecoration(
                color: Colors.transparent,
              ),
              alignment: const AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                  ListView(
                    padding: const EdgeInsets.fromLTRB(0, 0, 0, 150.0),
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
                    })().divide(const SizedBox(height: 10.0)),
                  ),
                ),
            ),
            const InfoLibrary(),
          ][0],
        ),
      ],
    );
  }
}

class _MenuItemNameContainer extends StatelessWidget {
  const _MenuItemNameContainer();

  @override
  Widget build(BuildContext context) {
    final appMenu = context.select<AppState, List<dynamic>>((s) => s.appMenu);

    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 40.0,
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      padding: const EdgeInsets.all(10.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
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
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 2.0, 0.0), child:
                  SizedBox(height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: context.appColors.secondaryBackground,
                      foregroundColor: context.appColors.secondaryText,
                      elevation: 0.0,
                      padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                    ),
                    child: Text((menu['name_language'])?.toString() ?? '', style: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText, fontSize: 14.0)),
                  )),
                ),
              ].first;
            });
          })().divide(const SizedBox(width: 7.0)),
        ),
    );
  }
}
