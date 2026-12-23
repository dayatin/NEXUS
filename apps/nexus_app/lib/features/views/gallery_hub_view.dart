import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/contextual_selection_bar.dart';
import '../../shared/widgets/multi_select_controller.dart';
import '../onboarding/onboarding_wizard_sheet.dart';
import 'bin_view.dart';
import 'favourites_view.dart';
import 'folders_view.dart';
import 'modality_views.dart';
import 'photos_timeline_view.dart';

/// Active surface inside [GalleryHubView].
enum GalleryHubMode {
  photos,
  folders,
}

/// Clean Gallery-style dual-view shell uniting [PhotosTimelineView] and
/// [FoldersView] (`Subphase 7.3.1`).
///
/// Renders a minimal top header (`[icon] Gallery` + `⋮` overflow menu), a
/// segmented switcher on desktop (`>= 600px`), and a sleek bottom dual-tab bar
/// on compact widths (`< 600px`).
class GalleryHubView extends StatefulWidget {
  const GalleryHubView({
    super.key,
    required this.repository,
    this.initialMode = GalleryHubMode.photos,
    this.externalReloadToken = 0,
    this.onOpenFavourites,
    this.onOpenBin,
    this.onOpenSettings,
    this.onCompareDuplicates,
    this.onOpenDrawer,
    this.onOpenSpotlight,
    this.onOpenHome,
  });

  final NexusEngineRepository repository;
  final GalleryHubMode initialMode;
  final int externalReloadToken;
  final VoidCallback? onOpenFavourites;
  final VoidCallback? onOpenBin;
  final VoidCallback? onOpenSettings;
  final VoidCallback? onCompareDuplicates;
  final VoidCallback? onOpenDrawer;
  final VoidCallback? onOpenSpotlight;
  final VoidCallback? onOpenHome;

  @override
  State<GalleryHubView> createState() => _GalleryHubViewState();
}

class _GalleryHubViewState extends State<GalleryHubView> {
  final GallerySelectionController _selection = GallerySelectionController();
  final Map<int, MediaTimelineItemDto> _itemsById = <int, MediaTimelineItemDto>{};
  late GalleryHubMode _mode;
  bool _showRawFilter = false;
  bool _showFavourites = false;
  bool _showBin = false;
  FolderSummaryDto? _activeFolder;
  int _newFolderRequestCount = 0;
  int _reloadToken = 0;

  @override
  void initState() {
    super.initState();
    _mode = widget.initialMode;
  }

