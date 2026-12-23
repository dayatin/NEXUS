import 'package:flutter/material.dart';

/// Web fallback (PDFium file-path viewer requires native `dart:io`).
class PdfReaderView extends StatelessWidget {
  const PdfReaderView({super.key, required this.absPath, this.initialPage});

  final String absPath;
  final int? initialPage;

  @override
  Widget build(BuildContext context) => const Center(
        child: Text('Full PDFium page reader is available on desktop/mobile.'),
      );
}
