import 'dart:math' as math;
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:flutter/material.dart';
import 'image_bytes_loader.dart';

/// Real 256-bin RGB + luminance histogram computed from decoded RGBA pixels
/// (`Subphase 9.2.1`). Zero fabricated/placeholder values.
class ColorHistogramData {
  const ColorHistogramData({
    required this.red,
    required this.green,
    required this.blue,
    required this.luminance,
    required this.width,
    required this.height,
    required this.sampledPixels,
    required this.maxBin,
    required this.meanLuminance,
  });

  final List<int> red;
  final List<int> green;
  final List<int> blue;
  final List<int> luminance;
  final int width;
  final int height;
  final int sampledPixels;
  final int maxBin;
  final double meanLuminance;
}

/// Computes an exact 256-bin RGB + BT.709 luminance histogram from packed RGBA bytes.
///
/// Works identically across Windows, Linux, macOS, Android, iOS, and Web.
ColorHistogramData computeHistogramFromRgba(
  Uint8List rgba, {
  required int width,
  required int height,
  int maxSamples = 65536,
}) {
  final red = List<int>.filled(256, 0);
  final green = List<int>.filled(256, 0);
  final blue = List<int>.filled(256, 0);
  final luma = List<int>.filled(256, 0);

  final totalPixels = rgba.length ~/ 4;
  if (totalPixels <= 0) {
    return ColorHistogramData(
      red: red,
      green: green,
      blue: blue,
      luminance: luma,
      width: width,
      height: height,
      sampledPixels: 0,
      maxBin: 0,
      meanLuminance: 0,
    );
  }

  final step = math.max(1, totalPixels ~/ math.max(1, maxSamples));
  var sampled = 0;
  var lumaSum = 0.0;
  for (var px = 0; px < totalPixels; px += step) {
    final i = px * 4;
    final r = rgba[i];
    final g = rgba[i + 1];
    final b = rgba[i + 2];
    final y = ((0.2126 * r) + (0.7152 * g) + (0.0722 * b)).round().clamp(0, 255);
    red[r]++;
    green[g]++;
    blue[b]++;
    luma[y]++;
    lumaSum += y;
    sampled++;
  }

  var maxBin = 0;
  for (var i = 0; i < 256; i++) {
    if (red[i] > maxBin) maxBin = red[i];
    if (green[i] > maxBin) maxBin = green[i];
    if (blue[i] > maxBin) maxBin = blue[i];
  }

  return ColorHistogramData(
    red: red,
    green: green,
    blue: blue,
    luminance: luma,
    width: width,
    height: height,
    sampledPixels: sampled,
    maxBin: maxBin,
    meanLuminance: sampled > 0 ? lumaSum / sampled : 0,
  );
}

/// Decodes raw image bytes via `dart:ui` at bounded resolution and computes the histogram.
Future<ColorHistogramData?> computeHistogramFromImageBytes(
  Uint8List bytes, {
  int targetWidth = 256,
}) async {
  ui.Codec? codec;
  ui.Image? image;
  try {
    codec = await ui.instantiateImageCodec(
      bytes,
      targetWidth: targetWidth,
    );
    final frame = await codec.getNextFrame();
    image = frame.image;
    final bd = await image.toByteData(format: ui.ImageByteFormat.rawRgba);
    if (bd == null) return null;
    return computeHistogramFromRgba(
      bd.buffer.asUint8List(),
      width: image.width,
      height: image.height,
    );
  } catch (_) {
    return null;
  } finally {
    image?.dispose();
    codec?.dispose();
  }
}

/// Loads bytes from a local image path across IO platforms and computes its histogram.
Future<ColorHistogramData?> computeHistogramFromPath(String? path) async {
  if (path == null || path.isEmpty) return null;
  final bytes = await loadImageBytesFromPath(path);
  if (bytes == null || bytes.isEmpty) return null;
  return computeHistogramFromImageBytes(bytes);
}

/// Renders a layered RGB + luminance area histogram matching the Windows 11 Photos
/// `Info` drawer (`Subphase 9.2.1`).
class ColorHistogramPainter extends CustomPainter {
  const ColorHistogramPainter({required this.data});

  final ColorHistogramData data;

  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;
    if (w <= 0 || h <= 0 || data.maxBin <= 0) return;

