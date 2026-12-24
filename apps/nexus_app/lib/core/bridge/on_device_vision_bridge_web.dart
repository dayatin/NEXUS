/// Single detected label stub on Web.
class OnDeviceLabel {
  const OnDeviceLabel({required this.text, required this.confidence});
  final String text;
  final double confidence;

  factory OnDeviceLabel.fromMap(Map<Object?, Object?> map) => OnDeviceLabel(
        text: (map['text'] as String? ?? '').trim(),
        confidence: (map['confidence'] as num?)?.toDouble() ?? 0.0,
      );
}

/// Honest unavailable result stub on Web.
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

Future<OnDeviceVisionResult> analyzeImageOnDevice(
  String sourcePath, {
  double minConfidence = 0.55,
}) async =>
    OnDeviceVisionResult.unavailable;
