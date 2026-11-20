import '/core/app_theme.dart';
import '/core/widgets.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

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
  double progress = 0.0;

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
              Lottie.asset('assets/files/process_76fe7c4b6d67d2c3_c37996c7140b3cf4.json', width: MediaQuery.sizeOf(context).width * 1.00, height: 300.0, fit: BoxFit.contain, animate: true),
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
