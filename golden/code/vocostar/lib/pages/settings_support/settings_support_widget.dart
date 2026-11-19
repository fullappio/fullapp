import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/header_media_widget.dart';
import '/components/button_settings_widget.dart';
import '/components/info_library_widget.dart';
import '/components/card_vocal_media_widget.dart';
import '/components/feature_item_widget.dart';
import '/components/paycreditv1_widget.dart';
import '/components/card_hot_replay_widget.dart';
import '/components/card_paywall_widget.dart';
import '/components/button_settings_large_widget.dart';
import '/components/card_token_widget.dart';
import '/components/card_media_list_widget.dart';
import '/components/card_vocal_list_widget.dart';
import '/components/button_language_widget.dart';
import '/components/card_clone_list_widget.dart';
import '/components/header_on_boarding_widget.dart';
import '/components/header_widget.dart';
import '/components/menu_bottom_widget.dart';
import '/pages/settings_language/settings_language_widget.dart';
import '/pages/user_player_media/user_player_media_widget.dart';
import '/pages/onboard01/onboard01_widget.dart';
import '/pages/user_vocals/user_vocals_widget.dart';
import '/pages/user_link_account/user_link_account_widget.dart';
import '/pages/onboard05/onboard05_widget.dart';
import '/pages/privacy_policy/privacy_policy_widget.dart';
import '/pages/user_clone/user_clone_widget.dart';
import '/pages/user_record_audio/user_record_audio_widget.dart';
import '/pages/settings_user/settings_user_widget.dart';
import '/pages/user_record_text/user_record_text_widget.dart';
import '/pages/user_record_video/user_record_video_widget.dart';
import '/pages/index/index_widget.dart';
import '/pages/onboard02/onboard02_widget.dart';
import '/pages/terms_of_use/terms_of_use_widget.dart';
import '/pages/settings_ticket/settings_ticket_widget.dart';
import '/pages/user_library/user_library_widget.dart';
import '/pages/onboard00/onboard00_widget.dart';
import '/pages/onboard03/onboard03_widget.dart';
import '/pages/user_sign_account/user_sign_account_widget.dart';
import '/pages/user_upload/user_upload_widget.dart';
import '/pages/onboard04/onboard04_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class SettingsSupportWidget extends StatefulWidget {
  const SettingsSupportWidget({super.key});


  static String routeName = 'SettingsSupport';
  static String routePath = '/settingsSupport';

  @override
  State<SettingsSupportWidget> createState() => _SettingsSupportWidgetState();
}

class _SettingsSupportWidgetState extends State<SettingsSupportWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, ExpandableController> _ffExpandableControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    for (final controller in _ffExpandableControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<FFAppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: FlutterFlowTheme.of(context).primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                  Text(FFLocalizations.of(context).getText('txt_0f2baa0fa0ce10a9', fallback: 'Frequently Asked Questions', variables: {}),
                    style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).alternate, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                  Container(
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).secondaryBackground,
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
                                controller: _ffExpandableControllers['576'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(FFLocalizations.of(context).getText('txt_051c6946dbac44cf', fallback: 'How do I cancel my subscription ?', variables: {}), style: FlutterFlowTheme.of(context).displaySmall.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(FFLocalizations.of(context).getText('txt_e7bf71510ec1a643', fallback: 'You can cancel your subscription at any time through the subscription settings in your user account. Access these settings directly in the app or via the app store where you downloaded VoooStar', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 12.0),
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
                                controller: _ffExpandableControllers['579'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(FFLocalizations.of(context).getText('txt_fce168264ebfce1f', fallback: 'If I cancel my subscription, will I be charged ?', variables: {}), style: FlutterFlowTheme.of(context).displaySmall.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(FFLocalizations.of(context).getText('txt_7c3121c1d03ef117', fallback: 'No, You will not incur any changes if you decide to cancel your subscription', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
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
                                controller: _ffExpandableControllers['582'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(FFLocalizations.of(context).getText('txt_a50f9c537075782a', fallback: 'How are the payments processed ? ', variables: {}), style: FlutterFlowTheme.of(context).displaySmall.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                                        Text(FFLocalizations.of(context).getText('txt_81353fe8cbd1341d', fallback: 'The Payments processed through your App Store accounts, where you have already registered your payments details', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 12.0),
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
                                controller: _ffExpandableControllers['585'] ??= ExpandableController(initialExpanded: false),
                                child: ExpandablePanel(
                                  header: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(FFLocalizations.of(context).getText('txt_8c3fbe096dee6a1e', fallback: 'Are my credit card details kept secure ?', variables: {}), style: FlutterFlowTheme.of(context).displaySmall.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w400))),
                                  collapsed: Container(),
                                  expanded: Column(
                                    mainAxisSize: MainAxisSize.min,
                                    children: <Widget>[
                                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 20.0), child:
                                        Text(FFLocalizations.of(context).getText('txt_8669cad2a6e8479f', fallback: 'Rest assured that your credit card details are protected by the secure systems of the  Store. All payments are conducted through their secure payment system, ensuring the safety of your information.', variables: {}),
                                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText, fontSize: 12.0),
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
                      context.pushNamed(SettingsTicketWidget.routeName);
                    },
                    child:
                    Text(FFLocalizations.of(context).getText('txt_3539ec10443ffca5', fallback: 'Can\'t find what your are looking for ?', variables: {}),
                      style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).alternate, fontSize: 16.0),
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
