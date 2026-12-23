import 'dart:io';
import 'package:flutter/material.dart';

/// Live zoomable local image viewer backed directly by the original file on disk (`GA-08`).
class LocalImagePreview extends StatelessWidget {
  const LocalImagePreview({super.key, required this.absPath});

  final String absPath;

  @override
  Widget build(BuildContext context) {
    return InteractiveViewer(
      minScale: 0.5,
      maxScale: 5.0,
      child: Center(
        child: Image.file(
          File(absPath),
          fit: BoxFit.contain,
          cacheWidth: 2048,
          filterQuality: FilterQuality.medium,
          gaplessPlayback: true,
          errorBuilder: (_, error, _) => Center(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Text(
                'Could not decode image preview: $error',
                textAlign: TextAlign.center,
              ),
            ),
          ),
        ),
      ),
    );
  }
}
