import '/core/app_theme.dart';
import '/core/util.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import 'package:flutter/material.dart';

class HomePage extends StatelessWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        body: SafeArea(
          top: true,
          child:
        Padding(padding: const EdgeInsets.all(24.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text('Responsive visibility',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 22.0),
              ),
              if (responsiveVisibility(context: context, phone: true, tablet: false, tabletLandscape: false, desktop: false))
              Text('Mobile content',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 22.0),
              ),
              if (responsiveVisibility(context: context, phone: false, tablet: true, tabletLandscape: false, desktop: false))
              Text('Tablet content',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 22.0),
              ),
              if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: false))
              Text('Tablet (landscape) content',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 22.0),
              ),
              if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: false, desktop: true))
              Text('Desktop content',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 22.0),
              ),
              Text('Always visible',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 22.0),
              ),
              const SizedBox(width: 320.0, height: 140.0, child:
                custom_widgets.OriginalResponsiveCard(width: 320.0, height: 140.0),
              ),
            ].divide(const SizedBox(height: 16.0)),
          ),
        ),
        ),
      ),
    );
  }
}
