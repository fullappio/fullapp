import '/core/app_theme.dart';
import 'package:flutter/material.dart';

class PriceTag extends StatelessWidget {
  const PriceTag({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Container(
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(8.0),
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(10.0, 6.0, 10.0, 6.0),
      alignment: const AlignmentDirectional(0.0, 0.0),
      child:
        Text('\$99',
          style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
        ),
    );
  }
}
