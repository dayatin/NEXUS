import 'package:flutter/material.dart';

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
    privacy: Color(0xFF0B6E7D),
    success: Color(0xFF146C43),
    unlinked: Color(0xFF5B4B8A),
  );

  static const dark = NexusSemanticColors(
    offline: Color(0xFF94A3B8),
    warning: Color(0xFFF6C46B),
    privacy: Color(0xFF5FD3E3),
    success: Color(0xFF6AD99D),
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

/// Design-system spacing & layout breakpoint tokens (`ADAPTIVE_UI_DESIGN_SPEC.md`).
abstract final class NexusTokens {
  static const double compactMax = 600;
  static const double mediumMax = 1024;
  static const double sidebarWidth = 248;
  static const double radiusMd = 12;
  static const double radiusLg = 16;
  static const double spaceSm = 8;
  static const double spaceMd = 16;
  static const double spaceLg = 24;
}

/// Canonical Material 3 light & dark themes for NEXUS.
abstract final class NexusTheme {
  static ThemeData light() {
    final scheme = ColorScheme.fromSeed(
      seedColor: const Color(0xFF0B6E7D),
      brightness: Brightness.light,
    );
    return ThemeData(
      useMaterial3: true,
      colorScheme: scheme,
      scaffoldBackgroundColor: scheme.surface,
      extensions: const [NexusSemanticColors.light],
      cardTheme: CardThemeData(
        elevation: 0,
        color: scheme.surfaceContainerLow,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
          side: BorderSide(color: scheme.outlineVariant),
        ),
      ),
    );
  }

  static ThemeData dark() {
    final scheme = ColorScheme.fromSeed(
      seedColor: const Color(0xFF3FB8C9),
      brightness: Brightness.dark,
    );
    return ThemeData(
      useMaterial3: true,
      colorScheme: scheme,
      scaffoldBackgroundColor: scheme.surface,
      extensions: const [NexusSemanticColors.dark],
      cardTheme: CardThemeData(
        elevation: 0,
        color: scheme.surfaceContainerLow,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
          side: BorderSide(color: scheme.outlineVariant),
        ),
      ),
    );
  }
}
