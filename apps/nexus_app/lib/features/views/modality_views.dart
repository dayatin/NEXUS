import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/search_scope_bar.dart';
import '../../shared/widgets/visual_file_card.dart';
import 'photos_timeline_view.dart';

/// Modality presets powering the Documents, Images, Videos, and Audio library views.
enum NexusModalityKind {
  documents(
    title: 'Documents',
    icon: Icons.description_outlined,
    extensions: ['pdf', 'md', 'txt', 'csv', 'tsv', 'docx', 'odt', 'xlsx'],
    editableExtensions: {'md', 'txt', 'csv', 'tsv'},
    emptyDescription:
        'No indexed documents matched your current filter. Add a folder to discover documents.',
  ),
  images(
    title: 'Images',
    icon: Icons.image_outlined,
    extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp'],
    editableExtensions: {},
    emptyDescription:
        'No indexed images matched your current filter. Add a folder to discover images.',
  ),
  videos(
    title: 'Videos',
    icon: Icons.video_library_outlined,
    extensions: ['mp4', 'mov', 'mkv', 'webm'],
    editableExtensions: {},
    emptyDescription:
        'No indexed videos matched your current filter. Add a folder to discover videos.',
  ),
  audio(
    title: 'Audio',
    icon: Icons.audio_file_outlined,
    extensions: ['wav', 'mp3', 'flac', 'ogg', 'm4a'],
    editableExtensions: {},
    emptyDescription:
        'No indexed audio files matched your current filter. Add a folder to discover audio.',
  );

  const NexusModalityKind({
    required this.title,
    required this.icon,
    required this.extensions,
    required this.editableExtensions,
    required this.emptyDescription,
  });

  final String title;
  final IconData icon;
  final List<String> extensions;
  final Set<String> editableExtensions;
  final String emptyDescription;
}

