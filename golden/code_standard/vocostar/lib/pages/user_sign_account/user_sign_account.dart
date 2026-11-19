import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/components/header_widget.dart';
import '/pages/user_vocals/user_vocals.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:flutter/scheduler.dart';

class UserSignAccount extends StatefulWidget {
  const UserSignAccount({super.key});


  static String routeName = 'UserSignAccount';
  static String routePath = '/userSignAccount';

  @override
  State<UserSignAccount> createState() => _UserSignAccountState();
}

class _UserSignAccountState extends State<UserSignAccount> {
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
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: true,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        SingleChildScrollView(
          child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                HeaderWidget(clean: false, menuVIew: false),
                Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                  Container(
                    width: double.infinity,
                    height: 300.0,
                    decoration: BoxDecoration(
                      color: Colors.transparent,
                    ),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Align(alignment: AlignmentDirectional(0.0, -1.0), child:
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 70.0, 0.0, 0.0), child:
                          Text(AppLocalizations.of(context)!.signInAccount,
                            style: context.appTextStyles.displaySmall.override(color: context.appColors.primaryText, fontSize: 32.0),
                          ),
                        ),
                      ),
                  ),
                ),
                Container(
                  width: double.infinity,
                  constraints: BoxConstraints(maxWidth: 560.0),
                  decoration: BoxDecoration(
                    color: context.appColors.secondaryBackground,
                    borderRadius: BorderRadius.circular(10.0),
                    border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
                  ),
                  padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                      Padding(padding: EdgeInsets.all(24.0), child:
                        Column(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.start,
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: <Widget>[
                            Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
                              FullButton(
                                onPressed: () async {
                                  context.pushNamed(UserVocals.routeName);
                                },
                                text: AppLocalizations.of(context)!.continueWithApple,
                                icon: Icon(FontAwesomeIcons.apple.data, size: 24.0),
                                options: FullButtonOptions(
                                  iconPadding: EdgeInsets.all(0.0),
                                  width: double.infinity,
                                  height: 60.0,
                                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                  color: context.appColors.primary,
                                  textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.alternate),
                                  elevation: 0.0,
                                  borderSide: BorderSide(color: context.appColors.primary, width: 1.0),
                                  borderRadius: BorderRadius.circular(12.0),
                                ),
                              ),
                            ),
                            FullButton(
                              onPressed: () async {
                                context.pushNamed(UserVocals.routeName);
                              },
                              text: AppLocalizations.of(context)!.continueWithGoogle,
                              icon: Icon(FontAwesomeIcons.google.data, size: 24.0),
                              options: FullButtonOptions(
                                iconPadding: EdgeInsets.all(0.0),
                                width: double.infinity,
                                height: 60.0,
                                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                color: context.appColors.primary,
                                textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.alternate),
                                elevation: 0.0,
                                borderSide: BorderSide(color: Color(0xFF000000), width: 1.0),
                                borderRadius: BorderRadius.circular(12.0),
                              ),
                            ),
                          ],
                        ),
                      ),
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
