/// Web builds cannot invoke host OS applications directly.
Future<String?> openFileWithSystemApp(String absPath) async =>
    'External OS viewer launch is unavailable in Web/PWA mode.';

/// Web builds cannot reveal files in a host file manager.
Future<String?> revealFileInExplorer(String absPath) async =>
    'Reveal in file manager is unavailable in Web/PWA mode.';
