import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class MesRendezVousPage extends StatelessWidget {
  const MesRendezVousPage({super.key});


  static String routeName = 'MesRendezVousPage';
  static String routePath = '/mesRendezVous';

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
          automaticallyImplyLeading: true,
          leading: IconButton(icon: const Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: const IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(AppLocalizations.of(context)!.mesRendezVous, style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            const _AVenirListView(),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF574DCF),
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text(AppLocalizations.of(context)!.button, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}

class _AVenirListView extends StatelessWidget {
  const _AVenirListView();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsets.all(16.0), child:
      ListView(
        padding: EdgeInsets.zero,
        primary: false,
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        children: <Widget>[
          Text(AppLocalizations.of(context)!.aVenir,
            style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
          ),
          const _Card2(),
          Card(
            clipBehavior: Clip.antiAliasWithSaveLayer,
            color: context.appColors.secondaryBackground,
            elevation: 1.0,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
            child:
              Padding(padding: const EdgeInsets.all(12.0), child:
                Material(color: Colors.transparent, child: ListTile(
                  title: Text(AppLocalizations.of(context)!.bilanCompletJeu20, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                  subtitle: Text(AppLocalizations.of(context)!.enAttenteDeConfirmation, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                  trailing: Icon(Icons.event, color: context.appColors.primaryText, size: 24.0),
                  tileColor: context.appColors.secondaryBackground,
                  dense: false,
                  contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                )),
              ),
          ),
          Text(AppLocalizations.of(context)!.passes,
            style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
          ),
          Card(
            clipBehavior: Clip.antiAliasWithSaveLayer,
            color: context.appColors.alternate,
            elevation: 0.0,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
            child:
              Padding(padding: const EdgeInsets.all(12.0), child:
                Material(color: Colors.transparent, child: ListTile(
                  title: Text(AppLocalizations.of(context)!.consultationMar14Oct, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                  subtitle: Text(AppLocalizations.of(context)!.termine, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                  trailing: Icon(Icons.history, color: context.appColors.primaryText, size: 24.0),
                  tileColor: context.appColors.secondaryBackground,
                  dense: false,
                  contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                )),
              ),
          ),
        ].divide(const SizedBox(height: 12.0)),
      ),
    );
  }
}

class _Card2 extends StatelessWidget {
  const _Card2();

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAliasWithSaveLayer,
      color: context.appColors.secondaryBackground,
      elevation: 1.0,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      child:
        Padding(padding: const EdgeInsets.all(12.0), child:
          Material(color: Colors.transparent, child: ListTile(
            title: Text(AppLocalizations.of(context)!.consultationLun10Nov, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
            subtitle: Text(AppLocalizations.of(context)!.confirme, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
            trailing: Icon(Icons.event, color: context.appColors.primaryText, size: 24.0),
            tileColor: context.appColors.secondaryBackground,
            dense: false,
            contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
          )),
        ),
    );
  }
}
