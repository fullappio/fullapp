import '/core/app_theme.dart';
import '/core/util.dart';
import '/components/button_language.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

class SettingsLanguage extends StatefulWidget {
  const SettingsLanguage({super.key});


  static String routeName = 'SettingsLanguage';
  static String routePath = '/settingsLanguage';

  @override
  State<SettingsLanguage> createState() => _SettingsLanguageState();
}

class _SettingsLanguageState extends State<SettingsLanguage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderWidget(clean: false, menuVIew: false),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 20.0, 10.0, 0.0), child:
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
                ].divide(SizedBox(height: 10.0)),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
