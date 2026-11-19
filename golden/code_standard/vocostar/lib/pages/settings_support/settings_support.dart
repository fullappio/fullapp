import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_widget.dart';
import '/pages/settings_ticket/settings_ticket.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class SettingsSupport extends StatefulWidget {
  const SettingsSupport({super.key});


  static String routeName = 'SettingsSupport';
  static String routePath = '/settingsSupport';

  @override
  State<SettingsSupport> createState() => _SettingsSupportState();
}

class _SettingsSupportState extends State<SettingsSupport> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, ExpandableController> _expandableControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    for (final controller in _expandableControllers.values) { controller.dispose(); }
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
                  Text(AppLocalizations.of(context).getText('txt_0f2baa0fa0ce10a9', fallback: 'Frequently Asked Questions', variables: {}),
                    style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).alternate, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                  Container(
                    decoration: BoxDecoration(
                      color: AppTheme.of(context).secondaryBackground,
                      borderRadius: BorderRadius.circular(10.0),
                    ),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                        ListView(
                          padding: EdgeInsets.zero,
                          primary: false,
                          shrinkWrap: true,
                          scrollDirection: Axis.vertical,
                          children: <Widget>[
                            Container(
                              width: double.infinity,
                              child: ExpandableNotifier(
                                controller: _expandableControllers['576'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context).getText('txt_051c6946dbac44cf', fallback: 'How do I cancel my subscription ?', variables: {}), style: AppTheme.of(context).displaySmall.override(color: AppTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(AppLocalizations.of(context).getText('txt_e7bf71510ec1a643', fallback: 'You can cancel your subscription at any time through the subscription settings in your user account. Access these settings directly in the app or via the app store where you downloaded VoooStar', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText, fontSize: 12.0),
                                        ),
                                      ),
                                    ],
                                  ),
                                  theme: ExpandableThemeData(
                                    tapHeaderToExpand: true,
                                    tapBodyToExpand: false,
                                    tapBodyToCollapse: false,
                                    headerAlignment: ExpandablePanelHeaderAlignment.top,
                                    hasIcon: true,
                                    expandIcon: Icons.expand_more,
                                    collapseIcon: Icons.expand_less,
                                  ),
                                ),
                              ),
                            ),
                            Container(
                              width: double.infinity,
                              child: ExpandableNotifier(
                                controller: _expandableControllers['579'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context).getText('txt_fce168264ebfce1f', fallback: 'If I cancel my subscription, will I be charged ?', variables: {}), style: AppTheme.of(context).displaySmall.override(color: AppTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(AppLocalizations.of(context).getText('txt_7c3121c1d03ef117', fallback: 'No, You will not incur any changes if you decide to cancel your subscription', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText),
                                        ),
                                      ),
                                    ],
                                  ),
                                  theme: ExpandableThemeData(
                                    tapHeaderToExpand: true,
                                    tapBodyToExpand: false,
                                    tapBodyToCollapse: false,
                                    headerAlignment: ExpandablePanelHeaderAlignment.top,
                                    hasIcon: true,
                                    expandIcon: Icons.expand_more,
                                    collapseIcon: Icons.expand_less,
                                  ),
                                ),
                              ),
                            ),
                            Container(
                              width: double.infinity,
                              child: ExpandableNotifier(
                                controller: _expandableControllers['582'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context).getText('txt_a50f9c537075782a', fallback: 'How are the payments processed ? ', variables: {}), style: AppTheme.of(context).displaySmall.override(color: AppTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(AppLocalizations.of(context).getText('txt_81353fe8cbd1341d', fallback: 'The Payments processed through your App Store accounts, where you have already registered your payments details', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText, fontSize: 12.0),
                                        ),
                                      ),
                                    ],
                                  ),
                                  theme: ExpandableThemeData(
                                    tapHeaderToExpand: true,
                                    tapBodyToExpand: false,
                                    tapBodyToCollapse: false,
                                    headerAlignment: ExpandablePanelHeaderAlignment.top,
                                    hasIcon: true,
                                    expandIcon: Icons.expand_more,
                                    collapseIcon: Icons.expand_less,
                                  ),
                                ),
                              ),
                            ),
                            Container(
                              width: double.infinity,
                              child: ExpandableNotifier(
                                controller: _expandableControllers['585'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context).getText('txt_8c3fbe096dee6a1e', fallback: 'Are my credit card details kept secure ?', variables: {}), style: AppTheme.of(context).displaySmall.override(color: AppTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 20.0), child:
                                        Text(AppLocalizations.of(context).getText('txt_8669cad2a6e8479f', fallback: 'Rest assured that your credit card details are protected by the secure systems of the  Store. All payments are conducted through their secure payment system, ensuring the safety of your information.', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText, fontSize: 12.0),
                                        ),
                                      ),
                                    ],
                                  ),
                                  theme: ExpandableThemeData(
                                    tapHeaderToExpand: true,
                                    tapBodyToExpand: false,
                                    tapBodyToCollapse: false,
                                    headerAlignment: ExpandablePanelHeaderAlignment.top,
                                    hasIcon: true,
                                    expandIcon: Icons.expand_more,
                                    collapseIcon: Icons.expand_less,
                                  ),
                                ),
                              ),
                            ),
                          ].divide(SizedBox(height: 8.0)),
                        ),
                      ),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(SettingsTicket.routeName);
                    },
                    child:
                    Text(AppLocalizations.of(context).getText('txt_3539ec10443ffca5', fallback: 'Can\'t find what your are looking for ?', variables: {}),
                      style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).alternate, fontSize: 16.0),
                    ),
                  ),
                ].divide(SizedBox(height: 20.0)),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
