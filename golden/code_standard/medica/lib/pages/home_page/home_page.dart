import '/core/app_theme.dart';
import '/custom_code/functions/index.dart' as functions;
import '/components/privacy_note.dart';
import '/components/patient_help.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

/// Accueil
class HomePage extends StatefulWidget {
  const HomePage({super.key, this.param1});
  final String? param1;


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  @override
  void initState() {
    super.initState();
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      functions.sameValueCopy1('', '');
      functions.sameValueCopy1('', '');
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
        backgroundColor: const Color(0xFFF6F8F7),
        body: SafeArea(
          top: true,
          child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            const PatientHelp(),
            const PrivacyNote(),
            Text(AppLocalizations.of(context)!.helloWorld,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            const _ButtonColumn(),
            const Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
              ],
            ),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
              width: 300.0,
              height: 200.0,
              fit: BoxFit.cover,
            )),
            Text(AppLocalizations.of(context)!.helloWorld,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            const _Column2(),
          ],
        ),
        ),
      ),
    );
  }
}

class _ButtonColumn extends StatelessWidget {
  const _ButtonColumn();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text(AppLocalizations.of(context)!.button, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
              width: 300.0,
              height: 200.0,
              fit: BoxFit.cover,
            )),
            Container(
              width: 100.0,
              height: 100.0,
              decoration: BoxDecoration(
                color: context.appColors.secondaryBackground,
              ),
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                  width: 300.0,
                  height: 200.0,
                  fit: BoxFit.cover,
                )),
            ),
          ],
        ),
      ],
    );
  }
}

class _Column2 extends StatelessWidget {
  const _Column2();

  @override
  Widget build(BuildContext context) {
    return const Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
          ],
        ),
      ],
    );
  }
}
