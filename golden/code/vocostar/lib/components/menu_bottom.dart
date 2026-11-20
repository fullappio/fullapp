import '/components/button_settings.dart';
import '/components/card_vocal_media.dart';
import '/components/button_settings_large.dart';
import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/settings_user/settings_user.dart';
import '/pages/user_library/user_library.dart';
import 'package:provider/provider.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/navigation.dart';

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
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }

  @override
  void initState() { super.initState(); variableServices.addListener(_variableChanged); }
  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
        boxShadow: const [BoxShadow(blurRadius: 15.0, color: Color(0x33000000), offset: Offset(0.0, 5.0))],
        borderRadius: BorderRadius.circular(10.0),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        _buildGenerateTheSameColumn(context),
    );
  }

  Widget _buildGenerateTheSameColumn(BuildContext context) {
    final userCredits = context.select<AppState, int>((s) => s.userCredits);

    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 15.0), child:
      Column(
        mainAxisSize: MainAxisSize.min,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          ButtonSettingsLarge(textButton: AppLocalizations.of(context)!.upgradePlan, showLeft: true, textLeft: AppLocalizations.of(context)!.remainingCredits, icon: 'custom:MyFlutterApp:e801:crownn', textRight: (userCredits).toString()),
          _buildRow2(context),
          Flexible(flex: 1, child:
            InkWell(
              onTap: () async {
                await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.audioSrc ?? 'x'),);
              },
              child:
              ButtonSettings(text: AppLocalizations.of(context)!.audioSource, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
            ),
          ),
          Flexible(flex: 1, child:
            InkWell(
              onTap: () async {
                await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.audioHD ?? 'x'),);
              },
              child:
              ButtonSettings(text: AppLocalizations.of(context)!.audioHd, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
            ),
          ),
          Flexible(flex: 1, child:
            InkWell(
              onTap: () async {
                await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.videoSrc ?? 'x'),);
              },
              child:
              ButtonSettings(text: AppLocalizations.of(context)!.videoSource, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
            ),
          ),
          Flexible(flex: 1, child:
            _buildVideohd(context),
          ),
          Flexible(flex: 1, child:
            _buildVideosd(context),
          ),
          Text(AppLocalizations.of(context)!.generateTheSameAi,
            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
          ),
          Flexible(flex: 1, child:
            _buildContainer2(context),
          ),
        ].divide(const SizedBox(height: 10.0)).addToStart(const SizedBox(height: 15.0)),
      ),
    );
  }

  Widget _buildRow2(BuildContext context) {
    return Row(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Switch.adaptive(value: (_values['242'] as bool? ?? true), onChanged: (v) async {
    safeSetState(() { _values['242'] = v; });
    if (v == false) {
      final appState = context.read<AppState>();
      setDarkModeSetting(context, ThemeMode.dark);
      appState.lightMode = false;
    }
    if (v == true) {
      final appState = context.read<AppState>();
      setDarkModeSetting(context, ThemeMode.light);
      appState.lightMode = true;
    }
    }, activeThumbColor: Theme.of(context).platform == TargetPlatform.iOS || Theme.of(context).platform == TargetPlatform.macOS ? null : context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate, inactiveThumbColor: context.appColors.secondaryBackground),
                      Expanded(flex: 1, child:
                        InkWell(
                          onTap: () async {
                            context.pushNamed(SettingsUser.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                          },
                          child:
                          ButtonSettings(text: AppLocalizations.of(context)!.settings, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
                        ),
                      ),
                    ],
                  );
  }

  Widget _buildVideohd(BuildContext context) {
    return InkWell(
      onTap: () async {
        final appState = context.read<AppState>();
        if ((appState.userPremium) == true) {
          await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.videoHD ?? 'x'),);
        } else {
          await action_blocks.paywallR1(context,);
        }
      },
      child:
      ButtonSettings(text: AppLocalizations.of(context)!.videoHd, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
    );
  }

  Widget _buildVideosd(BuildContext context) {
    return InkWell(
      onTap: () async {
        final appState = context.read<AppState>();
        if ((appState.userPremium) == true) {
          await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.videoSD ?? 'x'),);
        } else {
          await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.videoAds ?? 'x'),);
        }
      },
      child:
      ButtonSettings(text: AppLocalizations.of(context)!.videoSd, firstIcon: 'settings_sharp', lastIcon: 'arrow_forward_ios_rounded'),
    );
  }

  Widget _buildContainer2(BuildContext context) {
    final appVocals = context.select<AppState, List<dynamic>>((s) => s.appVocals);

    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 100.0,
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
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
                InkWell(
                  onTap: () async {
                    final appState = context.read<AppState>();
                    final creditcheck = await actions.userCreditsCheck(variableServices.authToken, (widget.voiceCredits ?? 300));
                    if (((() { final dynamic computed = ((creditcheck).toString() == ('true').toString()); return computed; })()) == true) {
                      if (((() { final dynamic vVoicetype = (widget.voicetype ?? 'x'); final dynamic computed = ((vVoicetype).toString() == ('text').toString()); return computed; })()) == true) {
                        await actions.userMediaConverter(variableServices.authToken, (() { final dynamic computed = (vocal as dynamic)?['id']; return computed; })(), (widget.voicetype ?? 'x'), 'app', (() { final dynamic vVoiceCredits = (widget.voiceCredits ?? 300); final dynamic vVoiceText = (widget.voiceText ?? 'x'); final dynamic vVoicelang = (widget.voicelang ?? 'x'); final dynamic computed = <String, dynamic>{'text_src': vVoiceText, 'language': vVoicelang, 'credits': vVoiceCredits}; return computed; })(), (widget.voiceCredits ?? 300));
                      } else {
                        if (((() { final dynamic vVoicetype = (widget.voicetype ?? 'x'); final dynamic computed = ((vVoicetype).toString() == ('video').toString()); return computed; })()) == true) {
                          await actions.userMediaConverter(variableServices.authToken, (() { final dynamic computed = (vocal as dynamic)?['id']; return computed; })(), (widget.voicetype ?? 'x'), 'app', (() { final dynamic vVideoSrc = (widget.videoSrc ?? 'x'); final dynamic vVoiceCredits = (widget.voiceCredits ?? 300); final dynamic computed = <String, dynamic>{'video_src': vVideoSrc, 'credits': vVoiceCredits}; return computed; })(), (widget.voiceCredits ?? 300));
                        } else {
                          await actions.userMediaConverter(variableServices.authToken, (() { final dynamic computed = (vocal as dynamic)?['id']; return computed; })(), (widget.voicetype ?? 'x'), 'app', (() { final dynamic vAudioSrc = (widget.audioSrc ?? 'x'); final dynamic vVoiceCredits = (widget.voiceCredits ?? 300); final dynamic computed = <String, dynamic>{'audio_src': vAudioSrc, 'credits': vVoiceCredits}; return computed; })(), (widget.voiceCredits ?? 300));
                        }
                      }
                      await actions.userCreditsUpdate(appState.userCredits, (widget.voiceCredits ?? 300));
                      await Future.delayed(const Duration(milliseconds: 1000));
                      if (!context.mounted) return;
                      context.goNamed(UserLibrary.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                    } else {
                      soundPlayers['playUnlockReplay'] ??= AudioPlayer();
                      if (soundPlayers['playUnlockReplay']!.playing) { await soundPlayers['playUnlockReplay']!.stop(); }
                      soundPlayers['playUnlockReplay']!.setVolume(1);
                      soundPlayers['playUnlockReplay']!.setUrl(((() { final dynamic computed = (vocal as dynamic)?['audio_unlock']; return computed; })()).toString()).then((_) => soundPlayers['playUnlockReplay']!.play());
                      if (!context.mounted) return;
                      await action_blocks.paywallR1(context,);
                    }
                  },
                  child:
                  CardVocalMedia(file: (widget.vid ?? 'id'), mediaType: (widget.type ?? ''), vocalAuUn: vocal['audio_unlock'], vocalID: (vocal['id'])?.toString() ?? '', vocalImage: (vocal['image'])?.toString() ?? '', vocalName: (vocal['display_name'])?.toString() ?? ''),
                ),
              ].first;
            });
          })().divide(const SizedBox(width: 10.0)),
        ),
    );
  }
}
