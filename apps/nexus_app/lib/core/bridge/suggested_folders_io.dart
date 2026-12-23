import 'dart:io';
import 'suggested_folders.dart';

/// Discover real, existing standard user folders for one-click root registration.
List<SuggestedFolder> discoverSuggestedFolders() {
  if (Platform.isAndroid) {
    const androidDirs = <MapEntry<String, String>>[
      MapEntry('Camera & DCIM', '/storage/emulated/0/DCIM'),
      MapEntry('Pictures', '/storage/emulated/0/Pictures'),
      MapEntry('Downloads', '/storage/emulated/0/Download'),
      MapEntry('Documents', '/storage/emulated/0/Documents'),
      MapEntry('Music', '/storage/emulated/0/Music'),
      MapEntry('Movies', '/storage/emulated/0/Movies'),
    ];
    final out = <SuggestedFolder>[];
    for (final entry in androidDirs) {
      if (Directory(entry.value).existsSync()) {
        out.add(SuggestedFolder(label: entry.key, path: entry.value));
      }
    }
    return out;
  }

  final env = Platform.environment;
  final home = env['USERPROFILE'] ?? env['HOME'];
  if (home == null || home.isEmpty) return const [];
  final sep = Platform.pathSeparator;
  const names = ['Documents', 'Downloads', 'Desktop', 'Pictures', 'Music', 'Videos'];
  final out = <SuggestedFolder>[];
  for (final name in names) {
    final candidate = '$home$sep$name';
    if (Directory(candidate).existsSync()) {
      out.add(SuggestedFolder(label: name, path: candidate));
    }
  }
  return out;
}
