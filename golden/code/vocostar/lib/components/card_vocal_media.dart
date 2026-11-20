import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:provider/provider.dart';
import 'package:flutter/material.dart';

class CardVocalMedia extends StatefulWidget {
  const CardVocalMedia({super.key, required this.file, required this.mediaType, required this.vocalAuUn, required this.vocalID, required this.vocalImage, required this.vocalName});

  final String? file;
  final String? mediaType;
  final String? vocalAuUn;
  final String? vocalID;
  final String? vocalImage;
  final String? vocalName;

  @override
  State<CardVocalMedia> createState() => _CardVocalMediaState();
}

class _CardVocalMediaState extends State<CardVocalMedia> {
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
    SizedBox(
      width: 100.0,
      height: 100.0,
      child:
        Stack(
          alignment: const AlignmentDirectional(0.0, 0.0),
          children: <Widget>[
            Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
              Container(
                decoration: BoxDecoration(
                  color: Colors.transparent,
                  borderRadius: BorderRadius.circular(10.0),
                ),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  InkWell(
                    onTap: () async {
                      final appState = context.read<AppState>();
                      final creditCheck = await actions.userCreditsCheck(variableServices.authToken, 250);
                      if (((() { final dynamic computed = ((creditCheck).toString() == ('true').toString()); return computed; })()) == true) {
                        await actions.userCreditsUpdate(appState.userCredits, 300);
                        if (((() { final dynamic vMediaType = (widget.mediaType ?? ''); final dynamic computed = ((vMediaType).toString() == ('text').toString()); return computed; })()) == true) {
                          await actions.userMediaConverter(variableServices.authToken, (widget.vocalID ?? ''), 'audio', 'app', (() { final dynamic vFile = (widget.file ?? ''); final dynamic computed = <String, dynamic>{'audio_src': vFile}; return computed; })(), 300);
                        } else {
                          if (((() { final dynamic vMediaType = (widget.mediaType ?? ''); final dynamic computed = ((vMediaType).toString() == ('video').toString()); return computed; })()) == true) {
                            await actions.userMediaConverter(variableServices.authToken, (widget.vocalID ?? ''), 'video', 'app', (() { final dynamic vFile = (widget.file ?? ''); final dynamic computed = <String, dynamic>{'video_src': vFile}; return computed; })(), 300);
                          } else {
                            await actions.userMediaConverter(variableServices.authToken, (widget.vocalID ?? ''), 'audio', 'app', (() { final dynamic vFile = (widget.file ?? ''); final dynamic computed = <String, dynamic>{'audio_src': vFile}; return computed; })(), 300);
                          }
                        }
                      } else {
                        if (!context.mounted) return;
                        await action_blocks.paywallR1(context,);
                      }
                    },
                    child:
                    ClipRRect(borderRadius: BorderRadius.circular(10.0), child: Image(image: ((widget.vocalImage ?? '')).startsWith('http') ? NetworkImage((widget.vocalImage ?? '')) : AssetImage((widget.vocalImage ?? '')) as ImageProvider,
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: MediaQuery.sizeOf(context).height * 1.00,
                      fit: BoxFit.cover,
                    )),
                  ),
              ),
            ),
            Align(alignment: const AlignmentDirectional(-1.0, 1.0), child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(7.0, 0.0, 0.0, 3.0), child:
                Text((widget.vocalName ?? ''),
                  style: context.appTextStyles.bodyLarge.override(color: const Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          ],
        ),
    );
  }
}
