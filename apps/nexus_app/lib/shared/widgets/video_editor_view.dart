import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'scaled_thumb_image.dart';
import 'video_edit_recipe.dart';
import 'video_editor_recipe_saver.dart';

/// Non-destructive dark-studio Video Editor matching the NEXUS mobile/desktop
/// screenshot layout (`Trim`, `Audio`, `Canvas`, `Filters`, `Adjust`, `Beauty`,
/// `Speed`, `Split`, `Delete`, `Crop`, `Volume`, filmstrip timeline & live preview).
///
/// Security & licensing invariants (`NFR-LIC-01`):
/// - Preserves original video files untouched (exports `.nexus-video.json` recipe sidecar).
/// - Zero GPL FFmpeg (`libx264`/`libx265`) bundled; live preview uses pure Flutter
///   `ColorFiltered` / `Transform` / `AspectRatio` / `VideoPlayer` widgets.
class VideoEditorView extends StatefulWidget {
  const VideoEditorView({
    super.key,
    required this.sourcePath,
    required this.displayName,
    required this.initialDurationMs,
    this.initialProject,
    this.previewChild,
    this.isPlaying,
    this.playheadMs,
    this.storyboardFramePaths = const [],
    this.onTogglePlay,
    this.onSeek,
    this.onSpeedChanged,
    this.onVolumeChanged,
    this.onSaveRecipe,
  });

  final String sourcePath;
  final String displayName;
  final int initialDurationMs;
  final VideoEditProject? initialProject;
  final Widget? previewChild;
  final bool? isPlaying;
  final int? playheadMs;
  final List<String> storyboardFramePaths;
  final VoidCallback? onTogglePlay;
  final ValueChanged<Duration>? onSeek;
  final ValueChanged<double>? onSpeedChanged;
  final ValueChanged<double>? onVolumeChanged;
  final Future<String> Function(VideoEditProject project)? onSaveRecipe;

  @override
  State<VideoEditorView> createState() => _VideoEditorViewState();
}

