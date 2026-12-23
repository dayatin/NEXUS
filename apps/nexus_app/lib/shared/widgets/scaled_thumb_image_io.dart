import 'dart:io';

import 'package:flutter/material.dart';

/// Platform-scaled local thumbnail image decoded at bounded `cacheWidth` (zero original copy).
Widget buildScaledThumbImage({
  required String path,
  required int cacheWidth,
  required Widget fallback,
}) {
  final file = File(path);
  if (!file.existsSync()) return fallback;
  return Image.file(
    file,
    fit: BoxFit.cover,
    cacheWidth: cacheWidth,
    filterQuality: FilterQuality.low,
    errorBuilder: (_, _, _) => fallback,
  );
}
