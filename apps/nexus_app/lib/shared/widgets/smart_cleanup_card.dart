import 'package:flutter/material.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/nexus_glass_card.dart';

/// Storage Studio "Free Up Space" card (`Subphase 15.1.1` & `15.1.2`).
///
/// Summarizes exact SHA-256 duplicates, large videos (`>= 500 MiB`), and
/// detected screenshots returned by `getSmartCleanupSummary`. Cleanup is strictly
/// approval-gated: moving selected items uses `CleanupMode.recycleBin` by
/// default with an explicit approval token, records an `audit_log` entry, and
/// links directly to `BinView` for lossless restore. Zero auto-deletion.
class SmartCleanupCard extends StatefulWidget {
  const SmartCleanupCard({
    super.key,
    required this.repository,
    this.onOpenDuplicates,
    this.onOpenSizeExplorer,
    this.onOpenBin,
    this.onCleanupCompleted,
    this.formatBytes,
  });

  final NexusEngineRepository repository;
  final VoidCallback? onOpenDuplicates;
  final VoidCallback? onOpenSizeExplorer;
  final VoidCallback? onOpenBin;
  final VoidCallback? onCleanupCompleted;
  final String Function(int bytes)? formatBytes;

  @override
  State<SmartCleanupCard> createState() => _SmartCleanupCardState();
}

