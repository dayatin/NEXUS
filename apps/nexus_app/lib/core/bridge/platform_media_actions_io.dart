import 'dart:io';

/// Strict allowlist of safe raster image extensions permitted for OS print dispatch (`FR-AI-07`).
const Set<String> _printableImageExts = {
  'png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'tif', 'tiff',
};

/// Dispatches a safe, zero-shell-injection OS print request for a local image
/// across Windows, macOS, Linux, Android, and iOS (`Subphase 10.2.1`).
///
/// Returns `null` on success, or an honest user-facing message when refused or
/// unsupported on the current platform.
Future<String?> printImageFile(String absPath) async {
  final trimmed = absPath.trim();
  if (trimmed.isEmpty) {
    return 'Local file path unavailable for printing.';
  }
  final lower = trimmed.toLowerCase();
  final dot = lower.lastIndexOf('.');
  final ext = dot >= 0 ? lower.substring(dot + 1) : '';
  if (!_printableImageExts.contains(ext)) {
    return 'Refused to send non-image type ".$ext" to the system printer.';
  }
  if (!File(trimmed).existsSync()) {
    return 'File no longer exists at its original location.';
  }
  try {
    if (Platform.isWindows) {
      await Process.start(
        'mspaint.exe',
        ['/p', trimmed],
        mode: ProcessStartMode.detached,
      );
      return null;
    } else if (Platform.isMacOS) {
      await Process.start(
        'open',
        ['-a', 'Preview', trimmed],
        mode: ProcessStartMode.detached,
      );
      return null;
    } else if (Platform.isLinux) {
      await Process.start(
        'lp',
        [trimmed],
        mode: ProcessStartMode.detached,
      );
      return null;
    }
    return 'Direct system printing on Android/iOS requires an opt-in mobile print plugin; use Share or copy path instead.';
  } catch (e) {
    return 'Could not open system print dialog: $e';
  }
}
