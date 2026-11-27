import '/core/app_theme.dart';
import 'package:flutter/material.dart';

class RichCard extends StatelessWidget {
  const RichCard({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        RichText(
          textScaler: MediaQuery.of(context).textScaler,
          text: TextSpan(
            children: [
              TextSpan(
                text: 'RichText allows for various styles and features to be customized within one set of text, such as ',
                style: context.appTextStyles.bodyMedium,
              ),
            ],
            style: context.appTextStyles.bodyMedium,
          ),
        ),
      ],
    );
  }
}
