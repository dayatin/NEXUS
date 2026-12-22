/// Web builds cannot invoke host OS applications directly.
Future<String?> openFileWithSystemApp(String absPath) async =>
    'External OS viewer launch is unavailable in Web/PWA mode.';
