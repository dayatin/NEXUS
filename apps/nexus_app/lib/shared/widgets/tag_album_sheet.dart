import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import 'nexus_glass_card.dart';

/// Slide-over zero-move tag & album picker (`Subphase 3.2.3`).
///
/// All tags and album links live strictly in canonical SQLite metadata;
/// user original files are never moved, locked, or modified.
Future<void> showTagAlbumSheet(
  BuildContext context, {
  required NexusEngineRepository repository,
  required int fileId,
  required String displayName,
}) {
  return showGeneralDialog<void>(
    context: context,
    barrierDismissible: true,
    barrierLabel: 'Close Tags & Albums',
    barrierColor: Colors.black.withValues(alpha: 0.45),
    transitionDuration: const Duration(milliseconds: 180),
    pageBuilder: (ctx, _, _) {
      return Align(
        alignment: Alignment.centerRight,
        child: Material(
          color: Colors.transparent,
          child: SizedBox(
            width: 380,
            height: double.infinity,
            child: TagAlbumSheet(
              repository: repository,
              fileId: fileId,
              displayName: displayName,
            ),
          ),
        ),
      );
    },
    transitionBuilder: (_, anim, _, child) {
      final offset = Tween<Offset>(
        begin: const Offset(1, 0),
        end: Offset.zero,
      ).animate(CurvedAnimation(parent: anim, curve: Curves.easeOutCubic));
      return SlideTransition(position: offset, child: child);
    },
  );
}

class TagAlbumSheet extends StatefulWidget {
  const TagAlbumSheet({
    super.key,
    required this.repository,
    required this.fileId,
    required this.displayName,
  });

  final NexusEngineRepository repository;
  final int fileId;
  final String displayName;

  @override
  State<TagAlbumSheet> createState() => _TagAlbumSheetState();
}

class _TagAlbumSheetState extends State<TagAlbumSheet> {
  final TextEditingController _tagController = TextEditingController();
  bool _loading = true;
  String? _error;
  List<String> _tags = const [];
  List<CollectionDto> _collections = const [];

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _tagController.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final tags = await widget.repository.listTagsForFile(widget.fileId);
      List<CollectionDto> cols = const [];
      try {
        cols = await widget.repository.listCollections();
      } catch (_) {}
      if (!mounted) return;
      setState(() {
        _tags = tags;
        _collections = cols;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e.toString();
        _loading = false;
      });
    }
  }

  Future<void> _attach(String rawTag) async {
    final tag = rawTag.trim();
    if (tag.isEmpty) return;
    try {
      await widget.repository.attachTag(widget.fileId, tag);
      _tagController.clear();
      await _load();
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString());
    }
  }

  Future<void> _detach(String tag) async {
    try {
      await widget.repository.detachTag(widget.fileId, tag);
      await _load();
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString());
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final tagSet = _tags.toSet();

    return NexusGlassCard(
      key: const ValueKey('tag-album-sheet'),
      borderRadius: 0,
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      backgroundColor: surfaces.elevated.withValues(alpha: 0.96),
      child: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Icon(Icons.label_outline, color: surfaces.accentPrimary),
                const SizedBox(width: 8),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Tags & Smart Albums',
                        style: Theme.of(context).textTheme.titleMedium,
                      ),
                      Text(
                        widget.displayName,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: Theme.of(context).textTheme.bodySmall,
                      ),
                    ],
                  ),
                ),
                IconButton(
                  tooltip: 'Close',
                  onPressed: () => Navigator.of(context).pop(),
                  icon: const Icon(Icons.close),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              'Zero-move metadata only — original file stays untouched.',
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
            const SizedBox(height: 14),
            Row(
              children: [
                Expanded(
                  child: TextField(
                    key: const ValueKey('tag-sheet-input'),
                    controller: _tagController,
                    onSubmitted: _attach,
                    onChanged: (_) => setState(() {}),
                    decoration: const InputDecoration(
                      labelText: 'Add tag',
                      hintText: 'e.g. travel, tax-2026',
                      isDense: true,
                    ),
                  ),
                ),
                const SizedBox(width: 8),
                FilledButton(
                  key: const ValueKey('tag-sheet-add'),
                  onPressed: _tagController.text.trim().isEmpty
                      ? null
                      : () => _attach(_tagController.text),
                  child: const Text('Add'),
                ),
              ],
            ),
            const SizedBox(height: 14),
            if (_loading)
              const LinearProgressIndicator(minHeight: 2)
            else if (_error != null)
              Text(_error!, style: TextStyle(color: scheme.error, fontSize: 12)),
            const SizedBox(height: 8),
            Expanded(
              child: ListView(
                children: [
                  Text('Attached Tags',
                      style: Theme.of(context).textTheme.titleSmall),
                  const SizedBox(height: 8),
                  if (_tags.isEmpty)
                    Text(
                      'No tags attached yet.',
                      style: Theme.of(context).textTheme.bodySmall,
                    )
                  else
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        for (final t in _tags)
                          InputChip(
                            label: Text('#$t'),
                            onDeleted: () => _detach(t),
                          ),
                      ],
                    ),
                  const SizedBox(height: 20),
                  Text('Albums', style: Theme.of(context).textTheme.titleSmall),
                  const SizedBox(height: 8),
                  if (_collections.isEmpty)
                    Text(
                      'No albums yet. Create one in Library → Collections.',
                      style: Theme.of(context).textTheme.bodySmall,
                    )
                  else
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        for (final col in _collections)
                          FilterChip(
                            avatar: Icon(
                              col.kind == 'smart'
                                  ? Icons.auto_awesome_outlined
                                  : Icons.photo_album_outlined,
                              size: 16,
                            ),
                            label: Text(col.name),
                            selected: tagSet.contains('album:${col.name}'),
                            onSelected: (sel) {
                              final albumTag = 'album:${col.name}';
                              if (sel) {
                                _attach(albumTag);
                              } else {
                                _detach(albumTag);
                              }
                            },
                          ),
                      ],
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
