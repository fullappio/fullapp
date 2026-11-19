import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class ButtonLanguage extends StatefulWidget {
  const ButtonLanguage({super.key, required this.showIcon, required this.textDown, required this.textUp});

  final bool? showIcon;
  final String? textDown;
  final String? textUp;

  @override
  State<ButtonLanguage> createState() => _ButtonLanguageState();
}

class _ButtonLanguageState extends State<ButtonLanguage> {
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
      width: double.infinity,
      height: 65.0,
      decoration: BoxDecoration(
        color: AppTheme.of(context).secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).accent1, width: 1.0)),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsets.all(8.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Text((widget.textUp ?? ''),
                      style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).primaryText, fontSize: 16.0),
                    ),
                  ),
                  Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Text((widget.textDown ?? ''),
                      style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText, fontSize: 16.0),
                    ),
                  ),
                ],
              ),
              Expanded(flex: 1, child:
                Align(alignment: AlignmentDirectional(0.9, 0.0), child:
                  Icon(Icons.check_sharp, color: AppTheme.of(context).primaryText, size: 18.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
