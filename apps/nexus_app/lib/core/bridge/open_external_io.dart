import 'dart:io';

/// Executable/script extensions blocked from one-click OS launch (`FR-AI-07`).
const Set<String> _blockedLaunchExtensions = {
  'exe', 'bat', 'cmd', 'com', 'ps1', 'psm1', 'vbs', 'vbe', 'js', 'jse',
  'wsf', 'wsh', 'msi', 'msp', 'scr', 'hta', 'reg', 'lnk', 'sh', 'appimage',
};

/// Open a non-executable user file with the OS default viewer on explicit click.
/// Returns `null` on success, or an honest error message if refused or unsupported.
Future<String?> openFileWithSystemApp(String absPath) async {
  final lower = absPath.toLowerCase();
  final dot = lower.lastIndexOf('.');
  if (dot >= 0) {
    final ext = lower.substring(dot + 1);
    if (_blockedLaunchExtensions.contains(ext)) {
      return 'Refused to launch executable/script type ".$ext" for safety.';
    }
  }
  if (!File(absPath).existsSync()) {
    return 'File no longer exists at its original location.';
  }
  try {
    if (Platform.isWindows) {
      // `explorer.exe` opens files with the associated viewer without shell-command injection.
      await Process.start('explorer.exe', [absPath],
          mode: ProcessStartMode.detached);
      return null;
    } else if (Platform.isMacOS) {
      await Process.start('open', [absPath], mode: ProcessStartMode.detached);
      return null;
    } else if (Platform.isLinux) {
      await Process.start('xdg-open', [absPath],
          mode: ProcessStartMode.detached);
      return null;
    }
    return 'External system open is not supported on this platform.';
  } catch (e) {
    return 'Failed to launch default viewer: $e';
  }
}

/// Reveal an existing file in the OS file manager without executing it.
/// Returns `null` on success, or an honest error message on failure.
Future<String?> revealFileInExplorer(String absPath) async {
  if (!File(absPath).existsSync() && !Directory(absPath).existsSync()) {
    return 'File no longer exists at its original location.';
  }
  try {
    if (Platform.isWindows) {
      await Process.start(
        'explorer.exe',
        ['/select,$absPath'],
        mode: ProcessStartMode.detached,
      );
      return null;
    } else if (Platform.isMacOS) {
      await Process.start('open', ['-R', absPath],
          mode: ProcessStartMode.detached);
      return null;
    } else if (Platform.isLinux) {
      final parent = File(absPath).parent.path;
      await Process.start('xdg-open', [parent],
          mode: ProcessStartMode.detached);
      return null;
    }
    return 'Reveal in file manager is not supported on this platform.';
  } catch (e) {
    return 'Failed to open file manager: $e';
  }
}
