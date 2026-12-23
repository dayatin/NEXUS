import 'package:flutter/material.dart';
import '../../core/bridge/on_device_vision_bridge.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/theme/nexus_theme.dart';

/// Opt-in Settings card controlling Android on-device ML Kit OCR & Image Labeling
/// (default-OFF, zero cloud upload, bounded cancellable batches — `Subphases 13.1.1 / 13.1.2`).
class OnDeviceAiSettingsCard extends StatefulWidget {
  const OnDeviceAiSettingsCard({
    super.key,
    required this.enabled,
    required this.onChanged,
    this.repository,
  });

  final bool enabled;
  final ValueChanged<bool> onChanged;
  final NexusEngineRepository? repository;

  @override
  State<OnDeviceAiSettingsCard> createState() => _OnDeviceAiSettingsCardState();
}

class _OnDeviceAiSettingsCardState extends State<OnDeviceAiSettingsCard> {
  static const int _maxBatchPhotos = 40;

  bool _scanning = false;
  bool _cancelRequested = false;
  int _processed = 0;
  int _total = 0;
  int _enriched = 0;
  String? _statusMessage;

  Future<void> _scanBatch() async {
    final repo = widget.repository;
    if (repo == null || !repo.isEngineLinked || _scanning) return;
    setState(() {
      _scanning = true;
      _cancelRequested = false;
      _processed = 0;
      _total = 0;
      _enriched = 0;
      _statusMessage = 'Loading photo list…';
    });
    try {
      final buckets = await repo.listMediaTimeline(mediaType: 'images');
      final items = [for (final b in buckets) ...b.items]
          .take(_maxBatchPhotos)
          .toList(growable: false);
      if (!mounted) return;
      setState(() => _total = items.length);
      var unavailableShown = false;
      for (final item in items) {
        if (!mounted || _cancelRequested) break;
        final absPath = await repo.resolveFilePath(item.fileId);
        final res = await analyzeImageOnDevice(absPath);
        if (!res.available) {
          unavailableShown = true;
          break;
        }
        if (res.hasContent) {
          await repo.persistMediaAnnotations(
            item.fileId,
            ocrText: res.ocrText,
            labels: res.labels.map((l) => l.text).toList(growable: false),
          );
          _enriched++;
        }
        _processed++;
        if (mounted) {
          setState(() {
            _statusMessage =
                'Analyzed $_processed / $_total · $_enriched indexed with OCR/labels';
          });
        }
      }
      if (!mounted) return;
      setState(() {
        _scanning = false;
        _statusMessage = unavailableShown
            ? 'On-device ML Kit is unavailable on this host.'
            : _cancelRequested
                ? 'Scan cancelled after $_processed / $_total photos.'
                : 'Done — $_enriched of $_processed photos indexed for offline search.';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _scanning = false;
        _statusMessage = 'Scan error: $e';
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final canScan =
        widget.enabled && widget.repository?.isEngineLinked == true;
    return Card(
      key: const ValueKey('on-device-ai-settings-card'),
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                const Icon(Icons.document_scanner_outlined, size: 20),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'On-Device Visual AI (OCR & Labels)',
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                ),
                Switch(
                  key: const ValueKey('on-device-ai-switch'),
                  value: widget.enabled,
                  onChanged: widget.onChanged,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              'Uses bundled offline Android ML Kit models to extract text from screenshots/receipts and detect object labels locally. Zero images ever leave your device.',
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
            const SizedBox(height: 10),
            if (_scanning) ...[
              LinearProgressIndicator(
                value: _total > 0 ? _processed / _total : null,
                minHeight: 3,
              ),
              const SizedBox(height: 8),
            ],
            if (widget.enabled)
              Wrap(
                spacing: 8,
                runSpacing: 6,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  FilledButton.tonalIcon(
                    key: const ValueKey('on-device-ai-scan-btn'),
                    onPressed: canScan && !_scanning ? _scanBatch : null,
                    icon: const Icon(Icons.auto_awesome_outlined, size: 16),
                    label: Text(
                      _scanning
                          ? 'Scanning…'
                          : 'Scan Photos Now (up to $_maxBatchPhotos)',
                    ),
                  ),
                  if (_scanning)
                    TextButton(
                      onPressed: () => setState(() => _cancelRequested = true),
                      child: const Text('Cancel'),
                    ),
                ],
              ),
            const SizedBox(height: 6),
            Text(
              _statusMessage ??
                  (widget.enabled
                      ? 'Enabled — tap Scan Photos Now to persist OCR text & object labels into offline search.'
                      : 'Off by default — enable to opt in to local screenshot OCR and object labeling.'),
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: widget.enabled
                        ? scheme.primary
                        : scheme.onSurfaceVariant,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}
