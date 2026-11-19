import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_media.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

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
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: Color(0xFF000000),
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: AppTheme.of(context).alternate,
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: true,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          child:
            Stack(
              alignment: AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Align(alignment: AlignmentDirectional(0.0, -1.0), child:
                  Container(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                    custom_widgets.CameraRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, maxWidth: 1.0, maxHeight: 1.0, isRecordingVideo: false, isSwitchCamera: false, isDeleteVideo: false, timerBottomPadding: 100.0, timerFontSize: 16.0, timerColor: Color(0x00000000),
                      onRecordComplete: null,
                      onVideoAutoStop: null,
                      onVideoError: null,
                    ),
                  ),
                ),
                HeaderMedia(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: AppLocalizations.of(context).getText('txt_c36a8b51a75fc34c', fallback: 'video', variables: {}), vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
                Column(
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
                            Container(
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                [
                                  Column(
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
                                            [
                                              FullButton(
                                                onPressed: () async {
                                                },
                                                text: AppLocalizations.of(context).getText('txt_8a4ff2bd9c13498c', fallback: 'Record', variables: {}),
                                                icon: Icon(Icons.fiber_manual_record_sharp, size: 24.0),
                                                options: FullButtonOptions(
                                                  iconColor: AppTheme.of(context).error,
                                                  iconPadding: EdgeInsets.all(0.0),
                                                  width: MediaQuery.sizeOf(context).width * 1.00,
                                                  height: 60.0,
                                                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                  color: AppTheme.of(context).primary,
                                                  textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate),
                                                  elevation: 0.0,
                                                  borderRadius: BorderRadius.circular(10.0),
                                                ),
                                              ),
                                              FullButton(
                                                onPressed: () async {
                                                },
                                                text: AppLocalizations.of(context).getText('txt_d9ad53251f2330a5', fallback: 'Stop', variables: {}),
                                                icon: Icon(Icons.stop, size: 24.0),
                                                options: FullButtonOptions(
                                                  iconPadding: EdgeInsets.all(0.0),
                                                  width: MediaQuery.sizeOf(context).width * 1.00,
                                                  height: 60.0,
                                                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                  color: AppTheme.of(context).secondaryBackground,
                                                  textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).primaryText),
                                                  elevation: 0.0,
                                                  borderRadius: BorderRadius.circular(10.0),
                                                ),
                                              ),
                                            ][0],
                                          ),
                                          Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
                                            FullIconButton(
                                              borderColor: AppTheme.of(context).secondaryBackground,
                                              borderWidth: 1.0,
                                              borderRadius: 10.0,
                                              buttonSize: 60.0,
                                              fillColor: AppTheme.of(context).secondaryBackground,
                                              icon: Icon(Icons.flip_camera_android_rounded, color: AppTheme.of(context).primaryText, size: 30.0),
                                              onPressed: () async {
                                                await Future.delayed(const Duration(milliseconds: 500));
                                              },
                                            ),
                                          ),
                                        ],
                                      ),
                                    ],
                                  ),
                                  Row(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.center,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      FullButton(
                                        onPressed: () async {
                                          await Future.delayed(const Duration(milliseconds: 600));
                                        },
                                        text: AppLocalizations.of(context).getText('txt_255857544a9d5ec0', fallback: 'Reset', variables: {}),
                                        icon: Icon(FontAwesomeIcons.redoAlt.data, size: 16.0),
                                        options: FullButtonOptions(
                                          iconColor: AppTheme.of(context).secondaryText,
                                          iconPadding: EdgeInsets.all(0.0),
                                          width: 160.0,
                                          height: 60.0,
                                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                          color: AppTheme.of(context).secondaryBackground,
                                          textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).secondaryText),
                                          elevation: 0.0,
                                          borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                          borderRadius: BorderRadius.circular(10.0),
                                        ),
                                      ),
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 0.0, 0.0), child:
                                        FullButton(
                                          onPressed: () async {
                                          },
                                          text: AppLocalizations.of(context).getText('txt_dc338f6f9a15cfb6', fallback: 'Generate ', variables: {}),
                                          icon: Icon(Icons.auto_awesome_sharp, size: 23.0),
                                          options: FullButtonOptions(
                                            iconColor: AppTheme.of(context).alternate,
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: 160.0,
                                            height: 60.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: AppTheme.of(context).primary,
                                            textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ),
                                    ],
                                  ),
                                ][0],
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ],
            ),
        ),
        ),
      ),
    );
  }
}
