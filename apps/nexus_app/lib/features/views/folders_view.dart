import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/locked_folders_settings_card.dart'
    show showFolderPinDialog;
import '../../shared/widgets/nexus_empty_state.dart';
import '../onboarding/onboarding_wizard_sheet.dart';
import '../../shared/widgets/scaled_thumb_image.dart';
import '../../shared/widgets/thumbnail_cache.dart';
import 'connected_views.dart' show formatBytes;

enum _FolderSort {
  recent('recent', 'Recent'),
  largest('largest', 'Largest'),
  name('name', 'Name'),
  count('count', 'Items');

  const _FolderSort(this.wire, this.label);
  final String wire;
  final String label;
}

/// Visual Gallery-style Folders grid with rounded-square covers, `items · size`
/// subtitles, quick-access `Favourites` / `Bin` pills, `Recent ↑↓` sort toggle,
/// and root-contained `New folder` creation (`Subphase 7.2.2`).
class FoldersView extends StatefulWidget {
  const FoldersView({
    super.key,
    required this.repository,
    this.rootIds = const [],
    this.mediaOnly = false,
    this.showOverflowMenu = true,
    this.newFolderRequestCount = 0,
    this.onOpenFolder,
    this.onOpenFavourites,
    this.onOpenBin,
    this.onOpenSettings,
  });

  final NexusEngineRepository repository;
  final List<String> rootIds;
  final bool mediaOnly;
  final bool showOverflowMenu;
  final int newFolderRequestCount;
  final ValueChanged<FolderSummaryDto>? onOpenFolder;
  final VoidCallback? onOpenFavourites;
  final VoidCallback? onOpenBin;
  final VoidCallback? onOpenSettings;

  @override
  State<FoldersView> createState() => _FoldersViewState();
}

