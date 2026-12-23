import 'package:flutter/material.dart';
import '../../core/bridge/suggested_folders.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/indexed_file_picker.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../../shared/widgets/smart_cleanup_card.dart';
import '../../shared/widgets/storage_treemap.dart';
import '../onboarding/onboarding_wizard_sheet.dart';
import 'knowledge_graph_canvas.dart';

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

class _UndoableBatch {
  const _UndoableBatch({required this.label, required this.ops});

  final String label;
  final List<_UndoableOp> ops;
}

class _UndoableOp {
  const _UndoableOp({
    required this.rootId,
    required this.kind,
    required this.fromRel,
    required this.toRel,
  });

  final String rootId;
  final String kind;
  final String fromRel;
  final String toRel;
}

/// Live roots and safe paginated directory browser with sort, filter, breadcrumbs & inspector (`S3-P3.3-01`).
class NexusBrowseView extends StatefulWidget {
  const NexusBrowseView({
    super.key,
    required this.repository,
    this.onOpenInEditor,
  });

  final NexusEngineRepository repository;
  final void Function(String rootId, String relPath)? onOpenInEditor;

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

  bool _multiSelect = false;
  final Set<String> _selectedPaths = <String>{};
  final List<_UndoableBatch> _undoStack = <_UndoableBatch>[];
  bool _opBusy = false;
  String? _opStatus;
  String? _opError;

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

