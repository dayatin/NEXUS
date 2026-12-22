import 'dart:io';
import 'suggested_folders.dart';

/// Discover real, existing standard user folders for one-click root registration.
List<SuggestedFolder> discoverSuggestedFolders() {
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
