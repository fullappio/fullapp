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
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'en');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.english, textUp: AppLocalizations.of(context)!.english),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'es');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.espanol, textUp: AppLocalizations.of(context)!.espanol2),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'fr');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.french, textUp: AppLocalizations.of(context)!.francais),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'de');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.german, textUp: AppLocalizations.of(context)!.deutsch),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'pt');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.portuguese, textUp: AppLocalizations.of(context)!.portugues),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'ko');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.korean, textUp: AppLocalizations.of(context)!.text3),
          ),
          InkWell(
            onTap: () async {
              final appState = context.read<AppState>();
              await setAppLanguage(context, 'ja');
              if (!context.mounted) return;
              await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, variableServices.authUserData?['customVocals'], variableServices.authUserData?['customCategories']);
            },
            child:
            ButtonLanguage(showIcon: false, textDown: AppLocalizations.of(context)!.japonese, textUp: AppLocalizations.of(context)!.text4),
          ),
        ].divide(const SizedBox(height: 10.0)),
      ),
    );
  }
}
