import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/info_library.dart';
import '/components/card_media_list.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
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
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    () async {
      await actions.wsUnsubscribe('users_medias');
    }();
    super.dispose();
  }
  String selectMenu = '';

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      final hasUser = await actions.userHasMedias(variableServices.authToken);
      if (hasUser == true) {
        appState.userHasMedia = true;
        final refresh = await actions.userRefreshAuth();
        if (refresh == true) {
          variableServices.signIn(token: appState.authAccessToken, refreshToken: appState.authRefreshToken, expiry: appState.authExpiresIn, userId: appState.authUserId, userData: appState.authUserData);
        }
        await actions.wsSubscribe(variableServices.authUserId, 'users_medias', appState.gatewayUrl, variableServices.authToken, () async { if (!mounted) return; await action_blocks.wsSubscribeCallbackAction(context); });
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
            const HeaderWidget(menuVIew: true, clean: false),
            _buildMenuItemNameContainer(context),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Expanded(flex: 1, child:
                    _buildConditionalBuilder(context),
                  ),
                ],
              ),
            ),
          ],
        ),
        ),
      ),
      ),
    );
  }

  Widget _buildMenuItemNameContainer(BuildContext context) {
    final appMenu = context.select<AppState, (List<dynamic>,)>((s) => (s.appMenu,)).$1;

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
          shrinkWrap: false,
          scrollDirection: Axis.horizontal,
          children: (() {
            final items560 = (((() { final dynamic vAppMenu = appMenu; return ((List.of(((((vAppMenu) as List? ?? const []).where((e) => ((((((e as dynamic)?['app_page'])) as List? ?? const []).map((x) => x.toString()).contains(('userLibrary').toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => ((e as dynamic)?['menu_index']))(a), ((e) => ((e as dynamic)?['menu_index']))(b))))); })()) as List? ?? const []);
            return List<Widget>.generate(items560.length, (menuIndex) {
              final menu = items560[menuIndex];
              return [
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 2.0, 0.0), child:
                  SizedBox(height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                      logFirebaseEvent('Button_ON_TAP');
                      logFirebaseEvent('Button_update_page_state');
                      selectMenu = (() { final dynamic computed = (menu as dynamic)?['name']; return computed; })();
                      safeSetState(() {});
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

  Widget _buildConditionalBuilder(BuildContext context) {
    final userHasMedia = context.select<AppState, bool>((s) => s.userHasMedia);
    final appUserMedias = context.select<AppState, (List<dynamic>,)>((s) => (s.appUserMedias,)).$1;

    return [
      Visibility(visible: (() { final dynamic vUserHasMedia = userHasMedia; return (((vUserHasMedia).toString() == ('true').toString())); })(), child:
        Container(
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Visibility(visible: (() { final dynamic vUserHasMedia = userHasMedia; return (((vUserHasMedia).toString() == ('true').toString())); })(), child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                ListView(
                  padding: const EdgeInsets.fromLTRB(0, 0, 0, 150.0),
                  shrinkWrap: false,
                  scrollDirection: Axis.vertical,
                  reverse: false,
                  primary: true,
                  children: (() {
                    final items563 = (((() { final dynamic vAppUserMedias = appUserMedias; final dynamic vSelectMenu = selectMenu; return ((((((vSelectMenu).toString() == ('all').toString())).toString() == 'true') ? vAppUserMedias : ((vAppUserMedias) as List? ?? const []).where((e) => ((((((e as dynamic)?['media_type'])).toString() == (vSelectMenu).toString())).toString() == 'true')).toList())); })()) as List? ?? const []);
                    return List<Widget>.generate(items563.length, (getUserMediaIndex) {
                      final getUserMedia = items563[getUserMediaIndex];
                      return [
                        InkWell(
                          onLongPress: () async {
                            var confirmDialogResponse = await showDialog<bool>(
                              context: context,
                              builder: (alertDialogContext) => AlertDialog(
                                title: Text(AppLocalizations.of(context)!.tyString2),
                                content: Text(AppLocalizations.of(context)!.tyString3),
                                actions: [
                                  TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text(AppLocalizations.of(context)!.tyString5)),
                                  TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text(AppLocalizations.of(context)!.tyString4)),
                                ],
                              ),
                            ) ?? false;
                            if (confirmDialogResponse == true) {
                              await actions.userCleanManager(variableServices.authToken, 'medias', (() { final dynamic computed = (getUserMedia as dynamic)?['id']; return computed; })());
                              await Future.delayed(const Duration(milliseconds: 500));
                              if (!context.mounted) return;
                              AppEventService.instance.triggerAppEvent(GetUserMedia(timestamp: DateTime.now(), waitForCompletion: true,), context: context,);
                            }
                          },
                          child:
                          CardMediaList(mediaID: (getUserMedia['id'])?.toString() ?? '', vocalID: (getUserMedia['vocal_id'])?.toString() ?? '', output: functions.parseJson((getUserMedia['output'])?.toString() ?? ''), mediaType: (getUserMedia['media_type'])?.toString() ?? '', createdAt: functions.parseDate((getUserMedia['created_at'])?.toString() ?? ''), job: ((getUserMedia['job']) as bool?) ?? false, progress: ((getUserMedia['progress']) as num?)?.toDouble() ?? 0.0, vocalType: (getUserMedia['vocal_type'])?.toString() ?? '', name: (getUserMedia['vocal_display'])?.toString() ?? '', image: (getUserMedia['vocal_image'])?.toString() ?? ''),
                        ),
                      ].first;
                    });
                  })().divide(const SizedBox(height: 10.0)),
                ),
              ),
            ),
        ),
      ),
      const InfoLibrary(),
    ][0];
  }
}
