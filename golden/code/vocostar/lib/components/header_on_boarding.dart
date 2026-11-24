import '/core/app_theme.dart';
import '/core/widgets.dart';
import 'package:flutter/material.dart';

class HeaderOnBoarding extends StatelessWidget {
  const HeaderOnBoarding({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 40.0,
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
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: <Widget>[
                      Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
                        Container(
                          width: MediaQuery.sizeOf(context).width * 0.90,
                          height: 30.0,
                          decoration: const BoxDecoration(
                            color: Colors.transparent,
                          ),
                          alignment: const AlignmentDirectional(-1.0, -1.0),
                          child:
                            LinearPercentIndicator(percent: 0.10, width: 120.0, lineHeight: 7.0, animation: true, animateFromLastPercent: true, progressColor: context.appColors.tertiary, backgroundColor: const Color(0xFF747474), barRadius: const Radius.circular(3.5), padding: EdgeInsets.zero),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ),
    );
  }
}
