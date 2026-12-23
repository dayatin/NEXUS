import 'package:flutter/material.dart';
import '../../core/theme/nexus_theme.dart';
import 'scaled_thumb_image.dart';
import 'video_storyboard_bridge.dart';

/// Format duration in milliseconds to compact `m:ss` or `h:mm:ss` badge label.
String formatCompactDurationMs(int durationMs) {
  final totalSecs = (durationMs / 1000).floor().clamp(0, 86400 * 10);
  final hrs = totalSecs ~/ 3600;
  final mins = (totalSecs % 3600) ~/ 60;
  final secs = totalSecs % 60;
  final ss = secs.toString().padLeft(2, '0');
  if (hrs > 0) {
    final mm = mins.toString().padLeft(2, '0');
    return '$hrs:$mm:$ss';
  }
  return '$mins:$ss';
}

/// Interactive 4-frame video storyboard chapter strip (`Subphase 14.1.2`).
///
/// Renders each extracted keyframe with its timestamp pill and fires [onSeek]
/// when tapped for instant chapter scrubbing without GPL dependencies.
class VideoStoryboardStrip extends StatelessWidget {
  const VideoStoryboardStrip({
    super.key,
    required this.storyboard,
    required this.onSeek,
  });

  final VideoStoryboardDescriptor storyboard;
  final ValueChanged<Duration> onSeek;

  @override
  Widget build(BuildContext context) {
    if (!storyboard.hasFrames) return const SizedBox.shrink();
    final surfaces = NexusSurfaceColors.of(context);
    final count = storyboard.framePaths.length;
    return SizedBox(
      key: const ValueKey('video-storyboard-strip'),
      height: 58,
      child: Row(
        children: [
          for (var i = 0; i < count; i++) ...[
            if (i > 0) const SizedBox(width: 6),
            Expanded(
              child: Builder(
                builder: (ctx) {
                  final tsMs = i < storyboard.frameTimestampsMs.length
                      ? storyboard.frameTimestampsMs[i]
                      : 0;
                  final label = formatCompactDurationMs(tsMs);
                  final fallback = ColoredBox(
                    color: surfaces.elevated,
                    child: const Center(
                      child: Icon(Icons.movie_outlined, size: 18),
                    ),
                  );
                  return InkWell(
                    key: ValueKey('storyboard-chapter-$i'),
                    borderRadius: BorderRadius.circular(8),
                    onTap: () => onSeek(Duration(milliseconds: tsMs)),
                    child: ClipRRect(
                      borderRadius: BorderRadius.circular(8),
                      child: Stack(
                        fit: StackFit.expand,
                        children: [
                          buildScaledThumbImage(
                            path: storyboard.framePaths[i],
                            cacheWidth: 240,
                            fallback: fallback,
                          ),
                          Positioned(
                            right: 4,
                            bottom: 3,
                            child: DecoratedBox(
                              decoration: BoxDecoration(
                                color: Colors.black.withValues(alpha: 0.72),
                                borderRadius: BorderRadius.circular(4),
                              ),
                              child: Padding(
                                padding: const EdgeInsets.symmetric(
                                  horizontal: 4,
                                  vertical: 1,
                                ),
                                child: Text(
                                  label,
                                  style: const TextStyle(
                                    color: Colors.white,
                                    fontSize: 10,
                                    fontWeight: FontWeight.w600,
                                  ),
                                ),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  );
                },
              ),
            ),
          ],
        ],
      ),
    );
  }
}