  Future<void> _promptAddRoot() async {
    final suggestions = discoverSuggestedFolders();
    final pathController = TextEditingController();
    final labelController = TextEditingController();
    String? dialogError;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDialogState) => AlertDialog(
          title: const Text('Add Storage Root'),
          content: SizedBox(
            width: 480,
            child: SingleChildScrollView(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text(
                    'Choose an existing folder to browse and index in place. '
                    'NEXUS never moves or deletes your original files.',
                  ),
                  if (suggestions.isNotEmpty) ...[
                    const SizedBox(height: 12),
                    Text(
                      'Quick select:',
                      style: Theme.of(ctx).textTheme.labelMedium,
                    ),
                    const SizedBox(height: 6),
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: [
                        for (final s in suggestions)
                          ActionChip(
                            avatar: const Icon(Icons.folder_outlined, size: 16),
                            label: Text(s.label),
                            onPressed: () {
                              setDialogState(() {
                                pathController.text = s.path;
                                labelController.text = s.label;
                                dialogError = null;
                              });
                            },
                          ),
                      ],
                    ),
                  ],
                  const SizedBox(height: 14),
                  TextField(
                    controller: pathController,
                    decoration: const InputDecoration(
                      labelText: 'Folder path',
                      hintText: r'C:\Users\you\Documents',
                      border: OutlineInputBorder(),
                    ),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: labelController,
                    decoration: const InputDecoration(
                      labelText: 'Display label (optional)',
                      hintText: 'Documents',
                      border: OutlineInputBorder(),
                    ),
                  ),
                  if (dialogError != null) ...[
                    const SizedBox(height: 10),
                    Text(
                      dialogError!,
                      style: TextStyle(
                        color: Theme.of(ctx).colorScheme.error,
                      ),
                    ),
                  ],
                ],
              ),
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.of(ctx).pop(false),
              child: const Text('Cancel'),
            ),
            FilledButton.icon(
              icon: const Icon(Icons.create_new_folder_outlined, size: 18),
              label: const Text('Add & Index'),
              onPressed: () {
                if (pathController.text.trim().isEmpty) {
                  setDialogState(() {
                    dialogError = 'Enter or select a folder path.';
                  });
                  return;
                }
                Navigator.of(ctx).pop(true);
              },
            ),
          ],
        ),
      ),
    );
    final rawPath = pathController.text.trim();
    final rawLabel = labelController.text.trim();
    pathController.dispose();
    labelController.dispose();
    if (confirmed != true || rawPath.isEmpty || !mounted) return;

    final segments = rawPath
        .split(RegExp(r'[/\\]'))
        .where((s) => s.isNotEmpty)
        .toList();
    final fallbackLabel = segments.isNotEmpty ? segments.last : 'Folder';
    final label = rawLabel.isNotEmpty ? rawLabel : fallbackLabel;
    final slug = label
        .toLowerCase()
        .replaceAll(RegExp(r'[^a-z0-9]+'), '-')
        .replaceAll(RegExp(r'^-+|-+$'), '');
    final rootId =
        'root-${slug.isEmpty ? 'folder' : slug}-${DateTime.now().millisecondsSinceEpoch}';

    setState(() {
      _loadingRoots = true;
      _rootsError = null;
      _opError = null;
      _opStatus = null;
    });
    try {
      final created = await widget.repository.addRoot(rootId, label, rawPath);
      if (!mounted) return;
      setState(() {
        _selectedRoot = created;
        _relDir = '';
        _offset = 0;
        _loadingRoots = false;
      });
      await _loadRoots();
      if (!mounted) return;
      await _runIndex();
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _rootsError = e;
        _loadingRoots = false;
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

  String _formatOpError(Object error) {
    if (error is NexusError) return '${error.code.wireValue}: ${error.message}';
    return error.toString();
  }

  Future<String?> _promptDestination({
    required String title,
    required String labelText,
    required String initialValue,
    required String confirmLabel,
  }) {
    return showDialog<String>(
      context: context,
      builder: (_) => _DestinationPromptDialog(
        title: title,
        labelText: labelText,
        initialValue: initialValue,
        confirmLabel: confirmLabel,
      ),
    );
  }

  Future<void> _runSingleFileOp(
    RootDto root,
    DirEntryDto entry,
    String kind,
  ) async {
    final suggested = switch (kind) {
      'copy' => '${entry.relPath}.copy',
      _ => entry.relPath,
    };
    final target = await _promptDestination(
      title: '${kind[0].toUpperCase()}${kind.substring(1)} "${entry.name}"',
      labelText: 'Destination (root-relative path)',
      initialValue: suggested,
      confirmLabel: kind[0].toUpperCase() + kind.substring(1),
    );
    if (target == null || target.isEmpty || target == entry.relPath) return;
    if (!mounted) return;
    setState(() {
      _opBusy = true;
      _opError = null;
      _opStatus = null;
    });
    try {
      final res = switch (kind) {
        'rename' =>
          await widget.repository.renameFile(root.id, entry.relPath, target),
        'copy' =>
          await widget.repository.copyFile(root.id, entry.relPath, target),
        _ => await widget.repository.moveFile(root.id, entry.relPath, target),
      };
      if (!mounted) return;
      if (kind == 'rename' || kind == 'move') {
        _undoStack.add(
          _UndoableBatch(
            label: '$kind ${entry.name}',
            ops: [
              _UndoableOp(
                rootId: root.id,
                kind: kind,
                fromRel: res.fromRel,
                toRel: res.toRel,
              ),
            ],
          ),
        );
      }
      setState(() {
        _opBusy = false;
        _opStatus = kind == 'copy'
            ? 'Copied to ${res.toRel} (non-destructive; original preserved).'
            : '${kind[0].toUpperCase()}${kind.substring(1)} complete: ${res.fromRel} → ${res.toRel}';
      });
      await _loadDirectory(root.id, _relDir, _offset);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _opBusy = false;
        _opError = _formatOpError(e);
      });
    }
  }

  Future<void> _moveSelected(RootDto root) async {
    final paths = _selectedPaths.toList(growable: false);
    if (paths.isEmpty) return;
    final destDir = await _promptDestination(
      title: 'Move ${paths.length} selected item(s)',
      labelText: 'Destination folder (root-relative)',
      initialValue: _relDir,
      confirmLabel: 'Move all',
    );
    if (destDir == null) return;
    final normalizedDir = destDir.trim().replaceAll('\\', '/').replaceAll(RegExp(r'^/+|/+$'), '');
    if (!mounted) return;
    setState(() {
      _opBusy = true;
      _opError = null;
      _opStatus = null;
    });
    final doneOps = <_UndoableOp>[];
    final errors = <String>[];
    for (final fromRel in paths) {
      final baseName = fromRel.contains('/')
          ? fromRel.substring(fromRel.lastIndexOf('/') + 1)
          : fromRel;
      final toRel = normalizedDir.isEmpty ? baseName : '$normalizedDir/$baseName';
      if (toRel == fromRel) continue;
      try {
        final res = await widget.repository.moveFile(root.id, fromRel, toRel);
        doneOps.add(
          _UndoableOp(
            rootId: root.id,
            kind: 'move',
            fromRel: res.fromRel,
            toRel: res.toRel,
          ),
        );
      } catch (e) {
        errors.add('$baseName: ${_formatOpError(e)}');
      }
    }
    if (!mounted) return;
    if (doneOps.isNotEmpty) {
      _undoStack.add(
        _UndoableBatch(
          label: 'move ${doneOps.length} item(s)',
          ops: doneOps,
        ),
      );
      _selectedPaths.removeAll(doneOps.map((o) => o.fromRel));
    }
    setState(() {
      _opBusy = false;
      _opStatus = doneOps.isEmpty
          ? null
          : 'Moved ${doneOps.length} item(s) safely.';
      _opError = errors.isEmpty ? null : errors.join(' · ');
    });
    await _loadDirectory(root.id, _relDir, _offset);
  }

  Future<void> _undoLast() async {
    if (_undoStack.isEmpty || _opBusy) return;
    final batch = _undoStack.last;
    setState(() {
      _opBusy = true;
      _opError = null;
      _opStatus = null;
    });
    final failed = <String>[];
    var undone = 0;
    for (final op in batch.ops.reversed) {
      try {
        if (op.kind == 'rename') {
          await widget.repository.renameFile(op.rootId, op.toRel, op.fromRel);
        } else {
          await widget.repository.moveFile(op.rootId, op.toRel, op.fromRel);
        }
        undone++;
      } catch (e) {
        failed.add('${op.toRel}: ${_formatOpError(e)}');
      }
    }
    if (!mounted) return;
    if (failed.isEmpty) {
      _undoStack.removeLast();
    }
    setState(() {
      _opBusy = false;
      _opStatus = undone > 0 ? 'Undid ${batch.label} ($undone reversed).' : null;
      _opError = failed.isEmpty ? null : 'Undo failed: ${failed.join(' · ')}';
    });
    final root = _selectedRoot;
    if (root != null) {
      await _loadDirectory(root.id, _relDir, _offset);
    }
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
          if (!entry.isDir) ...[
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                FilledButton.icon(
                  onPressed: () async {
                    final scaffoldMessenger = ScaffoldMessenger.of(context);
                    try {
                      final search = await widget.repository.searchFilesPage(
                        SearchRequestDto(
                          text: entry.name,
                          rootId: root.id,
                          limit: 25,
                          offset: 0,
                        ),
                      );
                      final match = search.hits
                          .where((h) => h.relPath == entry.relPath)
                          .firstOrNull;
                      if (!mounted) return;
                      if (match == null) {
                        scaffoldMessenger.showSnackBar(
                          const SnackBar(
                            content: Text(
                              'File not indexed yet — click "Index root" first to preview.',
                            ),
                          ),
                        );
                        return;
                      }
                      onClose();
                      await showNexusFilePreview(
                        this.context,
                        repository: widget.repository,
                        fileId: match.fileId,
                        displayName: match.displayName,
                        relPath: match.relPath,
                        rootId: match.rootId,
                        ext: match.ext,
                        onOpenInEditor: widget.onOpenInEditor,
                      );
                    } catch (e) {
                      if (!mounted) return;
                      scaffoldMessenger.showSnackBar(
                        SnackBar(content: Text('Preview lookup failed: $e')),
                      );
                    }
                  },
                  icon: const Icon(Icons.preview_outlined, size: 18),
                  label: const Text('Preview'),
                ),
                FilledButton.tonalIcon(
                  onPressed: _opBusy
                      ? null
                      : () {
                          onClose();
                          _runSingleFileOp(root, entry, 'rename');
                        },
                  icon: const Icon(Icons.drive_file_rename_outline, size: 18),
                  label: const Text('Rename'),
                ),
                FilledButton.tonalIcon(
                  onPressed: _opBusy
                      ? null
                      : () {
                          onClose();
                          _runSingleFileOp(root, entry, 'copy');
                        },
                  icon: const Icon(Icons.file_copy_outlined, size: 18),
                  label: const Text('Copy'),
                ),
                FilledButton.tonalIcon(
                  onPressed: _opBusy
                      ? null
                      : () {
                          onClose();
                          _runSingleFileOp(root, entry, 'move');
                        },
                  icon: const Icon(Icons.drive_file_move_outlined, size: 18),
                  label: const Text('Move'),
                ),
                if (widget.onOpenInEditor != null)
                  OutlinedButton.icon(
                    onPressed: () {
                      onClose();
                      widget.onOpenInEditor!(root.id, entry.relPath);
                    },
                    icon: const Icon(Icons.edit_note_outlined, size: 18),
                    label: const Text('Open in Editor'),
                  ),
              ],
            ),
            const SizedBox(height: 8),
            const Divider(),
          ],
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
            'Original file location preserved; no overwrite allowed. '
            'Rename/Move support reversible Undo; Copy is non-destructive.',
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
            'Register a local folder root to browse and index files in place without moving originals.',
        badgeLabel: '0 roots',
        actionLabel: 'Add Folder Root',
        onAction: _promptAddRoot,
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
              OutlinedButton.icon(
                onPressed: _indexing ? null : _promptAddRoot,
                icon: const Icon(Icons.create_new_folder_outlined, size: 18),
                label: const Text('Add root'),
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
              FilterChip(
                avatar: const Icon(Icons.checklist, size: 16),
                label: Text(
                  _multiSelect
                      ? 'Multi-select (${_selectedPaths.length})'
                      : 'Multi-select',
                ),
                selected: _multiSelect,
                onSelected: (v) => setState(() {
                  _multiSelect = v;
                  if (!v) _selectedPaths.clear();
                }),
              ),
              if (_multiSelect) ...[
                TextButton(
                  onPressed: visible.where((e) => !e.isDir).isEmpty
                      ? null
                      : () => setState(() {
                            for (final e in visible.where((e) => !e.isDir)) {
                              _selectedPaths.add(e.relPath);
                            }
                          }),
                  child: const Text('Select visible'),
                ),
                TextButton(
                  onPressed: _selectedPaths.isEmpty
                      ? null
                      : () => setState(_selectedPaths.clear),
                  child: const Text('Clear'),
                ),
                FilledButton.tonalIcon(
                  onPressed: _selectedPaths.isEmpty || _opBusy
                      ? null
                      : () => _moveSelected(root),
                  icon: const Icon(Icons.drive_file_move_outlined, size: 18),
                  label: const Text('Move selected'),
                ),
              ],
              if (_undoStack.isNotEmpty)
                OutlinedButton.icon(
                  onPressed: _opBusy ? null : _undoLast,
                  icon: const Icon(Icons.undo, size: 18),
                  label: Text('Undo ${_undoStack.last.label}'),
                ),
            ],
          ),
        ),
        if (_opStatus != null || _opError != null)
          Padding(
            padding: const EdgeInsets.fromLTRB(
              NexusTokens.spaceLg,
              0,
              NexusTokens.spaceLg,
              NexusTokens.spaceSm,
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (_opStatus != null)
                  Text(
                    _opStatus!,
                    style: TextStyle(color: semantic.success),
                  ),
                if (_opError != null)
                  Text(
                    _opError!,
                    style: TextStyle(color: scheme.error),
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
                                    final checked =
                                        _selectedPaths.contains(entry.relPath);
                                    return ListTile(
                                      key: ValueKey(entry.relPath),
                                      selected: selected || checked,
                                      leading: _multiSelect && !entry.isDir
                                          ? Checkbox(
                                              value: checked,
                                              onChanged: (v) => setState(() {
                                                if (v == true) {
                                                  _selectedPaths
                                                      .add(entry.relPath);
                                                } else {
                                                  _selectedPaths
                                                      .remove(entry.relPath);
                                                }
                                              }),
                                            )
                                          : Icon(
                                              entry.isDir
                                                  ? Icons.folder_outlined
                                                  : Icons
                                                      .insert_drive_file_outlined,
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

/// Live Tantivy full-text/fuzzy search view with snippets, facets, pagination & cancel (`S4-P4.1-02`).
class NexusSearchView extends StatefulWidget {
  const NexusSearchView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusSearchView> createState() => _NexusSearchViewState();
}

class _NexusSearchViewState extends State<NexusSearchView> {
  static const int _pageSize = 25;

  final TextEditingController _queryController = TextEditingController();
  final TextEditingController _extController = TextEditingController();
  bool _fuzzy = false;
  bool _searching = false;
  bool _hasSearched = false;
  bool _cancelled = false;
  String _lastQuery = '';
  String? _selectedRootFilter;
  int _offset = 0;
  int _searchGen = 0;
  Object? _error;
  SearchPageDto? _page;
  List<RootDto> _roots = const [];

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _loadRoots();
    }
  }

  Future<void> _loadRoots() async {
    try {
      final roots = await widget.repository.listRoots();
      if (!mounted) return;
      setState(() => _roots = roots);
    } catch (_) {
      // Friendly formatter falls back to prettified slug labels.
    }
  }

  @override
  void dispose() {
    _queryController.dispose();
    _extController.dispose();
    super.dispose();
  }

  void _cancelSearch() {
    if (!_searching) return;
    _searchGen++;
    setState(() {
      _searching = false;
      _cancelled = true;
      _hasSearched = true;
    });
  }

  Future<void> _runSearch({int offset = 0}) async {
    final query = _queryController.text.trim();
    if (query.isEmpty) return;
    final gen = ++_searchGen;
    final ext = _extController.text.trim();
    setState(() {
      _searching = true;
      _cancelled = false;
      _error = null;
      _lastQuery = query;
      _offset = offset;
    });
    try {
      final result = await widget.repository.searchFilesPage(
        SearchRequestDto(
          text: query,
          rootId: _selectedRootFilter,
          ext: ext.isEmpty ? null : ext,
          fuzzy: _fuzzy,
          limit: _pageSize,
          offset: offset,
        ),
      );
      if (!mounted || gen != _searchGen) return;
      setState(() {
        _page = result;
        _cancelled = result.cancelled;
        _hasSearched = true;
        _searching = false;
      });
    } catch (e) {
      if (!mounted || gen != _searchGen) return;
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
    final page = _page;
    final hasPrev = _offset > 0;
    final hasNext =
        page != null && (_offset + page.hits.length) < page.totalHits;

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
                                  _searchGen++;
                                  _queryController.clear();
                                  setState(() {
                                    _searching = false;
                                    _cancelled = false;
                                    _hasSearched = false;
                                    _selectedRootFilter = null;
                                    _offset = 0;
                                    _page = null;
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
                  if (_searching)
                    OutlinedButton.icon(
                      onPressed: _cancelSearch,
                      icon: const Icon(Icons.cancel_outlined, size: 18),
                      label: const Text('Cancel'),
                    )
                  else
                    FilledButton(
                      onPressed: _queryController.text.trim().isEmpty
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
                  if (_selectedRootFilter != null)
                    InputChip(
                      label: Text(
                        'Folder: ${formatFriendlyRootLabel(_selectedRootFilter!, _roots)}',
                      ),
                      onDeleted: () {
                        setState(() => _selectedRootFilter = null);
                        if (_hasSearched) _runSearch();
                      },
                    ),
                ],
              ),
              if (page != null &&
                  !_cancelled &&
                  (page.facets.byExt.isNotEmpty ||
                      page.facets.byRoot.isNotEmpty)) ...[
                const SizedBox(height: 10),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: [
                    for (final b in page.facets.byExt)
                      FilterChip(
                        label: Text('.${b.value} (${b.count})'),
                        selected: _extController.text.trim().toLowerCase() ==
                            b.value.toLowerCase(),
                        onSelected: (selected) {
                          _extController.text = selected ? b.value : '';
                          _runSearch();
                        },
                      ),
                    for (final b in page.facets.byRoot)
                      FilterChip(
                        label: Text(
                          '${formatFriendlyRootLabel(b.value, _roots)} (${b.count})',
                        ),
                        selected: _selectedRootFilter == b.value,
                        onSelected: (selected) {
                          setState(
                            () =>
                                _selectedRootFilter = selected ? b.value : null,
                          );
                          _runSearch();
                        },
                      ),
                  ],
                ),
              ],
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
              : _cancelled
                  ? const NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.cancel_outlined,
                      title: 'Search cancelled',
                      description:
                          'The in-flight query was cancelled cooperatively.',
                      badgeLabel: 'cancelled',
                    )
                  : _error != null
                      ? _errorCard(
                          icon: Icons.search_off_outlined,
                          title: 'Search failed',
                          error: _error!,
                          onRetry: () => _runSearch(offset: _offset),
                        )
                      : page == null || page.hits.isEmpty
                          ? NexusEmptyState(
                              kind: NexusStateKind.empty,
                              icon: Icons.search_off_outlined,
                              title: 'No matches found',
                              description:
                                  'No indexed files matched "$_lastQuery". Try fuzzy matching or index more roots.',
                              badgeLabel: '0 hits',
                            )
                          : ListView.separated(
                              itemCount: page.hits.length,
                              separatorBuilder: (_, _) =>
                                  const Divider(height: 1),
                              itemBuilder: (context, index) {
                                final hit = page.hits[index];
                                return ListTile(
                                  key: ValueKey('search-${hit.fileId}'),
                                  leading: const Icon(
                                    Icons.description_outlined,
                                  ),
                                  onTap: () => showNexusFilePreview(
                                    context,
                                    repository: widget.repository,
                                    fileId: hit.fileId,
                                    displayName: hit.displayName,
                                    relPath: hit.relPath,
                                    rootId: hit.rootId,
                                    ext: hit.ext,
                                  ),
                                  title: Text(
                                    hit.displayName,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                  subtitle: Column(
                                    crossAxisAlignment:
                                        CrossAxisAlignment.start,
                                    children: [
                                      Text(
                                        '${formatFriendlyPath('${hit.rootId}/${hit.relPath}', _roots)} · '
                                        'Score ${hit.score.toStringAsFixed(3)}',
                                        style: TextStyle(
                                          color: scheme.onSurfaceVariant,
                                        ),
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                      if (hit.snippet != null &&
                                          hit.snippet!.isNotEmpty)
                                        Padding(
                                          padding:
                                              const EdgeInsets.only(top: 2),
                                          child: Text(
                                            hit.snippet!,
                                            maxLines: 2,
                                            overflow: TextOverflow.ellipsis,
                                          ),
                                        ),
                                    ],
                                  ),
                                );
                              },
                            ),
        ),
        if (page != null && page.totalHits > 0 && !_cancelled)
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
                  'Showing ${_offset + 1}–${_offset + page.hits.length} of ${page.totalHits} matches',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    TextButton.icon(
                      onPressed: hasPrev && !_searching
                          ? () => _runSearch(
                                offset: (_offset - _pageSize)
                                    .clamp(0, page.totalHits),
                              )
                          : null,
                      icon: const Icon(Icons.chevron_left),
                      label: const Text('Previous'),
                    ),
                    TextButton.icon(
                      onPressed: hasNext && !_searching
                          ? () => _runSearch(offset: _offset + _pageSize)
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

/// Live storage analytics and dry-run cleanup recommendations (`S2-P2.3-02`).
class NexusStorageView extends StatefulWidget {
  const NexusStorageView({
    super.key,
    required this.repository,
    this.onDrillDown,
    this.onOpenDuplicates,
    this.onOpenBin,
  });

  final NexusEngineRepository repository;
  final void Function({String? rootId, String? ext})? onDrillDown;
  final VoidCallback? onOpenDuplicates;
  final VoidCallback? onOpenBin;

  @override
  State<NexusStorageView> createState() => _NexusStorageViewState();
}

class _NexusStorageViewState extends State<NexusStorageView> {
  static const List<String> _kindFilters = [
    'all',
    'duplicate_copy',
    'large_file',
    'stale_file',
    'missing_entry',
  ];

  bool _loading = false;
  Object? _error;
  StorageSummaryDto? _summary;
  List<CleanupRecDto> _recs = const [];
  List<RootDto> _roots = const [];
  String _selectedKind = 'all';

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
      List<RootDto> roots = const [];
      try {
        roots = await widget.repository.listRoots();
      } catch (_) {
        // Keep friendly slug fallback if roots cannot be read.
      }
      final summary = await summaryFuture;
      final recs = await recsFuture;
      if (!mounted) return;
      setState(() {
        _summary = summary;
        _recs = recs;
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

  static const List<Color> _treemapPalette = [
    Color(0xFF0284C7), // sky-600
    Color(0xFF0D9488), // teal-600
    Color(0xFF4F46E5), // indigo-600
    Color(0xFF0891B2), // cyan-600
    Color(0xFF7C3AED), // violet-600
    Color(0xFF2563EB), // blue-600
    Color(0xFF059669), // emerald-600
    Color(0xFFD97706), // amber-600
  ];

  List<TreemapNode> _buildRootTreemapNodes(StorageSummaryDto summary) {
    return [
      for (var i = 0; i < summary.byRoot.length; i++)
        TreemapNode(
          id: 'root:${summary.byRoot[i].rootId}',
          label: formatFriendlyRootLabel(summary.byRoot[i].rootId, _roots),
          subtitle: formatBytes(summary.byRoot[i].totalBytes),
          value: summary.byRoot[i].totalBytes.toDouble(),
          color: _treemapPalette[i % _treemapPalette.length],
          rootId: summary.byRoot[i].rootId,
        ),
    ];
  }

  List<TreemapNode> _buildExtTreemapNodes(StorageSummaryDto summary) {
    return [
      for (var i = 0; i < summary.byExtension.length; i++)
        TreemapNode(
          id: 'ext:${summary.byExtension[i].ext}',
          label: summary.byExtension[i].ext.isEmpty
              ? '(no ext)'
              : '.${summary.byExtension[i].ext}',
          subtitle: formatBytes(summary.byExtension[i].totalBytes),
          value: summary.byExtension[i].totalBytes.toDouble(),
          color: _treemapPalette[i % _treemapPalette.length],
          ext: summary.byExtension[i].ext.isEmpty
              ? null
              : summary.byExtension[i].ext,
        ),
    ];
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
    final filteredRecs = _selectedKind == 'all'
        ? _recs
        : _recs.where((r) => r.kind == _selectedKind).toList(growable: false);
    final totalBytesSafe = summary.totalBytes > 0 ? summary.totalBytes : 1;

    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Wrap(
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          spacing: 12,
          runSpacing: 8,
          children: [
            Text(
              'Storage Overview',
              style: Theme.of(context).textTheme.titleLarge,
            ),
            FilledButton.tonalIcon(
              onPressed: () async {
                final changed = await showOnboardingWizardSheet(
                  context,
                  repository: widget.repository,
                );
                if (changed && mounted) {
                  _load();
                }
              },
              icon: const Icon(Icons.create_new_folder_outlined, size: 18),
              label: const Text('Add Drive / Folder'),
            ),
          ],
        ),
        const SizedBox(height: NexusTokens.spaceMd),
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
        SmartCleanupCard(
          repository: widget.repository,
          formatBytes: formatBytes,
          onOpenDuplicates: widget.onOpenDuplicates,
          onOpenBin: widget.onOpenBin,
          onCleanupCompleted: _load,
          onOpenSizeExplorer: widget.onDrillDown == null
              ? null
              : () => widget.onDrillDown!(),
        ),
        if (summary.byRoot.isNotEmpty || summary.byExtension.isNotEmpty) ...[
          const SizedBox(height: NexusTokens.spaceLg),
          StorageTreemap(
            rootNodes: _buildRootTreemapNodes(summary),
            extensionNodes: _buildExtTreemapNodes(summary),
            onSelectNode: (node) => widget.onDrillDown?.call(
              rootId: node.rootId,
              ext: node.ext,
            ),
          ),
          const SizedBox(height: NexusTokens.spaceLg),
          if (summary.byRoot.isNotEmpty) ...[
            Text(
              'Usage by Storage Root',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: NexusTokens.spaceSm),
            Card(
              child: Padding(
                padding: const EdgeInsets.all(NexusTokens.spaceMd),
                child: Column(
                  children: [
                    for (final r in summary.byRoot)
                      _breakdownRow(
                        context,
                        label: formatFriendlyRootLabel(r.rootId, _roots),
                        detail:
                            '${r.fileCount} files · ${formatBytes(r.totalBytes)}',
                        fraction: (r.totalBytes / totalBytesSafe).clamp(0.0, 1.0),
                      ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: NexusTokens.spaceMd),
          ],
          if (summary.byExtension.isNotEmpty) ...[
            Text(
              'Usage by Extension',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: NexusTokens.spaceSm),
            Card(
              child: Padding(
                padding: const EdgeInsets.all(NexusTokens.spaceMd),
                child: Column(
                  children: [
                    for (final e in summary.byExtension.take(10))
                      _breakdownRow(
                        context,
                        label: e.ext.isEmpty ? '(no ext)' : '.${e.ext}',
                        detail:
                            '${e.fileCount} files · ${formatBytes(e.totalBytes)}',
                        fraction: (e.totalBytes / totalBytesSafe).clamp(0.0, 1.0),
                      ),
                  ],
                ),
              ),
            ),
          ],
        ],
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
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: [
            for (final kind in _kindFilters)
              FilterChip(
                label: Text(kind == 'all' ? 'All' : kind),
                selected: _selectedKind == kind,
                onSelected: (_) => setState(() => _selectedKind = kind),
              ),
          ],
        ),
        const SizedBox(height: NexusTokens.spaceSm),
        if (filteredRecs.isEmpty)
          Card(
            child: Padding(
              padding: const EdgeInsets.all(NexusTokens.spaceLg),
              child: Text(
                _recs.isEmpty
                    ? 'No cleanup recommendations detected yet. Original files are never modified automatically.'
                    : 'No recommendations match filter "$_selectedKind".',
                style: TextStyle(color: scheme.onSurfaceVariant),
              ),
            ),
          )
        else
          for (final rec in filteredRecs)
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
        const SizedBox(height: NexusTokens.spaceMd),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceMd),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Icons.archive_outlined, color: scheme.primary),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Cold-Storage & Archive Policy',
                        style: Theme.of(context).textTheme.titleSmall,
                      ),
                      const SizedBox(height: 4),
                      Text(
                        'Large and stale recommendations remain strictly read-only. '
                        'Review duplicates and move candidates explicitly from Browse — NEXUS never deletes or relocates user originals automatically.',
                        style: Theme.of(context).textTheme.bodySmall?.copyWith(
                              color: scheme.onSurfaceVariant,
                            ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  Widget _breakdownRow(
    BuildContext context, {
    required String label,
    required String detail,
    required double fraction,
  }) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  label,
                  style: const TextStyle(fontWeight: FontWeight.w600),
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              Text(
                detail,
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: scheme.onSurfaceVariant,
                    ),
              ),
            ],
          ),
          const SizedBox(height: 4),
          LinearProgressIndicator(value: fraction, minHeight: 6),
        ],
      ),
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
  SecurityPostureDto? _posture;
  List<ConsentGrantDto> _consents = const [];
  String? _banner;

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
      SecurityPostureDto? posture;
      List<ConsentGrantDto> consents = const [];
      if (widget.repository.isEngineLinked) {
        try {
          posture = await widget.repository.getSecurityPosture();
        } catch (_) {
          // Honest absence when bridge refresh pending (`DEBT-007`).
        }
        try {
          consents = await widget.repository.listConsentGrants();
        } catch (_) {
          // Honest absence when bridge refresh pending (`DEBT-007`).
        }
      }
      if (!mounted) return;
      setState(() {
        _status = status;
        _posture = posture;
        _consents = consents;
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

  Future<void> _revoke(ConsentGrantDto grant) async {
    try {
      await widget.repository.revokeConsent(grant.provider, grant.scope);
      await _load();
      if (!mounted) return;
      setState(
        () => _banner =
            'Revoked consent for ${grant.provider}:${grant.scope} immediately.',
      );
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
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
    final scheme = Theme.of(context).colorScheme;
    final kind = !widget.repository.isEngineLinked || !status.configured
        ? NexusStateKind.offline
        : (status.connected ? NexusStateKind.empty : NexusStateKind.offline);

    final statusCard = NexusEmptyState(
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

    if (!widget.repository.isEngineLinked) {
      return statusCard;
    }

    final posture = _posture;
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        statusCard,
        if (_banner != null) ...[
          const SizedBox(height: NexusTokens.spaceSm),
          Text(
            _banner!,
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: scheme.primary,
                ),
          ),
        ],
        if (posture != null) ...[
          const SizedBox(height: NexusTokens.spaceMd),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(NexusTokens.spaceMd),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Security & Privacy Posture',
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                  const SizedBox(height: 8),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: [
                      NexusStatusPill(
                        icon: posture.offlineFirstEnforced
                            ? Icons.shield_outlined
                            : Icons.warning_amber_outlined,
                        label: posture.offlineFirstEnforced
                            ? 'Offline-first enforced'
                            : 'Offline-first disabled',
                        color: posture.offlineFirstEnforced
                            ? scheme.primary
                            : scheme.error,
                      ),
                      NexusStatusPill(
                        icon: posture.untrustedFirewallActive
                            ? Icons.verified_user_outlined
                            : Icons.warning_amber_outlined,
                        label: posture.untrustedFirewallActive
                            ? 'EC-16 firewall active'
                            : 'EC-16 firewall inactive',
                        color: posture.untrustedFirewallActive
                            ? scheme.primary
                            : scheme.error,
                      ),
                      NexusStatusPill(
                        icon: posture.sqliteAtRestEncrypted
                            ? Icons.lock_outlined
                            : Icons.lock_open_outlined,
                        label: posture.sqliteAtRestEncrypted
                            ? 'SQLite encrypted'
                            : 'SQLite unencrypted (DEBT-017)',
                        color: posture.sqliteAtRestEncrypted
                            ? scheme.primary
                            : scheme.tertiary,
                      ),
                      NexusStatusPill(
                        icon: posture.osKeystoreAvailable
                            ? Icons.key_outlined
                            : Icons.key_off_outlined,
                        label: posture.osKeystoreAvailable
                            ? 'OS keystore linked'
                            : 'OS keystore unavailable',
                        color: posture.osKeystoreAvailable
                            ? scheme.primary
                            : scheme.onSurfaceVariant,
                      ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  Text(
                    posture.summaryNote,
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                  ),
                ],
              ),
            ),
          ),
        ],
        const SizedBox(height: NexusTokens.spaceMd),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceMd),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Cloud Consent Grants (Default OFF)',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
                const SizedBox(height: 8),
                if (_consents.isEmpty)
                  Text(
                    'No cloud AI or remote provider consent grants recorded.',
                    style: TextStyle(color: scheme.onSurfaceVariant),
                  )
                else
                  for (final g in _consents)
                    ListTile(
                      contentPadding: EdgeInsets.zero,
                      leading: Icon(
                        g.isActive
                            ? Icons.cloud_done_outlined
                            : Icons.cloud_off_outlined,
                      ),
                      title: Text('${g.provider} · ${g.scope}'),
                      subtitle: Text(
                        g.isActive
                            ? 'Active since ${formatTimestampUtc(g.grantedAtMs)}'
                            : 'Revoked ${formatTimestampUtc(g.revokedAtMs ?? 0)}',
                      ),
                      trailing: g.isActive
                          ? OutlinedButton(
                              onPressed: () => _revoke(g),
                              child: const Text('Revoke'),
                            )
                          : null,
                    ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceMd),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Icons.file_copy_outlined, color: scheme.primary),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    'Conflict Policy & Relay Scope: Concurrent binary edits never CRDT-merge — '
                    'explicit conflict copies preserve both versions. Persistent zero-knowledge '
                    'DiskRelay (NXE1/NXM1) is verified; WAN TLS/QUIC relay server remains tracked under DEBT-020.',
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

/// Stateful dialog owning its [TextEditingController] so disposal happens safely
/// after the route exit animation completes.
class _DestinationPromptDialog extends StatefulWidget {
  const _DestinationPromptDialog({
    required this.title,
    required this.labelText,
    required this.initialValue,
    required this.confirmLabel,
  });

  final String title;
  final String labelText;
  final String initialValue;
  final String confirmLabel;

  @override
  State<_DestinationPromptDialog> createState() =>
      _DestinationPromptDialogState();
}

class _DestinationPromptDialogState extends State<_DestinationPromptDialog> {
  late final TextEditingController _controller;

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController(text: widget.initialValue);
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(widget.title),
      content: TextField(
        controller: _controller,
        autofocus: true,
        decoration: InputDecoration(
          labelText: widget.labelText,
          border: const OutlineInputBorder(),
        ),
        onSubmitted: (v) => Navigator.of(context).pop(v.trim()),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          onPressed: () => Navigator.of(context).pop(_controller.text.trim()),
          child: Text(widget.confirmLabel),
        ),
      ],
    );
  }
}

/// Honest local-first RAG & citation-verified AI Workspace view (`S5-P5.2-02`).
class NexusAiWorkspaceView extends StatefulWidget {
  const NexusAiWorkspaceView({
    super.key,
    required this.repository,
    this.initialPrompt,
    this.selectedModel,
  });

  final NexusEngineRepository repository;
  final String? initialPrompt;
  final String? selectedModel;

  @override
  State<NexusAiWorkspaceView> createState() => _NexusAiWorkspaceViewState();
}

class _NexusAiWorkspaceViewState extends State<NexusAiWorkspaceView> {
  final TextEditingController _promptController = TextEditingController();
  List<RootDto> _roots = const [];
  final Set<String> _selectedRootIds = <String>{};
  bool _loading = false;
  RagAnswerDto? _answer;
  Object? _error;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _loadRoots();
    }
    final initial = widget.initialPrompt?.trim();
    if (initial != null && initial.isNotEmpty) {
      _promptController.text = initial;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _submit();
      });
    }
  }

  @override
  void didUpdateWidget(covariant NexusAiWorkspaceView oldWidget) {
    super.didUpdateWidget(oldWidget);
    final nextPrompt = widget.initialPrompt?.trim();
    if (nextPrompt != null &&
        nextPrompt.isNotEmpty &&
        nextPrompt != oldWidget.initialPrompt?.trim()) {
      _promptController.text = nextPrompt;
      _submit();
    }
  }

  Future<void> _loadRoots() async {
    try {
      final roots = await widget.repository.listRoots();
      if (!mounted) return;
      setState(() => _roots = roots);
    } catch (_) {
      // Root scoping chips are optional enhancers.
    }
  }

  @override
  void dispose() {
    _promptController.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    final q = _promptController.text.trim();
    if (q.isEmpty || _loading) return;
    setState(() {
      _loading = true;
      _error = null;
      _answer = null;
    });
    try {
      final ans = await widget.repository.askLibraryRag(
        prompt: q,
        rootIds: _selectedRootIds.toList(growable: false),
        model: widget.selectedModel,
      );
      if (!mounted) return;
      setState(() {
        _answer = ans;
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

  void _openCitation(BuildContext context, RagCitationDto c) {
    final inferredExt = c.ext.isNotEmpty
        ? c.ext
        : (c.displayName.contains('.')
            ? c.displayName.split('.').last.toLowerCase()
            : 'txt');
    showNexusFilePreview(
      context,
      repository: widget.repository,
      fileId: c.fileId,
      displayName: c.displayName,
      relPath: c.relPath.isNotEmpty ? c.relPath : c.displayName,
      rootId: c.rootId,
      ext: inferredExt,
    );
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return _unlinkedCard(
        icon: Icons.auto_awesome_outlined,
        title: 'AI Workspace',
        description:
            'Local-first RAG Q&A with verifiable citations requires a linked Rust engine and local model (or explicit consent_grants opt-in).',
      );
    }

    final scheme = Theme.of(context).colorScheme;
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final surfaces = NexusSurfaceColors.of(context);
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            NexusStatusPill(
              icon: Icons.shield_outlined,
              label: 'Offline local-first',
              color: semantic.privacy,
            ),
            NexusStatusPill(
              icon: Icons.cloud_off_outlined,
              label: 'Cloud AI: default OFF',
              color: semantic.offline,
            ),
            if (widget.selectedModel != null &&
                widget.selectedModel!.isNotEmpty)
              NexusStatusPill(
                icon: Icons.memory_outlined,
                label: 'Model: ${widget.selectedModel}',
                color: surfaces.accentPrimary,
              ),
          ],
        ),
        if (_roots.isNotEmpty) ...[
          const SizedBox(height: 10),
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: [
                FilterChip(
                  label: const Text('All Drives'),
                  selected: _selectedRootIds.isEmpty,
                  onSelected: (_) => setState(_selectedRootIds.clear),
                ),
                for (final r in _roots) ...[
                  const SizedBox(width: 8),
                  FilterChip(
                    label: Text(formatFriendlyRootLabel(r.id, _roots)),
                    selected: _selectedRootIds.contains(r.id),
                    onSelected: (v) => setState(() {
                      if (v) {
                        _selectedRootIds.add(r.id);
                      } else {
                        _selectedRootIds.remove(r.id);
                      }
                    }),
                  ),
                ],
              ],
            ),
          ),
        ],
        const SizedBox(height: NexusTokens.spaceMd),
        Row(
          children: [
            Expanded(
              child: TextField(
                controller: _promptController,
                textInputAction: TextInputAction.send,
                onSubmitted: (_) => _submit(),
                onChanged: (_) => setState(() {}),
                decoration: const InputDecoration(
                  prefixIcon: Icon(Icons.question_answer_outlined),
                  labelText: 'Ask about your indexed files',
                  hintText: 'Answers require verifiable file citations',
                  border: OutlineInputBorder(),
                ),
              ),
            ),
            const SizedBox(width: 8),
            FilledButton(
              onPressed: _loading || _promptController.text.trim().isEmpty
                  ? null
                  : _submit,
              child: const Text('Ask'),
            ),
          ],
        ),
        if (_loading) ...[
          const SizedBox(height: 12),
          const LinearProgressIndicator(),
        ],
        const SizedBox(height: NexusTokens.spaceMd),
        if (_error != null)
          _errorCard(
            icon: Icons.psychology_alt_outlined,
            title: 'AI answer unavailable',
            error: _error!,
            onRetry: _submit,
          )
        else if (_answer != null) ...[
          if (_answer!.injectionWarnings.isNotEmpty)
            Card(
              color: scheme.errorContainer,
              child: Padding(
                padding: const EdgeInsets.all(NexusTokens.spaceMd),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Untrusted content warning (FR-AI-07)',
                      style: Theme.of(context).textTheme.titleSmall?.copyWith(
                            color: scheme.onErrorContainer,
                          ),
                    ),
                    const SizedBox(height: 4),
                    for (final w in _answer!.injectionWarnings)
                      Text(
                        '• $w',
                        style: TextStyle(color: scheme.onErrorContainer),
                      ),
                  ],
                ),
              ),
            ),
          NexusGlassCard(
            padding: const EdgeInsets.all(NexusTokens.spaceLg),
            enableHoverGlow: false,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  children: [
                    NexusStatusPill(
                      icon: Icons.memory_outlined,
                      label: 'Model: ${_answer!.modelId}',
                      color: scheme.primary,
                    ),
                    NexusStatusPill(
                      icon: _answer!.outboundNetworkUsed
                          ? Icons.cloud_upload_outlined
                          : Icons.verified_user_outlined,
                      label: _answer!.outboundNetworkUsed
                          ? 'Cloud opt-in used'
                          : 'Zero network egress',
                      color: _answer!.outboundNetworkUsed
                          ? semantic.warning
                          : semantic.success,
                    ),
                    if (_answer!.retrievedSourceCount > 0)
                      NexusStatusPill(
                        icon: Icons.menu_book_outlined,
                        label:
                            '${_answer!.retrievedSourceCount} source${_answer!.retrievedSourceCount == 1 ? '' : 's'}',
                        color: surfaces.accentPrimary,
                      ),
                    if (_answer!.rejectedMarkers.isNotEmpty)
                      NexusStatusPill(
                        icon: Icons.gpp_maybe_outlined,
                        label:
                            'Rejected unverified: ${_answer!.rejectedMarkers.join(', ')}',
                        color: semantic.warning,
                      ),
                    if (_answer!.hasUngroundedClaims)
                      NexusStatusPill(
                        icon: Icons.warning_amber_outlined,
                        label: 'Ungrounded answer (no valid citations)',
                        color: semantic.warning,
                      ),
                  ],
                ),
                const SizedBox(height: 12),
                SelectableText(_answer!.answer),
                if (_answer!.citations.isNotEmpty) ...[
                  const SizedBox(height: 12),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: [
                      for (final c in _answer!.citations)
                        ActionChip(
                          key: ValueKey('rag-citation-pill-${c.fileId}'),
                          avatar: Icon(
                            c.verified
                                ? Icons.verified_outlined
                                : Icons.warning_amber_outlined,
                            size: 16,
                            color: c.verified
                                ? semantic.success
                                : semantic.warning,
                          ),
                          label: Text(
                            '${c.displayName}${c.spanSummary.isNotEmpty ? ' · ${c.spanSummary}' : ''}',
                          ),
                          onPressed: () => _openCitation(context, c),
                        ),
                    ],
                  ),
                ],
              ],
            ),
          ),
          if (_answer!.citations.isNotEmpty) ...[
            const SizedBox(height: NexusTokens.spaceMd),
            Text(
              'Verified Citations',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 8),
            for (final c in _answer!.citations)
              Card(
                margin: const EdgeInsets.only(bottom: 8),
                child: ListTile(
                  onTap: () => _openCitation(context, c),
                  leading: Icon(
                    c.verified
                        ? Icons.verified_outlined
                        : Icons.warning_amber_outlined,
                    color: c.verified ? semantic.success : semantic.warning,
                  ),
                  title: Text(c.displayName),
                  subtitle: Text(
                    '#${c.fileId} · ${c.spanSummary}${c.excerpt.isNotEmpty ? '\n${c.excerpt}' : ''}',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                  ),
                  trailing: const Icon(Icons.open_in_new, size: 18),
                ),
              ),
          ],
        ] else
          const NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.auto_awesome_outlined,
            title: 'Ask grounded questions',
            description:
                'Untrusted file excerpts are isolated in XML delimiters and every claim must cite a real source span.',
          ),
      ],
    );
  }
}

