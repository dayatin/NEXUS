import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/media_viewer_overlay.dart';
import '../../shared/widgets/multi_select_controller.dart';
import '../onboarding/onboarding_wizard_sheet.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/scaled_thumb_image.dart';
import '../../shared/widgets/thumbnail_cache.dart';
import '../../shared/widgets/video_storyboard_strip.dart';
import '../../shared/widgets/visual_file_card.dart';

const List<String> _monthNames = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
];

String _formatMonthHeader(String monthKey) {
  if (monthKey == 'unknown' || !monthKey.contains('-')) return 'Undated';
  final parts = monthKey.split('-');
  if (parts.length != 2) return monthKey;
  final year = parts[0];
  final month = int.tryParse(parts[1]);
  if (month == null || month < 1 || month > 12) return monthKey;
  return '${_monthNames[month - 1]} $year';
}

enum _OrientationFilter { all, landscape, portrait, square }

enum _ResolutionFilter { any, hd720, fullHd, fourK }

const Set<String> _timelineVideoExts = {
  'mp4', 'mkv', 'mov', 'webm', 'avi', 'm4v',
};

/// Normalize a folder relative path to forward slashes with no leading/trailing
/// slashes, matching `nexus_api::list_folder_summaries`.
String normalizeFolderRelPath(String raw) {
  var s = raw.replaceAll('\\', '/').trim();
  while (s.startsWith('./')) {
    s = s.substring(2);
  }
  while (s.startsWith('/')) {
    s = s.substring(1);
  }
  while (s.endsWith('/')) {
    s = s.substring(0, s.length - 1);
  }
  return s;
}

/// Extract the parent folder relative path from a file's `relPath`.
/// Files directly inside a root return `''`.
String parentFolderOf(String relPath) {
  final norm = normalizeFolderRelPath(relPath);
  final idx = norm.lastIndexOf('/');
  return idx < 0 ? '' : norm.substring(0, idx);
}

/// Chronological Photos & Media Timeline with sticky `Month Year` headers,
/// responsive grid cards, and orientation/resolution filter chips (`Subphase 3.2.1`).
class PhotosTimelineView extends StatefulWidget {
  const PhotosTimelineView({
    super.key,
    required this.repository,
    this.rootIds = const [],
    this.folderRelPath,
    this.includeVideos = false,
    this.selectionController,
    this.onItemsLoaded,
    this.reloadToken = 0,
  });

  final NexusEngineRepository repository;
  final List<String> rootIds;

  /// When non-null, restrict items strictly to files whose immediate parent
  /// directory matches [folderRelPath] (`''` matches root-level files only).
  final String? folderRelPath;

  /// When `true`, merge video items alongside images (used inside opened folders).
  final bool includeVideos;

  final GallerySelectionController? selectionController;
  final ValueChanged<List<MediaTimelineItemDto>>? onItemsLoaded;
  final int reloadToken;

  @override
  State<PhotosTimelineView> createState() => _PhotosTimelineViewState();
}

class _PhotosTimelineViewState extends State<PhotosTimelineView> {
  final ScrollController _scrollController = ScrollController();
  GallerySelectionController? _ownedSelection;
  List<MediaTimelineBucketDto> _buckets = const [];
  List<RootDto> _roots = const [];
  bool _loading = false;
  Object? _error;
  _OrientationFilter _orientation = _OrientationFilter.all;
  _ResolutionFilter _resolution = _ResolutionFilter.any;
  bool _hasGpsOnly = false;
  bool _exifOnly = false;
  String? _selectedCamera;
  bool _scanning = false;
  String _scanLabel = '';
  bool _denseMode = true;
  bool _filtersExpanded = false;
  double _scrollFraction = 0.0;
  bool _scrubbing = false;

  GallerySelectionController get _selection =>
      widget.selectionController ?? (_ownedSelection ??= GallerySelectionController());

