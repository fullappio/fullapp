import '/core/app_theme.dart';
import '/core/util.dart';
import '/actions/action_blocks.dart' as action_blocks;
import '/components/menu_bottom.dart';
import 'package:flutter/material.dart';

class HeaderWidget extends StatelessWidget {
  const HeaderWidget({super.key, this.menuVIew, this.clean});

  final bool? menuVIew;
  final bool? clean;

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
          _buildRow2(context),
      ),
    );
  }

  Widget _buildRow2(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(-1.0, -1.0), child:
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            _buildContainer2(context),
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
                Visibility(visible: (() { final dynamic vClean = (clean ?? false); return (((vClean).toString() == ('false').toString())); })(), child:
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
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildContainer2(BuildContext context) {
    return Container(
      width: 45.0,
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Visibility(visible: (() { final dynamic vClean = (clean ?? false); return (((vClean).toString() == ('false').toString())); })(), child:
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
                        await showModalBottomSheet(isScrollControlled: true, backgroundColor: const Color(0x00000000), isDismissible: false, enableDrag: false, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: const MenuBottom(type: 'home')));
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
        ),
    );
  }
}
