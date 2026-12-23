import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/platform/platform_profile.dart';
import '../../core/theme/nexus_theme.dart';
import '../../core/theme/theme_controller.dart';
import '../../shared/widgets/hidden_folders_settings_card.dart';
import '../../shared/widgets/locked_folders_settings_card.dart';
import '../../shared/widgets/local_mcp_settings_card.dart';
import '../../shared/widgets/on_device_ai_settings_card.dart';
import '../../shared/widgets/model_packs_settings_card.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../onboarding/onboarding_wizard_sheet.dart';
import 'automation_views.dart';
import 'bin_view.dart';
import 'collections_view.dart';
import 'connected_views.dart';
import 'drives_view.dart';
import 'duplicate_studio_view.dart';
import 'gallery_hub_view.dart';
import 'modality_views.dart';
import 'size_explorer_view.dart';
import 'smart_lenses_view.dart';

/// View renderer hosting the 6 consolidated spaces and all 16 canonical views.
///
/// Zero fake files, fabricated analytics, or mocked AI responses are rendered.
class NexusViewBody extends StatefulWidget {
  const NexusViewBody({
    super.key,
    required this.destination,
    this.activeTab,
    this.onSelectTab,
    this.onOpenSpotlight,
    this.onOpenSpaceTab,
    this.selectedAiModel,
    this.onOpenDrawer,
    this.hideSpaceTabs = false,
    required this.repository,
    required this.contractInfo,
    required this.contractError,
    required this.isEngineLinked,
    required this.themeController,
    required this.onNavigate,
  });

  final NexusDestination destination;
  final NexusSpaceTab? activeTab;
  final ValueChanged<NexusSpaceTab>? onSelectTab;
  final VoidCallback? onOpenSpotlight;
  final void Function(NexusSpace space, String tabId)? onOpenSpaceTab;
  final String? selectedAiModel;
  final VoidCallback? onOpenDrawer;
  final bool hideSpaceTabs;
  final NexusEngineRepository repository;
  final ContractInfo? contractInfo;
  final Object? contractError;
  final bool isEngineLinked;
  final ThemeController themeController;
  final ValueChanged<NexusDestination> onNavigate;

  @override
  State<NexusViewBody> createState() => _NexusViewBodyState();
}

class _NexusViewBodyState extends State<NexusViewBody> {
  String? _editorRootId;
  String? _editorRelPathHint;
  String? _sizeExplorerRootId;
  String? _sizeExplorerExt;
  String? _pendingAiPrompt;
  bool _showOnboarding = true;
  bool _autoOnboardingChecked = false;
  bool _onDeviceAiEnabled = false;
  int _galleryReloadToken = 0;

  @override
  void initState() {
    super.initState();
    _maybeTriggerAutoOnboarding();
  }

  Future<void> _maybeTriggerAutoOnboarding() async {
    if (_autoOnboardingChecked || !widget.isEngineLinked) return;
    _autoOnboardingChecked = true;
    try {
      final volumes = await widget.repository.listVolumes();
      if (!mounted || volumes.isEmpty) return;
      final roots = await widget.repository.listRoots();
      if (!mounted || roots.isNotEmpty) return;
      WidgetsBinding.instance.addPostFrameCallback((_) async {
        if (!mounted || destination != NexusDestination.home) return;
        final changed = await showOnboardingWizardSheet(
          context,
          repository: widget.repository,
        );
        if (changed && mounted) {
          setState(() => _galleryReloadToken++);
        }
      });
    } catch (_) {
      // Ignore quietly if roots/volumes cannot be queried during startup.
    }
  }

  void _openInEditor(String rootId, String relPath) {
    setState(() {
      _editorRootId = rootId;
      _editorRelPathHint = relPath;
    });
    widget.onNavigate(NexusDestination.editors);
  }

  NexusDestination get destination => widget.destination;
  NexusEngineRepository get repository => widget.repository;
  ContractInfo? get contractInfo => widget.contractInfo;
  Object? get contractError => widget.contractError;
  bool get isEngineLinked => widget.isEngineLinked;
  ThemeController get themeController => widget.themeController;
  ValueChanged<NexusDestination> get onNavigate => widget.onNavigate;

