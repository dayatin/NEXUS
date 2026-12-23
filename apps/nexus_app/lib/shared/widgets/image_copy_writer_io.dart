import 'dart:io';
import 'dart:typed_data';

/// Saves edited PNG bytes strictly as a **new sibling copy** beside [sourcePath]
/// without ever overwriting or modifying the original file (`Subphase 10.1.1`).
///
/// Returns the saved absolute path on success, or throws an honest [StateError].
Future<String> writeEditedImageCopy({
  required String sourcePath,
  required Uint8List pngBytes,
}) async {
  final src = File(sourcePath);
  final parent = src.parent.path;
  final sep = Platform.pathSeparator;
  final fileName = src.uri.pathSegments.isNotEmpty
      ? src.uri.pathSegments.last
      : 'image.png';
  final dot = fileName.lastIndexOf('.');
  final stem = dot > 0 ? fileName.substring(0, dot) : fileName;
  final stamp = DateTime.now().millisecondsSinceEpoch;
  var destPath = '$parent$sep${stem}_edited_$stamp.png';
  var suffix = 1;
  while (await File(destPath).exists()) {
    destPath = '$parent$sep${stem}_edited_${stamp}_$suffix.png';
    suffix++;
  }
  final out = File(destPath);
  await out.writeAsBytes(pngBytes, flush: true);
  return destPath;
}
