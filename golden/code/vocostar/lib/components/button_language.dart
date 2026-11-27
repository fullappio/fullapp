import '/core/app_theme.dart';
import 'package:flutter/material.dart';

class ButtonLanguage extends StatelessWidget {
  const ButtonLanguage({super.key, required this.textUp, required this.textDown, required this.showIcon});

  final String? textUp;
  final String? textDown;
  final bool? showIcon;

  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: double.infinity,
      height: 65.0,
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
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Text((textUp ?? ''),
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w400),
                    ),
                  ),
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Text((textDown ?? ''),
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400),
                    ),
                  ),
                ],
              ),
              if ((() { final dynamic vShowIcon = (showIcon ?? false); return (((vShowIcon).toString() == ('true').toString())); })())
              Expanded(flex: 1, child:
                Align(alignment: const AlignmentDirectional(0.9, 0.0), child:
                  Icon(Icons.check_sharp, color: context.appColors.primaryText, size: 18.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
