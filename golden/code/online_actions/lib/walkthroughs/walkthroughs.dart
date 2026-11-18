import 'package:flutter/material.dart';
import 'package:tutorial_coach_mark/tutorial_coach_mark.dart';

/// The keys of the widgets the walkthroughs point at, by widget id.
final Map<String, GlobalKey> ffWalkthroughKeys = {};

/// The walkthroughs being shown, by name.
final Map<String, TutorialCoachMark?> ffWalkthroughControllers = {};

GlobalKey ffWalkthroughKey(String id) => ffWalkthroughKeys.putIfAbsent(id, () => GlobalKey());

TutorialCoachMark createIntroWalkthrough(BuildContext context) => TutorialCoachMark(
    targets: [
      TargetFocus(
        identify: '2',
        keyTarget: ffWalkthroughKey('9501'),
        shape: ShapeLightFocus.Circle,
        paddingFocus: 8.0,
        contents: [
          TargetContent(
            align: ContentAlign.bottom,
            builder: (context, controller) => Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Firestore', style: const TextStyle(color: Colors.white, fontSize: 20, fontWeight: FontWeight.bold)),
                Text('Writes items.', style: const TextStyle(color: Colors.white)),
              ],
            ),
          ),
        ],
      ),
    ],
    hideSkip: false,
    textSkip: 'Skip',
    opacityShadow: 0.70,
  );
