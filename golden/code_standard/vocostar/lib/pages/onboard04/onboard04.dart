import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/pages/onboard05/onboard05.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Notifications
class Onboard04 extends StatefulWidget {
  const Onboard04({super.key});


  static String routeName = 'Onboard04';
  static String routePath = '/onboard04';

  @override
  State<Onboard04> createState() => _Onboard04State();
}

class _Onboard04State extends State<Onboard04> {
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
  List<String> selected = <String>[];
  int numselected = 0;
  int numtotal = 0;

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
        backgroundColor: Color(0xFF000000),
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFF000000)),
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: true,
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
            HeaderOnBoarding(),
            Expanded(flex: 1, child:
              Stack(
                alignment: AlignmentDirectional(-1.0, -1.0),
                children: <Widget>[
                  Container(
                    width: MediaQuery.sizeOf(context).width * 1.00,
                    decoration: BoxDecoration(
                      color: Colors.transparent,
                    ),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                        fit: BoxFit.cover,
                      )),
                  ),
                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Text(AppLocalizations.of(context).getText('txt_af63f54c86021707', fallback: 'x', variables: {}),
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 32.0, fontWeight: FontWeight.w600),
                        ),
                        Text(AppLocalizations.of(context).getText('txt_af63f54c86021707', fallback: 'x', variables: {}),
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF989898), fontSize: 16.0),
                        ),
                      ].divide(SizedBox(height: 15.0)).addToEnd(SizedBox(height: 10.0)),
                    ),
                  ),
                ],
              ),
            ),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.end,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  FullButton(
                    onPressed: () async {
                      context.pushNamed(Onboard05.routeName);
                    },
                    text: AppLocalizations.of(context).getText('txt_a09c121fddea4dc5', fallback: 'Maybe Later', variables: {}),
                    options: FullButtonOptions(
                      iconPadding: EdgeInsets.all(0.0),
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: 40.0,
                      padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                      color: AppTheme.of(context).secondaryBackground,
                      textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).secondaryText, fontSize: 18.0),
                      elevation: 0.0,
                      borderSide: BorderSide(color: AppTheme.of(context).accent1, width: 1.0),
                      borderRadius: BorderRadius.circular(10.0),
                    ),
                  ),
                  FullButton(
                    onPressed: () async {
                      context.pushNamed(Onboard05.routeName);
                    },
                    text: AppLocalizations.of(context).getText('txt_f0561c87ea5f069e', fallback: 'Enable Notifications', variables: {}),
                    icon: Icon(FontAwesomeIcons.solidBell.data, size: 24.0),
                    options: FullButtonOptions(
                      iconPadding: EdgeInsets.all(0.0),
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: 60.0,
                      padding: EdgeInsetsDirectional.fromSTEB(24.0, 0.0, 24.0, 0.0),
                      color: AppTheme.of(context).primary,
                      textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate, fontSize: 18.0),
                      elevation: 0.0,
                      borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                      borderRadius: BorderRadius.circular(10.0),
                    ),
                  ),
                ].divide(SizedBox(height: 10.0)).addToEnd(SizedBox(height: 15.0)),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
