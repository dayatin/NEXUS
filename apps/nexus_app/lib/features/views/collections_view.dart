import 'dart:convert';
import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../../shared/widgets/scaled_thumb_image.dart';
import 'connected_views.dart';

enum _CollectionsTab { collections, tags, duplicates, history }

/// Organization hub covering manual/smart collections, file tags, exact SHA-256
/// duplicate review (read-only), and reversible audit history (`S7-P7.1-01`).
class NexusCollectionsView extends StatefulWidget {
  const NexusCollectionsView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusCollectionsView> createState() => _NexusCollectionsViewState();
}

class _NexusCollectionsViewState extends State<NexusCollectionsView> {
  _CollectionsTab _tab = _CollectionsTab.collections;
  final TextEditingController _colNameController = TextEditingController();
  final TextEditingController _colRuleController = TextEditingController();
  bool _smartKind = false;

  final TextEditingController _tagFileIdController = TextEditingController();
  final TextEditingController _tagNameController = TextEditingController();

  bool _loading = false;
  Object? _error;
  String? _statusMessage;
  List<CollectionDto> _collections = const [];
  List<String> _fileTags = const [];
  int? _loadedTagFileId;
  List<DuplicateGroupDto> _duplicates = const [];
  List<AuditDto> _audit = const [];

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _refreshAll();
    }
  }

  @override
  void dispose() {
    _colNameController.dispose();
    _colRuleController.dispose();
    _tagFileIdController.dispose();
    _tagNameController.dispose();
    super.dispose();
  }

  Future<void> _refreshAll() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final results = await Future.wait<Object>([
        widget.repository.listCollections(),
        widget.repository.findDuplicates(),
        widget.repository.listAuditLog(),
      ]);
      if (!mounted) return;
      setState(() {
        _collections = results[0] as List<CollectionDto>;
        _duplicates = results[1] as List<DuplicateGroupDto>;
        _audit = results[2] as List<AuditDto>;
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

  Future<void> _createCollection() async {
    final name = _colNameController.text.trim();
    if (name.isEmpty) return;
    final id =
        'col-${DateTime.now().microsecondsSinceEpoch}-${name.toLowerCase().replaceAll(RegExp(r'[^a-z0-9]+'), '-')}';
    try {
      await widget.repository.createCollection(
        CollectionDto(
          id: id,
          name: name,
          kind: _smartKind ? 'smart' : 'manual',
          ruleJson: _smartKind && _colRuleController.text.trim().isNotEmpty
              ? _colRuleController.text.trim()
              : null,
        ),
      );
      _colNameController.clear();
      _colRuleController.clear();
      await _refreshAll();
      if (!mounted) return;
      setState(() => _statusMessage = 'Created collection "$name".');
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _deleteCollection(CollectionDto col) async {
    try {
      await widget.repository.deleteCollection(col.id);
      await _refreshAll();
      if (!mounted) return;
      setState(
        () => _statusMessage =
            'Deleted collection "${col.name}" (files untouched).',
      );
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _loadTags() async {
    final fid = int.tryParse(_tagFileIdController.text.trim());
    if (fid == null || fid <= 0) return;
    try {
      final tags = await widget.repository.listTagsForFile(fid);
      if (!mounted) return;
      setState(() {
        _loadedTagFileId = fid;
        _fileTags = tags;
        _error = null;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _attachTag() async {
    final fid = int.tryParse(_tagFileIdController.text.trim());
    final tag = _tagNameController.text.trim();
    if (fid == null || fid <= 0 || tag.isEmpty) return;
    try {
      await widget.repository.attachTag(fid, tag);
      _tagNameController.clear();
      await _loadTags();
      if (!mounted) return;
      setState(() => _statusMessage = 'Attached tag "#$tag" to File #$fid.');
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _detachTag(String tag) async {
    final fid = _loadedTagFileId;
    if (fid == null) return;
    try {
      await widget.repository.detachTag(fid, tag);
      await _loadTags();
      if (!mounted) return;
      setState(() => _statusMessage = 'Detached tag "#$tag" from File #$fid.');
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.collections_bookmark_outlined,
        title: 'Engine unlinked',
        description:
            'Collections, tags, duplicate review, and audit history require a linked Rust engine.',
        badgeLabel: 'No mock data shown',
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Wrap(
                spacing: 8,
                runSpacing: 8,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  SegmentedButton<_CollectionsTab>(
                    segments: [
                      ButtonSegment(
                        value: _CollectionsTab.collections,
                        label: Text('Collections (${_collections.length})'),
                      ),
                      const ButtonSegment(
                        value: _CollectionsTab.tags,
                        label: Text('Tags'),
                      ),
                      ButtonSegment(
                        value: _CollectionsTab.duplicates,
                        label: Text('Duplicates (${_duplicates.length})'),
                      ),
                      ButtonSegment(
                        value: _CollectionsTab.history,
                        label: Text('History (${_audit.length})'),
                      ),
                    ],
                    selected: {_tab},
                    onSelectionChanged: (sel) =>
                        setState(() => _tab = sel.first),
                  ),
                  IconButton(
                    tooltip: 'Refresh organization data',
                    onPressed: _loading ? null : _refreshAll,
                    icon: const Icon(Icons.refresh),
                  ),
                ],
              ),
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
        const Divider(height: 1),
        Expanded(
          child: _error != null
              ? Center(
                  child: Card(
                    child: Padding(
                      padding: const EdgeInsets.all(NexusTokens.spaceLg),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.error_outline, color: scheme.error),
                          const SizedBox(height: 8),
                          Text(
                            _error.toString(),
                            textAlign: TextAlign.center,
                          ),
                          const SizedBox(height: 12),
                          FilledButton.tonal(
                            onPressed: _refreshAll,
                            child: const Text('Retry'),
                          ),
                        ],
                      ),
                    ),
                  ),
                )
              : _buildTabBody(scheme),
        ),
      ],
    );
  }

  Widget _buildTabBody(ColorScheme scheme) {
    switch (_tab) {
      case _CollectionsTab.collections:
        return ListView(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          children: [
            Wrap(
              spacing: 8,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                SizedBox(
                  width: 220,
                  child: TextField(
                    controller: _colNameController,
                    onChanged: (_) => setState(() {}),
                    decoration: const InputDecoration(
                      labelText: 'Collection name',
                      hintText: 'e.g. Invoices 2026',
                      isDense: true,
                      border: OutlineInputBorder(),
                    ),
                  ),
                ),
                FilterChip(
                  label: const Text('Smart rule'),
                  selected: _smartKind,
                  onSelected: (v) => setState(() => _smartKind = v),
                ),
                if (_smartKind)
                  SizedBox(
                    width: 220,
                    child: TextField(
                      controller: _colRuleController,
                      decoration: const InputDecoration(
                        labelText: 'Rule JSON',
                        hintText: '{"ext":"pdf"}',
                        isDense: true,
                        border: OutlineInputBorder(),
                      ),
                    ),
                  ),
                FilledButton(
                  onPressed: _colNameController.text.trim().isEmpty
                      ? null
                      : _createCollection,
                  child: const Text('Create'),
                ),
              ],
            ),
            const SizedBox(height: 12),
            if (_collections.isEmpty)
              const NexusEmptyState(
                kind: NexusStateKind.empty,
                icon: Icons.collections_bookmark_outlined,
                title: 'No collections yet',
                description:
                    'Create a manual or smart collection without moving any original files.',
              )
            else
              GridView.builder(
                key: const ValueKey('smart-albums-grid'),
                shrinkWrap: true,
                physics: const NeverScrollableScrollPhysics(),
                gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                  maxCrossAxisExtent: 280,
                  mainAxisSpacing: 14,
                  crossAxisSpacing: 14,
                  childAspectRatio: 0.96,
                ),
                itemCount: _collections.length,
                itemBuilder: (context, index) {
                  final c = _collections[index];
                  return _SmartAlbumCard(
                    collection: c,
                    repository: widget.repository,
                    onDelete: () => _deleteCollection(c),
                  );
                },
              ),
          ],
        );
      case _CollectionsTab.tags:
        return ListView(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          children: [
            Wrap(
              spacing: 8,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                SizedBox(
                  width: 140,
                  child: TextField(
                    controller: _tagFileIdController,
                    keyboardType: TextInputType.number,
                    onChanged: (_) => setState(() {}),
                    decoration: const InputDecoration(
                      labelText: 'File ID',
                      hintText: 'e.g. 1',
                      isDense: true,
                      border: OutlineInputBorder(),
                    ),
                  ),
                ),
                OutlinedButton(
                  onPressed:
                      (int.tryParse(_tagFileIdController.text.trim()) ?? 0) > 0
                          ? _loadTags
                          : null,
                  child: const Text('Load Tags'),
                ),
                SizedBox(
                  width: 180,
                  child: TextField(
                    controller: _tagNameController,
                    onChanged: (_) => setState(() {}),
                    decoration: const InputDecoration(
                      labelText: 'New tag',
                      hintText: 'e.g. finance',
                      isDense: true,
                      border: OutlineInputBorder(),
                    ),
                  ),
                ),
                FilledButton(
                  onPressed:
                      (int.tryParse(_tagFileIdController.text.trim()) ?? 0) >
                                  0 &&
                              _tagNameController.text.trim().isNotEmpty
                          ? _attachTag
                          : null,
                  child: const Text('Attach Tag'),
                ),
              ],
            ),
            const SizedBox(height: 16),
            if (_loadedTagFileId == null)
              const NexusEmptyState(
                kind: NexusStateKind.empty,
                icon: Icons.label_outline,
                title: 'Inspect or attach file tags',
                description:
                    'Enter an indexed File ID to view, attach, or detach manual tags.',
              )
            else if (_fileTags.isEmpty)
              NexusEmptyState(
                kind: NexusStateKind.empty,
                icon: Icons.label_outline,
                title: 'No tags on File #$_loadedTagFileId',
                description: 'Attach a tag above to organize this file.',
              )
            else
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  for (final tag in _fileTags)
                    InputChip(
                      label: Text('#$tag'),
                      onDeleted: () => _detachTag(tag),
                    ),
                ],
              ),
          ],
        );
      case _CollectionsTab.duplicates:
        if (_duplicates.isEmpty) {
          return const NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.file_copy_outlined,
            title: 'No exact duplicates found',
            description:
                'SHA-256 duplicate analysis is strictly read-only — original files are never silently deleted.',
          );
        }
        return ListView.separated(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          itemCount: _duplicates.length,
          separatorBuilder: (_, _) => const SizedBox(height: 6),
          itemBuilder: (context, index) {
            final g = _duplicates[index];
            return Card(
              child: ListTile(
                leading: const Icon(Icons.file_copy_outlined),
                title: Text(
                  '${g.fileIds.length} identical files · '
                  '${formatBytes(g.reclaimableBytes)} reclaimable',
                ),
                subtitle: Text(
                  'SHA-256: ${g.digestHex.length > 16 ? g.digestHex.substring(0, 16) : g.digestHex}… · '
                  'File IDs: ${g.fileIds.join(', ')}',
                  style: TextStyle(color: scheme.onSurfaceVariant),
                ),
                trailing: NexusStatusPill(
                  icon: Icons.visibility_outlined,
                  label: 'Read-only review',
                  color: scheme.primary,
                ),
              ),
            );
          },
        );
      case _CollectionsTab.history:
        if (_audit.isEmpty) {
          return const NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.history,
            title: 'No audit history yet',
            description:
                'File operations, approvals, consent changes, and edits appear here.',
          );
        }
        return ListView.separated(
          itemCount: _audit.length,
          separatorBuilder: (_, _) => const Divider(height: 1),
          itemBuilder: (context, index) {
            final a = _audit[index];
            return ListTile(
              leading: const Icon(Icons.history),
              title: Text('${a.action} (${a.outcome})'),
              subtitle: Text(
                '${a.actor} · ${a.target ?? '—'} · ${formatTimestampUtc(a.createdAtMs)}',
                style: TextStyle(color: scheme.onSurfaceVariant),
              ),
            );
          },
        );
    }
  }
}

