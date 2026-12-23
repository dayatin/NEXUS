import 'dart:io';
import 'dart:typed_data';

/// Reads raw image bytes safely on desktop and mobile platforms (`dart:io`).
Future<Uint8List?> loadImageBytesFromPath(String path) async {
  try {
    final file = File(path);
    if (!await file.exists()) return null;
    final stat = await file.stat();
    // Guard against accidentally loading huge multi-100MB files into RAM.
    if (stat.size <= 0 || stat.size > 64 * 1024 * 1024) return null;
    return await file.readAsBytes();
  } catch (_) {
    return null;
  }
}
