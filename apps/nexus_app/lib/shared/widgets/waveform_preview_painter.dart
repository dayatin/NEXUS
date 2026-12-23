import 'package:flutter/material.dart';
import '../../core/theme/nexus_theme.dart';

/// Custom painter rendering normalized audio waveform peaks (`0.0..=1.0`)
/// or an honest muted baseline when peaks are unavailable (`Subphase 3.2.2`).
class WaveformPreviewPainter extends CustomPainter {
  const WaveformPreviewPainter({
    required this.peaks,
    required this.primaryColor,
    required this.secondaryColor,
    required this.mutedColor,
  });

  final List<double> peaks;
  final Color primaryColor;
  final Color secondaryColor;
  final Color mutedColor;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final midY = size.height / 2;

    if (peaks.isEmpty) {
      final paint = Paint()
        ..color = mutedColor.withValues(alpha: 0.45)
        ..strokeWidth = 2
        ..strokeCap = StrokeCap.round;
      const dashWidth = 6.0;
      const dashGap = 5.0;
      var x = 8.0;
      while (x < size.width - 8) {
        final endX = (x + dashWidth).clamp(0.0, size.width - 8);
        canvas.drawLine(Offset(x, midY), Offset(endX, midY), paint);
        x += dashWidth + dashGap;
      }
      return;
    }

    final barCount = peaks.length;
    final usableWidth = (size.width - 16).clamp(1.0, double.infinity);
    final slotWidth = usableWidth / barCount;
    final barWidth = (slotWidth * 0.58).clamp(1.5, 6.0);
    final maxBarHalf = (size.height - 16) / 2;

    final shader = LinearGradient(
      colors: [primaryColor, secondaryColor],
    ).createShader(Rect.fromLTWH(0, 0, size.width, size.height));
    final paint = Paint()
      ..shader = shader
      ..style = PaintingStyle.fill;

    for (var i = 0; i < barCount; i++) {
      final amp = peaks[i].clamp(0.06, 1.0);
      final halfH = (amp * maxBarHalf).clamp(2.0, maxBarHalf);
      final cx = 8.0 + (i + 0.5) * slotWidth;
      final rect = RRect.fromRectAndRadius(
        Rect.fromCenter(
          center: Offset(cx, midY),
          width: barWidth,
          height: halfH * 2,
        ),
        Radius.circular(barWidth / 2),
      );
      canvas.drawRRect(rect, paint);
    }
  }

  @override
  bool shouldRepaint(covariant WaveformPreviewPainter oldDelegate) =>
      oldDelegate.peaks != peaks ||
      oldDelegate.primaryColor != primaryColor ||
      oldDelegate.secondaryColor != secondaryColor;
}

/// Compact reusable widget wrapping [WaveformPreviewPainter] with theme colors.
class WaveformPreviewBar extends StatelessWidget {
  const WaveformPreviewBar({
    super.key,
    required this.peaks,
    this.height = 64,
  });

  final List<double> peaks;
  final double height;

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    return SizedBox(
      height: height,
      width: double.infinity,
      child: CustomPaint(
        painter: WaveformPreviewPainter(
          peaks: peaks,
          primaryColor: surfaces.accentPrimary,
          secondaryColor: surfaces.accentSecondary,
          mutedColor: scheme.onSurfaceVariant,
        ),
      ),
    );
  }
}
