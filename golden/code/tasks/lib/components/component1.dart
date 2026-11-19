import '/core/app_theme.dart';
import 'package:flutter/material.dart';

class Component1 extends StatelessWidget {
  const Component1({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: 200.0,
      height: 100.0,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(12.0),
      ),
    );
  }
}
