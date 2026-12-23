import 'dart:io';

import 'package:flutter/material.dart';

/// Platform-scaled local thumbnail image decoded at bounded `cacheWidth` (zero original copy).
///
/// Uses [FilterQuality.medium] and `gaplessPlayback: true` for crisp, flash-free
/// scrolling across desktop and mobile displays.
Widget buildScaledThumbImage({
  required String path,
  required int cacheWidth,
  required Widget fallback,
}) {
  return Image.file(
    File(path),
    fit: BoxFit.cover,
    cacheWidth: cacheWidth,
    filterQuality: FilterQuality.medium,
    gaplessPlayback: true,
    errorBuilder: (_, _, _) => fallback,
  );
}
