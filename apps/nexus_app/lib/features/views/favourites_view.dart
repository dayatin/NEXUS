import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/media_viewer_overlay.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/scaled_thumb_image.dart';
import '../../shared/widgets/thumbnail_cache.dart';
import 'connected_views.dart' show formatBytes;

/// Zero-move SQLite-backed Gallery Favourites view (`Subphase 8.1.1`).
///
/// Displays all active files tagged `favourite`, allows 1-tap unstar without
/// modifying or moving original files on disk, and opens the full preview sheet.
class FavouritesView extends StatefulWidget {
  const FavouritesView({
    super.key,
    required this.repository,
    this.rootIds = const [],
    this.onBack,
  });

  final NexusEngineRepository repository;
  final List<String> rootIds;
  final VoidCallback? onBack;

  @override
  State<FavouritesView> createState() => _FavouritesViewState();
}

class _FavouritesViewState extends State<FavouritesView> {
  List<FileRef> _items = const [];
  List<RootDto> _roots = const [];
  bool _loading = false;
  Object? _error;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  @override
  void didUpdateWidget(covariant FavouritesView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.rootIds.join(',') != widget.rootIds.join(',')) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final results = await Future.wait([
        widget.repository.listFavourites(rootIds: widget.rootIds, limit: 200),
        widget.repository.listRoots().catchError((_) => const <RootDto>[]),
      ]);
      if (!mounted) return;
      setState(() {
        _items = results[0] as List<FileRef>;
        _roots = results[1] as List<RootDto>;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  Future<void> _removeFavourite(FileRef file) async {
    try {
      await widget.repository.setFavourite(file.id, false);
      if (!mounted) return;
      setState(() {
        _items = _items.where((it) => it.id != file.id).toList(growable: false);
      });
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Could not update favourite: $e')),
      );
    }
  }

  static const Set<String> _imageExts = {
    'png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'tif', 'tiff',
  };

  void _openPreview(FileRef file) {
    if (_imageExts.contains(file.ext.toLowerCase())) {
      final imageItems = _items
          .where((f) => _imageExts.contains(f.ext.toLowerCase()))
          .map(
            (f) => MediaViewerItem(
              fileId: f.id,
              rootId: f.rootId,
              relPath: f.relPath,
              displayName: f.displayName,
              ext: f.ext,
              sizeBytes: f.sizeBytes,
              mtimeMs: f.mtimeMs,
            ),
          )
          .toList(growable: false);
      final idx = imageItems.indexWhere((e) => e.fileId == file.id);
      showMediaViewerOverlay(
        context,
        repository: widget.repository,
        items: imageItems,
        initialIndex: idx >= 0 ? idx : 0,
        roots: _roots,
        onItemDeleted: (_) => _load(),
      );
      return;
    }
    showNexusFilePreview(
      context,
      repository: widget.repository,
      fileId: file.id,
      displayName: file.displayName,
      relPath: file.relPath,
      rootId: file.rootId,
      ext: file.ext,
    );
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;

    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.star_outline_rounded,
        title: 'Engine unlinked',
        description:
            'Zero-move Favourites require a linked Rust engine and SQLite catalog.',
        badgeLabel: 'No mock data shown',
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Container(
          padding: const EdgeInsets.symmetric(
            horizontal: NexusTokens.spaceMd,
            vertical: 8,
          ),
          decoration: BoxDecoration(
            color: surfaces.surface,
            border: Border(bottom: BorderSide(color: surfaces.hairline)),
          ),
          child: Row(
            children: [
              if (widget.onBack != null)
                IconButton(
                  key: const ValueKey('favourites-back-button'),
                  icon: const Icon(Icons.arrow_back_rounded),
                  tooltip: 'Back to Gallery',
                  onPressed: widget.onBack,
                ),
              Icon(
                Icons.star_rounded,
                size: 20,
                color: surfaces.accentPrimary,
              ),
              const SizedBox(width: 8),
              Text(
                'Favourites',
                style: Theme.of(context).textTheme.titleMedium?.copyWith(
                      fontWeight: FontWeight.w600,
                    ),
              ),
              const SizedBox(width: 10),
              if (_items.isNotEmpty)
                Text(
                  '${_items.length} ${_items.length == 1 ? 'item' : 'items'}',
                  style: Theme.of(context)
                      .textTheme
                      .bodySmall
                      ?.copyWith(color: scheme.onSurfaceVariant),
                ),
              const Spacer(),
              IconButton(
                tooltip: 'Refresh',
                icon: const Icon(Icons.refresh_rounded, size: 20),
                onPressed: _loading ? null : _load,
              ),
            ],
          ),
        ),
        if (_loading) const LinearProgressIndicator(minHeight: 2),
        Expanded(
          child: _error != null
              ? Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text('Favourites load error: $_error'),
                      const SizedBox(height: 8),
                      FilledButton.tonal(
                        onPressed: _load,
                        child: const Text('Retry'),
                      ),
                    ],
                  ),
                )
              : _items.isEmpty
                  ? const NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.star_outline_rounded,
                      title: 'No favourites yet',
                      description:
                          'Star any photo, video, or document to pin it here without moving the original file.',
                    )
                  : GridView.builder(
                      padding: const EdgeInsets.all(NexusTokens.spaceLg),
                      gridDelegate:
                          const SliverGridDelegateWithMaxCrossAxisExtent(
                        maxCrossAxisExtent: 230,
                        mainAxisSpacing: 14,
                        crossAxisSpacing: 14,
                        childAspectRatio: 0.86,
                      ),
                      itemCount: _items.length,
                      itemBuilder: (context, index) {
                        final file = _items[index];
                        final friendly = formatFriendlyPath(
                          '${file.rootId}/${file.relPath}',
                          _roots,
                        );
                        return InkWell(
                          key: ValueKey('favourite-card-${file.id}'),
                          borderRadius: BorderRadius.circular(14),
                          onTap: () => _openPreview(file),
                          child: Container(
                            decoration: BoxDecoration(
                              color: surfaces.surface,
                              borderRadius: BorderRadius.circular(14),
                              border: Border.all(color: surfaces.hairline),
                            ),
                            clipBehavior: Clip.antiAlias,
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.stretch,
                              children: [
                                Expanded(
                                  child: Stack(
                                    fit: StackFit.expand,
                                    children: [
                                      _FavouriteThumb(
                                        fileId: file.id,
                                        repository: widget.repository,
                                      ),
                                      Positioned(
                                        top: 6,
                                        right: 6,
                                        child: Material(
                                          color: Colors.black
                                              .withValues(alpha: 0.55),
                                          shape: const CircleBorder(),
                                          child: IconButton(
                                            key: ValueKey(
                                              'favourite-unstar-${file.id}',
                                            ),
                                            iconSize: 18,
                                            padding: const EdgeInsets.all(6),
                                            constraints: const BoxConstraints(),
                                            tooltip: 'Remove from Favourites',
                                            icon: const Icon(
                                              Icons.star_rounded,
                                              color: Color(0xFFFACC15),
                                            ),
                                            onPressed: () =>
                                                _removeFavourite(file),
                                          ),
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                                Padding(
                                  padding:
                                      const EdgeInsets.fromLTRB(10, 8, 10, 8),
                                  child: Column(
                                    crossAxisAlignment:
                                        CrossAxisAlignment.start,
                                    children: [
                                      Text(
                                        file.displayName,
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                        style: Theme.of(context)
                                            .textTheme
                                            .bodyMedium
                                            ?.copyWith(
                                              fontWeight: FontWeight.w600,
                                            ),
                                      ),
                                      const SizedBox(height: 2),
                                      Text(
                                        '${formatBytes(file.sizeBytes)} · $friendly',
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                        style: Theme.of(context)
                                            .textTheme
                                            .bodySmall
                                            ?.copyWith(
                                              color: scheme.onSurfaceVariant,
                                            ),
                                      ),
                                    ],
                                  ),
                                ),
                              ],
                            ),
                          ),
                        );
                      },
                    ),
        ),
      ],
    );
  }
}

