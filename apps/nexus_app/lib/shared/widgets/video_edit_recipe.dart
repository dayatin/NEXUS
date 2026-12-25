import 'dart:convert';
import 'dart:math' as math;

/// Minimum allowed trimmed/split clip duration (`250 ms`).
const int kMinVideoClipDurationMs = 250;

/// Bottom category tabs matching the dark-studio Video Editor layout.
enum VideoEditorTab {
  trim('Trim'),
  audio('Audio'),
  canvas('Canvas'),
  filters('Filters'),
  adjust('Adjust'),
  beauty('Beauty');

  const VideoEditorTab(this.label);
  final String label;
}

/// Action tiles shown inside the `Trim` tab.
enum VideoTrimTool {
  trim('Trim'),
  speed('Speed'),
  split('Split'),
  delete('Delete'),
  crop('Crop'),
  volume('Volume');

  const VideoTrimTool(this.label);
  final String label;
}

/// Built-in non-destructive color-filter presets (applied via pure 4×5 RGBA matrix).
enum VideoFilterPreset {
  none('None', 0.0, 1.0, 1.0, 0.0),
  vivid('Vivid', 0.03, 1.15, 1.38, 0.02),
  warm('Warm', 0.04, 1.05, 1.12, 0.24),
  cool('Cool', 0.02, 1.06, 1.05, -0.24),
  mono('Mono', 0.0, 1.18, 0.0, 0.0),
  vintage('Vintage', -0.02, 0.92, 0.72, 0.22),
  cinematic('Cinema', -0.04, 1.24, 0.88, -0.08),
  matte('Matte', 0.08, 0.82, 0.90, 0.04);

  const VideoFilterPreset(
    this.label,
    this.brightness,
    this.contrast,
    this.saturation,
    this.warmth,
  );

  final String label;
  final double brightness;
  final double contrast;
  final double saturation;
  final double warmth;
}

/// Supported non-destructive aspect ratio / crop presets.
enum VideoAspectPreset {
  original('Original', null),
  r16x9('16:9', 16 / 9),
  r9x16('9:16', 9 / 16),
  r1x1('1:1', 1.0),
  r4x5('4:5', 4 / 5),
  r4x3('4:3', 4 / 3);

  const VideoAspectPreset(this.label, this.ratio);
  final String label;
  final double? ratio;
}

/// Single editable clip segment inside the non-destructive timeline.
class VideoClipSegment {
  const VideoClipSegment({
    required this.id,
    required this.label,
    required this.sourcePath,
    required this.sourceDurationMs,
    required this.startMs,
    required this.endMs,
    this.speed = 1.0,
    this.volume = 1.0,
    this.muted = false,
    this.rotationQuarterTurns = 0,
    this.cropPreset = VideoAspectPreset.original,
  });

  final String id;
  final String label;
  final String sourcePath;
  final int sourceDurationMs;
  final int startMs;
  final int endMs;
  final double speed; // 0.25 .. 4.0
  final double volume; // 0.0 .. 2.0
  final bool muted;
  final int rotationQuarterTurns; // 0..3
  final VideoAspectPreset cropPreset;

  /// Raw trimmed source span before speed scaling.
  int get sourceSpanMs => math.max(0, endMs - startMs);

  /// Playback duration on the timeline after applying `speed`.
  int get timelineDurationMs =>
      math.max(1, (sourceSpanMs / speed.clamp(0.25, 4.0)).round());

  VideoClipSegment copyWith({
    String? id,
    String? label,
    String? sourcePath,
    int? sourceDurationMs,
    int? startMs,
    int? endMs,
    double? speed,
    double? volume,
    bool? muted,
    int? rotationQuarterTurns,
    VideoAspectPreset? cropPreset,
  }) =>
      VideoClipSegment(
        id: id ?? this.id,
        label: label ?? this.label,
        sourcePath: sourcePath ?? this.sourcePath,
        sourceDurationMs: sourceDurationMs ?? this.sourceDurationMs,
        startMs: startMs ?? this.startMs,
        endMs: endMs ?? this.endMs,
        speed: speed ?? this.speed,
        volume: volume ?? this.volume,
        muted: muted ?? this.muted,
        rotationQuarterTurns: rotationQuarterTurns ?? this.rotationQuarterTurns,
        cropPreset: cropPreset ?? this.cropPreset,
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'label': label,
        'source_path': sourcePath,
        'source_duration_ms': sourceDurationMs,
        'start_ms': startMs,
        'end_ms': endMs,
        'speed': speed,
        'volume': volume,
        'muted': muted,
        'rotation_quarter_turns': rotationQuarterTurns % 4,
        'crop_preset': cropPreset.name,
      };

