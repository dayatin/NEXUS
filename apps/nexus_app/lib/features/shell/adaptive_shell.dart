import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/theme/nexus_theme.dart';
import '../../core/theme/theme_controller.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../views/nexus_view_body.dart';
import 'command_palette.dart';

class _OpenCommandPaletteIntent extends Intent {
  const _OpenCommandPaletteIntent();
}

/// Responsive 3-breakpoint shell (`<600 dp`, `600-1024 dp`, `>1024 dp`) hosting all 16 views.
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
  NexusDestination _selected = NexusDestination.home;
  bool _sidebarCollapsed = false;
  late final Future<ContractInfo> _contractFuture;
  final GlobalKey<ScaffoldState> _scaffoldKey = GlobalKey<ScaffoldState>();

  @override
  void initState() {
    super.initState();
    _contractFuture = widget.repository.getContractInfo();
  }

  void _select(NexusDestination dest) {
    if (_selected != dest) {
      setState(() => _selected = dest);
    }
  }

  Future<void> _openMoreSheet() async {
    await showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (ctx) {
        return DraggableScrollableSheet(
          expand: false,
          initialChildSize: 0.72,
          minChildSize: 0.4,
          maxChildSize: 0.92,
          builder: (_, controller) {
            return ListView(
              controller: controller,
              padding: const EdgeInsets.only(bottom: 24),
              children: _buildGroupedTiles(
                onTap: (dest) {
                  Navigator.of(ctx).pop();
                  _select(dest);
                },
              ),
            );
          },
        );
      },
    );
  }

  List<Widget> _buildGroupedTiles({required ValueChanged<NexusDestination> onTap}) {
    final widgets = <Widget>[];
    final scheme = Theme.of(context).colorScheme;
    for (final group in NexusNavGroup.values) {
      widgets.add(
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 14, 16, 4),
          child: Text(
            group.label.toUpperCase(),
            style: Theme.of(context).textTheme.labelSmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                  letterSpacing: 0.9,
                  fontWeight: FontWeight.w700,
                ),
          ),
        ),
      );
      for (final dest in NexusDestination.values.where((d) => d.group == group)) {
        final active = dest == _selected;
        widgets.add(
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 1),
            child: ListTile(
              dense: true,
              selected: active,
              selectedTileColor: scheme.secondaryContainer,
              selectedColor: scheme.onSecondaryContainer,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
              ),
              leading: Icon(active ? dest.selectedIcon : dest.icon),
              title: Text(dest.label, overflow: TextOverflow.ellipsis),
              onTap: () => onTap(dest),
            ),
          ),
        );
      }
    }
    return widgets;
  }

  void _openPalette() {
    showNexusCommandPalette(
      context: context,
      onNavigate: _select,
      themeController: widget.themeController,
    );
  }

  @override
  Widget build(BuildContext context) {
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
        final isMedium = width >= NexusTokens.compactMax && width <= NexusTokens.mediumMax;
        final isExpanded = width > NexusTokens.mediumMax;

        final body = FutureBuilder<ContractInfo>(
          future: _contractFuture,
          builder: (context, snapshot) {
            return NexusViewBody(
              destination: _selected,
              repository: widget.repository,
              contractInfo: snapshot.data,
              contractError: snapshot.error,
              isEngineLinked: widget.repository.isEngineLinked,
              themeController: widget.themeController,
              onNavigate: _select,
            );
          },
        );

        return Scaffold(
          key: _scaffoldKey,
          appBar: AppBar(
            title: Text(_selected.label),
            leading: isMedium
                ? IconButton(
                    tooltip: 'All views',
                    icon: const Icon(Icons.menu),
                    onPressed: () => _scaffoldKey.currentState?.openDrawer(),
                  )
                : isExpanded
                    ? IconButton(
                        tooltip: _sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar',
                        icon: Icon(_sidebarCollapsed ? Icons.menu_open : Icons.menu),
                        onPressed: () => setState(() => _sidebarCollapsed = !_sidebarCollapsed),
                      )
                    : null,
            actions: [
              IconButton(
                tooltip: 'Quick jump (Ctrl/Cmd+K)',
                icon: const Icon(Icons.search),
                onPressed: _openPalette,
              ),
              _EngineStatusChip(
                isLinked: widget.repository.isEngineLinked,
                compact: isCompact,
              ),
              ValueListenableBuilder<ThemeMode>(
                valueListenable: widget.themeController,
                builder: (context, mode, _) {
                  final icon = switch (mode) {
                    ThemeMode.system => Icons.brightness_auto_outlined,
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
          drawer: isMedium
              ? Drawer(
                  child: SafeArea(
                    child: ListView(
                      padding: const EdgeInsets.only(bottom: 24),
                      children: [
                        const Padding(
                          padding: EdgeInsets.fromLTRB(16, 16, 16, 4),
                          child: Text(
                            'NEXUS',
                            style: TextStyle(fontSize: 20, fontWeight: FontWeight.w800),
                          ),
                        ),
                        ..._buildGroupedTiles(
                          onTap: (dest) {
                            Navigator.of(context).pop();
                            _select(dest);
                          },
                        ),
                      ],
                    ),
                  ),
                )
              : null,
          body: Row(
            children: [
              if (isExpanded && !_sidebarCollapsed)
                SizedBox(
                  width: NexusTokens.sidebarWidth,
                  child: Material(
                    color: Theme.of(context).colorScheme.surfaceContainerLowest,
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Padding(
                          padding: EdgeInsets.fromLTRB(16, 12, 16, 4),
                          child: Text(
                            'NEXUS',
                            style: TextStyle(
                              fontSize: 18,
                              fontWeight: FontWeight.w800,
                              letterSpacing: 1.2,
                            ),
                          ),
                        ),
                        Expanded(
                          child: ListView(
                            padding: const EdgeInsets.only(bottom: 24),
                            children: _buildGroupedTiles(onTap: _select),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              if (isMedium || (isExpanded && _sidebarCollapsed))
                NavigationRail(
                  selectedIndex: compactPinnedDestinations.contains(_selected)
                      ? compactPinnedDestinations.indexOf(_selected)
                      : 3,
                  onDestinationSelected: (idx) {
                    if (idx < compactPinnedDestinations.length) {
                      _select(compactPinnedDestinations[idx]);
                    } else if (isMedium) {
                      _scaffoldKey.currentState?.openDrawer();
                    } else {
                      setState(() => _sidebarCollapsed = false);
                    }
                  },
                  labelType: NavigationRailLabelType.all,
                  destinations: [
                    for (final d in compactPinnedDestinations)
                      NavigationRailDestination(
                        icon: Icon(d.icon),
                        selectedIcon: Icon(d.selectedIcon),
                        label: Text(d.label),
                      ),
                    const NavigationRailDestination(
                      icon: Icon(Icons.apps_outlined),
                      selectedIcon: Icon(Icons.apps),
                      label: Text('More'),
                    ),
                  ],
                ),
              if (!isCompact) const VerticalDivider(width: 1),
              Expanded(child: body),
            ],
          ),
          bottomNavigationBar: isCompact
              ? NavigationBar(
                  selectedIndex: compactPinnedDestinations.contains(_selected)
                      ? compactPinnedDestinations.indexOf(_selected)
                      : 3,
                  onDestinationSelected: (idx) {
                    if (idx < compactPinnedDestinations.length) {
                      _select(compactPinnedDestinations[idx]);
                    } else {
                      _openMoreSheet();
                    }
                  },
                  destinations: [
                    for (final d in compactPinnedDestinations)
                      NavigationDestination(
                        icon: Icon(d.icon),
                        selectedIcon: Icon(d.selectedIcon),
                        label: d.label,
                      ),
                    const NavigationDestination(
                      icon: Icon(Icons.apps_outlined),
                      selectedIcon: Icon(Icons.apps),
                      label: 'More',
                    ),
                  ],
                )
              : null,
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
        semanticLabel: isLinked ? 'Rust engine linked' : 'Rust engine unlinked scaffold',
      ),
    );
  }
}
