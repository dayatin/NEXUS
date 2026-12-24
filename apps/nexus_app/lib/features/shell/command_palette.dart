import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/bridge/open_external.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/platform/platform_profile.dart';
import '../../core/theme/nexus_theme.dart';
import '../../core/theme/theme_controller.dart';
import '../../shared/widgets/local_image_view.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/search_scope_bar.dart';
import '../views/connected_views.dart' show formatBytes, formatTimestampUtc;
import '../views/smart_lenses_view.dart' show showSaveVirtualViewDialog;

const List<_ModalityOption> _modalityCycle = [
  _ModalityOption(id: null, label: 'All'),
  _ModalityOption(id: 'documents', label: 'Docs'),
  _ModalityOption(id: 'images', label: 'Images'),
  _ModalityOption(id: 'videos', label: 'Videos'),
  _ModalityOption(id: 'audio', label: 'Audio'),
];

const Set<String> _imageExtensions = {
  'png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp',
};

const Set<String> _leadingQueryFillerWords = {
  'find', 'show', 'search', 'for', 'me', 'all', 'get', 'list', 'please',
  'any', 'the', 'my', 'with',
};

/// Strips leading conversational filler words from natural-language search
/// prompts (e.g. `"find red car"` → `"red car"`) while keeping single filler
/// words intact so literal filename searches like `"find"` still work.
String normalizeSpotlightQuery(String raw) {
  final trimmed = raw.trim();
  if (trimmed.isEmpty) return '';
  final tokens = trimmed.split(RegExp(r'\s+'));
  var start = 0;
  while (start < tokens.length &&
      _leadingQueryFillerWords.contains(tokens[start].toLowerCase())) {
    start++;
  }
  if (start >= tokens.length) {
    return trimmed;
  }
  return tokens.sublist(start).join(' ');
}

class _ModalityOption {
  const _ModalityOption({required this.id, required this.label});
  final String? id;
  final String label;
}

class _SpotlightItem {
  const _SpotlightItem.action({
    required this.label,
    required this.subtitle,
    required this.icon,
    required this.onRun,
  }) : hit = null;

  const _SpotlightItem.file({
    required this.hit,
    required this.subtitle,
    required this.icon,
  })  : label = '',
        onRun = null;

  final RichSearchHitDto? hit;
  final String label;
  final String subtitle;
  final IconData icon;
  final VoidCallback? onRun;

  bool get isFile => hit != null;
  String get displayLabel => isFile ? hit!.displayName : label;
}

/// Opens the centered glass Global Spotlight overlay (`Ctrl/Cmd+K`) (`Subphases 2.1.2 / 2.2.1 / 2.2.2`).
///
/// Queries `repository.scopedSearch` live-as-you-type (`80ms` debounce) when the
/// Rust engine is linked, with interactive scope pills, keyboard navigation, and
/// a live desktop split-pane preview (`>900px`).
Future<void> showNexusCommandPalette({
  required BuildContext context,
  required ValueChanged<NexusDestination> onNavigate,
  required ThemeController themeController,
  NexusEngineRepository? repository,
}) {
  final actions = <_SpotlightItem>[
    for (final dest in NexusDestination.values)
      _SpotlightItem.action(
        label: dest.label,
        subtitle: dest.space.label,
        icon: dest.icon,
        onRun: () => onNavigate(dest),
      ),
    _SpotlightItem.action(
      label: 'Theme: System',
      subtitle: 'Follow OS appearance',
      icon: Icons.brightness_auto_outlined,
      onRun: () => themeController.setMode(ThemeMode.system),
    ),
    _SpotlightItem.action(
      label: 'Theme: Light',
      subtitle: 'Switch to light theme',
      icon: Icons.light_mode_outlined,
      onRun: () => themeController.setMode(ThemeMode.light),
    ),
    _SpotlightItem.action(
      label: 'Theme: Dark',
      subtitle: 'Switch to dark theme',
      icon: Icons.dark_mode_outlined,
      onRun: () => themeController.setMode(ThemeMode.dark),
    ),
  ];

  return showDialog<void>(
    context: context,
    barrierColor: Colors.black.withValues(alpha: 0.55),
    builder: (ctx) => _GlobalSpotlightDialog(
      actions: actions,
      repository: repository,
      parentContext: context,
    ),
  );
}