    // Subtle baseline & quarter gridlines.
    final gridPaint = Paint()
      ..color = Colors.white.withValues(alpha: 0.08)
      ..strokeWidth = 1;
    for (var i = 1; i <= 3; i++) {
      final gx = w * (i / 4);
      canvas.drawLine(Offset(gx, 0), Offset(gx, h), gridPaint);
    }

    // Use mild sqrt compression so sparse peaks and shadow detail both stay legible.
    final norm = math.sqrt(data.maxBin.toDouble());

    void drawChannel(List<int> bins, Color strokeColor, double fillAlpha) {
      final fillPath = Path()..moveTo(0, h);
      final linePath = Path();
      for (var i = 0; i < 256; i++) {
        final x = (i / 255) * w;
        final v = (math.sqrt(bins[i].toDouble()) / norm).clamp(0.0, 1.0);
        final y = h - (v * (h - 4));
        if (i == 0) {
          linePath.moveTo(x, y);
        } else {
          linePath.lineTo(x, y);
        }
        fillPath.lineTo(x, y);
      }
      fillPath
        ..lineTo(w, h)
        ..close();

      canvas.drawPath(
        fillPath,
        Paint()
          ..color = strokeColor.withValues(alpha: fillAlpha)
          ..style = PaintingStyle.fill,
      );
      canvas.drawPath(
        linePath,
        Paint()
          ..color = strokeColor.withValues(alpha: 0.9)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.2,
      );
    }

    drawChannel(data.red, const Color(0xFFF87171), 0.24);
    drawChannel(data.green, const Color(0xFF4ADE80), 0.22);
    drawChannel(data.blue, const Color(0xFF60A5FA), 0.26);
    drawChannel(data.luminance, Colors.white.withValues(alpha: 0.6), 0.08);
  }

  @override
  bool shouldRepaint(covariant ColorHistogramPainter oldDelegate) =>
      oldDelegate.data != data;
}

/// Self-loading RGB histogram widget with honest unavailable fallback.
class ColorHistogramView extends StatefulWidget {
  const ColorHistogramView({
    super.key,
    this.imagePath,
    this.precomputed,
    this.height = 96,
  });

  final String? imagePath;
  final ColorHistogramData? precomputed;
  final double height;

  @override
  State<ColorHistogramView> createState() => _ColorHistogramViewState();
}

class _ColorHistogramViewState extends State<ColorHistogramView> {
  Future<ColorHistogramData?>? _future;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(covariant ColorHistogramView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.imagePath != widget.imagePath ||
        oldWidget.precomputed != widget.precomputed) {
      _load();
    }
  }

  void _load() {
    if (widget.precomputed != null) {
      _future = null;
      return;
    }
    _future = computeHistogramFromPath(widget.imagePath);
  }

  @override
  Widget build(BuildContext context) {
    if (widget.precomputed != null) {
      return _frame(widget.precomputed!);
    }
    return FutureBuilder<ColorHistogramData?>(
      future: _future,
      builder: (context, snap) {
        final data = snap.data;
        if (snap.connectionState == ConnectionState.waiting) {
          return Container(
            height: widget.height,
            decoration: BoxDecoration(
              color: const Color(0xFF0F141B),
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: Colors.white.withValues(alpha: 0.08)),
            ),
            child: const Center(
              child: SizedBox(
                width: 18,
                height: 18,
                child: CircularProgressIndicator(strokeWidth: 2),
              ),
            ),
          );
        }
        if (data == null || data.sampledPixels == 0) {
          return Container(
            height: widget.height,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: const Color(0xFF0F141B),
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: Colors.white.withValues(alpha: 0.08)),
            ),
            child: Text(
              'Histogram unavailable for this image',
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: Theme.of(context).colorScheme.onSurfaceVariant,
                  ),
            ),
          );
        }
        return _frame(data);
      },
    );
  }

  Widget _frame(ColorHistogramData data) {
    return Container(
      key: const ValueKey('mv-color-histogram-canvas'),
      height: widget.height,
      width: double.infinity,
      padding: const EdgeInsets.only(top: 6),
      decoration: BoxDecoration(
        color: const Color(0xFF0F141B),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: Colors.white.withValues(alpha: 0.08)),
      ),
      clipBehavior: Clip.antiAlias,
      child: CustomPaint(
        painter: ColorHistogramPainter(data: data),
      ),
    );
  }
}
