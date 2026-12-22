import 'package:flutter/material.dart';

/// Web placeholder (browser sandbox cannot read arbitrary OS paths via `dart:io`).
class LocalImagePreview extends StatelessWidget {
  const LocalImagePreview({super.key, required this.absPath});

  final String absPath;

  @override
  Widget build(BuildContext context) => const Center(
        child: Text('Direct disk image preview is available on desktop/mobile.'),
      );
}
