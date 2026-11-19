import '/core/app_theme.dart';
import '/core/util.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_media.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import '/core/widgets/full_button.dart';

class UserRecordVideo extends StatefulWidget {
  const UserRecordVideo({super.key, this.vocalName, this.vocalAuVi, this.vocalImage, this.vocalType, this.vocalID, this.vocalAuUn, this.vocalAuAu, this.vocalAuTx});
  final String? vocalName;
  final String? vocalAuVi;
  final String? vocalImage;
  final String? vocalType;
  final String? vocalID;
  final String? vocalAuUn;
  final String? vocalAuAu;
  final String? vocalAuTx;


  static String routeName = 'UserRecordVideo';
  static String routePath = '/userRecordVideo';

  @override
  State<UserRecordVideo> createState() => _UserRecordVideoState();
}

class _UserRecordVideoState extends State<UserRecordVideo> {
  int videoCount = 0;
  bool isRecordingVideo = false;
  bool isSwitchCamera = false;
  bool isDeleteVideo = false;
  String videoPath = '';
  bool isVideoReady = false;
  bool videoError = false;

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
        body: SafeArea(
          top: true,
          child:
        SizedBox(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          child:
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Align(alignment: const AlignmentDirectional(0.0, -1.0), child:
                  SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                    custom_widgets.CameraRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, maxWidth: 1.0, maxHeight: 1.0, isRecordingVideo: false, isSwitchCamera: false, isDeleteVideo: false, timerBottomPadding: 100.0, timerFontSize: 16.0, timerColor: const Color(0x00000000),
                      onRecordComplete: null,
                      onVideoAutoStop: null,
                      onVideoError: null,
                    ),
                  ),
                ),
                HeaderMedia(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: AppLocalizations.of(context)!.video2, vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
                const _RecordColumn(),
              ],
            ),
        ),
        ),
      ),
    );
  }
}

class _RecordColumn extends StatelessWidget {
  const _RecordColumn();

  @override
  Widget build(BuildContext context) {
    return const Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.end,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 20.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Flexible(flex: 1, child:
                _RecordContainer(),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _RecordContainer extends StatelessWidget {
  const _RecordContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        [
          const Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.end,
            children: <Widget>[
              _RecordRow(),
            ],
          ),
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              SizedBox(width: 160.0, height: 60.0, child: FullButton(
                onPressed: () async {
                  await Future.delayed(const Duration(milliseconds: 600));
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
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 0.0, 0.0), child:
                SizedBox(width: 160.0, height: 60.0, child: ElevatedButton.icon(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: context.appColors.primary,
                    foregroundColor: context.appColors.alternate,
                    elevation: 0.0,
                    padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                  ),
                  icon: Icon(Icons.auto_awesome_sharp, color: context.appColors.alternate, size: 23.0),
                  label: Text(AppLocalizations.of(context)!.generate2, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
                )),
              ),
            ],
          ),
        ][0],
    );
  }
}

class _RecordRow extends StatelessWidget {
  const _RecordRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Flexible(flex: 1, child:
          [
            SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
              onPressed: () async {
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
          ][0],
        ),
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
          Material(
            color: context.appColors.secondaryBackground,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: context.appColors.secondaryBackground, width: 1.0)),
            clipBehavior: Clip.antiAlias,
            child: InkWell(
              onTap: () async {
                await Future.delayed(const Duration(milliseconds: 500));
              },
              child: SizedBox(width: 60.0, height: 60.0, child: Center(child: Icon(Icons.flip_camera_android_rounded, color: context.appColors.primaryText, size: 30.0))),
            ),
          ),
        ),
      ],
    );
  }
}
