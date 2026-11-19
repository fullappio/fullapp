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
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(1.0), child: AppBar(
          backgroundColor: AppTheme.of(context).alternate,
          automaticallyImplyLeading: false,
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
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
            HeaderMedia(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: AppLocalizations.of(context).getText('txt_ed4dde8cf0d45559', fallback: 'audio', variables: {}), vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
            Container(
              width: MediaQuery.sizeOf(context).width * 1.00,
              height: 120.0,
              decoration: BoxDecoration(
                color: AppTheme.of(context).secondaryBackground,
                borderRadius: BorderRadius.circular(10.0),
                border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).accent1, width: 2.0)),
              ),
              padding: EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Container(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, child:
                  custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: Color(0x00000000), recordingColor: Color(0x00000000), backgroundColor: Color(0x00000000), fontSize: 18.0, iconSize: 45.0, chronoSize: 24.0, isRecordingAudio: false, isDeleteAudio: false,
                    onRecordComplete: null,
                    onAudioAutoStop: null,
                    onAudioError: null,
                  ),
                ),
            ),
            Expanded(flex: 1, child:
              Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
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
                            decoration: BoxDecoration(
                              color: Colors.transparent,
                            ),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              [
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
                                          icon: Icon(Icons.stop_sharp, size: 26.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: MediaQuery.sizeOf(context).width * 1.00,
                                            height: 60.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: AppTheme.of(context).primaryText,
                                            textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).primaryBackground),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ][0],
                                    ),
                                  ],
                                ),
                                Row(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.spaceAround,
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
                                        borderSide: BorderSide(color: AppTheme.of(context).secondaryBackground, width: 1.0),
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
}