class _VideoEditorViewState extends State<VideoEditorView> {
  static const List<double> _speedOptions = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 4.0];
  static const List<int> _canvasColors = [
    0xFF000000,
    0xFF141821,
    0xFF1E293B,
    0xFFFFFFFF,
    0xFF3F1D2B,
    0xFF14312A,
  ];

  late final VideoEditHistory _history;
  VideoEditorTab _activeTab = VideoEditorTab.trim;
  VideoTrimTool? _expandedTrimTool = VideoTrimTool.trim;
  int _localPlayheadMs = 0;
  bool _localPlaying = false;
  bool _saving = false;
  Timer? _playTimer;

  VideoEditProject get _project => _history.current;
  bool get _isPlaying => widget.isPlaying ?? _localPlaying;
  int get _playheadMs {
    final raw = widget.playheadMs ?? _localPlayheadMs;
    return raw.clamp(0, math.max(1, _project.totalDurationMs));
  }

  @override
  void initState() {
    super.initState();
    final initial = widget.initialProject ??
        VideoEditProject.initial(
          sourcePath: widget.sourcePath,
          displayName: widget.displayName,
          durationMs: widget.initialDurationMs,
        );
    _history = VideoEditHistory(initial);
  }

  @override
  void dispose() {
    _playTimer?.cancel();
    super.dispose();
  }

  void _commit(VideoEditProject next, {bool syncPlayback = false}) {
    setState(() {
      _history.apply(next);
      _localPlayheadMs = _localPlayheadMs.clamp(0, math.max(1, next.totalDurationMs));
    });
    if (syncPlayback) {
      widget.onSpeedChanged?.call(next.selectedClip.speed);
      widget.onVolumeChanged?.call(next.effectiveVolumeForSelectedClip());
    }
  }

  void _undo() {
    if (!_history.canUndo) return;
    setState(() {
      _history.undo();
      _localPlayheadMs = _localPlayheadMs.clamp(0, math.max(1, _project.totalDurationMs));
    });
    widget.onSpeedChanged?.call(_project.selectedClip.speed);
    widget.onVolumeChanged?.call(_project.effectiveVolumeForSelectedClip());
  }

  void _redo() {
    if (!_history.canRedo) return;
    setState(() {
      _history.redo();
      _localPlayheadMs = _localPlayheadMs.clamp(0, math.max(1, _project.totalDurationMs));
    });
    widget.onSpeedChanged?.call(_project.selectedClip.speed);
    widget.onVolumeChanged?.call(_project.effectiveVolumeForSelectedClip());
  }

  void _seekTo(int ms) {
    final maxMs = math.max(1, _project.totalDurationMs);
    final clamped = ms < 0 ? 0 : (ms > maxMs ? maxMs : ms);
    setState(() => _localPlayheadMs = clamped);
    widget.onSeek?.call(Duration(milliseconds: clamped));
  }

  void _togglePlayPause() {
    if (widget.onTogglePlay != null) {
      widget.onTogglePlay!();
      return;
    }
    if (_localPlaying) {
      _playTimer?.cancel();
      setState(() => _localPlaying = false);
      return;
    }
    setState(() => _localPlaying = true);
    _playTimer?.cancel();
    _playTimer = Timer.periodic(const Duration(milliseconds: 100), (_) {
      if (!mounted) return;
      final step = (100 * _project.selectedClip.speed).round();
      final next = _localPlayheadMs + step;
      if (next >= _project.totalDurationMs) {
        _playTimer?.cancel();
        setState(() {
          _localPlayheadMs = 0;
          _localPlaying = false;
        });
      } else {
        setState(() => _localPlayheadMs = next);
      }
    });
  }

  Future<void> _saveRecipe() async {
    if (_saving) return;
    setState(() => _saving = true);
    try {
      final path = widget.onSaveRecipe != null
          ? await widget.onSaveRecipe!(_project)
          : await saveVideoEditRecipeFile(
              sourcePath: widget.sourcePath,
              jsonPayload: _project.toPrettyJson(),
            );
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text('Saved non-destructive recipe: $path'),
          behavior: SnackBarBehavior.floating,
        ),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text('Save failed: $e'),
          behavior: SnackBarBehavior.floating,
        ),
      );
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  void _handleSplit() {
    final beforeCount = _project.clips.length;
    final next = _project.splitAtTimelineMs(_playheadMs);
    if (next.clips.length == beforeCount) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Move playhead inside the selected clip (away from edges) to split.'),
          behavior: SnackBarBehavior.floating,
          duration: Duration(seconds: 2),
        ),
      );
      return;
    }
    _commit(next);
  }

  void _handleDelete() {
    if (_project.clips.length <= 1) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Cannot delete the last remaining clip.'),
          behavior: SnackBarBehavior.floating,
          duration: Duration(seconds: 2),
        ),
      );
      return;
    }
    _commit(_project.deleteSelectedClip(), syncPlayback: true);
  }

  void _handleTrimToolTap(VideoTrimTool tool) {
    switch (tool) {
      case VideoTrimTool.split:
        _handleSplit();
      case VideoTrimTool.delete:
        _handleDelete();
      case VideoTrimTool.trim:
      case VideoTrimTool.speed:
      case VideoTrimTool.crop:
      case VideoTrimTool.volume:
        setState(() {
          _expandedTrimTool = _expandedTrimTool == tool ? null : tool;
        });
    }
  }

  Future<void> _showInfoDialog() async {
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Non-Destructive Video Edit'),
        content: const Text(
          'Your original video is never moved or overwritten.\n\n'
          'Saving writes a portable .nexus-video.json edit recipe capturing '
          'trim, split, speed, crop, canvas, filters, adjust, beauty, and audio '
          'mix settings. Zero GPL FFmpeg encoders are bundled.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Close'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      key: const ValueKey('video-editor-scaffold'),
      backgroundColor: Colors.black,
      body: SafeArea(
        child: Column(
          children: [
            _buildTopBar(context),
            Expanded(child: _buildPreviewStage(context)),
            _buildTransportRow(context),
            const SizedBox(height: 6),
            _buildTimelineSection(context),
            const SizedBox(height: 8),
            _buildContextPanel(context),
            _buildBottomTabs(context),
          ],
        ),
      ),
    );
  }

  Widget _buildTopBar(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(14, 10, 14, 6),
      child: Row(
        children: [
          _CircleIconButton(
            key: const ValueKey('video-editor-close'),
            icon: Icons.close,
            tooltip: 'Close editor',
            onPressed: () => Navigator.of(context).maybePop(),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Text(
              widget.displayName,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(
                color: Colors.white70,
                fontSize: 13,
                fontWeight: FontWeight.w500,
              ),
            ),
          ),
          PopupMenuButton<String>(
            key: const ValueKey('video-editor-more'),
            tooltip: 'More options',
            color: const Color(0xFF1F222A),
            icon: Container(
              width: 38,
              height: 38,
              decoration: const BoxDecoration(
                color: Color(0xFF2B2E36),
                shape: BoxShape.circle,
              ),
              child: const Icon(Icons.more_vert, color: Colors.white, size: 20),
            ),
            onSelected: (action) async {
              if (action == 'reset') {
                _commit(
                  VideoEditProject.initial(
                    sourcePath: widget.sourcePath,
                    displayName: widget.displayName,
                    durationMs: widget.initialDurationMs,
                  ),
                  syncPlayback: true,
                );
              } else if (action == 'copy') {
                await Clipboard.setData(
                  ClipboardData(text: _project.toPrettyJson()),
                );
                if (context.mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(
                      content: Text('Copied edit recipe JSON to clipboard.'),
                      behavior: SnackBarBehavior.floating,
                    ),
                  );
                }
              } else if (action == 'info') {
                await _showInfoDialog();
              }
            },
            itemBuilder: (_) => const [
              PopupMenuItem(
                value: 'reset',
                child: Text('Reset all edits', style: TextStyle(color: Colors.white)),
              ),
              PopupMenuItem(
                value: 'copy',
                child: Text('Copy recipe JSON', style: TextStyle(color: Colors.white)),
              ),
              PopupMenuItem(
                value: 'info',
                child: Text('About non-destructive save', style: TextStyle(color: Colors.white)),
              ),
            ],
          ),
          const SizedBox(width: 6),
          _CircleIconButton(
            key: const ValueKey('video-editor-save'),
            icon: _saving ? Icons.hourglass_top : Icons.save_outlined,
            tooltip: 'Save edit recipe (.nexus-video.json)',
            backgroundColor: const Color(0xFF6B6E8E),
            onPressed: _saving ? null : _saveRecipe,
          ),
        ],
      ),
    );
  }

  Widget _buildPreviewStage(BuildContext context) {
    final clip = _project.selectedClip;
    final matrix = _project.buildCombinedColorMatrix();
    final ratio = _project.canvas.aspect.ratio ?? clip.cropPreset.ratio ?? (16 / 9);
    final vignette = _project.adjust.vignette.clamp(0.0, 1.0);
    final glow = _project.beauty.glow.clamp(0.0, 1.0);
    final coverPath = widget.storyboardFramePaths.isNotEmpty
        ? widget.storyboardFramePaths.first
        : null;

    Widget content = widget.previewChild ??
        (coverPath != null
            ? buildScaledThumbImage(
                path: coverPath,
                cacheWidth: 960,
                fallback: _fallbackStage(),
              )
            : _fallbackStage());

    content = RotatedBox(
      quarterTurns: clip.rotationQuarterTurns % 4,
      child: _project.canvas.coverFill
          ? FittedBox(fit: BoxFit.cover, clipBehavior: Clip.hardEdge, child: content)
          : content,
    );

    if (clip.cropPreset.ratio != null) {
      content = AspectRatio(
        aspectRatio: clip.cropPreset.ratio!,
        child: ClipRect(child: content),
      );
    }

    content = ColorFiltered(
      colorFilter: ColorFilter.matrix(matrix),
      child: content,
    );

    return Center(
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
        child: AspectRatio(
          aspectRatio: ratio,
          child: Container(
            key: const ValueKey('video-editor-canvas'),
            decoration: BoxDecoration(
              color: Color(_project.canvas.backgroundArgb),
            ),
            clipBehavior: Clip.hardEdge,
            child: Stack(
              fit: StackFit.expand,
              children: [
                Center(child: content),
                if (glow > 0.01)
                  IgnorePointer(
                    child: DecoratedBox(
                      decoration: BoxDecoration(
                        gradient: RadialGradient(
                          radius: 0.9,
                          colors: [
                            Colors.white.withValues(alpha: glow * 0.22),
                            Colors.transparent,
                          ],
                        ),
                      ),
                    ),
                  ),
                if (vignette > 0.01)
                  IgnorePointer(
                    child: DecoratedBox(
                      decoration: BoxDecoration(
                        gradient: RadialGradient(
                          radius: 0.95,
                          colors: [
                            Colors.transparent,
                            Colors.black.withValues(alpha: vignette * 0.72),
                          ],
                        ),
                      ),
                    ),
                  ),
                if (_project.filterPreset != VideoFilterPreset.none)
                  Positioned(
                    top: 8,
                    left: 8,
                    child: _TinyBadge(label: _project.filterPreset.label),
                  ),
                if ((clip.speed - 1.0).abs() > 0.01)
                  Positioned(
                    top: 8,
                    right: 8,
                    child: _TinyBadge(label: '${clip.speed}×'),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _fallbackStage() {
    return Container(
      color: const Color(0xFF141820),
      alignment: Alignment.center,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const Icon(Icons.movie_creation_outlined, color: Colors.white54, size: 42),
          const SizedBox(height: 6),
          Text(
            widget.displayName,
            style: const TextStyle(color: Colors.white54, fontSize: 12),
            overflow: TextOverflow.ellipsis,
          ),
        ],
      ),
    );
  }

  Widget _buildTransportRow(BuildContext context) {
    final total = _project.totalDurationMs;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      child: Row(
        children: [
          IconButton(
            key: const ValueKey('video-editor-undo'),
            tooltip: 'Undo',
            visualDensity: VisualDensity.compact,
            constraints: const BoxConstraints.tightFor(width: 36, height: 36),
            padding: EdgeInsets.zero,
            onPressed: _history.canUndo ? _undo : null,
            icon: Icon(
              Icons.undo,
              color: _history.canUndo ? Colors.white : Colors.white24,
              size: 20,
            ),
          ),
          IconButton(
            key: const ValueKey('video-editor-redo'),
            tooltip: 'Redo',
            visualDensity: VisualDensity.compact,
            constraints: const BoxConstraints.tightFor(width: 36, height: 36),
            padding: EdgeInsets.zero,
            onPressed: _history.canRedo ? _redo : null,
            icon: Icon(
              Icons.redo,
              color: _history.canRedo ? Colors.white : Colors.white24,
              size: 20,
            ),
          ),
          const Spacer(),
          InkWell(
            key: const ValueKey('video-editor-play-pill'),
            onTap: _togglePlayPause,
            borderRadius: BorderRadius.circular(20),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
              decoration: BoxDecoration(
                color: const Color(0xFF1F222A),
                borderRadius: BorderRadius.circular(20),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    _isPlaying ? Icons.pause : Icons.play_arrow,
                    color: Colors.white,
                    size: 18,
                  ),
                  const SizedBox(width: 5),
                  Text(
                    '${formatEditorTimecode(_playheadMs)}/${formatEditorTimecode(total)}',
                    style: const TextStyle(
                      color: Colors.white,
                      fontSize: 12,
                      fontFeatures: [FontFeature.tabularFigures()],
                    ),
                  ),
                ],
              ),
            ),
          ),
          const Spacer(),
          IconButton(
            key: const ValueKey('video-editor-quick-split'),
            tooltip: 'Split clip at playhead',
            visualDensity: VisualDensity.compact,
            constraints: const BoxConstraints.tightFor(width: 36, height: 36),
            padding: EdgeInsets.zero,
            onPressed: _handleSplit,
            icon: const Icon(Icons.content_cut, color: Colors.white70, size: 19),
          ),
          IconButton(
            key: const ValueKey('video-editor-quick-canvas'),
            tooltip: 'Canvas ratio',
            visualDensity: VisualDensity.compact,
            constraints: const BoxConstraints.tightFor(width: 36, height: 36),
            padding: EdgeInsets.zero,
            onPressed: () => setState(() => _activeTab = VideoEditorTab.canvas),
            icon: const Icon(Icons.aspect_ratio, color: Colors.white70, size: 19),
          ),
        ],
      ),
    );
  }

  Widget _buildTimelineSection(BuildContext context) {
    final totalMs = math.max(1000, _project.totalDurationMs);
    final tickCount = math.min(60, math.max(4, (totalMs / 1000).ceil()));
    final coverPath = widget.storyboardFramePaths.isNotEmpty
        ? widget.storyboardFramePaths.first
        : null;

    return SizedBox(
      height: 82,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          // Pinned Original Sound toggle matching screenshot
          InkWell(
            key: const ValueKey('video-editor-original-sound'),
            onTap: () => _commit(
              _project.copyWith(
                audio: _project.audio.copyWith(
                  originalSoundEnabled: !_project.audio.originalSoundEnabled,
                ),
              ),
              syncPlayback: true,
            ),
            child: Container(
              width: 82,
              padding: const EdgeInsets.only(bottom: 10, left: 8, right: 4),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    _project.audio.originalSoundEnabled
                        ? Icons.volume_up_outlined
                        : Icons.volume_off_outlined,
                    color: _project.audio.originalSoundEnabled
                        ? Colors.white
                        : Colors.white38,
                    size: 20,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    _project.audio.originalSoundEnabled
                        ? 'Original sound'
                        : 'Muted',
                    textAlign: TextAlign.center,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: Colors.white70, fontSize: 10.5),
                  ),
                ],
              ),
            ),
          ),
          // Cover thumbnail badge
          Container(
            width: 48,
            height: 48,
            margin: const EdgeInsets.only(right: 6, bottom: 6),
            decoration: BoxDecoration(
              color: const Color(0xFF1F222A),
              borderRadius: BorderRadius.circular(6),
            ),
            clipBehavior: Clip.hardEdge,
            child: Stack(
              fit: StackFit.expand,
              children: [
                if (coverPath != null)
                  buildScaledThumbImage(
                    path: coverPath,
                    cacheWidth: 120,
                    fallback: const ColoredBox(color: Color(0xFF2B2E36)),
                  ),
                Container(
                  color: Colors.black38,
                  alignment: Alignment.center,
                  child: const Icon(
                    Icons.photo_size_select_actual_outlined,
                    color: Colors.white,
                    size: 18,
                  ),
                ),
              ],
            ),
          ),
          // Scrollable time ruler + clips + add-clip button
          Expanded(
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  // Timecode ruler
                  Row(
                    children: [
                      for (var s = 0; s < tickCount; s++)
                        SizedBox(
                          width: 68,
                          child: Text(
                            formatEditorTimecode(s * 1000),
                            style: const TextStyle(
                              color: Colors.white38,
                              fontSize: 9.5,
                              fontFeatures: [FontFeature.tabularFigures()],
                            ),
                          ),
                        ),
                    ],
                  ),
                  const SizedBox(height: 6),
                  // Filmstrip clips row
                  SizedBox(
                    height: 50,
                    child: Row(
                      children: [
                        for (var i = 0; i < _project.clips.length; i++)
                          _buildClipBlock(i),
                        const SizedBox(width: 16),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
          // Pinned + Add Clip button always reachable without horizontal scroll
          Padding(
            padding: const EdgeInsets.only(left: 6, right: 10, bottom: 13),
            child: InkWell(
              key: const ValueKey('video-editor-add-clip'),
              onTap: () => _commit(_project.appendDuplicateClip()),
              borderRadius: BorderRadius.circular(18),
              child: Container(
                width: 34,
                height: 34,
                decoration: const BoxDecoration(
                  color: Colors.white,
                  shape: BoxShape.circle,
                ),
                child: const Icon(Icons.add, color: Colors.black, size: 22),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildClipBlock(int index) {
    final clip = _project.clips[index];
    final selected = clip.id == _project.selectedClipId;
    final clipStart = _project.clipTimelineStartMs(index);
    final width = (clip.timelineDurationMs / 1000 * 68).clamp(86.0, 420.0);
    final frameCount = math.max(1, (width / 54).ceil());
    final playheadInClip =
        _playheadMs >= clipStart && _playheadMs <= clipStart + clip.timelineDurationMs;
    final playheadRatio = clip.timelineDurationMs > 0
        ? ((_playheadMs - clipStart) / clip.timelineDurationMs).clamp(0.0, 1.0)
        : 0.0;

    return GestureDetector(
      key: ValueKey('video-editor-clip-$index'),
      onTapDown: (details) {
        final tapFrac = (details.localPosition.dx / width).clamp(0.0, 1.0);
        final targetMs = clipStart + (tapFrac * clip.timelineDurationMs).round();
        setState(() => _history.apply(_project.copyWith(selectedClipId: clip.id)));
        _seekTo(targetMs);
        widget.onSpeedChanged?.call(clip.speed);
        widget.onVolumeChanged?.call(_project.effectiveVolumeForSelectedClip());
      },
      child: Container(
        width: width,
        margin: const EdgeInsets.only(right: 4),
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(6),
          border: Border.all(
            color: selected ? const Color(0xFFD6C8FF) : Colors.white24,
            width: selected ? 2.0 : 1.0,
          ),
          color: const Color(0xFF1F222A),
        ),
        clipBehavior: Clip.hardEdge,
        child: Stack(
          fit: StackFit.expand,
          children: [
            Row(
              children: [
                for (var f = 0; f < frameCount; f++)
                  Expanded(
                    child: widget.storyboardFramePaths.isNotEmpty
                        ? buildScaledThumbImage(
                            path: widget.storyboardFramePaths[
                                f % widget.storyboardFramePaths.length],
                            cacheWidth: 160,
                            fallback: _stripPlaceholder(f),
                          )
                        : _stripPlaceholder(f),
                  ),
              ],
            ),
            Positioned(
              left: 6,
              bottom: 4,
              child: DecoratedBox(
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.65),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                  child: Text(
                    formatEditorTimecode(clip.timelineDurationMs),
                    style: const TextStyle(color: Colors.white, fontSize: 10),
                  ),
                ),
              ),
            ),
            if (playheadInClip)
              Positioned(
                left: (width - 2) * playheadRatio,
                top: 0,
                bottom: 0,
                child: Container(width: 2.5, color: Colors.white),
              ),
          ],
        ),
      ),
    );
  }

  Widget _stripPlaceholder(int i) => ColoredBox(
        color: i.isEven ? const Color(0xFF283040) : const Color(0xFF1E2532),
        child: const Center(
          child: Icon(Icons.movie_outlined, color: Colors.white24, size: 16),
        ),
      );

  Widget _buildContextPanel(BuildContext context) {
    return switch (_activeTab) {
      VideoEditorTab.trim => _buildTrimTabPanel(),
      VideoEditorTab.audio => _buildAudioTabPanel(),
      VideoEditorTab.canvas => _buildCanvasTabPanel(),
      VideoEditorTab.filters => _buildFiltersTabPanel(),
      VideoEditorTab.adjust => _buildAdjustTabPanel(),
      VideoEditorTab.beauty => _buildBeautyTabPanel(),
    };
  }

  Widget _buildTrimTabPanel() {
    final clip = _project.selectedClip;
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        if (_expandedTrimTool != null)
          Container(
            margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
            decoration: BoxDecoration(
              color: const Color(0xFF171A21),
              borderRadius: BorderRadius.circular(12),
            ),
            child: switch (_expandedTrimTool!) {
              VideoTrimTool.trim => Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          'In ${formatEditorTimecode(clip.startMs)}',
                          style: const TextStyle(color: Colors.white70, fontSize: 11.5),
                        ),
                        Text(
                          'Clip ${formatEditorTimecode(clip.sourceSpanMs)}',
                          style: const TextStyle(color: Colors.white, fontSize: 11.5),
                        ),
                        Text(
                          'Out ${formatEditorTimecode(clip.endMs)}',
                          style: const TextStyle(color: Colors.white70, fontSize: 11.5),
                        ),
                      ],
                    ),
                    RangeSlider(
                      key: const ValueKey('video-trim-range-slider'),
                      min: 0,
                      max: math.max(kMinVideoClipDurationMs, clip.sourceDurationMs)
                          .toDouble(),
                      values: RangeValues(
                        clip.startMs.toDouble(),
                        clip.endMs
                            .clamp(clip.startMs + kMinVideoClipDurationMs,
                                math.max(kMinVideoClipDurationMs, clip.sourceDurationMs))
                            .toDouble(),
                      ),
                      onChanged: (rv) {
                        _commit(
                          _project.trimSelectedClip(
                            startMs: rv.start.round(),
                            endMs: rv.end.round(),
                          ),
                        );
                      },
                    ),
                  ],
                ),
              VideoTrimTool.speed => SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child: Row(
                    children: [
                      for (final sp in _speedOptions)
                        Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: ChoiceChip(
                            key: ValueKey('video-speed-$sp'),
                            label: Text('$sp×'),
                            selected: (clip.speed - sp).abs() < 0.01,
                            onSelected: (_) => _commit(
                              _project.updateSelectedClip((c) => c.copyWith(speed: sp)),
                              syncPlayback: true,
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
              VideoTrimTool.crop => SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child: Row(
                    children: [
                      ActionChip(
                        key: const ValueKey('video-crop-rotate'),
                        avatar: const Icon(Icons.rotate_right, size: 16),
                        label: const Text('Rotate 90°'),
                        onPressed: () => _commit(
                          _project.updateSelectedClip(
                            (c) => c.copyWith(
                              rotationQuarterTurns: (c.rotationQuarterTurns + 1) % 4,
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(width: 6),
                      for (final preset in VideoAspectPreset.values)
                        Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: ChoiceChip(
                            key: ValueKey('video-crop-${preset.name}'),
                            label: Text(preset.label),
                            selected: clip.cropPreset == preset,
                            onSelected: (_) => _commit(
                              _project.updateSelectedClip(
                                (c) => c.copyWith(cropPreset: preset),
                              ),
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
              VideoTrimTool.volume => Row(
                  children: [
                    IconButton(
                      icon: Icon(
                        clip.muted ? Icons.volume_off : Icons.volume_up,
                        color: Colors.white,
                        size: 18,
                      ),
                      onPressed: () => _commit(
                        _project.updateSelectedClip((c) => c.copyWith(muted: !c.muted)),
                        syncPlayback: true,
                      ),
                    ),
                    Expanded(
                      child: Slider(
                        key: const ValueKey('video-clip-volume-slider'),
                        min: 0.0,
                        max: 2.0,
                        value: clip.volume.clamp(0.0, 2.0),
                        onChanged: (v) => _commit(
                          _project.updateSelectedClip(
                            (c) => c.copyWith(volume: v, muted: v <= 0.01),
                          ),
                          syncPlayback: true,
                        ),
                      ),
                    ),
                    Text(
                      '${(clip.volume * 100).round()}%',
                      style: const TextStyle(color: Colors.white70, fontSize: 11.5),
                    ),
                  ],
                ),
              _ => const SizedBox.shrink(),
            },
          ),
        SizedBox(
          height: 70,
          child: SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 10),
            child: Row(
              children: [
                _ActionTile(
                  key: const ValueKey('trim-tool-trim'),
                  icon: Icons.compare_arrows,
                  label: 'Trim',
                  active: _expandedTrimTool == VideoTrimTool.trim,
                  onTap: () => _handleTrimToolTap(VideoTrimTool.trim),
                ),
                _ActionTile(
                  key: const ValueKey('trim-tool-speed'),
                  icon: Icons.speed,
                  label: 'Speed',
                  active: _expandedTrimTool == VideoTrimTool.speed,
                  onTap: () => _handleTrimToolTap(VideoTrimTool.speed),
                ),
                _ActionTile(
                  key: const ValueKey('trim-tool-split'),
                  icon: Icons.vertical_align_center,
                  label: 'Split',
                  onTap: () => _handleTrimToolTap(VideoTrimTool.split),
                ),
                _ActionTile(
                  key: const ValueKey('trim-tool-delete'),
                  icon: Icons.delete_outline,
                  label: 'Delete',
                  onTap: () => _handleTrimToolTap(VideoTrimTool.delete),
                ),
                _ActionTile(
                  key: const ValueKey('trim-tool-crop'),
                  icon: Icons.crop_rotate,
                  label: 'Crop',
                  active: _expandedTrimTool == VideoTrimTool.crop,
                  onTap: () => _handleTrimToolTap(VideoTrimTool.crop),
                ),
                _ActionTile(
                  key: const ValueKey('trim-tool-volume'),
                  icon: Icons.volume_up_outlined,
                  label: 'Volume',
                  active: _expandedTrimTool == VideoTrimTool.volume,
                  onTap: () => _handleTrimToolTap(VideoTrimTool.volume),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildAudioTabPanel() {
    final audio = _project.audio;
    return Container(
      margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
      decoration: BoxDecoration(
        color: const Color(0xFF171A21),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Row(
            children: [
              const Icon(Icons.music_note_outlined, color: Colors.white70, size: 18),
              const SizedBox(width: 8),
              const Expanded(
                child: Text(
                  'Original Sound',
                  style: TextStyle(color: Colors.white, fontSize: 13),
                ),
              ),
              Switch(
                key: const ValueKey('video-audio-original-switch'),
                value: audio.originalSoundEnabled,
                onChanged: (v) => _commit(
                  _project.copyWith(
                    audio: audio.copyWith(originalSoundEnabled: v),
                  ),
                  syncPlayback: true,
                ),
              ),
            ],
          ),
          _LabeledSlider(
            label: 'Master',
            value: audio.masterVolume,
            min: 0.0,
            max: 2.0,
            display: '${(audio.masterVolume * 100).round()}%',
            onChanged: (v) => _commit(
              _project.copyWith(audio: audio.copyWith(masterVolume: v)),
              syncPlayback: true,
            ),
          ),
          _LabeledSlider(
            label: 'Fade In',
            value: audio.fadeInMs.toDouble(),
            min: 0,
            max: 5000,
            display: '${(audio.fadeInMs / 1000).toStringAsFixed(1)}s',
            onChanged: (v) => _commit(
              _project.copyWith(audio: audio.copyWith(fadeInMs: v.round())),
            ),
          ),
          _LabeledSlider(
            label: 'Fade Out',
            value: audio.fadeOutMs.toDouble(),
            min: 0,
            max: 5000,
            display: '${(audio.fadeOutMs / 1000).toStringAsFixed(1)}s',
            onChanged: (v) => _commit(
              _project.copyWith(audio: audio.copyWith(fadeOutMs: v.round())),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildCanvasTabPanel() {
    final canvas = _project.canvas;
    return Container(
      margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      decoration: BoxDecoration(
        color: const Color(0xFF171A21),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: [
                for (final preset in VideoAspectPreset.values)
                  Padding(
                    padding: const EdgeInsets.only(right: 6),
                    child: ChoiceChip(
                      key: ValueKey('video-canvas-${preset.name}'),
                      label: Text(preset.label),
                      selected: canvas.aspect == preset,
                      onSelected: (_) => _commit(
                        _project.copyWith(canvas: canvas.copyWith(aspect: preset)),
                      ),
                    ),
                  ),
                FilterChip(
                  label: Text(canvas.coverFill ? 'Fill' : 'Fit'),
                  selected: canvas.coverFill,
                  onSelected: (v) => _commit(
                    _project.copyWith(canvas: canvas.copyWith(coverFill: v)),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              const Text('Background:', style: TextStyle(color: Colors.white70, fontSize: 12)),
              const SizedBox(width: 8),
              for (final argb in _canvasColors)
                GestureDetector(
                  onTap: () => _commit(
                    _project.copyWith(canvas: canvas.copyWith(backgroundArgb: argb)),
                  ),
                  child: Container(
                    width: 24,
                    height: 24,
                    margin: const EdgeInsets.only(right: 8),
                    decoration: BoxDecoration(
                      color: Color(argb),
                      shape: BoxShape.circle,
                      border: Border.all(
                        color: canvas.backgroundArgb == argb
                            ? const Color(0xFFC2B5FF)
                            : Colors.white30,
                        width: canvas.backgroundArgb == argb ? 2.5 : 1,
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildFiltersTabPanel() {
    return Container(
      margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
      decoration: BoxDecoration(
        color: const Color(0xFF171A21),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: [
                for (final preset in VideoFilterPreset.values)
                  Padding(
                    padding: const EdgeInsets.only(right: 6),
                    child: ChoiceChip(
                      key: ValueKey('video-filter-${preset.name}'),
                      label: Text(preset.label),
                      selected: _project.filterPreset == preset,
                      onSelected: (_) => _commit(
                        _project.copyWith(filterPreset: preset),
                      ),
                    ),
                  ),
              ],
            ),
          ),
          if (_project.filterPreset != VideoFilterPreset.none)
            _LabeledSlider(
              label: 'Intensity',
              value: _project.filterIntensity,
              min: 0.0,
              max: 1.0,
              display: '${(_project.filterIntensity * 100).round()}%',
              onChanged: (v) => _commit(
                _project.copyWith(filterIntensity: v),
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildAdjustTabPanel() {
    final adj = _project.adjust;
    return Container(
      margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      decoration: BoxDecoration(
        color: const Color(0xFF171A21),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          _LabeledSlider(
            label: 'Bright',
            value: adj.brightness,
            min: -0.5,
            max: 0.5,
            display: adj.brightness.toStringAsFixed(2),
            onChanged: (v) => _commit(
              _project.copyWith(adjust: adj.copyWith(brightness: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Contrast',
            value: adj.contrast,
            min: 0.5,
            max: 2.0,
            display: adj.contrast.toStringAsFixed(2),
            onChanged: (v) => _commit(
              _project.copyWith(adjust: adj.copyWith(contrast: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Saturate',
            value: adj.saturation,
            min: 0.0,
            max: 2.0,
            display: adj.saturation.toStringAsFixed(2),
            onChanged: (v) => _commit(
              _project.copyWith(adjust: adj.copyWith(saturation: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Warmth',
            value: adj.warmth,
            min: -0.5,
            max: 0.5,
            display: adj.warmth.toStringAsFixed(2),
            onChanged: (v) => _commit(
              _project.copyWith(adjust: adj.copyWith(warmth: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Vignette',
            value: adj.vignette,
            min: 0.0,
            max: 1.0,
            display: '${(adj.vignette * 100).round()}%',
            onChanged: (v) => _commit(
              _project.copyWith(adjust: adj.copyWith(vignette: v)),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBeautyTabPanel() {
    final b = _project.beauty;
    return Container(
      margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      decoration: BoxDecoration(
        color: const Color(0xFF171A21),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          _LabeledSlider(
            label: 'Glow',
            value: b.glow,
            min: 0.0,
            max: 1.0,
            display: '${(b.glow * 100).round()}%',
            onChanged: (v) => _commit(
              _project.copyWith(beauty: b.copyWith(glow: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Soften',
            value: b.soften,
            min: 0.0,
            max: 1.0,
            display: '${(b.soften * 100).round()}%',
            onChanged: (v) => _commit(
              _project.copyWith(beauty: b.copyWith(soften: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Brighten',
            value: b.brighten,
            min: 0.0,
            max: 1.0,
            display: '${(b.brighten * 100).round()}%',
            onChanged: (v) => _commit(
              _project.copyWith(beauty: b.copyWith(brighten: v)),
            ),
          ),
          _LabeledSlider(
            label: 'Tone',
            value: b.tone,
            min: 0.0,
            max: 1.0,
            display: '${(b.tone * 100).round()}%',
            onChanged: (v) => _commit(
              _project.copyWith(beauty: b.copyWith(tone: v)),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBottomTabs(BuildContext context) {
    const items = <(VideoEditorTab, IconData)>[
      (VideoEditorTab.trim, Icons.content_cut),
      (VideoEditorTab.audio, Icons.music_note_outlined),
      (VideoEditorTab.canvas, Icons.aspect_ratio),
      (VideoEditorTab.filters, Icons.blur_circular_outlined),
      (VideoEditorTab.adjust, Icons.tune),
      (VideoEditorTab.beauty, Icons.face_retouching_natural),
    ];
    return Container(
      padding: const EdgeInsets.only(top: 6, bottom: 8),
      color: Colors.black,
      child: Row(
        children: [
          for (final (tab, icon) in items)
            Expanded(
              child: InkWell(
                key: ValueKey('video-tab-${tab.name}'),
                onTap: () => setState(() => _activeTab = tab),
                child: Padding(
                  padding: const EdgeInsets.symmetric(vertical: 4),
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(
                        icon,
                        size: 21,
                        color: _activeTab == tab
                            ? const Color(0xFFC2B5FF)
                            : Colors.white60,
                      ),
                      const SizedBox(height: 3),
                      Text(
                        tab.label,
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: _activeTab == tab
                              ? FontWeight.w600
                              : FontWeight.w400,
                          color: _activeTab == tab
                              ? const Color(0xFFC2B5FF)
                              : Colors.white60,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class _CircleIconButton extends StatelessWidget {
  const _CircleIconButton({
    super.key,
    required this.icon,
    required this.tooltip,
    required this.onPressed,
    this.backgroundColor = const Color(0xFF2B2E36),
  });

  final IconData icon;
  final String tooltip;
  final VoidCallback? onPressed;
  final Color backgroundColor;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: tooltip,
      child: Material(
        color: backgroundColor,
        shape: const CircleBorder(),
        child: InkWell(
          customBorder: const CircleBorder(),
          onTap: onPressed,
          child: SizedBox(
            width: 38,
            height: 38,
            child: Icon(icon, color: Colors.white, size: 20),
          ),
        ),
      ),
    );
  }
}

class _ActionTile extends StatelessWidget {
  const _ActionTile({
    super.key,
    required this.icon,
    required this.label,
    required this.onTap,
    this.active = false,
  });

  final IconData icon;
  final String label;
  final VoidCallback onTap;
  final bool active;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(right: 8),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(12),
        child: Container(
          width: 72,
          decoration: BoxDecoration(
            color: active ? const Color(0xFF2E2A42) : const Color(0xFF1F222A),
            borderRadius: BorderRadius.circular(12),
            border: active
                ? Border.all(color: const Color(0xFFC2B5FF), width: 1.2)
                : null,
          ),
          padding: const EdgeInsets.symmetric(vertical: 10),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                icon,
                color: active ? const Color(0xFFC2B5FF) : Colors.white,
                size: 20,
              ),
              const SizedBox(height: 5),
              Text(
                label,
                style: TextStyle(
                  color: active ? const Color(0xFFC2B5FF) : Colors.white,
                  fontSize: 11.5,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _LabeledSlider extends StatelessWidget {
  const _LabeledSlider({
    required this.label,
    required this.value,
    required this.min,
    required this.max,
    required this.display,
    required this.onChanged,
  });

  final String label;
  final double value;
  final double min;
  final double max;
  final String display;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: 28,
      child: Row(
        children: [
          SizedBox(
            width: 56,
            child: Text(
              label,
              style: const TextStyle(color: Colors.white70, fontSize: 11.5),
            ),
          ),
          Expanded(
            child: Slider(
              min: min,
              max: max,
              value: value.clamp(min, max),
              onChanged: onChanged,
            ),
          ),
          SizedBox(
            width: 44,
            child: Text(
              display,
              textAlign: TextAlign.right,
              style: const TextStyle(color: Colors.white70, fontSize: 11),
            ),
          ),
        ],
      ),
    );
  }
}

class _TinyBadge extends StatelessWidget {
  const _TinyBadge({required this.label});
  final String label;

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: Colors.black.withValues(alpha: 0.65),
        borderRadius: BorderRadius.circular(6),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        child: Text(
          label,
          style: const TextStyle(
            color: Colors.white,
            fontSize: 10.5,
            fontWeight: FontWeight.w600,
          ),
        ),
      ),
    );
  }
}
