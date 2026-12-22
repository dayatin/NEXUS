import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/theme/nexus_theme.dart';
import '../../core/theme/theme_controller.dart';

/// Honest view renderer for all 16 required NEXUS views.
///
/// Zero fake files, fabricated analytics, or mocked AI responses are rendered.
class NexusViewBody extends StatelessWidget {
  const NexusViewBody({
    super.key,
    required this.destination,
    required this.contractInfo,
    required this.contractError,
    required this.isEngineLinked,
    required this.themeController,
    required this.onNavigate,
  });

  final NexusDestination destination;
  final ContractInfo? contractInfo;
  final Object? contractError;
  final bool isEngineLinked;
  final ThemeController themeController;
  final ValueChanged<NexusDestination> onNavigate;

  @override
  Widget build(BuildContext context) {
    return switch (destination) {
      NexusDestination.home => _buildHome(context),
      NexusDestination.settings => _buildSettings(context),
      _ => _buildPlannedView(context, destination),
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
                    _pill(Icons.shield_outlined, 'Offline Core', semantic.privacy),
                    _pill(
                      isEngineLinked ? Icons.verified_outlined : Icons.info_outline,
                      isEngineLinked ? 'Engine Active' : 'Stage 2 P2.1/S1 UI Shell',
                      isEngineLinked ? semantic.success : semantic.unlinked,
                    ),
                    if (contractInfo != null)
                      _pill(
                        Icons.layers_outlined,
                        '${contractInfo!.moduleCount} Registered Modules',
                        scheme.primary,
                      ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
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
                    return SegmentedButton<ThemeMode>(
                      segments: const [
                        ButtonSegment(
                          value: ThemeMode.system,
                          icon: Icon(Icons.brightness_auto_outlined),
                          label: Text('System'),
                        ),
                        ButtonSegment(
                          value: ThemeMode.light,
                          icon: Icon(Icons.light_mode_outlined),
                          label: Text('Light'),
                        ),
                        ButtonSegment(
                          value: ThemeMode.dark,
                          icon: Icon(Icons.dark_mode_outlined),
                          label: Text('Dark'),
                        ),
                      ],
                      selected: {mode},
                      onSelectionChanged: (sel) => themeController.setMode(sel.first),
                    );
                  },
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        Card(
          child: Column(
            children: const [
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
        _contractCard(context),
      ],
    );
  }

  Widget _buildPlannedView(BuildContext context, NexusDestination dest) {
    final scheme = Theme.of(context).colorScheme;
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    return Center(
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 560),
          child: Card(
            child: Padding(
              padding: const EdgeInsets.all(NexusTokens.spaceLg),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Icon(dest.selectedIcon, size: 32, color: scheme.primary),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Text(
                          dest.label,
                          style: Theme.of(context).textTheme.headlineSmall,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 12),
                  Text(dest.summary, style: Theme.of(context).textTheme.bodyLarge),
                  const SizedBox(height: 16),
                  Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      _pill(Icons.schedule_outlined, 'Scheduled: ${dest.targetPhase}', semantic.unlinked),
                      _pill(Icons.block_outlined, 'No mock data shown', semantic.offline),
                    ],
                  ),
                  const SizedBox(height: 16),
                  Text(
                    'Honest baseline: this module is not yet connected to the Rust engine. '
                    'No placeholder files, search results, or AI answers are fabricated here.',
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                  ),
                ],
              ),
            ),
          ),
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
  }

  Widget _pill(IconData icon, String label, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: color.withValues(alpha: 0.35)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 15, color: color),
          const SizedBox(width: 6),
          Flexible(
            child: Text(
              label,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 12, color: color, fontWeight: FontWeight.w600),
            ),
          ),
        ],
      ),
    );
  }
}
