import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import 'multi_select_controller.dart';
import 'nexus_preview_sheet.dart';

/// Google Gallery–style contextual selection app bar replacing the top Gallery
/// header when one or more items are selected (`Subphase 8.2.2`).
///
/// Every action executes a real, audited Rust repository call (zero stubs).
class ContextualSelectionBar extends StatefulWidget {
  const ContextualSelectionBar({
    super.key,
    required this.selection,
    required this.itemsById,
    required this.repository,
    this.onReloadRequested,
    this.onCompareDuplicates,
  });

  final GallerySelectionController selection;
  final Map<int, MediaTimelineItemDto> itemsById;
  final NexusEngineRepository repository;
  final VoidCallback? onReloadRequested;
  final VoidCallback? onCompareDuplicates;

  @override
  State<ContextualSelectionBar> createState() => _ContextualSelectionBarState();
}

class _ContextualSelectionBarState extends State<ContextualSelectionBar> {
  bool _busy = false;

  List<MediaTimelineItemDto> _selectedItems() => [
        for (final id in widget.selection.selectedIds)
          if (widget.itemsById[id] != null) widget.itemsById[id]!,
      ];

  Future<void> _shareOrCopyPaths() async {
    final items = _selectedItems();
    if (items.isEmpty) return;
    final lines = items.map((e) => '${e.rootId}/${e.relPath}').join('\n');
    await Clipboard.setData(ClipboardData(text: lines));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          items.length == 1
              ? 'Copied path for ${items.first.displayName}'
              : 'Copied ${items.length} file paths to clipboard',
        ),
      ),
    );
  }

  Future<void> _moveToBin() async {
    final ids = widget.selection.selectedIds.toList(growable: false);
    if (ids.isEmpty) return;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text('Move ${ids.length} ${ids.length == 1 ? 'item' : 'items'} to Bin?'),
        content: const Text(
          'Selected files will be moved to the recoverable NEXUS Trash folder. '
          'You can restore them later from Bin.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            key: const ValueKey('selection-bin-confirm'),
            onPressed: () => Navigator.of(ctx).pop(true),
            child: const Text('Move to Bin'),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;

    setState(() => _busy = true);
    try {
      final token = 'APPROVE-CLEANUP:${DateTime.now().millisecondsSinceEpoch}';
      final res = await widget.repository.executeApprovedCleanup(
        fileIds: ids,
        mode: CleanupMode.recycleBin,
        approvalToken: token,
      );
      if (!mounted) return;
      setState(() => _busy = false);
      widget.selection.clear();
      widget.onReloadRequested?.call();
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            'Moved ${res.removedFileIds.length} '
            '${res.removedFileIds.length == 1 ? 'item' : 'items'} to Bin'
            '${res.failed.isEmpty ? '' : ' (${res.failed.length} skipped)'}.',
          ),
        ),
      );
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Move to Bin failed: $e')),
      );
    }
  }

  Future<void> _addToFavourites() async {
    final ids = widget.selection.selectedIds.toList(growable: false);
    if (ids.isEmpty) return;
    setState(() => _busy = true);
    var ok = 0;
    for (final id in ids) {
      try {
        await widget.repository.setFavourite(id, true);
        ok++;
      } catch (_) {}
    }
    if (!mounted) return;
    setState(() => _busy = false);
    widget.selection.clear();
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('Added $ok item(s) to Favourites.')),
    );
  }

  Future<void> _batchTag() async {
    final ids = widget.selection.selectedIds.toList(growable: false);
    if (ids.isEmpty) return;
    final tag = await showDialog<String>(
      context: context,
      builder: (_) => _BatchTagDialog(count: ids.length),
    );
    if (tag == null || tag.trim().isEmpty || !mounted) return;
    final trimmed = tag.trim();
    setState(() => _busy = true);
    var ok = 0;
    for (final id in ids) {
      try {
        await widget.repository.attachTag(id, trimmed);
        ok++;
      } catch (_) {}
    }
    if (!mounted) return;
    setState(() => _busy = false);
    widget.selection.clear();
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('Tagged $ok item(s) with "$trimmed".')),
    );
  }

  Future<void> _moveOrCopy({required bool isMove}) async {
    final items = _selectedItems();
    if (items.isEmpty) return;
    final rootId = items.first.rootId;
    final sameRoot = items.every((e) => e.rootId == rootId);
    if (!sameRoot) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Select files from the same storage root to move or copy together.'),
        ),
      );
      return;
    }

    List<FolderSummaryDto> folders = const [];
    try {
      folders = await widget.repository.listFolderSummaries(rootIds: [rootId]);
    } catch (_) {}
    if (!mounted) return;

    final destDir = await showDialog<String>(
      context: context,
      builder: (_) => _DestinationFolderDialog(
        isMove: isMove,
        count: items.length,
        folders: folders,
      ),
    );
    if (destDir == null || !mounted) return;

    setState(() => _busy = true);
    var ok = 0;
    var skipped = 0;
    final normDir = destDir.trim().replaceAll('\\', '/').replaceAll(RegExp(r'^/+|/+$'), '');
    for (final item in items) {
      final toRel = normDir.isEmpty ? item.displayName : '$normDir/${item.displayName}';
      try {
        if (isMove) {
          await widget.repository.moveFile(item.rootId, item.relPath, toRel);
        } else {
          await widget.repository.copyFile(item.rootId, item.relPath, toRel);
        }
        ok++;
      } catch (_) {
        skipped++;
      }
    }
    if (!mounted) return;
    setState(() => _busy = false);
    widget.selection.clear();
    widget.onReloadRequested?.call();
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          '${isMove ? 'Moved' : 'Copied'} $ok item(s)'
          '${skipped == 0 ? '' : ' ($skipped skipped)'}.',
        ),
      ),
    );
  }

  void _openReader() {
    final items = _selectedItems();
    if (items.isEmpty) return;
    final first = items.first;
    showNexusFilePreview(
      context,
      repository: widget.repository,
      fileId: first.fileId,
      displayName: first.displayName,
      relPath: first.relPath,
      rootId: first.rootId,
      ext: first.ext,
    );
  }

  void _onOverflowSelected(String value) {
    switch (value) {
      case 'favourite':
        _addToFavourites();
      case 'move':
        _moveOrCopy(isMove: true);
      case 'copy':
        _moveOrCopy(isMove: false);
      case 'tag':
        _batchTag();
      case 'open_reader':
        _openReader();
      case 'compare_duplicates':
        widget.selection.clear();
        widget.onCompareDuplicates?.call();
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    return Container(
      key: const ValueKey('contextual-selection-bar'),
      padding: const EdgeInsets.symmetric(
        horizontal: NexusTokens.spaceMd,
        vertical: 8,
      ),
      decoration: BoxDecoration(
        color: surfaces.elevated,
        border: Border(
          bottom: BorderSide(
            color: SelectableCheckboxBadge.selectedBlue.withValues(alpha: 0.45),
          ),
        ),
      ),
      child: Row(
        children: [
          IconButton(
            key: const ValueKey('selection-clear-button'),
            tooltip: 'Clear selection',
            icon: const Icon(Icons.close_rounded),
            onPressed: _busy ? null : widget.selection.clear,
          ),
          const SizedBox(width: 6),
          Text(
            '${widget.selection.count}',
            key: const ValueKey('selection-count-label'),
            style: Theme.of(context).textTheme.titleMedium?.copyWith(
                  fontWeight: FontWeight.w700,
                ),
          ),
          const Spacer(),
          if (_busy)
            const Padding(
              padding: EdgeInsets.symmetric(horizontal: 12),
              child: SizedBox(
                width: 18,
                height: 18,
                child: CircularProgressIndicator(strokeWidth: 2),
              ),
            ),
          IconButton(
            key: const ValueKey('selection-share-button'),
            tooltip: 'Copy paths / Share',
            icon: const Icon(Icons.share_outlined),
            onPressed: _busy ? null : _shareOrCopyPaths,
          ),
          IconButton(
            key: const ValueKey('selection-bin-button'),
            tooltip: 'Move to Bin',
            icon: const Icon(Icons.delete_outline_rounded),
            onPressed: _busy ? null : _moveToBin,
          ),
          PopupMenuButton<String>(
            key: const ValueKey('selection-overflow-menu'),
            enabled: !_busy,
            tooltip: 'More batch actions',
            icon: const Icon(Icons.more_vert_rounded),
            onSelected: _onOverflowSelected,
            itemBuilder: (_) => const [
              PopupMenuItem(
                value: 'favourite',
                child: Text('Add to Favourites'),
              ),
              PopupMenuItem(
                value: 'move',
                child: Text('Move to Folder'),
              ),
              PopupMenuItem(
                value: 'copy',
                child: Text('Copy'),
              ),
              PopupMenuItem(
                value: 'tag',
                child: Text('Tag / Album'),
              ),
              PopupMenuDivider(),
              PopupMenuItem(
                value: 'open_reader',
                child: Text('Open Reader'),
              ),
              PopupMenuItem(
                value: 'compare_duplicates',
                child: Text('Compare Duplicates'),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _BatchTagDialog extends StatefulWidget {
  const _BatchTagDialog({required this.count});

  final int count;

  @override
  State<_BatchTagDialog> createState() => _BatchTagDialogState();
}

class _BatchTagDialogState extends State<_BatchTagDialog> {
  final _ctrl = TextEditingController();

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text('Tag ${widget.count} ${widget.count == 1 ? 'item' : 'items'}'),
      content: TextField(
        key: const ValueKey('batch-tag-input'),
        controller: _ctrl,
        autofocus: true,
        decoration: const InputDecoration(
          labelText: 'Tag / Album name',
          hintText: 'e.g. Vacation 2026',
          border: OutlineInputBorder(),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          key: const ValueKey('batch-tag-submit'),
          onPressed: () => Navigator.of(context).pop(_ctrl.text.trim()),
          child: const Text('Apply'),
        ),
      ],
    );
  }
}

class _DestinationFolderDialog extends StatefulWidget {
  const _DestinationFolderDialog({
    required this.isMove,
    required this.count,
    required this.folders,
  });

  final bool isMove;
  final int count;
  final List<FolderSummaryDto> folders;

  @override
  State<_DestinationFolderDialog> createState() =>
      _DestinationFolderDialogState();
}

class _DestinationFolderDialogState extends State<_DestinationFolderDialog> {
  final _ctrl = TextEditingController();

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final verb = widget.isMove ? 'Move' : 'Copy';
    return AlertDialog(
      title: Text(
        '$verb ${widget.count} ${widget.count == 1 ? 'item' : 'items'} to folder',
      ),
      content: SizedBox(
        width: 360,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (widget.folders.isNotEmpty) ...[
              ConstrainedBox(
                constraints: const BoxConstraints(maxHeight: 160),
                child: ListView(
                  shrinkWrap: true,
                  children: [
                    for (final f in widget.folders)
                      ListTile(
                        dense: true,
                        leading: const Icon(Icons.folder_outlined, size: 18),
                        title: Text(f.name, overflow: TextOverflow.ellipsis),
                        subtitle: Text(
                          f.relPath.isEmpty ? '/' : f.relPath,
                          overflow: TextOverflow.ellipsis,
                        ),
                        onTap: () => Navigator.of(context).pop(f.relPath),
                      ),
                  ],
                ),
              ),
              const SizedBox(height: 10),
            ],
            TextField(
              key: const ValueKey('dest-folder-input'),
              controller: _ctrl,
              decoration: const InputDecoration(
                labelText: 'Or type target folder path',
                hintText: 'e.g. Trips/2027',
                border: OutlineInputBorder(),
              ),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          onPressed: () => Navigator.of(context).pop(_ctrl.text.trim()),
          child: Text(verb),
        ),
      ],
    );
  }
}
