import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/components/header_widget.dart';
import '/pages/settings_ticket/settings_ticket.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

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
                  Text(AppLocalizations.of(context)!.frequentlyAskedQuestions,
                    style: context.appTextStyles.labelMedium.override(color: context.appColors.alternate, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                  Container(
                    decoration: BoxDecoration(
                      color: context.appColors.secondaryBackground,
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
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.howDoICancel, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(AppLocalizations.of(context)!.youCanCancelYour,
                                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 12.0),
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
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.ifICancelMy, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(AppLocalizations.of(context)!.noYouWillNot,
                                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText),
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
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.howAreThePayments, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(AppLocalizations.of(context)!.thePaymentsProcessedThrough,
                                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 12.0),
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
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.areMyCreditCard, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 20.0), child:
                                        Text(AppLocalizations.of(context)!.restAssuredThatYour,
                                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 12.0),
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
                    Text(AppLocalizations.of(context)!.canTFindWhat,
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.alternate, fontSize: 16.0),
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
