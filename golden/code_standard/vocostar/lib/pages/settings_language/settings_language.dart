import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/button_language.dart';
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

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
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_4caed5b7a7e5d89b', fallback: 'English', variables: {}), textUp: AppLocalizations.of(context).getText('txt_4caed5b7a7e5d89b', fallback: 'English', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'es');
                    },
                    child:
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_3e84f6c8e798ab63', fallback: 'Espanol', variables: {}), textUp: AppLocalizations.of(context).getText('txt_8ecfdf9c54faf2b1', fallback: 'Español', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'fr');
                    },
                    child:
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_75a27f43413e02c5', fallback: 'French', variables: {}), textUp: AppLocalizations.of(context).getText('txt_d927ee610628dc33', fallback: 'Français', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'de');
                    },
                    child:
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_63e71d20d1eaca93', fallback: 'German', variables: {}), textUp: AppLocalizations.of(context).getText('txt_20f54720bc79dfe3', fallback: 'Deutsch', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'pt');
                    },
                    child:
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_cf932840a69dbb7c', fallback: 'Portuguese', variables: {}), textUp: AppLocalizations.of(context).getText('txt_44d76c429c878cc9', fallback: 'Português', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'ko');
                    },
                    child:
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_94d61907ee22a8c1', fallback: 'Korean', variables: {}), textUp: AppLocalizations.of(context).getText('txt_83f6e478ddc07548', fallback: '한국인', variables: {})),
                  ),
                  InkWell(
                    onTap: () async {
                      await setAppLanguage(context, 'ja');
                    },
                    child:
                    ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context).getText('txt_6fb266bc89ae9dd4', fallback: 'Japonese', variables: {}), textUp: AppLocalizations.of(context).getText('txt_ee9ee2b5c854ef87', fallback: '日本語', variables: {})),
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
