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
import 'connected_views.dart' show formatBytes, formatTimestampUtc;

/// One-click preset filters in [SizeExplorerView] (`Subphase 4.2.1`).
enum SizeExplorerPreset {
  all('all', 'All Files'),
  over1Gb('over_1gb', '> 1 GB'),
  between100MbAnd1Gb('100mb_1gb', '100 MB – 1 GB'),
  under10Kb('under_10kb', '< 10 KB'),
  zeroByte('zero_byte', '0-Byte / Empty'),
  staleOver1Year('stale_1y', 'Stale > 1 Year');

  const SizeExplorerPreset(this.id, this.label);
  final String id;
  final String label;
}

/// Sort orders for [SizeExplorerView].
enum SizeExplorerSort {
  largest('Largest first'),
  smallest('Smallest first'),
  oldest('Oldest first'),
  newest('Newest first');

  const SizeExplorerSort(this.label);
  final String label;
}

const int _oneKb = 1024;
const int _oneMb = 1024 * 1024;
const int _oneGb = 1024 * 1024 * 1024;
const int _oneYearMs = 365 * 24 * 60 * 60 * 1000;

/// Smart Size Explorer wired to `scopedSearch` with 1-click size/age presets (`Subphase 4.2.1`).
class SizeExplorerView extends StatefulWidget {
  const SizeExplorerView({
    super.key,
    required this.repository,
    this.initialRootId,
    this.initialExt,
    this.onClearInitialExt,
  });

  final NexusEngineRepository repository;
  final String? initialRootId;
  final String? initialExt;
  final VoidCallback? onClearInitialExt;

  @override
  State<SizeExplorerView> createState() => _SizeExplorerViewState();
}

class _SizeExplorerViewState extends State<SizeExplorerView> {
  List<RootDto> _roots = const [];
  List<RichSearchHitDto> _hits = const [];
  int _totalHits = 0;

  SizeExplorerPreset _preset = SizeExplorerPreset.all;
  SizeExplorerSort _sort = SizeExplorerSort.largest;
  String? _selectedRootId;
  String? _selectedExt;
  bool _loading = false;
  NexusError? _error;

  @override
  void initState() {
    super.initState();
    _selectedRootId = widget.initialRootId;
    _selectedExt = widget.initialExt?.toLowerCase();
    if (widget.repository.isEngineLinked) {
      _loadRootsAndSearch();
    }
  }