class _GlobalSpotlightDialog extends StatefulWidget {
  const _GlobalSpotlightDialog({
    required this.actions,
    required this.repository,
    required this.parentContext,
  });

  final List<_SpotlightItem> actions;
  final NexusEngineRepository? repository;
  final BuildContext parentContext;

  @override
  State<_GlobalSpotlightDialog> createState() => _GlobalSpotlightDialogState();
}

class _GlobalSpotlightDialogState extends State<_GlobalSpotlightDialog> {
  static const Duration _debounceDuration = Duration(milliseconds: 80);

  final TextEditingController _controller = TextEditingController();
  final FocusNode _inputFocusNode = FocusNode();
  final Map<int, String> _resolvedPaths = {};
  Timer? _debounce;
  String _query = '';
  int _modalityIndex = 0;
  SearchScopeState _scope = const SearchScopeState();
  int _selectedIndex = 0;
  int _searchGen = 0;
  bool _searching = false;
  bool _rootsLoaded = false;
  List<RootDto> _roots = const [];
  List<RichSearchHitDto> _fileHits = const [];
  String? _searchError;
  String? _actionMessage;

  bool get _engineLinked => widget.repository?.isEngineLinked == true;

  @override
  void initState() {
    super.initState();
    _inputFocusNode.onKeyEvent = _handleKeyEvent;
    if (_engineLinked) {
      unawaited(_ensureRootsLoaded());
    }
  }

  Future<void> _ensureRootsLoaded() async {
    if (_rootsLoaded || !_engineLinked) return;
    _rootsLoaded = true;
    try {
      final roots = await widget.repository!.listRoots();
      if (!mounted) return;
      setState(() => _roots = roots);
    } catch (_) {
      // Friendly path formatter falls back cleanly on prettified root slugs.
    }
  }

  Future<String?> _resolvePath(int fileId) async {
    if (!_engineLinked) return null;
    if (_resolvedPaths.containsKey(fileId)) return _resolvedPaths[fileId];
    try {
      final path = await widget.repository!.resolveFilePath(fileId);
      if (!mounted) return path;
      setState(() => _resolvedPaths[fileId] = path);
      return path;
    } catch (_) {
      return null;
    }
  }

  @override
  void dispose() {
    _debounce?.cancel();
    _controller.dispose();
    _inputFocusNode.dispose();
    super.dispose();
  }

  void _onQueryChanged(String value) {
    setState(() {
      _query = value;
      _selectedIndex = 0;
      _actionMessage = null;
    });
    _scheduleSearch();
  }

  void _cycleModality() {
    setState(() {
      _modalityIndex = (_modalityIndex + 1) % _modalityCycle.length;
      final mod = _modalityCycle[_modalityIndex].id;
      _scope = _scope.copyWith(
        modalities: mod == null ? const {} : {mod},
      );
      _selectedIndex = 0;
      _actionMessage = null;
    });
    _scheduleSearch(immediate: true);
  }

  void _onScopeChanged(SearchScopeState next) {
    setState(() {
      _scope = next;
      if (next.modalities.length == 1) {
        final single = next.modalities.first;
        final idx = _modalityCycle.indexWhere((m) => m.id == single);
        _modalityIndex = idx >= 0 ? idx : 0;
      } else {
        _modalityIndex = 0;
      }
      _selectedIndex = 0;
      _actionMessage = null;
    });
    _scheduleSearch(immediate: true);
  }

  void _scheduleSearch({bool immediate = false}) {
    _debounce?.cancel();
    if (!_engineLinked) return;
    final trimmed = _query.trim();
    if (trimmed.isEmpty && !_scope.hasAnyFilter) {
      setState(() {
        _searching = false;
        _fileHits = const [];
        _searchError = null;
      });
      return;
    }
    if (immediate) {
      _executeScopedSearch(trimmed);
    } else {
      _debounce = Timer(_debounceDuration, () {
        _executeScopedSearch(trimmed);
      });
    }
  }

