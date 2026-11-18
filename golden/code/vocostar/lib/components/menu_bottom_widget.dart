import '/components/button_settings_widget.dart';
import '/components/card_vocal_media_widget.dart';
import '/components/button_settings_large_widget.dart';
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class MenuBottomWidget extends StatefulWidget {
  const MenuBottomWidget({super.key, required this.voicelang, required this.videoHD, required this.videoAds, required this.type, required this.vid, required this.audioSrc, required this.voiceCredits, required this.voicetype, required this.voiceText, required this.audioHD, required this.videoSrc, required this.videoSD});

  final String? voicelang;
  final String? videoHD;
  final String? videoAds;
  final String? type;
  final String? vid;
  final String? audioSrc;
  final int? voiceCredits;
  final String? voicetype;
  final String? voiceText;
  final String? audioHD;
  final String? videoSrc;
  final String? videoSD;

  @override
  State<MenuBottomWidget> createState() => _MenuBottomWidgetState();
}

class _MenuBottomWidgetState extends State<MenuBottomWidget> {
  final Map<String, dynamic> _ffValues = {'242': true};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() { super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      decoration: BoxDecoration(
        color: FlutterFlowTheme.of(context).primaryBackground,
        boxShadow: [BoxShadow(blurRadius: 15.0, color: Color(0x33000000), offset: Offset(0.0, 5.0))],
        borderRadius: BorderRadius.circular(10.0),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 15.0), child:
          Column(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              ButtonSettingsLargeWidget(textButton: 'Upgrade plan', showLeft: true, textLeft: 'Remaining Credits : ', icon: 'custom:MyFlutterApp:e801:crownn', textRight: (FFAppState().userCredits).toString()),
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Switch.adaptive(value: (_ffValues['242'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _ffValues['242'] = v; });
}, activeColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground),
                  Expanded(flex: 1, child:
                    ButtonSettingsWidget(text: 'Settings', firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                ],
              ),
              Flexible(flex: 1, child:
                ButtonSettingsWidget(text: 'Audio Source', firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettingsWidget(text: 'Audio HD', firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettingsWidget(text: 'Video Source', firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettingsWidget(text: 'Video HD', firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettingsWidget(text: 'Video SD', firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Text('Generate the same AI voice change with a different voice',
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
              ),
              Flexible(flex: 1, child:
                Container(
                  width: MediaQuery.sizeOf(context).width * 1.00,
                  height: 100.0,
                  decoration: BoxDecoration(
                    color: Colors.transparent,
                  ),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    ListView(
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.horizontal,
                      children: (() {
                        final items252 = ((FFAppState().appVocals) as List? ?? const []);
                        return List<Widget>.generate(items252.length, (vocalIndex) {
                          // ignore: unused_local_variable
                          final vocal = items252[vocalIndex];
                          return [
                            CardVocalMediaWidget(file: (widget.vid ?? 'id'), mediaType: (widget.type ?? ''), vocalAuUn: '', vocalID: '', vocalImage: '', vocalName: ''),
                          ].first;
                        });
                      })().divide(SizedBox(width: 10.0)),
                    ),
                ),
              ),
            ].divide(SizedBox(height: 10.0)).addToStart(SizedBox(height: 15.0)),
          ),
        ),
    );
  }
}
