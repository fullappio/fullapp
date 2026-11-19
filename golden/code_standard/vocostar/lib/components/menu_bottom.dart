import '/components/button_settings.dart';
import '/components/card_vocal_media.dart';
import '/components/button_settings_large.dart';
import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import 'package:provider/provider.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class MenuBottom extends StatefulWidget {
  const MenuBottom({super.key, required this.voicelang, required this.videoHD, required this.videoAds, required this.type, required this.vid, required this.audioSrc, required this.voiceCredits, required this.voicetype, required this.voiceText, required this.audioHD, required this.videoSrc, required this.videoSD});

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
  State<MenuBottom> createState() => _MenuBottomState();
}

class _MenuBottomState extends State<MenuBottom> {
  List<dynamic> userVocalsReplay = <dynamic>[];
  final Map<String, dynamic> _values = {'242': true};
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
    final userCredits = context.select<AppState, int>((s) => s.userCredits);
    final appVocals = context.select<AppState, List<dynamic>>((s) => s.appVocals);

    return
    Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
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
              ButtonSettingsLarge(textButton: AppLocalizations.of(context)!.upgradePlan, showLeft: true, textLeft: AppLocalizations.of(context)!.remainingCredits, icon: 'custom:MyFlutterApp:e801:crownn', textRight: (userCredits).toString()),
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Switch.adaptive(value: (_values['242'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _values['242'] = v; });
}, activeColor: context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate, inactiveThumbColor: context.appColors.secondaryBackground),
                  Expanded(flex: 1, child:
                    ButtonSettings(text: AppLocalizations.of(context)!.settings, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
                  ),
                ],
              ),
              Flexible(flex: 1, child:
                ButtonSettings(text: AppLocalizations.of(context)!.audioSource, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettings(text: AppLocalizations.of(context)!.audioHd, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettings(text: AppLocalizations.of(context)!.videoSource, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettings(text: AppLocalizations.of(context)!.videoHd, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Flexible(flex: 1, child:
                ButtonSettings(text: AppLocalizations.of(context)!.videoSd, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
              ),
              Text(AppLocalizations.of(context)!.generateTheSameAi,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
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
                        final items252 = ((appVocals) as List? ?? const []);
                        return List<Widget>.generate(items252.length, (vocalIndex) {
                          final vocal = items252[vocalIndex];
                          return [
                            CardVocalMedia(file: (widget.vid ?? 'id'), mediaType: (widget.type ?? ''), vocalAuUn: vocal['audio_unlock'], vocalID: (vocal['id'])?.toString() ?? '', vocalImage: (vocal['image'])?.toString() ?? '', vocalName: (vocal['display_name'])?.toString() ?? ''),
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
