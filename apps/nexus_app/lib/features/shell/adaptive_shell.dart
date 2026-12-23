import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/platform/platform_profile.dart';
import '../../core/theme/nexus_theme.dart';
import '../../core/theme/theme_controller.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../../shared/widgets/local_ai_status_button.dart';
import '../views/nexus_view_body.dart';
import 'command_palette.dart';

class _OpenCommandPaletteIntent extends Intent {
  const _OpenCommandPaletteIntent();
}

/// Responsive 3-breakpoint shell (`<600 dp`, `600-1024 dp`, `>1024 dp`)
/// consolidated into 6 primary spaces with top sub-tabs (`Subphase 1.1.3`).
class AdaptiveShell extends StatefulWidget {
  const AdaptiveShell({
    super.key,
    required this.repository,
    required this.themeController,
  });

  final NexusEngineRepository repository;
  final ThemeController themeController;

  @override
  State<AdaptiveShell> createState() => _AdaptiveShellState();
}

class _AdaptiveShellState extends State<AdaptiveShell> {
  NexusDestination _selected = NexusDestination.images;
  String? _activeTabId = 'images';
  bool _pinSidebar = false;
  String? _selectedAiModel;
  late final Future<ContractInfo> _contractFuture;
  final GlobalKey<ScaffoldState> _scaffoldKey = GlobalKey<ScaffoldState>();

  @override
  void initState() {
    super.initState();
    _contractFuture = widget.repository.getContractInfo();
  }

  NexusSpace get _activeSpace => _selected.space;

  void _selectDestination(NexusDestination dest, {String? tabId}) {
    setState(() {
      _selected = dest;
      if (tabId != null) {
        _activeTabId = tabId;
      } else {
        final match = dest.space.tabs
            .where((t) => !t.isPending && t.destination == dest)
            .firstOrNull;
        _activeTabId = match?.id;
      }
    });
  }

  void _selectSpace(NexusSpace space) {
    final firstTab = space.tabs.firstOrNull;
    _selectDestination(space.defaultDestination, tabId: firstTab?.id);
  }

  void _selectTab(NexusSpaceTab tab) {
    setState(() {
      _activeTabId = tab.id;
      if (!tab.isPending) {
        _selected = tab.destination;
      }
    });
  }

