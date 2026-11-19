import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class CardToken extends StatefulWidget {
  const CardToken({super.key, required this.amount, required this.bonus, required this.hasBonus, required this.isPopular, required this.price});

  final double? amount;
  final double? bonus;
  final bool? hasBonus;
  final bool? isPopular;
  final String? price;

  @override
  State<CardToken> createState() => _CardTokenState();
}

class _CardTokenState extends State<CardToken> {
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
    Container(
      decoration: BoxDecoration(
        color: AppTheme.of(context).secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).secondary, width: 2.0)),
      ),
      padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 7.0, 15.0, 7.0), child:
          Stack(
            alignment: AlignmentDirectional(-1.0, -1.0),
            children: <Widget>[
              Column(
                mainAxisSize: MainAxisSize.min,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Column(
                        mainAxisSize: MainAxisSize.min,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text(AppLocalizations.of(context).getText('txt_09612b07b5ecb5a5', fallback: '[]', variables: {}),
                            style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText, fontSize: 20.0, fontWeight: FontWeight.w600),
                          ),
                        ].divide(SizedBox(height: 4.0)),
                      ),
                      Container(
                        decoration: BoxDecoration(
                          color: Color(0x00000000),
                          borderRadius: BorderRadius.circular(9999.0),
                        ),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 8.0, 16.0, 8.0), child:
                            Text(AppLocalizations.of(context).getText('txt_e24c974413f3f66a', fallback: 'BEST VALUE', variables: {}),
                              style: AppTheme.of(context).labelSmall.override(color: AppTheme.of(context).primary),
                            ),
                          ),
                      ),
                    ],
                  ),
                  Row(
                    mainAxisSize: MainAxisSize.min,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Column(
                        mainAxisSize: MainAxisSize.min,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text((widget.price ?? ''),
                            style: AppTheme.of(context).headlineMedium.override(color: AppTheme.of(context).primaryText, fontSize: 14.0, fontWeight: FontWeight.w400),
                          ),
                        ],
                      ),
                    ],
                  ),
                ],
              ),
              Opacity(opacity: 0.05, child:
                Align(alignment: AlignmentDirectional(1.0, 0.0), child:
                  Icon(Icons.diamond_rounded, color: AppTheme.of(context).primary, size: 65.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
