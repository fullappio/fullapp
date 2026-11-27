import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/components/header_widget.dart';
import '/pages/settings_ticket/settings_ticket.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/navigation.dart';

class SettingsSupport extends StatefulWidget {
  const SettingsSupport({super.key});


  static String routeName = 'SettingsSupport';
  static String routePath = '/settingsSupport';

  @override
  State<SettingsSupport> createState() => _SettingsSupportState();
}

class _SettingsSupportState extends State<SettingsSupport> {
  final Map<String, ExpandableController> _expandableControllers = {};

  @override
  void dispose() {
    for (final controller in _expandableControllers.values) { controller.dispose(); }
    super.dispose();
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
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const HeaderWidget(menuVIew: false, clean: false),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 20.0, 10.0, 0.0), child:
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.frequentlyAskedQuestions,
                    style: context.appTextStyles.labelMedium.override(color: context.appColors.alternate, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                  _buildYouCanCancelContainer(context),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(SettingsTicket.routeName, transition: const TransitionInfo(hasTransition: false, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                    },
                    child:
                    Text(AppLocalizations.of(context)!.canTFindWhat,
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.alternate, fontSize: 16.0, fontWeight: FontWeight.w400),
                    ),
                  ),
                ].divide(const SizedBox(height: 20.0)),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildYouCanCancelContainer(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
          ListView(
            padding: EdgeInsets.zero,
            shrinkWrap: true,
            scrollDirection: Axis.vertical,
            primary: true,
            children: <Widget>[
              _buildYouCanCancelExpandable(context),
              _buildNoYouWillExpandable(context),
              _buildThePaymentsProcessedExpandable(context),
              SizedBox(
                width: double.infinity,
                child: ExpandableNotifier(
                  controller: _expandableControllers['585'] ??= ExpandableController(initialExpanded: false),
                  child: ExpandablePanel(
                    header: Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.areMyCreditCard, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                    collapsed: Container(),
                    expanded: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 20.0), child:
                          Text(AppLocalizations.of(context)!.restAssuredThatYour,
                            style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 12.0, fontWeight: FontWeight.w400),
                          ),
                        ),
                      ],
                    ),
                    theme: const ExpandableThemeData(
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
            ].divide(const SizedBox(height: 8.0)),
          ),
        ),
    );
  }

  Widget _buildYouCanCancelExpandable(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      child: ExpandableNotifier(
        controller: _expandableControllers['576'] ??= ExpandableController(initialExpanded: false),
        child: ExpandablePanel(
          header: Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.howDoICancel, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
          collapsed: Container(),
          expanded: Column(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                Text(AppLocalizations.of(context)!.youCanCancelYour,
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 12.0, fontWeight: FontWeight.w400),
                ),
              ),
            ],
          ),
          theme: const ExpandableThemeData(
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
    );
  }

  Widget _buildNoYouWillExpandable(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      child: ExpandableNotifier(
        controller: _expandableControllers['579'] ??= ExpandableController(initialExpanded: false),
        child: ExpandablePanel(
          header: Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.ifICancelMy, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
          collapsed: Container(),
          expanded: Column(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                Text(AppLocalizations.of(context)!.noYouWillNot,
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontWeight: FontWeight.w400),
                ),
              ),
            ],
          ),
          theme: const ExpandableThemeData(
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
    );
  }

  Widget _buildThePaymentsProcessedExpandable(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      child: ExpandableNotifier(
        controller: _expandableControllers['582'] ??= ExpandableController(initialExpanded: false),
        child: ExpandablePanel(
          header: Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.howAreThePayments, style: context.appTextStyles.displaySmall.override(color: context.appColors.secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
          collapsed: Container(),
          expanded: Column(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                Text(AppLocalizations.of(context)!.thePaymentsProcessedThrough,
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontSize: 12.0, fontWeight: FontWeight.w400),
                ),
              ),
            ],
          ),
          theme: const ExpandableThemeData(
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
    );
  }
}
