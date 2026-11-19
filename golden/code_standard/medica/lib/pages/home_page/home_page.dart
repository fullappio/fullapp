import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/functions/index.dart' as functions;
import '/components/privacy_note.dart';
import '/components/patient_help.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Accueil
class HomePage extends StatefulWidget {
  const HomePage({super.key, this.param1});
  final String? param1;


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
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
      functions.sameValueCopy1('', '');
      functions.sameValueCopy1('', '');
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
        backgroundColor: Color(0xFFF6F8F7),
        body: SafeArea(
          top: true,
          child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            PatientHelp(),
            PrivacyNote(),
            Text(AppLocalizations.of(context).getText('txt_3d58dee72d4e0c27', fallback: 'Hello World', variables: {}),
              style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
            ),
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Row(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    FullButton(
                      onPressed: () async {
                      },
                      text: AppLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),
                      options: FullButtonOptions(
                        iconPadding: EdgeInsets.all(0.0),
                        height: 40.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        color: AppTheme.of(context).primary,
                        textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                        elevation: 0.0,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                    ),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                      width: 300.0,
                      height: 200.0,
                      fit: BoxFit.cover,
                    )),
                    Container(
                      width: 100.0,
                      height: 100.0,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).secondaryBackground,
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                          width: 300.0,
                          height: 200.0,
                          fit: BoxFit.cover,
                        )),
                    ),
                  ],
                ),
              ],
            ),
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
              ],
            ),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
              width: 300.0,
              height: 200.0,
              fit: BoxFit.cover,
            )),
            Text(AppLocalizations.of(context).getText('txt_3d58dee72d4e0c27', fallback: 'Hello World', variables: {}),
              style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
            ),
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Row(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                  ],
                ),
              ],
            ),
          ],
        ),
        ),
      ),
    );
  }
}