  @override
  void initState() {
    super.initState();
    _scrollController.addListener(_onScroll);
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  @override
  void dispose() {
    _scrollController.removeListener(_onScroll);
    _scrollController.dispose();
    _ownedSelection?.dispose();
    super.dispose();
  }

  void _onScroll() {
    if (!_scrollController.hasClients) return;
    final max = _scrollController.position.maxScrollExtent;
    final next = max <= 0 ? 0.0 : (_scrollController.offset / max).clamp(0.0, 1.0);
    if ((next - _scrollFraction).abs() > 0.005 && mounted) {
      setState(() => _scrollFraction = next);
    }
  }

  void _scrubTo(double fraction, double trackHeight) {
    final clamped = fraction.clamp(0.0, 1.0);
    setState(() {
      _scrubbing = true;
      _scrollFraction = clamped;
    });
    if (_scrollController.hasClients) {
      final max = _scrollController.position.maxScrollExtent;
      if (max > 0) {
        _scrollController.jumpTo(clamped * max);
      }
    }
  }

  String _activeMonthLabel(List<MediaTimelineBucketDto> buckets) {
    if (buckets.isEmpty) return '';
    final totalItems = buckets.fold<int>(0, (acc, b) => acc + b.items.length);
    if (totalItems <= 0) return _formatMonthHeader(buckets.first.monthKey);
    final targetIdx = (_scrollFraction * (totalItems - 1)).round();
    var cursor = 0;
    for (final b in buckets) {
      cursor += b.items.length;
      if (targetIdx < cursor) {
        return _formatMonthHeader(b.monthKey);
      }
    }
    return _formatMonthHeader(buckets.last.monthKey);
  }

  @override
  void didUpdateWidget(covariant PhotosTimelineView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.rootIds.join(',') != widget.rootIds.join(',') ||
        oldWidget.folderRelPath != widget.folderRelPath ||
        oldWidget.includeVideos != widget.includeVideos ||
        oldWidget.reloadToken != widget.reloadToken) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final List<MediaTimelineBucketDto> rawBuckets;
      if (widget.includeVideos) {
        final both = await Future.wait([
          widget.repository.listMediaTimeline(
            rootIds: widget.rootIds,
            mediaType: 'images',
          ),
          widget.repository
              .listMediaTimeline(
                rootIds: widget.rootIds,
                mediaType: 'videos',
              )
              .catchError((_) => const <MediaTimelineBucketDto>[]),
        ]);
        final merged = <String, List<MediaTimelineItemDto>>{};
        final seen = <int>{};
        for (final group in both) {
          for (final b in group) {
            for (final it in b.items) {
              if (seen.add(it.fileId)) {
                merged.putIfAbsent(b.monthKey, () => []).add(it);
              }
            }
          }
        }
        final keys = merged.keys.toList()..sort((a, b) => b.compareTo(a));
        rawBuckets = [
          for (final k in keys)
            MediaTimelineBucketDto(
              monthKey: k,
              items: (merged[k]!..sort((a, b) => b.mtimeMs.compareTo(a.mtimeMs)))
                  .toList(growable: false),
            ),
        ];
      } else {
        rawBuckets = await widget.repository.listMediaTimeline(
          rootIds: widget.rootIds,
          mediaType: 'images',
        );
      }

      final targetFolder = widget.folderRelPath == null
          ? null
          : normalizeFolderRelPath(widget.folderRelPath!);
      final buckets = targetFolder == null
          ? rawBuckets
          : <MediaTimelineBucketDto>[
              for (final b in rawBuckets)
                if (b.items.any((it) => parentFolderOf(it.relPath) == targetFolder))
                  MediaTimelineBucketDto(
                    monthKey: b.monthKey,
                    items: b.items
                        .where((it) => parentFolderOf(it.relPath) == targetFolder)
                        .toList(growable: false),
                  ),
            ];

      List<RootDto> roots = const [];
      try {
        roots = await widget.repository.listRoots();
      } catch (_) {}
      if (!mounted) return;
      setState(() {
        _buckets = buckets;
        _roots = roots;
        _loading = false;
      });
      widget.onItemsLoaded?.call([
        for (final b in buckets) ...b.items,
      ]);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  Future<void> _pullToRefresh() async {
    if (!widget.repository.isEngineLinked) return;
    final targets = widget.rootIds.isNotEmpty
        ? _roots.where((r) => widget.rootIds.contains(r.id)).toList()
        : _roots.where((r) => r.availability == Availability.online).toList();
    if (targets.isNotEmpty) {
      setState(() {
        _scanning = true;
        _scanLabel = 'Scanning ${targets.first.label} (1/${targets.length})…';
      });
      for (var i = 0; i < targets.length; i++) {
        final root = targets[i];
        if (!mounted) return;
        setState(() {
          _scanLabel = 'Scanning ${root.label} (${i + 1}/${targets.length})…';
        });
        try {
          await widget.repository.indexRoot(root.id, computeHashes: false);
        } catch (_) {
          // Non-fatal: still reload cached SQLite timeline.
        }
      }
      if (mounted) {
        setState(() {
          _scanning = false;
          _scanLabel = '';
        });
      }
    }
    await _load();
  }

  bool _matchesFilters(MediaTimelineItemDto item) {
    if (_hasGpsOnly && !item.hasGps) return false;
    if (_exifOnly && item.dateSource != 'exif') return false;
    if (_selectedCamera != null && item.cameraModel != _selectedCamera) {
      return false;
    }
    final orientOk = switch (_orientation) {
      _OrientationFilter.all => true,
      _OrientationFilter.landscape => item.isLandscape,
      _OrientationFilter.portrait => item.isPortrait,
      _OrientationFilter.square => item.isSquare,
    };
    if (!orientOk) return false;
    return switch (_resolution) {
      _ResolutionFilter.any => true,
      _ResolutionFilter.hd720 => item.maxDim >= 1280,
      _ResolutionFilter.fullHd => item.maxDim >= 1920,
      _ResolutionFilter.fourK => item.maxDim >= 3840,
    };
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.photo_library_outlined,
        title: 'Engine unlinked',
        description:
            'Photos timeline and dimension filters require a linked Rust engine.',
        badgeLabel: 'No mock data shown',
      );
    }

