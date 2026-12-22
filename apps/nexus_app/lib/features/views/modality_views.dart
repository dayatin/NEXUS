import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/nexus_status_pill.dart';

/// Modality presets powering the Documents, Images, Videos, and Audio library views (`S9-P9.2-01`).
enum NexusModalityKind {
  documents(
    title: 'Documents',
    icon: Icons.description_outlined,
    extensions: ['pdf', 'md', 'txt', 'csv', 'tsv', 'docx', 'odt', 'xlsx'],
    editableExtensions: {'md', 'txt', 'csv', 'tsv'},
    emptyDescription:
        'No indexed documents matched your current filter. Index a root in Browse to discover documents.',
    honestNote:
        'Full round-trip editing: UTF-8 TXT/MD/CSV/TSV. Stored & DEFLATE Office XML text patching active (flate2). PDF stays read-only pending SPDX-clean parser.',
  ),
  images(
    title: 'Images',
    icon: Icons.image_outlined,
    extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp'],
    editableExtensions: {},
    emptyDescription:
        'No indexed images matched your current filter. Index a root in Browse to discover images.',
    honestNote:
        'Pure-safe header/dimension inspection & dHash similarity active. No thumbnails fabricated when unlinked.',
  ),
  videos(
    title: 'Videos',
    icon: Icons.video_library_outlined,
    extensions: ['mp4', 'mov', 'mkv', 'webm'],
    editableExtensions: {},
    emptyDescription:
        'No indexed videos matched your current filter. Index a root in Browse to discover videos.',
    honestNote:
        'MP4/MOV header duration & NFR-LIC-01 recipe gate active; transcoding requires LGPL FFmpeg (ENV-05).',
  ),
  audio(
    title: 'Audio',
    icon: Icons.audio_file_outlined,
    extensions: ['wav', 'mp3', 'flac', 'ogg', 'm4a'],
    editableExtensions: {},
    emptyDescription:
        'No indexed audio files matched your current filter. Index a root in Browse to discover audio.',
    honestNote:
        'WAV/FLAC/OGG/MP3 header preview & non-destructive PCM16 WAV export active; STT requires whisper.cpp (ENV-05).',
  );

  const NexusModalityKind({
    required this.title,
    required this.icon,
    required this.extensions,
    required this.editableExtensions,
    required this.emptyDescription,
    required this.honestNote,
  });

  final String title;
  final IconData icon;
  final List<String> extensions;
  final Set<String> editableExtensions;
  final String emptyDescription;
  final String honestNote;
}

/// Shared, honest, repository-backed modality library view (`S9-P9.2-01`).
///
/// Queries `NexusEngineRepository.searchFilesPage` strictly for the active extension
/// filter with pagination, cooperative error retry, and zero fabricated previews.
class NexusModalityView extends StatefulWidget {
  const NexusModalityView({
    super.key,
    required this.kind,
    required this.repository,
    this.onOpenInEditor,
  });

  final NexusModalityKind kind;
  final NexusEngineRepository repository;
  final void Function(String rootId, String relPath)? onOpenInEditor;

  @override
  State<NexusModalityView> createState() => _NexusModalityViewState();
}

class _NexusModalityViewState extends State<NexusModalityView> {
  static const int _pageSize = 25;

  final TextEditingController _queryController = TextEditingController();
  late String _selectedExt;
  int _offset = 0;
  bool _loading = false;
  bool _hasLoaded = false;
  Object? _error;
  SearchPageDto? _page;

  @override
  void initState() {
    super.initState();
    _selectedExt = widget.kind.extensions.first;
    if (widget.repository.isEngineLinked) {
      _load(offset: 0);
    }
  }