  Future<void> _openMoreSheet() async {
    await showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (ctx) {
        return SafeArea(
          child: ListView(
            shrinkWrap: true,
            padding: const EdgeInsets.fromLTRB(8, 0, 8, 24),
            children: [
              const Padding(
                padding: EdgeInsets.fromLTRB(12, 4, 12, 8),
                child: Text(
                  'Workspaces',
                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
                ),
              ),
              ..._buildSpaceTiles(
                onTap: (space) {
                  Navigator.of(ctx).pop();
                  _selectSpace(space);
                },
              ),
            ],
          ),
        );
      },
    );
  }

  List<Widget> _buildSpaceTiles({
    required ValueChanged<NexusSpace> onTap,
    List<NexusSpace> spaces = NexusSpace.values,
    bool isMobile = false,
  }) {
    final scheme = Theme.of(context).colorScheme;
    final surfaces = NexusSurfaceColors.of(context);
    return [
      for (final space in spaces)
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 2),
          child: ListTile(
            dense: true,
            selected: space == _activeSpace,
            selectedTileColor: surfaces.elevated,
            selectedColor: surfaces.accentPrimary,
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
              side: space == _activeSpace
                  ? BorderSide(
                      color: surfaces.accentPrimary.withValues(alpha: 0.35),
                    )
                  : BorderSide.none,
            ),
            leading: Icon(
              space == _activeSpace ? space.selectedIcon : space.icon,
              color: space == _activeSpace
                  ? surfaces.accentPrimary
                  : scheme.onSurfaceVariant,
            ),
            title: Text(
              isMobile && space == NexusSpace.library ? 'Files' : space.label,
              style: TextStyle(
                fontWeight:
                    space == _activeSpace ? FontWeight.w600 : FontWeight.w500,
              ),
              overflow: TextOverflow.ellipsis,
            ),
            onTap: () => onTap(space),
          ),
        ),
    ];
  }

  void _openPalette() {
    showNexusCommandPalette(
      context: context,
      onNavigate: (dest) => _selectDestination(dest),
      themeController: widget.themeController,
      repository: widget.repository,
    );
  }

  NexusSpaceTab? get _resolvedTab {
    final tabs = _activeSpace.tabs;
    if (tabs.isEmpty) return null;
    if (_activeTabId != null) {
      final exact = tabs.where((t) => t.id == _activeTabId).firstOrNull;
      if (exact != null) return exact;
    }
    if (_selected == NexusDestination.search &&
        _activeSpace == NexusSpace.library) {
      return null;
    }
    return tabs.where((t) => !t.isPending && t.destination == _selected).firstOrNull ??
        tabs.first;
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final activeTab = _resolvedTab;
    final appBarTitle = _selected == NexusDestination.search
        ? 'Search'
        : _activeSpace.label;

    return Shortcuts(
      shortcuts: const <ShortcutActivator, Intent>{
        SingleActivator(LogicalKeyboardKey.keyK, control: true):
            _OpenCommandPaletteIntent(),
        SingleActivator(LogicalKeyboardKey.keyK, meta: true):
            _OpenCommandPaletteIntent(),
      },
      child: Actions(
        actions: <Type, Action<Intent>>{
          _OpenCommandPaletteIntent: CallbackAction<_OpenCommandPaletteIntent>(
            onInvoke: (_) {
              _openPalette();
              return null;
            },
          ),
        },
        child: Focus(
          autofocus: true,
          child: LayoutBuilder(
            builder: (context, constraints) {
              final width = constraints.maxWidth;
              final isCompact = width < NexusTokens.compactMax;
              final isExpanded = width > NexusTokens.mediumMax;
              final profile = PlatformCapabilityProfile.current();
              final collapseAdvanced = profile.isMobile || isCompact;

              final isGalleryFullscreen =
                  _selected == NexusDestination.images && !_pinSidebar;

              final body = FutureBuilder<ContractInfo>(
                future: _contractFuture,
                builder: (context, snapshot) {
                  return NexusViewBody(
                    destination: _selected,
                    activeTab: activeTab,
                    hideSpaceTabs: isGalleryFullscreen,
                    onOpenDrawer: () =>
                        _scaffoldKey.currentState?.openDrawer(),
                    onSelectTab: _selectTab,
                    onOpenSpotlight: _openPalette,
                    selectedAiModel: _selectedAiModel,
                    onOpenSpaceTab: (space, tabId) {
                      final tab = space.tabs
                          .where((t) => t.id == tabId)
                          .firstOrNull;
                      _selectDestination(
                        tab?.destination ?? space.defaultDestination,
                        tabId: tabId,
                      );
                    },
                    repository: widget.repository,
                    contractInfo: snapshot.data,
                    contractError: snapshot.error,
                    isEngineLinked: widget.repository.isEngineLinked,
                    themeController: widget.themeController,
                    onNavigate: (dest) => _selectDestination(dest),
                  );
                },
              );

              return PopScope(
                canPop: _selected == NexusDestination.images,
                onPopInvokedWithResult: (didPop, _) {
                  if (!didPop && _selected != NexusDestination.images) {
                    _selectDestination(
                      NexusDestination.images,
                      tabId: 'images',
                    );
                  }
                },
                child: Scaffold(
                key: _scaffoldKey,
                appBar: isGalleryFullscreen
                    ? null
                    : AppBar(
                        title: Text(
                          profile.isMobile && _activeSpace == NexusSpace.library
                              ? 'Files'
                              : isCompact &&
                                      _activeSpace == NexusSpace.storageStudio
                                  ? 'Storage'
                                  : appBarTitle,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                        bottom: PreferredSize(
                          preferredSize: const Size.fromHeight(1),
                          child: Divider(height: 1, color: surfaces.hairline),
                        ),
                        leading: IconButton(
                          key: const ValueKey('shell-drawer-btn'),
                          tooltip: 'All spaces & tools',
                          icon: const Icon(Icons.menu),
                          onPressed: () =>
                              _scaffoldKey.currentState?.openDrawer(),
                        ),
                        actions: [
                          IconButton(
                            key: const ValueKey('shell-gallery-btn'),
                            tooltip: 'Gallery (Photos & Folders)',
                            icon: const Icon(Icons.photo_library_outlined),
                            onPressed: () => _selectDestination(
                              NexusDestination.images,
                              tabId: 'images',
                            ),
                          ),
                          IconButton(
                            tooltip: 'Quick jump (Ctrl/Cmd+K)',
                            icon: const Icon(Icons.search),
                            onPressed: _openPalette,
                          ),
                          _EngineStatusChip(
                            isLinked: widget.repository.isEngineLinked,
                            compact: isCompact,
                          ),
                          if (profile.supportsLocalOllama)
                            LocalAiStatusButton(
                              repository: widget.repository,
                              selectedModel: _selectedAiModel,
                              compact: isCompact,
                              onModelChanged: (m) =>
                                  setState(() => _selectedAiModel = m),
                            ),
                          ValueListenableBuilder<ThemeMode>(
                            valueListenable: widget.themeController,
                            builder: (context, mode, _) {
                              final icon = switch (mode) {
                                ThemeMode.system =>
                                  Icons.brightness_auto_outlined,
                                ThemeMode.light => Icons.light_mode_outlined,
                                ThemeMode.dark => Icons.dark_mode_outlined,
                              };
                              return IconButton(
                                tooltip: 'Theme: ${mode.name} (tap to cycle)',
                                icon: Icon(icon),
                                onPressed: widget.themeController.cycle,
                              );
                            },
                          ),
                          const SizedBox(width: 8),
                        ],
                      ),
                drawer: Drawer(
                  backgroundColor: surfaces.surface,
                  child: SafeArea(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Padding(
                          padding: const EdgeInsets.fromLTRB(20, 18, 12, 10),
                          child: Row(
                            children: [
                              const Expanded(
                                child: Text(
                                  'NEXUS',
                                  style: TextStyle(
                                    fontSize: 20,
                                    fontWeight: FontWeight.w800,
                                    letterSpacing: 1.4,
                                  ),
                                ),
                              ),
                              IconButton(
                                tooltip: 'Quick jump (Ctrl/Cmd+K)',
                                icon: const Icon(Icons.search, size: 20),
                                onPressed: () {
                                  Navigator.of(context).pop();
                                  _openPalette();
                                },
                              ),
                            ],
                          ),
                        ),
                        Expanded(
                          child: ListView(
                            padding: const EdgeInsets.only(bottom: 12),
                            children: [
                              ..._buildSpaceTiles(
                                isMobile: profile.isMobile,
                                spaces: collapseAdvanced
                                    ? const [
                                        NexusSpace.home,
                                        NexusSpace.library,
                                        NexusSpace.storageStudio,
                                        NexusSpace.settings,
                                      ]
                                    : NexusSpace.values,
                                onTap: (space) {
                                  Navigator.of(context).pop();
                                  _selectSpace(space);
                                },
                              ),
                              const Divider(height: 20),
                              ListTile(
                                dense: true,
                                leading: const Icon(
                                  Icons.photo_library_outlined,
                                  size: 20,
                                ),
                                title: const Text('Gallery (Photos & Folders)'),
                                onTap: () {
                                  Navigator.of(context).pop();
                                  _selectDestination(
                                    NexusDestination.images,
                                    tabId: 'images',
                                  );
                                },
                              ),
                              if (collapseAdvanced)
                                Theme(
                                  data: Theme.of(context).copyWith(
                                    dividerColor: Colors.transparent,
                                  ),
                                  child: ExpansionTile(
                                    key: const ValueKey(
                                      'drawer-advanced-section',
                                    ),
                                    tilePadding: const EdgeInsets.symmetric(
                                      horizontal: 16,
                                    ),
                                    leading: const Icon(
                                      Icons.tune_rounded,
                                      size: 20,
                                    ),
                                    title: const Text(
                                      'Advanced',
                                      style: TextStyle(
                                        fontSize: 14,
                                        fontWeight: FontWeight.w500,
                                      ),
                                    ),
                                    children: [
                                      ListTile(
                                        key: const ValueKey(
                                          'drawer-advanced-knowledge-graph',
                                        ),
                                        dense: true,
                                        contentPadding: const EdgeInsets.only(
                                          left: 36,
                                          right: 16,
                                        ),
                                        leading: const Icon(
                                          Icons.hub_outlined,
                                          size: 18,
                                        ),
                                        title: const Text('Knowledge Graph'),
                                        onTap: () {
                                          Navigator.of(context).pop();
                                          _selectDestination(
                                            NexusDestination.knowledgeGraph,
                                            tabId: 'knowledge-graph',
                                          );
                                        },
                                      ),
                                      ListTile(
                                        key: const ValueKey(
                                          'drawer-advanced-workflows',
                                        ),
                                        dense: true,
                                        contentPadding: const EdgeInsets.only(
                                          left: 36,
                                          right: 16,
                                        ),
                                        leading: const Icon(
                                          Icons.account_tree_outlined,
                                          size: 18,
                                        ),
                                        title: const Text('Workflows'),
                                        onTap: () {
                                          Navigator.of(context).pop();
                                          _selectDestination(
                                            NexusDestination.workflows,
                                            tabId: 'workflows',
                                          );
                                        },
                                      ),
                                      if (profile.supportsLocalOllama)
                                        ListTile(
                                          dense: true,
                                          contentPadding: const EdgeInsets.only(
                                            left: 36,
                                            right: 16,
                                          ),
                                          leading: const Icon(
                                            Icons.auto_awesome_outlined,
                                            size: 18,
                                          ),
                                          title: const Text('Intelligence'),
                                          onTap: () {
                                            Navigator.of(context).pop();
                                            _selectSpace(
                                              NexusSpace.intelligence,
                                            );
                                          },
                                        ),
                                    ],
                                  ),
                                ),
                              if (isExpanded)
                                SwitchListTile(
                                  key: const ValueKey('pin-sidebar-switch'),
                                  dense: true,
                                  secondary: const Icon(
                                    Icons.push_pin_outlined,
                                    size: 18,
                                  ),
                                  title: const Text('Pin sidebar on desktop'),
                                  value: _pinSidebar,
                                  onChanged: (v) {
                                    Navigator.of(context).pop();
                                    setState(() => _pinSidebar = v);
                                  },
                                ),
                            ],
                          ),
                        ),
                        Padding(
                          padding: const EdgeInsets.fromLTRB(12, 4, 12, 12),
                          child: Row(
                            children: [
                              Expanded(
                                child: _EngineStatusChip(
                                  isLinked: widget.repository.isEngineLinked,
                                  compact: false,
                                ),
                              ),
                              if (profile.supportsLocalOllama)
                                LocalAiStatusButton(
                                  repository: widget.repository,
                                  selectedModel: _selectedAiModel,
                                  compact: true,
                                  onModelChanged: (m) =>
                                      setState(() => _selectedAiModel = m),
                                ),
                              ValueListenableBuilder<ThemeMode>(
                                valueListenable: widget.themeController,
                                builder: (context, mode, _) {
                                  final icon = switch (mode) {
                                    ThemeMode.system =>
                                      Icons.brightness_auto_outlined,
                                    ThemeMode.light => Icons.light_mode_outlined,
                                    ThemeMode.dark => Icons.dark_mode_outlined,
                                  };
                                  return IconButton(
                                    tooltip: 'Theme: ${mode.name}',
                                    icon: Icon(icon, size: 20),
                                    onPressed: widget.themeController.cycle,
                                  );
                                },
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
                body: isGalleryFullscreen
                    ? SafeArea(child: body)
                    : Row(
                        children: [
                          if (isExpanded && _pinSidebar) ...[
                            SizedBox(
                              width: NexusTokens.sidebarWidth,
                              child: Material(
                                color: surfaces.canvas,
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    const Padding(
                                      padding:
                                          EdgeInsets.fromLTRB(20, 16, 16, 12),
                                      child: Text(
                                        'NEXUS',
                                        style: TextStyle(
                                          fontSize: 18,
                                          fontWeight: FontWeight.w800,
                                          letterSpacing: 1.4,
                                        ),
                                      ),
                                    ),
                                    Expanded(
                                      child: ListView(
                                        padding:
                                            const EdgeInsets.only(bottom: 24),
                                        children: _buildSpaceTiles(
                                          onTap: _selectSpace,
                                        ),
                                      ),
                                    ),
                                  ],
                                ),
                              ),
                            ),
                            VerticalDivider(width: 1, color: surfaces.hairline),
                          ],
                          Expanded(child: body),
                        ],
                      ),
                bottomNavigationBar: (isCompact && !isGalleryFullscreen)
                    ? NavigationBar(
                        backgroundColor: surfaces.surface,
                        selectedIndex:
                            compactPinnedSpaces.contains(_activeSpace)
                                ? compactPinnedSpaces.indexOf(_activeSpace)
                                : 3,
                        onDestinationSelected: (idx) {
                          if (idx < compactPinnedSpaces.length) {
                            _selectSpace(compactPinnedSpaces[idx]);
                          } else {
                            _openMoreSheet();
                          }
                        },
                        destinations: [
                          for (final s in compactPinnedSpaces)
                            NavigationDestination(
                              icon: Icon(s.icon),
                              selectedIcon: Icon(s.selectedIcon),
                              label: s == NexusSpace.storageStudio
                                  ? 'Storage'
                                  : (profile.isMobile && s == NexusSpace.library
                                      ? 'Files'
                                      : s.label),
                            ),
                          const NavigationDestination(
                            icon: Icon(Icons.apps_outlined),
                            selectedIcon: Icon(Icons.apps),
                            label: 'More',
                          ),
                        ],
                      )
                    : null,
              ),
              );
            },
          ),
        ),
      ),
    );
  }
}

class _EngineStatusChip extends StatelessWidget {
  const _EngineStatusChip({
    required this.isLinked,
    required this.compact,
  });

  final bool isLinked;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final color = isLinked ? semantic.success : semantic.unlinked;
    if (compact) {
      return IconButton(
        tooltip: isLinked ? 'Engine Linked' : 'Unlinked Scaffold',
        icon: Icon(
          isLinked ? Icons.verified_outlined : Icons.link_off,
          color: color,
        ),
        onPressed: null,
      );
    }
    return Padding(
      padding: const EdgeInsets.only(right: 4),
      child: NexusStatusPill(
        icon: isLinked ? Icons.verified_outlined : Icons.link_off,
        label: isLinked ? 'Engine Linked' : 'Unlinked Scaffold',
        color: color,
        semanticLabel:
            isLinked ? 'Rust engine linked' : 'Rust engine unlinked scaffold',
      ),
    );
  }
}
