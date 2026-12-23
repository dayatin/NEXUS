import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import 'nexus_glass_card.dart';
import 'nexus_status_pill.dart';

/// Top-bar Local AI Status button & honest Ollama health popover (`Subphase 5.1.3`).
///
/// Probes `127.0.0.1:11434` lazily when opened (zero startup delay, zero external egress)
/// and surfaces an honest setup card (`ollama pull llama3.2`) whenever Ollama is offline.
class LocalAiStatusButton extends StatefulWidget {
  const LocalAiStatusButton({
    super.key,
    required this.repository,
    required this.selectedModel,
    required this.onModelChanged,
    this.compact = false,
  });

  final NexusEngineRepository repository;
  final String? selectedModel;
  final ValueChanged<String?> onModelChanged;
  final bool compact;

  @override
  State<LocalAiStatusButton> createState() => _LocalAiStatusButtonState();
}

class _LocalAiStatusButtonState extends State<LocalAiStatusButton> {
  LocalAiHealthDto? _health;

  Future<void> _openPopover() async {
    await showDialog<void>(
      context: context,
      builder: (ctx) => _LocalAiHealthDialog(
        repository: widget.repository,
        initialHealth: _health,
        selectedModel: widget.selectedModel,
        onHealthLoaded: (h) {
          if (mounted) setState(() => _health = h);
        },
        onModelChanged: widget.onModelChanged,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final isOnline = _health?.available == true &&
        (_health?.models.isNotEmpty ?? false);
    final tooltip = isOnline
        ? 'Local AI Ready (${widget.selectedModel ?? _health!.defaultModel})'
        : 'Local AI Status (127.0.0.1:11434)';

    if (widget.compact) {
      return IconButton(
        key: const ValueKey('local-ai-status-btn'),
        tooltip: tooltip,
        icon: Icon(
          isOnline ? Icons.auto_awesome : Icons.auto_awesome_outlined,
          color: isOnline ? surfaces.accentSecondary : null,
        ),
        onPressed: _openPopover,
      );
    }

    return Padding(
      padding: const EdgeInsets.only(right: 4),
      child: OutlinedButton.icon(
        key: const ValueKey('local-ai-status-btn'),
        onPressed: _openPopover,
        style: OutlinedButton.styleFrom(
          visualDensity: VisualDensity.compact,
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
          side: BorderSide(
            color: isOnline
                ? surfaces.accentSecondary.withValues(alpha: 0.55)
                : surfaces.hairline,
          ),
        ),
        icon: Icon(
          isOnline ? Icons.auto_awesome : Icons.auto_awesome_outlined,
          size: 16,
          color: isOnline ? surfaces.accentSecondary : null,
        ),
        label: Text(
          isOnline
              ? (widget.selectedModel ?? _health!.defaultModel ?? 'Local AI')
              : 'Local AI',
          overflow: TextOverflow.ellipsis,
        ),
      ),
    );
  }
}

class _LocalAiHealthDialog extends StatefulWidget {
  const _LocalAiHealthDialog({
    required this.repository,
    required this.initialHealth,
    required this.selectedModel,
    required this.onHealthLoaded,
    required this.onModelChanged,
  });

  final NexusEngineRepository repository;
  final LocalAiHealthDto? initialHealth;
  final String? selectedModel;
  final ValueChanged<LocalAiHealthDto> onHealthLoaded;
  final ValueChanged<String?> onModelChanged;

  @override
  State<_LocalAiHealthDialog> createState() => _LocalAiHealthDialogState();
}

class _LocalAiHealthDialogState extends State<_LocalAiHealthDialog> {
  LocalAiHealthDto? _health;
  String? _model;
  bool _checking = false;

  @override
  void initState() {
    super.initState();
    _health = widget.initialHealth;
    _model = widget.selectedModel;
    _refresh();
  }

  Future<void> _refresh() async {
    setState(() => _checking = true);
    try {
      final res = await widget.repository.checkLocalAiHealth();
      if (!mounted) return;
      final nextModel = (_model != null && res.models.contains(_model))
          ? _model
          : res.defaultModel;
      setState(() {
        _health = res;
        _model = nextModel;
        _checking = false;
      });
      widget.onHealthLoaded(res);
      if (nextModel != widget.selectedModel) {
        widget.onModelChanged(nextModel);
      }
    } catch (e) {
      if (!mounted) return;
      final fallback = LocalAiHealthDto(
        endpoint: 'http://127.0.0.1:11434',
        available: false,
        statusMessage: e.toString(),
      );
      setState(() {
        _health = fallback;
        _checking = false;
      });
      widget.onHealthLoaded(fallback);
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final scheme = Theme.of(context).colorScheme;
    final health = _health;
    final connected = health?.available == true;
    final models = health?.models ?? const <String>[];

    return Dialog(
      backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.all(20),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 440),
        child: NexusGlassCard(
          key: const ValueKey('local-ai-status-popover'),
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          enableHoverGlow: false,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Icon(
                      Icons.auto_awesome_outlined,
                      color: connected
                          ? surfaces.accentSecondary
                          : surfaces.accentPrimary,
                    ),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        'Local AI Status',
                        style: Theme.of(context).textTheme.titleMedium,
                      ),
                    ),
                    IconButton(
                      tooltip: 'Refresh Ollama status',
                      onPressed: _checking ? null : _refresh,
                      icon: const Icon(Icons.refresh, size: 20),
                    ),
                    IconButton(
                      tooltip: 'Close',
                      onPressed: () => Navigator.of(context).pop(),
                      icon: const Icon(Icons.close, size: 20),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  children: [
                    NexusStatusPill(
                      icon: connected
                          ? Icons.check_circle_outline
                          : Icons.cloud_off_outlined,
                      label: _checking
                          ? 'Checking...'
                          : connected
                              ? 'Connected'
                              : 'Ollama Offline',
                      color: connected ? semantic.success : semantic.warning,
                    ),
                    NexusStatusPill(
                      icon: Icons.lan_outlined,
                      label: '127.0.0.1:11434',
                      color: surfaces.accentPrimary,
                    ),
                    NexusStatusPill(
                      icon: Icons.shield_outlined,
                      label: 'Cloud AI OFF',
                      color: semantic.privacy,
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                if (_checking && health == null)
                  const Padding(
                    padding: EdgeInsets.symmetric(vertical: 16),
                    child: Center(child: CircularProgressIndicator()),
                  )
                else if (connected && models.isNotEmpty) ...[
                  Text(
                    health!.statusMessage,
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                  const SizedBox(height: 12),
                  DropdownButtonFormField<String>(
                    key: const ValueKey('local-ai-model-dropdown'),
                    initialValue: models.contains(_model) ? _model : models.first,
                    decoration: const InputDecoration(
                      labelText: 'Active Local Model',
                      border: OutlineInputBorder(),
                      isDense: true,
                    ),
                    items: [
                      for (final m in models)
                        DropdownMenuItem(value: m, child: Text(m)),
                    ],
                    onChanged: (next) {
                      setState(() => _model = next);
                      widget.onModelChanged(next);
                    },
                  ),
                ] else ...[
                  Container(
                    key: const ValueKey('local-ai-offline-setup-card'),
                    padding: const EdgeInsets.all(12),
                    decoration: BoxDecoration(
                      color: surfaces.elevated,
                      borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                      border: Border.all(color: surfaces.hairline),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          connected
                              ? 'No local models installed'
                              : 'Setup local Ollama runtime',
                          style: Theme.of(context).textTheme.titleSmall,
                        ),
                        const SizedBox(height: 6),
                        Text(
                          health?.statusMessage ??
                              'Start Ollama locally to enable offline cited answers. NEXUS never fabricates AI output when offline.',
                          style:
                              Theme.of(context).textTheme.bodySmall?.copyWith(
                                    color: scheme.onSurfaceVariant,
                                  ),
                        ),
                        const SizedBox(height: 10),
                        Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 10,
                            vertical: 8,
                          ),
                          decoration: BoxDecoration(
                            color: surfaces.canvas,
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(color: surfaces.hairline),
                          ),
                          child: Row(
                            children: [
                              const Expanded(
                                child: SelectableText(
                                  'ollama pull llama3.2',
                                  style: TextStyle(
                                    fontFamily: 'monospace',
                                    fontSize: 12.5,
                                  ),
                                ),
                              ),
                              IconButton(
                                tooltip: 'Copy command',
                                visualDensity: VisualDensity.compact,
                                icon: const Icon(Icons.copy, size: 16),
                                onPressed: () {
                                  Clipboard.setData(
                                    const ClipboardData(
                                      text: 'ollama pull llama3.2',
                                    ),
                                  );
                                  ScaffoldMessenger.of(context).showSnackBar(
                                    const SnackBar(
                                      content: Text('Copied: ollama pull llama3.2'),
                                    ),
                                  );
                                },
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
                const SizedBox(height: 12),
                Text(
                  'Strictly loopback-only (zero unauthorized external uploads).',
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: scheme.onSurfaceVariant,
                      ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