    final filteredBuckets = <MediaTimelineBucketDto>[
      for (final b in _buckets)
        if (b.items.any(_matchesFilters))
          MediaTimelineBucketDto(
            monthKey: b.monthKey,
            items: b.items.where(_matchesFilters).toList(growable: false),
          ),
    ];

    final hasAnyPhotos = _buckets.any((b) => b.items.isNotEmpty);
    final anyGps = _buckets.any((b) => b.items.any((i) => i.hasGps));
    final anyExifDate =
        _buckets.any((b) => b.items.any((i) => i.dateSource == 'exif'));
    final cameraModels = <String>{
      for (final b in _buckets)
        for (final i in b.items)
          if (i.cameraModel != null && i.cameraModel!.trim().isNotEmpty)
            i.cameraModel!.trim(),
    }.toList()
      ..sort();
    final hasActiveFilter = _orientation != _OrientationFilter.all ||
        _resolution != _ResolutionFilter.any ||
        _hasGpsOnly ||
        _exifOnly ||
        _selectedCamera != null;

    return LayoutBuilder(
      builder: (context, viewConstraints) {
        final isCompact = viewConstraints.maxWidth < 600;
        final showFilterControls = hasAnyPhotos || hasActiveFilter;
        return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (showFilterControls)
          Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: NexusTokens.spaceMd,
              vertical: 6,
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (isCompact)
                  Row(
                    children: [
                      FilterChip(
                        key: const ValueKey('timeline-filters-toggle'),
                        avatar: const Icon(Icons.tune_rounded, size: 16),
                        label: Text(
                          hasActiveFilter ? 'Filters (active)' : 'Filters',
                        ),
                        visualDensity: VisualDensity.compact,
                        selected: _filtersExpanded || hasActiveFilter,
                        onSelected: (v) =>
                            setState(() => _filtersExpanded = v),
                      ),
                      const Spacer(),
                      ActionChip(
                        key: const ValueKey('timeline-density-toggle'),
                        avatar: Icon(
                          _denseMode
                              ? Icons.grid_on_outlined
                              : Icons.view_module_outlined,
                          size: 16,
                        ),
                        label: Text(_denseMode ? 'Dense' : 'Cards'),
                        visualDensity: VisualDensity.compact,
                        onPressed: () =>
                            setState(() => _denseMode = !_denseMode),
                      ),
                    ],
                  ),
                if (!isCompact || _filtersExpanded) ...[
                  if (isCompact) const SizedBox(height: 6),
                  Wrap(
                    spacing: 6,
                    runSpacing: 6,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      for (final (val, label) in const [
                        (_OrientationFilter.all, 'All'),
                        (_OrientationFilter.landscape, 'Landscape'),
                        (_OrientationFilter.portrait, 'Portrait'),
                        (_OrientationFilter.square, 'Square'),
                      ])
                        ChoiceChip(
                          label: Text(label),
                          visualDensity: VisualDensity.compact,
                          selected: _orientation == val,
                          onSelected: (_) =>
                              setState(() => _orientation = val),
                        ),
                      const SizedBox(width: 6),
                      for (final (val, label) in const [
                        (_ResolutionFilter.any, 'Any Res'),
                        (_ResolutionFilter.hd720, '720p+'),
                        (_ResolutionFilter.fullHd, '1080p+'),
                        (_ResolutionFilter.fourK, '4K+'),
                      ])
                        ChoiceChip(
                          label: Text(label),
                          visualDensity: VisualDensity.compact,
                          selected: _resolution == val,
                          onSelected: (_) => setState(() => _resolution = val),
                        ),
                      if (anyExifDate || _exifOnly)
                        FilterChip(
                          key: const ValueKey('timeline-filter-exif'),
                          avatar: const Icon(Icons.camera_outlined, size: 15),
                          label: const Text('Camera EXIF'),
                          visualDensity: VisualDensity.compact,
                          selected: _exifOnly,
                          onSelected: (v) => setState(() => _exifOnly = v),
                        ),
                      if (anyGps || _hasGpsOnly)
                        FilterChip(
                          key: const ValueKey('timeline-filter-gps'),
                          avatar: const Icon(Icons.location_on_outlined, size: 15),
                          label: const Text('Has GPS'),
                          visualDensity: VisualDensity.compact,
                          selected: _hasGpsOnly,
                          onSelected: (v) => setState(() => _hasGpsOnly = v),
                        ),
                      for (final cam in cameraModels)
                        FilterChip(
                          key: ValueKey('timeline-filter-camera-$cam'),
                          label: Text(cam),
                          visualDensity: VisualDensity.compact,
                          selected: _selectedCamera == cam,
                          onSelected: (v) => setState(
                            () => _selectedCamera = v ? cam : null,
                          ),
                        ),
                      if (!isCompact) ...[
                        const SizedBox(width: 6),
                        ActionChip(
                          key: const ValueKey('timeline-density-toggle'),
                          avatar: Icon(
                            _denseMode
                                ? Icons.grid_on_outlined
                                : Icons.view_module_outlined,
                            size: 16,
                          ),
                          label: Text(_denseMode ? 'Dense' : 'Cards'),
                          visualDensity: VisualDensity.compact,
                          onPressed: () =>
                              setState(() => _denseMode = !_denseMode),
                        ),
                      ],
                    ],
                  ),
                ],
              ],
            ),
          ),
        if (_scanning)
          Container(
            key: const ValueKey('timeline-scan-banner'),
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
            color: surfaces.elevated,
            child: Row(
              children: [
                const SizedBox(
                  width: 14,
                  height: 14,
                  child: CircularProgressIndicator(strokeWidth: 2),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    _scanLabel,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: Theme.of(context).textTheme.labelMedium,
                  ),
                ),
              ],
            ),
          ),
        if (_loading) const LinearProgressIndicator(minHeight: 2),
        if (showFilterControls) Divider(height: 1, color: surfaces.hairline),
        Expanded(
          child: _loading && _buckets.isEmpty
              ? Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const CircularProgressIndicator(strokeWidth: 2.5),
                      const SizedBox(height: 12),
                      Text(
                        'Loading your library…',
                        style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                              color: Theme.of(context)
                                  .colorScheme
                                  .onSurfaceVariant,
                            ),
                      ),
                    ],
                  ),
                )
              : _error != null
              ? Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text('Timeline load error: $_error'),
                      const SizedBox(height: 8),
                      FilledButton.tonal(
                        onPressed: _load,
                        child: const Text('Retry'),
                      ),
                    ],
                  ),
                )
              : filteredBuckets.isEmpty
                  ? NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.photo_library_outlined,
                      title: _roots.isEmpty
                          ? 'No folders added yet'
                          : (widget.folderRelPath != null
                              ? 'No media in this folder'
                              : 'No photos match'),
                      description: _roots.isEmpty
                          ? 'Select folders (Camera/DCIM, Pictures, Downloads, Documents) to scan and browse your files in place.'
                          : (widget.folderRelPath != null
                              ? 'Try clearing active filters or browse another folder.'
                              : 'Adjust orientation/resolution filters or scan more image folders.'),
                      badgeLabel: _roots.isEmpty ? 'Ready to scan' : '0 items',
                      actionLabel: _roots.isEmpty
                          ? 'Add & Scan Folders'
                          : (hasActiveFilter ? 'Clear filters' : 'Scan more folders'),
                      onAction: () async {
                        if (_roots.isNotEmpty && hasActiveFilter) {
                          setState(() {
                            _orientation = _OrientationFilter.all;
                            _resolution = _ResolutionFilter.any;
                            _hasGpsOnly = false;
                            _exifOnly = false;
                            _selectedCamera = null;
                          });
                          return;
                        }
                        final changed = await showOnboardingWizardSheet(
                          context,
                          repository: widget.repository,
                        );
                        if (changed && mounted) {
                          _load();
                        }
                      },
                    )
                  : ListenableBuilder(
                      listenable: _selection,
                      builder: (context, _) {
                        final orderedIds = [
                          for (final b in filteredBuckets)
                            for (final it in b.items) it.fileId,
                        ];
                        final selectionActive = _selection.isActive;
                        return LayoutBuilder(
                      builder: (context, constraints) {
                        final trackHeight =
                            (constraints.maxHeight - 56).clamp(80.0, 2000.0);
                        final thumbTop = 8 + (_scrollFraction * trackHeight);
                        final monthBubble = _activeMonthLabel(filteredBuckets);
                        return Stack(
                          children: [
                            RefreshIndicator(
                              onRefresh: _pullToRefresh,
                              child: CustomScrollView(
                                physics: const AlwaysScrollableScrollPhysics(),
                                controller: _scrollController,
                              slivers: [
                                for (final bucket in filteredBuckets)
                                  SliverMainAxisGroup(
                                    slivers: [
                                      SliverPersistentHeader(
                                        pinned: true,
                                        delegate: _MonthHeaderDelegate(
                                          title: _formatMonthHeader(
                                            bucket.monthKey,
                                          ),
                                          count: bucket.items.length,
                                          backgroundColor: surfaces.canvas
                                              .withValues(alpha: 0.94),
                                          hairline: surfaces.hairline,
                                        ),
                                      ),
                                      SliverPadding(
                                        padding: _denseMode
                                            ? const EdgeInsets.only(bottom: 4)
                                            : const EdgeInsets.all(
                                                NexusTokens.spaceLg,
                                              ),
                                        sliver: SliverGrid(
                                          gridDelegate: _denseMode
                                              ? const SliverGridDelegateWithMaxCrossAxisExtent(
                                                  maxCrossAxisExtent: 180,
                                                  mainAxisSpacing: 2.5,
                                                  crossAxisSpacing: 2.5,
                                                  childAspectRatio: 1.0,
                                                )
                                              : const SliverGridDelegateWithMaxCrossAxisExtent(
                                                  maxCrossAxisExtent: 250,
                                                  mainAxisSpacing: 14,
                                                  crossAxisSpacing: 14,
                                                  childAspectRatio: 1.05,
                                                ),
                                          delegate: SliverChildBuilderDelegate(
                                            (context, index) {
                                              final item = bucket.items[index];
                                              final isSelected =
                                                  _selection.isSelected(
                                                item.fileId,
                                              );
                                              void openItem() {
                                                final isVideo = _timelineVideoExts
                                                    .contains(
                                                  item.ext.toLowerCase(),
                                                );
                                                if (isVideo) {
                                                  showNexusFilePreview(
                                                    context,
                                                    repository:
                                                        widget.repository,
                                                    fileId: item.fileId,
                                                    displayName:
                                                        item.displayName,
                                                    relPath: item.relPath,
                                                    rootId: item.rootId,
                                                    ext: item.ext,
                                                  );
                                                  return;
                                                }
                                                final allItems = [
                                                  for (final b
                                                      in filteredBuckets)
                                                    for (final it in b.items)
                                                      if (!_timelineVideoExts
                                                          .contains(
                                                        it.ext.toLowerCase(),
                                                      ))
                                                        MediaViewerItem
                                                            .fromTimelineItem(
                                                          it,
                                                        ),
                                                ];
                                                final startIdx =
                                                    allItems.indexWhere(
                                                  (e) =>
                                                      e.fileId == item.fileId,
                                                );
                                                showMediaViewerOverlay(
                                                  context,
                                                  repository: widget.repository,
                                                  items: allItems,
                                                  initialIndex: startIdx >= 0
                                                      ? startIdx
                                                      : 0,
                                                  roots: _roots,
                                                  onItemDeleted: (_) => _load(),
                                                );
                                              }
                                              if (_denseMode) {
                                                return _DensePhotoTile(
                                                  key: ValueKey(
                                                    'timeline-img-${item.fileId}',
                                                  ),
                                                  item: item,
                                                  repository: widget.repository,
                                                  selected: isSelected,
                                                  selectionActive:
                                                      selectionActive,
                                                  onToggleSelect: () =>
                                                      _selection.toggle(
                                                    item.fileId,
                                                  ),
                                                  onLongPress: () =>
                                                      _selection.toggle(
                                                    item.fileId,
                                                  ),
                                                  onTap: () =>
                                                      _selection.handleTap(
                                                    fileId: item.fileId,
                                                    orderedIds: orderedIds,
                                                    onOpen: openItem,
                                                  ),
                                                );
                                              }
                                              final hit = item.toSearchHit();
                                              return _SelectableCardWrapper(
                                                key: ValueKey(
                                                  'timeline-img-${item.fileId}',
                                                ),
                                                fileId: item.fileId,
                                                selected: isSelected,
                                                selectionActive:
                                                    selectionActive,
                                                onToggleSelect: () =>
                                                    _selection.toggle(
                                                  item.fileId,
                                                ),
                                                child: VisualFileCard(
                                                  hit: hit,
                                                  roots: _roots,
                                                  repository: widget.repository,
                                                  icon: Icons.image_outlined,
                                                  onPreview: () =>
                                                      _selection.handleTap(
                                                    fileId: item.fileId,
                                                    orderedIds: orderedIds,
                                                    onOpen: openItem,
                                                  ),
                                                ),
                                              );
                                            },
                                            childCount: bucket.items.length,
                                          ),
                                        ),
                                      ),
                                    ],
                                  ),
                              ],
                              ),
                            ),
                            Positioned(
                              right: 4,
                              top: thumbTop,
                              child: Row(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  if (_scrubbing && monthBubble.isNotEmpty)
                                    Container(
                                      key: const ValueKey(
                                        'timeline-month-bubble',
                                      ),
                                      margin: const EdgeInsets.only(right: 8),
                                      padding: const EdgeInsets.symmetric(
                                        horizontal: 10,
                                        vertical: 5,
                                      ),
                                      decoration: BoxDecoration(
                                        color: surfaces.elevated,
                                        borderRadius: BorderRadius.circular(14),
                                        border: Border.all(
                                          color: surfaces.hairline,
                                        ),
                                      ),
                                      child: Text(
                                        monthBubble,
                                        style: Theme.of(context)
                                            .textTheme
                                            .labelMedium,
                                      ),
                                    ),
                                  GestureDetector(
                                    key: const ValueKey(
                                      'timeline-scrub-handle',
                                    ),
                                    onVerticalDragStart: (d) => _scrubTo(
                                      _scrollFraction,
                                      trackHeight,
                                    ),
                                    onVerticalDragUpdate: (d) => _scrubTo(
                                      _scrollFraction +
                                          (d.delta.dy / trackHeight),
                                      trackHeight,
                                    ),
                                    onVerticalDragEnd: (_) =>
                                        setState(() => _scrubbing = false),
                                    onVerticalDragCancel: () =>
                                        setState(() => _scrubbing = false),
                                    child: Container(
                                      width: 34,
                                      height: 44,
                                      decoration: BoxDecoration(
                                        color: surfaces.elevated
                                            .withValues(alpha: 0.92),
                                        borderRadius: BorderRadius.circular(22),
                                        border: Border.all(
                                          color: surfaces.hairline,
                                        ),
                                        boxShadow: [
                                          BoxShadow(
                                            color: Colors.black
                                                .withValues(alpha: 0.35),
                                            blurRadius: 8,
                                          ),
                                        ],
                                      ),
                                      child: const Icon(
                                        Icons.unfold_more_rounded,
                                        size: 20,
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        );
                      },
                    );
                      },
                    ),
        ),
      ],
    );
      },
    );
  }
}

