import '/core/app_theme.dart';
import '/core/widgets.dart';
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class ButtonSettingsLarge extends StatefulWidget {
  const ButtonSettingsLarge({super.key, required this.textLeft, this.textRight, required this.textButton, required this.icon, required this.showLeft});

  final String? textLeft;
  final String? textRight;
  final String? textButton;
  final String? icon;
  final bool? showLeft;

  @override
  State<ButtonSettingsLarge> createState() => _ButtonSettingsLargeState();
}

class _ButtonSettingsLargeState extends State<ButtonSettingsLarge> {
  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: double.infinity,
      height: 120.0,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 1.0)),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        _buildTextleftColumn(context),
    );
  }

  Widget _buildTextleftColumn(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
      Column(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.spaceAround,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          Padding(padding: const EdgeInsets.all(8.0), child:
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Expanded(flex: 1, child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Text((widget.textLeft ?? ''),
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.primaryText, fontSize: 14.0, fontWeight: FontWeight.w600),
                    ),
                  ),
                ),
                if ((() { final dynamic vShowLeft = (widget.showLeft ?? false); return (((vShowLeft).toString() == ('true').toString())); })())
                Text((widget.textRight ?? ''),
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontWeight: FontWeight.w600),
                ),
              ],
            ),
          ),
          Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
            SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: FullButton(
              onPressed: () async {
                logFirebaseEvent('Button_ON_TAP');
                logFirebaseEvent('Button_action_block');
                await action_blocks.paywallR1(context,);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: context.appColors.alternate,
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
              ),
              icon: Icon((<String, IconData>{'custom:MyFlutterApp:e801:crownn': const IconData(0xe801, fontFamily: 'MyFlutterApp')}[(widget.icon ?? '')] ?? Icons.add), size: 24.0),
              loadingColor: context.appColors.alternate,
              child: Text((widget.textButton ?? ''), style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
            )),
          ),
        ],
      ),
    );
  }
}
