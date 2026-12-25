import 'dart:io';

/// Save a non-destructive `.nexus-video.json` sidecar recipe without modifying the original video.
Future<String> saveVideoEditRecipeFile({
  required String sourcePath,
  required String jsonPayload,
}) async {
  final targetPath = '$sourcePath.nexus-video.json';
  final tmpPath = '$targetPath.tmp';
  final tmpFile = File(tmpPath);
  await tmpFile.writeAsString(jsonPayload, flush: true);
  await tmpFile.rename(targetPath);
  return targetPath;
}
