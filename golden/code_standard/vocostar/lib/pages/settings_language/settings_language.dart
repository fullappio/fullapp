import '/core/app_theme.dart';
import '/core/util.dart';
import '/components/button_language.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class SettingsLanguage extends StatelessWidget {
  const SettingsLanguage({super.key});


  static String routeName = 'SettingsLanguage';
  static String routePath = '/settingsLanguage';

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: const SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderWidget(clean: false, menuVIew: false),
            _ListView2(),
          ],
        ),
        ),
      ),
    );
  }
}

class _ListView2 extends StatelessWidget {
  const _ListView2();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 20.0, 10.0, 0.0), child:
      ListView(
        padding: EdgeInsets.zero,
        primary: false,
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        children: <Widget>[
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'en');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.english, textUp: AppLocalizations.of(context)!.english),
          ),
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'es');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.espanol, textUp: AppLocalizations.of(context)!.espanol2),
          ),
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'fr');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.french, textUp: AppLocalizations.of(context)!.francais),
          ),
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'de');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.german, textUp: AppLocalizations.of(context)!.deutsch),
          ),
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'pt');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.portuguese, textUp: AppLocalizations.of(context)!.portugues),
          ),
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'ko');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.korean, textUp: AppLocalizations.of(context)!.text3),
          ),
          InkWell(
            onTap: () async {
              await setAppLanguage(context, 'ja');
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.japonese, textUp: AppLocalizations.of(context)!.text4),
          ),
        ].divide(const SizedBox(height: 10.0)),
      ),
    );
  }
}
