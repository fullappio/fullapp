import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_animated_widget.dart';

class InfoLibrary extends StatefulWidget {
  const InfoLibrary({super.key});


  @override
  State<InfoLibrary> createState() => _InfoLibraryState();
}

class _InfoLibraryState extends State<InfoLibrary> {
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
    FullAnimatedWidget(id: '58', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      Container(
        width: MediaQuery.sizeOf(context).width * 1.00,
        height: 260.0,
        decoration: BoxDecoration(
          color: AppTheme.of(context).primaryBackground,
          borderRadius: BorderRadius.circular(10.0),
        ),
        padding: EdgeInsetsDirectional.fromSTEB(10.0, 10.0, 10.0, 0.0),
        alignment: AlignmentDirectional(-1.0, -1.0),
        child:
          Padding(padding: EdgeInsets.all(20.0), child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Icon(Icons.folder_rounded, color: AppTheme.of(context).primary, size: 70.0),
                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                  Text(AppLocalizations.of(context).getText('txt_7611ae363fb3ad11', fallback: 'Your creations will appear here.', variables: {}),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                ),
                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                  Text(AppLocalizations.of(context).getText('txt_361591019b234231', fallback: 'Let\'s make magic', variables: {}),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                  ),
                ),
                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 0.0), child:
                  SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.of(context).tertiary,
                      foregroundColor: AppTheme.of(context).alternate,
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    icon: Icon(Icons.auto_awesome, size: 20.0),
                    label: Text(AppLocalizations.of(context).getText('txt_45cb501abd43ba52', fallback: 'Generate', variables: {}), style: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate)),
                  )),
                ),
              ],
            ),
          ),
      ),
    );
  }
}
