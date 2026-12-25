import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../features/views/connected_views.dart' show formatBytes;
import 'nexus_glass_card.dart';
import 'nexus_status_pill.dart';

/// Honest Settings → Local AI Model Packs & Multi-Shard `NXV1` status card (`Subphase 6.2.1` expanded).
class ModelPacksSettingsCard extends StatefulWidget {
  const ModelPacksSettingsCard({
    super.key,
    required this.repository,
  });

  final NexusEngineRepository repository;

  @override
  State<ModelPacksSettingsCard> createState() => _ModelPacksSettingsCardState();
}

class _ModelPacksSettingsCardState extends State<ModelPacksSettingsCard> {
  List<ModelPackDto> _packs = const [];
  MultimodalIndexStatusSummaryDto? _status;
  bool _loading = false;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final results = await Future.wait([
        widget.repository.listModelPacks(),
        widget.repository.getMultimodalIndexStatus(),
      ]);
      if (!mounted) return;
      setState(() {
        _packs = results[0] as List<ModelPackDto>;
        _status = results[1] as MultimodalIndexStatusSummaryDto;
        _loading = false;
      });
    } catch (_) {
      if (!mounted) return;
      setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final scheme = Theme.of(context).colorScheme;
    final linked = widget.repository.isEngineLinked;

    return NexusGlassCard(
      key: const ValueKey('settings-model-packs'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.memory_outlined, color: surfaces.accentPrimary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Local AI Model Packs',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              if (linked)
                IconButton(
                  tooltip: 'Refresh model pack status',
                  onPressed: _loading ? null : _load,
                  icon: const Icon(Icons.refresh, size: 18),
                ),
            ],
          ),
          Text(
            'Opt-in Apache-2.0 / MIT local weights only — zero auto-downloads.',
            style: Theme.of(context)
                .textTheme
                .bodySmall
                ?.copyWith(color: scheme.onSurfaceVariant),
          ),
          if (!linked) ...[
            const SizedBox(height: 8),
            Text(
              'Link the local engine to inspect installed packs and NXV1 vector shards.',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ] else ...[
            if (_loading) ...[
              const SizedBox(height: 8),
              const LinearProgressIndicator(),
            ],
            if (_status != null) ...[
              const SizedBox(height: 10),
              Wrap(
                spacing: 8,
                runSpacing: 6,
                children: [
                  NexusStatusPill(
                    icon: Icons.description_outlined,
                    label:
                        'Text: ${_status!.textVectors} (min ${_status!.textMinScore.toStringAsFixed(2)})',
                    color: surfaces.accentPrimary,
                  ),
                  NexusStatusPill(
                    icon: Icons.image_search_outlined,
                    label:
                        'Visual: ${_status!.visualVectors} (min ${_status!.visualMinScore.toStringAsFixed(2)})',
                    color: surfaces.accentSecondary,
                  ),
                  NexusStatusPill(
                    icon: Icons.graphic_eq_outlined,
                    label:
                        'Audio: ${_status!.audioVectors} (min ${_status!.audioMinScore.toStringAsFixed(2)})',
                    color: scheme.onSurfaceVariant,
                  ),
                ],
              ),
            ],
            const SizedBox(height: 10),
            for (final pack in _packs)
              Container(
                margin: const EdgeInsets.only(bottom: 8),
                padding: const EdgeInsets.all(10),
                decoration: BoxDecoration(
                  color: surfaces.surface,
                  borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                  border: Border.all(color: surfaces.hairline),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: [
                        Text(
                          pack.displayName,
                          style: Theme.of(context).textTheme.titleSmall,
                        ),
                        NexusStatusPill(
                          icon: switch (pack.status) {
                            'verified' => Icons.verified_outlined,
                            'checksum_mismatch' => Icons.error_outline,
                            'unverified' => Icons.warning_amber_outlined,
                            _ => Icons.download_for_offline_outlined,
                          },
                          label: switch (pack.status) {
                            'verified' => 'Verified',
                            'checksum_mismatch' => 'Checksum Mismatch',
                            'unverified' => 'Unverified',
                            _ => pack.installed ? 'Installed' : 'Not Installed',
                          },
                          color: switch (pack.status) {
                            'verified' => semantic.success,
                            'checksum_mismatch' => scheme.error,
                            'unverified' => scheme.tertiary,
                            _ => pack.installed
                                ? semantic.success
                                : scheme.onSurfaceVariant,
                          },
                        ),
                        Text(
                          '${pack.licenseSpdx} · ~${formatBytes(pack.estimatedBytes)}',
                          style: Theme.of(context)
                              .textTheme
                              .labelSmall
                              ?.copyWith(color: scheme.onSurfaceVariant),
                        ),
                      ],
                    ),
                    const SizedBox(height: 4),
                    Text(
                      pack.description,
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                    const SizedBox(height: 4),
                    Text(
                      'Models: ${pack.models.join(', ')} · Shards: ${pack.targetShards.join(', ')}',
                      style: Theme.of(context)
                          .textTheme
                          .labelSmall
                          ?.copyWith(color: scheme.onSurfaceVariant),
                    ),
                    if (pack.verificationDetail.isNotEmpty) ...[
                      const SizedBox(height: 3),
                      Text(
                        pack.verificationDetail,
                        style: Theme.of(context)
                            .textTheme
                            .labelSmall
                            ?.copyWith(color: scheme.onSurfaceVariant),
                      ),
                    ],
                    if (pack.id == 'visual_search') ...[
                      const SizedBox(height: 4),
                      Text(
                        pack.checksumVerified
                            ? 'SHA-256 verified. Neural search runs automatically when the bridge is compiled with --features siglip-ort (enable_siglip=true in CI) and onnxruntime is present.'
                            : 'Place Apache-2.0 SigLIP ONNX files + tokenizer.json + SHA256SUM + platform onnxruntime library in the pack folder (enable_siglip=true in CI).',
                        style: Theme.of(context)
                            .textTheme
                            .labelSmall
                            ?.copyWith(color: scheme.tertiary),
                      ),
                    ],
                  ],
                ),
              ),
          ],
        ],
      ),
    );
  }
}