class _DensePhotoTile extends StatefulWidget {
  const _DensePhotoTile({
    super.key,
    required this.item,
    required this.repository,
    required this.selected,
    required this.selectionActive,
    required this.onToggleSelect,
    required this.onLongPress,
    required this.onTap,
  });

  final MediaTimelineItemDto item;
  final NexusEngineRepository repository;
  final bool selected;
  final bool selectionActive;
  final VoidCallback onToggleSelect;
  final VoidCallback onLongPress;
  final VoidCallback onTap;

  @override
  State<_DensePhotoTile> createState() => _DensePhotoTileState();
}

class _DensePhotoTileState extends State<_DensePhotoTile> {
  Future<ThumbnailDto>? _thumbFuture;
  bool _hovered = false;

  @override
  void initState() {
    super.initState();
    _initThumb();
  }

  @override
  void didUpdateWidget(covariant _DensePhotoTile oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.item.fileId != widget.item.fileId) {
      _initThumb();
    }
  }

  void _initThumb() {
    if (widget.repository.isEngineLinked) {
      _thumbFuture = ThumbnailLookupCache.getOrFetch(
        widget.repository,
        widget.item.fileId,
        maxPx: 320,
      );
    } else {
      _thumbFuture = null;
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final isVideo =
        _timelineVideoExts.contains(widget.item.ext.toLowerCase());
    final showCheckbox = widget.selectionActive || widget.selected || _hovered;
    final fallback = ColoredBox(
      color: surfaces.elevated,
      child: Center(
        child: Padding(
          padding: const EdgeInsets.all(8),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(
                isVideo ? Icons.videocam_outlined : Icons.image_outlined,
                size: 28,
                color: scheme.onSurfaceVariant,
              ),
              const SizedBox(height: 4),
              Text(
                widget.item.displayName,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: Theme.of(context).textTheme.labelSmall,
              ),
            ],
          ),
        ),
      ),
    );

    final mediaContent = _thumbFuture == null
        ? fallback
        : FutureBuilder<ThumbnailDto>(
            future: _thumbFuture,
            builder: (context, snap) {
              final path = snap.data?.resolvedDisplayPath;
              if (path == null) {
                return fallback;
              }
              return buildScaledThumbImage(
                path: path,
                cacheWidth: 320,
                fallback: fallback,
              );
            },
          );

    return Semantics(
      label: widget.item.displayName,
      selected: widget.selected,
      button: true,
      child: MouseRegion(
        onEnter: (_) => setState(() => _hovered = true),
        onExit: (_) => setState(() => _hovered = false),
        child: GestureDetector(
          onTap: widget.onTap,
          onLongPress: widget.onLongPress,
          child: ColoredBox(
            color: widget.selected
                ? const Color(0xFF1A2538)
                : surfaces.canvas,
            child: Stack(
              fit: StackFit.expand,
              children: [
                AnimatedPadding(
                  duration: const Duration(milliseconds: 140),
                  curve: Curves.easeOutCubic,
                  padding: EdgeInsets.all(widget.selected ? 10 : 0),
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(
                      widget.selected ? 10 : 0,
                    ),
                    child: mediaContent,
                  ),
                ),
                if (_hovered && !widget.selected)
                  ColoredBox(
                    color: Colors.black.withValues(alpha: 0.14),
                  ),
                if (isVideo)
                  Positioned(
                    right: 6,
                    bottom: 6,
                    child: DecoratedBox(
                      decoration: BoxDecoration(
                        color: Colors.black.withValues(alpha: 0.70),
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 5,
                          vertical: 2,
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            const Icon(
                              Icons.play_arrow_rounded,
                              size: 13,
                              color: Colors.white,
                            ),
                            if (widget.item.durationMs != null &&
                                widget.item.durationMs! > 0) ...[
                              const SizedBox(width: 2),
                              Text(
                                formatCompactDurationMs(
                                  widget.item.durationMs!,
                                ),
                                style: const TextStyle(
                                  color: Colors.white,
                                  fontSize: 10,
                                  fontWeight: FontWeight.w600,
                                ),
                              ),
                            ],
                          ],
                        ),
                      ),
                    ),
                  ),
                if (showCheckbox)
                  Positioned(
                    top: 0,
                    left: 0,
                    child: SelectableCheckboxBadge(
                      key: ValueKey('timeline-check-${widget.item.fileId}'),
                      selected: widget.selected,
                      onTap: widget.onToggleSelect,
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _SelectableCardWrapper extends StatefulWidget {
  const _SelectableCardWrapper({
    super.key,
    required this.fileId,
    required this.selected,
    required this.selectionActive,
    required this.onToggleSelect,
    required this.child,
  });

  final int fileId;
  final bool selected;
  final bool selectionActive;
  final VoidCallback onToggleSelect;
  final Widget child;

  @override
  State<_SelectableCardWrapper> createState() => _SelectableCardWrapperState();
}

class _SelectableCardWrapperState extends State<_SelectableCardWrapper> {
  bool _hovered = false;

  @override
  Widget build(BuildContext context) {
    final showCheckbox = widget.selectionActive || widget.selected || _hovered;
    return MouseRegion(
      onEnter: (_) => setState(() => _hovered = true),
      onExit: (_) => setState(() => _hovered = false),
      child: GestureDetector(
        onLongPress: widget.onToggleSelect,
        child: Stack(
          fit: StackFit.expand,
          children: [
            AnimatedContainer(
              duration: const Duration(milliseconds: 140),
              padding: EdgeInsets.all(widget.selected ? 6 : 0),
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(14),
                border: widget.selected
                    ? Border.all(
                        color: SelectableCheckboxBadge.selectedBlue,
                        width: 2,
                      )
                    : null,
              ),
              child: widget.child,
            ),
            if (showCheckbox)
              Positioned(
                top: 2,
                left: 2,
                child: SelectableCheckboxBadge(
                  key: ValueKey('timeline-check-${widget.fileId}'),
                  selected: widget.selected,
                  onTap: widget.onToggleSelect,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

class _MonthHeaderDelegate extends SliverPersistentHeaderDelegate {
  _MonthHeaderDelegate({
    required this.title,
    required this.count,
    required this.backgroundColor,
    required this.hairline,
  });

  final String title;
  final int count;
  final Color backgroundColor;
  final Color hairline;

  @override
  double get minExtent => 44;

  @override
  double get maxExtent => 44;

  @override
  Widget build(
    BuildContext context,
    double shrinkOffset,
    bool overlapsContent,
  ) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: NexusTokens.spaceLg),
      alignment: Alignment.centerLeft,
      decoration: BoxDecoration(
        color: backgroundColor,
        border: Border(bottom: BorderSide(color: hairline)),
      ),
      child: Row(
        children: [
          Text(
            title,
            style: Theme.of(context).textTheme.titleSmall?.copyWith(
                  fontWeight: FontWeight.w700,
                ),
          ),
          const SizedBox(width: 8),
          Text(
            '$count',
            style: Theme.of(context).textTheme.labelSmall,
          ),
        ],
      ),
    );
  }

  @override
  bool shouldRebuild(covariant _MonthHeaderDelegate oldDelegate) =>
      oldDelegate.title != title ||
      oldDelegate.count != count ||
      oldDelegate.backgroundColor != backgroundColor;
}
