import '/core/app_theme.dart';
import '/core/util.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/card_clone_list.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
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
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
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
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: context.appColors.alternate,
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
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
            Align(alignment: AlignmentDirectional(0.0, -0.5), child:
              HeaderWidget(clean: false, menuVIew: true),
            ),
            Container(
              width: MediaQuery.sizeOf(context).width * 1.00,
              decoration: BoxDecoration(
                color: context.appColors.secondaryBackground,
                borderRadius: BorderRadius.circular(10.0),
                border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
              ),
              padding: EdgeInsets.all(10.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: EdgeInsets.all(20.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text(AppLocalizations.of(context)!.cloneYourVoice,
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 18.0, fontWeight: FontWeight.w600),
                      ),
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                        Text(AppLocalizations.of(context)!.forAHyperRealistic,
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 12.0),
                        ),
                      ),
                    ],
                  ),
                ),
            ),
            Container(
              decoration: BoxDecoration(
                color: context.appColors.primaryBackground,
                borderRadius: BorderRadius.circular(10.0),
                border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
              ),
              padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 10.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Container(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, child:
                  custom_widgets.AudioRecord(width: MediaQuery.sizeOf(context).width * 1.00, height: 120.0, readyText: '', recordingText: '', mainColor: Color(0x00000000), recordingColor: Color(0x00000000), backgroundColor: Color(0x00000000), fontSize: 18.0, iconSize: 70.0, chronoSize: 24.0, isRecordingAudio: false, isDeleteAudio: false,
                    onRecordComplete: null,
                    onAudioAutoStop: null,
                    onAudioError: null,
                  ),
                ),
            ),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
              [
                SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: context.appColors.tertiary,
                    foregroundColor: context.appColors.alternate,
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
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
                          },
                          style: ElevatedButton.styleFrom(
                            backgroundColor: context.appColors.primaryText,
                            foregroundColor: context.appColors.primaryBackground,
                            elevation: 0.0,
                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                          ),
                          icon: Icon(Icons.stop_sharp, size: 24.0),
                          label: Text(AppLocalizations.of(context)!.stop, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryBackground)),
                        )),
                      ),
                    ],
                  ),
                  Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      SizedBox(width: MediaQuery.sizeOf(context).width * 0.45, height: 60.0, child: FullButton(
                        onPressed: () async {
                          await Future.delayed(const Duration(milliseconds: 600));
                        },
                        style: ElevatedButton.styleFrom(
                          backgroundColor: context.appColors.secondaryBackground,
                          foregroundColor: context.appColors.primaryText,
                          elevation: 0.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                        ),
                        loadingColor: context.appColors.primaryText,
                        child: Text(AppLocalizations.of(context)!.reset, style: context.appTextStyles.titleSmall.override(color: context.appColors.primaryText)),
                      )),
                      SizedBox(width: MediaQuery.sizeOf(context).width * 0.45, height: 60.0, child: ElevatedButton.icon(
                        onPressed: () async {
                        },
                        style: ElevatedButton.styleFrom(
                          backgroundColor: context.appColors.primary,
                          foregroundColor: context.appColors.alternate,
                          elevation: 0.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                        ),
                        icon: Icon(Icons.auto_awesome, size: 24.0),
                        label: Text(AppLocalizations.of(context)!.clone, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
                      )),
                    ],
                  ),
                ][0],
              ][0],
            ),
            Expanded(flex: 1, child:
              Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    Expanded(flex: 1, child:
                      BackendQuery(requestKey: queryRequestKey('425:Api:get User Vocals', <String, dynamic>{'arg.BearerAuth': '', 'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
                        stream: (limit) => backendStream('425', <String, dynamic>{'arg.BearerAuth': '', 'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
                        cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
                        loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
                        builder: (context, query425) =>
                        Container(
                          decoration: BoxDecoration(
                            color: Colors.transparent,
                          ),
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          child:
                            Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                              ListView(
                                padding: EdgeInsets.fromLTRB(0, 0, 0, 120.0),
                                primary: false,
                                shrinkWrap: true,
                                scrollDirection: Axis.vertical,
                                children: (() {
                                  final items424 = ((queryPath(query425, '\$')) as List? ?? const []);
                                  return List<Widget>.generate(items424.length, (userCloneIndex) {
                                    final userClone = items424[userCloneIndex];
                                    return [
                                      CardCloneList(vocalType: AppLocalizations.of(context)!.vocalType, name: (userClone['display_name'])?.toString() ?? '', job: ((userClone['job']) as bool?) ?? false, vocalID: (userClone['id'])?.toString() ?? '', image: (userClone['image'])?.toString() ?? '', progress: ((userClone['progress']) as num?)?.toDouble() ?? 0.0, createdAt: DateTime.now(), audio: userClone['audio_audio'], unaudio: userClone['audio_unlock']),
                                    ].first;
                                  });
                                })().divide(SizedBox(height: 10.0)),
                              ),
                            ),
                        ),
                      ),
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
