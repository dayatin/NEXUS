import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/platform/platform_profile.dart';
import '../../core/theme/nexus_theme.dart';
import '../../core/theme/theme_controller.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import 'automation_views.dart';
import 'collections_view.dart';
import 'connected_views.dart';
import 'modality_views.dart';

/// Honest view renderer for all 16 required NEXUS views.
///
/// Zero fake files, fabricated analytics, or mocked AI responses are rendered.
class NexusViewBody extends StatefulWidget {
  const NexusViewBody({
    super.key,
    required this.destination,
    required this.repository,
    required this.contractInfo,
    required this.contractError,
    required this.isEngineLinked,
    required this.themeController,
    required this.onNavigate,
  });

  final NexusDestination destination;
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
  bool _showOnboarding = true;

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
    return switch (destination) {
      NexusDestination.home => _buildHome(context),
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
      NexusDestination.images => NexusModalityView(
          kind: NexusModalityKind.images,
          repository: repository,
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
      NexusDestination.aiWorkspace =>
        NexusAiWorkspaceView(repository: repository),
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
      NexusDestination.storageIntelligence =>
        NexusStorageView(repository: repository),
      NexusDestination.sync => NexusSyncView(repository: repository),
      NexusDestination.settings => _buildSettings(context),
    };
  }

  Widget _buildHome(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceLg),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'NEXUS — Universal File Intelligence',
                  style: Theme.of(context).textTheme.headlineSmall,
                ),
                const SizedBox(height: NexusTokens.spaceSm),
                Text(
                  'Original file locations preserved • Offline-first core • Zero unauthorized uploads',
                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                        color: scheme.onSurfaceVariant,
                      ),
                ),
                const SizedBox(height: NexusTokens.spaceMd),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    NexusStatusPill(
                      icon: Icons.shield_outlined,
                      label: 'Offline Core',
                      color: semantic.privacy,
                    ),
                    NexusStatusPill(
                      icon: isEngineLinked ? Icons.verified_outlined : Icons.info_outline,
                      label: isEngineLinked ? 'Engine Active' : 'Engine Unlinked',
                      color: isEngineLinked ? semantic.success : semantic.unlinked,
                    ),
                    if (contractInfo != null)
                      NexusStatusPill(
                        icon: Icons.layers_outlined,
                        label: '${contractInfo!.moduleCount} Registered Modules',
                        color: scheme.primary,
                      ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        if (_showOnboarding) ...[
          _onboardingCard(context),
          const SizedBox(height: NexusTokens.spaceMd),
        ],
        _contractCard(context),
        const SizedBox(height: NexusTokens.spaceLg),
        Text(
          'Explore All 16 Views',
          style: Theme.of(context).textTheme.titleMedium,
        ),
        const SizedBox(height: NexusTokens.spaceSm),
        Wrap(
          spacing: 12,
          runSpacing: 12,
          children: [
            for (final dest in NexusDestination.values.where((d) => d != NexusDestination.home))
              SizedBox(
                width: 220,
                child: Card(
                  clipBehavior: Clip.antiAlias,
                  child: InkWell(
                    onTap: () => onNavigate(dest),
                    child: Padding(
                      padding: const EdgeInsets.all(14),
                      child: Row(
                        children: [
                          Icon(dest.icon, color: scheme.primary),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  dest.label,
                                  style: const TextStyle(fontWeight: FontWeight.w600),
                                  overflow: TextOverflow.ellipsis,
                                ),
                                Text(
                                  dest.targetPhase,
                                  style: Theme.of(context).textTheme.labelSmall?.copyWith(
                                        color: scheme.onSurfaceVariant,
                                      ),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
          ],
        ),
      ],
    );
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
                subtitle: Text('Default OFF — explicit consent_grants required (P5.1).'),
              ),
              Divider(height: 1),
              ListTile(
                leading: Icon(Icons.sync_disabled_outlined),
                title: Text('Self-Hosted E2E Sync'),
                subtitle: Text('Not configured — optional client-side encrypted sync (P7.2).'),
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
        _contractCard(context),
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

  Widget _contractCard(BuildContext context) {
    if (contractError != null) {
      return Card(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Text('Contract load error: $contractError'),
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
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Engine Contract Handshake', style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 10),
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
