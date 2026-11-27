import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_widget.dart';
import '/components/menu_bottom.dart';
import '/pages/user_library/user_library.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/json.dart';
import '/core/navigation.dart';
import '/core/widgets/full_animated_widget.dart';

class UserPlayerMedia extends StatefulWidget {
  const UserPlayerMedia({super.key, this.mediaID, this.mediaType, this.vocalID, this.mediaIndex, this.nameV, this.imageV, this.imageUrl});
  final String? mediaID;
  final String? mediaType;
  final String? vocalID;
  final int? mediaIndex;
  final String? nameV;
  final String? imageV;
  final String? imageUrl;


  static String routeName = 'UserPlayerMedia';
  static String routePath = '/userPlayerMedia';

  @override
  State<UserPlayerMedia> createState() => _UserPlayerMediaState();
}

class _UserPlayerMediaState extends State<UserPlayerMedia> {
  dynamic index;

  final Map<String, dynamic> _values = {};
  final Map<String, PageController> _pageControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final controller in _pageControllers.values) { controller.dispose(); }
    super.dispose();
  }
  List<dynamic> userListVocal = <dynamic>[];
  int mediaindex = 0;
  bool player = false;
  double progressUpdate = 0.0;
  String timePosition = '';
  String timeTotal = '';
  String currentMediaName = '';
  String currentMediaImage = 'false';
  String currentMedia = '';
  dynamic selectMedia;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      currentMediaName = (widget.nameV ?? '');
      safeSetState(() {});
      currentMediaImage = (widget.imageV ?? '');
      safeSetState(() {});
      player = true;
      safeSetState(() {});
      index = await actions.userMediaIndex((widget.mediaID ?? 'vocalID'), variableServices.authToken);
      await _pageControllers['304']?.animateToPage((() { final dynamic computed = index; return computed; })(), duration: const Duration(milliseconds: 500), curve: Curves.ease);
      selectMedia = (() { final dynamic vAppUserMedias = appState.appUserMedias; final dynamic vMediaIndex = (widget.mediaIndex ?? 0); final dynamic computed = (() { final list = ((vAppUserMedias) as List? ?? const []); final i = (num.tryParse((vMediaIndex).toString()) ?? 0).toInt(); return i >= 0 && i < list.length ? list[i] : null; })(); return computed; })();
      safeSetState(() {});
      safeSetState(() {});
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
        backgroundColor: const Color(0xFF010000),
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: true,
          elevation: 4.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          decoration: const BoxDecoration(
            color: Color(0xFF000000),
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            _buildNameStack(context),
        ),
        ),
      ),
    );
  }

  Widget _buildNameStack(BuildContext context) {
    return Stack(
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  children: <Widget>[
                    SizedBox(
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: MediaQuery.sizeOf(context).height * 1.00,
                      child: Stack(
                        children: [
                          PageView(onPageChanged: (value) async {
    safeSetState(() { _values['304'] = value; });
    logFirebaseEvent('mediaPlayerSwap_ON_PAGE_SWIPE');
    logFirebaseEvent('mediaPlayerSwap_update_page_state');
    logFirebaseEvent('mediaPlayerSwap_update_page_state');
    currentMediaImage = (() { final dynamic vUserVocalList = (() { final dynamic vUserListVocal = userListVocal; return (vUserListVocal); })(); final dynamic computed = ((() { final list = ((vUserVocalList) as List? ?? const []); final i = (num.tryParse((((_pageControllers['304']?.hasClients ?? false) ? (_pageControllers['304']!.page ?? 0).round() : 0)).toString()) ?? 0).toInt(); return i >= 0 && i < list.length ? list[i] : null; })() as dynamic)?['vocal_image']; return computed; })();
    safeSetState(() {});
    logFirebaseEvent('mediaPlayerSwap_update_page_state');
    currentMediaName = (() { final dynamic vUserVocalList = (() { final dynamic vUserListVocal = userListVocal; return (vUserListVocal); })(); final dynamic computed = ((() { final list = ((vUserVocalList) as List? ?? const []); final i = (num.tryParse((((_pageControllers['304']?.hasClients ?? false) ? (_pageControllers['304']!.page ?? 0).round() : 0)).toString()) ?? 0).toInt(); return i >= 0 && i < list.length ? list[i] : null; })() as dynamic)?['vocal_display']; return computed; })();
    safeSetState(() {});
    logFirebaseEvent('mediaPlayerSwap_update_page_state');
    selectMedia = (() { final dynamic vUserVocalList = (() { final dynamic vUserListVocal = userListVocal; return (vUserListVocal); })(); final dynamic computed = (() { final list = ((vUserVocalList) as List? ?? const []); final i = (num.tryParse((((_pageControllers['304']?.hasClients ?? false) ? (_pageControllers['304']!.page ?? 0).round() : 0)).toString()) ?? 0).toInt(); return i >= 0 && i < list.length ? list[i] : null; })(); return computed; })();
    safeSetState(() {});
    },
                            controller: _pageControllers['304'] ??= PageController(initialPage: 0),
                            scrollDirection: Axis.horizontal,
                            children:
                              (() {
                                final items304 = (((() { final dynamic vUserListVocal = userListVocal; return (vUserListVocal); })()) as List? ?? const []);
                                return List<Widget>.generate(items304.length, (userVocalIndex) {
                                  // ignore: unused_local_variable
                                  final userVocal = items304[userVocalIndex];
                                  return [
                                    _buildStack2(context),
                                  ].first;
                                });
                              })(),
                          ),
                        ],
                      ),
                    ),
                    Container(
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: 60.0,
                      decoration: const BoxDecoration(
                        color: Colors.transparent,
                      ),
                      alignment: const AlignmentDirectional(-1.0, -1.0),
                      child:
                        const HeaderWidget(menuVIew: false, clean: false),
                    ),
                    _buildNameColumn(context),
                  ],
                );
  }

  Widget _buildStack2(BuildContext context) {
    return SizedBox(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: MediaQuery.sizeOf(context).height * 1.00,
      child:
        Stack(
          alignment: const AlignmentDirectional(-1.0, -1.0),
          children: <Widget>[
            Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
              SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                custom_widgets.AppMediaPlayer(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, path: '', isVideo: false, autoPlay: true, looping: true, player: player,
                  onPlayStateChanged: (isPlaying) async {
                    logFirebaseEvent('CustomWidget_CALLBACK_5');
                    logFirebaseEvent('CustomWidget_update_page_state');
                    player = (() { final dynamic computed = isPlaying; return computed; })();
                    safeSetState(() {});
                  },
                  onProgressUpdate: (progress) async {
                    logFirebaseEvent('CustomWidget_CALLBACK_4');
                    logFirebaseEvent('CustomWidget_update_page_state');
                    progressUpdate = (() { final dynamic computed = progress; return computed; })();
                    safeSetState(() {});
                  },
                  onPositionUpdate: (position) async {
                    logFirebaseEvent('CustomWidget_CALLBACK_1');
                    logFirebaseEvent('CustomWidget_update_page_state');
                    timePosition = (() { final dynamic computed = position; return computed; })();
                    safeSetState(() {});
                  },
                  onTotalUpdate: (total) async {
                    logFirebaseEvent('CustomWidget_CALLBACK_2');
                    logFirebaseEvent('CustomWidget_update_page_state');
                    timeTotal = (() { final dynamic computed = total; return computed; })();
                    safeSetState(() {});
                  },
                ),
              ),
            ),
          ],
        ),
    );
  }

  Widget _buildNameColumn(BuildContext context) {
    return FullAnimatedWidget(id: '331', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 20.0, 0.0), child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.end,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            _buildNameRow(context),
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Expanded(flex: 1, child:
                  Container(
                    height: 5.0,
                    decoration: const BoxDecoration(
                      color: Colors.transparent,
                    ),
                    alignment: const AlignmentDirectional(-1.0, -1.0),
                    child:
                      SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 5.0, child:
                        custom_widgets.AppBarProgress(width: MediaQuery.sizeOf(context).width * 1.00, height: 5.0, progressColor: const Color(0x00000000), backgroundColor: const Color(0xFFFFFFFF), value: progressUpdate),
                      ),
                  ),
                ),
              ],
            ),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 5.0, 0.0, 0.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.position,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF)),
                  ),
                  Text(AppLocalizations.of(context)!.timeTotal,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF)),
                  ),
                ],
              ),
            ),
            _buildPlaystop(context),
          ].addToEnd(const SizedBox(height: 20.0)),
        ),
      ),
    );
  }

  Widget _buildNameRow(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
      Row(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        crossAxisAlignment: CrossAxisAlignment.end,
        children: <Widget>[
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.name2,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF), fontSize: 20.0, fontWeight: FontWeight.w600),
              ),
            ],
          ),
          SizedBox(
            height: 80.0,
            child:
              Stack(
                alignment: const AlignmentDirectional(0.0, 1.0),
                children: <Widget>[
                  InkWell(
                    onTap: () async {
                      player = false;
                      safeSetState(() {});
                      await showModalBottomSheet(isScrollControlled: true, backgroundColor: const Color(0x00000000), isDismissible: false, enableDrag: false, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: MenuBottom(type: 'media', audioSrc: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.audio_src'); return computed; })(), videoSrc: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.video_src'); return computed; })(), voicetype: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = (vSelectMedia as dynamic)?['media_type']; return computed; })(), voiceText: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['input']), '\$.text_src'); return computed; })(), voiceCredits: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['input']), '\$.credits'); return computed; })(), voicelang: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['input']), '\$.language'); return computed; })())));
                    },
                    child:
                    Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                      Container(width: 70.0, height: 70.0, clipBehavior: Clip.antiAlias, decoration: const BoxDecoration(shape: BoxShape.circle),
                        child: Image.network('https://picsum.photos/seed/1/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                      ),
                    ),
                  ),
                  Container(
                    width: 20.0,
                    height: 20.0,
                    decoration: BoxDecoration(
                      color: const Color(0xFF000000),
                      borderRadius: BorderRadius.circular(20.0),
                    ),
                  ),
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                    Icon(FontAwesomeIcons.circlePlus.data, color: context.appColors.primary, size: 24.0),
                  ),
                ],
              ),
          ),
        ],
      ),
    );
  }

  Widget _buildPlaystop(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        _buildRemove(context),
        InkWell(
          onTap: () async {
            progressUpdate = 0.0;
            safeSetState(() {});
            await _pageControllers['304']?.previousPage(duration: const Duration(milliseconds: 300), curve: Curves.ease);
          },
          child:
          const Icon(Icons.skip_previous_rounded, color: Color(0xFFFFFFFF), size: 40.0),
        ),
        _buildConditionalBuilder(context),
        InkWell(
          onTap: () async {
            progressUpdate = 0.0;
            safeSetState(() {});
            await _pageControllers['304']?.nextPage(duration: const Duration(milliseconds: 300), curve: Curves.ease);
          },
          child:
          const Icon(Icons.skip_next_rounded, color: Color(0xFFFFFFFF), size: 40.0),
        ),
        InkWell(
          onTap: () async {
            player = false;
            safeSetState(() {});
            await showModalBottomSheet(isScrollControlled: true, backgroundColor: const Color(0x00000000), isDismissible: false, enableDrag: false, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: MenuBottom(type: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = (vSelectMedia as dynamic)?['media_type']; return computed; })(), videoSD: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.video_sd'); return computed; })(), videoHD: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.video_hd'); return computed; })(), audioHD: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.audio_crv'); return computed; })(), videoAds: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.video_ads'); return computed; })(), audioSrc: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.audio_src'); return computed; })(), videoSrc: (() { final dynamic vSelectMedia = selectMedia; final dynamic computed = jsonField(functions.parseJson((vSelectMedia as dynamic)?['output']), '\$.video_src'); return computed; })())));
          },
          child:
          const Icon(Icons.share, color: Color(0xFFFFFFFF), size: 26.0),
        ),
      ].divide(const SizedBox(width: 40.0)),
    );
  }

  Widget _buildRemove(BuildContext context) {
    return InkWell(
      onTap: () async {
        player = false;
        safeSetState(() {});
        var confirmDialogResponse = await showDialog<bool>(
          context: context,
          builder: (alertDialogContext) => AlertDialog(
            title: Text(AppLocalizations.of(context)!.tyString2),
            content: Text(AppLocalizations.of(context)!.tyString8),
            actions: [
              TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text(AppLocalizations.of(context)!.tyString5)),
              TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text(AppLocalizations.of(context)!.tyString4)),
            ],
          ),
        ) ?? false;
        if (confirmDialogResponse == true) {
          player = false;
          safeSetState(() {});
          await actions.userCleanManager(variableServices.authToken, 'medias', (widget.mediaID ?? 'vocalID'));
          if (!context.mounted) return;
          context.goNamed(UserLibrary.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
        }
      },
      child:
      const Icon(Icons.delete, color: Color(0xFFFFFFFF), size: 26.0),
    );
  }

  Widget _buildConditionalBuilder(BuildContext context) {
    return [
      Material(
        color: const Color(0xFFFFFFFF),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(50.0)),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: () async {
            logFirebaseEvent('stop_ON_TAP');
            logFirebaseEvent('stop_update_page_state');
            player = !player;
            safeSetState(() {});
          },
          child: SizedBox(width: 60.0, height: 60.0, child: Center(child: Icon(Icons.stop_sharp, color: context.appColors.alternate, size: 40.0))),
        ),
      ),
      Material(
        color: const Color(0xFFFFFFFF),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(50.0)),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: () async {
            logFirebaseEvent('plaey_ON_TAP');
            logFirebaseEvent('plaey_update_page_state');
            player = !player;
            safeSetState(() {});
          },
          child: SizedBox(width: 60.0, height: 60.0, child: Center(child: Icon(Icons.play_arrow, color: context.appColors.alternate, size: 40.0))),
        ),
      ),
    ][0];
  }
}