/// Visual Smart Album card with an auto-generated 4-tile 2×2 cover collage (`Subphase 3.2.3`).
class _SmartAlbumCard extends StatefulWidget {
  const _SmartAlbumCard({
    required this.collection,
    required this.repository,
    required this.onDelete,
  });

  final CollectionDto collection;
  final NexusEngineRepository repository;
  final VoidCallback onDelete;

  @override
  State<_SmartAlbumCard> createState() => _SmartAlbumCardState();
}

class _SmartAlbumCardState extends State<_SmartAlbumCard> {
  List<RichSearchHitDto> _previewHits = const [];
  final Map<int, ThumbnailDto> _thumbs = {};

  @override
  void initState() {
    super.initState();
    _loadCollage();
  }

  Future<void> _loadCollage() async {
    String? extFilter;
    final rawRule = widget.collection.ruleJson;
    if (rawRule != null && rawRule.trim().isNotEmpty) {
      try {
        final map = jsonDecode(rawRule);
        if (map is Map<String, dynamic> && map['ext'] is String) {
          extFilter = map['ext'] as String;
        }
      } catch (_) {}
    }
    try {
      final page = await widget.repository.searchFilesPage(
        SearchRequestDto(
          text: '',
          ext: extFilter,
          limit: 4,
          offset: 0,
        ),
      );
      if (!mounted) return;
      setState(() => _previewHits = page.hits.take(4).toList(growable: false));
      for (final hit in _previewHits) {
        try {
          final desc = await widget.repository.getOrGenerateThumbnail(
            hit.fileId,
            maxPx: 180,
          );
          if (!mounted) return;
          setState(() => _thumbs[hit.fileId] = desc);
        } catch (_) {}
      }
    } catch (_) {
      // Leave clean atmospheric placeholder tiles when previews are unavailable.
    }
  }

