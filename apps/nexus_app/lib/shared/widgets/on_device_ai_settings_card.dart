import 'package:flutter/material.dart';
import '../../core/theme/nexus_theme.dart';

/// Opt-in Settings card controlling Android on-device ML Kit OCR & Image Labeling
/// (default-OFF, zero cloud upload, bounded background batches — `Subphase 13.1.1`).
class OnDeviceAiSettingsCard extends StatelessWidget {
  const OnDeviceAiSettingsCard({
    super.key,
    required this.enabled,
    required this.onChanged,
  });

  final bool enabled;
  final ValueChanged<bool> onChanged;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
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
                  value: enabled,
                  onChanged: onChanged,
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
            const SizedBox(height: 8),
            Text(
              enabled
                  ? 'Enabled — ready for bounded on-device indexing (persistence wired in 13.1.2).'
                  : 'Off by default — enable to opt in to local screenshot OCR and object labeling.',
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: enabled ? scheme.primary : scheme.onSurfaceVariant,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}
