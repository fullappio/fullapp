import '/core/app_theme.dart';
import '/core/util.dart';
import '/actions/action_blocks.dart' as action_blocks;
import '/components/menu_bottom.dart';
import 'package:flutter/material.dart';

class HeaderWidget extends StatelessWidget {
  const HeaderWidget({super.key, required this.clean, required this.menuVIew});

  final bool? clean;
  final bool? menuVIew;

  @override
  Widget build(BuildContext context) {
    return
    Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
      Container(
        width: MediaQuery.sizeOf(context).width * 1.00,
        height: 60.0,
        decoration: BoxDecoration(
          color: context.appColors.alternate,
        ),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          const _Row2(),
      ),
    );
  }
}

class _Row2 extends StatelessWidget {
  const _Row2();

  @override
  Widget build(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(-1.0, -1.0), child:
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const _Container2(),
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.asset('assets/images/logo_vocostar_f3c93ff6012d42d2_f8bc764f50c53894.png',
                  width: 175.0,
                  fit: BoxFit.contain,
                )),
              ],
            ),
            Container(
              width: 45.0,
              decoration: const BoxDecoration(
                color: Colors.transparent,
              ),
              alignment: const AlignmentDirectional(-1.0, -1.0),
              child:
                InkWell(
                  onTap: () async {
                    await action_blocks.paywallR1(context,);
                  },
                  child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 5.0, 0.0, 0.0), child:
                        Icon(const IconData(0xe801, fontFamily: 'MyFlutterApp'), color: context.appColors.tertiary, size: 35.0),
                      ),
                    ],
                  ),
                ),
            ),
          ],
        ),
      ),
    );
  }
}

class _Container2 extends StatelessWidget {
  const _Container2();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 45.0,
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            [
              Container(
                width: 35.0,
                decoration: const BoxDecoration(
                  color: Colors.transparent,
                ),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  InkWell(
                    onTap: () async {
                      await showModalBottomSheet(isScrollControlled: true, backgroundColor: const Color(0x00000000), isDismissible: false, enableDrag: false, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: const MenuBottom(voicelang: 'x', videoHD: 'x', videoAds: 'x', type: 'home', vid: 'id', audioSrc: 'x', voiceCredits: 300, voicetype: 'x', voiceText: 'x', audioHD: 'x', videoSrc: 'x', videoSD: 'x')));
                    },
                    child:
                    const Icon(Icons.notes, color: Color(0xFFFFFFFF), size: 35.0),
                  ),
              ),
              Container(
                width: 35.0,
                decoration: const BoxDecoration(
                  color: Colors.transparent,
                ),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  InkWell(
                    onTap: () async {
                      context.safePop();
                    },
                    child:
                    Icon(Icons.chevron_left_rounded, color: context.appColors.secondary, size: 35.0),
                  ),
              ),
            ][0],
          ],
        ),
    );
  }
}
