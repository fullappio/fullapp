import '/core/app_theme.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';

class ButtonSettings extends StatelessWidget {
  const ButtonSettings({super.key, required this.firstIcon, required this.text, required this.lastIcon});

  final String? firstIcon;
  final String? text;
  final String? lastIcon;

  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: double.infinity,
      height: 50.0,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 1.0)),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsets.all(8.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child:
                Icon((<String, IconData>{'input_rounded': Icons.input_rounded, 'fas:language:f1ab': FontAwesomeIcons.language.data, 'fas:solidFileAlt:f15c': FontAwesomeIcons.solidFileLines.data, 'privacy_tip_outlined': Icons.privacy_tip_outlined, 'support_agent': Icons.support_agent, 'settings_sharp': Icons.settings_sharp}[(firstIcon ?? '')] ?? Icons.settings_sharp), color: context.appColors.primaryText, size: 24.0),
              ),
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                Text((text ?? ''),
                  style: context.appTextStyles.labelMedium.override(color: context.appColors.primaryText, fontSize: 14.0, fontWeight: FontWeight.w600),
                ),
              ),
              Expanded(flex: 1, child:
                Align(alignment: const AlignmentDirectional(0.9, 0.0), child:
                  Icon((<String, IconData>{'arrow_forward_ios_rounded': Icons.arrow_forward_ios_rounded}[(lastIcon ?? '')] ?? Icons.arrow_forward_ios), color: context.appColors.primaryText, size: 18.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