/// Visual, virtualized modality library view with Grid/List toggle and infinite scroll (`Subphase 3.1.2`).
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
  static const int _pageSize = 24;

  final TextEditingController _queryController = TextEditingController();
  final ScrollController _scrollController = ScrollController();
  late String _selectedExt;
  bool _gridMode = true;
  bool _timelineMode = false;
  bool _loading = false;
  bool _loadingMore = false;
  bool _hasLoaded = false;
  Object? _error;
  int _totalHits = 0;
  int _requestGen = 0;
  List<RichSearchHitDto> _items = const [];
  List<RootDto> _roots = const [];
  SearchScopeState _scope = const SearchScopeState();

  @override
  void initState() {
    super.initState();
    _selectedExt = widget.kind.extensions.first;
    _scrollController.addListener(_onScroll);
    if (widget.repository.isEngineLinked) {
      _loadRoots();
      _load(reset: true);
    }
  }

  @override
  void didUpdateWidget(covariant NexusModalityView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.kind != widget.kind) {
      _selectedExt = widget.kind.extensions.first;
      _timelineMode = false;
      _queryController.clear();
      _items = const [];
      _totalHits = 0;
      _error = null;
      _scope = const SearchScopeState();
      if (widget.repository.isEngineLinked) {
        _load(reset: true);
      }
    }
  }

  @override
  void dispose() {
    _scrollController.removeListener(_onScroll);
    _scrollController.dispose();
    _queryController.dispose();
    super.dispose();
  }

  bool get _hasMore => _items.length < _totalHits;

  void _onScroll() {
    if (_loading || _loadingMore || !_hasMore || !_scrollController.hasClients) {
      return;
    }
    final pos = _scrollController.position;
    if (pos.pixels >= pos.maxScrollExtent - 240) {
      _load(reset: false);
    }
  }

  Future<void> _loadRoots() async {
    try {
      final roots = await widget.repository.listRoots();
      if (!mounted) return;
      setState(() => _roots = roots);
    } catch (_) {
      // Friendly path formatter falls back cleanly when roots cannot be listed.
    }
  }

  Future<void> _load({required bool reset}) async {
    if (!reset && (_loading || _loadingMore || !_hasMore)) return;
    final gen = ++_requestGen;
    final offset = reset ? 0 : _items.length;
    setState(() {
      if (reset) {
        _loading = true;
        _error = null;
      } else {
        _loadingMore = true;
      }
    });
    try {
      final q = _queryController.text.trim();
      final page = _scope.hasAnyFilter
          ? await widget.repository.scopedSearch(
              _scope.toScopedQuery(
                q,
                extraModalities: [_selectedExt],
                limit: _pageSize,
                offset: offset,
              ),
            )
          : await widget.repository.searchFilesPage(
              SearchRequestDto(
                text: q,
                ext: _selectedExt,
                fuzzy: q.isNotEmpty,
                limit: _pageSize,
                offset: offset,
              ),
            );
      if (!mounted || gen != _requestGen) return;
      setState(() {
        if (reset) {
          _items = page.hits;
        } else {
          final seen = _items.map((e) => e.fileId).toSet();
          _items = [
            ..._items,
            ...page.hits.where((h) => seen.add(h.fileId)),
          ];
        }
        _totalHits = page.totalHits;
        _hasLoaded = true;
        _loading = false;
        _loadingMore = false;
      });
    } catch (e) {
      if (!mounted || gen != _requestGen) return;
      setState(() {
        _error = e;
        _hasLoaded = true;
        _loading = false;
        _loadingMore = false;
      });
    }
  }

  void _openPreview(RichSearchHitDto hit) {
    showNexusFilePreview(
      context,
      repository: widget.repository,
      fileId: hit.fileId,
      displayName: hit.displayName,
      relPath: hit.relPath,
      rootId: hit.rootId,
      ext: hit.ext,
      onOpenInEditor: widget.onOpenInEditor,
    );
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final surfaces = NexusSurfaceColors.of(context);
    if (!widget.repository.isEngineLinked) {
      return NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: widget.kind.icon,
        title: 'Engine unlinked',
        description:
            '${widget.kind.title} browsing requires a linked Rust engine.',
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
            NexusTokens.spaceLg,
            NexusTokens.spaceSm,
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _queryController,
                      textInputAction: TextInputAction.search,
                      onSubmitted: (_) => _load(reset: true),
                      decoration: InputDecoration(
                        prefixIcon: Icon(widget.kind.icon),
                        labelText: 'Filter ${widget.kind.title.toLowerCase()}',
                        hintText: 'Optional filename or keyword query',
                        isDense: true,
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: _loading ? null : () => _load(reset: true),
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
                        setState(() {
                          _timelineMode = false;
                          _selectedExt = ext;
                        });
                        _load(reset: true);
                      },
                    ),
                  const SizedBox(width: 4),
                  SegmentedButton<bool>(
                    key: const ValueKey('modality-view-toggle'),
                    showSelectedIcon: false,
                    segments: const [
                      ButtonSegment<bool>(
                        value: true,
                        icon: Icon(Icons.grid_view_rounded, size: 18),
                        tooltip: 'Grid view',
                      ),
                      ButtonSegment<bool>(
                        value: false,
                        icon: Icon(Icons.view_list_rounded, size: 18),
                        tooltip: 'List view',
                      ),
                    ],
                    selected: {_gridMode},
                    onSelectionChanged: (sel) {
                      setState(() {
                        _timelineMode = false;
                        _gridMode = sel.first;
                      });
                    },
                  ),
                  if (widget.kind == NexusModalityKind.images)
                    FilterChip(
                      key: const ValueKey('images-timeline-toggle'),
                      avatar: const Icon(Icons.timeline_rounded, size: 16),
                      label: const Text('Timeline'),
                      selected: _timelineMode,
                      onSelected: (v) => setState(() => _timelineMode = v),
                    ),
                ],
              ),
              const SizedBox(height: 8),
              SearchScopeBar(
                roots: _roots,
                state: _scope,
                showModalityChips: false,
                compact: true,
                onChanged: (next) {
                  setState(() => _scope = next);
                  _load(reset: true);
                },
              ),
            ],
          ),
        ),
        if (_loading && !_timelineMode) const LinearProgressIndicator(minHeight: 2),
        Divider(height: 1, color: surfaces.hairline),
        Expanded(
          child: _timelineMode && widget.kind == NexusModalityKind.images
              ? PhotosTimelineView(
                  repository: widget.repository,
                  rootIds: _scope.rootIds.toList(growable: false),
                )
              : _error != null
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
                            onPressed: () => _load(reset: true),
                            child: const Text('Retry'),
                          ),
                        ],
                      ),
                    ),
                  ),
                )
              : !_hasLoaded || _items.isEmpty
                  ? NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: widget.kind.icon,
                      title: 'No .$_selectedExt ${widget.kind.title.toLowerCase()} found',
                      description: widget.kind.emptyDescription,
                      badgeLabel: '0 hits',
                    )
                  : _gridMode
                      ? _buildGrid()
                      : _buildList(scheme),
        ),
        if (_loadingMore && !_timelineMode)
          LinearProgressIndicator(
            minHeight: 2,
            color: surfaces.accentPrimary,
          ),
        if (_hasLoaded && _totalHits > 0 && !_timelineMode) ...[
          Divider(height: 1, color: surfaces.hairline),
          Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: NexusTokens.spaceLg,
              vertical: 6,
            ),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Showing ${_items.length} of $_totalHits',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                if (_hasMore && !_loadingMore)
                  TextButton(
                    onPressed: () => _load(reset: false),
                    child: const Text('Load more'),
                  ),
              ],
            ),
          ),
        ],
      ],
    );
  }

  Widget _buildGrid() {
    return GridView.builder(
      key: const ValueKey('modality-grid-view'),
      controller: _scrollController,
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
        maxCrossAxisExtent: 250,
        mainAxisSpacing: 14,
        crossAxisSpacing: 14,
        childAspectRatio: 1.08,
      ),
      itemCount: _items.length,
      itemBuilder: (context, index) {
        final hit = _items[index];
        final canEdit = widget.onOpenInEditor != null &&
            widget.kind.editableExtensions.contains(hit.ext.toLowerCase());
        return VisualFileCard(
          key: ValueKey('modality-${widget.kind.name}-${hit.fileId}'),
          hit: hit,
          roots: _roots,
          repository: widget.repository,
          icon: widget.kind.icon,
          onPreview: () => _openPreview(hit),
          onEdit: canEdit
              ? () => widget.onOpenInEditor!(hit.rootId, hit.relPath)
              : null,
        );
      },
    );
  }

  Widget _buildList(ColorScheme scheme) {
    return ListView.separated(
      key: const ValueKey('modality-list-view'),
      controller: _scrollController,
      itemCount: _items.length,
      separatorBuilder: (_, _) => const Divider(height: 1),
      itemBuilder: (context, index) {
        final hit = _items[index];
        final canEdit = widget.onOpenInEditor != null &&
            widget.kind.editableExtensions.contains(hit.ext.toLowerCase());
        return ListTile(
          key: ValueKey('modality-${widget.kind.name}-${hit.fileId}'),
          leading: Icon(widget.kind.icon),
          onTap: () => _openPreview(hit),
          title: Text(
            hit.displayName,
            overflow: TextOverflow.ellipsis,
          ),
          subtitle: Text(
            '${formatFriendlyPath('${hit.rootId}/${hit.relPath}', _roots)}'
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
    );
  }
}
