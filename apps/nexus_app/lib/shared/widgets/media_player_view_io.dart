import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:video_player/video_player.dart';
import 'video_editor_view.dart';
import 'video_storyboard_bridge.dart';
import 'video_storyboard_strip.dart';

/// Pro in-app audio/video player backed by native OS media APIs
/// (Windows Media Foundation via `video_player_win`, AVPlayer on Apple, ExoPlayer on Android).
/// Zero GPL codecs bundled (`NFR-LIC-01`).
///
/// Features: click-to-toggle play/pause, -10s/+10s skip, restart, playback speed
/// (`0.5×`–`2.0×`), loop/repeat, volume slider + mute, remaining-time toggle,
/// auto-restart when hitting end, and keyboard shortcuts (`Space`, `←`, `→`, `M`).
class MediaPlayerView extends StatefulWidget {
  const MediaPlayerView({
    super.key,
    required this.absPath,
    required this.isVideo,
    required this.displayName,
    this.initialPosition,
    this.storyboardCachePath,
  });

  final String absPath;
  final bool isVideo;
  final String displayName;
  final Duration? initialPosition;
  final String? storyboardCachePath;

  @override
  State<MediaPlayerView> createState() => _MediaPlayerViewState();
}

class _MediaPlayerViewState extends State<MediaPlayerView> {
  static const List<double> _speeds = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];

  VideoPlayerController? _controller;
  Object? _error;
  double _volume = 1.0;
  double _lastNonZeroVolume = 1.0;
  double _speed = 1.0;
  bool _looping = false;
  bool _showRemaining = false;
  bool _controlsVisible = true;
  VideoStoryboardDescriptor _storyboard = VideoStoryboardDescriptor.unavailable;
  final FocusNode _focusNode = FocusNode();

  @override
  void initState() {
    super.initState();
    _init();
    _loadStoryboard();
  }

  Future<void> _loadStoryboard() async {
    final cachePath = widget.storyboardCachePath;
    if (!widget.isVideo || cachePath == null || cachePath.isEmpty) return;
    final sb = await extractVideoStoryboard(
      sourcePath: widget.absPath,
      cachePath: cachePath,
    );
    if (!mounted || !sb.hasFrames) return;
    setState(() => _storyboard = sb);
  }

  Future<void> _init() async {
    final file = File(widget.absPath);
    if (!file.existsSync()) {
      setState(() => _error = 'Media file not found on disk.');
      return;
    }
    try {
      final ctrl = VideoPlayerController.file(file);
      _controller = ctrl;
      ctrl.addListener(_onTick);
      await ctrl.initialize();
      await ctrl.setLooping(_looping);
      await ctrl.setVolume(_volume);
      final initPos = widget.initialPosition;
      if (initPos != null &&
          initPos > Duration.zero &&
          ctrl.value.duration > Duration.zero) {
        final clampedMs = initPos.inMilliseconds
            .clamp(0, ctrl.value.duration.inMilliseconds);
        await ctrl.seekTo(Duration(milliseconds: clampedMs));
      }
      if (!mounted) {
        ctrl.removeListener(_onTick);
        await ctrl.dispose();
        return;
      }
      setState(() {});
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  void _onTick() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    final ctrl = _controller;
    if (ctrl != null) {
      ctrl.removeListener(_onTick);
      ctrl.dispose();
    }
    _focusNode.dispose();
    super.dispose();
  }

  Future<void> _togglePlayPause() async {
    final ctrl = _controller;
    if (ctrl == null || !ctrl.value.isInitialized) return;
    if (ctrl.value.isPlaying) {
      await ctrl.pause();
    } else {
      if (ctrl.value.duration.inMilliseconds > 0 &&
          ctrl.value.position >= ctrl.value.duration) {
        await ctrl.seekTo(Duration.zero);
      }
      await ctrl.play();
    }
  }

  Future<void> _skipBy(int seconds) async {
    final ctrl = _controller;
    if (ctrl == null || !ctrl.value.isInitialized) return;
    final dur = ctrl.value.duration;
    final nextMs = (ctrl.value.position.inMilliseconds + seconds * 1000)
        .clamp(0, dur.inMilliseconds);
    await ctrl.seekTo(Duration(milliseconds: nextMs));
  }

  Future<void> _setVolume(double v) async {
    final clamped = v.clamp(0.0, 1.0);
    if (clamped > 0) _lastNonZeroVolume = clamped;
    setState(() => _volume = clamped);
    await _controller?.setVolume(clamped);
  }

  Future<void> _toggleMute() =>
      _setVolume(_volume > 0 ? 0.0 : _lastNonZeroVolume);

  void _handleKey(KeyEvent event) {
    if (event is! KeyDownEvent) return;
    if (event.logicalKey == LogicalKeyboardKey.space) {
      _togglePlayPause();
    } else if (event.logicalKey == LogicalKeyboardKey.arrowLeft) {
      _skipBy(-10);
    } else if (event.logicalKey == LogicalKeyboardKey.arrowRight) {
      _skipBy(10);
    } else if (event.logicalKey == LogicalKeyboardKey.keyM) {
      _toggleMute();
    }
  }

  String _fmt(Duration d) {
    final abs = d.isNegative ? Duration.zero : d;
    final mins = abs.inMinutes.remainder(60).toString().padLeft(2, '0');
    final secs = abs.inSeconds.remainder(60).toString().padLeft(2, '0');
    final hrs = abs.inHours;
    return hrs > 0 ? '$hrs:$mins:$secs' : '$mins:$secs';
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    if (_error != null) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.error_outline, size: 36, color: scheme.error),
              const SizedBox(height: 10),
              Text(
                'Native player could not decode this format',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 6),
              Text(
                '$_error\n\nClick "Open externally" to play with your OS default player.',
                textAlign: TextAlign.center,
              ),
            ],
          ),
        ),
      );
    }

    final ctrl = _controller;
    if (ctrl == null || !ctrl.value.isInitialized) {
      return const Center(child: CircularProgressIndicator());
    }

    final val = ctrl.value;
    final durMs = val.duration.inMilliseconds.clamp(1, 1 << 31);
    final posMs = val.position.inMilliseconds.clamp(0, durMs);
    final remaining = val.duration - val.position;

    return KeyboardListener(
      focusNode: _focusNode,
      autofocus: true,
      onKeyEvent: _handleKey,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(
            child: GestureDetector(
              onTap: _togglePlayPause,
              onSecondaryTap: () =>
                  setState(() => _controlsVisible = !_controlsVisible),
              child: ColoredBox(
                color: widget.isVideo
                    ? Colors.black
                    : scheme.surfaceContainerLowest,
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    if (widget.isVideo)
                      Center(
                        child: AspectRatio(
                          aspectRatio:
                              val.aspectRatio > 0 ? val.aspectRatio : 16 / 9,
                          child: VideoPlayer(ctrl),
                        ),
                      )
                    else
                      Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Container(
                            width: 112,
                            height: 112,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              color: scheme.primaryContainer,
                            ),
                            child: Icon(
                              val.isPlaying
                                  ? Icons.graphic_eq
                                  : Icons.audiotrack_outlined,
                              size: 56,
                              color: scheme.onPrimaryContainer,
                            ),
                          ),
                          const SizedBox(height: 16),
                          Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 24),
                            child: Text(
                              widget.displayName,
                              style: Theme.of(context).textTheme.titleLarge,
                              textAlign: TextAlign.center,
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                          const SizedBox(height: 6),
                          Text(
                            val.isPlaying ? 'Playing' : 'Paused',
                            style: Theme.of(context)
                                .textTheme
                                .bodySmall
                                ?.copyWith(color: scheme.onSurfaceVariant),
                          ),
                        ],
                      ),
                    if (widget.isVideo && !val.isPlaying)
                      Container(
                        decoration: const BoxDecoration(
                          color: Colors.black54,
                          shape: BoxShape.circle,
                        ),
                        padding: const EdgeInsets.all(14),
                        child: const Icon(
                          Icons.play_arrow,
                          size: 48,
                          color: Colors.white,
                        ),
                      ),
                  ],
                ),
              ),
            ),
          ),
          if (_controlsVisible) ...[
            const Divider(height: 1),
            Container(
              color: scheme.surfaceContainerHighest.withValues(alpha: 0.45),
              padding: const EdgeInsets.fromLTRB(12, 4, 12, 8),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (_storyboard.hasFrames) ...[
                    VideoStoryboardStrip(
                      storyboard: _storyboard,
                      onSeek: (pos) => ctrl.seekTo(pos),
                    ),
                    const SizedBox(height: 6),
                  ],
                  Row(
                    children: [
                      Text(
                        _fmt(val.position),
                        style: Theme.of(context).textTheme.bodySmall,
                      ),
                      Expanded(
                        child: Slider(
                          value: posMs.toDouble(),
                          min: 0,
                          max: durMs.toDouble(),
                          onChanged: (v) =>
                              ctrl.seekTo(Duration(milliseconds: v.round())),
                        ),
                      ),
                      InkWell(
                        onTap: () =>
                            setState(() => _showRemaining = !_showRemaining),
                        child: Padding(
                          padding: const EdgeInsets.symmetric(horizontal: 4),
                          child: Text(
                            _showRemaining
                                ? '-${_fmt(remaining)}'
                                : _fmt(val.duration),
                            style: Theme.of(context).textTheme.bodySmall,
                          ),
                        ),
                      ),
                    ],
                  ),
                  Wrap(
                    spacing: 4,
                    runSpacing: 4,
                    alignment: WrapAlignment.spaceBetween,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          IconButton(
                            tooltip: 'Restart',
                            visualDensity: VisualDensity.compact,
                            icon: const Icon(Icons.replay),
                            onPressed: () => ctrl.seekTo(Duration.zero),
                          ),
                          IconButton(
                            tooltip: 'Back 10s (←)',
                            visualDensity: VisualDensity.compact,
                            icon: const Icon(Icons.replay_10),
                            onPressed: () => _skipBy(-10),
                          ),
                          IconButton.filled(
                            tooltip: val.isPlaying
                                ? 'Pause (Space)'
                                : 'Play (Space)',
                            icon: Icon(
                              val.isPlaying ? Icons.pause : Icons.play_arrow,
                            ),
                            onPressed: _togglePlayPause,
                          ),
                          IconButton(
                            tooltip: 'Forward 10s (→)',
                            visualDensity: VisualDensity.compact,
                            icon: const Icon(Icons.forward_10),
                            onPressed: () => _skipBy(10),
                          ),
                          IconButton(
                            tooltip: _looping ? 'Loop: ON' : 'Loop: OFF',
                            visualDensity: VisualDensity.compact,
                            isSelected: _looping,
                            icon: Icon(
                              _looping ? Icons.repeat_one : Icons.repeat,
                            ),
                            onPressed: () {
                              final next = !_looping;
                              ctrl.setLooping(next);
                              setState(() => _looping = next);
                            },
                          ),
                        ],
                      ),
                      Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          PopupMenuButton<double>(
                            tooltip: 'Playback speed',
                            initialValue: _speed,
                            onSelected: (s) {
                              ctrl.setPlaybackSpeed(s);
                              setState(() => _speed = s);
                            },
                            itemBuilder: (_) => [
                              for (final s in _speeds)
                                PopupMenuItem<double>(
                                  value: s,
                                  child: Text('$s×'),
                                ),
                            ],
                            child: Padding(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 8,
                                vertical: 6,
                              ),
                              child: Text(
                                '$_speed×',
                                style: Theme.of(context).textTheme.labelMedium,
                              ),
                            ),
                          ),
                          IconButton(
                            tooltip: _volume > 0 ? 'Mute (M)' : 'Unmute (M)',
                            visualDensity: VisualDensity.compact,
                            icon: Icon(
                              _volume == 0
                                  ? Icons.volume_off
                                  : _volume < 0.5
                                      ? Icons.volume_down
                                      : Icons.volume_up,
                            ),
                            onPressed: _toggleMute,
                          ),
                          SizedBox(
                            width: 96,
                            child: Slider(
                              value: _volume,
                              min: 0.0,
                              max: 1.0,
                              onChanged: _setVolume,
                            ),
                          ),
                          if (widget.isVideo)
                            IconButton(
                              key: const ValueKey('media-player-edit-video'),
                              tooltip: 'Edit video (non-destructive)',
                              visualDensity: VisualDensity.compact,
                              icon: const Icon(Icons.content_cut_outlined),
                              onPressed: () {
                                Navigator.of(context).push(
                                  MaterialPageRoute<void>(
                                    builder: (_) => VideoEditorView(
                                      sourcePath: widget.absPath,
                                      displayName: widget.displayName,
                                      initialDurationMs: val.duration.inMilliseconds,
                                      storyboardFramePaths: _storyboard.framePaths,
                                      previewChild: AspectRatio(
                                        aspectRatio: val.aspectRatio > 0
                                            ? val.aspectRatio
                                            : 16 / 9,
                                        child: VideoPlayer(ctrl),
                                      ),
                                      isPlaying: val.isPlaying,
                                      playheadMs: val.position.inMilliseconds,
                                      onTogglePlay: _togglePlayPause,
                                      onSeek: (pos) => ctrl.seekTo(pos),
                                      onSpeedChanged: (s) {
                                        ctrl.setPlaybackSpeed(s.clamp(0.25, 4.0));
                                        setState(() => _speed = s);
                                      },
                                      onVolumeChanged: _setVolume,
                                    ),
                                  ),
                                );
                              },
                            ),
                        ],
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }
}