  factory VideoClipSegment.fromJson(Map<String, dynamic> json) =>
      VideoClipSegment(
        id: json['id'] as String,
        label: json['label'] as String? ?? 'Clip',
        sourcePath: json['source_path'] as String? ?? '',
        sourceDurationMs: (json['source_duration_ms'] as num?)?.round() ?? 1000,
        startMs: (json['start_ms'] as num?)?.round() ?? 0,
        endMs: (json['end_ms'] as num?)?.round() ?? 1000,
        speed: (json['speed'] as num?)?.toDouble() ?? 1.0,
        volume: (json['volume'] as num?)?.toDouble() ?? 1.0,
        muted: json['muted'] as bool? ?? false,
        rotationQuarterTurns:
            (json['rotation_quarter_turns'] as num?)?.round() ?? 0,
        cropPreset: VideoAspectPreset.values.firstWhere(
          (p) => p.name == json['crop_preset'],
          orElse: () => VideoAspectPreset.original,
        ),
      );
}

/// Global canvas framing settings.
class VideoCanvasSpec {
  const VideoCanvasSpec({
    this.aspect = VideoAspectPreset.original,
    this.coverFill = false,
    this.backgroundArgb = 0xFF000000,
  });

  final VideoAspectPreset aspect;
  final bool coverFill;
  final int backgroundArgb;

  VideoCanvasSpec copyWith({
    VideoAspectPreset? aspect,
    bool? coverFill,
    int? backgroundArgb,
  }) =>
      VideoCanvasSpec(
        aspect: aspect ?? this.aspect,
        coverFill: coverFill ?? this.coverFill,
        backgroundArgb: backgroundArgb ?? this.backgroundArgb,
      );

  Map<String, dynamic> toJson() => {
        'aspect': aspect.name,
        'cover_fill': coverFill,
        'background_argb': backgroundArgb,
      };

  factory VideoCanvasSpec.fromJson(Map<String, dynamic> json) =>
      VideoCanvasSpec(
        aspect: VideoAspectPreset.values.firstWhere(
          (p) => p.name == json['aspect'],
          orElse: () => VideoAspectPreset.original,
        ),
        coverFill: json['cover_fill'] as bool? ?? false,
        backgroundArgb: (json['background_argb'] as num?)?.round() ?? 0xFF000000,
      );
}

/// Fine color adjustments applied non-destructively to the live preview.
class VideoAdjustSpec {
  const VideoAdjustSpec({
    this.brightness = 0.0,
    this.contrast = 1.0,
    this.saturation = 1.0,
    this.warmth = 0.0,
    this.vignette = 0.0,
  });

  final double brightness; // -0.5 .. +0.5
  final double contrast; // 0.5 .. 2.0
  final double saturation; // 0.0 .. 2.0
  final double warmth; // -0.5 .. +0.5
  final double vignette; // 0.0 .. 1.0

  bool get isDefault =>
      brightness.abs() < 0.001 &&
      (contrast - 1.0).abs() < 0.001 &&
      (saturation - 1.0).abs() < 0.001 &&
      warmth.abs() < 0.001 &&
      vignette.abs() < 0.001;

  VideoAdjustSpec copyWith({
    double? brightness,
    double? contrast,
    double? saturation,
    double? warmth,
    double? vignette,
  }) =>
      VideoAdjustSpec(
        brightness: brightness ?? this.brightness,
        contrast: contrast ?? this.contrast,
        saturation: saturation ?? this.saturation,
        warmth: warmth ?? this.warmth,
        vignette: vignette ?? this.vignette,
      );

