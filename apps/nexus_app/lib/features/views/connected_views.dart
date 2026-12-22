import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_status_pill.dart';

/// Human-readable binary byte formatter (exact, locale-neutral).
String formatBytes(int bytes) {
  if (bytes < 1024) return '$bytes B';
  const units = ['KiB', 'MiB', 'GiB', 'TiB'];
  var value = bytes.toDouble();
  var unitIndex = -1;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex++;
  }
  return '${value.toStringAsFixed(value >= 100 ? 0 : 1)} ${units[unitIndex]}';
}

Widget _unlinkedCard({
  required IconData icon,
  required String title,
  required String description,
}) {
  return NexusEmptyState(
    kind: NexusStateKind.offline,
    icon: icon,
    title: title,
    description: description,
    badgeLabel: 'Engine unlinked',
    secondaryBadgeLabel: 'No mock data shown',
    footnote:
        'Connect the native Rust library (nexus_frb_glue) on desktop/mobile or wait for '
        'the WASM/OPFS Web engine to activate live data here.',
  );
}

Widget _errorCard({
  required IconData icon,
  required String title,
  required Object error,
  required VoidCallback onRetry,
}) {
  final isNexusError = error is NexusError;
  final isPermission =
      isNexusError && error.code == NexusErrorCode.permissionDenied;
  final isUnsupported =
      isNexusError && error.code == NexusErrorCode.modelUnavailable;
  final badge = isNexusError ? error.code.wireValue : 'runtime_error';
  final message = isNexusError ? error.message : error.toString();
  final kind = isUnsupported
      ? NexusStateKind.unsupported
      : NexusStateKind.error;

  return NexusEmptyState(
    kind: kind,
    icon: isPermission ? Icons.lock_outline : icon,
    title: title,
    description: message,
    badgeLabel: badge,
    footnote: isPermission
        ? 'Check OS folder permissions and try again.'
        : 'The engine returned an error. Retry after resolving the cause.',
    actionLabel: 'Retry',
    onAction: onRetry,
  );
}

/// Human-readable UTC timestamp formatter (exact, dependency-free).
String formatTimestampUtc(int epochMs) {
  if (epochMs <= 0) return 'Unavailable';
  final dt = DateTime.fromMillisecondsSinceEpoch(epochMs, isUtc: true);
  String two(int n) => n.toString().padLeft(2, '0');
  return '${dt.year}-${two(dt.month)}-${two(dt.day)} '
      '${two(dt.hour)}:${two(dt.minute)} UTC';
}

enum _BrowseSortField { name, size, modified }

enum _BrowseKindFilter { all, folders, files }

/// Live roots and safe paginated directory browser with sort, filter, breadcrumbs & inspector (`S3-P3.3-01`).
class NexusBrowseView extends StatefulWidget {
  const NexusBrowseView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusBrowseView> createState() => _NexusBrowseViewState();
}

class _NexusBrowseViewState extends State<NexusBrowseView> {
  static const int _pageSize = 50;

  bool _loadingRoots = false;
  Object? _rootsError;
  List<RootDto> _roots = const [];
  RootDto? _selectedRoot;

  String _relDir = '';
  int _offset = 0;
  bool _loadingDir = false;
  Object? _dirError;
  DirPageDto? _page;

  final TextEditingController _filterController = TextEditingController();
  _BrowseSortField _sortField = _BrowseSortField.name;
  bool _sortAscending = true;
  _BrowseKindFilter _kindFilter = _BrowseKindFilter.all;
  DirEntryDto? _selectedEntry;

