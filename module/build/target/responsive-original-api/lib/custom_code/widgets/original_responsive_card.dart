import 'package:flutter/material.dart';
import '/core/util.dart';

class OriginalResponsiveCard extends StatelessWidget {
  const OriginalResponsiveCard({super.key, this.width, this.height});
  final double? width;
  final double? height;

  @override
  Widget build(BuildContext context) {
    final defaults = responsiveVisibility(context: context);
    final partial = responsiveVisibility(context: context, phone: false);
    final mobile = isMobileWidth(context);
    final width = MediaQuery.sizeOf(context).width;
    final category = width < kBreakpointSmall ? 'Mobile'
        : width < kBreakpointMedium ? 'Tablet'
        : width < kBreakpointLarge ? 'Tablet (landscape)' : 'Desktop';
    return SizedBox(width: this.width, height: height,
      child: Text('Original API: $category\nDefaults: $defaults\nPhone disabled: $partial\nisMobileWidth: $mobile'));
  }
}