/// Interactive relational-projection Knowledge Graph explorer with explainable
/// recommendations and approval-gated dry-run tag organization (`S5-P5.3-01`/`02`).
class NexusKnowledgeGraphView extends StatefulWidget {
  const NexusKnowledgeGraphView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusKnowledgeGraphView> createState() =>
      _NexusKnowledgeGraphViewState();
}

enum _KgTab { related, recommendations, tagPlan }

class _NexusKnowledgeGraphViewState extends State<NexusKnowledgeGraphView> {
  final TextEditingController _fileIdController = TextEditingController();
  double _minConfidence = 0.5;
  _KgTab _activeTab = _KgTab.related;
  bool _loading = false;
  bool _hasQueried = false;
  Object? _error;
  String? _statusBanner;
  int? _lastFileId;
  List<RelatedFileDto> _related = const [];
  List<RecommendationDto> _recommendations = const [];
  List<OrganizationPlanItemDto> _planItems = const [];
  final Set<String> _rejectedTags = <String>{};

  @override
  void dispose() {
    _fileIdController.dispose();
    super.dispose();
  }

  Future<void> _explore() async {
    final parsed = int.tryParse(_fileIdController.text.trim());
    if (parsed == null || parsed <= 0 || _loading) return;
    setState(() {
      _loading = true;
      _error = null;
      _statusBanner = null;
      _rejectedTags.clear();
    });
    try {
      final results = await Future.wait<Object>([
        widget.repository.getKgRelatedFiles(
          parsed,
          minConfidence: _minConfidence,
        ),
        widget.repository.getRecommendations(
          parsed,
          minKgConfidence: _minConfidence,
        ),
        widget.repository.planTagOrganization(parsed),
      ]);
      if (!mounted) return;
      setState(() {
        _lastFileId = parsed;
        _related = results[0] as List<RelatedFileDto>;
        _recommendations = results[1] as List<RecommendationDto>;
        _planItems = results[2] as List<OrganizationPlanItemDto>;
        _hasQueried = true;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _hasQueried = true;
        _loading = false;
      });
    }
  }