  Future<void> _executeScopedSearch(String query) async {
    if (!mounted || !_engineLinked) return;
    final gen = ++_searchGen;
    setState(() {
      _searching = true;
      _searchError = null;
    });
    final effectiveQuery = normalizeSpotlightQuery(query);
    List<String>? overrideRoots;
    if (_scope.offlineOnly) {
      overrideRoots = _roots
          .where((r) => r.availability == Availability.offlineDrive)
          .map((r) => r.id)
          .toList(growable: false);
      if (overrideRoots.isEmpty) {
        if (!mounted || gen != _searchGen) return;
        setState(() {
          _fileHits = const [];
          _searching = false;
        });
        return;
      }
    }
    try {
      unawaited(_ensureRootsLoaded());
      final page = await widget.repository!.scopedSearch(
        _scope.toScopedQuery(
          effectiveQuery,
          overrideRootIds: overrideRoots,
          limit: 20,
          offset: 0,
        ),
      );
      if (!mounted || gen != _searchGen) return;
      final hits = _scope.whatsappOnly
          ? page.hits
              .where((h) => h.relPath.toLowerCase().contains('whatsapp'))
              .toList(growable: false)
          : page.hits;
      setState(() {
        _fileHits = hits;
        _searching = false;
        _selectedIndex = 0;
      });
      if (hits.isNotEmpty) {
        final first = hits.first;
        if (_imageExtensions.contains(first.ext.toLowerCase())) {
          unawaited(_resolvePath(first.fileId));
        }
      }
    } catch (e) {
      if (!mounted || gen != _searchGen) return;
      setState(() {
        _searchError = e.toString();
        _fileHits = const [];
        _searching = false;
      });
    }
  }

  IconData _iconForExt(String ext) {
    return switch (ext.toLowerCase()) {
      'pdf' => Icons.picture_as_pdf_outlined,
      'png' || 'jpg' || 'jpeg' || 'webp' || 'gif' || 'bmp' =>
        Icons.image_outlined,
      'mp4' || 'mov' || 'mkv' || 'webm' => Icons.videocam_outlined,
      'mp3' || 'wav' || 'flac' || 'ogg' || 'm4a' => Icons.audio_file_outlined,
      _ => Icons.description_outlined,
    };
  }

  List<_SpotlightItem> get _combinedItems {
    final q = _query.trim().toLowerCase();
    final items = <_SpotlightItem>[];

    for (final hit in _fileHits) {
      items.add(
        _SpotlightItem.file(
          hit: hit,
          subtitle: formatFriendlyPath('${hit.rootId}/${hit.relPath}', _roots),
          icon: _iconForExt(hit.ext),
        ),
      );
    }

    final matchingActions = q.isEmpty
        ? (!_scope.hasAnyFilter ? widget.actions : const <_SpotlightItem>[])
        : widget.actions
            .where((a) =>
                a.label.toLowerCase().contains(q) ||
                a.subtitle.toLowerCase().contains(q))
            .toList(growable: false);
    items.addAll(matchingActions);
    return items;
  }

  void _selectIndex(int index, List<_SpotlightItem> items) {
    if (index == _selectedIndex || index < 0 || index >= items.length) return;
    setState(() {
      _selectedIndex = index;
      _actionMessage = null;
    });
    final item = items[index];
    if (item.isFile && _imageExtensions.contains(item.hit!.ext.toLowerCase())) {
      unawaited(_resolvePath(item.hit!.fileId));
    }
  }

  void _activate(_SpotlightItem item) {
    Navigator.of(context).pop();
    if (item.isFile && widget.repository != null) {
      final hit = item.hit!;
      showNexusFilePreview(
        widget.parentContext,
        repository: widget.repository!,
        fileId: hit.fileId,
        displayName: hit.displayName,
        relPath: hit.relPath,
        rootId: hit.rootId,
        ext: hit.ext,
        initialPositionMs: hit.matchedTimestampMs,
        initialPageNumber: hit.matchedPageNumber,
        matchReason: hit.matchReason,
      );
    } else {
      item.onRun?.call();
    }
  }

