import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class CardPaywall extends StatefulWidget {
  const CardPaywall({super.key, required this.badge, required this.number, required this.textBadge, required this.title, required this.sub1, required this.selected, required this.credits, required this.sub2, required this.sub3});

  final bool? badge;
  final String? number;
  final String? textBadge;
  final String? title;
  final String? sub1;
  final bool? selected;
  final String? credits;
  final String? sub2;
  final String? sub3;

  @override
  State<CardPaywall> createState() => _CardPaywallState();
}

class _CardPaywallState extends State<CardPaywall> {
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
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 90.0,
      decoration: BoxDecoration(
        color: (((widget.selected ?? false) == true) ? Color(0xFFFFF1CB) : AppTheme.of(context).secondaryBackground),
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).primaryBackground, width: 2.0)),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
          Row(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Expanded(flex: 1, child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text((widget.title ?? ''),
                      style: AppTheme.of(context).titleMedium.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 18.0),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Text((widget.number ?? ''),
                          style: AppTheme.of(context).bodySmall.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                        Text((widget.credits ?? ''),
                          style: AppTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                      ].divide(SizedBox(width: 4.0)),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Text((widget.sub1 ?? ''),
                          style: AppTheme.of(context).bodySmall.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                        Text((widget.sub2 ?? ''),
                          style: AppTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                        Text((widget.sub3 ?? ''),
                          style: AppTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 12.0),
                        ),
                      ].divide(SizedBox(width: 4.0)),
                    ),
                  ].divide(SizedBox(height: 3.0)),
                ),
              ),
              Expanded(flex: 1, child:
                Column(
                  mainAxisSize: MainAxisSize.min,
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: <Widget>[
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.end,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Expanded(flex: 1, child:
                          Container(
                            height: 30.0,
                            decoration: BoxDecoration(
                              color: (((widget.selected ?? false) == true) ? AppTheme.of(context).tertiary : AppTheme.of(context).primaryBackground),
                              borderRadius: BorderRadius.circular(10.0),
                            ),
                            alignment: AlignmentDirectional(0.0, 0.0),
                            child:
                              Text((widget.textBadge ?? ''),
                                style: AppTheme.of(context).bodyMedium.override(color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryText), fontSize: 12.0, fontWeight: FontWeight.w600),
                              ),
                          ),
                        ),
                        Stack(
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          children: <Widget>[
                            Container(
                              width: 25.0,
                              height: 25.0,
                              decoration: BoxDecoration(
                                color: (((widget.selected ?? false) == true) ? AppTheme.of(context).alternate : AppTheme.of(context).primaryBackground),
                                borderRadius: BorderRadius.circular(24.0),
                                border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).primaryBackground, width: 3.0)),
                              ),
                            ),
                            Icon(Icons.check_circle, color: AppTheme.of(context).tertiary, size: 25.0),
                          ],
                        ),
                      ].divide(SizedBox(width: 10.0)),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
    );
  }
}
