import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';

/// Canonical modality filter pills shared by Spotlight and Library views (`Subphase 2.2.1`).
const List<(String id, String label)> kSearchModalityOptions = [
  ('documents', 'Docs'),
  ('images', 'Images'),
  ('videos', 'Videos'),
  ('audio', 'Audio'),
];

/// Immutable scope selection state convertible directly to [ScopedSearchQueryDto].
@immutable
class SearchScopeState {
  const SearchScopeState({
    this.rootIds = const {},
    this.modalities = const {},
    this.largeOnly = false,
    this.last7Days = false,
    this.invoicesOnly = false,
    this.whatsappOnly = false,
    this.offlineOnly = false,
  });

  final Set<String> rootIds;
  final Set<String> modalities;
  final bool largeOnly;
  final bool last7Days;
  final bool invoicesOnly;
  final bool whatsappOnly;
  final bool offlineOnly;

  static const int largeFileThresholdBytes = 100 * 1024 * 1024;
  static const int sevenDaysSeconds = 7 * 24 * 60 * 60;

  bool get hasAnyFilter =>
      rootIds.isNotEmpty ||
      modalities.isNotEmpty ||
      largeOnly ||
      last7Days ||
      invoicesOnly ||
      whatsappOnly ||
      offlineOnly;

  SearchScopeState copyWith({
    Set<String>? rootIds,
    Set<String>? modalities,
    bool? largeOnly,
    bool? last7Days,
    bool? invoicesOnly,
    bool? whatsappOnly,
    bool? offlineOnly,
  }) {
    return SearchScopeState(
      rootIds: rootIds ?? this.rootIds,
      modalities: modalities ?? this.modalities,
      largeOnly: largeOnly ?? this.largeOnly,
      last7Days: last7Days ?? this.last7Days,
      invoicesOnly: invoicesOnly ?? this.invoicesOnly,
      whatsappOnly: whatsappOnly ?? this.whatsappOnly,
      offlineOnly: offlineOnly ?? this.offlineOnly,
    );
  }

  /// Build a [ScopedSearchQueryDto] honoring active drives, modalities, size, and date chips.
  ScopedSearchQueryDto toScopedQuery(
    String query, {
    int limit = 25,
    int offset = 0,
    List<String>? extraModalities,
    List<String>? overrideRootIds,
    DateTime? now,
  }) {
    final cutoff = last7Days
        ? ((now ?? DateTime.now()).millisecondsSinceEpoch ~/ 1000) -
            sevenDaysSeconds
        : null;
    final mods = extraModalities ?? modalities.toList(growable: false);
    final effectiveQuery = query.trim().isNotEmpty
        ? query
        : (invoicesOnly ? 'invoice' : (whatsappOnly ? 'whatsapp' : query));
    return ScopedSearchQueryDto(
      query: effectiveQuery,
      rootIds: overrideRootIds ?? rootIds.toList(growable: false),
      modalities: mods,
      minBytes: largeOnly ? largeFileThresholdBytes : null,
      modifiedAfterEpoch: cutoff,
      limit: limit,
      offset: offset,
    );
  }
}

/// Horizontal scrollable interactive scope & facet pill bar (`Subphase 2.2.1`).
class SearchScopeBar extends StatelessWidget {
  const SearchScopeBar({
    super.key,
    required this.roots,
    required this.state,
    required this.onChanged,
    this.showModalityChips = true,
    this.compact = false,
  });

  final List<RootDto> roots;
  final SearchScopeState state;
  final ValueChanged<SearchScopeState> onChanged;
  final bool showModalityChips;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final density = compact ? VisualDensity.compact : VisualDensity.standard;
    final spacing = compact ? 6.0 : 8.0;

    final hasOfflineRoots =
        roots.any((r) => r.availability == Availability.offlineDrive);

