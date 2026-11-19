import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class PrivacyNote extends StatelessWidget {
  const PrivacyNote({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        const Icon(Icons.lock_outline_rounded, color: Color(0xFF7B8882), size: 13.0),
        Text(AppLocalizations.of(context)!.votreSanteMeriteToute,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
        ),
      ].divide(const SizedBox(width: 7.0)),
    );
  }
}
