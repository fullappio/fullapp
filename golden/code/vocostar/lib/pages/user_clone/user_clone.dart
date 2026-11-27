import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/card_clone_list.dart';
import '/components/header_widget.dart';
import '/pages/user_upload/user_upload.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';
import '/core/queries.dart';
import '/core/widgets/full_button.dart';

class UserClone extends StatefulWidget {
  const UserClone({super.key});


  static String routeName = 'UserClone';
  static String routePath = '/userClone';

  @override
  State<UserClone> createState() => _UserCloneState();
}

class _UserCloneState extends State<UserClone> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    () async {
      await actions.wsUnsubscribe('users_vocals');
    }();
    super.dispose();
  }
  bool isRecordingAudio = false;
  bool isDeleteAudio = false;
  int audioCount = 0;
  String audioPath = '';
  List<dynamic> userClones = <dynamic>[];
  int userClonesCount = 0;
  bool isAudioReady = false;
  String vocalType = '';
  bool hasVocal = false;
  String audioUnlock = 'false';
  bool audioError = false;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      // ignore: unused_local_variable
      final audiovocal = await GetUserVocalsCall.call(bearerAuth: variableServices.authToken);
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
            const Align(alignment: AlignmentDirectional(0.0, -0.5), child:
              HeaderWidget(menuVIew: true, clean: false),
            ),
            const _CloneYourVoiceContainer(),
            _buildContainer2(context),
            _buildRecordConditionalBuilder(context),
            Expanded(flex: 1, child:
              _buildColumn2(context),
            ),
          ],
        ),
        ),
      ),
      ),
    );
  }

  Widget _buildContainer2(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 10.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, child:
          custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: const Color(0x00000000), recordingColor: const Color(0x00000000), backgroundColor: const Color(0x00000000), fontSize: 18.0, iconSize: 70.0, chronoSize: 24.0, isRecordingAudio: isRecordingAudio, isDeleteAudio: isDeleteAudio,
            onRecordComplete: (audioPath, audioCount) async {
              logFirebaseEvent('CustomWidget_CALLBACK_2');
              logFirebaseEvent('CustomWidget_update_page_state');
              logFirebaseEvent('CustomWidget_update_page_state');
              audioCount = (() { final dynamic computed = audioCount; return computed; })();
              safeSetState(() {});
              logFirebaseEvent('CustomWidget_update_page_state');
              audioPath = (() { final dynamic computed = audioPath; return computed; })();
              safeSetState(() {});
            },
            onAudioAutoStop: (_) async {},
            onAudioError: (audioError) async {
              logFirebaseEvent('CustomWidget_CALLBACK_1');
              logFirebaseEvent('CustomWidget_update_page_state');
              logFirebaseEvent('CustomWidget_update_page_state');
              audioError = true;
              safeSetState(() {});
              logFirebaseEvent('CustomWidget_update_page_state');
              isAudioReady = false;
              safeSetState(() {});
              logFirebaseEvent('CustomWidget_update_page_state');
              isDeleteAudio = true;
              safeSetState(() {});
              logFirebaseEvent('CustomWidget_update_page_state');
              isRecordingAudio = false;
              safeSetState(() {});
              logFirebaseEvent('CustomWidget_conditional');
              if (((() { final dynamic computed = ((audioError).toString() == ('true').toString()); return computed; })()) == true) {
                logFirebaseEvent('CustomWidget_informational_dialog');
                await showDialog(
                  context: context,
                  builder: (alertDialogContext) => AlertDialog(title: Text(AppLocalizations.of(context)!.tyString9), content: Text(AppLocalizations.of(context)!.tyString13), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('OK'))]),
                );
                logFirebaseEvent('CustomWidget_update_page_state');
                audioError = false;
                safeSetState(() {});
              }
            },
          ),
        ),
    );
  }

  Widget _buildRecordConditionalBuilder(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
      [
        SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
          onPressed: () async {
            logFirebaseEvent('Button_ON_TAP');
            logFirebaseEvent('Button_update_page_state');
            logFirebaseEvent('Button_update_page_state');
            isAudioReady = true;
            safeSetState(() {});
            logFirebaseEvent('Button_update_page_state');
            isRecordingAudio = true;
            safeSetState(() {});
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: context.appColors.tertiary,
            foregroundColor: context.appColors.alternate,
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
          ),
          icon: Icon(Icons.fiber_manual_record_rounded, color: context.appColors.error, size: 24.0),
          label: Text(AppLocalizations.of(context)!.record, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
        )),
        [
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Expanded(flex: 1, child:
                SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
                  onPressed: () async {
                    logFirebaseEvent('Button_ON_TAP');
                    logFirebaseEvent('Button_update_page_state');
                    isRecordingAudio = false;
                    safeSetState(() {});
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: context.appColors.primaryText,
                    foregroundColor: context.appColors.primaryBackground,
                    elevation: 0.0,
                    padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
                  icon: const Icon(Icons.stop_sharp, size: 24.0),
                  label: Text(AppLocalizations.of(context)!.stop, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryBackground)),
                )),
              ),
            ],
          ),
          _buildResetRow(context),
        ][0],
      ][0],
    );
  }

  Widget _buildResetRow(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        SizedBox(width: MediaQuery.sizeOf(context).width * 0.45, height: 60.0, child: FullButton(
          onPressed: () async {
            logFirebaseEvent('Button_ON_TAP');
            logFirebaseEvent('Button_update_page_state');
            isDeleteAudio = false;
            safeSetState(() {});
            logFirebaseEvent('Button_wait');
            logFirebaseEvent('Button_wait');
            await Future.delayed(const Duration(milliseconds: 600));
            logFirebaseEvent('Button_update_page_state');
            logFirebaseEvent('Button_update_page_state');
            isRecordingAudio = false;
            safeSetState(() {});
            logFirebaseEvent('Button_update_page_state');
            isDeleteAudio = true;
            safeSetState(() {});
            logFirebaseEvent('Button_update_page_state');
            isAudioReady = false;
            safeSetState(() {});
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: context.appColors.secondaryBackground,
            foregroundColor: context.appColors.primaryText,
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          loadingColor: context.appColors.primaryText,
          child: Text(AppLocalizations.of(context)!.reset, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryText)),
        )),
        _buildCloneButton(context),
      ],
    );
  }

  Widget _buildCloneButton(BuildContext context) {
    return SizedBox(width: MediaQuery.sizeOf(context).width * 0.45, height: 60.0, child: FullButton(
      onPressed: () async {
        logFirebaseEvent('Button_ON_TAP');
        logFirebaseEvent('Button_conditional');
        if ((hasVocal) == true) {
          logFirebaseEvent('Button_update_page_state');
          isDeleteAudio = false;
          safeSetState(() {});
          logFirebaseEvent('Button_wait');
          logFirebaseEvent('Button_wait');
          await Future.delayed(const Duration(milliseconds: 600));
          logFirebaseEvent('Button_update_page_state');
          logFirebaseEvent('Button_update_page_state');
          isRecordingAudio = false;
          safeSetState(() {});
          logFirebaseEvent('Button_update_page_state');
          isDeleteAudio = true;
          safeSetState(() {});
          logFirebaseEvent('Button_update_page_state');
          isAudioReady = false;
          safeSetState(() {});
          logFirebaseEvent('Button_play_sound');
          soundPlayers['Sound_d8y'] ??= AudioPlayer();
          if (soundPlayers['Sound_d8y']!.playing) { await soundPlayers['Sound_d8y']!.stop(); }
          soundPlayers['Sound_d8y']!.setVolume(1);
          soundPlayers['Sound_d8y']!.setUrl((audioUnlock).toString()).then((_) => soundPlayers['Sound_d8y']!.play());
          logFirebaseEvent('Button_action_block');
          if (!context.mounted) return;
          await action_blocks.paywallR1(context,);
        } else {
          logFirebaseEvent('Button_action_block');
          await action_blocks.initUp(context,);
          logFirebaseEvent('Button_navigate_to');
          if (!context.mounted) return;
          context.goNamed(UserUpload.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'mediaPath': audioPath, 'mediaType': 'audio', 'mediaCredit': 0, 'language': AppLocalizations.of(context)!.localeName, 'vocalType': 'clone', 'vocalID': 'x'});
        }
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: context.appColors.alternate,
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
      ),
      icon: const Icon(Icons.auto_awesome, size: 24.0),
      loadingColor: context.appColors.alternate,
      child: Text(AppLocalizations.of(context)!.clone, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
    ));
  }

  Widget _buildColumn2(BuildContext context) {
    final userHasVocals = context.select<AppState, bool>((s) => s.userHasVocals);

    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          if ((() { final dynamic vUserHasVocals = userHasVocals; return (((vUserHasVocals).toString() == ('true').toString())); })())
          Expanded(flex: 1, child:
            _buildUservocals(context),
          ),
        ],
      ),
    );
  }

  Widget _buildUservocals(BuildContext context) {
    final userHasVocals = context.select<AppState, bool>((s) => s.userHasVocals);

    return BackendQuery(requestKey: '${queryRequestKey('Api:get User Vocals:userClone', <String, dynamic>{'arg.BearerAuth': '', 'reference': '', 'search': '', 'unique': '', 'override': false}, this, true)}:${backendRefreshes['425'] ?? 0}',
      stream: (limit) => backendStream('425', <String, dynamic>{'arg.BearerAuth': '', 'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
      cache: true, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
      loading: const Center(child: Padding(padding: EdgeInsets.all(0), child: Center(child: CircularProgressIndicator()))),
      builder: (context, query425) =>
      Container(
        decoration: const BoxDecoration(
          color: Colors.transparent,
        ),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Visibility(visible: (() { final dynamic vUserHasVocals = userHasVocals; return (((vUserHasVocals).toString() == ('true').toString())); })(), child:
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
              ListView(
                padding: const EdgeInsets.fromLTRB(0, 0, 0, 120.0),
                shrinkWrap: false,
                scrollDirection: Axis.vertical,
                primary: true,
                children: (() {
                  final items424 = ((queryPath(query425, '\$')) as List? ?? const []);
                  return List<Widget>.generate(items424.length, (userCloneIndex) {
                    final userClone = items424[userCloneIndex];
                    return [
                      InkWell(
                        onLongPress: () async {
                          if (((() { final dynamic computed = (((userClone as dynamic)?['job']).toString() == ('true').toString()); return computed; })()) == true) {
                            var confirmDialogResponse = await showDialog<bool>(
                              context: context,
                              builder: (alertDialogContext) => AlertDialog(
                                title: Text(AppLocalizations.of(context)!.tyString2),
                                content: Text(AppLocalizations.of(context)!.tyString7),
                                actions: [
                                  TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text(AppLocalizations.of(context)!.tyString5)),
                                  TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text(AppLocalizations.of(context)!.tyString4)),
                                ],
                              ),
                            ) ?? false;
                            if (confirmDialogResponse == true) {
                              await actions.userCleanManager(variableServices.authToken, 'vocals', (() { final dynamic computed = (userClone as dynamic)?['id']; return computed; })());
                              await Future.delayed(const Duration(milliseconds: 500));
                            }
                            safeSetState(() { refreshBackendRequest('425'); });
                          }
                        },
                        child:
                        CardCloneList(vocalID: (userClone['id'])?.toString() ?? '', createdAt: functions.parseDate((userClone['created_at'])?.toString() ?? ''), job: ((userClone['job']) as bool?) ?? false, progress: ((userClone['progress']) as num?)?.toDouble() ?? 0.0, name: (userClone['display_name'])?.toString() ?? '', audio: userClone['audio_audio'], unaudio: userClone['audio_unlock'], image: (userClone['image'])?.toString() ?? '', vocalType: vocalType),
                      ),
                    ].first;
                  });
                })().divide(const SizedBox(height: 10.0)),
              ),
            ),
          ),
      ),
    );
  }
}

class _CloneYourVoiceContainer extends StatelessWidget {
  const _CloneYourVoiceContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
      ),
      padding: const EdgeInsets.all(10.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsets.all(20.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.cloneYourVoice,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0, fontWeight: FontWeight.w600),
              ),
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                Text(AppLocalizations.of(context)!.forAHyperRealistic,
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 12.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
