import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class FeatureItem extends StatelessWidget {
  const FeatureItem({super.key, required this.icon, required this.label});

  final String? icon;
  final String? label;

  @override
  Widget build(BuildContext context) {
    return
    Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 32.0,
          height: 32.0,
          decoration: BoxDecoration(
            color: context.appColors.primary,
            borderRadius: BorderRadius.circular(9999.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            Icon(Icons.check_rounded, color: context.appColors.alternate, size: 18.0),
        ),
        Text((label ?? ''),
          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
        ),
      ].divide(const SizedBox(width: 16.0)),
    );
  }
}