    return SingleChildScrollView(
      key: const ValueKey('search-scope-bar'),
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          FilterChip(
            key: const ValueKey('scope-all-drives'),
            label: const Text('All Drives'),
            visualDensity: density,
            selected: state.rootIds.isEmpty,
            selectedColor: surfaces.accentPrimary.withValues(alpha: 0.18),
            onSelected: (_) => onChanged(state.copyWith(rootIds: const {})),
          ),
          for (final root in roots) ...[
            SizedBox(width: spacing),
            FilterChip(
              key: ValueKey('scope-root-${root.id}'),
              avatar: const Icon(Icons.folder_outlined, size: 14),
              label: Text(formatFriendlyRootLabel(root.id, roots)),
              visualDensity: density,
              selected: state.rootIds.contains(root.id),
              selectedColor: surfaces.accentPrimary.withValues(alpha: 0.18),
              onSelected: (sel) {
                final next = Set<String>.from(state.rootIds);
                if (sel) {
                  next.add(root.id);
                } else {
                  next.remove(root.id);
                }
                onChanged(state.copyWith(rootIds: next));
              },
            ),
          ],
          if (showModalityChips) ...[
            SizedBox(width: spacing + 4),
            for (final (id, label) in kSearchModalityOptions) ...[
              FilterChip(
                key: ValueKey('scope-mod-$id'),
                label: Text(label),
                visualDensity: density,
                selected: state.modalities.contains(id),
                selectedColor: surfaces.accentSecondary.withValues(alpha: 0.18),
                onSelected: (sel) {
                  final next = Set<String>.from(state.modalities);
                  if (sel) {
                    next.add(id);
                  } else {
                    next.remove(id);
                  }
                  onChanged(state.copyWith(modalities: next));
                },
              ),
              SizedBox(width: spacing),
            ],
          ] else
            SizedBox(width: spacing + 4),
          FilterChip(
            key: const ValueKey('scope-size-100mb'),
            label: const Text('>100 MB'),
            visualDensity: density,
            selected: state.largeOnly,
            selectedColor: surfaces.accentPrimary.withValues(alpha: 0.18),
            onSelected: (sel) => onChanged(state.copyWith(largeOnly: sel)),
          ),
          SizedBox(width: spacing),
          FilterChip(
            key: const ValueKey('scope-date-7d'),
            label: const Text('Last 7 Days'),
            visualDensity: density,
            selected: state.last7Days,
            selectedColor: surfaces.accentSecondary.withValues(alpha: 0.18),
            onSelected: (sel) => onChanged(state.copyWith(last7Days: sel)),
          ),
          SizedBox(width: spacing),
          FilterChip(
            key: const ValueKey('scope-preset-invoices'),
            avatar: const Icon(Icons.receipt_long_outlined, size: 14),
            label: const Text('Invoices'),
            visualDensity: density,
            selected: state.invoicesOnly,
            selectedColor: surfaces.accentPrimary.withValues(alpha: 0.18),
            onSelected: (sel) => onChanged(state.copyWith(invoicesOnly: sel)),
          ),
          SizedBox(width: spacing),
          FilterChip(
            key: const ValueKey('scope-preset-whatsapp'),
            avatar: const Icon(Icons.chat_bubble_outline, size: 14),
            label: const Text('WhatsApp'),
            visualDensity: density,
            selected: state.whatsappOnly,
            selectedColor: surfaces.accentSecondary.withValues(alpha: 0.18),
            onSelected: (sel) => onChanged(state.copyWith(whatsappOnly: sel)),
          ),
          if (hasOfflineRoots || state.offlineOnly) ...[
            SizedBox(width: spacing),
            FilterChip(
              key: const ValueKey('scope-preset-offline'),
              avatar: const Icon(Icons.cloud_off_outlined, size: 14),
              label: const Text('Offline Drives'),
              visualDensity: density,
              selected: state.offlineOnly,
              selectedColor: Colors.amber.withValues(alpha: 0.22),
              onSelected: (sel) => onChanged(state.copyWith(offlineOnly: sel)),
            ),
          ],
        ],
      ),
    );
  }
}
