import 'package:flutter/material.dart';
import 'package:google_fonts/google_fonts.dart';

abstract class FlutterFlowTheme {
  static FlutterFlowTheme of(BuildContext context) =>
      Theme.of(context).brightness == Brightness.dark ? DarkModeTheme() : LightModeTheme();

  late Color primary;
  late Color secondary;
  late Color tertiary;
  late Color alternate;
  late Color primaryText;
  late Color secondaryText;
  late Color primaryBackground;
  late Color secondaryBackground;
  late Color accent1;
  late Color accent2;
  late Color accent3;
  late Color accent4;
  late Color success;
  late Color warning;
  late Color error;
  late Color info;

  TextStyle get displayLarge => GoogleFonts.inter(color: primaryText, fontSize: 64.0, fontWeight: FontWeight.w600);
  String get displayLargeFamily => 'Inter';
  TextStyle get displayMedium => GoogleFonts.inter(color: primaryText, fontSize: 44.0, fontWeight: FontWeight.w600);
  String get displayMediumFamily => 'Inter';
  TextStyle get displaySmall => GoogleFonts.inter(color: primaryText, fontSize: 36.0, fontWeight: FontWeight.w600);
  String get displaySmallFamily => 'Inter';
  TextStyle get headlineLarge => GoogleFonts.inter(color: primaryText, fontSize: 32.0, fontWeight: FontWeight.w600);
  String get headlineLargeFamily => 'Inter';
  TextStyle get headlineMedium => GoogleFonts.inter(color: primaryText, fontSize: 28.0, fontWeight: FontWeight.w600);
  String get headlineMediumFamily => 'Inter';
  TextStyle get headlineSmall => GoogleFonts.inter(color: primaryText, fontSize: 24.0, fontWeight: FontWeight.w600);
  String get headlineSmallFamily => 'Inter';
  TextStyle get titleLarge => GoogleFonts.inter(color: primaryText, fontSize: 20.0, fontWeight: FontWeight.w600);
  String get titleLargeFamily => 'Inter';
  TextStyle get titleMedium => GoogleFonts.inter(color: primaryText, fontSize: 18.0, fontWeight: FontWeight.w600);
  String get titleMediumFamily => 'Inter';
  TextStyle get titleSmall => GoogleFonts.inter(color: primaryText, fontSize: 12.0, fontWeight: FontWeight.w600);
  String get titleSmallFamily => 'Inter';
  TextStyle get labelLarge => GoogleFonts.inter(color: primaryText, fontSize: 16.0, fontWeight: FontWeight.normal);
  String get labelLargeFamily => 'Inter';
  TextStyle get labelMedium => GoogleFonts.inter(color: primaryText, fontSize: 14.0, fontWeight: FontWeight.normal);
  String get labelMediumFamily => 'Inter';
  TextStyle get labelSmall => GoogleFonts.inter(color: primaryText, fontSize: 12.0, fontWeight: FontWeight.normal);
  String get labelSmallFamily => 'Inter';
  TextStyle get bodyLarge => GoogleFonts.inter(color: primaryText, fontSize: 16.0, fontWeight: FontWeight.normal);
  String get bodyLargeFamily => 'Inter';
  TextStyle get bodyMedium => GoogleFonts.inter(color: primaryText, fontSize: 14.0, fontWeight: FontWeight.normal);
  String get bodyMediumFamily => 'Inter';
  TextStyle get bodySmall => GoogleFonts.inter(color: primaryText, fontSize: 12.0, fontWeight: FontWeight.normal);
  String get bodySmallFamily => 'Inter';
}

class LightModeTheme extends FlutterFlowTheme {
  late Color primary = const Color(0xFF245C49);
  late Color secondary = const Color(0xFFA4CBB2);
  late Color tertiary = const Color(0xFFD6B98A);
  late Color alternate = const Color(0xFFE8EDE9);
  late Color primaryText = const Color(0xFF203D32);
  late Color secondaryText = const Color(0xFF7B8882);
  late Color primaryBackground = const Color(0xFFF6F8F7);
  late Color secondaryBackground = const Color(0xFFFFFFFF);
  late Color accent1 = const Color(0x4C4B39EF);
  late Color accent2 = const Color(0x4D39D2C0);
  late Color accent3 = const Color(0x4DEE8B60);
  late Color accent4 = const Color(0xCCFFFFFF);
  late Color success = const Color(0xFF245C49);
  late Color warning = const Color(0xFFF4C649);
  late Color error = const Color(0xFFFF5963);
  late Color info = const Color(0xFFFFFFFF);
}

class DarkModeTheme extends FlutterFlowTheme {
  late Color primary = const Color(0xFF245C49);
  late Color secondary = const Color(0xFFA4CBB2);
  late Color tertiary = const Color(0xFFD6B98A);
  late Color alternate = const Color(0xFFE8EDE9);
  late Color primaryText = const Color(0xFF203D32);
  late Color secondaryText = const Color(0xFF7B8882);
  late Color primaryBackground = const Color(0xFFF6F8F7);
  late Color secondaryBackground = const Color(0xFFFFFFFF);
  late Color accent1 = const Color(0x4C4B39EF);
  late Color accent2 = const Color(0x4D39D2C0);
  late Color accent3 = const Color(0x4DEE8B60);
  late Color accent4 = const Color(0xFF1D2428);
  late Color success = const Color(0xFF245C49);
  late Color warning = const Color(0xFFF4C649);
  late Color error = const Color(0xFFFF5963);
  late Color info = const Color(0xFFFFFFFF);
}

/// The Google Fonts families by the name google_fonts gives their fonts ('InterTight' for 'Inter Tight').
final Map<String, String> _googleFontsFamilies = {for (final name in GoogleFonts.asMap().keys) name.replaceAll(' ', ''): name};

extension TextStyleHelper on TextStyle {
  TextStyle override({Color? color, String? fontFamily, double? fontSize, FontWeight? fontWeight, FontStyle? fontStyle, TextDecoration? decoration, double? letterSpacing, double? lineHeight, List<Shadow>? shadows, bool useGoogleFonts = true}) {
    final style = copyWith(color: color, fontFamily: fontFamily, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);
    // A Google font holds one weight and style ('Inter_regular', 'InterTight_600'): another weight, style or family
    // is loaded through google_fonts.
    if (!useGoogleFonts || (fontFamily == null && fontWeight == null && fontStyle == null)) return style;
    final current = this.fontFamily ?? '';
    final variant = current.lastIndexOf('_');
    final family = fontFamily ?? (variant > 0 ? _googleFontsFamilies[current.substring(0, variant)] : null);
    return family != null && GoogleFonts.asMap().containsKey(family) ? GoogleFonts.getFont(family, textStyle: style) : style;
  }
}