class _FoldersViewState extends State<FoldersView> {
  List<FolderSummaryDto> _folders = const [];
  List<RootDto> _roots = const [];
  _FolderSort _sort = _FolderSort.recent;
  bool _loading = false;
  bool _scanning = false;
  String _scanLabel = '';
  Object? _error;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  @override
  void didUpdateWidget(covariant FoldersView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.rootIds.join(',') != widget.rootIds.join(',') ||
        oldWidget.mediaOnly != widget.mediaOnly) {
      _load();
    }
    if (widget.newFolderRequestCount != oldWidget.newFolderRequestCount) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _promptNewFolder();
      });
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final results = await Future.wait([
        widget.repository.listFolderSummaries(
          rootIds: widget.rootIds,
          mediaOnly: widget.mediaOnly,
          sort: _sort.wire,
        ),
        widget.repository.listRoots().catchError((_) => const <RootDto>[]),
      ]);
      if (!mounted) return;
      setState(() {
        _folders = results[0] as List<FolderSummaryDto>;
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

  Future<void> _pullToRefresh() async {
    if (!widget.repository.isEngineLinked) return;
    final online = _roots.where((r) => r.availability.name == 'online').toList();
    if (online.isNotEmpty) {
      setState(() {
        _scanning = true;
        _scanLabel = 'Scanning ${online.first.label} (1/${online.length})…';
      });
      for (var i = 0; i < online.length; i++) {
        if (!mounted) return;
        setState(() {
          _scanLabel = 'Scanning ${online[i].label} (${i + 1}/${online.length})…';
        });
        try {
          await widget.repository.indexRoot(online[i].id, computeHashes: false);
        } catch (_) {}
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

  void _cycleSort() {
    const values = _FolderSort.values;
    final next = values[(_sort.index + 1) % values.length];
    setState(() => _sort = next);
    _load();
  }

  Future<void> _showFolderOptions(FolderSummaryDto folder) async {
    final action = await showModalBottomSheet<String>(
      context: context,
      showDragHandle: true,
      builder: (ctx) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            ListTile(
              title: Text(
                folder.name,
                style: Theme.of(ctx).textTheme.titleMedium,
                overflow: TextOverflow.ellipsis,
              ),
              subtitle: Text(
                folder.relPath.isEmpty ? folder.rootId : folder.relPath,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            const Divider(height: 1),
            ListTile(
              key: const ValueKey('folder-sheet-hide'),
              leading: const Icon(Icons.visibility_off_outlined),
              title: const Text('Hide / Ignore folder'),
              subtitle: const Text(
                'Removes from Gallery & Folders without moving original files.',
              ),
              onTap: () => Navigator.of(ctx).pop('hide'),
            ),
            ListTile(
              key: const ValueKey('folder-sheet-lock'),
              leading: const Icon(Icons.lock_outline),
              title: const Text('Lock folder with PIN'),
              subtitle: const Text(
                'Hides from Gallery, Folders & Search until unlocked. Zero file moves.',
              ),
              onTap: () => Navigator.of(ctx).pop('lock'),
            ),
            const SizedBox(height: 8),
          ],
        ),
      ),
    );
    if (action == 'lock' && mounted) {
      final pin = await showFolderPinDialog(
        context,
        title: 'Lock "${folder.name}"',
        subtitle:
            'Set a PIN (salted Argon2id hash). Original files are never moved or modified.',
        actionLabel: 'Lock Folder',
        confirmPin: true,
      );
      if (pin == null || !mounted) return;
      try {
        await widget.repository.lockFolder(folder.rootId, folder.relPath, pin);
        if (!mounted) return;
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              'Locked "${folder.name}". Unlock anytime in Settings → Locked Folders.',
            ),
          ),
        );
        await _load();
      } catch (e) {
        if (!mounted) return;
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Failed to lock folder: $e')),
        );
      }
      return;
    }
    if (action != 'hide' || !mounted) return;
    try {
      await widget.repository.hideFolder(folder.rootId, folder.relPath);
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            'Hidden "${folder.name}". Unhide anytime in Settings → Hidden Folders.',
          ),
        ),
      );
      await _load();
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Could not hide folder: $e')),
      );
    }
  }

  Future<void> _promptNewFolder() async {
    if (_roots.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Add a storage folder root first before creating subfolders.'),
        ),
      );
      return;
    }

    final created = await showDialog<bool>(
      context: context,
      builder: (_) => _NewFolderDialog(
        roots: _roots,
        repository: widget.repository,
      ),
    );
    if (created == true && mounted) {
      _load();
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.folder_outlined,
        title: 'Engine unlinked',
        description:
            'Visual folders grid and safe folder creation require a linked Rust engine.',
        badgeLabel: 'No mock data shown',
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(
            NexusTokens.spaceLg,
            NexusTokens.spaceMd,
            NexusTokens.spaceSm,
            NexusTokens.spaceSm,
          ),
          child: Row(
            children: [
              Expanded(
                child: Wrap(
                  spacing: 10,
                  runSpacing: 8,
                  children: [
                    _QuickPillButton(
                      key: const ValueKey('folders-pill-favourites'),
                      icon: Icons.star_outline_rounded,
                      label: 'Favourites',
                      onTap: widget.onOpenFavourites,
                    ),
                    _QuickPillButton(
                      key: const ValueKey('folders-pill-bin'),
                      icon: Icons.delete_outline_rounded,
                      label: 'Bin',
                      onTap: widget.onOpenBin,
                    ),
                  ],
                ),
              ),
              TextButton.icon(
                key: const ValueKey('folders-sort-toggle'),
                onPressed: _cycleSort,
                icon: Icon(
                  Icons.swap_vert_rounded,
                  size: 18,
                  color: surfaces.accentPrimary,
                ),
                label: Text(
                  _sort.label,
                  style: TextStyle(color: surfaces.accentPrimary),
                ),
              ),
              if (widget.showOverflowMenu)
                PopupMenuButton<String>(
                  key: const ValueKey('folders-overflow-menu'),
                  icon: const Icon(Icons.more_vert_rounded),
                  tooltip: 'More options',
                  onSelected: (value) {
                    switch (value) {
                      case 'new_folder':
                        _promptNewFolder();
                      case 'settings':
                        widget.onOpenSettings?.call();
                      case 'bin':
                        widget.onOpenBin?.call();
                      case 'favourites':
                        widget.onOpenFavourites?.call();
                    }
                  },
                  itemBuilder: (_) => const [
                    PopupMenuItem(
                      value: 'new_folder',
                      child: Text('New folder'),
                    ),
                    PopupMenuItem(
                      value: 'settings',
                      child: Text('Settings'),
                    ),
                    PopupMenuItem(
                      value: 'bin',
                      child: Text('Bin'),
                    ),
                    PopupMenuItem(
                      value: 'favourites',
                      child: Text('Favourites'),
                    ),
                  ],
                ),
            ],
          ),
        ),
        if (_scanning)
          Container(
            key: const ValueKey('folders-scan-banner'),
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
        Expanded(
          child: _error != null
              ? Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text('Folders load error: $_error'),
                      const SizedBox(height: 8),
                      FilledButton.tonal(
                        onPressed: _load,
                        child: const Text('Retry'),
                      ),
                    ],
                  ),
                )
              : _folders.isEmpty
                  ? NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.folder_open_outlined,
                      title: 'No folders indexed yet',
                      description:
                          'Add a drive or folder root to browse your library as visual folders.',
                      actionLabel: _roots.isNotEmpty
                          ? 'New folder'
                          : 'Add & Scan Folders',
                      onAction: _roots.isNotEmpty
                          ? _promptNewFolder
                          : () async {
                              final changed = await showOnboardingWizardSheet(
                                context,
                                repository: widget.repository,
                              );
                              if (changed && mounted) {
                                _load();
                              }
                            },
                    )
                  : RefreshIndicator(
                      onRefresh: _pullToRefresh,
                      child: GridView.builder(
                        physics: const AlwaysScrollableScrollPhysics(),
                        padding: const EdgeInsets.all(NexusTokens.spaceLg),
                      gridDelegate:
                          const SliverGridDelegateWithMaxCrossAxisExtent(
                        maxCrossAxisExtent: 260,
                        mainAxisSpacing: 18,
                        crossAxisSpacing: 16,
                        childAspectRatio: 0.84,
                      ),
                      itemCount: _folders.length,
                      itemBuilder: (context, index) {
                        final f = _folders[index];
                        final itemWord = f.itemCount == 1 ? 'item' : 'items';
                        return InkWell(
                          key: ValueKey('folder-card-${f.rootId}-${f.relPath}'),
                          borderRadius: BorderRadius.circular(16),
                          onTap: () => widget.onOpenFolder?.call(f),
                          onLongPress: () => _showFolderOptions(f),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Expanded(
                                child: ClipRRect(
                                  borderRadius: BorderRadius.circular(16),
                                  child: _FolderCoverThumb(
                                    folder: f,
                                    repository: widget.repository,
                                  ),
                                ),
                              ),
                              const SizedBox(height: 8),
                              Text(
                                f.name,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: Theme.of(context)
                                    .textTheme
                                    .titleSmall
                                    ?.copyWith(fontWeight: FontWeight.w600),
                              ),
                              const SizedBox(height: 2),
                              Text(
                                '${f.itemCount} $itemWord · ${formatBytes(f.totalBytes)}',
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: Theme.of(context)
                                    .textTheme
                                    .bodySmall
                                    ?.copyWith(color: scheme.onSurfaceVariant),
                              ),
                            ],
                          ),
                        );
                      },
                      ),
                    ),
        ),
      ],
    );
  }
}

