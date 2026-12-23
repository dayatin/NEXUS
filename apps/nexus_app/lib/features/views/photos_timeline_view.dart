import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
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

/// Chronological Photos & Media Timeline with sticky `Month Year` headers,
/// responsive grid cards, and orientation/resolution filter chips (`Subphase 3.2.1`).
class PhotosTimelineView extends StatefulWidget {
  const PhotosTimelineView({
    super.key,
    required this.repository,
    this.rootIds = const [],
  });

  final NexusEngineRepository repository;
  final List<String> rootIds;

  @override
  State<PhotosTimelineView> createState() => _PhotosTimelineViewState();
}

class _PhotosTimelineViewState extends State<PhotosTimelineView> {
  List<MediaTimelineBucketDto> _buckets = const [];
  List<RootDto> _roots = const [];
  bool _loading = false;
  Object? _error;
  _OrientationFilter _orientation = _OrientationFilter.all;
  _ResolutionFilter _resolution = _ResolutionFilter.any;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  @override
  void didUpdateWidget(covariant PhotosTimelineView oldWidget) {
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
      final buckets = await widget.repository.listMediaTimeline(
        rootIds: widget.rootIds,
        mediaType: 'images',
      );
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
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  bool _matchesFilters(MediaTimelineItemDto item) {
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

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(
            horizontal: NexusTokens.spaceLg,
            vertical: NexusTokens.spaceSm,
          ),
          child: Wrap(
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
                  onSelected: (_) => setState(() => _orientation = val),
                ),
              const SizedBox(width: 8),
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
            ],
          ),
        ),
        if (_loading) const LinearProgressIndicator(minHeight: 2),
        Divider(height: 1, color: surfaces.hairline),
        Expanded(
          child: _error != null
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
                  ? const NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.photo_library_outlined,
                      title: 'No photos match',
                      description:
                          'Adjust orientation/resolution filters or index more image folders.',
                      badgeLabel: '0 photos',
                    )
                  : CustomScrollView(
                      slivers: [
                        for (final bucket in filteredBuckets)
                          SliverMainAxisGroup(
                            slivers: [
                              SliverPersistentHeader(
                                pinned: true,
                                delegate: _MonthHeaderDelegate(
                                  title: _formatMonthHeader(bucket.monthKey),
                                  count: bucket.items.length,
                                  backgroundColor: surfaces.canvas.withValues(alpha: 0.94),
                                  hairline: surfaces.hairline,
                                ),
                              ),
                              SliverPadding(
                                padding: const EdgeInsets.all(NexusTokens.spaceLg),
                                sliver: SliverGrid(
                                  gridDelegate:
                                      const SliverGridDelegateWithMaxCrossAxisExtent(
                                    maxCrossAxisExtent: 250,
                                    mainAxisSpacing: 14,
                                    crossAxisSpacing: 14,
                                    childAspectRatio: 1.05,
                                  ),
                                  delegate: SliverChildBuilderDelegate(
                                    (context, index) {
                                      final item = bucket.items[index];
                                      final hit = item.toSearchHit();
                                      return VisualFileCard(
                                        key: ValueKey('timeline-img-${item.fileId}'),
                                        hit: hit,
                                        roots: _roots,
                                        repository: widget.repository,
                                        icon: Icons.image_outlined,
                                        onPreview: () => showNexusFilePreview(
                                          context,
                                          repository: widget.repository,
                                          fileId: item.fileId,
                                          displayName: item.displayName,
                                          relPath: item.relPath,
                                          rootId: item.rootId,
                                          ext: item.ext,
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
      ],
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