  Future<void> _copyPath(RichSearchHitDto hit) async {
    final resolved = await _resolvePath(hit.fileId) ??
        formatFriendlyPath('${hit.rootId}/${hit.relPath}', _roots);
    await Clipboard.setData(ClipboardData(text: resolved));
    if (!mounted) return;
    setState(() => _actionMessage = 'Path copied');
  }

  Future<void> _revealInExplorer(RichSearchHitDto hit) async {
    final resolved = await _resolvePath(hit.fileId);
    if (!mounted) return;
    if (resolved == null) {
      setState(() => _actionMessage = 'Could not resolve original path.');
      return;
    }
    final err = await revealFileInExplorer(resolved);
    if (!mounted) return;
    setState(() => _actionMessage = err ?? 'Opened in file manager');
  }

  KeyEventResult _handleKeyEvent(FocusNode _, KeyEvent event) {
    if (event is! KeyDownEvent && event is! KeyRepeatEvent) {
      return KeyEventResult.ignored;
    }
    final items = _combinedItems;
    if (event.logicalKey == LogicalKeyboardKey.escape) {
      Navigator.of(context).pop();
      return KeyEventResult.handled;
    }
    if (event.logicalKey == LogicalKeyboardKey.tab) {
      _cycleModality();
      return KeyEventResult.handled;
    }
    if (event.logicalKey == LogicalKeyboardKey.arrowDown) {
      if (items.isNotEmpty) {
        _selectIndex((_selectedIndex + 1) % items.length, items);
      }
      return KeyEventResult.handled;
    }
    if (event.logicalKey == LogicalKeyboardKey.arrowUp) {
      if (items.isNotEmpty) {
        _selectIndex((_selectedIndex - 1 + items.length) % items.length, items);
      }
      return KeyEventResult.handled;
    }
    if (event.logicalKey == LogicalKeyboardKey.enter) {
      if (items.isNotEmpty) {
        final safeIdx = _selectedIndex.clamp(0, items.length - 1);
        _activate(items[safeIdx]);
      }
      return KeyEventResult.handled;
    }
    return KeyEventResult.ignored;
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final items = _combinedItems;
    final activeModality = _modalityCycle[_modalityIndex];
    final safeIndex = items.isEmpty ? 0 : _selectedIndex.clamp(0, items.length - 1);
    final selectedItem = items.isEmpty ? null : items[safeIndex];
    final showSplitPane = MediaQuery.of(context).size.width > 900;

    return Dialog(
      insetPadding: const EdgeInsets.all(20),
      backgroundColor: Colors.transparent,
      child: ConstrainedBox(
        constraints: BoxConstraints(
          maxWidth: showSplitPane ? 960 : 640,
          maxHeight: showSplitPane ? 580 : 520,
        ),
        child: NexusGlassCard(
          key: const ValueKey('spotlight-dialog'),
          padding: const EdgeInsets.all(16),
          borderRadius: NexusTokens.radiusXl,
          backgroundColor: surfaces.elevated.withValues(alpha: 0.92),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              TextField(
                key: const ValueKey('spotlight-input'),
                controller: _controller,
                focusNode: _inputFocusNode,
                autofocus: true,
                textInputAction: TextInputAction.go,
                decoration: InputDecoration(
                  prefixIcon: Icon(
                    Icons.search_rounded,
                    color: surfaces.accentPrimary,
                  ),
                  hintText: _engineLinked
                      ? 'Search files, media, or jump to a view…'
                      : 'Jump to view or switch theme…',
                  suffixIcon: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      if (_engineLinked && _query.trim().isNotEmpty)
                        IconButton(
                          key: const ValueKey('spotlight-save-virtual-view'),
                          tooltip: 'Save as Virtual View',
                          icon: const Icon(Icons.bookmark_add_outlined, size: 20),
                          onPressed: () async {
                            final saved = await showSaveVirtualViewDialog(
                              context,
                              repository: widget.repository!,
                              initialPrompt: _query.trim(),
                            );
                            if (saved != null && mounted) {
                              setState(() {
                                _actionMessage = 'Saved virtual view "${saved.name}"';
                              });
                            }
                          },
                        ),
                      if (_engineLinked)
                        Padding(
                          padding: const EdgeInsets.only(right: 4),
                          child: ActionChip(
                            key: const ValueKey('spotlight-modality-chip'),
                            label: Text(activeModality.label),
                            visualDensity: VisualDensity.compact,
                            onPressed: _cycleModality,
                          ),
                        ),
                      IconButton(
                        tooltip: 'Close (Esc)',
                        icon: const Icon(Icons.close),
                        onPressed: () => Navigator.of(context).pop(),
                      ),
                    ],
                  ),
                ),
                onChanged: _onQueryChanged,
                onSubmitted: (_) {
                  if (items.isNotEmpty) {
                    _activate(items[safeIndex]);
                  }
                },
              ),
              if (_engineLinked) ...[
                const SizedBox(height: 8),
                SearchScopeBar(
                  roots: _roots,
                  state: _scope,
                  compact: true,
                  onChanged: _onScopeChanged,
                ),
              ],
              if (_searching) ...[
                const SizedBox(height: 8),
                LinearProgressIndicator(
                  minHeight: 2,
                  color: surfaces.accentPrimary,
                ),
              ] else
                const SizedBox(height: 10),
              if (_searchError != null)
                Padding(
                  padding: const EdgeInsets.only(bottom: 8),
                  child: Text(
                    'Search error: $_searchError',
                    style: TextStyle(color: scheme.error, fontSize: 12),
                  ),
                ),
              Flexible(
                child: showSplitPane
                    ? Row(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Expanded(
                            flex: 5,
                            child: _buildResultsList(items, safeIndex),
                          ),
                          const SizedBox(width: 12),
                          VerticalDivider(width: 1, color: surfaces.hairline),
                          const SizedBox(width: 12),
                          Expanded(
                            flex: 4,
                            child: _buildPreviewPane(selectedItem),
                          ),
                        ],
                      )
                    : _buildResultsList(items, safeIndex),
              ),
              const SizedBox(height: 8),
              Divider(height: 1, color: surfaces.hairline),
              const SizedBox(height: 6),
              Wrap(
                spacing: 12,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  Text('↑↓ Navigate',
                      style: Theme.of(context).textTheme.labelSmall),
                  Text('Enter Open',
                      style: Theme.of(context).textTheme.labelSmall),
                  Text('Tab Modality',
                      style: Theme.of(context).textTheme.labelSmall),
                  Text('Esc Close',
                      style: Theme.of(context).textTheme.labelSmall),
                  if (_actionMessage != null)
                    Text(
                      _actionMessage!,
                      style: Theme.of(context).textTheme.labelSmall?.copyWith(
                            color: surfaces.accentPrimary,
                          ),
                    ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildResultsList(List<_SpotlightItem> items, int safeIndex) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final normalizedQuery = normalizeSpotlightQuery(_query);
    final showVisualHint = !_searching &&
        _engineLinked &&
        _fileHits.isEmpty &&
        normalizedQuery.isNotEmpty;
    if (items.isEmpty) {
      return Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              _searching
                  ? 'Searching…'
                  : 'No matching files, view, or command.',
              textAlign: TextAlign.center,
              style: TextStyle(color: scheme.onSurfaceVariant),
            ),
            if (showVisualHint) ...[
              const SizedBox(height: 10),
              Text(
                key: const ValueKey('spotlight-visual-pack-hint'),
                PlatformCapabilityProfile.current().isMobile
                    ? 'No filename, OCR, label, or color matches for "$normalizedQuery". '
                        'Enable On-Device Visual AI (OCR, Labels & Colors) in Settings and scan photos. '
                        'Full SigLIP neural search is not compiled into this build.'
                    : 'No filename or text matches for "$normalizedQuery". '
                        'Install optional Local AI Model Packs in Settings (Visual Search Pack · SigLIP) '
                        'for offline visual & spoken-word search (requires a compiled ONNX/Candle inference runtime).',
                textAlign: TextAlign.center,
                style: Theme.of(context)
                    .textTheme
                    .bodySmall
                    ?.copyWith(color: surfaces.accentSecondary),
              ),
            ],
          ],
        ),
      );
    }
    final list = ListView.builder(
      shrinkWrap: true,
      itemCount: items.length,
      itemBuilder: (ctx, i) {
        final item = items[i];
        final selected = i == safeIndex;
        return MouseRegion(
          onEnter: (_) => _selectIndex(i, items),
          child: ListTile(
            key: ValueKey(
              item.isFile
                  ? 'spotlight-file-${item.hit!.fileId}'
                  : 'spotlight-action-$i',
            ),
            dense: true,
            selected: selected,
            selectedTileColor: surfaces.accentPrimary.withValues(alpha: 0.14),
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
            ),
            leading: Icon(
              item.icon,
              color: selected
                  ? surfaces.accentPrimary
                  : scheme.onSurfaceVariant,
            ),
            title: Text(
              item.displayLabel,
              overflow: TextOverflow.ellipsis,
            ),
            subtitle: Text(
              item.subtitle,
              overflow: TextOverflow.ellipsis,
            ),
            trailing: item.isFile
                ? Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      if (_roots.any((r) =>
                          r.id == item.hit!.rootId &&
                          r.availability == Availability.offlineDrive))
                        Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: _metaPill(context, 'Offline'),
                        ),
                      if (item.hit!.matchReason.isNotEmpty)
                        Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: _metaPill(context, item.hit!.matchReason),
                        ),
                      if (item.hit!.matchedTimestampMs != null)
                        Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: _metaPill(
                            context,
                            _formatMatchTimestamp(
                              item.hit!.matchedTimestampMs!,
                            ),
                          ),
                        )
                      else if (item.hit!.matchedPageNumber != null)
                        Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: _metaPill(
                            context,
                            'p.${item.hit!.matchedPageNumber}',
                          ),
                        ),
                      Text(
                        '.${item.hit!.ext}',
                        style: Theme.of(context).textTheme.labelSmall,
                      ),
                    ],
                  )
                : null,
            onTap: () => _activate(item),
          ),
        );
      },
    );
    if (!showVisualHint) return list;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Flexible(child: list),
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 8, 12, 4),
          child: Text(
            key: const ValueKey('spotlight-visual-pack-hint'),
            PlatformCapabilityProfile.current().isMobile
                ? 'No filename, OCR, label, or color matches for "$normalizedQuery". '
                    'Enable On-Device Visual AI (OCR, Labels & Colors) in Settings and scan photos. '
                    'Full SigLIP neural search is not compiled into this build.'
                : 'No filename or text matches for "$normalizedQuery". '
                    'Install optional Local AI Model Packs in Settings (Visual Search Pack · SigLIP) '
                    'for offline visual & spoken-word search (requires a compiled ONNX/Candle inference runtime).',
            style: Theme.of(context)
                .textTheme
                .bodySmall
                ?.copyWith(color: surfaces.accentSecondary),
          ),
        ),
      ],
    );
  }

  Widget _buildPreviewPane(_SpotlightItem? item) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;

    if (item == null) {
      return Container(
        key: const ValueKey('spotlight-preview-pane'),
        alignment: Alignment.center,
        padding: const EdgeInsets.all(16),
        child: Text(
          'Select a result to inspect details.',
          style: Theme.of(context).textTheme.bodySmall,
          textAlign: TextAlign.center,
        ),
      );
    }

    if (!item.isFile) {
      return Container(
        key: const ValueKey('spotlight-preview-pane'),
        padding: const EdgeInsets.all(16),
        decoration: BoxDecoration(
          color: surfaces.surface,
          borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
          border: Border.all(color: surfaces.hairline),
        ),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(item.icon, size: 42, color: surfaces.accentPrimary),
            const SizedBox(height: 12),
            Text(
              item.displayLabel,
              style: Theme.of(context).textTheme.titleMedium,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 6),
            Text(
              item.subtitle,
              style: Theme.of(context).textTheme.bodySmall,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 16),
            FilledButton.tonalIcon(
              onPressed: () => _activate(item),
              icon: const Icon(Icons.open_in_new, size: 16),
              label: const Text('Open'),
            ),
          ],
        ),
      );
    }

    final hit = item.hit!;
    final isImage = _imageExtensions.contains(hit.ext.toLowerCase());
    final resolvedPath = _resolvedPaths[hit.fileId];

    return Container(
      key: const ValueKey('spotlight-preview-pane'),
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: surfaces.surface,
        borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
        border: Border.all(color: surfaces.hairline),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(
            child: SingleChildScrollView(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Container(
                    height: 112,
                    decoration: BoxDecoration(
                      color: surfaces.elevated,
                      borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                      border: Border.all(color: surfaces.hairline),
                    ),
                    clipBehavior: Clip.antiAlias,
                    child: isImage && resolvedPath != null
                        ? LocalImagePreview(absPath: resolvedPath)
                        : Center(
                            child: Column(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                Icon(
                                  item.icon,
                                  size: 36,
                                  color: surfaces.accentPrimary,
                                ),
                                const SizedBox(height: 4),
                                Text(
                                  hit.ext.isEmpty
                                      ? 'FILE'
                                      : hit.ext.toUpperCase(),
                                  style: Theme.of(context).textTheme.labelSmall,
                                ),
                              ],
                            ),
                          ),
                  ),
                  const SizedBox(height: 10),
                  Text(
                    hit.displayName,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    item.subtitle,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: Theme.of(context)
                        .textTheme
                        .bodySmall
                        ?.copyWith(color: scheme.onSurfaceVariant),
                  ),
                  const SizedBox(height: 8),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: [
                      if (_roots.any((r) =>
                          r.id == hit.rootId &&
                          r.availability == Availability.offlineDrive))
                        _metaPill(context, 'Offline Drive'),
                      if (hit.matchReason.isNotEmpty)
                        _metaPill(context, hit.matchReason),
                      _metaPill(context, formatBytes(hit.sizeBytes)),
                      if (hit.mtimeMs > 0)
                        _metaPill(context, formatTimestampUtc(hit.mtimeMs)),
                      if (hit.matchedTimestampMs != null)
                        _metaPill(
                          context,
                          'Jump @ ${_formatMatchTimestamp(hit.matchedTimestampMs!)}',
                        )
                      else if (hit.matchedPageNumber != null)
                        _metaPill(
                          context,
                          'Jump p.${hit.matchedPageNumber}',
                        ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  Text(
                    (hit.snippet != null && hit.snippet!.trim().isNotEmpty)
                        ? hit.snippet!.trim()
                        : 'No text excerpt indexed for this file.',
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: [
              FilledButton.icon(
                key: const ValueKey('spotlight-open-reader'),
                style: FilledButton.styleFrom(
                  visualDensity: VisualDensity.compact,
                ),
                onPressed: () => _activate(item),
                icon: const Icon(Icons.menu_book_outlined, size: 15),
                label: const Text('Open Reader'),
              ),
              OutlinedButton.icon(
                key: const ValueKey('spotlight-reveal'),
                style: OutlinedButton.styleFrom(
                  visualDensity: VisualDensity.compact,
                ),
                onPressed: () => _revealInExplorer(hit),
                icon: const Icon(Icons.folder_open_outlined, size: 15),
                label: const Text('Reveal in Explorer'),
              ),
              TextButton.icon(
                key: const ValueKey('spotlight-copy-path'),
                style: TextButton.styleFrom(
                  visualDensity: VisualDensity.compact,
                ),
                onPressed: () => _copyPath(hit),
                icon: const Icon(Icons.copy_outlined, size: 15),
                label: const Text('Copy Path'),
              ),
            ],
          ),
        ],
      ),
    );
  }

  static String _formatMatchTimestamp(int ms) {
    final totalSecs = (ms / 1000).floor().clamp(0, 86400 * 10);
    final hrs = totalSecs ~/ 3600;
    final mins = (totalSecs % 3600) ~/ 60;
    final secs = totalSecs % 60;
    final mm = mins.toString().padLeft(2, '0');
    final ss = secs.toString().padLeft(2, '0');
    return hrs > 0 ? '$hrs:$mm:$ss' : '$mm:$ss';
  }

  Widget _metaPill(BuildContext context, String text) {
    final surfaces = NexusSurfaceColors.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      decoration: BoxDecoration(
        color: surfaces.elevated,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: surfaces.hairline),
      ),
      child: Text(text, style: Theme.of(context).textTheme.labelSmall),
    );
  }
}
