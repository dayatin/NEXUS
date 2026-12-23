import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../../shared/widgets/scaled_thumb_image.dart';
import 'connected_views.dart' show formatBytes, formatTimestampUtc;

/// Side-by-side Exact (SHA-256) + Visual (`dHash`) Duplicate Studio (`Subphases 4.1.2–4.1.3`).
///
/// Cleanup execution is strictly approval-gated (`RecycleBin` default, `PermanentDelete`
/// explicit opt-in), root-contained, and recorded in SQLite `audit_log`.
class DuplicateStudioView extends StatefulWidget {
  const DuplicateStudioView({
    super.key,
    required this.repository,
    this.onOpenBin,
  });

  final NexusEngineRepository repository;
  final VoidCallback? onOpenBin;

  @override
  State<DuplicateStudioView> createState() => _DuplicateStudioViewState();
}

class _DuplicateStudioViewState extends State<DuplicateStudioView> {
  List<DuplicateClusterDto> _clusters = const [];
  List<RootDto> _roots = const [];
  final Map<int, ThumbnailDto?> _thumbs = <int, ThumbnailDto?>{};
  final Set<int> _thumbRequested = <int>{};
  final Set<String> _expandedClusterIds = <String>{};
  final Set<int> _selectedFileIds = <int>{};