  bool _indexing = false;
  IndexSummaryDto? _lastIndexSummary;
  Object? _indexError;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _loadRoots();
    }
  }

  @override
  void dispose() {
    _filterController.dispose();
    super.dispose();
  }

  Future<void> _loadRoots() async {
    setState(() {
      _loadingRoots = true;
      _rootsError = null;
    });
    try {
      final roots = await widget.repository.listRoots();
      if (!mounted) return;
      final nextSelected = _selectedRoot != null &&
              roots.any((r) => r.id == _selectedRoot!.id)
          ? roots.firstWhere((r) => r.id == _selectedRoot!.id)
          : (roots.isNotEmpty ? roots.first : null);
      setState(() {
        _roots = roots;
        _selectedRoot = nextSelected;
        _loadingRoots = false;
        if (nextSelected == null) {
          _relDir = '';
          _offset = 0;
          _page = null;
          _selectedEntry = null;
        }
      });
      if (nextSelected != null) {
        await _loadDirectory(nextSelected.id, _relDir, _offset);
      }
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _rootsError = e;
        _loadingRoots = false;
      });
    }
  }

  Future<void> _loadDirectory(String rootId, String relDir, int offset) async {
    setState(() {
      _loadingDir = true;
      _dirError = null;
    });
    try {
      final page = await widget.repository.listDirectory(
        rootId,
        relDir,
        PageRequest(limit: _pageSize, offset: offset),
      );
      if (!mounted) return;
      setState(() {
        _relDir = relDir;
        _offset = offset;
        _page = page;
        _loadingDir = false;
        _selectedEntry = null;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _dirError = e;
        _loadingDir = false;
      });
    }
  }

  Future<void> _runIndex() async {
    final root = _selectedRoot;
    if (root == null || _indexing) return;
    setState(() {
      _indexing = true;
      _indexError = null;
      _lastIndexSummary = null;
    });
    try {
      final summary = await widget.repository.indexRoot(root.id);
      if (!mounted) return;
      setState(() {
        _lastIndexSummary = summary;
        _indexing = false;
      });
      await _loadDirectory(root.id, _relDir, _offset);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _indexError = e;
        _indexing = false;
      });
    }
  }

  void _navigateUp() {
    final root = _selectedRoot;
    if (root == null || _relDir.isEmpty) return;
    final slash = _relDir.lastIndexOf('/');
    final parent = slash <= 0 ? '' : _relDir.substring(0, slash);
    _loadDirectory(root.id, parent, 0);
  }

  List<DirEntryDto> _visibleEntries(DirPageDto page) {
    final needle = _filterController.text.trim().toLowerCase();
    final filtered = page.entries.where((e) {
      if (_kindFilter == _BrowseKindFilter.folders && !e.isDir) return false;
      if (_kindFilter == _BrowseKindFilter.files && e.isDir) return false;
      if (needle.isNotEmpty && !e.name.toLowerCase().contains(needle)) {
        return false;
      }
      return true;
    }).toList();

    filtered.sort((a, b) {
      if (a.isDir != b.isDir) return a.isDir ? -1 : 1;
      final cmp = switch (_sortField) {
        _BrowseSortField.name =>
          a.name.toLowerCase().compareTo(b.name.toLowerCase()),
        _BrowseSortField.size => a.sizeBytes.compareTo(b.sizeBytes),
        _BrowseSortField.modified => a.mtimeMs.compareTo(b.mtimeMs),
      };
      return _sortAscending ? cmp : -cmp;
    });
    return filtered;
  }

  Widget _buildBreadcrumbs(RootDto root) {
    final segments = _relDir.isEmpty
        ? const <String>[]
        : _relDir.split('/').where((s) => s.isNotEmpty).toList();
    final crumbs = <Widget>[
      TextButton(
        onPressed: _relDir.isEmpty ? null : () => _loadDirectory(root.id, '', 0),
        child: Text(root.label),
      ),
    ];
    for (var i = 0; i < segments.length; i++) {
      final target = segments.sublist(0, i + 1).join('/');
      final isLast = i == segments.length - 1;
      crumbs.add(const Icon(Icons.chevron_right, size: 16));
      crumbs.add(
        TextButton(
          onPressed: isLast ? null : () => _loadDirectory(root.id, target, 0),
          child: Text(segments[i]),
        ),
      );
    }
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(mainAxisSize: MainAxisSize.min, children: crumbs),
    );
  }

  Widget _buildInspectorBody(
    BuildContext context,
    RootDto root,
    DirEntryDto entry,
    VoidCallback onClose,
  ) {
    final scheme = Theme.of(context).colorScheme;
    final dot = entry.name.lastIndexOf('.');
    final ext = !entry.isDir && dot > 0 && dot < entry.name.length - 1
        ? entry.name.substring(dot + 1).toLowerCase()
        : '—';
    return SingleChildScrollView(
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(
                entry.isDir
                    ? Icons.folder_outlined
                    : Icons.insert_drive_file_outlined,
                color: scheme.primary,
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Inspector',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              IconButton(
                tooltip: 'Close inspector',
                icon: const Icon(Icons.close, size: 18),
                onPressed: onClose,
              ),
            ],
          ),
          const Divider(),
          _inspectorRow(context, 'Name', entry.name),
          _inspectorRow(context, 'Type', entry.isDir ? 'Directory' : 'File'),
          _inspectorRow(context, 'Root', root.label),
          _inspectorRow(context, 'Relative Path', entry.relPath),
          if (!entry.isDir) _inspectorRow(context, 'Extension', ext),
          _inspectorRow(
            context,
            'Size',
            entry.isDir ? '—' : '${formatBytes(entry.sizeBytes)} (${entry.sizeBytes} B)',
          ),
          _inspectorRow(context, 'Modified', formatTimestampUtc(entry.mtimeMs)),
          if (entry.isDir) ...[
            const SizedBox(height: 12),
            FilledButton.tonalIcon(
              onPressed: () {
                onClose();
                _loadDirectory(root.id, entry.relPath, 0);
              },
              icon: const Icon(Icons.folder_open_outlined, size: 18),
              label: const Text('Open folder'),
            ),
          ],
          const SizedBox(height: 12),
          Text(
            'Original file location preserved. Safe rename/copy/move actions arrive in S3-P3.3-02.',
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                ),
          ),
        ],
      ),
    );
  }

  Widget _inspectorRow(BuildContext context, String label, String value) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: Theme.of(context).textTheme.labelSmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                ),
          ),
          SelectableText(value),
        ],
      ),
    );
  }

  void _inspectEntry(BuildContext context, RootDto root, DirEntryDto entry) {
    final wide = MediaQuery.sizeOf(context).width >= 720;
    if (wide) {
      setState(() => _selectedEntry = entry);
      return;
    }
    showModalBottomSheet<void>(
      context: context,
      showDragHandle: true,
      builder: (ctx) => SafeArea(
        child: _buildInspectorBody(
          ctx,
          root,
          entry,
          () => Navigator.of(ctx).pop(),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return _unlinkedCard(
        icon: Icons.folder_open_outlined,
        title: 'Browse',
        description:
            'Real storage roots and paginated directory browsing require a linked Rust engine.',
      );
    }

    if (_loadingRoots && _roots.isEmpty) {
      return const Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CircularProgressIndicator(),
            SizedBox(height: 12),
            Text('Loading storage roots...'),
          ],
        ),
      );
    }

    if (_rootsError != null) {
      return _errorCard(
        icon: Icons.folder_off_outlined,
        title: 'Could not load storage roots',
        error: _rootsError!,
        onRetry: _loadRoots,
      );
    }

    if (_roots.isEmpty) {
      return NexusEmptyState(
        kind: NexusStateKind.empty,
        icon: Icons.folder_open_outlined,
        title: 'No storage roots registered',
        description:
            'Register a local folder root to browse files in place without moving originals.',
        badgeLabel: '0 roots',
        actionLabel: 'Refresh',
        onAction: _loadRoots,
      );
    }

    final root = _selectedRoot!;
    final scheme = Theme.of(context).colorScheme;
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final page = _page;
    final visible = page == null ? const <DirEntryDto>[] : _visibleEntries(page);
    final hasPrev = _offset > 0;
    final hasNext = page != null && (_offset + page.entries.length) < page.total;
    final isPartialPage = page != null && page.total > page.entries.length;
    final hasFilter = _filterController.text.trim().isNotEmpty ||
        _kindFilter != _BrowseKindFilter.all;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(
            NexusTokens.spaceLg,
            NexusTokens.spaceMd,
            NexusTokens.spaceLg,
            NexusTokens.spaceSm,
          ),
          child: Wrap(
            spacing: 8,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              for (final r in _roots)
                ChoiceChip(
                  avatar: Icon(
                    r.availability == Availability.online
                        ? Icons.storage_outlined
                        : Icons.cloud_off_outlined,
                    size: 16,
                  ),
                  label: Text('${r.label} (${r.availability.wireValue})'),
                  selected: r.id == root.id,
                  onSelected: (_) {
                    setState(() {
                      _selectedRoot = r;
                      _relDir = '';
                      _offset = 0;
                      _selectedEntry = null;
                      _lastIndexSummary = null;
                      _indexError = null;
                    });
                    _loadDirectory(r.id, '', 0);
                  },
                ),
              FilledButton.tonalIcon(
                onPressed: _indexing ? null : _runIndex,
                icon: _indexing
                    ? const SizedBox(
                        width: 14,
                        height: 14,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : const Icon(Icons.sync_outlined, size: 18),
                label: Text(_indexing ? 'Indexing...' : 'Index root'),
              ),
              IconButton(
                tooltip: 'Refresh directory',
                icon: const Icon(Icons.refresh),
                onPressed: _loadingDir
                    ? null
                    : () => _loadDirectory(root.id, _relDir, _offset),
              ),
            ],
          ),
        ),
        if (_lastIndexSummary != null)
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: NexusTokens.spaceLg),
            child: Wrap(
              spacing: 8,
              runSpacing: 6,
              children: [
                NexusStatusPill(
                  icon: _lastIndexSummary!.cancelled
                      ? Icons.cancel_outlined
                      : Icons.check_circle_outline,
                  label:
                      'Indexed: ${_lastIndexSummary!.indexed} · Unchanged: ${_lastIndexSummary!.unchanged} · '
                      'Removed: ${_lastIndexSummary!.removed} · Skipped: ${_lastIndexSummary!.skipped}',
                  color: _lastIndexSummary!.cancelled
                      ? semantic.warning
                      : semantic.success,
                ),
                if (_lastIndexSummary!.truncated)
                  NexusStatusPill(
                    icon: Icons.warning_amber_outlined,
                    label: 'Truncated by cap',
                    color: semantic.warning,
                  ),
              ],
            ),
          ),
        if (_indexError != null)
          Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: NexusTokens.spaceLg,
              vertical: 4,
            ),
            child: Text(
              'Index error: ${_indexError is NexusError ? (_indexError! as NexusError).message : _indexError}',
              style: TextStyle(color: scheme.error),
            ),
          ),
        Padding(
          padding: const EdgeInsets.symmetric(
            horizontal: NexusTokens.spaceLg,
            vertical: NexusTokens.spaceSm,
          ),
          child: Row(
            children: [
              IconButton(
                tooltip: 'Parent directory',
                icon: const Icon(Icons.arrow_upward),
                onPressed: _relDir.isEmpty ? null : _navigateUp,
              ),
              Expanded(child: _buildBreadcrumbs(root)),
              if (page != null && page.skipped > 0)
                NexusStatusPill(
                  icon: Icons.warning_amber_outlined,
                  label: '${page.skipped} skipped',
                  color: semantic.warning,
                ),
            ],
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(
            NexusTokens.spaceLg,
            0,
            NexusTokens.spaceLg,
            NexusTokens.spaceSm,
          ),
          child: Wrap(
            spacing: 8,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              SizedBox(
                width: 220,
                child: TextField(
                  controller: _filterController,
                  onChanged: (_) => setState(() {}),
                  decoration: InputDecoration(
                    prefixIcon: const Icon(Icons.filter_list, size: 18),
                    hintText: 'Filter current page',
                    isDense: true,
                    border: const OutlineInputBorder(),
                    suffixIcon: _filterController.text.isNotEmpty
                        ? IconButton(
                            tooltip: 'Clear filter',
                            icon: const Icon(Icons.clear, size: 16),
                            onPressed: () {
                              _filterController.clear();
                              setState(() {});
                            },
                          )
                        : null,
                  ),
                ),
              ),
              for (final kind in _BrowseKindFilter.values)
                ChoiceChip(
                  label: Text(
                    switch (kind) {
                      _BrowseKindFilter.all => 'All',
                      _BrowseKindFilter.folders => 'Folders',
                      _BrowseKindFilter.files => 'Files',
                    },
                  ),
                  selected: _kindFilter == kind,
                  onSelected: (_) => setState(() => _kindFilter = kind),
                ),
              DropdownButton<_BrowseSortField>(
                value: _sortField,
                onChanged: (value) {
                  if (value != null) setState(() => _sortField = value);
                },
                items: const [
                  DropdownMenuItem(
                    value: _BrowseSortField.name,
                    child: Text('Sort: Name'),
                  ),
                  DropdownMenuItem(
                    value: _BrowseSortField.size,
                    child: Text('Sort: Size'),
                  ),
                  DropdownMenuItem(
                    value: _BrowseSortField.modified,
                    child: Text('Sort: Modified'),
                  ),
                ],
              ),
              IconButton(
                tooltip: _sortAscending ? 'Ascending' : 'Descending',
                icon: Icon(
                  _sortAscending ? Icons.arrow_upward : Icons.arrow_downward,
                  size: 18,
                ),
                onPressed: () =>
                    setState(() => _sortAscending = !_sortAscending),
              ),
              if (isPartialPage && hasFilter)
                NexusStatusPill(
                  icon: Icons.info_outline,
                  label: 'Page-scoped filter',
                  color: scheme.primary,
                ),
            ],
          ),
        ),
        const Divider(height: 1),
        Expanded(
          child: LayoutBuilder(
            builder: (context, constraints) {
              final showSideInspector =
                  constraints.maxWidth >= 720 && _selectedEntry != null;
              final listPane = _loadingDir
                  ? const Center(child: CircularProgressIndicator())
                  : _dirError != null
                      ? _errorCard(
                          icon: Icons.error_outline,
                          title: 'Directory listing failed',
                          error: _dirError!,
                          onRetry: () =>
                              _loadDirectory(root.id, _relDir, _offset),
                        )
                      : page == null || page.entries.isEmpty
                          ? NexusEmptyState(
                              kind: NexusStateKind.empty,
                              icon: Icons.folder_off_outlined,
                              title: 'Empty directory',
                              description: 'No entries found in this folder.',
                              badgeLabel: '0 entries',
                            )
                          : visible.isEmpty
                              ? NexusEmptyState(
                                  kind: NexusStateKind.empty,
                                  icon: Icons.filter_list_off,
                                  title: 'No entries match filter',
                                  description:
                                      'Clear the active filter to view all entries on this page.',
                                  actionLabel: 'Clear filter',
                                  onAction: () {
                                    _filterController.clear();
                                    setState(() {
                                      _kindFilter = _BrowseKindFilter.all;
                                    });
                                  },
                                )
                              : ListView.separated(
                                  itemCount: visible.length,
                                  separatorBuilder: (_, _) =>
                                      const Divider(height: 1),
                                  itemBuilder: (context, index) {
                                    final entry = visible[index];
                                    final selected =
                                        _selectedEntry?.relPath ==
                                            entry.relPath;
                                    return ListTile(
                                      selected: selected,
                                      leading: Icon(
                                        entry.isDir
                                            ? Icons.folder_outlined
                                            : Icons.insert_drive_file_outlined,
                                        color: entry.isDir
                                            ? scheme.primary
                                            : null,
                                      ),
                                      title: Text(
                                        entry.name,
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                      subtitle: Text(
                                        entry.isDir
                                            ? 'Folder · ${formatTimestampUtc(entry.mtimeMs)}'
                                            : '${formatBytes(entry.sizeBytes)} · ${formatTimestampUtc(entry.mtimeMs)}',
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                      trailing: Row(
                                        mainAxisSize: MainAxisSize.min,
                                        children: [
                                          IconButton(
                                            tooltip: 'Inspect ${entry.name}',
                                            icon: const Icon(
                                              Icons.info_outline,
                                              size: 18,
                                            ),
                                            onPressed: () => _inspectEntry(
                                              context,
                                              root,
                                              entry,
                                            ),
                                          ),
                                          if (entry.isDir)
                                            const Icon(Icons.chevron_right),
                                        ],
                                      ),
                                      onTap: entry.isDir
                                          ? () => _loadDirectory(
                                                root.id,
                                                entry.relPath,
                                                0,
                                              )
                                          : () => _inspectEntry(
                                                context,
                                                root,
                                                entry,
                                              ),
                                    );
                                  },
                                );
              if (!showSideInspector) return listPane;
              return Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Expanded(child: listPane),
                  const VerticalDivider(width: 1),
                  SizedBox(
                    width: 280,
                    child: Material(
                      color: scheme.surfaceContainerLow,
                      child: _buildInspectorBody(
                        context,
                        root,
                        _selectedEntry!,
                        () => setState(() => _selectedEntry = null),
                      ),
                    ),
                  ),
                ],
              );
            },
          ),
        ),
        if (page != null && page.total > 0)
          Container(
            padding: const EdgeInsets.symmetric(
              horizontal: NexusTokens.spaceLg,
              vertical: NexusTokens.spaceSm,
            ),
            decoration: BoxDecoration(
              border: Border(top: BorderSide(color: scheme.outlineVariant)),
            ),
            child: Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 12,
              runSpacing: 8,
              children: [
                Text(
                  hasFilter
                      ? 'Showing ${visible.length} filtered (${_offset + 1}–${_offset + page.entries.length} of ${page.total})'
                      : 'Showing ${_offset + 1}–${_offset + page.entries.length} of ${page.total}',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    TextButton.icon(
                      onPressed: hasPrev
                          ? () => _loadDirectory(
                                root.id,
                                _relDir,
                                (_offset - _pageSize).clamp(0, page.total),
                              )
                          : null,
                      icon: const Icon(Icons.chevron_left),
                      label: const Text('Previous'),
                    ),
                    TextButton.icon(
                      onPressed: hasNext
                          ? () => _loadDirectory(
                                root.id,
                                _relDir,
                                _offset + _pageSize,
                              )
                          : null,
                      icon: const Icon(Icons.chevron_right),
                      label: const Text('Next'),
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

/// Live Tantivy full-text/fuzzy search view (`S2-P2.3-02`).
class NexusSearchView extends StatefulWidget {
  const NexusSearchView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusSearchView> createState() => _NexusSearchViewState();
}

class _NexusSearchViewState extends State<NexusSearchView> {
  final TextEditingController _queryController = TextEditingController();
  final TextEditingController _extController = TextEditingController();
  bool _fuzzy = false;
  bool _searching = false;
  bool _hasSearched = false;
  String _lastQuery = '';
  Object? _error;
  List<SearchHitDto> _hits = const [];

  @override
  void dispose() {
    _queryController.dispose();
    _extController.dispose();
    super.dispose();
  }

  Future<void> _runSearch() async {
    final query = _queryController.text.trim();
    if (query.isEmpty || _searching) return;
    final ext = _extController.text.trim();
    setState(() {
      _searching = true;
      _error = null;
      _lastQuery = query;
    });
    try {
      final hits = await widget.repository.searchFiles(
        SearchRequestDto(
          text: query,
          ext: ext.isEmpty ? null : ext,
          fuzzy: _fuzzy,
          limit: 50,
        ),
      );
      if (!mounted) return;
      setState(() {
        _hits = hits;
        _hasSearched = true;
        _searching = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _hasSearched = true;
        _searching = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return _unlinkedCard(
        icon: Icons.search_off_outlined,
        title: 'Search',
        description:
            'Full-text, metadata, and fuzzy search via Tantivy require a linked Rust engine.',
      );
    }

    final scheme = Theme.of(context).colorScheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _queryController,
                      textInputAction: TextInputAction.search,
                      onSubmitted: (_) => _runSearch(),
                      decoration: InputDecoration(
                        prefixIcon: const Icon(Icons.search),
                        labelText: 'Search indexed files',
                        hintText: 'Enter keywords or filename terms',
                        border: const OutlineInputBorder(),
                        suffixIcon: _queryController.text.isNotEmpty
                            ? IconButton(
                                tooltip: 'Clear query',
                                icon: const Icon(Icons.clear),
                                onPressed: () {
                                  _queryController.clear();
                                  setState(() {
                                    _hasSearched = false;
                                    _hits = const [];
                                    _error = null;
                                  });
                                },
                              )
                            : null,
                      ),
                      onChanged: (_) => setState(() {}),
                    ),
                  ),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: _searching || _queryController.text.trim().isEmpty
                        ? null
                        : _runSearch,
                    child: const Text('Search'),
                  ),
                ],
              ),
              const SizedBox(height: 10),
              Wrap(
                spacing: 12,
                runSpacing: 8,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  FilterChip(
                    label: const Text('Fuzzy matching'),
                    selected: _fuzzy,
                    onSelected: (v) => setState(() => _fuzzy = v),
                  ),
                  SizedBox(
                    width: 140,
                    child: TextField(
                      controller: _extController,
                      decoration: const InputDecoration(
                        labelText: 'Ext filter',
                        hintText: 'e.g. md',
                        isDense: true,
                        border: OutlineInputBorder(),
                      ),
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
        if (_searching) const LinearProgressIndicator(),
        const Divider(height: 1),
        Expanded(
          child: !_hasSearched
              ? const NexusEmptyState(
                  kind: NexusStateKind.empty,
                  icon: Icons.manage_search_outlined,
                  title: 'Search your indexed files',
                  description:
                      'Queries run locally against the Tantivy index with zero network uploads.',
                )
              : _error != null
                  ? _errorCard(
                      icon: Icons.search_off_outlined,
                      title: 'Search failed',
                      error: _error!,
                      onRetry: _runSearch,
                    )
                  : _hits.isEmpty
                      ? NexusEmptyState(
                          kind: NexusStateKind.empty,
                          icon: Icons.search_off_outlined,
                          title: 'No matches found',
                          description:
                              'No indexed files matched "$_lastQuery". Try fuzzy matching or index more roots.',
                          badgeLabel: '0 hits',
                        )
                      : ListView.separated(
                          itemCount: _hits.length,
                          separatorBuilder: (_, _) => const Divider(height: 1),
                          itemBuilder: (context, index) {
                            final hit = _hits[index];
                            return ListTile(
                              leading: const Icon(Icons.description_outlined),
                              title: Text('File ID #${hit.fileId}'),
                              subtitle: Text(
                                'Relevance score: ${hit.score.toStringAsFixed(3)} · '
                                'Snippet hydration scheduled (Stage 4 BUG-009)',
                                style: TextStyle(color: scheme.onSurfaceVariant),
                              ),
                            );
                          },
                        ),
        ),
      ],
    );
  }
}

/// Live storage analytics and dry-run cleanup recommendations (`S2-P2.3-02`).
class NexusStorageView extends StatefulWidget {
  const NexusStorageView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusStorageView> createState() => _NexusStorageViewState();
}

class _NexusStorageViewState extends State<NexusStorageView> {
  bool _loading = false;
  Object? _error;
  StorageSummaryDto? _summary;
  List<CleanupRecDto> _recs = const [];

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
      final summaryFuture = widget.repository.getStorageSummary();
      final recsFuture = widget.repository.getCleanupRecommendations();
      final summary = await summaryFuture;
      final recs = await recsFuture;
      if (!mounted) return;
      setState(() {
        _summary = summary;
        _recs = recs;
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

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return _unlinkedCard(
        icon: Icons.pie_chart_outline,
        title: 'Storage Intelligence',
        description:
            'Real file totals, duplicate savings, and dry-run cleanup recommendations require a linked Rust engine.',
      );
    }

    if (_loading && _summary == null) {
      return const Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CircularProgressIndicator(),
            SizedBox(height: 12),
            Text('Analyzing indexed storage...'),
          ],
        ),
      );
    }

    if (_error != null) {
      return _errorCard(
        icon: Icons.storage_outlined,
        title: 'Could not load storage analytics',
        error: _error!,
        onRetry: _load,
      );
    }

    final summary = _summary!;
    final scheme = Theme.of(context).colorScheme;
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;

    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Wrap(
          spacing: 12,
          runSpacing: 12,
          children: [
            _metricCard(
              context,
              'Active Files',
              '${summary.totalActiveFiles}',
              Icons.insert_drive_file_outlined,
            ),
            _metricCard(
              context,
              'Total Indexed Size',
              formatBytes(summary.totalBytes),
              Icons.data_usage_outlined,
            ),
            _metricCard(
              context,
              'Offline / Missing',
              '${summary.offlineOrMissingFiles}',
              Icons.cloud_off_outlined,
            ),
            _metricCard(
              context,
              'Reclaimable Duplicates',
              formatBytes(summary.reclaimableDuplicateBytes),
              Icons.file_copy_outlined,
            ),
          ],
        ),
        const SizedBox(height: NexusTokens.spaceLg),
        Row(
          children: [
            Expanded(
              child: Text(
                'Cleanup Recommendations (Dry-Run)',
                style: Theme.of(context).textTheme.titleMedium,
              ),
            ),
            IconButton(
              tooltip: 'Refresh analytics',
              icon: const Icon(Icons.refresh),
              onPressed: _loading ? null : _load,
            ),
          ],
        ),
        const SizedBox(height: NexusTokens.spaceSm),
        if (_recs.isEmpty)
          Card(
            child: Padding(
              padding: const EdgeInsets.all(NexusTokens.spaceLg),
              child: Text(
                'No cleanup recommendations detected yet. Original files are never modified automatically.',
                style: TextStyle(color: scheme.onSurfaceVariant),
              ),
            ),
          )
        else
          for (final rec in _recs)
            Card(
              margin: const EdgeInsets.only(bottom: 10),
              child: Padding(
                padding: const EdgeInsets.all(NexusTokens.spaceMd),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      '${rec.kind} (${rec.fileIds.length} files · '
                      '${formatBytes(rec.estimatedReclaimBytes)})',
                      style: Theme.of(context).textTheme.titleSmall,
                    ),
                    const SizedBox(height: 6),
                    Text(rec.reason),
                    const SizedBox(height: 10),
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: [
                        if (rec.dryRun)
                          NexusStatusPill(
                            icon: Icons.visibility_outlined,
                            label: 'Dry-run only',
                            color: scheme.primary,
                          ),
                        if (rec.requiresApproval)
                          NexusStatusPill(
                            icon: Icons.verified_user_outlined,
                            label: 'Requires approval',
                            color: semantic.warning,
                          ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
      ],
    );
  }

  Widget _metricCard(
    BuildContext context,
    String label,
    String value,
    IconData icon,
  ) {
    final scheme = Theme.of(context).colorScheme;
    return SizedBox(
      width: 220,
      child: Card(
        child: Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceMd),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(icon, color: scheme.primary),
              const SizedBox(height: 8),
              Text(value, style: Theme.of(context).textTheme.headlineSmall),
              const SizedBox(height: 2),
              Text(
                label,
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: scheme.onSurfaceVariant,
                    ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Honest self-hosted E2E sync status view (`S2-P2.3-02`).
class NexusSyncView extends StatefulWidget {
  const NexusSyncView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusSyncView> createState() => _NexusSyncViewState();
}

class _NexusSyncViewState extends State<NexusSyncView> {
  bool _loading = true;
  Object? _error;
  SyncStatusDto? _status;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final status = await widget.repository.getSyncStatus();
      if (!mounted) return;
      setState(() {
        _status = status;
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

  @override
  Widget build(BuildContext context) {
    if (_loading && _status == null) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_error != null) {
      return _errorCard(
        icon: Icons.sync_problem_outlined,
        title: 'Sync status unavailable',
        error: _error!,
        onRetry: _load,
      );
    }

    final status = _status!;
    final kind = !widget.repository.isEngineLinked || !status.configured
        ? NexusStateKind.offline
        : (status.connected ? NexusStateKind.empty : NexusStateKind.offline);

    return NexusEmptyState(
      kind: kind,
      icon: status.connected
          ? Icons.sync_outlined
          : Icons.sync_disabled_outlined,
      title: 'Sync',
      description: status.statusMessage,
      badgeLabel: status.configured ? 'Configured' : 'Not configured',
      secondaryBadgeLabel: status.connected ? 'Connected' : 'Disconnected',
      footnote:
          'Self-hosted end-to-end encrypted sync is strictly opt-in. '
          'Binary files never silently merge; conflicts produce explicit copies (Stage 8 P8.2).',
      actionLabel: 'Refresh status',
      onAction: _load,
    );
  }
}
