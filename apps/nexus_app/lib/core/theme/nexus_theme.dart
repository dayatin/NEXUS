import 'package:flutter/material.dart';

/// 4-tier atmospheric surface & glass tokens extending Material 3 `ColorScheme`.
@immutable
class NexusSurfaceColors extends ThemeExtension<NexusSurfaceColors> {
  const NexusSurfaceColors({
    required this.canvas,
    required this.surface,
    required this.elevated,
    required this.glass,
    required this.hairline,
    required this.accentPrimary,
    required this.accentSecondary,
  });

  /// Tier 0: deepest app background (`#090C10` in dark mode).
  final Color canvas;

  /// Tier 1: standard panel / card surface (`#0F141B` in dark mode).
  final Color surface;

  /// Tier 2: raised popover / sheet / selected surface (`#161D27` in dark mode).
  final Color elevated;

  /// Tier 3: translucent glass surface (`#1A222E` at 0.72 alpha in dark mode).
  final Color glass;

  /// Subtle 1px structural hairline (`Colors.white` at 0.08 alpha in dark mode).
  final Color hairline;

  /// Primary atmospheric accent glow (`#38BDF8`).
  final Color accentPrimary;

  /// Secondary atmospheric accent glow (`#2DD4BF`).
  final Color accentSecondary;

  static const light = NexusSurfaceColors(
    canvas: Color(0xFFF6F8FB),
    surface: Color(0xFFFFFFFF),
    elevated: Color(0xFFEEF3F8),
    glass: Color(0xC7FFFFFF),
    hairline: Color(0x14000000), // Colors.black at ~0.08 alpha
    accentPrimary: Color(0xFF0284C7),
    accentSecondary: Color(0xFF0D9488),
  );

  static const dark = NexusSurfaceColors(
    canvas: NexusTokens.darkCanvas,
    surface: NexusTokens.darkSurface,
    elevated: NexusTokens.darkElevated,
    glass: Color(0xB81A222E), // #1A222E at 0.72 alpha (184 / 255 ≈ 0.7216)
    hairline: Color(0x14FFFFFF), // Colors.white at ~0.08 alpha (20 / 255 ≈ 0.0784)
    accentPrimary: NexusTokens.accentSky,
    accentSecondary: NexusTokens.accentTeal,
  );

  /// Safely resolves the active [NexusSurfaceColors] from context.
  static NexusSurfaceColors of(BuildContext context) {
    final theme = Theme.of(context);
    return theme.extension<NexusSurfaceColors>() ??
        (theme.brightness == Brightness.dark ? dark : light);
  }

  @override
  NexusSurfaceColors copyWith({
    Color? canvas,
    Color? surface,
    Color? elevated,
    Color? glass,
    Color? hairline,
    Color? accentPrimary,
    Color? accentSecondary,
  }) {
    return NexusSurfaceColors(
      canvas: canvas ?? this.canvas,
      surface: surface ?? this.surface,
      elevated: elevated ?? this.elevated,
      glass: glass ?? this.glass,
      hairline: hairline ?? this.hairline,
      accentPrimary: accentPrimary ?? this.accentPrimary,
      accentSecondary: accentSecondary ?? this.accentSecondary,
    );
  }

  @override
  NexusSurfaceColors lerp(ThemeExtension<NexusSurfaceColors>? other, double t) {
    if (other is! NexusSurfaceColors) return this;
    return NexusSurfaceColors(
      canvas: Color.lerp(canvas, other.canvas, t)!,
      surface: Color.lerp(surface, other.surface, t)!,
      elevated: Color.lerp(elevated, other.elevated, t)!,
      glass: Color.lerp(glass, other.glass, t)!,
      hairline: Color.lerp(hairline, other.hairline, t)!,
      accentPrimary: Color.lerp(accentPrimary, other.accentPrimary, t)!,
      accentSecondary: Color.lerp(accentSecondary, other.accentSecondary, t)!,
    );
  }
}

/// Semantic status colors extending Material 3 `ColorScheme` for honest state badges.
@immutable
class NexusSemanticColors extends ThemeExtension<NexusSemanticColors> {
  const NexusSemanticColors({
    required this.offline,
    required this.warning,
    required this.privacy,
    required this.success,
    required this.unlinked,
  });

  final Color offline;
  final Color warning;
  final Color privacy;
  final Color success;
  final Color unlinked;

  static const light = NexusSemanticColors(
    offline: Color(0xFF475569),
    warning: Color(0xFF9A5B00),
    privacy: Color(0xFF0284C7),
    success: Color(0xFF146C43),
    unlinked: Color(0xFF5B4B8A),
  );

