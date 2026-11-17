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

  TextStyle get displayLarge => GoogleFonts.interTight(color: primaryText, fontSize: 64.0, fontWeight: FontWeight.w600);
  String get displayLargeFamily => 'Inter Tight';
  TextStyle get displayMedium => GoogleFonts.interTight(color: primaryText, fontSize: 44.0, fontWeight: FontWeight.w600);
  String get displayMediumFamily => 'Inter Tight';
  TextStyle get displaySmall => GoogleFonts.interTight(color: primaryText, fontSize: 36.0, fontWeight: FontWeight.w600);
  String get displaySmallFamily => 'Inter Tight';
  TextStyle get headlineLarge => GoogleFonts.interTight(color: primaryText, fontSize: 32.0, fontWeight: FontWeight.w600);
  String get headlineLargeFamily => 'Inter Tight';
  TextStyle get headlineMedium => GoogleFonts.interTight(color: primaryText, fontSize: 28.0, fontWeight: FontWeight.w600);
  String get headlineMediumFamily => 'Inter Tight';
  TextStyle get headlineSmall => GoogleFonts.interTight(color: primaryText, fontSize: 24.0, fontWeight: FontWeight.w600);
  String get headlineSmallFamily => 'Inter Tight';
  TextStyle get titleLarge => GoogleFonts.interTight(color: primaryText, fontSize: 20.0, fontWeight: FontWeight.w600);
  String get titleLargeFamily => 'Inter Tight';
  TextStyle get titleMedium => GoogleFonts.interTight(color: primaryText, fontSize: 18.0, fontWeight: FontWeight.w600);
  String get titleMediumFamily => 'Inter Tight';
  TextStyle get titleSmall => GoogleFonts.interTight(color: primaryText, fontSize: 16.0, fontWeight: FontWeight.w600);
  String get titleSmallFamily => 'Inter Tight';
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
  late Color primary = const Color(0xFF4B39EF);
  late Color secondary = const Color(0xFF39D2C0);
  late Color tertiary = const Color(0xFFEE8B60);
  late Color alternate = const Color(0xFFE0E3E7);
  late Color primaryText = const Color(0xFF14181B);
  late Color secondaryText = const Color(0xFF57636C);
  late Color primaryBackground = const Color(0xFFF1F4F8);
  late Color secondaryBackground = const Color(0xFFFFFFFF);
  late Color accent1 = const Color(0x4C4B39EF);
  late Color accent2 = const Color(0x4D39D2C0);
  late Color accent3 = const Color(0x4DEE8B60);
  late Color accent4 = const Color(0xCCFFFFFF);
  late Color success = const Color(0xFF249689);
  late Color warning = const Color(0xFFF4C649);
  late Color error = const Color(0xFFFF5963);
  late Color info = const Color(0xFFFFFFFF);
}

class DarkModeTheme extends FlutterFlowTheme {
  late Color primary = const Color(0xFF4B39EF);
  late Color secondary = const Color(0xFF39D2C0);
  late Color tertiary = const Color(0xFFEE8B60);
  late Color alternate = const Color(0xFF262D34);
  late Color primaryText = const Color(0xFFFFFFFF);
  late Color secondaryText = const Color(0xFF95A1AC);
  late Color primaryBackground = const Color(0xFF1D2428);
  late Color secondaryBackground = const Color(0xFF14181B);
  late Color accent1 = const Color(0x4C4B39EF);
  late Color accent2 = const Color(0x4D39D2C0);
  late Color accent3 = const Color(0x4DEE8B60);
  late Color accent4 = const Color(0xFF1D2428);
  late Color success = const Color(0xFF249689);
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