  Map<String, dynamic> toJson() => {
        'brightness': brightness,
        'contrast': contrast,
        'saturation': saturation,
        'warmth': warmth,
        'vignette': vignette,
      };

  factory VideoAdjustSpec.fromJson(Map<String, dynamic> json) =>
      VideoAdjustSpec(
        brightness: (json['brightness'] as num?)?.toDouble() ?? 0.0,
        contrast: (json['contrast'] as num?)?.toDouble() ?? 1.0,
        saturation: (json['saturation'] as num?)?.toDouble() ?? 1.0,
        warmth: (json['warmth'] as num?)?.toDouble() ?? 0.0,
        vignette: (json['vignette'] as num?)?.toDouble() ?? 0.0,
      );
}

/// Non-destructive live preview beauty recipe (glow, soften, brighten, tone).
class VideoBeautySpec {
  const VideoBeautySpec({
    this.glow = 0.0,
    this.soften = 0.0,
    this.brighten = 0.0,
    this.tone = 0.0,
  });

  final double glow; // 0.0 .. 1.0
  final double soften; // 0.0 .. 1.0
  final double brighten; // 0.0 .. 1.0
  final double tone; // 0.0 .. 1.0

  bool get isDefault =>
      glow.abs() < 0.001 &&
      soften.abs() < 0.001 &&
      brighten.abs() < 0.001 &&
      tone.abs() < 0.001;

  VideoBeautySpec copyWith({
    double? glow,
    double? soften,
    double? brighten,
    double? tone,
  }) =>
      VideoBeautySpec(
        glow: glow ?? this.glow,
        soften: soften ?? this.soften,
        brighten: brighten ?? this.brighten,
        tone: tone ?? this.tone,
      );

  Map<String, dynamic> toJson() => {
        'glow': glow,
        'soften': soften,
        'brighten': brighten,
        'tone': tone,
      };

  factory VideoBeautySpec.fromJson(Map<String, dynamic> json) =>
      VideoBeautySpec(
        glow: (json['glow'] as num?)?.toDouble() ?? 0.0,
        soften: (json['soften'] as num?)?.toDouble() ?? 0.0,
        brighten: (json['brighten'] as num?)?.toDouble() ?? 0.0,
        tone: (json['tone'] as num?)?.toDouble() ?? 0.0,
      );
}

/// Global audio mixing settings (never modifies source audio track).
class VideoAudioSpec {
  const VideoAudioSpec({
    this.originalSoundEnabled = true,
    this.masterVolume = 1.0,
    this.fadeInMs = 0,
    this.fadeOutMs = 0,
    this.addedTrackName,
  });

  final bool originalSoundEnabled;
  final double masterVolume; // 0.0 .. 2.0
  final int fadeInMs; // 0 .. 5000
  final int fadeOutMs; // 0 .. 5000
  final String? addedTrackName;

  VideoAudioSpec copyWith({
    bool? originalSoundEnabled,
    double? masterVolume,
    int? fadeInMs,
    int? fadeOutMs,
    Object? addedTrackName = _keepTrack,
  }) =>
      VideoAudioSpec(
        originalSoundEnabled:
            originalSoundEnabled ?? this.originalSoundEnabled,
        masterVolume: masterVolume ?? this.masterVolume,
        fadeInMs: fadeInMs ?? this.fadeInMs,
        fadeOutMs: fadeOutMs ?? this.fadeOutMs,
        addedTrackName: addedTrackName == _keepTrack
            ? this.addedTrackName
            : addedTrackName as String?,
      );

  Map<String, dynamic> toJson() => {
        'original_sound_enabled': originalSoundEnabled,
        'master_volume': masterVolume,
        'fade_in_ms': fadeInMs,
        'fade_out_ms': fadeOutMs,
        'added_track_name': addedTrackName,
      };