  static const dark = NexusSemanticColors(
    offline: Color(0xFF94A3B8),
    warning: Color(0xFFF6C46B),
    privacy: Color(0xFF38BDF8),
    success: Color(0xFF2DD4BF),
    unlinked: Color(0xFFC4B5FD),
  );

  @override
  NexusSemanticColors copyWith({
    Color? offline,
    Color? warning,
    Color? privacy,
    Color? success,
    Color? unlinked,
  }) {
    return NexusSemanticColors(
      offline: offline ?? this.offline,
      warning: warning ?? this.warning,
      privacy: privacy ?? this.privacy,
      success: success ?? this.success,
      unlinked: unlinked ?? this.unlinked,
    );
  }

  @override
  NexusSemanticColors lerp(ThemeExtension<NexusSemanticColors>? other, double t) {
    if (other is! NexusSemanticColors) return this;
    return NexusSemanticColors(
      offline: Color.lerp(offline, other.offline, t)!,
      warning: Color.lerp(warning, other.warning, t)!,
      privacy: Color.lerp(privacy, other.privacy, t)!,
      success: Color.lerp(success, other.success, t)!,
      unlinked: Color.lerp(unlinked, other.unlinked, t)!,
    );
  }
}

/// Design-system spacing, surface palette & layout breakpoint tokens (`ADAPTIVE_UI_DESIGN_SPEC.md`).
abstract final class NexusTokens {
  static const double compactMax = 600;
  static const double mediumMax = 1024;
  static const double sidebarWidth = 248;
  static const double radiusMd = 12;
  static const double radiusLg = 16;
  static const double radiusXl = 20;
  static const double spaceXs = 4;
  static const double spaceSm = 8;
  static const double spaceMd = 16;
  static const double spaceLg = 24;
  static const double glassBlurSigma = 14;
  static const double hairlineAlpha = 0.08;
  static const double darkGlassAlpha = 0.72;

  static const Color darkCanvas = Color(0xFF090C10);
  static const Color darkSurface = Color(0xFF0F141B);
  static const Color darkElevated = Color(0xFF161D27);
  static const Color darkGlassBase = Color(0xFF1A222E);
  static const Color accentSky = Color(0xFF38BDF8);
  static const Color accentTeal = Color(0xFF2DD4BF);
}

/// Canonical Material 3 light & dark themes for NEXUS.
abstract final class NexusTheme {
  static TextTheme _buildTextTheme(TextTheme base, Color primary, Color muted) {
    return base.copyWith(
      displaySmall: base.displaySmall?.copyWith(
        color: primary,
        fontWeight: FontWeight.w700,
        letterSpacing: -0.6,
        height: 1.15,
      ),
      headlineMedium: base.headlineMedium?.copyWith(
        color: primary,
        fontWeight: FontWeight.w700,
        letterSpacing: -0.45,
        height: 1.2,
      ),
      headlineSmall: base.headlineSmall?.copyWith(
        color: primary,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.35,
        height: 1.22,
      ),
      titleLarge: base.titleLarge?.copyWith(
        color: primary,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.25,
      ),
      titleMedium: base.titleMedium?.copyWith(
        color: primary,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.1,
      ),
      titleSmall: base.titleSmall?.copyWith(
        color: primary,
        fontWeight: FontWeight.w600,
        letterSpacing: 0.0,
      ),
      bodyLarge: base.bodyLarge?.copyWith(
        color: primary,
        height: 1.45,
      ),
      bodyMedium: base.bodyMedium?.copyWith(
        color: primary,
        height: 1.42,
      ),
      bodySmall: base.bodySmall?.copyWith(
        color: muted,
        height: 1.38,
      ),
      labelLarge: base.labelLarge?.copyWith(
        fontWeight: FontWeight.w600,
        letterSpacing: 0.1,
      ),
      labelMedium: base.labelMedium?.copyWith(
        color: muted,
        fontWeight: FontWeight.w500,
        letterSpacing: 0.18,
      ),
      labelSmall: base.labelSmall?.copyWith(
        color: muted,
        fontWeight: FontWeight.w500,
        letterSpacing: 0.28,
      ),
    );
  }