  bool _includeVisual = true;
  bool _loading = false;
  NexusError? _error;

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
      final results = await Future.wait([
        widget.repository.listDuplicateClusters(
          includeVisual: _includeVisual,
          hammingThreshold: 8,
        ),
        widget.repository.listRoots().catchError((_) => const <RootDto>[]),
      ]);
      if (!mounted) return;
      final clusters = results[0] as List<DuplicateClusterDto>;
      final roots = results[1] as List<RootDto>;
      final validIds = <int>{
        for (final c in clusters)
          for (final f in c.files) f.id,
      };
      setState(() {
        _clusters = clusters;
        _roots = roots;
        _selectedFileIds.removeWhere((id) => !validIds.contains(id));
        if (_expandedClusterIds.isEmpty) {
          for (final c in clusters.take(clusters.length <= 5 ? clusters.length : 3)) {
            _expandedClusterIds.add(c.clusterId);
          }
        }
        _loading = false;
      });
      for (final c in clusters) {
        if (_expandedClusterIds.contains(c.clusterId)) {
          _ensureThumbsForCluster(c);
        }
      }
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e is NexusError
            ? e
            : NexusError(
                code: NexusErrorCode.internal,
                message: e.toString(),
                retryable: true,
              );
        _loading = false;
      });
    }
  }

  void _ensureThumbsForCluster(DuplicateClusterDto cluster) {
    for (final file in cluster.files) {
      if (_thumbRequested.contains(file.id)) continue;
      _thumbRequested.add(file.id);
      widget.repository
          .getOrGenerateThumbnail(file.id, maxPx: 256)
          .then((thumb) {
        if (!mounted) return;
        setState(() => _thumbs[file.id] = thumb);
      }).catchError((_) {
        if (!mounted) return;
        setState(() => _thumbs[file.id] = null);
      });
    }
  }

  void _toggleClusterExpanded(DuplicateClusterDto cluster) {
    setState(() {
      if (_expandedClusterIds.contains(cluster.clusterId)) {
        _expandedClusterIds.remove(cluster.clusterId);
      } else {
        _expandedClusterIds.add(cluster.clusterId);
        _ensureThumbsForCluster(cluster);
      }
    });
  }

  void _toggleFileSelection(int fileId) {
    setState(() {
      if (!_selectedFileIds.add(fileId)) {
        _selectedFileIds.remove(fileId);
      }
    });
  }

  /// Select every file in each cluster except the single keeper chosen by [compare].
  void _applySmartSelection(int Function(FileRef a, FileRef b) compareKeeperFirst) {
    final next = <int>{};
    for (final cluster in _clusters) {
      if (cluster.files.length < 2) continue;
      final sorted = [...cluster.files]..sort(compareKeeperFirst);
      final keepId = sorted.first.id;
      for (final file in cluster.files) {
        if (file.id != keepId) {
          next.add(file.id);
        }
      }
    }
    setState(() {
      _selectedFileIds
        ..clear()
        ..addAll(next);
    });
  }

  void _keepNewest() {
    _applySmartSelection((a, b) {
      final byTime = b.mtimeMs.compareTo(a.mtimeMs);
      if (byTime != 0) return byTime;
      return a.id.compareTo(b.id);
    });
  }

  void _keepHighestResolution() {
    int pixelArea(FileRef f) {
      final t = _thumbs[f.id];
      if (t?.width != null && t?.height != null) {
        return t!.width! * t.height!;
      }
      return -1;
    }

    _applySmartSelection((a, b) {
      final byArea = pixelArea(b).compareTo(pixelArea(a));
      if (byArea != 0) return byArea;
      final bySize = b.sizeBytes.compareTo(a.sizeBytes);
      if (bySize != 0) return bySize;
      return a.id.compareTo(b.id);
    });
  }

  void _keepShortestPath() {
    _applySmartSelection((a, b) {
      final byLen = a.relPath.length.compareTo(b.relPath.length);
      if (byLen != 0) return byLen;
      final byName = a.relPath.compareTo(b.relPath);
      if (byName != 0) return byName;
      return a.id.compareTo(b.id);
    });
  }

  int get _selectedReclaimableBytes {
    var total = 0;
    final seen = <int>{};
    for (final c in _clusters) {
      for (final f in c.files) {
        if (_selectedFileIds.contains(f.id) && seen.add(f.id)) {
          total += f.sizeBytes;
        }
      }
    }
    return total;
  }

  int get _clustersWithAllSelected {
    var count = 0;
    for (final c in _clusters) {
      if (c.files.isNotEmpty &&
          c.files.every((f) => _selectedFileIds.contains(f.id))) {
        count++;
      }
    }
    return count;
  }

  Future<void> _showReviewDialog() async {
    final selectedFiles = <FileRef>[];
    final seen = <int>{};
    for (final c in _clusters) {
      for (final f in c.files) {
        if (_selectedFileIds.contains(f.id) && seen.add(f.id)) {
          selectedFiles.add(f);
        }
      }
    }
    final bytes = _selectedReclaimableBytes;
    var mode = CleanupMode.recycleBin;
    var confirmPermanent = false;
    var submitting = false;

    final result = await showDialog<CleanupResultDto>(
      context: context,
      barrierDismissible: false,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDialogState) {
          final isPerm = mode == CleanupMode.permanentDelete;
          final canExecute = !submitting && (!isPerm || confirmPermanent);
          return AlertDialog(
            title: const Text('Review & Approve Cleanup'),
            content: SizedBox(
              width: 480,
              child: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      '${selectedFiles.length} file${selectedFiles.length == 1 ? '' : 's'} selected · ${formatBytes(bytes)} reclaimable.',
                      style: const TextStyle(fontWeight: FontWeight.w600),
                    ),
                    const SizedBox(height: 8),
                    if (_clustersWithAllSelected > 0) ...[
                      Text(
                        'Warning: $_clustersWithAllSelected cluster(s) have all copies selected.',
                        style: TextStyle(color: Theme.of(ctx).colorScheme.error),
                      ),
                      const SizedBox(height: 8),
                    ],
                    SegmentedButton<CleanupMode>(
                      key: const ValueKey('dup-cleanup-mode'),
                      segments: const [
                        ButtonSegment<CleanupMode>(
                          value: CleanupMode.recycleBin,
                          icon: Icon(Icons.restore_from_trash_outlined, size: 16),
                          label: Text('Recoverable Bin'),
                        ),
                        ButtonSegment<CleanupMode>(
                          value: CleanupMode.permanentDelete,
                          icon: Icon(Icons.delete_forever_outlined, size: 16),
                          label: Text('Permanent Delete'),
                        ),
                      ],
                      selected: {mode},
                      onSelectionChanged: submitting
                          ? null
                          : (sel) => setDialogState(() {
                                mode = sel.first;
                                if (mode == CleanupMode.recycleBin) {
                                  confirmPermanent = false;
                                }
                              }),
                    ),
                    const SizedBox(height: 8),
                    Text(
                      isPerm
                          ? 'Files will be permanently removed from disk and cannot be recovered.'
                          : 'Files will be moved into NEXUS recoverable storage and logged to Activity.',
                      style: Theme.of(ctx).textTheme.bodySmall,
                    ),
                    if (isPerm)
                      CheckboxListTile(
                        key: const ValueKey('dup-confirm-permanent'),
                        value: confirmPermanent,
                        contentPadding: EdgeInsets.zero,
                        controlAffinity: ListTileControlAffinity.leading,
                        title: const Text(
                          'I understand permanent deletion cannot be undone.',
                        ),
                        onChanged: submitting
                            ? null
                            : (v) => setDialogState(
                                  () => confirmPermanent = v ?? false,
                                ),
                      ),
                    const SizedBox(height: 10),
                    ConstrainedBox(
                      constraints: const BoxConstraints(maxHeight: 180),
                      child: ListView.builder(
                        shrinkWrap: true,
                        itemCount: selectedFiles.length,
                        itemBuilder: (_, i) {
                          final f = selectedFiles[i];
                          return ListTile(
                            dense: true,
                            contentPadding: EdgeInsets.zero,
                            leading: const Icon(
                              Icons.insert_drive_file_outlined,
                              size: 18,
                            ),
                            title: Text(
                              f.displayName,
                              overflow: TextOverflow.ellipsis,
                            ),
                            subtitle: Text(
                              formatFriendlyPath(
                                '${f.rootId}/${f.relPath}',
                                _roots,
                              ),
                              overflow: TextOverflow.ellipsis,
                            ),
                            trailing: Text(formatBytes(f.sizeBytes)),
                          );
                        },
                      ),
                    ),
                  ],
                ),
              ),
            ),
            actions: [
              TextButton(
                onPressed: submitting ? null : () => Navigator.of(ctx).pop(),
                child: const Text('Cancel'),
              ),
              FilledButton.icon(
                key: const ValueKey('dup-confirm-execute'),
                style: isPerm
                    ? FilledButton.styleFrom(
                        backgroundColor: Theme.of(ctx).colorScheme.error,
                        foregroundColor: Theme.of(ctx).colorScheme.onError,
                      )
                    : null,
                onPressed: !canExecute
                    ? null
                    : () async {
                        setDialogState(() => submitting = true);
                        final stamp = DateTime.now().millisecondsSinceEpoch;
                        final token = isPerm
                            ? 'APPROVE-DELETE:$stamp'
                            : 'APPROVE-RECYCLE:$stamp';
                        try {
                          final res =
                              await widget.repository.executeApprovedCleanup(
                            fileIds: selectedFiles
                                .map((f) => f.id)
                                .toList(growable: false),
                            mode: mode,
                            approvalToken: token,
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
                    : Icon(
                        isPerm
                            ? Icons.delete_forever_outlined
                            : Icons.restore_from_trash_outlined,
                        size: 18,
                      ),
                label: Text(
                  isPerm ? 'Delete Permanently' : 'Move to Recoverable Bin',
                ),
              ),
            ],
          );
        },
      ),
    );

    if (result == null || !mounted) return;
    final failSuffix =
        result.failed.isEmpty ? '' : ' · ${result.failed.length} failed';
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          'Removed ${result.removedFileIds.length} file${result.removedFileIds.length == 1 ? '' : 's'} · ${formatBytes(result.reclaimedBytes)} reclaimed$failSuffix',
        ),
        action: widget.onOpenBin == null
            ? null
            : SnackBarAction(
                label: 'Open Bin',
                onPressed: widget.onOpenBin!,
              ),
      ),
    );
    _selectedFileIds.clear();
    await _load();
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.file_copy_outlined,
        title: 'Engine unlinked',
        description:
            'Connect the local engine to inspect exact SHA-256 and visual duplicate clusters.',
        badgeLabel: 'No mock data shown',
      );
    }

    return Column(
      children: [
        _buildHeaderToolbar(context),
        Expanded(child: _buildBody(context)),
        if (_clusters.isNotEmpty) _buildBottomBar(context),
      ],
    );
  }

  Widget _buildHeaderToolbar(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 10),
      decoration: BoxDecoration(
        color: surfaces.surface,
        border: Border(bottom: BorderSide(color: surfaces.hairline)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.file_copy_outlined, color: surfaces.accentPrimary, size: 20),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Duplicate Studio',
                  style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w600,
                      ),
                ),
              ),
              IconButton(
                tooltip: 'Refresh duplicates',
                onPressed: _loading ? null : _load,
                icon: const Icon(Icons.refresh),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              FilterChip(
                key: const ValueKey('dup-toggle-visual'),
                label: const Text('Include Visual (BMP)'),
                selected: _includeVisual,
                onSelected: (v) {
                  setState(() => _includeVisual = v);
                  _load();
                },
              ),
              OutlinedButton.icon(
                key: const ValueKey('dup-keep-newest'),
                onPressed: _clusters.isEmpty ? null : _keepNewest,
                icon: const Icon(Icons.schedule_outlined, size: 16),
                label: const Text('Keep Newest'),
              ),
              OutlinedButton.icon(
                key: const ValueKey('dup-keep-resolution'),
                onPressed: _clusters.isEmpty ? null : _keepHighestResolution,
                icon: const Icon(Icons.high_quality_outlined, size: 16),
                label: const Text('Keep Highest Resolution'),
              ),
              OutlinedButton.icon(
                key: const ValueKey('dup-keep-shortest'),
                onPressed: _clusters.isEmpty ? null : _keepShortestPath,
                icon: const Icon(Icons.short_text_outlined, size: 16),
                label: const Text('Keep Shortest Path'),
              ),
              if (_selectedFileIds.isNotEmpty)
                TextButton(
                  onPressed: () => setState(_selectedFileIds.clear),
                  child: const Text('Clear Selection'),
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildBody(BuildContext context) {
    if (_loading) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_error != null) {
      return NexusEmptyState(
        kind: NexusStateKind.error,
        icon: Icons.error_outline,
        title: 'Could not scan duplicates',
        description: _error!.message,
        badgeLabel: _error!.code.wireValue,
        actionLabel: 'Retry',
        onAction: _load,
      );
    }
    if (_clusters.isEmpty) {
      return const NexusEmptyState(
        kind: NexusStateKind.empty,
        icon: Icons.verified_outlined,
        title: 'No duplicate clusters found',
        description:
            'Your indexed folders have no exact SHA-256 or visual BMP duplicates right now.',
      );
    }

    return ListView.separated(
      padding: const EdgeInsets.all(16),
      itemCount: _clusters.length,
      separatorBuilder: (_, _) => const SizedBox(height: 12),
      itemBuilder: (ctx, i) => _buildClusterCard(ctx, _clusters[i]),
    );
  }

  Widget _buildClusterCard(BuildContext context, DuplicateClusterDto cluster) {
    final surfaces = NexusSurfaceColors.of(context);
    final expanded = _expandedClusterIds.contains(cluster.clusterId);
    final selectedInCluster =
        cluster.files.where((f) => _selectedFileIds.contains(f.id)).length;
    final allSelected =
        cluster.files.isNotEmpty && selectedInCluster == cluster.files.length;

    return NexusGlassCard(
      key: ValueKey('dup-cluster-${cluster.clusterId}'),
      padding: EdgeInsets.zero,
      enableHoverGlow: false,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          InkWell(
            onTap: () => _toggleClusterExpanded(cluster),
            borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
              child: Row(
                children: [
                  NexusStatusPill(
                    label: cluster.isVisual ? 'Visual' : 'Exact',
                    icon: cluster.isVisual
                        ? Icons.compare_outlined
                        : Icons.fingerprint_outlined,
                    color: cluster.isVisual
                        ? surfaces.accentPrimary
                        : surfaces.accentSecondary,
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Wrap(
                      spacing: 10,
                      runSpacing: 4,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: [
                        Text(
                          '${cluster.files.length} copies',
                          style: Theme.of(context).textTheme.titleSmall,
                        ),
                        Text(
                          '${formatBytes(cluster.reclaimableBytes)} reclaimable',
                          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                color: surfaces.accentPrimary,
                                fontWeight: FontWeight.w600,
                              ),
                        ),
                        if (selectedInCluster > 0)
                          Text(
                            '$selectedInCluster selected',
                            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                  color: allSelected
                                      ? Theme.of(context).colorScheme.error
                                      : surfaces.accentSecondary,
                                  fontWeight: FontWeight.w600,
                                ),
                          ),
                      ],
                    ),
                  ),
                  Icon(
                    expanded ? Icons.expand_less : Icons.expand_more,
                    color: Theme.of(context).colorScheme.onSurfaceVariant,
                  ),
                ],
              ),
            ),
          ),
          if (expanded) ...[
            Divider(height: 1, color: surfaces.hairline),
            Padding(
              padding: const EdgeInsets.all(12),
              child: LayoutBuilder(
                builder: (context, constraints) {
                  final maxW = constraints.maxWidth;
                  final cols = maxW >= 960
                      ? 3
                      : maxW >= 580
                          ? 2
                          : 1;
                  const gap = 12.0;
                  final cardW =
                      cols == 1 ? maxW : (maxW - gap * (cols - 1)) / cols;
                  return Wrap(
                    spacing: gap,
                    runSpacing: gap,
                    children: [
                      for (final file in cluster.files)
                        SizedBox(
                          width: cardW,
                          child: _buildFileCompareTile(context, file),
                        ),
                    ],
                  );
                },
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildFileCompareTile(BuildContext context, FileRef file) {
    final surfaces = NexusSurfaceColors.of(context);
    final selected = _selectedFileIds.contains(file.id);
    final thumb = _thumbs[file.id];
    final hasRes = thumb?.width != null && thumb?.height != null;
    final friendlyPath = formatFriendlyPath('${file.rootId}/${file.relPath}', _roots);

    return NexusGlassCard(
      key: ValueKey('dup-file-${file.id}'),
      selected: selected,
      glowColor: selected
          ? Theme.of(context).colorScheme.error
          : surfaces.accentPrimary,
      padding: const EdgeInsets.all(10),
      onTap: () => _toggleFileSelection(file.id),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          ClipRRect(
            borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
            child: SizedBox(
              height: 108,
              width: double.infinity,
              child: Stack(
                fit: StackFit.expand,
                children: [
                  _buildThumbSurface(context, file, thumb),
                  Positioned(
                    top: 6,
                    left: 6,
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: Colors.black.withValues(alpha: 0.65),
                        borderRadius: BorderRadius.circular(6),
                      ),
                      child: Text(
                        file.ext.isEmpty ? 'FILE' : file.ext.toUpperCase(),
                        style: const TextStyle(
                          color: Colors.white,
                          fontSize: 10,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ),
                  ),
                  if (hasRes)
                    Positioned(
                      bottom: 6,
                      right: 6,
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                        decoration: BoxDecoration(
                          color: Colors.black.withValues(alpha: 0.65),
                          borderRadius: BorderRadius.circular(6),
                        ),
                        child: Text(
                          '${thumb!.width}×${thumb.height}',
                          style: const TextStyle(
                            color: Colors.white,
                            fontSize: 10,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              Checkbox(
                value: selected,
                onChanged: (_) => _toggleFileSelection(file.id),
                materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                visualDensity: VisualDensity.compact,
              ),
              Expanded(
                child: Text(
                  file.displayName,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                        fontWeight: FontWeight.w600,
                      ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 2),
          Text(
            friendlyPath,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
          ),
          const SizedBox(height: 6),
          Row(
            children: [
              Expanded(
                child: Text(
                  '${formatBytes(file.sizeBytes)} · ${formatTimestampUtc(file.mtimeMs)}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              ),
              IconButton(
                tooltip: 'Preview file',
                visualDensity: VisualDensity.compact,
                icon: const Icon(Icons.visibility_outlined, size: 18),
                onPressed: () => showNexusFilePreview(
                  context,
                  repository: widget.repository,
                  fileId: file.id,
                  displayName: file.displayName,
                  relPath: file.relPath,
                  rootId: file.rootId,
                  ext: file.ext,
                ),
              ),
            ],
          ),
          Align(
            alignment: Alignment.centerLeft,
            child: NexusStatusPill(
              label: selected ? 'Selected for cleanup' : 'Keep',
              icon: selected ? Icons.delete_outline : Icons.check_circle_outline,
              color: selected
                  ? Theme.of(context).colorScheme.error
                  : surfaces.accentSecondary,
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildThumbSurface(
    BuildContext context,
    FileRef file,
    ThumbnailDto? thumb,
  ) {
    final surfaces = NexusSurfaceColors.of(context);
    final placeholder = Container(
      color: surfaces.elevated,
      alignment: Alignment.center,
      child: Icon(
        _iconForExt(file.ext),
        size: 36,
        color: surfaces.accentPrimary.withValues(alpha: 0.72),
      ),
    );
    if (thumb == null) return placeholder;
    if (thumb.kind == 'cached') {
      return buildScaledThumbImage(
        path: thumb.cachePath,
        cacheWidth: 256,
        fallback: placeholder,
      );
    }
    if (thumb.kind == 'image_source') {
      return buildScaledThumbImage(
        path: thumb.sourcePath,
        cacheWidth: 256,
        fallback: placeholder,
      );
    }
    return placeholder;
  }

  IconData _iconForExt(String ext) {
    return switch (ext.toLowerCase()) {
      'png' || 'jpg' || 'jpeg' || 'webp' || 'gif' || 'bmp' =>
        Icons.image_outlined,
      'mp4' || 'mov' || 'mkv' || 'webm' => Icons.videocam_outlined,
      'mp3' || 'wav' || 'flac' || 'ogg' => Icons.audio_file_outlined,
      'pdf' || 'doc' || 'docx' || 'odt' || 'txt' || 'md' =>
        Icons.description_outlined,
      _ => Icons.insert_drive_file_outlined,
    };
  }

  Widget _buildBottomBar(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final count = _selectedFileIds.length;
    final reclaimBytes = _selectedReclaimableBytes;
    final allSelectedCount = _clustersWithAllSelected;

    return Container(
      key: const ValueKey('dup-bottom-bar'),
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      decoration: BoxDecoration(
        color: surfaces.elevated,
        border: Border(top: BorderSide(color: surfaces.hairline)),
      ),
      child: Wrap(
        spacing: 12,
        runSpacing: 8,
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          Wrap(
            spacing: 10,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(
                '$count ${count == 1 ? 'file' : 'files'} selected · ${formatBytes(reclaimBytes)} reclaimable',
                style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                      fontWeight: FontWeight.w600,
                    ),
              ),
              if (allSelectedCount > 0)
                NexusStatusPill(
                  label: 'All copies selected',
                  icon: Icons.warning_amber_outlined,
                  color: Theme.of(context).colorScheme.error,
                ),
            ],
          ),
          FilledButton.icon(
            key: const ValueKey('dup-review-cleanup'),
            onPressed: count == 0 ? null : _showReviewDialog,
            icon: const Icon(Icons.cleaning_services_outlined, size: 18),
            label: const Text('Review Cleanup'),
          ),
        ],
      ),
    );
  }
}