  @override
  Widget build(BuildContext context) {
    final isMobile = PlatformCapabilityProfile.current().isMobile;
    final rawTabs = destination.space.tabs;
    final spaceTabs = (isMobile && destination.space == NexusSpace.library)
        ? rawTabs
            .where((t) => t.id != 'images' && t.id != 'videos')
            .toList(growable: false)
        : rawTabs;
    final activeTab = widget.activeTab;
    final content = (activeTab != null && activeTab.isPending)
        ? _buildPendingTab(context, activeTab)
        : _buildDestinationBody(context);

    if (spaceTabs.isEmpty || widget.onSelectTab == null || widget.hideSpaceTabs) {
      return content;
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _buildSpaceTabBar(context, spaceTabs, activeTab),
        Expanded(child: content),
      ],
    );
  }

  Widget _buildSpaceTabBar(
    BuildContext context,
    List<NexusSpaceTab> tabs,
    NexusSpaceTab? activeTab,
  ) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    return Container(
      key: ValueKey('space-tabs-${destination.space.name}'),
      decoration: BoxDecoration(
        color: surfaces.surface,
        border: Border(bottom: BorderSide(color: surfaces.hairline)),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        child: Row(
          children: [
            for (final tab in tabs) ...[
              ChoiceChip(
                key: ValueKey('tab-${destination.space.name}-${tab.id}'),
                avatar: Icon(
                  tab.icon,
                  size: 16,
                  color: activeTab?.id == tab.id
                      ? surfaces.accentPrimary
                      : scheme.onSurfaceVariant,
                ),
                label: Text(tab.label),
                selected: activeTab?.id == tab.id,
                selectedColor: surfaces.elevated,
                side: BorderSide(
                  color: activeTab?.id == tab.id
                      ? surfaces.accentPrimary.withValues(alpha: 0.55)
                      : surfaces.hairline,
                ),
                onSelected: (_) => widget.onSelectTab!(tab),
              ),
              const SizedBox(width: 8),
            ],
          ],
        ),
      ),
    );
  }

  Widget _buildPendingTab(BuildContext context, NexusSpaceTab tab) {
    final isDrivesTab = tab.id == 'drives';
    return NexusEmptyState(
      kind: NexusStateKind.empty,
      icon: tab.icon,
      title: tab.label,
      description: tab.pendingSummary!,
      badgeLabel: 'Planned',
      actionLabel: isDrivesTab && isEngineLinked
          ? 'Add Drive / Folder'
          : tab.fallbackActionLabel,
      onAction: isDrivesTab && isEngineLinked
          ? () => showOnboardingWizardSheet(context, repository: repository)
          : (tab.fallbackDestination != null
              ? () => onNavigate(tab.fallbackDestination!)
              : null),
    );
  }

  Widget _buildDestinationBody(BuildContext context) {
    return switch (destination) {
      NexusDestination.home => NexusHomeView(
          repository: repository,
          onNavigate: onNavigate,
          onOpenSpotlight: widget.onOpenSpotlight ??
              () => onNavigate(NexusDestination.search),
          onOpenTab: widget.onOpenSpaceTab,
          onAskAi: (prompt) {
            setState(() => _pendingAiPrompt = prompt);
            onNavigate(NexusDestination.aiWorkspace);
          },
          showOnboarding: _showOnboarding,
          onDismissOnboarding: () => setState(() => _showOnboarding = false),
        ),
      NexusDestination.browse => NexusBrowseView(
          repository: repository,
          onOpenInEditor: _openInEditor,
        ),
      NexusDestination.search => NexusSearchView(repository: repository),
      NexusDestination.documents => NexusModalityView(
          kind: NexusModalityKind.documents,
          repository: repository,
          onOpenInEditor: _openInEditor,
        ),
      NexusDestination.images => GalleryHubView(
          repository: repository,
          externalReloadToken: _galleryReloadToken,
          onOpenDrawer: widget.onOpenDrawer,
          onOpenSpotlight: widget.onOpenSpotlight,
          onOpenHome: () => onNavigate(NexusDestination.home),
          onOpenSettings: () => onNavigate(NexusDestination.settings),
          onCompareDuplicates: () => widget.onOpenSpaceTab?.call(
            NexusSpace.storageStudio,
            'duplicates',
          ),
        ),
      NexusDestination.videos => NexusModalityView(
          kind: NexusModalityKind.videos,
          repository: repository,
        ),
      NexusDestination.audio => NexusModalityView(
          kind: NexusModalityKind.audio,
          repository: repository,
        ),
      NexusDestination.collections =>
        NexusCollectionsView(repository: repository),
      NexusDestination.aiWorkspace => widget.activeTab?.id == 'smart-lenses'
          ? SmartLensesView(repository: repository)
          : NexusAiWorkspaceView(
              repository: repository,
              initialPrompt: _pendingAiPrompt,
              selectedModel: widget.selectedAiModel,
            ),
      NexusDestination.knowledgeGraph =>
        NexusKnowledgeGraphView(repository: repository),
      NexusDestination.editors => NexusEditorsView(
          key: ValueKey('editors-${_editorRootId ?? ''}-${_editorRelPathHint ?? ''}'),
          repository: repository,
          initialRootId: _editorRootId,
          initialRelPathHint: _editorRelPathHint,
        ),
      NexusDestination.workflows => NexusWorkflowsView(repository: repository),
      NexusDestination.activity => NexusActivityView(repository: repository),
      NexusDestination.storageIntelligence => switch (widget.activeTab?.id) {
          'duplicates' => DuplicateStudioView(
              repository: repository,
              onOpenBin: () => widget.onOpenSpaceTab?.call(
                NexusSpace.storageStudio,
                'bin',
              ),
            ),
          'size-explorer' => SizeExplorerView(
              repository: repository,
              initialRootId: _sizeExplorerRootId,
              initialExt: _sizeExplorerExt,
              onClearInitialExt: () => setState(() => _sizeExplorerExt = null),
            ),
          'drives' => DrivesView(repository: repository),
          'bin' => BinView(
              repository: repository,
              onBack: () => widget.onOpenSpaceTab?.call(
                NexusSpace.storageStudio,
                'overview',
              ),
            ),
          _ => NexusStorageView(
              repository: repository,
              onOpenDuplicates: () => widget.onOpenSpaceTab?.call(
                NexusSpace.storageStudio,
                'duplicates',
              ),
              onOpenBin: () => widget.onOpenSpaceTab?.call(
                NexusSpace.storageStudio,
                'bin',
              ),
              onDrillDown: ({String? rootId, String? ext}) {
                setState(() {
                  _sizeExplorerRootId = rootId;
                  _sizeExplorerExt = ext;
                });
                widget.onOpenSpaceTab?.call(
                  NexusSpace.storageStudio,
                  'size-explorer',
                );
              },
            ),
        },
      NexusDestination.sync => NexusSyncView(repository: repository),
      NexusDestination.settings => _buildSettings(context),
    };
  }

  Widget _buildSettings(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceLg),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Appearance', style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 12),
                ValueListenableBuilder<ThemeMode>(
                  valueListenable: themeController,
                  builder: (context, mode, _) {
                    return Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: [
                        ChoiceChip(
                          label: const Text('System'),
                          avatar: const Icon(Icons.brightness_auto_outlined, size: 18),
                          selected: mode == ThemeMode.system,
                          onSelected: (_) => themeController.setMode(ThemeMode.system),
                        ),
                        ChoiceChip(
                          label: const Text('Light'),
                          avatar: const Icon(Icons.light_mode_outlined, size: 18),
                          selected: mode == ThemeMode.light,
                          onSelected: (_) => themeController.setMode(ThemeMode.light),
                        ),
                        ChoiceChip(
                          label: const Text('Dark'),
                          avatar: const Icon(Icons.dark_mode_outlined, size: 18),
                          selected: mode == ThemeMode.dark,
                          onSelected: (_) => themeController.setMode(ThemeMode.dark),
                        ),
                      ],
                    );
                  },
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        const Card(
          child: Column(
            children: [
              ListTile(
                leading: Icon(Icons.cloud_off_outlined),
                title: Text('Cloud AI Providers'),
                subtitle: Text('Off by default — explicit permission required before any upload.'),
              ),
              Divider(height: 1),
              ListTile(
                leading: Icon(Icons.sync_disabled_outlined),
                title: Text('Self-Hosted Encrypted Sync'),
                subtitle: Text('Not configured — optional end-to-end encrypted sync.'),
              ),
              Divider(height: 1),
              ListTile(
                leading: Icon(Icons.analytics_outlined),
                title: Text('Telemetry'),
                subtitle: Text('Disabled — zero unauthorized uploads.'),
              ),
            ],
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        _platformCard(context),
        const SizedBox(height: NexusTokens.spaceMd),
        if (_showOnboarding) ...[
          _onboardingCard(context),
          const SizedBox(height: NexusTokens.spaceMd),
        ],
        if (PlatformCapabilityProfile.current().supportsLocalOllama) ...[
          ModelPacksSettingsCard(repository: repository),
          const SizedBox(height: NexusTokens.spaceMd),
        ],
        if (PlatformCapabilityProfile.current().supportsLocalMcp) ...[
          LocalMcpSettingsCard(repository: repository),
          const SizedBox(height: NexusTokens.spaceMd),
        ],
        if (PlatformCapabilityProfile.current().isMobile) ...[
          OnDeviceAiSettingsCard(
            enabled: _onDeviceAiEnabled,
            repository: repository,
            onChanged: (v) => setState(() => _onDeviceAiEnabled = v),
          ),
          const SizedBox(height: NexusTokens.spaceMd),
        ],
        HiddenFoldersSettingsCard(repository: repository),
        const SizedBox(height: NexusTokens.spaceMd),
        LockedFoldersSettingsCard(repository: repository),
        const SizedBox(height: NexusTokens.spaceMd),
        _systemAndLicensingCard(context),
      ],
    );
  }

  Widget _platformCard(BuildContext context) {
    final profile = PlatformCapabilityProfile.current();
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Platform Capabilities (${profile.platform.label})',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 10),
            _kv('Filesystem Access', profile.filesystemAccess.label),
            _kv('Live Watching', profile.liveWatching.label),
            _kv('Background Indexing', profile.backgroundIndexing.label),
            _kv('Local AI', profile.localAi.label),
            _kv('Heavy Video Transcode', profile.heavyVideoTranscode.label),
            _kv('OS Keystore', profile.osKeystore.label),
            _kv(
              'Signing Required',
              profile.signingRequiredForNormalInstall ? 'Yes (OS enforced)' : 'No',
            ),
            const SizedBox(height: 8),
            Text(
              profile.notes,
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: Theme.of(context).colorScheme.onSurfaceVariant,
                  ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _onboardingCard(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Card(
      key: const ValueKey('onboarding-card'),
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(Icons.rocket_launch_outlined, color: scheme.primary),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'Quick Start — Privacy-First Workflow',
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                ),
                TextButton(
                  onPressed: () => setState(() => _showOnboarding = false),
                  child: const Text('Dismiss'),
                ),
              ],
            ),
            const SizedBox(height: 8),
            const Text('1. Register & index a local folder in Browse (originals stay in place).'),
            const Text('2. Search, filter by modality, or inspect files offline with zero uploads.'),
            const Text('3. Optional: enable local/consent-gated AI or self-hosted E2E sync explicitly.'),
            const SizedBox(height: 10),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: [
                if (isEngineLinked)
                  FilledButton.icon(
                    onPressed: () => showOnboardingWizardSheet(
                      context,
                      repository: repository,
                    ),
                    icon: const Icon(Icons.create_new_folder_outlined, size: 18),
                    label: const Text('Add Drive / Folder'),
                  ),
                FilledButton.tonalIcon(
                  onPressed: () => onNavigate(NexusDestination.browse),
                  icon: const Icon(Icons.folder_open_outlined, size: 18),
                  label: const Text('Open Browse'),
                ),
                OutlinedButton.icon(
                  onPressed: () => onNavigate(NexusDestination.settings),
                  icon: const Icon(Icons.tune_outlined, size: 18),
                  label: const Text('Privacy & Settings'),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              'Tip: press Ctrl/Cmd+K anytime to jump across all 16 views.',
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _systemAndLicensingCard(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    if (contractError != null) {
      return Card(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Text('System info load error: $contractError'),
        ),
      );
    }
    if (contractInfo == null) {
      return const Card(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Center(child: CircularProgressIndicator()),
        ),
      );
    }
    final info = contractInfo!;
    return Card(
      key: const ValueKey('settings-system-licensing'),
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('System & Licensing', style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 10),
            _kv('License', 'Apache-2.0 (NFR-LIC-01: zero AGPL/GPL/nonfree codecs)'),
            _kv('Document Engines', 'PDFium visual reader, pure-Rust flate2 Office XML, UTF-8 round-trip'),
            _kv('Media Engines', 'Native OS Media Foundation playback; zero GPL FFmpeg libx264/libx265'),
            _kv('Optional Local CLIs', 'pdftotext, tesseract OCR, whisper.cpp, Ollama (127.0.0.1)'),
            const Divider(height: 20),
            Text(
              'Engine Contract Handshake',
              style: Theme.of(context).textTheme.labelLarge?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
            const SizedBox(height: 8),
            _kv('API Version', 'v${info.apiVersion}'),
            _kv('Engine Version', info.engineVersion),
            _kv('Rust Engine Linked', isEngineLinked ? 'Yes' : 'No (unlinked scaffold)'),
            _kv('Registered Modules', '${info.moduleCount}'),
            _kv('Active Capabilities', info.capabilities.map((c) => c.wireValue).join(', ')),
          ],
        ),
      ),
    );
  }

  Widget _kv(String label, String value) {
    return LayoutBuilder(
      builder: (context, constraints) {
        if (constraints.maxWidth < 420) {
          return Padding(
            padding: const EdgeInsets.symmetric(vertical: 4),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(label, style: const TextStyle(fontWeight: FontWeight.w600)),
                Text(value),
              ],
            ),
          );
        }
        return Padding(
          padding: const EdgeInsets.symmetric(vertical: 3),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              SizedBox(
                width: 170,
                child: Text(label, style: const TextStyle(fontWeight: FontWeight.w600)),
              ),
              Expanded(child: Text(value)),
            ],
          ),
        );
      },
    );
  }
}
