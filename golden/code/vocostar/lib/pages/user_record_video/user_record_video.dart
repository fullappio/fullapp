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

class UserRecordVideo extends StatefulWidget {
  const UserRecordVideo({super.key, this.vocalName, this.vocalImage, this.vocalAuAu, this.vocalID, this.vocalAuVi, this.vocalAuTx, this.vocalAuUn, this.vocalType});
  final String? vocalName;
  final String? vocalImage;
  final String? vocalAuAu;
  final String? vocalID;
  final String? vocalAuVi;
  final String? vocalAuTx;
  final String? vocalAuUn;
  final String? vocalType;


  static String routeName = 'UserRecordVideo';
  static String routePath = '/userRecordVideo';

  @override
  State<UserRecordVideo> createState() => _UserRecordVideoState();
}

class _UserRecordVideoState extends State<UserRecordVideo> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }
  int videoCount = 0;
  bool isRecordingVideo = false;
  bool isSwitchCamera = false;
  bool isDeleteVideo = false;
  String videoPath = '';
  bool isVideoReady = false;
  bool videoError = false;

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
        backgroundColor: const Color(0xFF000000),
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: context.appColors.alternate,
          automaticallyImplyLeading: true,
          leading: IconButton(icon: const Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: const IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: true,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body:
        SizedBox(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          child:
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                _buildCustomWidget(context),
                HeaderMedia(vocalName: (widget.vocalName ?? ''), vocalImage: (widget.vocalImage ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), vocalAuTx: (widget.vocalAuTx ?? ''), menu: AppLocalizations.of(context)!.video2, headerType: 'recorder', vocalType: (widget.vocalType ?? '')),
                _buildRecordColumn2(context),
              ],
            ),
        ),
      ),
    );
  }

  Widget _buildCustomWidget(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(0.0, -1.0), child:
      SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.95, child:
        custom_widgets.CameraRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.95, maxWidth: 1.0, maxHeight: 1.0, isRecordingVideo: isRecordingVideo, isSwitchCamera: isSwitchCamera, isDeleteVideo: isDeleteVideo, timerBottomPadding: 100.0, timerFontSize: 24.0, timerColor: const Color(0xFFFFFFFF),
          onRecordComplete: (videoPath, videoCount) async {
            logFirebaseEvent('CustomWidget_CALLBACK_1');
            logFirebaseEvent('CustomWidget_update_page_state');
            logFirebaseEvent('CustomWidget_update_page_state');
            videoCount = (() { final dynamic computed = videoCount; return computed; })();
            safeSetState(() {});
            logFirebaseEvent('CustomWidget_update_page_state');
            videoPath = (() { final dynamic computed = videoPath; return computed; })();
            safeSetState(() {});
          },
          onVideoAutoStop: (videoStop) async {
            logFirebaseEvent('CustomWidget_CALLBACK_2');
            logFirebaseEvent('CustomWidget_update_page_state');
            isVideoReady = (() { final dynamic computed = videoStop; return computed; })();
            safeSetState(() {});
          },
          onVideoError: (videoError) async {
            logFirebaseEvent('CustomWidget_CALLBACK_3');
            logFirebaseEvent('CustomWidget_update_page_state');
            logFirebaseEvent('CustomWidget_update_page_state');
            videoError = true;
            safeSetState(() {});
            logFirebaseEvent('CustomWidget_update_page_state');
            isVideoReady = false;
            safeSetState(() {});
            logFirebaseEvent('CustomWidget_update_page_state');
            isDeleteVideo = true;
            safeSetState(() {});
            logFirebaseEvent('CustomWidget_update_page_state');
            isRecordingVideo = false;
            safeSetState(() {});
            logFirebaseEvent('CustomWidget_conditional');
            if (((() { final dynamic computed = ((videoError).toString() == ('true').toString()); return computed; })()) == true) {
              logFirebaseEvent('CustomWidget_informational_dialog');
              await showDialog(
                context: context,
                builder: (alertDialogContext) => AlertDialog(title: Text(AppLocalizations.of(context)!.tyString9), content: Text(AppLocalizations.of(context)!.tyString14), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('OK'))]),
              );
              logFirebaseEvent('CustomWidget_update_page_state');
              videoError = false;
              safeSetState(() {});
            }
          },
        ),
      ),
    );
  }

  Widget _buildRecordColumn2(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.end,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 20.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Flexible(flex: 1, child:
                _buildRecordContainer(context),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildRecordContainer(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        [
          _buildRecordColumn(context),
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              SizedBox(width: 160.0, height: 60.0, child: FullButton(
                onPressed: () async {
                  logFirebaseEvent('Button_ON_TAP');
                  logFirebaseEvent('Button_update_page_state');
                  isDeleteVideo = false;
                  safeSetState(() {});
                  logFirebaseEvent('Button_wait');
                  logFirebaseEvent('Button_wait');
                  await Future.delayed(const Duration(milliseconds: 600));
                  logFirebaseEvent('Button_update_page_state');
                  logFirebaseEvent('Button_update_page_state');
                  isDeleteVideo = true;
                  safeSetState(() {});
                  logFirebaseEvent('Button_update_page_state');
                  isVideoReady = false;
                  safeSetState(() {});
                  logFirebaseEvent('Button_update_page_state');
                  isRecordingVideo = false;
                  safeSetState(() {});
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.secondaryBackground,
                  foregroundColor: context.appColors.secondaryText,
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0x00000000), width: 1.0)),
                ),
                icon: Icon(FontAwesomeIcons.rotateRight.data, color: context.appColors.secondaryText, size: 16.0),
                loadingColor: context.appColors.secondaryText,
                child: Text(AppLocalizations.of(context)!.reset, style: context.appTextStyles.titleSmall.override(color: context.appColors.secondaryText)),
              )),
              _buildGenerateButton(context),
            ],
          ),
        ][0],
    );
  }

  Widget _buildRecordColumn(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: <Widget>[
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Flexible(flex: 1, child:
              _buildIsrecording(context),
            ),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
              Material(
                color: context.appColors.secondaryBackground,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: context.appColors.secondaryBackground, width: 1.0)),
                clipBehavior: Clip.antiAlias,
                child: InkWell(
                  onTap: () async {
                    logFirebaseEvent('isSwitchCamera_ON_TAP');
                    logFirebaseEvent('isSwitchCamera_update_page_state');
                    isSwitchCamera = false;
                    safeSetState(() {});
                    logFirebaseEvent('isSwitchCamera_wait');
                    logFirebaseEvent('isSwitchCamera_wait');
                    await Future.delayed(const Duration(milliseconds: 500));
                    logFirebaseEvent('isSwitchCamera_update_page_state');
                    isSwitchCamera = true;
                    safeSetState(() {});
                  },
                  child: SizedBox(width: 60.0, height: 60.0, child: Center(child: Icon(Icons.flip_camera_android_rounded, color: context.appColors.primaryText, size: 30.0))),
                ),
              ),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildIsrecording(BuildContext context) {
    return [
      SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
        onPressed: () async {
          logFirebaseEvent('record_ON_TAP');
          logFirebaseEvent('record_update_page_state');
          logFirebaseEvent('record_update_page_state');
          isRecordingVideo = true;
          safeSetState(() {});
          logFirebaseEvent('record_update_page_state');
          isVideoReady = false;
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
          logFirebaseEvent('strop_ON_TAP');
          logFirebaseEvent('strop_update_page_state');
          logFirebaseEvent('strop_update_page_state');
          isRecordingVideo = false;
          safeSetState(() {});
          logFirebaseEvent('strop_update_page_state');
          isVideoReady = true;
          safeSetState(() {});
        },
        style: ElevatedButton.styleFrom(
          backgroundColor: context.appColors.secondaryBackground,
          foregroundColor: context.appColors.primaryText,
          elevation: 0.0,
          padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
        ),
        icon: const Icon(Icons.stop, size: 24.0),
        label: Text(AppLocalizations.of(context)!.stop, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryText)),
      )),
    ][0];
  }

  Widget _buildGenerateButton(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 0.0, 0.0), child:
      SizedBox(width: 160.0, height: 60.0, child: FullButton(
        onPressed: () async {
          logFirebaseEvent('Button_ON_TAP');
          logFirebaseEvent('Button_custom_action');
          final creditCheck = await actions.userCreditsCheck(variableServices.authToken, videoCount);
          logFirebaseEvent('Button_conditional');
          if (creditCheck == true) {
            logFirebaseEvent('Button_action_block');
            if (!context.mounted) return;
            await action_blocks.initUp(context,);
            logFirebaseEvent('Button_navigate_to');
            if (!context.mounted) return;
            context.goNamed(UserUpload.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'mediaPath': videoPath, 'mediaType': 'video', 'mediaCredit': videoCount, 'language': AppLocalizations.of(context)!.localeName, 'vocalType': (widget.vocalType ?? ''), 'vocalID': (widget.vocalID ?? '')});
          } else {
            logFirebaseEvent('Button_play_sound');
            soundPlayers['playUnlockVideo'] ??= AudioPlayer();
            if (soundPlayers['playUnlockVideo']!.playing) { await soundPlayers['playUnlockVideo']!.stop(); }
            soundPlayers['playUnlockVideo']!.setVolume(1);
            soundPlayers['playUnlockVideo']!.setUrl(((widget.vocalAuUn ?? '')).toString()).then((_) => soundPlayers['playUnlockVideo']!.play());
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
