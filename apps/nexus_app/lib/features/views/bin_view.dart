import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import 'connected_views.dart' show formatBytes;

String _formatTrashedDate(int epochMs) {
  if (epochMs <= 0) return 'Unknown date';
  final dt = DateTime.fromMillisecondsSinceEpoch(epochMs);
  final mm = dt.month.toString().padLeft(2, '0');
  final dd = dt.day.toString().padLeft(2, '0');
  return '${dt.year}-$mm-$dd';
}

/// Recoverable NEXUS Recycle Bin view (`Subphase 8.1.2`).
///
/// Lists items moved to `%LOCALAPPDATA%\NEXUS\trash` via manifest sidecars,
/// allows 1-click root-contained restoration back to their original folder, and
/// gates permanent deletion (`Empty Bin`) behind an explicit confirmation modal.
class BinView extends StatefulWidget {
  const BinView({
    super.key,
    required this.repository,
    this.onBack,
  });

  final NexusEngineRepository repository;
  final VoidCallback? onBack;

  @override
  State<BinView> createState() => _BinViewState();
}

class _BinViewState extends State<BinView> {
  List<BinItemDto> _items = const [];
  List<RootDto> _roots = const [];
  bool _loading = false;
  bool _busy = false;
  Object? _error;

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
        widget.repository.listBinItems(),
        widget.repository.listRoots().catchError((_) => const <RootDto>[]),
      ]);
      if (!mounted) return;
      setState(() {
        _items = results[0] as List<BinItemDto>;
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

  Future<void> _restore(BinItemDto item) async {
    setState(() => _busy = true);
    try {
      await widget.repository.restoreBinItem(item.binId);
      if (!mounted) return;
      setState(() {
        _items = _items.where((e) => e.binId != item.binId).toList(growable: false);
        _busy = false;
      });
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Restored ${item.displayName}')),
      );
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Restore failed: $e')),
      );
    }
  }

  Future<void> _confirmEmptyBin() async {
    if (_items.isEmpty) return;
    final totalBytes = _items.fold<int>(0, (acc, i) => acc + i.sizeBytes);
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Empty Recycle Bin?'),
        content: Text(
          'Permanently delete ${_items.length} '
          '${_items.length == 1 ? 'item' : 'items'} '
          '(${formatBytes(totalBytes)}) from NEXUS Trash? '
          'This action cannot be undone.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            key: const ValueKey('bin-empty-confirm'),
            style: FilledButton.styleFrom(
              backgroundColor: Theme.of(ctx).colorScheme.error,
              foregroundColor: Theme.of(ctx).colorScheme.onError,
            ),
            onPressed: () => Navigator.of(ctx).pop(true),
            child: const Text('Delete permanently'),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;
    setState(() => _busy = true);
    try {
      final token = 'APPROVE-EMPTY-BIN:${DateTime.now().millisecondsSinceEpoch}';
      final res = await widget.repository.emptyBin(token);
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            'Permanently deleted ${res.deletedCount} items '
            '(${formatBytes(res.reclaimedBytes)} reclaimed).',
          ),
        ),
      );
      _load();
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Empty Bin failed: $e')),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final totalBytes = _items.fold<int>(0, (acc, i) => acc + i.sizeBytes);

    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.delete_outline_rounded,
        title: 'Engine unlinked',
        description:
            'Recycle Bin recovery requires a linked Rust engine.',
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
                  key: const ValueKey('bin-back-button'),
                  icon: const Icon(Icons.arrow_back_rounded),
                  tooltip: 'Back to Gallery',
                  onPressed: widget.onBack,
                ),
              Icon(
                Icons.delete_outline_rounded,
                size: 20,
                color: surfaces.accentPrimary,
              ),
              const SizedBox(width: 8),
              Text(
                'Bin',
                style: Theme.of(context).textTheme.titleMedium?.copyWith(
                      fontWeight: FontWeight.w600,
                    ),
              ),
              const SizedBox(width: 10),
              if (_items.isNotEmpty)
                Text(
                  '${_items.length} ${_items.length == 1 ? 'item' : 'items'} · ${formatBytes(totalBytes)}',
                  style: Theme.of(context)
                      .textTheme
                      .bodySmall
                      ?.copyWith(color: scheme.onSurfaceVariant),
                ),
              const Spacer(),
              if (_items.isNotEmpty)
                OutlinedButton.icon(
                  key: const ValueKey('bin-empty-button'),
                  onPressed: _busy ? null : _confirmEmptyBin,
                  icon: Icon(
                    Icons.delete_forever_outlined,
                    size: 18,
                    color: scheme.error,
                  ),
                  label: Text(
                    'Empty bin',
                    style: TextStyle(color: scheme.error),
                  ),
                ),
              const SizedBox(width: 6),
              IconButton(
                tooltip: 'Refresh',
                icon: const Icon(Icons.refresh_rounded, size: 20),
                onPressed: _loading || _busy ? null : _load,
              ),
            ],
          ),
        ),
        if (_loading || _busy) const LinearProgressIndicator(minHeight: 2),
        Expanded(
          child: _error != null
              ? Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text('Bin load error: $_error'),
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
                      icon: Icons.delete_outline_rounded,
                      title: 'Recycle Bin is empty',
                      description:
                          'Files moved to NEXUS Trash during cleanup appear here for safe 1-click recovery.',
                    )
                  : ListView.separated(
                      padding: const EdgeInsets.all(NexusTokens.spaceLg),
                      itemCount: _items.length,
                      separatorBuilder: (_, _) => const SizedBox(height: 8),
                      itemBuilder: (context, index) {
                        final item = _items[index];
                        final friendly = formatFriendlyPath(
                          '${item.rootId}/${item.relPath}',
                          _roots,
                        );
                        return Container(
                          key: ValueKey('bin-item-${item.binId}'),
                          decoration: BoxDecoration(
                            color: surfaces.surface,
                            borderRadius: BorderRadius.circular(12),
                            border: Border.all(color: surfaces.hairline),
                          ),
                          child: ListTile(
                            leading: Icon(
                              item.existsOnDisk
                                  ? Icons.restore_from_trash_outlined
                                  : Icons.warning_amber_rounded,
                              color: item.existsOnDisk
                                  ? surfaces.accentPrimary
                                  : scheme.error,
                            ),
                            title: Text(
                              item.displayName,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(fontWeight: FontWeight.w600),
                            ),
                            subtitle: Text(
                              '${formatBytes(item.sizeBytes)} · '
                              '${_formatTrashedDate(item.trashedAtMs)} · '
                              '$friendly'
                              '${item.existsOnDisk ? '' : ' (payload missing)'}',
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(color: scheme.onSurfaceVariant),
                            ),
                            trailing: FilledButton.tonalIcon(
                              key: ValueKey('bin-restore-${item.binId}'),
                              onPressed: (_busy || !item.existsOnDisk)
                                  ? null
                                  : () => _restore(item),
                              icon: const Icon(Icons.restore_rounded, size: 17),
                              label: const Text('Restore'),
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
