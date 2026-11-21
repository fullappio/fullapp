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
  const MenuBottom({super.key, required this.type, this.vid, this.videoSD, this.videoHD, this.audioHD, this.videoAds, this.audioSrc, this.videoSrc, this.voicetype, this.voiceText, this.voiceCredits, this.voicelang});

  final String? type;
  final String? vid;
  final String? videoSD;
  final String? videoHD;
  final String? audioHD;
  final String? videoAds;
  final String? audioSrc;
  final String? videoSrc;
  final String? voicetype;
  final String? voiceText;
  final int? voiceCredits;
  final String? voicelang;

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
    final userPremium = context.select<AppState, bool>((s) => s.userPremium);
    final userCredits = context.select<AppState, int>((s) => s.userCredits);

    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 15.0), child:
      Column(
        mainAxisSize: MainAxisSize.min,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          if ((() { final dynamic vType = (widget.type ?? ''); final dynamic vUserPremium = userPremium; return ((((((vUserPremium).toString() == (false).toString())).toString() == 'true') && ((((vType).toString() != ('media').toString())).toString() == 'true'))); })())
          ButtonSettingsLarge(textLeft: AppLocalizations.of(context)!.remainingCredits, textRight: (userCredits).toString(), textButton: AppLocalizations.of(context)!.upgradePlan, icon: 'custom:MyFlutterApp:e801:crownn', showLeft: true),
          _buildRow2(context),
          if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('audio').toString())); })())
          Flexible(flex: 1, child:
            InkWell(
              onTap: () async {
                await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.audioSrc ?? 'x'),);
              },
              child:
              ButtonSettings(firstIcon: 'settings_sharp', text: AppLocalizations.of(context)!.audioSource, lastIcon: 'arrow_forward_ios_rounded'),
            ),
          ),
          if ((() { final dynamic vType = (widget.type ?? ''); return ((((((vType).toString() == ('audio').toString())).toString() == 'true') || ((((vType).toString() == ('text').toString())).toString() == 'true'))); })())
          Flexible(flex: 1, child:
            InkWell(
              onTap: () async {
                await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.audioHD ?? 'x'),);
              },
              child:
              ButtonSettings(firstIcon: 'settings_sharp', text: AppLocalizations.of(context)!.audioHd, lastIcon: 'arrow_forward_ios_rounded'),
            ),
          ),
          if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('video').toString())); })())
          Flexible(flex: 1, child:
            InkWell(
              onTap: () async {
                await downloadFile(filename: (() { final dynamic vCurrentTime = DateTime.now(); final dynamic computed = ['vocostar', (vCurrentTime as DateTime).microsecondsSinceEpoch].join(); return computed; })(), url: (widget.videoSrc ?? 'x'),);
              },
              child:
              ButtonSettings(firstIcon: 'settings_sharp', text: AppLocalizations.of(context)!.videoSource, lastIcon: 'arrow_forward_ios_rounded'),
            ),
          ),
          if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('video').toString())); })())
          Flexible(flex: 1, child:
            _buildVideohd(context),
          ),
          if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('video').toString())); })())
          Flexible(flex: 1, child:
            _buildVideosd(context),
          ),
          if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('media').toString())); })())
          Text(AppLocalizations.of(context)!.generateTheSameAi,
            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
          ),
          if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('media').toString())); })())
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
                      if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('home').toString())); })())
                      Switch.adaptive(value: (Theme.of(context).brightness == Brightness.light), onChanged: (v) async {
    safeSetState(() { _values['242'] = v; });
    if (v == false) {
      final appState = context.read<AppState>();
      logFirebaseEvent('Switch_ON_TOGGLED_OFF');
      logFirebaseEvent('Switch_set_dark_mode');
      setDarkModeSetting(context, ThemeMode.dark);
      logFirebaseEvent('Switch_update_app_state');
      logFirebaseEvent('Switch_update_app_state');
      appState.lightMode = false;
    }
    if (v == true) {
      final appState = context.read<AppState>();
      logFirebaseEvent('Switch_ON_TOGGLED_ON');
      logFirebaseEvent('Switch_set_dark_mode');
      setDarkModeSetting(context, ThemeMode.light);
      logFirebaseEvent('Switch_update_app_state');
      logFirebaseEvent('Switch_update_app_state');
      appState.lightMode = true;
    }
    }, activeThumbColor: Theme.of(context).platform == TargetPlatform.iOS || Theme.of(context).platform == TargetPlatform.macOS ? null : context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate, inactiveThumbColor: context.appColors.secondaryBackground),
                      if ((() { final dynamic vType = (widget.type ?? ''); return (((vType).toString() == ('home').toString())); })())
                      Expanded(flex: 1, child:
                        InkWell(
                          onTap: () async {
                            context.pushNamed(SettingsUser.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                          },
                          child:
                          ButtonSettings(firstIcon: 'settings_sharp', text: AppLocalizations.of(context)!.settings, lastIcon: 'arrow_forward_ios_rounded'),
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
      ButtonSettings(firstIcon: 'settings_sharp', text: AppLocalizations.of(context)!.videoHd, lastIcon: 'arrow_forward_ios_rounded'),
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
      ButtonSettings(firstIcon: 'settings_sharp', text: AppLocalizations.of(context)!.videoSd, lastIcon: 'arrow_forward_ios_rounded'),
    );
  }

  Widget _buildContainer2(BuildContext context) {
    final appVocals = context.select<AppState, (List<dynamic>,)>((s) => (s.appVocals,)).$1;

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
          shrinkWrap: false,
          scrollDirection: Axis.horizontal,
          primary: true,
          children: (() {
            final items252 = ((appVocals) as List? ?? const []);
            return List<Widget>.generate(items252.length, (vocalIndex) {
              final vocal = items252[vocalIndex];
              return [
                InkWell(
                  onTap: () async {
                    final appState = context.read<AppState>();
                    final creditcheck = await actions.userCreditsCheck(variableServices.authToken, (widget.voiceCredits ?? 300));
                    if (creditcheck == true) {
                      if (((widget.voicetype ?? 'x')) == 'text') {
                        await actions.userMediaConverter(variableServices.authToken, (() { final dynamic computed = (vocal as dynamic)?['id']; return computed; })(), (widget.voicetype ?? 'x'), 'app', (() { final dynamic vVoiceCredits = (widget.voiceCredits ?? 300); final dynamic vVoiceText = (widget.voiceText ?? 'x'); final dynamic vVoicelang = (widget.voicelang ?? 'x'); final dynamic computed = <String, dynamic>{'text_src': vVoiceText, 'language': vVoicelang, 'credits': vVoiceCredits}; return computed; })(), (widget.voiceCredits ?? 300));
                      } else {
                        if (((widget.voicetype ?? 'x')) == 'video') {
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
                  CardVocalMedia(vocalName: (vocal['display_name'])?.toString() ?? '', vocalImage: (vocal['image'])?.toString() ?? '', vocalID: (vocal['id'])?.toString() ?? '', vocalAuUn: vocal['audio_unlock'], mediaType: (widget.type ?? ''), file: (widget.vid ?? 'id')),
                ),
              ].first;
            });
          })().divide(const SizedBox(width: 10.0)),
        ),
    );
  }
}
