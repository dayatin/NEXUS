import 'dart:io';
import 'package:flutter/services.dart';

/// Single detected label returned by on-device ML Kit Image Labeling (`Subphase 13.1.1`).
class OnDeviceLabel {
  const OnDeviceLabel({required this.text, required this.confidence});

  final String text;
  final double confidence;

  factory OnDeviceLabel.fromMap(Map<Object?, Object?> map) => OnDeviceLabel(
        text: (map['text'] as String? ?? '').trim(),
        confidence: (map['confidence'] as num?)?.toDouble() ?? 0.0,
      );
}

/// Result returned by on-device image OCR, object labeling & dominant colors (zero cloud upload).
class OnDeviceVisionResult {
  const OnDeviceVisionResult({
    required this.available,
    this.ocrText = '',
    this.labels = const [],
    this.colors = const [],
    this.error,
  });

  final bool available;
  final String ocrText;
  final List<OnDeviceLabel> labels;
  final List<String> colors;
  final String? error;

  static const OnDeviceVisionResult unavailable =
      OnDeviceVisionResult(available: false);

  bool get hasContent =>
      ocrText.isNotEmpty || labels.isNotEmpty || colors.isNotEmpty;

  factory OnDeviceVisionResult.fromMap(Map<Object?, Object?> map) {
    final rawLabels = map['labels'];
    final rawColors = map['colors'];
    final labels = <OnDeviceLabel>[
      if (rawLabels is List)
        for (final entry in rawLabels)
          if (entry is Map) OnDeviceLabel.fromMap(entry),
    ];
    final colors = <String>[
      if (rawColors is List)
        for (final entry in rawColors)
          if (entry is String && entry.trim().isNotEmpty)
            entry.trim().toLowerCase(),
    ];
    return OnDeviceVisionResult(
      available: map['available'] as bool? ?? false,
      ocrText: (map['ocrText'] as String? ?? '').trim(),
      labels: labels.where((l) => l.text.isNotEmpty).toList(growable: false),
      colors: colors,
      error: map['error'] as String?,
    );
  }
}

const MethodChannel _platformChannel =
    MethodChannel('dev.nexus.nexus_app/platform');

/// Run on-device ML Kit OCR + Image Labeling on Android (zero network egress).
/// Returns [OnDeviceVisionResult.unavailable] honestly on non-Android platforms.
Future<OnDeviceVisionResult> analyzeImageOnDevice(
  String sourcePath, {
  double minConfidence = 0.55,
}) async {
  if (!Platform.isAndroid || sourcePath.trim().isEmpty) {
    return OnDeviceVisionResult.unavailable;
  }
  try {
    final raw = await _platformChannel.invokeMethod<Map<Object?, Object?>>(
      'analyzeImageOnDevice',
      <String, Object>{
        'sourcePath': sourcePath,
        'minConfidence': minConfidence,
      },
    );
    if (raw == null) return OnDeviceVisionResult.unavailable;
    return OnDeviceVisionResult.fromMap(raw);
  } catch (e) {
    return OnDeviceVisionResult(available: false, error: e.toString());
  }
}
