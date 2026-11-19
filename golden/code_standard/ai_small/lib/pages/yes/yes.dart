import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class Yes extends StatefulWidget {
  const Yes({super.key});


  static String routeName = 'Yes';
  static String routePath = '/yes';

  @override
  State<Yes> createState() => _YesState();
}

class _YesState extends State<Yes> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'56005': '', '56006': ''};
  final Map<String, FocusNode> _focus = {'56005': FocusNode(), '56006': FocusNode()};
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
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(24.0, 80.0, 24.0, 24.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('Welcome back',
                style: AppTheme.of(context).headlineMedium.override(color: AppTheme.of(context).primaryText),
              ),
              Text('Sign in to continue.',
                style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
              ),
              TextFormField(
                initialValue: (_values['56005'] ?? '').toString(),
                focusNode: _focus['56005'],
                onChanged: (v) async {
safeSetState(() { _values['56005'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Email',
                  labelStyle: AppTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: AppTheme.of(context).secondaryBackground,
                ),
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              TextFormField(
                initialValue: (_values['56006'] ?? '').toString(),
                focusNode: _focus['56006'],
                onChanged: (v) async {
safeSetState(() { _values['56006'] = v; });
},
                obscureText: true,
                decoration: InputDecoration(
                  labelText: 'Password',
                  labelStyle: AppTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: AppTheme.of(context).secondaryBackground,
                ),
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              FullButton(
                onPressed: () async {
                  ScaffoldMessenger.of(context).hideCurrentSnackBar();
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Signed in'), duration: Duration(milliseconds: 3000)),
                  );
                },
                text: 'Sign In',
                options: FullButtonOptions(
                  iconPadding: EdgeInsets.all(0.0),
                  width: double.infinity,
                  height: 48.0,
                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  color: AppTheme.of(context).primary,
                  textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                  elevation: 0.0,
                  borderRadius: BorderRadius.circular(12.0),
                ),
              ),
              Text('Forgot password?',
                textAlign: TextAlign.center,
                style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
              ),
            ].divide(SizedBox(height: 16.0)),
          ),
        ),
        ),
      ),
    );
  }
}
