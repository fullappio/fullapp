import 'package:flutter/material.dart';

class WelcomeCard extends StatelessWidget {
  const WelcomeCard({super.key, this.width, this.height, required this.caption});
  final double? width;
  final double? height;
  final String caption;

  @override
  Widget build(BuildContext context) {
  // BEGIN CUSTOM CODE
  return Container(width: width, height: height, color: Colors.deepPurple.shade50, alignment: Alignment.center, child: Text(caption, style: const TextStyle(color: Colors.deepPurple)));
  // END CUSTOM CODE
  }
}
