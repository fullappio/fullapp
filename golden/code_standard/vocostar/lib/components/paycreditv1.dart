import '/components/card_token.dart';
import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class Paycreditv1 extends StatefulWidget {
  const Paycreditv1({super.key});


  @override
  State<Paycreditv1> createState() => _Paycreditv1State();
}

class _Paycreditv1State extends State<Paycreditv1> {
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
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(flex: 1, child:
          Container(
            width: MediaQuery.sizeOf(context).width * 1.00,
            decoration: BoxDecoration(
              color: context.appColors.primaryBackground,
            ),
            alignment: AlignmentDirectional(-1.0, -1.0),
            child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Stack(
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    children: <Widget>[
                      Container(
                        height: 150.0,
                        decoration: BoxDecoration(
                          color: context.appColors.tertiary,
                        ),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          Stack(
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            children: <Widget>[
                              Opacity(opacity: 0.1, child:
                                Align(alignment: AlignmentDirectional(1.5, -0.5), child:
                                  Icon(Icons.diamond_rounded, color: Color(0xFF000000), size: 240.0),
                                ),
                              ),
                              Container(
                                decoration: BoxDecoration(
                                  color: Colors.transparent,
                                ),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Padding(padding: EdgeInsets.all(24.0), child:
                                    Column(
                                      mainAxisSize: MainAxisSize.min,
                                      mainAxisAlignment: MainAxisAlignment.center,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(
                                          decoration: BoxDecoration(
                                            color: Color(0x33000000),
                                            borderRadius: BorderRadius.circular(20.0),
                                          ),
                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                          child:
                                            Padding(padding: EdgeInsetsDirectional.fromSTEB(24.0, 8.0, 24.0, 8.0), child:
                                              Row(
                                                mainAxisSize: MainAxisSize.min,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.center,
                                                children: <Widget>[
                                                  Icon(Icons.diamond_rounded, color: context.appColors.primary, size: 16.0),
                                                  Text(AppLocalizations.of(context)!.yourBalance1250,
                                                    style: context.appTextStyles.labelLarge.override(color: context.appColors.primary),
                                                  ),
                                                ].divide(SizedBox(width: 4.0)),
                                              ),
                                            ),
                                        ),
                                        Text(AppLocalizations.of(context)!.getMoreCredits,
                                          style: context.appTextStyles.headlineMedium.override(color: context.appColors.primary, fontWeight: FontWeight.w600),
                                        ),
                                        Text(AppLocalizations.of(context)!.unlockPremiumFeaturesAnd,
                                          textAlign: TextAlign.center,
                                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary),
                                        ),
                                      ].divide(SizedBox(height: 5.0)),
                                    ),
                                  ),
                              ),
                            ],
                          ),
                      ),
                    ],
                  ),
                  Container(
                    decoration: BoxDecoration(
                      color: Colors.transparent,
                    ),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 15.0, 15.0, 0.0), child:
                        Column(
                          mainAxisSize: MainAxisSize.min,
                          mainAxisAlignment: MainAxisAlignment.start,
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: <Widget>[
                            Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 15.0), child:
                              Text(AppLocalizations.of(context)!.selectAPackage,
                                style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                              ),
                            ),
                            CardToken(amount: 500000.0, bonus: 1.0, hasBonus: true, isPopular: false, price: AppLocalizations.of(context)!.text4999),
                            CardToken(amount: 100000.0, bonus: 750.0, hasBonus: true, isPopular: false, price: AppLocalizations.of(context)!.text2499),
                            CardToken(amount: 50000.0, bonus: 200.0, hasBonus: true, isPopular: true, price: AppLocalizations.of(context)!.text999),
                            CardToken(amount: 10000.0, bonus: 0.0, hasBonus: false, isPopular: false, price: AppLocalizations.of(context)!.text499),
                          ],
                        ),
                      ),
                  ),
                ],
              ),
          ),
        ),
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 0.15,
          decoration: BoxDecoration(
            color: context.appColors.primaryBackground,
          ),
          alignment: AlignmentDirectional(-1.0, -1.0),
          child:
            Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
              Column(
                mainAxisSize: MainAxisSize.min,
                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  FullButton(
                    onPressed: () async {
                    },
                    text: AppLocalizations.of(context)!.continueText,
                    options: FullButtonOptions(
                      iconPadding: EdgeInsets.all(0.0),
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: 60.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      color: context.appColors.tertiary,
                      textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.primary),
                      elevation: 0.0,
                      borderRadius: BorderRadius.circular(8.0),
                    ),
                  ),
                  Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Text(AppLocalizations.of(context)!.termsOfService,
                        style: context.appTextStyles.labelSmall.override(color: context.appColors.secondaryText),
                      ),
                      Text(AppLocalizations.of(context)!.privacyPolicy,
                        style: context.appTextStyles.labelSmall.override(color: context.appColors.secondaryText),
                      ),
                    ].divide(SizedBox(width: 24.0)),
                  ),
                ],
              ),
            ),
        ),
      ],
    );
  }
}
