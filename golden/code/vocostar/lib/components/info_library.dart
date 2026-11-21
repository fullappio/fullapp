import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/pages/user_vocals/user_vocals.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/navigation.dart';
import '/core/widgets/full_animated_widget.dart';

class InfoLibrary extends StatelessWidget {
  const InfoLibrary({super.key});


  @override
  Widget build(BuildContext context) {
    return
    FullAnimatedWidget(id: '58', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      Container(
        width: MediaQuery.sizeOf(context).width * 1.00,
        height: 260.0,
        decoration: BoxDecoration(
          color: context.appColors.primaryBackground,
          borderRadius: BorderRadius.circular(10.0),
        ),
        padding: const EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Padding(padding: const EdgeInsets.all(20.0), child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Icon(Icons.folder_rounded, color: context.appColors.primary, size: 70.0),
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                  Text(AppLocalizations.of(context)!.yourCreationsWillAppear,
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                ),
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                  Text(AppLocalizations.of(context)!.letSMakeMagic,
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                ),
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 0.0), child:
                  SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
                    onPressed: () async {
                      logFirebaseEvent('Button_ON_TAP');
                      logFirebaseEvent('Button_navigate_to');
                      context.pushNamed(UserVocals.routeName, transition: const TransitionInfo(hasTransition: false, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: context.appColors.tertiary,
                      foregroundColor: context.appColors.alternate,
                      elevation: 0.0,
                      padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    icon: const Icon(Icons.auto_awesome, size: 20.0),
                    label: Text(AppLocalizations.of(context)!.generate, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
                  )),
                ),
              ],
            ),
          ),
      ),
    );
  }
}
