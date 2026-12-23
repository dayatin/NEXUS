import 'dart:ui';

import 'package:flutter/material.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';

/// Atmospheric translucent glass card with backdrop blur, 1px hairline border,
/// and subtle hover/selection accent glow (`#38BDF8` / `#2DD4BF`).
class NexusGlassCard extends StatefulWidget {
  const NexusGlassCard({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(NexusTokens.spaceMd),
    this.margin,
    this.borderRadius = NexusTokens.radiusLg,
    this.blurSigma = NexusTokens.glassBlurSigma,
    this.onTap,
    this.glowColor,
    this.secondaryGlowColor,
    this.backgroundColor,
    this.borderColor,
    this.enableHoverGlow = true,
    this.selected = false,
    this.semanticLabel,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final EdgeInsetsGeometry? margin;
  final double borderRadius;
  final double blurSigma;
  final VoidCallback? onTap;
  final Color? glowColor;
  final Color? secondaryGlowColor;
  final Color? backgroundColor;
  final Color? borderColor;
  final bool enableHoverGlow;
  final bool selected;
  final String? semanticLabel;

  @override
  State<NexusGlassCard> createState() => _NexusGlassCardState();
}

class _NexusGlassCardState extends State<NexusGlassCard> {
  bool _hovered = false;
  bool _focused = false;

  bool get _isHighlighted =>
      widget.selected || _focused || (widget.enableHoverGlow && _hovered);

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final radius = BorderRadius.circular(widget.borderRadius);
    final primaryGlow = widget.glowColor ?? surfaces.accentPrimary;
    final secondaryGlow = widget.secondaryGlowColor ?? surfaces.accentSecondary;

    final effectiveBorder = _isHighlighted
        ? primaryGlow.withValues(alpha: widget.selected ? 0.62 : 0.44)
        : (widget.borderColor ?? surfaces.hairline);

    final effectiveBg = _isHighlighted
        ? Color.alphaBlend(
            primaryGlow.withValues(alpha: isDark ? 0.06 : 0.04),
            widget.backgroundColor ?? surfaces.glass,
          )
        : (widget.backgroundColor ?? surfaces.glass);

    final shadows = _isHighlighted
        ? <BoxShadow>[
            BoxShadow(
              color: primaryGlow.withValues(alpha: isDark ? 0.16 : 0.10),
              blurRadius: 18,
              spreadRadius: -2,
              offset: const Offset(0, 6),
            ),
            BoxShadow(
              color: secondaryGlow.withValues(alpha: isDark ? 0.08 : 0.05),
              blurRadius: 10,
              spreadRadius: -4,
              offset: const Offset(0, 2),
            ),
          ]
        : const <BoxShadow>[];

    Widget content = Padding(
      padding: widget.padding,
      child: widget.child,
    );

    if (widget.onTap != null) {
      content = Material(
        type: MaterialType.transparency,
        child: InkWell(
          borderRadius: radius,
          onTap: widget.onTap,
          onFocusChange: (focused) => setState(() => _focused = focused),
          hoverColor: primaryGlow.withValues(alpha: 0.04),
          splashColor: primaryGlow.withValues(alpha: 0.10),
          child: content,
        ),
      );
    }

    Widget card = AnimatedContainer(
      duration: const Duration(milliseconds: 160),
      curve: Curves.easeOutCubic,
      margin: widget.margin,
      decoration: BoxDecoration(
        borderRadius: radius,
        boxShadow: shadows,
      ),
      child: ClipRRect(
        borderRadius: radius,
        child: BackdropFilter(
          filter: ImageFilter.blur(
            sigmaX: widget.blurSigma,
            sigmaY: widget.blurSigma,
          ),
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 160),
            curve: Curves.easeOutCubic,
            decoration: BoxDecoration(
              color: effectiveBg,
              borderRadius: radius,
              border: Border.all(
                color: effectiveBorder,
                width: 1,
              ),
            ),
            child: content,
          ),
        ),
      ),
    );

    if (widget.enableHoverGlow || widget.onTap != null) {
      card = MouseRegion(
        cursor: widget.onTap != null
            ? SystemMouseCursors.click
            : SystemMouseCursors.basic,
        onEnter: (_) => setState(() => _hovered = true),
        onExit: (_) => setState(() => _hovered = false),
        child: card,
      );
    }

    if (widget.semanticLabel != null) {
      card = Semantics(
        label: widget.semanticLabel,
        button: widget.onTap != null,
        selected: widget.selected,
        child: card,
      );
    }

    return card;
  }
}
