import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';

class ButtonSettings extends StatefulWidget {
  const ButtonSettings({super.key, required this.text, required this.firstIcon, required this.lastIcon});

  final String? text;
  final String? firstIcon;
  final String? lastIcon;

  @override
  State<ButtonSettings> createState() => _ButtonSettingsState();
}

class _ButtonSettingsState extends State<ButtonSettings> {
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
      height: 50.0,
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
              Padding(padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child:
                Icon((<String, IconData>{'input_rounded': Icons.input_rounded, 'fas:language:f1ab': FontAwesomeIcons.language.data, 'fas:solidFileAlt:f15c': FontAwesomeIcons.solidFileAlt.data, 'privacy_tip_outlined': Icons.privacy_tip_outlined, 'support_agent': Icons.support_agent, 'settings_sharp': Icons.settings_sharp}[(widget.firstIcon ?? '')] ?? Icons.settings_sharp), color: AppTheme.of(context).primaryText, size: 24.0),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                Text((widget.text ?? ''),
                  style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).primaryText, fontSize: 14.0, fontWeight: FontWeight.w600),
                ),
              ),
              Expanded(flex: 1, child:
                Align(alignment: AlignmentDirectional(0.9, 0.0), child:
                  Icon((<String, IconData>{'arrow_forward_ios_rounded': Icons.arrow_forward_ios_rounded}[(widget.lastIcon ?? '')] ?? Icons.arrow_forward_ios), color: AppTheme.of(context).primaryText, size: 18.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}
