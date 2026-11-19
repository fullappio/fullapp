import '/core/app_theme.dart';
import 'package:flutter/material.dart';

class SheetBody extends StatelessWidget {
  const SheetBody({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text('Hello World',
          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
        ),
      ],
    );
  }
}
