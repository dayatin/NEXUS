import 'package:flutter/material.dart';
import '../../core/theme/nexus_theme.dart';
import 'nexus_status_pill.dart';

/// Honest state classification for non-populated views (zero fake/mock content).
enum NexusStateKind {
  empty,
  planned,
  offline,
  error,
  unsupported,
}

/// Reusable honest empty/planned/offline/error/unsupported card.
class NexusEmptyState extends StatelessWidget {
  const NexusEmptyState({
    super.key,
    required this.kind,
    required this.icon,
    required this.title,
    required this.description,
    this.badgeLabel,
    this.secondaryBadgeLabel,
    this.footnote,
    this.actionLabel,
    this.onAction,
  });

  final NexusStateKind kind;
  final IconData icon;
  final String title;
  final String description;
  final String? badgeLabel;
  final String? secondaryBadgeLabel;
  final String? footnote;
  final String? actionLabel;
  final VoidCallback? onAction;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final badgeColor = switch (kind) {
      NexusStateKind.empty => scheme.primary,
      NexusStateKind.planned => semantic.unlinked,
      NexusStateKind.offline => semantic.offline,
      NexusStateKind.error => scheme.error,
      NexusStateKind.unsupported => semantic.warning,
    };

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
                      Icon(icon, size: 32, color: scheme.primary),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Text(
                          title,
                          style: Theme.of(context).textTheme.headlineSmall,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 12),
                  Text(description, style: Theme.of(context).textTheme.bodyLarge),
                  if (badgeLabel != null || secondaryBadgeLabel != null) ...[
                    const SizedBox(height: 16),
                    Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: [
                        if (badgeLabel != null)
                          NexusStatusPill(
                            icon: Icons.schedule_outlined,
                            label: badgeLabel!,
                            color: badgeColor,
                          ),
                        if (secondaryBadgeLabel != null)
                          NexusStatusPill(
                            icon: Icons.block_outlined,
                            label: secondaryBadgeLabel!,
                            color: semantic.offline,
                          ),
                      ],
                    ),
                  ],
                  if (footnote != null) ...[
                    const SizedBox(height: 16),
                    Text(
                      footnote!,
                      style: Theme.of(context).textTheme.bodySmall?.copyWith(
                            color: scheme.onSurfaceVariant,
                          ),
                    ),
                  ],
                  if (actionLabel != null && onAction != null) ...[
                    const SizedBox(height: 16),
                    FilledButton.tonal(
                      onPressed: onAction,
                      child: Text(actionLabel!),
                    ),
                  ],
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
