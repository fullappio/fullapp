import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

class UserUpload extends StatefulWidget {
  const UserUpload({super.key, this.mediaPath, this.vocalType, this.mediaType, this.vocalID, this.language, this.mediaCredit});
  final String? mediaPath;
  final String? vocalType;
  final String? mediaType;
  final String? vocalID;
  final String? language;
  final int? mediaCredit;


  static String routeName = 'UserUpload';
  static String routePath = '/userUpload';

  @override
  State<UserUpload> createState() => _UserUploadState();
}

class _UserUploadState extends State<UserUpload> {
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
  double progress = 0.0;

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
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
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
            HeaderWidget(clean: true, menuVIew: false),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(20.0, 50.0, 20.0, 0.0), child:
              Text(AppLocalizations.of(context)!.aiProcessing,
                textAlign: TextAlign.center,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 24.0),
              ),
            ),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 50.0, 0.0, 0.0), child:
              Lottie.asset('assets/files/process_80e4fe6bf9964172_a0bc004c0df8129f.json', width: MediaQuery.sizeOf(context).width * 1.00, height: 300.0, fit: BoxFit.contain, animate: true),
            ),
            Text(AppLocalizations.of(context)!.theTimeDependsOn,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 14.0),
            ),
            Flexible(flex: 1, child:
              Container(
                decoration: BoxDecoration(
                  color: Colors.transparent,
                ),
                padding: EdgeInsetsDirectional.fromSTEB(20.0, 20.0, 20.0, 0.0),
                alignment: AlignmentDirectional(-1.0, -1.0),
                child:
                  LinearPercentIndicator(percent: 0.00, lineHeight: 30.0, animation: true, animateFromLastPercent: true, progressColor: context.appColors.primary, backgroundColor: context.appColors.secondaryBackground, barRadius: Radius.circular(15.0), padding: EdgeInsets.zero),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
