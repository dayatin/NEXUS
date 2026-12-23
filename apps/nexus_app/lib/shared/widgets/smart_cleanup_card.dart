import 'package:flutter/material.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/nexus_glass_card.dart';

/// Storage Studio "Free Up Space" overview card (`Subphase 15.1.1`).
///
/// Summarizes exact SHA-256 duplicates, large videos (`>= 500 MiB`), and
/// detected screenshots returned by `getSmartCleanupSummary`. Strictly
/// read-only in this subphase — zero files are deleted or moved automatically.
class SmartCleanupCard extends StatefulWidget {
  const SmartCleanupCard({
    super.key,
    required this.repository,
    this.onOpenDuplicates,
    this.onOpenSizeExplorer,
    this.formatBytes,
  });

  final NexusEngineRepository repository;
  final VoidCallback? onOpenDuplicates;
  final VoidCallback? onOpenSizeExplorer;
  final String Function(int bytes)? formatBytes;

  @override
  State<SmartCleanupCard> createState() => _SmartCleanupCardState();
}

class _SmartCleanupCardState extends State<SmartCleanupCard> {
  bool _loading = false;
  Object? _error;
  SmartCleanupSummaryDto? _summary;
  String? _expandedBucket;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final summary = await widget.repository.getSmartCleanupSummary();
      if (!mounted) return;
      setState(() {
        _summary = summary;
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

  String _fmt(int bytes) {
    final custom = widget.formatBytes;
    if (custom != null) return custom(bytes);
    if (bytes < 1024) return '$bytes B';
    const units = ['KiB', 'MiB', 'GiB', 'TiB'];
    var val = bytes / 1024.0;
    var idx = 0;
    while (val >= 1024.0 && idx < units.length - 1) {
      val /= 1024.0;
      idx++;
    }
    return '${val >= 10 ? val.toStringAsFixed(1) : val.toStringAsFixed(2)} ${units[idx]}';
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return const SizedBox.shrink();
    }

    final scheme = Theme.of(context).colorScheme;
    final summary = _summary;

    return NexusGlassCard(
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.cleaning_services_outlined, color: scheme.primary, size: 20),
              const SizedBox(width: 8),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Free Up Space',
                      style: Theme.of(context).textTheme.titleMedium,
                    ),
                    Text(
                      summary == null
                          ? 'Reviewable cleanup candidates — nothing is deleted automatically.'
                          : '${_fmt(summary.totalReviewableBytes)} reviewable · nothing is deleted automatically',
                      style: Theme.of(context).textTheme.bodySmall?.copyWith(
                            color: scheme.onSurfaceVariant,
                          ),
                    ),
                  ],
                ),
              ),
              IconButton(
                tooltip: 'Refresh Free Up Space',
                onPressed: _loading ? null : _load,
                icon: const Icon(Icons.refresh, size: 18),
              ),
            ],
          ),
          const SizedBox(height: NexusTokens.spaceMd),
          if (_loading && summary == null)
            const Padding(
              padding: EdgeInsets.symmetric(vertical: 12),
              child: LinearProgressIndicator(),
            )
          else if (_error != null)
            Row(
              children: [
                Icon(Icons.error_outline, color: scheme.error, size: 18),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'Could not load smart cleanup summary: $_error',
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.error,
                        ),
                  ),
                ),
              ],
            )
          else if (summary != null) ...[
            if (summary.totalReviewableBytes == 0 &&
                summary.largeVideos.isEmpty &&
                summary.screenshots.isEmpty)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 8),
                child: Text(
                  'No exact duplicates, >500 MB videos, or screenshots detected.',
                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                        color: scheme.onSurfaceVariant,
                      ),
                ),
              )
            else
              Wrap(
                spacing: 12,
                runSpacing: 12,
                children: [
                  _bucketTile(
                    context,
                    key: const Key('cleanup-bucket-duplicates'),
                    icon: Icons.file_copy_outlined,
                    title: 'Exact Duplicates',
                    subtitle: 'SHA-256 identical copies',
                    sizeLabel: _fmt(summary.duplicateReclaimableBytes),
                    actionLabel: widget.onOpenDuplicates != null ? 'Review' : null,
                    onTap: widget.onOpenDuplicates,
                  ),
                  _bucketTile(
                    context,
                    key: const Key('cleanup-bucket-large-videos'),
                    icon: Icons.movie_outlined,
                    title: 'Large Videos (>500 MB)',
                    subtitle:
                        '${summary.largeVideos.length} ${summary.largeVideos.length == 1 ? 'video' : 'videos'}',
                    sizeLabel: _fmt(summary.largeVideosBytes),
                    selected: _expandedBucket == 'large_videos',
                    actionLabel: summary.largeVideos.isEmpty
                        ? null
                        : (_expandedBucket == 'large_videos' ? 'Hide' : 'Preview'),
                    onTap: summary.largeVideos.isEmpty
                        ? widget.onOpenSizeExplorer
                        : () => setState(() {
                              _expandedBucket = _expandedBucket == 'large_videos'
                                  ? null
                                  : 'large_videos';
                            }),
                  ),
                  _bucketTile(
                    context,
                    key: const Key('cleanup-bucket-screenshots'),
                    icon: Icons.screenshot_outlined,
                    title: 'Screenshots',
                    subtitle:
                        '${summary.screenshots.length} ${summary.screenshots.length == 1 ? 'image' : 'images'}',
                    sizeLabel: _fmt(summary.screenshotsBytes),
                    selected: _expandedBucket == 'screenshots',
                    actionLabel: summary.screenshots.isEmpty
                        ? null
                        : (_expandedBucket == 'screenshots' ? 'Hide' : 'Preview'),
                    onTap: summary.screenshots.isEmpty
                        ? null
                        : () => setState(() {
                              _expandedBucket = _expandedBucket == 'screenshots'
                                  ? null
                                  : 'screenshots';
                            }),
                  ),
                ],
              ),
            if (_expandedBucket == 'large_videos' &&
                summary.largeVideos.isNotEmpty) ...[
              const SizedBox(height: NexusTokens.spaceMd),
              _itemsPreviewList(
                context,
                title: 'Large Videos (>500 MB)',
                items: summary.largeVideos,
              ),
            ] else if (_expandedBucket == 'screenshots' &&
                summary.screenshots.isNotEmpty) ...[
              const SizedBox(height: NexusTokens.spaceMd),
              _itemsPreviewList(
                context,
                title: 'Detected Screenshots',
                items: summary.screenshots,
              ),
            ],
            const SizedBox(height: NexusTokens.spaceSm),
            Text(
              'Blur analysis runs on decoded pixel buffers only; Recycle Bin cleanup approval lands in the next step.',
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _bucketTile(
    BuildContext context, {
    required Key key,
    required IconData icon,
    required String title,
    required String subtitle,
    required String sizeLabel,
    String? actionLabel,
    bool selected = false,
    VoidCallback? onTap,
  }) {
    final scheme = Theme.of(context).colorScheme;
    return SizedBox(
      key: key,
      width: 240,
      child: Material(
        color: selected
            ? scheme.primaryContainer.withValues(alpha: 0.45)
            : scheme.surfaceContainerHighest.withValues(alpha: 0.45),
        borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
        child: InkWell(
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceMd),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Icon(icon, size: 18, color: scheme.primary),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        title,
                        style: Theme.of(context).textTheme.titleSmall,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Text(
                  sizeLabel,
                  style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                        fontWeight: FontWeight.w600,
                      ),
                ),
                const SizedBox(height: 2),
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        subtitle,
                        style: Theme.of(context).textTheme.bodySmall?.copyWith(
                              color: scheme.onSurfaceVariant,
                            ),
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    if (actionLabel != null)
                      Text(
                        actionLabel,
                        style: Theme.of(context).textTheme.labelMedium?.copyWith(
                              color: scheme.primary,
                            ),
                      ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _itemsPreviewList(
    BuildContext context, {
    required String title,
    required List<SmartCleanupItemDto> items,
  }) {
    final scheme = Theme.of(context).colorScheme;
    final preview = items.take(8).toList(growable: false);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(NexusTokens.spaceSm),
      decoration: BoxDecoration(
        color: scheme.surfaceContainerHighest.withValues(alpha: 0.3),
        borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
        border: Border.all(color: scheme.outlineVariant),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
            child: Text(
              items.length > preview.length
                  ? '$title (showing top ${preview.length} of ${items.length})'
                  : title,
              style: Theme.of(context).textTheme.labelLarge,
            ),
          ),
          for (final item in preview)
            ListTile(
              dense: true,
              contentPadding: const EdgeInsets.symmetric(horizontal: 8),
              leading: Icon(
                item.reason.contains('video')
                    ? Icons.movie_outlined
                    : Icons.screenshot_outlined,
                size: 18,
              ),
              title: Text(
                item.displayName,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              subtitle: Text(
                item.relPath,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              trailing: Text(
                _fmt(item.sizeBytes),
                style: Theme.of(context).textTheme.labelMedium,
              ),
            ),
        ],
      ),
    );
  }
}