  static ThemeData light() {
    const surfaces = NexusSurfaceColors.light;
    final hairline = Colors.black.withValues(alpha: NexusTokens.hairlineAlpha);
    final base = ThemeData.light(useMaterial3: true);
    final scheme = ColorScheme.fromSeed(
      seedColor: surfaces.accentPrimary,
      brightness: Brightness.light,
    ).copyWith(
      primary: surfaces.accentPrimary,
      secondary: surfaces.accentSecondary,
      surface: surfaces.surface,
      surfaceContainerLowest: surfaces.canvas,
      surfaceContainerLow: surfaces.surface,
      surfaceContainerHigh: surfaces.elevated,
      outlineVariant: hairline,
    );
    final textTheme = _buildTextTheme(
      base.textTheme,
      scheme.onSurface,
      scheme.onSurfaceVariant,
    );

    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.light,
      colorScheme: scheme,
      textTheme: textTheme,
      scaffoldBackgroundColor: surfaces.canvas,
      canvasColor: surfaces.canvas,
      extensions: [
        NexusSemanticColors.light,
        surfaces.copyWith(hairline: hairline),
      ],
      appBarTheme: AppBarTheme(
        backgroundColor: surfaces.canvas,
        foregroundColor: scheme.onSurface,
        elevation: 0,
        scrolledUnderElevation: 0,
        surfaceTintColor: Colors.transparent,
      ),
      dividerTheme: DividerThemeData(
        color: hairline,
        thickness: 1,
        space: 1,
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: surfaces.elevated,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusXl),
          side: BorderSide(color: hairline),
        ),
      ),
      cardTheme: CardThemeData(
        elevation: 0,
        color: surfaces.surface,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
          side: BorderSide(color: hairline),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: surfaces.surface,
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          borderSide: BorderSide(color: hairline),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          borderSide: BorderSide(color: hairline),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          borderSide: BorderSide(color: surfaces.accentPrimary, width: 1.4),
        ),
      ),
      chipTheme: base.chipTheme.copyWith(
        backgroundColor: surfaces.elevated,
        side: BorderSide(color: hairline),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
        ),
      ),
    );
  }

  static ThemeData dark() {
    final hairline = Colors.white.withValues(alpha: NexusTokens.hairlineAlpha);
    final glass = NexusTokens.darkGlassBase.withValues(
      alpha: NexusTokens.darkGlassAlpha,
    );
    final surfaces = NexusSurfaceColors(
      canvas: NexusTokens.darkCanvas,
      surface: NexusTokens.darkSurface,
      elevated: NexusTokens.darkElevated,
      glass: glass,
      hairline: hairline,
      accentPrimary: NexusTokens.accentSky,
      accentSecondary: NexusTokens.accentTeal,
    );
    final base = ThemeData.dark(useMaterial3: true);
    final scheme = ColorScheme.fromSeed(
      seedColor: NexusTokens.accentSky,
      brightness: Brightness.dark,
    ).copyWith(
      primary: NexusTokens.accentSky,
      onPrimary: const Color(0xFF06131D),
      secondary: NexusTokens.accentTeal,
      onSecondary: const Color(0xFF041A18),
      surface: NexusTokens.darkSurface,
      onSurface: const Color(0xFFE6EDF5),
      onSurfaceVariant: const Color(0xFF9AA8BA),
      surfaceContainerLowest: NexusTokens.darkCanvas,
      surfaceContainerLow: NexusTokens.darkSurface,
      surfaceContainer: NexusTokens.darkSurface,
      surfaceContainerHigh: NexusTokens.darkElevated,
      surfaceContainerHighest: const Color(0xFF1E2733),
      outline: Colors.white.withValues(alpha: 0.14),
      outlineVariant: hairline,
    );
    final textTheme = _buildTextTheme(
      base.textTheme,
      scheme.onSurface,
      scheme.onSurfaceVariant,
    );

    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      colorScheme: scheme,
      textTheme: textTheme,
      scaffoldBackgroundColor: NexusTokens.darkCanvas,
      canvasColor: NexusTokens.darkCanvas,
      extensions: [
        NexusSemanticColors.dark,
        surfaces,
      ],
      appBarTheme: AppBarTheme(
        backgroundColor: NexusTokens.darkCanvas,
        foregroundColor: scheme.onSurface,
        elevation: 0,
        scrolledUnderElevation: 0,
        surfaceTintColor: Colors.transparent,
      ),
      dividerTheme: DividerThemeData(
        color: hairline,
        thickness: 1,
        space: 1,
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: NexusTokens.darkElevated,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusXl),
          side: BorderSide(color: hairline),
        ),
      ),
      cardTheme: CardThemeData(
        elevation: 0,
        color: NexusTokens.darkSurface,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
          side: BorderSide(color: hairline),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: NexusTokens.darkSurface,
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          borderSide: BorderSide(color: hairline),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          borderSide: BorderSide(color: hairline),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          borderSide: const BorderSide(
            color: NexusTokens.accentSky,
            width: 1.4,
          ),
        ),
      ),
      chipTheme: base.chipTheme.copyWith(
        backgroundColor: NexusTokens.darkElevated,
        side: BorderSide(color: hairline),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
        ),
      ),
    );
  }
}
