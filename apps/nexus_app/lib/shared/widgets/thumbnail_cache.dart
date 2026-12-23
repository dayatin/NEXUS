import 'dart:async';
import 'dart:collection';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import 'video_thumb_bridge.dart';

/// Bounded in-memory memoization cache for [ThumbnailDto] lookups.
///
/// Keyed by `(identityHashCode(repository), fileId, maxPx)` so scrolling,
/// `Photos` ↔ `Folders` switches, and Filmstrip renders avoid hundreds of
/// redundant Rust bridge calls—while isolating separate test fakes cleanly.
class ThumbnailLookupCache {
  static const int _maxEntries = 2000;
  static final LinkedHashMap<String, Future<ThumbnailDto>> _cache =
      LinkedHashMap<String, Future<ThumbnailDto>>();

  static Future<ThumbnailDto> getOrFetch(
    NexusEngineRepository repository,
    int fileId, {
    int maxPx = 320,
  }) {
    final key = '${identityHashCode(repository)}:$fileId:$maxPx';
    final existing = _cache.remove(key);
    if (existing != null) {
      // Refresh LRU position.
      _cache[key] = existing;
      return existing;
    }
    final future = repository
        .getOrGenerateThumbnail(fileId, maxPx: maxPx)
        .then(hydrateVideoThumbnailIfSupported);
    // Evict failed lookups without spawning an unhandled derived error.
    unawaited(
      future.then<void>(
        (_) {},
        onError: (Object _) {
          _cache.remove(key);
        },
      ),
    );
    _cache[key] = future;
    if (_cache.length > _maxEntries) {
      _cache.remove(_cache.keys.first);
    }
    return future;
  }

  static void clear() => _cache.clear();
}
