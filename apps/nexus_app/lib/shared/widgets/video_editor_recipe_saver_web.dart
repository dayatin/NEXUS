import 'package:flutter/services.dart';

/// Web fallback: copies the non-destructive recipe JSON to the clipboard cleanly.
Future<String> saveVideoEditRecipeFile({
  required String sourcePath,
  required String jsonPayload,
}) async {
  await Clipboard.setData(ClipboardData(text: jsonPayload));
  return 'clipboard ($sourcePath.nexus-video.json)';
}
