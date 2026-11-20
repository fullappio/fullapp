import '/core/app_theme.dart';
import '/core/util.dart';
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
                ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.asset('assets/images/logo_vocostar_158a2cc9e9d6108d_b9a27e74c2c1058b.png',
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
                  const Icon(Icons.notes, color: Color(0xFFFFFFFF), size: 35.0),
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
