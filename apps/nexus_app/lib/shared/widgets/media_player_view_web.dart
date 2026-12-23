import 'package:flutter/material.dart';

/// Web placeholder (native file-path media player requires `dart:io`).
class MediaPlayerView extends StatelessWidget {
  const MediaPlayerView({
    super.key,
    required this.absPath,
    required this.isVideo,
    required this.displayName,
    this.initialPosition,
  });

  final String absPath;
  final bool isVideo;
  final String displayName;
  final Duration? initialPosition;

  @override
  Widget build(BuildContext context) => const Center(
        child: Text('Native local media playback is available on desktop/mobile.'),
      );
}
