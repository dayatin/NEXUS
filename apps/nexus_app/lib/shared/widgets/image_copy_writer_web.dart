import 'dart:typed_data';

/// Web stub refusing local disk writes honestly.
Future<String> writeEditedImageCopy({
  required String sourcePath,
  required Uint8List pngBytes,
}) async {
  throw UnsupportedError(
    'Saving edited image copies to disk is unavailable on Web.',
  );
}
