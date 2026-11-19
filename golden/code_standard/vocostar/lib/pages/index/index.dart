import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Home
class Index extends StatefulWidget {
  const Index({super.key});


  static String routeName = 'Index';
  static String routePath = '/index';

  @override
  State<Index> createState() => _IndexState();
}

class _IndexState extends State<Index> {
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
  bool mainView = false;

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
          backgroundColor: Color(0x00010000),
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
        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              HeaderWidget(clean: true, menuVIew: false),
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
                          fit: BoxFit.contain,
                        )),
                    ),
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text(AppLocalizations.of(context).getText('txt_bf3f8a57f63f997f', fallback: 'YOUR VOICE UNLIMITED', variables: {}),
                            style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 36.0, fontWeight: FontWeight.w600),
                          ),
                          Text(AppLocalizations.of(context).getText('txt_7328861264685b69', fallback: 'Transform your voice into any celebrity or character. Clone it. Generate HD content. In seconds.', variables: {}),
                            style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF989898), fontSize: 18.0),
                          ),
                        ].divide(SizedBox(height: 7.0)),
                      ),
                    ),
                  ],
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    Align(alignment: AlignmentDirectional(0.0, 1.0), child:
                      FullButton(
                        onPressed: () async {
                        },
                        text: AppLocalizations.of(context).getText('txt_15361efa1eef6aee', fallback: 'Get Started', variables: {}),
                        icon: Icon(Icons.navigate_next_rounded, size: 24.0),
                        options: FullButtonOptions(
                          iconPadding: EdgeInsets.all(0.0),
                          width: double.infinity,
                          height: 60.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          color: AppTheme.of(context).tertiary,
                          textStyle: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).alternate, fontWeight: FontWeight.w500),
                          elevation: 0.0,
                          borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                          borderRadius: BorderRadius.circular(10.0),
                        ),
                      ),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.center,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Text(AppLocalizations.of(context).getText('txt_205b3e04ad286caa', fallback: 'Already have an account?', variables: {}),
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF989898)),
                        ),
                        Text(AppLocalizations.of(context).getText('txt_ca974356724f8230', fallback: 'Log In', variables: {}),
                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary, fontWeight: FontWeight.w600),
                        ),
                      ].divide(SizedBox(width: 10.0)),
                    ),
                  ].divide(SizedBox(height: 10.0)),
                ),
              ),
            ],
          ),
        ),
        ),
      ),
    );
  }
}
