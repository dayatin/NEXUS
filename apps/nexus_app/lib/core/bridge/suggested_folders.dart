export 'suggested_folders_web.dart'
    if (dart.library.io) 'suggested_folders_io.dart';

class SuggestedFolder {
  const SuggestedFolder({required this.label, required this.path});

  final String label;
  final String path;
}