class _FavouriteThumb extends StatefulWidget {
  const _FavouriteThumb({
    required this.fileId,
    required this.repository,
  });

  final int fileId;
  final NexusEngineRepository repository;

  @override
  State<_FavouriteThumb> createState() => _FavouriteThumbState();
}

class _FavouriteThumbState extends State<_FavouriteThumb> {
  Future<ThumbnailDto>? _future;

  @override
  void initState() {
    super.initState();
    _future = ThumbnailLookupCache.getOrFetch(
      widget.repository,
      widget.fileId,
      maxPx: 256,
    );
  }

  @override
  void didUpdateWidget(covariant _FavouriteThumb oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.fileId != widget.fileId) {
      _future = ThumbnailLookupCache.getOrFetch(
        widget.repository,
        widget.fileId,
        maxPx: 256,
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final fallback = ColoredBox(
      color: surfaces.elevated,
      child: Center(
        child: Icon(
          Icons.insert_drive_file_outlined,
          size: 32,
          color: Theme.of(context).colorScheme.onSurfaceVariant,
        ),
      ),
    );
    return FutureBuilder<ThumbnailDto>(
      future: _future,
      builder: (context, snap) {
        final path = snap.data?.resolvedDisplayPath;
        if (path == null) return fallback;
        return buildScaledThumbImage(
          path: path,
          cacheWidth: 256,
          fallback: fallback,
        );
      },
    );
  }
}