  @override
  void didUpdateWidget(covariant NexusModalityView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.kind != widget.kind) {
      _selectedExt = widget.kind.extensions.first;
      _queryController.clear();
      _offset = 0;
      _page = null;
      _error = null;
      if (widget.repository.isEngineLinked) {
        _load(offset: 0);
      }
    }
  }

  @override
  void dispose() {
    _queryController.dispose();
    super.dispose();
  }

  Future<void> _load({int offset = 0}) async {
    setState(() {
      _loading = true;
      _error = null;
      _offset = offset;
    });
    try {
      final q = _queryController.text.trim();
      final page = await widget.repository.searchFilesPage(
        SearchRequestDto(
          text: q,
          ext: _selectedExt,
          fuzzy: q.isNotEmpty,
          limit: _pageSize,
          offset: offset,
        ),
      );
      if (!mounted) return;
      setState(() {
        _page = page;
        _hasLoaded = true;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _hasLoaded = true;
        _loading = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    if (!widget.repository.isEngineLinked) {
      return NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: widget.kind.icon,
        title: 'Engine unlinked',
        description:
            '${widget.kind.title} browsing requires a linked Rust engine.',
        badgeLabel: 'No mock data shown',
        footnote: widget.kind.honestNote,
      );
    }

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
                      onSubmitted: (_) => _load(offset: 0),
                      decoration: InputDecoration(
                        prefixIcon: Icon(widget.kind.icon),
                        labelText: 'Filter ${widget.kind.title.toLowerCase()}',
                        hintText: 'Optional filename or keyword query',
                        isDense: true,
                        border: const OutlineInputBorder(),
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: _loading ? null : () => _load(offset: 0),
                    child: const Text('Filter'),
                  ),
                ],
              ),
              const SizedBox(height: 10),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  for (final ext in widget.kind.extensions)
                    ChoiceChip(
                      label: Text('.$ext'),
                      selected: _selectedExt == ext,
                      onSelected: (selected) {
                        if (!selected || _selectedExt == ext) return;
                        setState(() => _selectedExt = ext);
                        _load(offset: 0);
                      },
                    ),
                  NexusStatusPill(
                    icon: Icons.info_outline,
                    label: widget.kind.honestNote,
                    color: scheme.onSurfaceVariant,
                  ),
                ],
              ),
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
                          Text(_error.toString(), textAlign: TextAlign.center),
                          const SizedBox(height: 12),
                          FilledButton.tonal(
                            onPressed: () => _load(offset: _offset),
                            child: const Text('Retry'),
                          ),
                        ],
                      ),
                    ),
                  ),
                )
              : !_hasLoaded || page == null || page.hits.isEmpty
                  ? NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: widget.kind.icon,
                      title: 'No .$_selectedExt ${widget.kind.title.toLowerCase()} found',
                      description: widget.kind.emptyDescription,
                      badgeLabel: '0 hits',
                    )
                  : ListView.separated(
                      itemCount: page.hits.length,
                      separatorBuilder: (_, _) => const Divider(height: 1),
                      itemBuilder: (context, index) {
                        final hit = page.hits[index];
                        final canEdit = widget.onOpenInEditor != null &&
                            widget.kind.editableExtensions
                                .contains(hit.ext.toLowerCase());
                        return ListTile(
                          key: ValueKey('modality-${widget.kind.name}-${hit.fileId}'),
                          leading: Icon(widget.kind.icon),
                          onTap: () => showNexusFilePreview(
                            context,
                            repository: widget.repository,
                            fileId: hit.fileId,
                            displayName: hit.displayName,
                            relPath: hit.relPath,
                            rootId: hit.rootId,
                            ext: hit.ext,
                            onOpenInEditor: widget.onOpenInEditor,
                          ),
                          title: Text(
                            hit.displayName,
                            overflow: TextOverflow.ellipsis,
                          ),
                          subtitle: Text(
                            '${hit.rootId}/${hit.relPath}'
                            '${hit.snippet != null && hit.snippet!.isNotEmpty ? ' — ${hit.snippet}' : ''}',
                            maxLines: 2,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(color: scheme.onSurfaceVariant),
                          ),
                          trailing: canEdit
                              ? OutlinedButton.icon(
                                  onPressed: () => widget.onOpenInEditor!(
                                    hit.rootId,
                                    hit.relPath,
                                  ),
                                  icon: const Icon(Icons.edit_note_outlined, size: 18),
                                  label: const Text('Edit'),
                                )
                              : Text(
                                  '.${hit.ext}',
                                  style: Theme.of(context).textTheme.labelSmall,
                                ),
                        );
                      },
                    ),
        ),
        if (page != null && page.totalHits > 0) ...[
          const Divider(height: 1),
          Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: NexusTokens.spaceLg,
              vertical: 8,
            ),
            child: Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 8,
              runSpacing: 8,
              children: [
                Text(
                  '${_offset + 1}–${_offset + page.hits.length} of ${page.totalHits}',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                Wrap(
                  spacing: 8,
                  runSpacing: 4,
                  children: [
                    OutlinedButton(
                      onPressed: hasPrev && !_loading
                          ? () => _load(
                                offset: (_offset - _pageSize).clamp(0, _offset),
                              )
                          : null,
                      child: const Text('Previous'),
                    ),
                    OutlinedButton(
                      onPressed: hasNext && !_loading
                          ? () => _load(offset: _offset + _pageSize)
                          : null,
                      child: const Text('Next'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ],
      ],
    );
  }
}