class _SmartCleanupCardState extends State<SmartCleanupCard> {
  bool _loading = false;
  bool _busy = false;
  Object? _error;
  SmartCleanupSummaryDto? _summary;
  String? _expandedBucket;
  final Set<int> _selectedIds = <int>{};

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
      final validIds = <int>{
        for (final i in summary.largeVideos) i.fileId,
        for (final i in summary.screenshots) i.fileId,
      };
      setState(() {
        _summary = summary;
        _selectedIds.removeWhere((id) => !validIds.contains(id));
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

  Future<void> _confirmMoveToBin(List<SmartCleanupItemDto> selectedItems) async {
    if (selectedItems.isEmpty || _busy) return;
    final totalBytes =
        selectedItems.fold<int>(0, (acc, item) => acc + item.sizeBytes);
    var confirmedCheck = false;
    var submitting = false;

    final result = await showDialog<CleanupResultDto>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDialogState) => AlertDialog(
          title: const Text('Move to Recycle Bin?'),
          content: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 440),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Move ${selectedItems.length} '
                  '${selectedItems.length == 1 ? 'file' : 'files'} '
                  '(${_fmt(totalBytes)}) to NEXUS Recycle Bin. Every action is '
                  'logged in the audit trail and can be restored to its original path.',
                ),
                const SizedBox(height: 12),
                CheckboxListTile(
                  key: const Key('cleanup-approve-checkbox'),
                  contentPadding: EdgeInsets.zero,
                  value: confirmedCheck,
                  onChanged: submitting
                      ? null
                      : (v) => setDialogState(() => confirmedCheck = v ?? false),
                  title: const Text(
                    'I approve moving these files to the recoverable Recycle Bin.',
                  ),
                  controlAffinity: ListTileControlAffinity.leading,
                ),
              ],
            ),
          ),
          actions: [
            TextButton(
              onPressed: submitting ? null : () => Navigator.of(ctx).pop(),
              child: const Text('Cancel'),
            ),
            FilledButton.icon(
              key: const Key('cleanup-confirm-recycle'),
              onPressed: (!confirmedCheck || submitting)
                  ? null
                  : () async {
                      setDialogState(() => submitting = true);
                      final stamp = DateTime.now().millisecondsSinceEpoch;
                      try {
                        final res =
                            await widget.repository.executeApprovedCleanup(
                          fileIds: selectedItems
                              .map((e) => e.fileId)
                              .toList(growable: false),
                          mode: CleanupMode.recycleBin,
                          approvalToken: 'APPROVE-RECYCLE:$stamp',
                        );
                        if (!ctx.mounted) return;
                        Navigator.of(ctx).pop(res);
                      } catch (e) {
                        if (!ctx.mounted) return;
                        setDialogState(() => submitting = false);
                        ScaffoldMessenger.of(ctx).showSnackBar(
                          SnackBar(content: Text('Cleanup failed: $e')),
                        );
                      }
                    },
              icon: submitting
                  ? const SizedBox(
                      width: 14,
                      height: 14,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Icon(Icons.restore_from_trash_outlined, size: 18),
              label: const Text('Move to Bin'),
            ),
          ],
        ),
      ),
    );

    if (result == null || !mounted) return;
    final failSuffix =
        result.failed.isEmpty ? '' : ' · ${result.failed.length} failed';
    setState(() {
      _selectedIds.removeAll(result.removedFileIds);
      _busy = false;
    });
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          'Moved ${result.removedFileIds.length} '
          '${result.removedFileIds.length == 1 ? 'file' : 'files'} to Bin · '
          '${_fmt(result.reclaimedBytes)} reclaimable$failSuffix',
        ),
        action: widget.onOpenBin == null
            ? null
            : SnackBarAction(
                label: 'Open Bin',
                onPressed: widget.onOpenBin!,
              ),
      ),
    );
    await _load();
    widget.onCleanupCompleted?.call();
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
                          ? 'Approval-gated Recycle Bin cleanup — nothing is deleted automatically.'
                          : '${_fmt(summary.totalReviewableBytes)} reviewable · nothing is deleted automatically',
                      style: Theme.of(context).textTheme.bodySmall?.copyWith(
                            color: scheme.onSurfaceVariant,
                          ),
                    ),
                  ],
                ),
              ),
              if (widget.onOpenBin != null)
                TextButton.icon(
                  key: const Key('cleanup-open-bin'),
                  onPressed: widget.onOpenBin,
                  icon: const Icon(Icons.delete_outline, size: 16),
                  label: const Text('Open Bin'),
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
                        : (_expandedBucket == 'large_videos' ? 'Hide' : 'Select'),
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
                        : (_expandedBucket == 'screenshots' ? 'Hide' : 'Select'),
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
              'Default cleanup moves approved files to NEXUS Recycle Bin with audit logging for lossless restore.',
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
    final preview = items.take(20).toList(growable: false);
    final selectedItems = items
        .where((item) => _selectedIds.contains(item.fileId))
        .toList(growable: false);
    final selectedBytes =
        selectedItems.fold<int>(0, (acc, item) => acc + item.sizeBytes);
    final allSelected =
        preview.isNotEmpty && preview.every((e) => _selectedIds.contains(e.fileId));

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
            child: Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 8,
              runSpacing: 6,
              children: [
                Text(
                  items.length > preview.length
                      ? '$title (top ${preview.length} of ${items.length})'
                      : title,
                  style: Theme.of(context).textTheme.labelLarge,
                ),
                TextButton(
                  key: const Key('cleanup-select-all'),
                  onPressed: () => setState(() {
                    if (allSelected) {
                      _selectedIds.removeAll(preview.map((e) => e.fileId));
                    } else {
                      _selectedIds.addAll(preview.map((e) => e.fileId));
                    }
                  }),
                  child: Text(allSelected ? 'Clear selection' : 'Select shown'),
                ),
                FilledButton.tonalIcon(
                  key: const Key('cleanup-move-selected'),
                  onPressed: selectedItems.isEmpty
                      ? null
                      : () => _confirmMoveToBin(selectedItems),
                  icon: const Icon(Icons.restore_from_trash_outlined, size: 16),
                  label: Text(
                    selectedItems.isEmpty
                        ? 'Move to Bin'
                        : 'Move ${selectedItems.length} (${_fmt(selectedBytes)}) to Bin',
                  ),
                ),
              ],
            ),
          ),
          for (final item in preview)
            CheckboxListTile(
              key: Key('cleanup-item-${item.fileId}'),
              dense: true,
              controlAffinity: ListTileControlAffinity.leading,
              contentPadding: const EdgeInsets.symmetric(horizontal: 4),
              value: _selectedIds.contains(item.fileId),
              onChanged: (checked) => setState(() {
                if (checked ?? false) {
                  _selectedIds.add(item.fileId);
                } else {
                  _selectedIds.remove(item.fileId);
                }
              }),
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
              secondary: Text(
                _fmt(item.sizeBytes),
                style: Theme.of(context).textTheme.labelMedium,
              ),
            ),
        ],
      ),
    );
  }
}
