import 'dart:collection';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';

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
    final future = repository.getOrGenerateThumbnail(fileId, maxPx: maxPx);
    // Evict failed lookups so transient errors can retry.
    future.catchError((Object _) {
      _cache.remove(key);
      throw StateError('thumbnail fetch failed');
    });
    _cache[key] = future;
    if (_cache.length > _maxEntries) {
      _cache.remove(_cache.keys.first);
    }
    return future;
  }

  static void clear() => _cache.clear();
}
