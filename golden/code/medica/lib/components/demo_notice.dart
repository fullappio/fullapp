import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class DemoNotice extends StatelessWidget {
  const DemoNotice({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Container(
      decoration: BoxDecoration(
        color: Colors.transparent,
        borderRadius: BorderRadius.circular(16.0),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const Icon(Icons.info_outline_rounded, color: Color(0xFF7B8882), size: 15.0),
            Expanded(flex: 1, child:
              Text(AppLocalizations.of(context)!.espaceDeDemonstrationPraticiens,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
              ),
            ),
          ].divide(const SizedBox(width: 8.0)),
        ),
    );
  }
}
