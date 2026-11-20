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
  const UserRecordAudio({super.key, this.vocalName, this.vocalType, this.vocalImage, this.vocalID, this.vocalAuTx, this.vocalAuAu, this.vocalAuUn, this.vocalAuVi});
  final String? vocalName;
  final String? vocalType;
  final String? vocalImage;
  final String? vocalID;
  final String? vocalAuTx;
  final String? vocalAuAu;
  final String? vocalAuUn;
  final String? vocalAuVi;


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
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderMedia(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: AppLocalizations.of(context)!.audio2, vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
            _buildContainer2(context),
            Expanded(flex: 1, child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.end,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    _buildRecordRow2(context),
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
          custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: const Color(0x00000000), recordingColor: const Color(0x00000000), backgroundColor: const Color(0x00000000), fontSize: 18.0, iconSize: 45.0, chronoSize: 24.0, isRecordingAudio: false, isDeleteAudio: false,
            onRecordComplete: (audioPath, audioCount) async {
              audioCount = (() { final dynamic computed = audioCount; return computed; })();
              safeSetState(() {});
              audioPath = (() { final dynamic computed = audioPath; return computed; })();
              safeSetState(() {});
            },
            onAudioAutoStop: (audioStop) async {
              isAudioReady = (() { final dynamic computed = audioStop; return computed; })();
              safeSetState(() {});
            },
            onAudioError: (audioError) async {
              audioError = true;
              safeSetState(() {});
              isAudioReady = false;
              safeSetState(() {});
              isDeleteAudio = true;
              safeSetState(() {});
              isRecordingAudio = false;
              safeSetState(() {});
              if (((() { final dynamic computed = ((audioError).toString() == ('true').toString()); return computed; })()) == true) {
                await showDialog(
                  context: context,
                  builder: (alertDialogContext) => AlertDialog(title: Text(AppLocalizations.of(context)!.tyString9), content: Text(AppLocalizations.of(context)!.tyString13), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('OK'))]),
                );
                audioError = false;
                safeSetState(() {});
              }
            },
          ),
        ),
    );
  }

  Widget _buildRecordRow2(BuildContext context) {
    return Row(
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
              [
                _buildRecordRow(context),
                Row(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.spaceAround,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    SizedBox(width: 160.0, height: 60.0, child: FullButton(
                      onPressed: () async {
                        isDeleteAudio = false;
                        safeSetState(() {});
                        await Future.delayed(const Duration(milliseconds: 600));
                        isDeleteAudio = true;
                        safeSetState(() {});
                        isAudioReady = false;
                        safeSetState(() {});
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
              ][0],
          ),
        ),
      ],
    );
  }

  Widget _buildRecordRow(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Flexible(flex: 1, child:
          InkWell(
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
                  isRecordingAudio = false;
                  safeSetState(() {});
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
          ),
        ),
      ],
    );
  }

  Widget _buildGenerateButton(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 0.0, 0.0), child:
      SizedBox(width: 160.0, height: 60.0, child: FullButton(
        onPressed: () async {
          final creditcheck = await actions.userCreditsCheck(variableServices.authToken, audioCount);
          if (((() { final dynamic computed = ((creditcheck).toString() == ('true').toString()); return computed; })()) == true) {
            if (!context.mounted) return;
            await action_blocks.initUp(context,);
            if (!context.mounted) return;
            context.goNamed(UserUpload.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'mediaPath': audioPath, 'vocalType': (widget.vocalType ?? ''), 'mediaType': 'audio', 'vocalID': (widget.vocalID ?? ''), 'language': AppLocalizations.of(context)!.localeName, 'mediaCredit': audioCount});
          } else {
            isDeleteAudio = false;
            safeSetState(() {});
            await Future.delayed(const Duration(milliseconds: 600));
            isDeleteAudio = true;
            safeSetState(() {});
            isAudioReady = false;
            safeSetState(() {});
            isRecordingAudio = false;
            safeSetState(() {});
            soundPlayers['playUnlockAudio'] ??= AudioPlayer();
            if (soundPlayers['playUnlockAudio']!.playing) { await soundPlayers['playUnlockAudio']!.stop(); }
            soundPlayers['playUnlockAudio']!.setVolume(1);
            soundPlayers['playUnlockAudio']!.setUrl(((widget.vocalAuUn ?? '')).toString()).then((_) => soundPlayers['playUnlockAudio']!.play());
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
