import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/components/button_language.dart';
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

class SettingsLanguage extends StatefulWidget {
  const SettingsLanguage({super.key});


  static String routeName = 'SettingsLanguage';
  static String routePath = '/settingsLanguage';

  @override
  State<SettingsLanguage> createState() => _SettingsLanguageState();
}

class _SettingsLanguageState extends State<SettingsLanguage> {
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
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
            HeaderWidget(menuVIew: false, clean: false),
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
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        primary: true,
        children: <Widget>[
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'en');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.english, textDown: AppLocalizations.of(context)!.english, showIcon: false),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'es');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.espanol2, textDown: AppLocalizations.of(context)!.espanol, showIcon: false),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'fr');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.francais, textDown: AppLocalizations.of(context)!.french, showIcon: false),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'de');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.deutsch, textDown: AppLocalizations.of(context)!.german, showIcon: false),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'pt');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.portugues, textDown: AppLocalizations.of(context)!.portuguese, showIcon: false),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'ko');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.text3, textDown: AppLocalizations.of(context)!.korean, showIcon: false),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'ja');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(textUp: AppLocalizations.of(context)!.text4, textDown: AppLocalizations.of(context)!.japonese, showIcon: false),
          ),
        ].divide(const SizedBox(height: 10.0)),
      ),
    );
  }
}
