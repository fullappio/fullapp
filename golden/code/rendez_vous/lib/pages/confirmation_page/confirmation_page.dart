import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/pages/home_page/home_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class ConfirmationPage extends StatefulWidget {
  const ConfirmationPage({super.key});


  static String routeName = 'ConfirmationPage';
  static String routePath = '/confirmation';

  @override
  State<ConfirmationPage> createState() => _ConfirmationPageState();
}

class _ConfirmationPageState extends State<ConfirmationPage> {
  final Map<String, dynamic> _values = {'353': false, '354': true};

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text(AppLocalizations.of(context)!.confirmation, style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: const EdgeInsets.all(24.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Icon(Icons.check_circle, color: context.appColors.success, size: 96.0),
              Text(AppLocalizations.of(context)!.rendezVousConfirme,
                textAlign: TextAlign.center,
                style: context.appTextStyles.headlineMedium.override(color: context.appColors.primaryText),
              ),
              Text(AppLocalizations.of(context)!.votreDemandeABien,
                textAlign: TextAlign.center,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              const _Tooltip(),
              const _RetourALButton(),
              _buildSwitchListTile2(context),
              Switch.adaptive(value: (_values['354'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _values['354'] = v; });
}, activeThumbColor: Theme.of(context).platform == TargetPlatform.iOS || Theme.of(context).platform == TargetPlatform.macOS ? null : context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate, inactiveThumbColor: context.appColors.secondaryBackground),
              const SizedBox(width: 220.0, height: 100.0, child:
                custom_widgets.CustomWidget1(width: 220.0, height: 100.0),
              ),
            ].divide(const SizedBox(height: 16.0)),
          ),
        ),
        ),
      ),
    );
  }

  Widget _buildSwitchListTile2(BuildContext context) {
    return Material(color: Colors.transparent, child:
                  SwitchListTile.adaptive(
                    value: (_values['353'] as bool? ?? false),
                    onChanged: (v) async {
    safeSetState(() { _values['353'] = v; });
    },
                    title: Text(AppLocalizations.of(context)!.title, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                    subtitle: Text(AppLocalizations.of(context)!.subtitle, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                    activeThumbColor: context.appColors.primary,
                    activeTrackColor: context.appColors.primary,
                    inactiveThumbColor: context.appColors.secondaryBackground,
                    inactiveTrackColor: context.appColors.alternate,
                    dense: false,
                    controlAffinity: ListTileControlAffinity.trailing,
                  ));
  }
}

class _Tooltip extends StatelessWidget {
  const _Tooltip();

  @override
  Widget build(BuildContext context) {
    return AlignedTooltip(
      content: Padding(padding: const EdgeInsets.all(4.0), child: Text(AppLocalizations.of(context)!.tooltipMessage, style: context.appTextStyles.bodyMedium)),
      triggerMode: TooltipTriggerMode.tap,
      preferredDirection: AxisDirection.down,
      backgroundColor: context.appColors.secondaryBackground,
      elevation: 4.0,
      borderRadius: BorderRadius.circular(8.0),
      offset: 4.0,
      tailBaseWidth: 24.0,
      tailLength: 12.0,
      waitDuration: const Duration(milliseconds: 100),
      showDuration: const Duration(milliseconds: 1500),
      child: const SizedBox(),
    );
  }
}

class _RetourALButton extends StatelessWidget {
  const _RetourALButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(width: double.infinity, height: 52.0, child: ElevatedButton.icon(
      onPressed: () async {
        context.pushNamed(HomePage.routeName);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      ),
      icon: const Icon(Icons.home, size: 24.0),
      label: Text(AppLocalizations.of(context)!.retourALAccueil, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}
