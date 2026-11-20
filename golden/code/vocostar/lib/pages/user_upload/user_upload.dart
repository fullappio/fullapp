import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/components/header_widget.dart';
import '/pages/user_clone/user_clone.dart';
import '/pages/user_library/user_library.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';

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
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }
  double progress = 0.0;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      if (((() { final dynamic vMediaType = (widget.mediaType ?? ''); final dynamic computed = ((vMediaType).toString() == ('text').toString()); return computed; })()) == true) {
        await actions.userMediaConverter(variableServices.authToken, (widget.vocalID ?? ''), (widget.mediaType ?? ''), (widget.vocalType ?? ''), (() { final dynamic vLanguage = (widget.language ?? ''); final dynamic vMediaCredit = (widget.mediaCredit ?? 0); final dynamic vMediaPath = (widget.mediaPath ?? ''); final dynamic computed = <String, dynamic>{'text_src': vMediaPath, 'language': vLanguage, 'credits': vMediaCredit}; return computed; })(), (widget.mediaCredit ?? 0));
        appState.uploadProgress = 1.0;
      } else {
        final uploadedUrl = await actions.userMediaUpload((widget.mediaPath ?? ''), variableServices.authUserId, variableServices.authToken);
        if (((() { final dynamic computed = !['', 'null', '[]', '{}'].contains((uploadedUrl)?.toString() ?? ''); return computed; })()) == true) {
          if (((() { final dynamic vMediaType = (widget.mediaType ?? ''); final dynamic computed = ((vMediaType).toString() == ('video').toString()); return computed; })()) == true) {
            await actions.userMediaConverter(variableServices.authToken, (widget.vocalID ?? ''), (widget.mediaType ?? ''), (widget.vocalType ?? ''), (() { final dynamic vMediaCredit = (widget.mediaCredit ?? 0); final dynamic computed = <String, dynamic>{'video_src': uploadedUrl, 'credits': vMediaCredit}; return computed; })(), (widget.mediaCredit ?? 0));
          } else {
            if (((() { final dynamic vVocalType = (widget.vocalType ?? ''); final dynamic computed = ((vVocalType).toString() == ('clone').toString()); return computed; })()) == true) {
              // ignore: unused_local_variable
              final apiResultj18 = await PostUserVocalsCall.call(bearerAuth: variableServices.authToken, language: (widget.language ?? ''), refs: (() { final dynamic computed = uploadedUrl; return computed; })());
            } else {
              await actions.userMediaConverter(variableServices.authToken, (widget.vocalID ?? ''), (widget.mediaType ?? ''), (widget.vocalType ?? ''), (() { final dynamic vMediaCredit = (widget.mediaCredit ?? 0); final dynamic computed = <String, dynamic>{'audio_src': uploadedUrl, 'credits': vMediaCredit}; return computed; })(), (widget.mediaCredit ?? 0));
            }
          }
          actions.userMediaCleanLocal((widget.mediaPath ?? ''));
        }
      }
      await actions.userCreditsUpdate(appState.userCredits, (widget.mediaCredit ?? 0));
      await Future.delayed(const Duration(milliseconds: 2000));
      if (((() { final dynamic vVocalType = (widget.vocalType ?? ''); final dynamic computed = ((vVocalType).toString() == ('clone').toString()); return computed; })()) == true) {
        appState.userHasVocals = true;
        if (!mounted) return;
        context.goNamed(UserClone.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
      } else {
        appState.userHasMedia = true;
        if (!mounted) return;
        AppEventService.instance.triggerAppEvent(GetUserMedia(timestamp: DateTime.now(), waitForCompletion: false,), context: context,);
        context.goNamed(UserLibrary.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
      }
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
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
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
            const HeaderWidget(clean: true, menuVIew: false),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 50.0, 20.0, 0.0), child:
              Text(AppLocalizations.of(context)!.aiProcessing,
                textAlign: TextAlign.center,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 24.0),
              ),
            ),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 50.0, 0.0, 0.0), child:
              Lottie.asset('assets/files/process_80e4fe6bf9964172_a0bc004c0df8129f.json', width: MediaQuery.sizeOf(context).width * 1.00, height: 300.0, fit: BoxFit.contain, animate: true),
            ),
            Text(AppLocalizations.of(context)!.theTimeDependsOn,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 14.0),
            ),
            const Flexible(flex: 1, child:
              _Container2(),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

class _Container2 extends StatelessWidget {
  const _Container2();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(20.0, 20.0, 20.0, 0.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        LinearPercentIndicator(percent: 0.00, lineHeight: 30.0, animation: true, animateFromLastPercent: true, progressColor: context.appColors.primary, backgroundColor: context.appColors.secondaryBackground, barRadius: const Radius.circular(15.0), padding: EdgeInsets.zero),
    );
  }
}