  Future<void> _approveTag(OrganizationPlanItemDto item) async {
    try {
      await widget.repository.approveTagSuggestion(
        item.fileId,
        item.tag,
        item.confidence,
      );
      if (!mounted) return;
      setState(() {
        _planItems = _planItems
            .map(
              (p) => p.tag == item.tag
                  ? OrganizationPlanItemDto(
                      fileId: p.fileId,
                      tag: p.tag,
                      confidence: p.confidence,
                      reason: p.reason,
                      source: p.source,
                      alreadyAttached: true,
                      requiresApproval: p.requiresApproval,
                      dryRun: p.dryRun,
                    )
                  : p,
            )
            .toList(growable: false);
        _rejectedTags.remove(item.tag);
        _statusBanner =
            'Approved and attached tag "${item.tag}" to File #${item.fileId}.';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _rejectTag(OrganizationPlanItemDto item) async {
    try {
      await widget.repository.rejectTagSuggestion(
        item.fileId,
        item.tag,
        reason: 'User rejected suggestion',
      );
      if (!mounted) return;
      setState(() {
        _rejectedTags.add(item.tag);
        _statusBanner =
            'Rejected tag "${item.tag}" (logged to audit; no tag attached).';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return _unlinkedCard(
        icon: Icons.hub_outlined,
        title: 'Knowledge Graph',
        description:
            'Relational-projection graph exploration requires a linked Rust engine.',
      );
    }

    final scheme = Theme.of(context).colorScheme;
    final parsed = int.tryParse(_fileIdController.text.trim());
    final parsedValid = parsed != null && parsed > 0;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              IndexedFilePicker(
                repository: widget.repository,
                label: 'Pick indexed file to explore',
                onSelected: (hit) {
                  setState(() => _fileIdController.text = '${hit.fileId}');
                  _explore();
                },
              ),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _fileIdController,
                      keyboardType: TextInputType.number,
                      onChanged: (_) => setState(() {}),
                      onSubmitted: (_) => _explore(),
                      decoration: const InputDecoration(
                        prefixIcon: Icon(Icons.hub_outlined),
                        labelText: 'Source File ID',
                        hintText: 'e.g. 1',
                        border: OutlineInputBorder(),
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: _loading || !parsedValid ? null : _explore,
                    child: const Text('Explore'),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Text(
                    'Min confidence: ${_minConfidence.toStringAsFixed(2)}',
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                  Expanded(
                    child: Slider(
                      value: _minConfidence,
                      min: 0.1,
                      max: 1.0,
                      divisions: 9,
                      onChanged: (v) => setState(() => _minConfidence = v),
                    ),
                  ),
                ],
              ),
              if (_hasQueried && _error == null) ...[
                const SizedBox(height: 6),
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    SegmentedButton<_KgTab>(
                      segments: [
                        ButtonSegment(
                          value: _KgTab.related,
                          label: Text('Related (${_related.length})'),
                        ),
                        ButtonSegment(
                          value: _KgTab.recommendations,
                          label:
                              Text('Recommendations (${_recommendations.length})'),
                        ),
                        ButtonSegment(
                          value: _KgTab.tagPlan,
                          label: Text('Tag Plan (${_planItems.length})'),
                        ),
                      ],
                      selected: {_activeTab},
                      onSelectionChanged: (sel) =>
                          setState(() => _activeTab = sel.first),
                    ),
                    NexusStatusPill(
                      icon: Icons.verified_user_outlined,
                      label: 'Dry run · approval required',
                      color: scheme.primary,
                    ),
                  ],
                ),
              ],
              if (_statusBanner != null) ...[
                const SizedBox(height: 8),
                Text(
                  _statusBanner!,
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: scheme.primary,
                      ),
                ),
              ],
            ],
          ),
        ),
        if (_loading) const LinearProgressIndicator(),
        const Divider(height: 1),
        Expanded(
          child: !_hasQueried
              ? SingleChildScrollView(
                  padding: const EdgeInsets.all(NexusTokens.spaceMd),
                  child: KnowledgeGraphCanvas(
                    repository: widget.repository,
                    maxNodes: 40,
                  ),
                )
              : _error != null
                  ? _errorCard(
                      icon: Icons.hub_outlined,
                      title: 'Graph query failed',
                      error: _error!,
                      onRetry: _explore,
                    )
                  : _buildTabBody(scheme),
        ),
      ],
    );
  }

  Widget _buildTabBody(ColorScheme scheme) {
    switch (_activeTab) {
      case _KgTab.related:
        if (_related.isEmpty) {
          return const NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.hub_outlined,
            title: 'No related files found',
            description:
                'No ingested graph edges met the selected confidence threshold for this file.',
            badgeLabel: '0 links',
          );
        }
        return ListView.separated(
          itemCount: _related.length,
          separatorBuilder: (_, _) => const Divider(height: 1),
          itemBuilder: (context, index) {
            final link = _related[index];
            return ListTile(
              leading: const Icon(Icons.link_outlined),
              title: Text('File ID #${link.fileId}'),
              subtitle: Text(
                '${link.sharedEntityCount} shared entities · '
                'max confidence ${link.maxConfidence.toStringAsFixed(2)}',
                style: TextStyle(color: scheme.onSurfaceVariant),
              ),
            );
          },
        );
      case _KgTab.recommendations:
        if (_recommendations.isEmpty) {
          return const NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.auto_awesome_outlined,
            title: 'No recommendations yet',
            description:
                'No files shared graph entities, tags, or formats with this file.',
            badgeLabel: '0 recs',
          );
        }
        return ListView.separated(
          itemCount: _recommendations.length,
          separatorBuilder: (_, _) => const Divider(height: 1),
          itemBuilder: (context, index) {
            final rec = _recommendations[index];
            return ListTile(
              leading: const Icon(Icons.auto_awesome_outlined),
              title: Text(
                'File ID #${rec.fileId} · score ${rec.score.toStringAsFixed(2)}',
              ),
              subtitle: Wrap(
                spacing: 6,
                runSpacing: 4,
                children: [
                  for (final r in rec.reasons)
                    Chip(
                      label: Text(r),
                      visualDensity: VisualDensity.compact,
                    ),
                ],
              ),
            );
          },
        );
      case _KgTab.tagPlan:
        if (_planItems.isEmpty) {
          return NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.label_outline,
            title: 'No tag suggestions',
            description:
                'Deterministic classification found no tag proposals for File #${_lastFileId ?? 0}.',
            badgeLabel: 'dry run',
          );
        }
        return ListView.separated(
          itemCount: _planItems.length,
          separatorBuilder: (_, _) => const Divider(height: 1),
          itemBuilder: (context, index) {
            final item = _planItems[index];
            final rejected = _rejectedTags.contains(item.tag);
            return ListTile(
              leading: const Icon(Icons.label_outline),
              title: Wrap(
                spacing: 8,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  Text('#${item.tag}'),
                  Text(
                    '${(item.confidence * 100).round()}% · ${item.source}',
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                  ),
                  if (item.alreadyAttached)
                    NexusStatusPill(
                      icon: Icons.check_circle_outline,
                      label: 'Attached',
                      color: scheme.primary,
                    )
                  else if (rejected)
                    NexusStatusPill(
                      icon: Icons.block_outlined,
                      label: 'Rejected',
                      color: scheme.error,
                    ),
                ],
              ),
              subtitle: Text(
                item.reason,
                style: TextStyle(color: scheme.onSurfaceVariant),
              ),
                      trailing: item.alreadyAttached
                  ? null
                  : Wrap(
                      spacing: 6,
                      children: [
                        OutlinedButton(
                          onPressed: rejected ? null : () => _rejectTag(item),
                          child: const Text('Reject'),
                        ),
                        FilledButton.tonal(
                          onPressed: () => _approveTag(item),
                          child: const Text('Approve'),
                        ),
                      ],
                    ),
            );
          },
        );
    }
  }
}