  factory VideoAudioSpec.fromJson(Map<String, dynamic> json) => VideoAudioSpec(
        originalSoundEnabled: json['original_sound_enabled'] as bool? ?? true,
        masterVolume: (json['master_volume'] as num?)?.toDouble() ?? 1.0,
        fadeInMs: (json['fade_in_ms'] as num?)?.round() ?? 0,
        fadeOutMs: (json['fade_out_ms'] as num?)?.round() ?? 0,
        addedTrackName: json['added_track_name'] as String?,
      );
}

const Object _keepTrack = Object();

/// Complete immutable non-destructive video edit project recipe (`nexus-video-edit/v1`).
class VideoEditProject {
  const VideoEditProject({
    required this.clips,
    required this.selectedClipId,
    this.canvas = const VideoCanvasSpec(),
    this.filterPreset = VideoFilterPreset.none,
    this.filterIntensity = 1.0,
    this.adjust = const VideoAdjustSpec(),
    this.beauty = const VideoBeautySpec(),
    this.audio = const VideoAudioSpec(),
    this.nextClipSeq = 2,
  });

  final List<VideoClipSegment> clips;
  final String selectedClipId;
  final VideoCanvasSpec canvas;
  final VideoFilterPreset filterPreset;
  final double filterIntensity; // 0.0 .. 1.0
  final VideoAdjustSpec adjust;
  final VideoBeautySpec beauty;
  final VideoAudioSpec audio;
  final int nextClipSeq;

  factory VideoEditProject.initial({
    required String sourcePath,
    required String displayName,
    required int durationMs,
  }) {
    final safeDur = math.max(durationMs, kMinVideoClipDurationMs);
    return VideoEditProject(
      clips: [
        VideoClipSegment(
          id: 'clip-1',
          label: displayName,
          sourcePath: sourcePath,
          sourceDurationMs: safeDur,
          startMs: 0,
          endMs: safeDur,
        ),
      ],
      selectedClipId: 'clip-1',
    );
  }

  int get totalDurationMs =>
      clips.fold<int>(0, (sum, c) => sum + c.timelineDurationMs);

  VideoClipSegment get selectedClip => clips.firstWhere(
        (c) => c.id == selectedClipId,
        orElse: () => clips.first,
      );

  int get selectedClipIndex {
    final idx = clips.indexWhere((c) => c.id == selectedClipId);
    return idx >= 0 ? idx : 0;
  }

  /// Start offset of `clips[index]` on the composed timeline in milliseconds.
  int clipTimelineStartMs(int index) {
    var acc = 0;
    for (var i = 0; i < index && i < clips.length; i++) {
      acc += clips[i].timelineDurationMs;
    }
    return acc;
  }

  /// Effective playback volume (`0.0 .. 1.0` clamped for `VideoPlayerController`).
  double effectiveVolumeForSelectedClip() {
    if (!audio.originalSoundEnabled) return 0.0;
    final clip = selectedClip;
    if (clip.muted) return 0.0;
    return (audio.masterVolume * clip.volume).clamp(0.0, 1.0);
  }

  /// Pure 4×5 RGBA color matrix combining `Filters`, `Adjust`, and `Beauty`.
  List<double> buildCombinedColorMatrix() {
    final fi = filterIntensity.clamp(0.0, 1.0);
    final b = (adjust.brightness +
            filterPreset.brightness * fi +
            beauty.brighten * 0.14)
        .clamp(-0.6, 0.6);
    final c = (adjust.contrast *
            (1.0 + (filterPreset.contrast - 1.0) * fi) *
            (1.0 - beauty.soften * 0.06))
        .clamp(0.4, 2.2);
    final s = (adjust.saturation * (1.0 + (filterPreset.saturation - 1.0) * fi))
        .clamp(0.0, 2.2);
    final w = (adjust.warmth + filterPreset.warmth * fi + beauty.tone * 0.16)
        .clamp(-0.6, 0.6);

    const lumR = 0.2126;
    const lumG = 0.7152;
    const lumB = 0.0722;
    final invS = 1.0 - s;
    final sr = invS * lumR;
    final sg = invS * lumG;
    final sb = invS * lumB;

    final t = (1.0 - c) * 127.5 + b * 255.0;
    final rBias = w * 34.0;
    final bBias = -w * 34.0;

    return <double>[
      (sr + s) * c, sg * c, sb * c, 0, t + rBias,
      sr * c, (sg + s) * c, sb * c, 0, t,
      sr * c, sg * c, (sb + s) * c, 0, t + bBias,
      0, 0, 0, 1, 0,
    ];
  }

