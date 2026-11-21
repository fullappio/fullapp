import '/core/app_theme.dart';
import '/core/util.dart';
import '/pages/user_record_video/user_record_video.dart';
import 'package:flutter/material.dart';
import '/core/navigation.dart';

class CardVocalList extends StatelessWidget {
  const CardVocalList({super.key, required this.vocalName, required this.vocalImage, required this.vocalAuVi, required this.vocalID, required this.vocalAuAu, required this.vocalAuTx, required this.vocalAuUn, required this.vocalType});

  final String? vocalName;
  final String? vocalImage;
  final String? vocalAuVi;
  final String? vocalID;
  final String? vocalAuAu;
  final String? vocalAuTx;
  final String? vocalAuUn;
  final String? vocalType;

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
                      context.pushNamed(UserRecordVideo.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'vocalName': (vocalName ?? ''), 'vocalImage': (vocalImage ?? ''), 'vocalAuAu': (vocalAuAu ?? ''), 'vocalID': (vocalID ?? ''), 'vocalAuVi': (vocalAuVi ?? 'vocalAudio'), 'vocalAuTx': (vocalAuTx ?? ''), 'vocalAuUn': (vocalAuUn ?? ''), 'vocalType': (vocalType ?? '')});
                    },
                    child:
                    ClipRRect(borderRadius: BorderRadius.circular(10.0), child: Image(image: ((vocalImage ?? '')).startsWith('http') ? NetworkImage((vocalImage ?? '')) : AssetImage((vocalImage ?? '')) as ImageProvider,
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: MediaQuery.sizeOf(context).height * 1.00,
                      fit: BoxFit.cover,
                    )),
                  ),
              ),
            ),
            Align(alignment: const AlignmentDirectional(-1.0, 1.0), child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(7.0, 0.0, 0.0, 3.0), child:
                Text((vocalName ?? ''),
                  style: context.appTextStyles.bodyLarge.override(color: const Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          ],
        ),
    );
  }
}
