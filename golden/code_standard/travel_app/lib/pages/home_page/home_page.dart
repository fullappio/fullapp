import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/pages/destination_details/destination_details.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/queries.dart';
import '/core/widgets/full_choice_chips.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'10': '', '11': ''};
  final Map<String, FocusNode> _focus = {'10': FocusNode()};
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
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Explore', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsets.all(16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('Hi ${AppState().userName}, where to next?',
                style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText),
              ),
              TextFormField(
                initialValue: (_values['10'] ?? '').toString(),
                focusNode: _focus['10'],
                onChanged: (v) async {
safeSetState(() { _values['10'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Search destinations',
                  labelStyle: AppTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: AppTheme.of(context).secondaryBackground,
                  prefixIcon: Icon(Icons.search),
                ),
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              FullChoiceChips(options: [FullChipData('Beaches'), FullChipData('Cities'), FullChipData('Mountains')], onChanged: (val) async {
safeSetState(() { _values['11'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: AppTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  InkWell(
                    onTap: () async {
                      context.pushNamed(DestinationDetails.routeName);
                    },
                    child:
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: AppTheme.of(context).secondaryBackground,
                      elevation: 2.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                      child:
                        Padding(padding: EdgeInsets.all(10.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/2/600',
                                width: 72.0,
                                height: 72.0,
                                fit: BoxFit.cover,
                              )),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: <Widget>[
                                      Text('Harbor town',
                                        style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                                      ),
                                      Text('3 nights',
                                        style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText, fontWeight: FontWeight.w100),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                                ),
                              ),
                              Icon(Icons.home, color: AppTheme.of(context).secondaryText, size: 24.0),
                            ],
                          ),
                        ),
                    ),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(DestinationDetails.routeName);
                    },
                    child:
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: AppTheme.of(context).secondaryBackground,
                      elevation: 2.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                      child:
                        Padding(padding: EdgeInsets.all(10.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/4/600',
                                width: 72.0,
                                height: 72.0,
                                fit: BoxFit.cover,
                              )),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: <Widget>[
                                      BackendQuery(requestKey: queryRequestKey('23:Document:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
                                        stream: (limit) => backendStream('23', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
                                        cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
                                        loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
                                        builder: (context, query23) =>
                                        Text('Alpine lodge',
                                          textAlign: TextAlign.end,
                                          style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText, fontWeight: FontWeight.w500),
                                        ),
                                      ),
                                      Text('5 nights',
                                        style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right, color: AppTheme.of(context).secondaryText, size: 24.0),
                            ],
                          ),
                        ),
                    ),
                  ),
                ].divide(SizedBox(height: 12.0)),
              ),
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                    ],
                  ),
                ].divide(SizedBox(height: 8.0)),
              ),
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                ],
              ),
              Text('Hello World',
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                ],
              ),
            ].divide(SizedBox(height: 14.0)),
          ),
        ),
        ),
      ),
    );
  }
}