/// Honest, conflict-safe UTF-8 editor session view (`S6-P6.1-01`).
///
/// Surfaces undo/redo, dirty state, external-edit conflicts, non-clobbering conflict
/// copies, and honest read-only refusal for unsupported binary formats.
class NexusEditorsView extends StatefulWidget {
  const NexusEditorsView({
    super.key,
    required this.repository,
    this.initialRootId,
    this.initialRelPathHint,
    this.recoveryDir = 'recovery',
  });

  final NexusEngineRepository repository;
  final String? initialRootId;
  final String? initialRelPathHint;
  final String recoveryDir;

  @override
  State<NexusEditorsView> createState() => _NexusEditorsViewState();
}

class _NexusEditorsViewState extends State<NexusEditorsView> {
  final TextEditingController _rootIdController = TextEditingController();
  final TextEditingController _fileIdController = TextEditingController();
  final TextEditingController _editorController = TextEditingController();
  List<FormatSupportDto> _formats = const [];
  List<FormatFidelityDto> _fidelity = const [];
  List<RecoveryDraftDto> _drafts = const [];
  EditSessionDto? _session;
  bool _loading = false;
  bool _hasConflict = false;
  bool _suppressEdit = false;
  String? _statusMessage;
  String? _browseHint;
  Object? _error;

  @override
  void initState() {
    super.initState();
    if (widget.initialRootId != null && widget.initialRootId!.isNotEmpty) {
      _rootIdController.text = widget.initialRootId!;
    }
    _browseHint = widget.initialRelPathHint;
    if (widget.repository.isEngineLinked) {
      _loadFormats();
      _loadFidelityAndDrafts();
    }
  }

  @override
  void dispose() {
    _rootIdController.dispose();
    _fileIdController.dispose();
    _editorController.dispose();
    super.dispose();
  }

  Future<void> _loadFormats() async {
    try {
      final fmts = await widget.repository.getSupportedEditFormats();
      if (!mounted) return;
      setState(() => _formats = fmts);
    } catch (_) {
      // Optional metadata strip; errors surface honestly when opening a file.
    }
  }

  Future<void> _loadFidelityAndDrafts() async {
    try {
      final report = await widget.repository.getFormatFidelityReport();
      if (mounted) setState(() => _fidelity = report);
    } catch (_) {
      // Honest absence when endpoint pending FRB refresh.
    }
    try {
      final drafts =
          await widget.repository.listRecoveryDrafts(widget.recoveryDir);
      if (mounted) setState(() => _drafts = drafts);
    } catch (_) {
      // Honest absence when endpoint pending FRB refresh.
    }
  }