class _QuickPillButton extends StatelessWidget {
  const _QuickPillButton({
    super.key,
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    return Material(
      color: surfaces.surface,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: BorderSide(color: surfaces.hairline),
      ),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(12),
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(icon, size: 18, color: surfaces.accentPrimary),
              const SizedBox(width: 8),
              Text(
                label,
                style: Theme.of(context)
                    .textTheme
                    .labelLarge
                    ?.copyWith(fontWeight: FontWeight.w500),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _FolderCoverThumb extends StatelessWidget {
  const _FolderCoverThumb({
    required this.folder,
    required this.repository,
  });

  final FolderSummaryDto folder;
  final NexusEngineRepository repository;

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final ids = folder.previewFileIds.isNotEmpty
        ? folder.previewFileIds
        : (folder.coverFileId != null ? [folder.coverFileId!] : const <int>[]);

    if (ids.length >= 4) {
      return Column(
        children: [
          Expanded(
            child: Row(
              children: [
                Expanded(child: _SingleThumb(fileId: ids[0], repository: repository)),
                const SizedBox(width: 2),
                Expanded(child: _SingleThumb(fileId: ids[1], repository: repository)),
              ],
            ),
          ),
          const SizedBox(height: 2),
          Expanded(
            child: Row(
              children: [
                Expanded(child: _SingleThumb(fileId: ids[2], repository: repository)),
                const SizedBox(width: 2),
                Expanded(child: _SingleThumb(fileId: ids[3], repository: repository)),
              ],
            ),
          ),
        ],
      );
    }

    if (ids.isEmpty) {
      return ColoredBox(
        color: surfaces.elevated,
        child: const Center(
          child: Icon(Icons.folder_outlined, size: 42),
        ),
      );
    }
    return _SingleThumb(fileId: ids.first, repository: repository);
  }
}

class _SingleThumb extends StatefulWidget {
  const _SingleThumb({required this.fileId, required this.repository});

  final int fileId;
  final NexusEngineRepository repository;

  @override
  State<_SingleThumb> createState() => _SingleThumbState();
}

class _SingleThumbState extends State<_SingleThumb> {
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
  void didUpdateWidget(covariant _SingleThumb oldWidget) {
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
          Icons.folder_outlined,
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

class _NewFolderDialog extends StatefulWidget {
  const _NewFolderDialog({
    required this.roots,
    required this.repository,
  });

  final List<RootDto> roots;
  final NexusEngineRepository repository;

  @override
  State<_NewFolderDialog> createState() => _NewFolderDialogState();
}

class _NewFolderDialogState extends State<_NewFolderDialog> {
  late String _selectedRoot;
  final _nameCtrl = TextEditingController();
  String? _dialogError;
  bool _submitting = false;

  @override
  void initState() {
    super.initState();
    _selectedRoot = widget.roots.first.id;
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    final name = _nameCtrl.text.trim();
    if (name.isEmpty) {
      setState(() => _dialogError = 'Enter a folder name.');
      return;
    }
    setState(() {
      _submitting = true;
      _dialogError = null;
    });
    try {
      await widget.repository.createFolder(
        rootId: _selectedRoot,
        relPath: name,
      );
      if (mounted) Navigator.of(context).pop(true);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _submitting = false;
        _dialogError = e.toString();
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('New folder'),
      content: SizedBox(
        width: 360,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (widget.roots.length > 1) ...[
              DropdownButtonFormField<String>(
                initialValue: _selectedRoot,
                isExpanded: true,
                decoration: const InputDecoration(
                  labelText: 'Storage root',
                  border: OutlineInputBorder(),
                ),
                items: widget.roots
                    .map(
                      (r) => DropdownMenuItem(
                        value: r.id,
                        child: Text(r.label, overflow: TextOverflow.ellipsis),
                      ),
                    )
                    .toList(growable: false),
                onChanged: _submitting
                    ? null
                    : (v) {
                        if (v != null) setState(() => _selectedRoot = v);
                      },
              ),
              const SizedBox(height: 12),
            ],
            TextField(
              key: const ValueKey('new-folder-name'),
              controller: _nameCtrl,
              autofocus: true,
              enabled: !_submitting,
              decoration: const InputDecoration(
                labelText: 'Folder name',
                hintText: 'e.g. Trips 2027',
                border: OutlineInputBorder(),
              ),
            ),
            if (_dialogError != null) ...[
              const SizedBox(height: 8),
              Text(
                _dialogError!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _submitting ? null : () => Navigator.of(context).pop(false),
          child: const Text('Cancel'),
        ),
        FilledButton(
          key: const ValueKey('new-folder-submit'),
          onPressed: _submitting ? null : _submit,
          child: const Text('Create'),
        ),
      ],
    );
  }
}