  IconData _tileIcon(int idx, RichSearchHitDto? hit) {
    if (hit == null) {
      return widget.collection.kind == 'smart'
          ? Icons.auto_awesome_outlined
          : Icons.photo_album_outlined;
    }
    return switch (hit.ext.toLowerCase()) {
      'pdf' => Icons.picture_as_pdf_outlined,
      'png' || 'jpg' || 'jpeg' || 'webp' || 'gif' => Icons.image_outlined,
      'mp4' || 'mov' || 'mkv' || 'webm' => Icons.videocam_outlined,
      'mp3' || 'wav' || 'flac' || 'ogg' => Icons.audio_file_outlined,
      _ => Icons.description_outlined,
    };
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final col = widget.collection;

    return NexusGlassCard(
      padding: EdgeInsets.zero,
      borderRadius: NexusTokens.radiusLg,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(
            child: ClipRRect(
              borderRadius: const BorderRadius.vertical(
                top: Radius.circular(NexusTokens.radiusLg),
              ),
              child: GridView.count(
                key: ValueKey('album-collage-${col.id}'),
                crossAxisCount: 2,
                mainAxisSpacing: 1.5,
                crossAxisSpacing: 1.5,
                physics: const NeverScrollableScrollPhysics(),
                children: [
                  for (var i = 0; i < 4; i++)
                    _buildTile(
                      i,
                      i < _previewHits.length ? _previewHits[i] : null,
                      surfaces,
                    ),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 8, 6, 8),
            child: Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        col.name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(
                          fontWeight: FontWeight.w600,
                          fontSize: 14,
                        ),
                      ),
                      Text(
                        col.kind == 'smart'
                            ? 'Smart · ${col.ruleJson ?? '(none)'}'
                            : 'Manual album',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: Theme.of(context).textTheme.labelSmall?.copyWith(
                              color: scheme.onSurfaceVariant,
                            ),
                      ),
                    ],
                  ),
                ),
                IconButton(
                  tooltip: 'Delete collection',
                  icon: const Icon(Icons.delete_outline, size: 18),
                  onPressed: widget.onDelete,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildTile(
    int index,
    RichSearchHitDto? hit,
    NexusSurfaceColors surfaces,
  ) {
    final fallback = Container(
      decoration: BoxDecoration(
        gradient: LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [
            surfaces.elevated,
            Color.alphaBlend(
              (index.isEven ? surfaces.accentPrimary : surfaces.accentSecondary)
                  .withValues(alpha: 0.12),
              surfaces.surface,
            ),
          ],
        ),
      ),
      child: Center(
        child: Icon(
          _tileIcon(index, hit),
          size: 22,
          color: surfaces.accentPrimary.withValues(alpha: 0.72),
        ),
      ),
    );
    if (hit == null) return fallback;
    final thumb = _thumbs[hit.fileId];
    if (thumb == null) return fallback;
    if (thumb.isCached) {
      return buildScaledThumbImage(
        path: thumb.cachePath,
        cacheWidth: 180,
        fallback: fallback,
      );
    }
    if (thumb.isImageSource) {
      return buildScaledThumbImage(
        path: thumb.sourcePath,
        cacheWidth: 180,
        fallback: fallback,
      );
    }
    return fallback;
  }
}
