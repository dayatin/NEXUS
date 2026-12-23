const List<double> kStoryboardRatios = [0.10, 0.35, 0.60, 0.85];

List<int> computeStoryboardTimestampsMs(int durationMs) {
  if (durationMs <= 0) return const [1000, 2000, 3000, 4000];
  return kStoryboardRatios
      .map((r) => (durationMs * r).floor())
      .toList(growable: false);
}

String storyboardFramePath(String cachePath, int index) {
  final dot = cachePath.lastIndexOf('.');
  final stem = dot > 0 ? cachePath.substring(0, dot) : cachePath;
  return '${stem}_f$index.png';
}

class VideoStoryboardDescriptor {
  const VideoStoryboardDescriptor({
    required this.available,
    this.durationMs = 0,
    this.framePaths = const [],
    this.frameTimestampsMs = const [],
  });

  final bool available;
  final int durationMs;
  final List<String> framePaths;
  final List<int> frameTimestampsMs;

  static const VideoStoryboardDescriptor unavailable =
      VideoStoryboardDescriptor(available: false);

  bool get hasFrames => available && framePaths.isNotEmpty;

  factory VideoStoryboardDescriptor.fromMap(Map<Object?, Object?> map) {
    final rawPaths = map['framePaths'];
    final rawTs = map['frameTimestampsMs'];
    return VideoStoryboardDescriptor(
      available: map['available'] as bool? ?? false,
      durationMs: (map['durationMs'] as num?)?.toInt() ?? 0,
      framePaths: [
        if (rawPaths is List)
          for (final p in rawPaths)
            if (p is String && p.isNotEmpty) p,
      ],
      frameTimestampsMs: [
        if (rawTs is List)
          for (final t in rawTs)
            if (t is num) t.toInt(),
      ],
    );
  }
}

Future<VideoStoryboardDescriptor> extractVideoStoryboard({
  required String sourcePath,
  required String cachePath,
  int maxPx = 320,
}) async =>
    VideoStoryboardDescriptor.unavailable;