  @override
  void didUpdateWidget(covariant GalleryHubView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.externalReloadToken != widget.externalReloadToken) {
      setState(() => _reloadToken++);
    }
  }

  @override
  void dispose() {
    _selection.dispose();
    super.dispose();
  }

  void _selectMode(GalleryHubMode next) {
    _selection.clear();
    setState(() {
      _mode = next;
      _showRawFilter = false;
      _showFavourites = false;
      _showBin = false;
      if (next == GalleryHubMode.folders) {
        _activeFolder = null;
      }
    });
  }

  bool get _canHandleBack =>
      _selection.isActive ||
      _showBin ||
      _showFavourites ||
      _showRawFilter ||
      _activeFolder != null ||
      _mode == GalleryHubMode.folders;

  void _handleBack() {
    if (_selection.isActive) {
      _selection.clear();
      return;
    }
    if (_showBin || _showFavourites || _showRawFilter) {
      setState(() {
        _showBin = false;
        _showFavourites = false;
        _showRawFilter = false;
      });
      return;
    }
    if (_activeFolder != null) {
      setState(() {
        _activeFolder = null;
        _mode = GalleryHubMode.folders;
      });
      return;
    }
    if (_mode == GalleryHubMode.folders) {
      setState(() => _mode = GalleryHubMode.photos);
    }
  }

  void _handleOverflowAction(String action) {
    switch (action) {
      case 'new_folder':
        setState(() {
          _mode = GalleryHubMode.folders;
          _showRawFilter = false;
          _showFavourites = false;
          _showBin = false;
          _newFolderRequestCount++;
        });
      case 'filter_files':
        setState(() {
          _showFavourites = false;
          _showBin = false;
          _showRawFilter = !_showRawFilter;
        });
      case 'favourites':
        if (widget.onOpenFavourites != null) {
          widget.onOpenFavourites!();
        } else {
          setState(() {
            _showRawFilter = false;
            _showBin = false;
            _showFavourites = true;
          });
        }
      case 'bin':
        if (widget.onOpenBin != null) {
          widget.onOpenBin!();
        } else {
          setState(() {
            _showRawFilter = false;
            _showFavourites = false;
            _showBin = true;
          });
        }
      case 'settings':
        widget.onOpenSettings?.call();
      case 'home':
        widget.onOpenHome?.call();
      case 'scan_folders':
        showOnboardingWizardSheet(
          context,
          repository: widget.repository,
        ).then((changed) {
          if (changed && mounted) setState(() => _reloadToken++);
        });
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;

    return ListenableBuilder(
      listenable: _selection,
      builder: (context, _) {
        return PopScope(
          canPop: !_canHandleBack,
          onPopInvokedWithResult: (didPop, _) {
            if (!didPop) {
              _handleBack();
            }
          },
          child: LayoutBuilder(
            builder: (context, constraints) {
              final isCompact = constraints.maxWidth < 600;
              final scopedRootIds = _activeFolder != null
                  ? <String>[_activeFolder!.rootId]
                  : const <String>[];
              final inFolderView = _activeFolder != null &&
                  !_showRawFilter &&
                  !_showBin &&
                  !_showFavourites &&
                  _mode == GalleryHubMode.photos;

              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  // Replace Gallery header with ContextualSelectionBar while selecting.
                  Builder(
                    builder: (context) {
                      final showSelectionBar = _selection.isActive &&
                          !_showBin &&
                          !_showFavourites &&
                          !_showRawFilter &&
                          _mode == GalleryHubMode.photos;
                      if (showSelectionBar) {
                        return ContextualSelectionBar(
                          selection: _selection,
                          itemsById: _itemsById,
                          repository: widget.repository,
                          onReloadRequested: () => setState(() => _reloadToken++),
                          onCompareDuplicates: widget.onCompareDuplicates,
                        );
                      }
                      return Container(
                        key: const ValueKey('gallery-hub-header'),
                        padding: EdgeInsets.fromLTRB(
                          isCompact ? 4 : NexusTokens.spaceMd,
                          8,
                          4,
                          8,
                        ),
                        decoration: BoxDecoration(
                          color: surfaces.canvas,
                          border: Border(bottom: BorderSide(color: surfaces.hairline)),
                        ),
                        child: Row(
                          children: [
                            if (inFolderView) ...[
                              IconButton(
                                key: const ValueKey('gallery-folder-back-btn'),
                                tooltip: 'Back to Folders',
                                icon: const Icon(Icons.arrow_back_rounded, size: 22),
                                padding: EdgeInsets.zero,
                                constraints: const BoxConstraints(
                                  minWidth: 40,
                                  minHeight: 40,
                                ),
                                onPressed: () => setState(() {
                                  _activeFolder = null;
                                  _mode = GalleryHubMode.folders;
                                }),
                              ),
                              const SizedBox(width: 4),
                              Expanded(
                                child: Text(
                                  _activeFolder!.name,
                                  key: const ValueKey('gallery-folder-filter-chip'),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: Theme.of(context)
                                      .textTheme
                                      .titleMedium
                                      ?.copyWith(
                                        fontWeight: FontWeight.w600,
                                        letterSpacing: -0.2,
                                      ),
                                ),
                              ),
                            ] else ...[
                              if (widget.onOpenDrawer != null) ...[
                                IconButton(
                                  key: const ValueKey('gallery-drawer-btn'),
                                  tooltip: 'All spaces & tools',
                                  icon: const Icon(Icons.menu_rounded, size: 22),
                                  padding: EdgeInsets.zero,
                                  constraints: const BoxConstraints(
                                    minWidth: 40,
                                    minHeight: 40,
                                  ),
                                  onPressed: widget.onOpenDrawer,
                                ),
                                const SizedBox(width: 4),
                              ],
                              Container(
                                width: 28,
                                height: 28,
                                decoration: BoxDecoration(
                                  borderRadius: BorderRadius.circular(8),
                                  gradient: LinearGradient(
                                    begin: Alignment.topLeft,
                                    end: Alignment.bottomRight,
                                    colors: [
                                      surfaces.accentPrimary,
                                      surfaces.accentSecondary,
                                    ],
                                  ),
                                ),
                                child: Icon(
                                  Icons.photo_library_rounded,
                                  size: 16,
                                  color: surfaces.canvas,
                                ),
                              ),
                              const SizedBox(width: 10),
                              Expanded(
                                child: Text(
                                  'Gallery',
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: Theme.of(context)
                                      .textTheme
                                      .titleMedium
                                      ?.copyWith(
                                        fontWeight: FontWeight.w600,
                                        letterSpacing: -0.2,
                                      ),
                                ),
                              ),
                            ],
                            if (!isCompact && !_showRawFilter) ...[
                              const SizedBox(width: 8),
                              SegmentedButton<GalleryHubMode>(
                                key: const ValueKey('gallery-desktop-switcher'),
                                showSelectedIcon: false,
                                style: const ButtonStyle(
                                  visualDensity: VisualDensity.compact,
                                ),
                                segments: const [
                                  ButtonSegment<GalleryHubMode>(
                                    value: GalleryHubMode.photos,
                                    icon: Icon(Icons.photo_outlined, size: 16),
                                    label: Text('Photos'),
                                  ),
                                  ButtonSegment<GalleryHubMode>(
                                    value: GalleryHubMode.folders,
                                    icon: Icon(Icons.folder_outlined, size: 16),
                                    label: Text('Folders'),
                                  ),
                                ],
                                selected: {_mode},
                                onSelectionChanged: (sel) => _selectMode(sel.first),
                              ),
                              const SizedBox(width: 4),
                            ],
                            if (_showRawFilter) ...[
                              TextButton.icon(
                                key: const ValueKey('gallery-back-to-hub'),
                                onPressed: () =>
                                    setState(() => _showRawFilter = false),
                                icon: const Icon(Icons.arrow_back_rounded, size: 16),
                                label: const Text('Back to Gallery'),
                              ),
                              const SizedBox(width: 4),
                            ],
                            if (widget.onOpenSpotlight != null)
                              IconButton(
                                key: const ValueKey('gallery-search-btn'),
                                tooltip: 'Quick jump (Ctrl/Cmd+K)',
                                icon: const Icon(Icons.search_rounded, size: 21),
                                padding: EdgeInsets.zero,
                                constraints: const BoxConstraints(
                                  minWidth: 40,
                                  minHeight: 40,
                                ),
                                onPressed: widget.onOpenSpotlight,
                              ),
                            PopupMenuButton<String>(
                              key: const ValueKey('gallery-overflow-menu'),
                              icon: const Icon(Icons.more_vert_rounded),
                              padding: EdgeInsets.zero,
                              constraints: const BoxConstraints(
                                minWidth: 40,
                                minHeight: 40,
                              ),
                              tooltip: 'Gallery options',
                              onSelected: _handleOverflowAction,
                              itemBuilder: (_) => [
                                const PopupMenuItem(
                                  value: 'new_folder',
                                  child: Text('New folder'),
                                ),
                                const PopupMenuItem(
                                  value: 'scan_folders',
                                  child: Text('Add / Scan folders'),
                                ),
                                PopupMenuItem(
                                  value: 'filter_files',
                                  child: Text(
                                    _showRawFilter
                                        ? 'Back to Gallery view'
                                        : 'Filter by extension',
                                  ),
                                ),
                                const PopupMenuDivider(),
                                const PopupMenuItem(
                                  value: 'favourites',
                                  child: Text('Favourites'),
                                ),
                                const PopupMenuItem(
                                  value: 'bin',
                                  child: Text('Bin'),
                                ),
                                if (widget.onOpenHome != null)
                                  const PopupMenuItem(
                                    value: 'home',
                                    child: Text('Home dashboard'),
                                  ),
                                const PopupMenuItem(
                                  value: 'settings',
                                  child: Text('Settings'),
                                ),
                              ],
                            ),
                          ],
                        ),
                      );
                    },
                  ),
                  // Main Gallery body.
                  Expanded(
                    child: _showBin
                        ? BinView(
                            repository: widget.repository,
                            onBack: () => setState(() => _showBin = false),
                          )
                        : _showFavourites
                        ? FavouritesView(
                            repository: widget.repository,
                            onBack: () => setState(() => _showFavourites = false),
                          )
                        : _showRawFilter
                        ? NexusModalityView(
                            kind: NexusModalityKind.images,
                            repository: widget.repository,
                          )
                        : _mode == GalleryHubMode.photos
                            ? PhotosTimelineView(
                                repository: widget.repository,
                                rootIds: scopedRootIds,
                                folderRelPath: _activeFolder?.relPath,
                                includeVideos: _activeFolder != null,
                                selectionController: _selection,
                                reloadToken: _reloadToken,
                                onItemsLoaded: (items) {
                                  _itemsById
                                    ..clear()
                                    ..addEntries(
                                      items.map((e) => MapEntry(e.fileId, e)),
                                    );
                                },
                              )
                            : FoldersView(
                                repository: widget.repository,
                                mediaOnly: true,
                                showOverflowMenu: false,
                                newFolderRequestCount: _newFolderRequestCount,
                                onOpenFolder: (folder) {
                                  setState(() {
                                    _activeFolder = folder;
                                    _mode = GalleryHubMode.photos;
                                  });
                                },
                                onOpenFavourites: () =>
                                    _handleOverflowAction('favourites'),
                                onOpenBin: () => _handleOverflowAction('bin'),
                                onOpenSettings: widget.onOpenSettings,
                              ),
                  ),
                  // Compact (<600px) dual-view bottom bar matching reference design.
                  if (isCompact && !_showRawFilter)
                    Container(
                      key: const ValueKey('gallery-compact-bottom-bar'),
                      decoration: BoxDecoration(
                        color: surfaces.surface,
                        border: Border(top: BorderSide(color: surfaces.hairline)),
                      ),
                      child: SafeArea(
                        top: false,
                        child: Row(
                          children: [
                            Expanded(
                              child: _CompactGalleryTab(
                                key: const ValueKey('gallery-tab-photos'),
                                label: 'Photos',
                                icon: Icons.photo_outlined,
                                selectedIcon: Icons.photo_rounded,
                                selected: _mode == GalleryHubMode.photos,
                                accentColor: surfaces.accentPrimary,
                                inactiveColor: scheme.onSurfaceVariant,
                                onTap: () => _selectMode(GalleryHubMode.photos),
                              ),
                            ),
                            Expanded(
                              child: _CompactGalleryTab(
                                key: const ValueKey('gallery-tab-folders'),
                                label: 'Folders',
                                icon: Icons.folder_outlined,
                                selectedIcon: Icons.folder_rounded,
                                selected: _mode == GalleryHubMode.folders,
                                accentColor: surfaces.accentPrimary,
                                inactiveColor: scheme.onSurfaceVariant,
                                onTap: () => _selectMode(GalleryHubMode.folders),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                ],
              );
            },
          ),
        );
      },
    );
  }
}

class _CompactGalleryTab extends StatelessWidget {
  const _CompactGalleryTab({
    super.key,
    required this.label,
    required this.icon,
    required this.selectedIcon,
    required this.selected,
    required this.accentColor,
    required this.inactiveColor,
    required this.onTap,
  });

  final String label;
  final IconData icon;
  final IconData selectedIcon;
  final bool selected;
  final Color accentColor;
  final Color inactiveColor;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final fg = selected ? accentColor : inactiveColor;
    return InkWell(
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 10),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(selected ? selectedIcon : icon, size: 22, color: fg),
            const SizedBox(height: 3),
            Text(
              label,
              style: Theme.of(context).textTheme.labelMedium?.copyWith(
                    color: fg,
                    fontWeight: selected ? FontWeight.w600 : FontWeight.w500,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}