  VideoEditProject copyWith({
    List<VideoClipSegment>? clips,
    String? selectedClipId,
    VideoCanvasSpec? canvas,
    VideoFilterPreset? filterPreset,
    double? filterIntensity,
    VideoAdjustSpec? adjust,
    VideoBeautySpec? beauty,
    VideoAudioSpec? audio,
    int? nextClipSeq,
  }) =>
      VideoEditProject(
        clips: clips ?? this.clips,
        selectedClipId: selectedClipId ?? this.selectedClipId,
        canvas: canvas ?? this.canvas,
        filterPreset: filterPreset ?? this.filterPreset,
        filterIntensity: filterIntensity ?? this.filterIntensity,
        adjust: adjust ?? this.adjust,
        beauty: beauty ?? this.beauty,
        audio: audio ?? this.audio,
        nextClipSeq: nextClipSeq ?? this.nextClipSeq,
      );

  VideoEditProject updateSelectedClip(
    VideoClipSegment Function(VideoClipSegment current) fn,
  ) {
    final targetId = selectedClip.id;
    return copyWith(
      clips: [
        for (final c in clips) c.id == targetId ? fn(c) : c,
      ],
    );
  }

  VideoEditProject trimSelectedClip({
    required int startMs,
    required int endMs,
  }) =>
      updateSelectedClip((c) {
        final safeStart = startMs.clamp(0, c.sourceDurationMs - kMinVideoClipDurationMs);
        final safeEnd = endMs.clamp(
          safeStart + kMinVideoClipDurationMs,
          c.sourceDurationMs,
        );
        return c.copyWith(startMs: safeStart, endMs: safeEnd);
      });

  /// Split the currently selected clip at [timelineMs] (no-op if playhead is outside or too close to edges).
  VideoEditProject splitAtTimelineMs(int timelineMs) {
    final idx = selectedClipIndex;
    final clip = clips[idx];
    final clipStartOnTimeline = clipTimelineStartMs(idx);
    final localTimelineOffset = timelineMs - clipStartOnTimeline;
    final localSourceOffset = (localTimelineOffset * clip.speed).round();
    final splitPoint = clip.startMs + localSourceOffset;
    if (splitPoint <= clip.startMs + kMinVideoClipDurationMs ||
        splitPoint >= clip.endMs - kMinVideoClipDurationMs) {
      return this;
    }

    final left = clip.copyWith(endMs: splitPoint);
    final rightId = 'clip-$nextClipSeq';
    final right = clip.copyWith(
      id: rightId,
      label: '${clip.label} (Part $nextClipSeq)',
      startMs: splitPoint,
    );
    final nextClips = [
      ...clips.take(idx),
      left,
      right,
      ...clips.skip(idx + 1),
    ];
    return copyWith(
      clips: nextClips,
      selectedClipId: rightId,
      nextClipSeq: nextClipSeq + 1,
    );
  }

  /// Delete the selected clip when at least two clips exist.
  VideoEditProject deleteSelectedClip() {
    if (clips.length <= 1) return this;
    final idx = selectedClipIndex;
    final nextClips = [...clips]..removeAt(idx);
    final nextSelected = nextClips[math.min(idx, nextClips.length - 1)].id;
    return copyWith(clips: nextClips, selectedClipId: nextSelected);
  }

  /// Append a new segment referencing the active clip source (`+` button).
  VideoEditProject appendDuplicateClip() {
    final base = selectedClip;
    final newId = 'clip-$nextClipSeq';
    final copy = base.copyWith(
      id: newId,
      label: '${base.label} ($nextClipSeq)',
    );
    return copyWith(
      clips: [...clips, copy],
      selectedClipId: newId,
      nextClipSeq: nextClipSeq + 1,
    );
  }