  Future<void> _recoverDraft(RecoveryDraftDto draft) async {
    final rootId = _rootIdController.text.trim();
    if (rootId.isEmpty) {
      setState(() {
        _statusMessage = 'Enter Root ID before recovering "${draft.sessionId}".';
      });
      return;
    }
    try {
      final res = await widget.repository.recoverEditSession(
        rootId,
        widget.recoveryDir,
        draft.sessionId,
      );
      if (!mounted) return;
      _syncEditorText(res.session.content);
      setState(() {
        _session = res.session;
        _hasConflict = res.externalChangedSinceOpen;
        _error = null;
        _statusMessage = res.externalChangedSinceOpen
            ? 'Recovered "${draft.sessionId}" — external disk change detected; use Save Conflict Copy.'
            : 'Recovered draft "${draft.sessionId}".';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _discardDraft(RecoveryDraftDto draft) async {
    try {
      await widget.repository.discardRecoveryDraft(
        widget.recoveryDir,
        draft.sessionId,
      );
      if (!mounted) return;
      setState(() {
        _drafts = _drafts
            .where((d) => d.sessionId != draft.sessionId)
            .toList(growable: false);
        _statusMessage = 'Discarded recovery draft "${draft.sessionId}".';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  void _syncEditorText(String text) {
    if (_editorController.text == text) return;
    _suppressEdit = true;
    _editorController.value = TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
    _suppressEdit = false;
  }

  Future<void> _open() async {
    final fileId = int.tryParse(_fileIdController.text.trim());
    if (fileId == null || fileId <= 0 || _loading) return;
    final sid = 'ui-$fileId';
    setState(() {
      _loading = true;
      _error = null;
      _hasConflict = false;
      _statusMessage = null;
    });
    try {
      final session = await widget.repository.openEditSession(sid, fileId);
      if (!mounted) return;
      _syncEditorText(session.content);
      setState(() {
        _session = session;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _session = null;
        _error = e;
        _loading = false;
      });
    }
  }

  Future<void> _onTextChanged(String text) async {
    final s = _session;
    if (_suppressEdit || s == null) return;
    try {
      final updated = await widget.repository.applyEditText(s.sessionId, text);
      if (!mounted) return;
      setState(() {
        _session = updated;
        _statusMessage = null;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _undo() async {
    final s = _session;
    if (s == null || !s.canUndo) return;
    try {
      final updated = await widget.repository.undoEdit(s.sessionId);
      if (!mounted) return;
      _syncEditorText(updated.content);
      setState(() => _session = updated);
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _redo() async {
    final s = _session;
    if (s == null || !s.canRedo) return;
    try {
      final updated = await widget.repository.redoEdit(s.sessionId);
      if (!mounted) return;
      _syncEditorText(updated.content);
      setState(() => _session = updated);
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _save() async {
    final s = _session;
    final rootId = _rootIdController.text.trim();
    if (s == null || rootId.isEmpty) return;
    setState(() {
      _loading = true;
      _error = null;
      _statusMessage = null;
    });
    try {
      final saved = await widget.repository.saveEditSession(s.sessionId, rootId);
      if (!mounted) return;
      setState(() {
        _session = saved;
        _hasConflict = false;
        _loading = false;
        _statusMessage = 'Saved ${saved.relPath} atomically.';
      });
    } on NexusError catch (e) {
      if (!mounted) return;
      setState(() {
        _loading = false;
        _hasConflict = e.code == NexusErrorCode.conflict;
        _error = e;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _loading = false;
        _error = e;
      });
    }
  }

  Future<void> _saveConflictCopy() async {
    final s = _session;
    final rootId = _rootIdController.text.trim();
    if (s == null || rootId.isEmpty) return;
    final now = DateTime.now().toUtc();
    final stamp =
        '${now.year}${now.month.toString().padLeft(2, '0')}${now.day.toString().padLeft(2, '0')}T'
        '${now.hour.toString().padLeft(2, '0')}${now.minute.toString().padLeft(2, '0')}Z';
    try {
      final copyRel =
          await widget.repository.saveEditConflictCopy(s.sessionId, rootId, stamp);
      if (!mounted) return;
      setState(() {
        _error = null;
        _hasConflict = false;
        _statusMessage = 'Saved conflict copy: $copyRel (original preserved).';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _close() async {
    final s = _session;
    if (s == null) return;
    await widget.repository.closeEditSession(s.sessionId);
    if (!mounted) return;
    _syncEditorText('');
    setState(() {
      _session = null;
      _hasConflict = false;
      _error = null;
      _statusMessage = 'Session closed without modifying disk.';
    });
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return _unlinkedCard(
        icon: Icons.edit_note_outlined,
        title: 'Editors',
        description:
            'Conflict-safe UTF-8 edit sessions require a linked Rust engine.',
      );
    }

    final scheme = Theme.of(context).colorScheme;
    final s = _session;
    final fileIdValid = (int.tryParse(_fileIdController.text.trim()) ?? 0) > 0;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              IndexedFilePicker(
                repository: widget.repository,
                label: 'Pick editable text/Markdown/CSV/TSV file',
                filterExtensions: const {'txt', 'md', 'markdown', 'csv', 'tsv'},
                onSelected: (hit) {
                  setState(() {
                    _rootIdController.text = hit.rootId;
                    _fileIdController.text = '${hit.fileId}';
                  });
                  _open();
                },
              ),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  SizedBox(
                    width: 140,
                    child: TextField(
                      controller: _rootIdController,
                      onChanged: (_) => setState(() {}),
                      decoration: const InputDecoration(
                        labelText: 'Root ID',
                        hintText: 'e.g. r1',
                        isDense: true,
                        border: OutlineInputBorder(),
                      ),
                    ),
                  ),
                  SizedBox(
                    width: 140,
                    child: TextField(
                      controller: _fileIdController,
                      keyboardType: TextInputType.number,
                      onChanged: (_) => setState(() {}),
                      onSubmitted: (_) => _open(),
                      decoration: const InputDecoration(
                        labelText: 'File ID',
                        hintText: 'e.g. 1',
                        isDense: true,
                        border: OutlineInputBorder(),
                      ),
                    ),
                  ),
                  FilledButton(
                    onPressed: _loading || !fileIdValid ? null : _open,
                    child: const Text('Open'),
                  ),
                  if (MediaQuery.sizeOf(context).width < 900)
                    OutlinedButton.icon(
                      onPressed: () {
                        showModalBottomSheet<void>(
                          context: context,
                          isScrollControlled: true,
                          builder: (ctx) => SafeArea(
                            child: SizedBox(
                              height: 460,
                              child: _buildSidePanel(ctx),
                            ),
                          ),
                        );
                      },
                      icon: const Icon(Icons.info_outline, size: 18),
                      label: const Text('Fidelity & Recovery'),
                    ),
                  if (s != null) ...[
                    OutlinedButton.icon(
                      onPressed: s.canUndo ? _undo : null,
                      icon: const Icon(Icons.undo, size: 18),
                      label: const Text('Undo'),
                    ),
                    OutlinedButton.icon(
                      onPressed: s.canRedo ? _redo : null,
                      icon: const Icon(Icons.redo, size: 18),
                      label: const Text('Redo'),
                    ),
                    FilledButton.tonalIcon(
                      onPressed:
                          _loading || _rootIdController.text.trim().isEmpty
                              ? null
                              : _save,
                      icon: const Icon(Icons.save_outlined, size: 18),
                      label: const Text('Save'),
                    ),
                    if (_hasConflict)
                      FilledButton.icon(
                        onPressed: _saveConflictCopy,
                        icon: const Icon(Icons.file_copy_outlined, size: 18),
                        label: const Text('Save Conflict Copy'),
                      ),
                    TextButton(
                      onPressed: _close,
                      child: const Text('Close'),
                    ),
                  ],
                ],
              ),
              if (_formats.isNotEmpty) ...[
                const SizedBox(height: 8),
                Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  children: [
                    for (final f in _formats)
                      NexusStatusPill(
                        icon: switch (f.currentTier) {
                          'full_round_trip' => Icons.edit_outlined,
                          'structured_edit' => Icons.code_outlined,
                          _ => Icons.lock_outline,
                        },
                        label: switch (f.currentTier) {
                          'full_round_trip' => '${f.formatId} (edit)',
                          'structured_edit' => '${f.formatId} (xml patch)',
                          _ => '${f.formatId} (read-only)',
                        },
                        color: switch (f.currentTier) {
                          'full_round_trip' ||
                          'structured_edit' =>
                            scheme.primary,
                          _ => scheme.onSurfaceVariant,
                        },
                      ),
                  ],
                ),
              ],
              if (s != null) ...[
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    Text(
                      s.relPath,
                      style: Theme.of(context).textTheme.titleSmall,
                    ),
                    NexusStatusPill(
                      icon: s.isDirty
                          ? Icons.edit_note
                          : Icons.check_circle_outline,
                      label: s.isDirty ? 'Dirty' : s.state,
                      color: s.isDirty ? scheme.tertiary : scheme.primary,
                    ),
                  ],
                ),
              ],
              if (_browseHint != null && _browseHint!.isNotEmpty) ...[
                const SizedBox(height: 6),
                Text(
                  'Selected from Browse: $_browseHint — enter indexed File ID to open.',
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: scheme.onSurfaceVariant,
                      ),
                ),
              ],
              if (_statusMessage != null) ...[
                const SizedBox(height: 6),
                Text(
                  _statusMessage!,
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: scheme.primary,
                      ),
                ),
              ],
            ],
          ),
        ),
        if (_loading) const LinearProgressIndicator(),
        if (_error != null)
          Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: NexusTokens.spaceLg,
              vertical: 6,
            ),
            child: Card(
              color: scheme.errorContainer,
              child: Padding(
                padding: const EdgeInsets.all(12),
                child: Row(
                  children: [
                    Icon(
                      _hasConflict
                          ? Icons.warning_amber_outlined
                          : Icons.error_outline,
                      color: scheme.onErrorContainer,
                    ),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        _hasConflict
                            ? 'External edit conflict detected — original file preserved. Use "Save Conflict Copy" to keep both versions.'
                            : _error.toString(),
                        style: TextStyle(color: scheme.onErrorContainer),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        const Divider(height: 1),
        Expanded(
          child: LayoutBuilder(
            builder: (context, constraints) {
              final editorPane = s == null
                  ? const NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.edit_note_outlined,
                      title: 'Open a text file to edit',
                      description:
                          'Full round-trip editing is supported for UTF-8 TXT, Markdown, CSV, and TSV with atomic saves and EC-11 conflict protection.',
                    )
                  : Padding(
                      padding: const EdgeInsets.all(NexusTokens.spaceLg),
                      child: TextField(
                        key: const ValueKey('editor-buffer'),
                        controller: _editorController,
                        maxLines: null,
                        expands: true,
                        textAlignVertical: TextAlignVertical.top,
                        style: const TextStyle(fontFamily: 'monospace'),
                        onChanged: _onTextChanged,
                        decoration: const InputDecoration(
                          border: OutlineInputBorder(),
                          hintText: 'UTF-8 document contents',
                        ),
                      ),
                    );
              if (constraints.maxWidth < 900) {
                return editorPane;
              }
              return Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Expanded(child: editorPane),
                  const VerticalDivider(width: 1),
                  SizedBox(width: 320, child: _buildSidePanel(context)),
                ],
              );
            },
          ),
        ),
      ],
    );
  }

  Widget _buildSidePanel(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      children: [
        Row(
          children: [
            Expanded(
              child: Text(
                'Crash Recovery Drafts',
                style: Theme.of(context).textTheme.titleSmall,
              ),
            ),
            IconButton(
              tooltip: 'Refresh drafts & fidelity',
              icon: const Icon(Icons.refresh, size: 18),
              onPressed: _loadFidelityAndDrafts,
            ),
          ],
        ),
        if (_drafts.isEmpty)
          Text(
            'No pending NXRS crash-recovery drafts.',
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                ),
          )
        else
          for (final d in _drafts)
            Card(
              margin: const EdgeInsets.symmetric(vertical: 4),
              child: Padding(
                padding: const EdgeInsets.all(10),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      d.relPath,
                      style: const TextStyle(fontWeight: FontWeight.w600),
                      overflow: TextOverflow.ellipsis,
                    ),
                    Text(
                      '${d.sessionId} · ${formatBytes(d.byteLen)}',
                      style: Theme.of(context).textTheme.bodySmall?.copyWith(
                            color: scheme.onSurfaceVariant,
                          ),
                    ),
                    const SizedBox(height: 6),
                    Wrap(
                      spacing: 6,
                      children: [
                        FilledButton.tonal(
                          onPressed: () => _recoverDraft(d),
                          child: const Text('Recover'),
                        ),
                        OutlinedButton(
                          onPressed: () => _discardDraft(d),
                          child: const Text('Discard'),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
        const SizedBox(height: NexusTokens.spaceMd),
        const Divider(),
        const SizedBox(height: NexusTokens.spaceSm),
        Text(
          'Format Fidelity & Limitations',
          style: Theme.of(context).textTheme.titleSmall,
        ),
        const SizedBox(height: 6),
        if (_fidelity.isEmpty)
          Text(
            'Format fidelity details appear once the Rust bridge is linked.',
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                ),
          )
        else
          for (final f in _fidelity)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 4),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    '${f.formatId.toUpperCase()} · ${f.currentTier} → ${f.targetTier}',
                    style: const TextStyle(fontWeight: FontWeight.w600),
                  ),
                  Text(
                    f.note,
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                  ),
                ],
              ),
            ),
      ],
    );
  }
}

/// Atmospheric Hero Intent Bar & Dynamic 4-Card Bento Home Dashboard (`Subphase 1.2.2`).
class NexusHomeView extends StatefulWidget {
  const NexusHomeView({
    super.key,
    required this.repository,
    required this.onNavigate,
    required this.onOpenSpotlight,
    this.onOpenTab,
    this.onAskAi,
    this.showOnboarding = false,
    this.onDismissOnboarding,
  });

  final NexusEngineRepository repository;
  final ValueChanged<NexusDestination> onNavigate;
  final VoidCallback onOpenSpotlight;
  final void Function(NexusSpace space, String tabId)? onOpenTab;
  final ValueChanged<String>? onAskAi;
  final bool showOnboarding;
  final VoidCallback? onDismissOnboarding;

  @override
  State<NexusHomeView> createState() => _NexusHomeViewState();
}

class _NexusHomeViewState extends State<NexusHomeView> {
  final TextEditingController _askController = TextEditingController();
  bool _askAiMode = false;
  List<RootDto> _roots = const [];
  List<RichSearchHitDto> _recentFiles = const [];
  StorageSummaryDto? _summary;
  List<ExpiryFindingDto> _expiryFindings = const [];
  int _largeFileCount = 0;
  bool _loading = false;
  bool _scanningExpiry = false;

  @override
  void dispose() {
    _askController.dispose();
    super.dispose();
  }

  void _submitHomeAsk() {
    final q = _askController.text.trim();
    if (q.isEmpty) return;
    if (widget.onAskAi != null) {
      widget.onAskAi!(q);
    } else {
      widget.onNavigate(NexusDestination.aiWorkspace);
    }
  }

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _loadDashboard();
    }
  }

  Future<void> _loadDashboard() async {
    setState(() => _loading = true);
    List<RootDto> roots = const [];
    List<RichSearchHitDto> recent = const [];
    StorageSummaryDto? summary;
    List<ExpiryFindingDto> expiry = const [];
    var largeCount = 0;

    try {
      roots = await widget.repository.listRoots();
    } catch (_) {}
    try {
      final page = await widget.repository.searchFilesPage(
        const SearchRequestDto(text: '', limit: 6, offset: 0),
      );
      recent = page.hits;
    } catch (_) {}
    try {
      summary = await widget.repository.getStorageSummary();
    } catch (_) {}
    try {
      final recs = await widget.repository.getCleanupRecommendations(
        minLargeBytes: 100 * 1024 * 1024,
        limit: 50,
      );
      largeCount = recs.where((r) => r.kind == 'large_file').length;
    } catch (_) {}
    try {
      expiry = await widget.repository.listExpiryFindings(limit: 8);
    } catch (_) {}

    if (!mounted) return;
    setState(() {
      _roots = roots;
      _recentFiles = recent;
      _summary = summary;
      _expiryFindings = expiry;
      _largeFileCount = largeCount;
      _loading = false;
    });
  }

  Future<void> _scanExpiryRadar() async {
    if (!widget.repository.isEngineLinked || _scanningExpiry) return;
    setState(() => _scanningExpiry = true);
    try {
      final found = await widget.repository.scanExpiryRadar(
        maxFiles: 200,
        limit: 8,
      );
      if (!mounted) return;
      setState(() {
        _expiryFindings = found;
        _scanningExpiry = false;
      });
    } catch (_) {
      if (!mounted) return;
      setState(() => _scanningExpiry = false);
    }
  }

  Future<void> _openAddWizard() async {
    final changed = await showOnboardingWizardSheet(
      context,
      repository: widget.repository,
    );
    if (changed && mounted) {
      _loadDashboard();
    }
  }

  void _openDuplicates() {
    if (widget.onOpenTab != null) {
      widget.onOpenTab!(NexusSpace.storageStudio, 'duplicates');
    } else {
      widget.onNavigate(NexusDestination.storageIntelligence);
    }
  }

  void _openSizeExplorer() {
    if (widget.onOpenTab != null) {
      widget.onOpenTab!(NexusSpace.storageStudio, 'size-explorer');
    } else {
      widget.onNavigate(NexusDestination.storageIntelligence);
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final scheme = Theme.of(context).colorScheme;
    final linked = widget.repository.isEngineLinked;

    final isCompactScreen = MediaQuery.of(context).size.width < 600;

    return ListView(
      padding: EdgeInsets.all(
        isCompactScreen ? NexusTokens.spaceMd : NexusTokens.spaceLg,
      ),
      children: [
        // Hero Intent Header
        Center(
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 760),
            child: Column(
              children: [
                Text(
                  'NEXUS — Universal File Intelligence',
                  textAlign: TextAlign.center,
                  style: isCompactScreen
                      ? Theme.of(context).textTheme.titleLarge
                      : Theme.of(context).textTheme.headlineSmall,
                ),
                const SizedBox(height: 6),
                Text(
                  'Local-first search, reading, and organization without moving your files.',
                  textAlign: TextAlign.center,
                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                        color: scheme.onSurfaceVariant,
                      ),
                ),
                const SizedBox(height: NexusTokens.spaceMd),
                NexusGlassCard(
                  key: const ValueKey('hero-intent-bar'),
                  borderRadius: NexusTokens.radiusXl,
                  padding: const EdgeInsets.symmetric(
                    horizontal: 16,
                    vertical: 10,
                  ),
                  semanticLabel: 'Search files, media, or ask your library',
                  onTap: _askAiMode ? null : widget.onOpenSpotlight,
                  child: LayoutBuilder(
                    builder: (ctx, barConstraints) {
                      final compactBar = barConstraints.maxWidth < 560 ||
                          MediaQuery.textScalerOf(ctx).scale(14) > 18;
                      final icon = Icon(
                        _askAiMode
                            ? Icons.auto_awesome_outlined
                            : Icons.search_rounded,
                        color: _askAiMode
                            ? surfaces.accentSecondary
                            : surfaces.accentPrimary,
                        size: 22,
                      );
                      final inputOrPrompt = _askAiMode
                          ? TextField(
                              key: const ValueKey('hero-ask-input'),
                              controller: _askController,
                              autofocus: true,
                              textInputAction: TextInputAction.send,
                              onSubmitted: (_) => _submitHomeAsk(),
                              decoration: const InputDecoration(
                                hintText:
                                    'Ask a cited question about your files...',
                                border: InputBorder.none,
                                isDense: true,
                              ),
                            )
                          : Text(
                              isCompactScreen
                                  ? 'Search or ask your library...'
                                  : 'Search files, media, or ask your library...',
                              style: Theme.of(ctx)
                                  .textTheme
                                  .bodyLarge
                                  ?.copyWith(color: scheme.onSurfaceVariant),
                              overflow: TextOverflow.ellipsis,
                            );
                      final actionOrKey = _askAiMode
                          ? FilledButton.tonalIcon(
                              key: const ValueKey('hero-ask-send'),
                              onPressed: _submitHomeAsk,
                              icon: const Icon(Icons.send_rounded, size: 16),
                              label: const Text('Ask'),
                            )
                          : (isCompactScreen
                              ? const SizedBox.shrink()
                              : Container(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 8,
                                    vertical: 4,
                                  ),
                                  decoration: BoxDecoration(
                                    color: surfaces.elevated,
                                    borderRadius: BorderRadius.circular(8),
                                    border:
                                        Border.all(color: surfaces.hairline),
                                  ),
                                  child: Text(
                                    'Ctrl+K',
                                    style: Theme.of(ctx).textTheme.labelSmall,
                                  ),
                                ));
                      final askToggle = FilterChip(
                        key: const ValueKey('hero-ask-ai-toggle'),
                        avatar: Icon(
                          Icons.auto_awesome_outlined,
                          size: 15,
                          color: _askAiMode
                              ? surfaces.accentSecondary
                              : scheme.onSurfaceVariant,
                        ),
                        label: const Text('Ask AI'),
                        selected: _askAiMode,
                        onSelected: (v) => setState(() => _askAiMode = v),
                      );
                      if (compactBar) {
                        return Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            Row(
                              children: [
                                icon,
                                const SizedBox(width: 10),
                                Expanded(child: inputOrPrompt),
                              ],
                            ),
                            const SizedBox(height: 8),
                            Wrap(
                              spacing: 8,
                              runSpacing: 6,
                              alignment: WrapAlignment.end,
                              crossAxisAlignment: WrapCrossAlignment.center,
                              children: [actionOrKey, askToggle],
                            ),
                          ],
                        );
                      }
                      return Row(
                        children: [
                          icon,
                          const SizedBox(width: 12),
                          Expanded(child: inputOrPrompt),
                          const SizedBox(width: 8),
                          actionOrKey,
                          const SizedBox(width: 8),
                          askToggle,
                        ],
                      );
                    },
                  ),
                ),
                const SizedBox(height: 12),
                Wrap(
                  alignment: WrapAlignment.center,
                  spacing: 8,
                  runSpacing: 6,
                  children: [
                    NexusStatusPill(
                      icon: Icons.shield_outlined,
                      label: 'Offline Core',
                      color: semantic.privacy,
                    ),
                    NexusStatusPill(
                      icon: linked
                          ? Icons.verified_outlined
                          : Icons.info_outline,
                      label: linked ? 'Engine Active' : 'Engine Unlinked',
                      color: linked ? semantic.success : semantic.unlinked,
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),

        // Quick 1-Tap Spaces Grid (makes navigation effortless on mobile & desktop).
        Wrap(
          key: const ValueKey('home-quick-spaces'),
          spacing: 8,
          runSpacing: 8,
          alignment: WrapAlignment.center,
          children: [
            ActionChip(
              avatar: const Icon(Icons.photo_library_outlined, size: 16),
              label: const Text('Gallery'),
              onPressed: () => widget.onNavigate(NexusDestination.images),
            ),
            ActionChip(
              avatar: const Icon(Icons.description_outlined, size: 16),
              label: const Text('Docs'),
              onPressed: () => widget.onNavigate(NexusDestination.documents),
            ),
            ActionChip(
              avatar: const Icon(Icons.videocam_outlined, size: 16),
              label: const Text('Videos'),
              onPressed: () => widget.onNavigate(NexusDestination.videos),
            ),
            ActionChip(
              avatar: const Icon(Icons.audio_file_outlined, size: 16),
              label: const Text('Audio'),
              onPressed: () => widget.onNavigate(NexusDestination.audio),
            ),
            ActionChip(
              avatar: const Icon(Icons.auto_awesome_outlined, size: 16),
              label: const Text('Ask AI'),
              onPressed: () => widget.onNavigate(NexusDestination.aiWorkspace),
            ),
            ActionChip(
              avatar: const Icon(Icons.file_copy_outlined, size: 16),
              label: const Text('Duplicates'),
              onPressed: _openDuplicates,
            ),
          ],
        ),
        const SizedBox(height: NexusTokens.spaceMd),

        if (widget.showOnboarding) ...[
          _buildQuickStartCard(context),
          const SizedBox(height: NexusTokens.spaceMd),
        ],

        if (_loading) ...[
          const LinearProgressIndicator(),
          const SizedBox(height: NexusTokens.spaceMd),
        ],

        // Dynamic 4-Card Responsive Bento Grid
        LayoutBuilder(
          builder: (context, constraints) {
            final twoCol = constraints.maxWidth >= 820;
            final cards = [
              _buildRecentFilesCard(context),
              _buildDrivesCard(context),
              _buildStorageHealthCard(context),
              _buildQuickActionsCard(context),
            ];
            if (!twoCol) {
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  for (var i = 0; i < cards.length; i++) ...[
                    cards[i],
                    if (i < cards.length - 1)
                      const SizedBox(height: NexusTokens.spaceMd),
                  ],
                ],
              );
            }
            return Column(
              children: [
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(child: cards[0]),
                    const SizedBox(width: NexusTokens.spaceMd),
                    Expanded(child: cards[1]),
                  ],
                ),
                const SizedBox(height: NexusTokens.spaceMd),
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(child: cards[2]),
                    const SizedBox(width: NexusTokens.spaceMd),
                    Expanded(child: cards[3]),
                  ],
                ),
              ],
            );
          },
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        _buildUpcomingActionableCard(context),
      ],
    );
  }

  Widget _buildUpcomingActionableCard(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final linked = widget.repository.isEngineLinked;
    return NexusGlassCard(
      key: const ValueKey('bento-upcoming-actionable'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.event_available_outlined, color: surfaces.accentPrimary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Upcoming & Actionable',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              if (linked)
                TextButton.icon(
                  key: const ValueKey('expiry-radar-scan'),
                  onPressed: _scanningExpiry ? null : _scanExpiryRadar,
                  icon: _scanningExpiry
                      ? const SizedBox(
                          width: 14,
                          height: 14,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        )
                      : const Icon(Icons.radar_outlined, size: 16),
                  label: Text(_scanningExpiry ? 'Scanning…' : 'Scan Docs'),
                ),
            ],
          ),
          const SizedBox(height: 8),
          if (!linked)
            Text(
              'Link the local engine to detect expiring policies, renewals, warranties, and due dates offline.',
              style: Theme.of(context).textTheme.bodySmall,
            )
          else if (_expiryFindings.isEmpty)
            Text(
              'No upcoming dates found yet. Click "Scan Docs" to check indexed documents locally.',
              style: Theme.of(context)
                  .textTheme
                  .bodySmall
                  ?.copyWith(color: scheme.onSurfaceVariant),
            )
          else
            Column(
              children: _expiryFindings.take(6).map((item) {
                return ListTile(
                  dense: true,
                  contentPadding: EdgeInsets.zero,
                  leading: NexusStatusPill(
                    icon: Icons.calendar_today_outlined,
                    label: item.dateIso,
                    color: surfaces.accentSecondary,
                  ),
                  title: Text(
                    item.displayName,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  subtitle: Text(
                    item.excerpt.isNotEmpty
                        ? item.excerpt
                        : formatFriendlyPath(
                            '${item.rootId}/${item.relPath}',
                            _roots,
                          ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  trailing: Text(
                    item.category.replaceAll('_', ' '),
                    style: Theme.of(context).textTheme.labelSmall,
                  ),
                  onTap: () => showNexusFilePreview(
                    context,
                    repository: widget.repository,
                    fileId: item.fileId,
                    displayName: item.displayName,
                    relPath: item.relPath,
                    rootId: item.rootId,
                    ext: item.ext,
                  ),
                );
              }).toList(growable: false),
            ),
        ],
      ),
    );
  }

  Widget _buildQuickStartCard(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final surfaces = NexusSurfaceColors.of(context);
    return NexusGlassCard(
      key: const ValueKey('onboarding-card'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.rocket_launch_outlined, color: surfaces.accentPrimary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Quick Start — Privacy-First Workflow',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              TextButton(
                onPressed: widget.onDismissOnboarding,
                child: const Text('Dismiss'),
              ),
            ],
          ),
          const SizedBox(height: 8),
          const Text(
            '1. Add a drive or folder — originals stay untouched in place.',
          ),
          const Text(
            '2. Search, preview, and organize offline with zero uploads.',
          ),
          const Text(
            '3. Optional: enable local AI or self-hosted encrypted sync anytime.',
          ),
          const SizedBox(height: 10),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            children: [
              if (widget.repository.isEngineLinked)
                FilledButton.icon(
                  onPressed: _openAddWizard,
                  icon: const Icon(Icons.create_new_folder_outlined, size: 18),
                  label: const Text('Add Drive / Folder'),
                ),
              FilledButton.tonalIcon(
                onPressed: () => widget.onNavigate(NexusDestination.browse),
                icon: const Icon(Icons.folder_open_outlined, size: 18),
                label: const Text('Open Library'),
              ),
              OutlinedButton.icon(
                onPressed: () => widget.onNavigate(NexusDestination.settings),
                icon: const Icon(Icons.tune_outlined, size: 18),
                label: const Text('Privacy & Settings'),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            'Tip: press Ctrl/Cmd+K anytime to search or jump across workspaces.',
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                ),
          ),
        ],
      ),
    );
  }

  Widget _buildRecentFilesCard(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    return NexusGlassCard(
      key: const ValueKey('bento-recent-files'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.history_rounded, color: surfaces.accentPrimary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Recent Files',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              TextButton(
                onPressed: () => widget.onNavigate(NexusDestination.browse),
                child: const Text('View all'),
              ),
            ],
          ),
          const SizedBox(height: 8),
          if (!widget.repository.isEngineLinked)
            Text(
              'Link the desktop engine to see recently indexed files here.',
              style: Theme.of(context).textTheme.bodySmall,
            )
          else if (_recentFiles.isEmpty)
            Text(
              'No indexed files yet. Add a folder to populate your workspace.',
              style: Theme.of(context).textTheme.bodySmall,
            )
          else
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final hit in _recentFiles)
                  InkWell(
                    borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                    onTap: () => showNexusFilePreview(
                      context,
                      repository: widget.repository,
                      fileId: hit.fileId,
                      displayName: hit.displayName,
                      relPath: hit.relPath,
                      rootId: hit.rootId,
                      ext: hit.ext,
                    ),
                    child: Container(
                      width: 210,
                      padding: const EdgeInsets.all(10),
                      decoration: BoxDecoration(
                        color: surfaces.surface,
                        borderRadius:
                            BorderRadius.circular(NexusTokens.radiusMd),
                        border: Border.all(color: surfaces.hairline),
                      ),
                      child: Row(
                        children: [
                          Icon(
                            Icons.insert_drive_file_outlined,
                            color: surfaces.accentSecondary,
                            size: 20,
                          ),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  hit.displayName,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: const TextStyle(
                                    fontWeight: FontWeight.w600,
                                    fontSize: 13,
                                  ),
                                ),
                                Text(
                                  formatFriendlyPath(
                                    '${hit.rootId}/${hit.relPath}',
                                    _roots,
                                  ),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: Theme.of(context)
                                      .textTheme
                                      .labelSmall
                                      ?.copyWith(color: scheme.onSurfaceVariant),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
              ],
            ),
        ],
      ),
    );
  }

  Widget _buildDrivesCard(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    return NexusGlassCard(
      key: const ValueKey('bento-indexed-drives'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.storage_outlined, color: surfaces.accentSecondary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Indexed Drives & Folders',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              if (widget.repository.isEngineLinked)
                IconButton(
                  tooltip: 'Add Drive / Folder',
                  onPressed: _openAddWizard,
                  icon: const Icon(Icons.add_circle_outline, size: 20),
                ),
            ],
          ),
          const SizedBox(height: 8),
          if (!widget.repository.isEngineLinked)
            Text(
              'Registered folders appear here once the local engine is active.',
              style: Theme.of(context).textTheme.bodySmall,
            )
          else if (_roots.isEmpty)
            Text(
              'No folders indexed yet. Click + to register your first drive or folder.',
              style: Theme.of(context).textTheme.bodySmall,
            )
          else
            Column(
              children: [
                for (final root in _roots.take(5))
                  ListTile(
                    dense: true,
                    contentPadding: EdgeInsets.zero,
                    leading: Icon(
                      Icons.folder_rounded,
                      color: root.availability == Availability.online
                          ? semantic.success
                          : semantic.offline,
                    ),
                    title: Text(
                      root.label,
                      overflow: TextOverflow.ellipsis,
                    ),
                    subtitle: Text(
                      root.availability == Availability.online
                          ? 'Online · In place'
                          : 'Offline',
                      style: Theme.of(context).textTheme.labelSmall,
                    ),
                    trailing: const Icon(Icons.chevron_right, size: 18),
                    onTap: () => widget.onNavigate(NexusDestination.browse),
                  ),
              ],
            ),
        ],
      ),
    );
  }

  Widget _buildStorageHealthCard(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final summary = _summary;

    return NexusGlassCard(
      key: const ValueKey('bento-storage-health'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.pie_chart_outline, color: surfaces.accentPrimary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Storage Health',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              TextButton(
                onPressed: () =>
                    widget.onNavigate(NexusDestination.storageIntelligence),
                child: const Text('Studio'),
              ),
            ],
          ),
          const SizedBox(height: 8),
          if (summary == null)
            Text(
              widget.repository.isEngineLinked
                  ? 'No storage summary yet. Index a folder to analyze disk usage.'
                  : 'Real storage health metrics appear once the local engine is linked.',
              style: Theme.of(context).textTheme.bodySmall,
            )
          else ...[
            Text(
              '${summary.totalActiveFiles} active files · ${formatBytes(summary.totalBytes)} indexed',
              style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
            ),
            const SizedBox(height: 10),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                ActionChip(
                  avatar: Icon(
                    Icons.file_copy_outlined,
                    size: 16,
                    color: semantic.warning,
                  ),
                  label: Text(
                    'Reclaimable Duplicates: ${formatBytes(summary.reclaimableDuplicateBytes)}',
                  ),
                  onPressed: _openDuplicates,
                ),
                ActionChip(
                  avatar: Icon(
                    Icons.data_usage_outlined,
                    size: 16,
                    color: surfaces.accentPrimary,
                  ),
                  label: Text('Large Files: $_largeFileCount'),
                  onPressed: _openSizeExplorer,
                ),
              ],
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildQuickActionsCard(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    return NexusGlassCard(
      key: const ValueKey('bento-quick-actions'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.bolt_outlined, color: surfaces.accentSecondary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Quick Actions',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              FilledButton.tonalIcon(
                onPressed: widget.repository.isEngineLinked
                    ? _openAddWizard
                    : () => widget.onNavigate(NexusDestination.browse),
                icon: const Icon(Icons.create_new_folder_outlined, size: 18),
                label: const Text('Add Folder'),
              ),
              FilledButton.tonalIcon(
                onPressed: () =>
                    widget.onNavigate(NexusDestination.aiWorkspace),
                icon: const Icon(Icons.auto_awesome_outlined, size: 18),
                label: const Text('Open AI Workspace'),
              ),
              OutlinedButton.icon(
                onPressed: _openDuplicates,
                icon: const Icon(Icons.file_copy_outlined, size: 18),
                label: const Text('Duplicate Studio'),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