  @override
  void didUpdateWidget(covariant SizeExplorerView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.initialRootId != widget.initialRootId ||
        oldWidget.initialExt != widget.initialExt) {
      _selectedRootId = widget.initialRootId;
      _selectedExt = widget.initialExt?.toLowerCase();
      if (widget.repository.isEngineLinked) {
        _runSearch();
      }
    }
  }

  Future<void> _loadRootsAndSearch() async {
    try {
      final roots = await widget.repository.listRoots();
      if (!mounted) return;
      setState(() => _roots = roots);
    } catch (_) {
      // Keep friendly labels graceful even if roots fail independently.
    }
    await _runSearch();
  }

  ScopedSearchQueryDto _buildQuery() {
    int? minBytes;
    int? maxBytes;
    switch (_preset) {
      case SizeExplorerPreset.all:
      case SizeExplorerPreset.staleOver1Year:
        break;
      case SizeExplorerPreset.over1Gb:
        minBytes = _oneGb;
      case SizeExplorerPreset.between100MbAnd1Gb:
        minBytes = 100 * _oneMb;
        maxBytes = _oneGb;
      case SizeExplorerPreset.under10Kb:
        maxBytes = 10 * _oneKb;
      case SizeExplorerPreset.zeroByte:
        minBytes = 0;
        maxBytes = 0;
    }
    return ScopedSearchQueryDto(
      query: '',
      rootIds: _selectedRootId == null ? const [] : [_selectedRootId!],
      minBytes: minBytes,
      maxBytes: maxBytes,
      limit: 500,
      offset: 0,
    );
  }

  Future<void> _runSearch() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final page = await widget.repository.scopedSearch(_buildQuery());
      if (!mounted) return;
      final nowMs = DateTime.now().millisecondsSinceEpoch;
      final staleCutoffMs = nowMs - _oneYearMs;
      var items = page.hits.toList(growable: true);

      if (_selectedExt != null && _selectedExt!.isNotEmpty) {
        items = items
            .where((h) => h.ext.toLowerCase() == _selectedExt)
            .toList(growable: true);
      }
      if (_preset == SizeExplorerPreset.staleOver1Year) {
        items = items
            .where((h) => h.mtimeMs > 0 && h.mtimeMs < staleCutoffMs)
            .toList(growable: true);
      }

      _sortItems(items);
      setState(() {
        _hits = items;
        _totalHits = page.totalHits;
        _loading = false;
      });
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

  void _sortItems(List<RichSearchHitDto> items) {
    switch (_sort) {
      case SizeExplorerSort.largest:
        items.sort((a, b) {
          final cmp = b.sizeBytes.compareTo(a.sizeBytes);
          return cmp != 0 ? cmp : a.fileId.compareTo(b.fileId);
        });
      case SizeExplorerSort.smallest:
        items.sort((a, b) {
          final cmp = a.sizeBytes.compareTo(b.sizeBytes);
          return cmp != 0 ? cmp : a.fileId.compareTo(b.fileId);
        });
      case SizeExplorerSort.oldest:
        items.sort((a, b) {
          final cmp = a.mtimeMs.compareTo(b.mtimeMs);
          return cmp != 0 ? cmp : a.fileId.compareTo(b.fileId);
        });
      case SizeExplorerSort.newest:
        items.sort((a, b) {
          final cmp = b.mtimeMs.compareTo(a.mtimeMs);
          return cmp != 0 ? cmp : a.fileId.compareTo(b.fileId);
        });
    }
  }

  int get _shownTotalBytes =>
      _hits.fold<int>(0, (sum, item) => sum + item.sizeBytes);

  int get _maxVisibleBytes {
    var maxB = 1;
    for (final h in _hits) {
      if (h.sizeBytes > maxB) maxB = h.sizeBytes;
    }
    return maxB;
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.data_usage_outlined,
        title: 'Engine unlinked',
        description:
            'Connect the local engine to explore large, tiny, empty, and stale files.',
        badgeLabel: 'No mock data shown',
      );
    }

    return Column(
      children: [
        _buildControls(context),
        Expanded(child: _buildResults(context)),
      ],
    );
  }

  Widget _buildControls(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final truncatedScan =
        _preset == SizeExplorerPreset.staleOver1Year && _totalHits > 500;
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
              Icon(Icons.data_usage_outlined,
                  color: surfaces.accentPrimary, size: 20),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Size Explorer',
                  style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w600,
                      ),
                ),
              ),
              DropdownButton<SizeExplorerSort>(
                key: const ValueKey('size-sort-dropdown'),
                value: _sort,
                underline: const SizedBox.shrink(),
                borderRadius: BorderRadius.circular(12),
                items: [
                  for (final s in SizeExplorerSort.values)
                    DropdownMenuItem(value: s, child: Text(s.label)),
                ],
                onChanged: (next) {
                  if (next == null) return;
                  setState(() {
                    _sort = next;
                    final copy = [..._hits];
                    _sortItems(copy);
                    _hits = copy;
                  });
                },
              ),
              IconButton(
                tooltip: 'Refresh size explorer',
                onPressed: _loading ? null : _loadRootsAndSearch,
                icon: const Icon(Icons.refresh),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              for (final preset in SizeExplorerPreset.values)
                ChoiceChip(
                  key: ValueKey('size-preset-${preset.id}'),
                  label: Text(preset.label),
                  selected: _preset == preset,
                  onSelected: (_) {
                    setState(() => _preset = preset);
                    _runSearch();
                  },
                ),
            ],
          ),
          if (_roots.isNotEmpty || _selectedExt != null) ...[
            const SizedBox(height: 8),
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Row(
                children: [
                  ChoiceChip(
                    key: const ValueKey('size-root-all'),
                    label: const Text('All Drives'),
                    selected: _selectedRootId == null,
                    onSelected: (_) {
                      setState(() => _selectedRootId = null);
                      _runSearch();
                    },
                  ),
                  for (final root in _roots) ...[
                    const SizedBox(width: 8),
                    ChoiceChip(
                      key: ValueKey('size-root-${root.id}'),
                      label: Text(formatFriendlyRootLabel(root.id, _roots)),
                      selected: _selectedRootId == root.id,
                      onSelected: (_) {
                        setState(() => _selectedRootId = root.id);
                        _runSearch();
                      },
                    ),
                  ],
                  if (_selectedExt != null && _selectedExt!.isNotEmpty) ...[
                    const SizedBox(width: 8),
                    InputChip(
                      key: const ValueKey('size-ext-chip'),
                      label: Text('.$_selectedExt'),
                      selected: true,
                      onDeleted: () {
                        setState(() => _selectedExt = null);
                        widget.onClearInitialExt?.call();
                        _runSearch();
                      },
                    ),
                  ],
                ],
              ),
            ),
          ],
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              NexusStatusPill(
                icon: Icons.summarize_outlined,
                label:
                    '${_hits.length} file${_hits.length == 1 ? '' : 's'} · ${formatBytes(_shownTotalBytes)} shown',
                color: surfaces.accentPrimary,
              ),
              if (truncatedScan)
                NexusStatusPill(
                  icon: Icons.info_outline,
                  label: 'Stale filter scanned first 500 of $_totalHits',
                  color: surfaces.accentSecondary,
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildResults(BuildContext context) {
    if (_loading) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_error != null) {
      return NexusEmptyState(
        kind: NexusStateKind.error,
        icon: Icons.error_outline,
        title: 'Could not query file sizes',
        description: _error!.message,
        badgeLabel: _error!.code.wireValue,
        actionLabel: 'Retry',
        onAction: _runSearch,
      );
    }
    if (_hits.isEmpty) {
      return NexusEmptyState(
        kind: NexusStateKind.empty,
        icon: Icons.search_off_outlined,
        title: 'No files match this filter',
        description:
            'Try another size or age preset, or switch to All Drives.',
        actionLabel: _preset != SizeExplorerPreset.all ? 'Show All Files' : null,
        onAction: _preset != SizeExplorerPreset.all
            ? () {
                setState(() => _preset = SizeExplorerPreset.all);
                _runSearch();
              }
            : null,
      );
    }

    final surfaces = NexusSurfaceColors.of(context);
    final maxB = _maxVisibleBytes;
    return ListView.separated(
      padding: const EdgeInsets.all(16),
      itemCount: _hits.length,
      separatorBuilder: (_, _) => const SizedBox(height: 8),
      itemBuilder: (ctx, i) {
        final hit = _hits[i];
        final ratio = (hit.sizeBytes / maxB).clamp(0.0, 1.0);
        final friendlyPath =
            formatFriendlyPath('${hit.rootId}/${hit.relPath}', _roots);
        return NexusGlassCard(
          key: ValueKey('size-hit-${hit.fileId}'),
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
          onTap: () => showNexusFilePreview(
            ctx,
            repository: widget.repository,
            fileId: hit.fileId,
            displayName: hit.displayName,
            relPath: hit.relPath,
            rootId: hit.rootId,
            ext: hit.ext,
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Container(
                    padding:
                        const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                    decoration: BoxDecoration(
                      color: surfaces.elevated,
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(color: surfaces.hairline),
                    ),
                    child: Text(
                      hit.ext.isEmpty ? 'FILE' : hit.ext.toUpperCase(),
                      style: TextStyle(
                        fontSize: 10,
                        fontWeight: FontWeight.w700,
                        color: surfaces.accentPrimary,
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Text(
                      hit.displayName,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: Theme.of(ctx).textTheme.bodyMedium?.copyWith(
                            fontWeight: FontWeight.w600,
                          ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Text(
                    formatBytes(hit.sizeBytes),
                    style: Theme.of(ctx).textTheme.bodyMedium?.copyWith(
                          color: surfaces.accentPrimary,
                          fontWeight: FontWeight.w700,
                        ),
                  ),
                ],
              ),
              const SizedBox(height: 4),
              Row(
                children: [
                  Expanded(
                    child: Text(
                      friendlyPath,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: Theme.of(ctx).textTheme.bodySmall?.copyWith(
                            color: Theme.of(ctx).colorScheme.onSurfaceVariant,
                          ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Text(
                    formatTimestampUtc(hit.mtimeMs),
                    style: Theme.of(ctx).textTheme.bodySmall?.copyWith(
                          color: Theme.of(ctx).colorScheme.onSurfaceVariant,
                        ),
                  ),
                ],
              ),
              const SizedBox(height: 6),
              ClipRRect(
                borderRadius: BorderRadius.circular(4),
                child: LinearProgressIndicator(
                  value: ratio,
                  minHeight: 4,
                  backgroundColor: surfaces.elevated,
                  valueColor:
                      AlwaysStoppedAnimation<Color>(surfaces.accentPrimary),
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}
