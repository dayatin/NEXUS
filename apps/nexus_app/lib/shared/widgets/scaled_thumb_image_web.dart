import 'package:flutter/material.dart';

/// Web builds cannot read arbitrary local filesystem thumbnail paths directly.
Widget buildScaledThumbImage({
  required String path,
  required int cacheWidth,
  required Widget fallback,
}) =>
    fallback;
