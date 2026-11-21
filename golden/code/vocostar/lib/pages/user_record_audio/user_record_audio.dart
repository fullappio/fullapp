import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/header_media.dart';
import '/pages/user_upload/user_upload.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import '/core/navigation.dart';
import '/core/widgets/full_button.dart';

class UserRecordAudio extends StatefulWidget {
  const UserRecordAudio({super.key, this.vocalName, this.vocalImage, this.vocalAuAu, this.vocalID, this.vocalAuVi, this.vocalAuTx, this.vocalAuUn, this.vocalType});
  final String? vocalName;
  final String? vocalImage;
  final String? vocalAuAu;
  final String? vocalID;
  final String? vocalAuVi;
  final String? vocalAuTx;
  final String? vocalAuUn;
  final String? vocalType;


  static String routeName = 'UserRecordAudio';
  static String routePath = '/userRecordAudio';

  @override
  State<UserRecordAudio> createState() => _UserRecordAudioState();
}

class _UserRecordAudioState extends State<UserRecordAudio> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }
  bool isPlayVocal = false;
  bool isSend = false;
  bool view = false;
  int audioCount = 0;
  bool isRecordingAudio = false;
  bool isDeleteAudio = false;
  String audioPath = '';
  bool isAudioReady = false;
  bool audioError = false;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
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
        appBar: PreferredSize(preferredSize: const Size.fromHeight(1.0), child: AppBar(
          backgroundColor: context.appColors.alternate,
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
          toolbarHeight: 1.0,
        )),
        body:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderMedia(vocalName: (widget.vocalName ?? ''), vocalImage: (widget.vocalImage ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), vocalAuTx: (widget.vocalAuTx ?? ''), menu: AppLocalizations.of(context)!.audio2, headerType: 'recorder', vocalType: (widget.vocalType ?? '')),
            _buildContainer2(context),
            Expanded(flex: 1, child:
              _buildRecordColumn(context),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildContainer2(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 120.0,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, child:
          custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: const Color(0x00000000), recordingColor: const Color(0x00000000), backgroundColor: const Color(0x00000000), fontSize: 18.0, iconSize: 45.0, chronoSize: 24.0, isRecordingAudio: isRecordingAudio, isDeleteAudio: isDeleteAudio,
            onRecordComplete: (audioPath, audioCount) async {
              logFirebaseEvent('CustomWidget_CALLBACK_3');
              logFirebaseEvent('CustomWidget_update_page_state');
              logFirebaseEvent('CustomWidget_update_page_state');
              audioCount = (() { final dynamic computed = audioCount; return computed; })();
              safeSetState(() {});
              logFirebaseEvent('CustomWidget_update_page_state');
              audioPath = (() { final dynamic computed = audioPath; return computed; })();
              safeSetState(() {});
            },
            onAudioAutoStop: (audioStop) async {
              logFirebaseEvent('CustomWidget_CALLBACK_2');
              logFirebaseEvent('CustomWidget_update_page_state');
              isAudioReady = (() { final dynamic computed = audioStop; return computed; })();
              safeSetState(() {});
            },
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

  Widget _buildRecordColumn(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.end,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Flexible(flex: 1, child:
                Container(
                  height: 100.0,
                  decoration: const BoxDecoration(
                    color: Colors.transparent,
                  ),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    _buildAudio(context),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildAudio(BuildContext context) {
    return [
      Row(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          Flexible(flex: 1, child:
            _buildIsrecording(context),
          ),
        ],
      ),
      Row(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.spaceAround,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          SizedBox(width: 160.0, height: 60.0, child: FullButton(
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
              isDeleteAudio = true;
              safeSetState(() {});
              logFirebaseEvent('Button_update_page_state');
              isAudioReady = false;
              safeSetState(() {});
              logFirebaseEvent('Button_update_page_state');
              isRecordingAudio = false;
              safeSetState(() {});
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: context.appColors.secondaryBackground,
              foregroundColor: context.appColors.secondaryText,
              elevation: 0.0,
              padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: context.appColors.secondaryBackground, width: 1.0)),
            ),
            icon: Icon(FontAwesomeIcons.rotateRight.data, color: context.appColors.secondaryText, size: 16.0),
            loadingColor: context.appColors.secondaryText,
            child: Text(AppLocalizations.of(context)!.reset, style: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText)),
          )),
          _buildGenerateButton(context),
        ],
      ),
    ][0];
  }

  Widget _buildIsrecording(BuildContext context) {
    return InkWell(
      onTap: () async {
        isDeleteAudio = false;
        safeSetState(() {});
        isRecordingAudio = true;
        safeSetState(() {});
        isAudioReady = true;
        safeSetState(() {});
      },
      child:
      [
        SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
          onPressed: () async {
            logFirebaseEvent('Button_ON_TAP');
            logFirebaseEvent('Button_update_page_state');
            isRecordingAudio = true;
            safeSetState(() {});
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: context.appColors.primary,
            foregroundColor: context.appColors.alternate,
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          icon: Icon(Icons.fiber_manual_record_sharp, color: context.appColors.error, size: 24.0),
          label: Text(AppLocalizations.of(context)!.record, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
        )),
        SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
          onPressed: () async {
            logFirebaseEvent('Button_ON_TAP');
            logFirebaseEvent('Button_update_page_state');
            logFirebaseEvent('Button_update_page_state');
            isRecordingAudio = false;
            safeSetState(() {});
            logFirebaseEvent('Button_update_page_state');
            isAudioReady = true;
            safeSetState(() {});
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: context.appColors.primaryText,
            foregroundColor: context.appColors.primaryBackground,
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          icon: const Icon(Icons.stop_sharp, size: 26.0),
          label: Text(AppLocalizations.of(context)!.stop, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryBackground)),
        )),
      ][0],
    );
  }

  Widget _buildGenerateButton(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 0.0, 0.0), child:
      SizedBox(width: 160.0, height: 60.0, child: FullButton(
        onPressed: () async {
          logFirebaseEvent('Button_ON_TAP');
          logFirebaseEvent('Button_custom_action');
          final creditcheck = await actions.userCreditsCheck(variableServices.authToken, audioCount);
          logFirebaseEvent('Button_conditional');
          if (creditcheck == true) {
            logFirebaseEvent('Button_action_block');
            if (!context.mounted) return;
            await action_blocks.initUp(context,);
            logFirebaseEvent('Button_navigate_to');
            if (!context.mounted) return;
            context.goNamed(UserUpload.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'mediaPath': audioPath, 'mediaType': 'audio', 'mediaCredit': audioCount, 'language': AppLocalizations.of(context)!.localeName, 'vocalType': (widget.vocalType ?? ''), 'vocalID': (widget.vocalID ?? '')});
          } else {
            logFirebaseEvent('Button_update_page_state');
            isDeleteAudio = false;
            safeSetState(() {});
            logFirebaseEvent('Button_wait');
            logFirebaseEvent('Button_wait');
            await Future.delayed(const Duration(milliseconds: 600));
            logFirebaseEvent('Button_update_page_state');
            logFirebaseEvent('Button_update_page_state');
            isDeleteAudio = true;
            safeSetState(() {});
            logFirebaseEvent('Button_update_page_state');
            isAudioReady = false;
            safeSetState(() {});
            logFirebaseEvent('Button_update_page_state');
            isRecordingAudio = false;
            safeSetState(() {});
            logFirebaseEvent('Button_play_sound');
            soundPlayers['playUnlockAudio'] ??= AudioPlayer();
            if (soundPlayers['playUnlockAudio']!.playing) { await soundPlayers['playUnlockAudio']!.stop(); }
            soundPlayers['playUnlockAudio']!.setVolume(1);
            soundPlayers['playUnlockAudio']!.setUrl(((widget.vocalAuUn ?? '')).toString()).then((_) => soundPlayers['playUnlockAudio']!.play());
            logFirebaseEvent('Button_action_block');
            if (!context.mounted) return;
            await action_blocks.paywallR1(context,);
          }
        },
        style: ElevatedButton.styleFrom(
          backgroundColor: context.appColors.primary,
          foregroundColor: context.appColors.alternate,
          elevation: 0.0,
          padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
        ),
        icon: Icon(Icons.auto_awesome_sharp, color: context.appColors.alternate, size: 23.0),
        loadingColor: context.appColors.alternate,
        child: Text(AppLocalizations.of(context)!.generate2, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
      )),
    );
  }
}
