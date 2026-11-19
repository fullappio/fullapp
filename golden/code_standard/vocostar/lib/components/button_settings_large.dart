import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class ButtonSettingsLarge extends StatefulWidget {
  const ButtonSettingsLarge({super.key, required this.textButton, required this.showLeft, required this.textLeft, required this.icon, required this.textRight});

  final String? textButton;
  final bool? showLeft;
  final String? textLeft;
  final String? icon;
  final String? textRight;

  @override
  State<ButtonSettingsLarge> createState() => _ButtonSettingsLargeState();
}

class _ButtonSettingsLargeState extends State<ButtonSettingsLarge> {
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
      height: 120.0,
      decoration: BoxDecoration(
        color: AppTheme.of(context).secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).accent1, width: 1.0)),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.spaceAround,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Padding(padding: EdgeInsets.all(8.0), child:
                Row(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    Expanded(flex: 1, child:
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                        Text((widget.textLeft ?? ''),
                          style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).primaryText, fontSize: 14.0, fontWeight: FontWeight.w600),
                        ),
                      ),
                    ),
                    Text((widget.textRight ?? ''),
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                    ),
                  ],
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.of(context).primary,
                    foregroundColor: AppTheme.of(context).alternate,
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                  ),
                  icon: Icon((<String, IconData>{'custom:MyFlutterApp:e801:crownn': const IconData(0xe801, fontFamily: 'MyFlutterApp')}[(widget.icon ?? '')] ?? Icons.add), size: 24.0),
                  label: Text((widget.textButton ?? ''), style: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate)),
                )),
              ),
            ],
          ),
        ),
    );
  }
}
