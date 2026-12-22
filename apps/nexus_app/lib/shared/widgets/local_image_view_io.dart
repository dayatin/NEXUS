import 'dart:io';
import 'package:flutter/material.dart';

/// Live zoomable local image viewer backed directly by the original file on disk (`GA-08`).
class LocalImagePreview extends StatelessWidget {
  const LocalImagePreview({super.key, required this.absPath});

  final String absPath;

  @override
  Widget build(BuildContext context) {
    final file = File(absPath);
    if (!file.existsSync()) {
      return const Center(child: Text('Image file not found on disk.'));
    }
    return InteractiveViewer(
      minScale: 0.5,
      maxScale: 5.0,
      child: Center(
        child: Image.file(
          file,
          fit: BoxFit.contain,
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