  Map<String, dynamic> toJson() => {
        'schema': 'nexus-video-edit/v1',
        'non_destructive': true,
        'original_preserved': true,
        'encoder_note':
            'Non-destructive edit recipe (zero GPL FFmpeg transcode bundled).',
        'selected_clip_id': selectedClipId,
        'total_duration_ms': totalDurationMs,
        'clips': [for (final c in clips) c.toJson()],
        'canvas': canvas.toJson(),
        'filter_preset': filterPreset.name,
        'filter_intensity': filterIntensity,
        'adjust': adjust.toJson(),
        'beauty': beauty.toJson(),
        'audio': audio.toJson(),
        'next_clip_seq': nextClipSeq,
      };

  String toPrettyJson() => const JsonEncoder.withIndent('  ').convert(toJson());

  factory VideoEditProject.fromJson(Map<String, dynamic> json) {
    final rawClips = (json['clips'] as List<dynamic>? ?? const [])
        .whereType<Map<String, dynamic>>()
        .map(VideoClipSegment.fromJson)
        .toList(growable: false);
    if (rawClips.isEmpty) {
      throw const FormatException('VideoEditProject requires at least one clip');
    }
    return VideoEditProject(
      clips: rawClips,
      selectedClipId:
          json['selected_clip_id'] as String? ?? rawClips.first.id,
      canvas: json['canvas'] is Map<String, dynamic>
          ? VideoCanvasSpec.fromJson(json['canvas'] as Map<String, dynamic>)
          : const VideoCanvasSpec(),
      filterPreset: VideoFilterPreset.values.firstWhere(
        (p) => p.name == json['filter_preset'],
        orElse: () => VideoFilterPreset.none,
      ),
      filterIntensity: (json['filter_intensity'] as num?)?.toDouble() ?? 1.0,
      adjust: json['adjust'] is Map<String, dynamic>
          ? VideoAdjustSpec.fromJson(json['adjust'] as Map<String, dynamic>)
          : const VideoAdjustSpec(),
      beauty: json['beauty'] is Map<String, dynamic>
          ? VideoBeautySpec.fromJson(json['beauty'] as Map<String, dynamic>)
          : const VideoBeautySpec(),
      audio: json['audio'] is Map<String, dynamic>
          ? VideoAudioSpec.fromJson(json['audio'] as Map<String, dynamic>)
          : const VideoAudioSpec(),
      nextClipSeq: (json['next_clip_seq'] as num?)?.round() ?? rawClips.length + 1,
    );
  }
}

/// Bounded undo/redo stack for immutable [VideoEditProject] snapshots.
class VideoEditHistory {
  VideoEditHistory(this._current, {this.maxDepth = 64});

  final int maxDepth;
  VideoEditProject _current;
  final List<VideoEditProject> _undoStack = [];
  final List<VideoEditProject> _redoStack = [];

  VideoEditProject get current => _current;
  bool get canUndo => _undoStack.isNotEmpty;
  bool get canRedo => _redoStack.isNotEmpty;

  void apply(VideoEditProject next) {
    if (identical(next, _current)) return;
    _undoStack.add(_current);
    if (_undoStack.length > maxDepth) {
      _undoStack.removeAt(0);
    }
    _redoStack.clear();
    _current = next;
  }

  VideoEditProject? undo() {
    if (!canUndo) return null;
    _redoStack.add(_current);
    _current = _undoStack.removeLast();
    return _current;
  }

  VideoEditProject? redo() {
    if (!canRedo) return null;
    _undoStack.add(_current);
    _current = _redoStack.removeLast();
    return _current;
  }
}

/// Format milliseconds as fixed `mm:ss` matching the editor timecode pill.
String formatEditorTimecode(int ms) {
  final totalSecs = (ms / 1000).floor().clamp(0, 86400 * 10);
  final mins = (totalSecs ~/ 60).toString().padLeft(2, '0');
  final secs = (totalSecs % 60).toString().padLeft(2, '0');
  return '$mins:$secs';
}
