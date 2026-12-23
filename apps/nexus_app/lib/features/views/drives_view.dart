import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../onboarding/onboarding_wizard_sheet.dart';
import 'connected_views.dart' show formatBytes;

/// Detected drives & persistent Cold-Storage root catalog (`Subphase 4.3.1`).
class DrivesView extends StatefulWidget {
  const DrivesView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<DrivesView> createState() => _DrivesViewState();
}

class _DrivesViewState extends State<DrivesView> {
  List<VolumeDto> _volumes = const [];
  List<RootDto> _roots = const [];
  bool _loading = false;
  NexusError? _error;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load({bool rescanAvailability = false}) async {
    final prevAvailability = {
      for (final r in _roots) r.id: r.availability,
    };
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final results = await Future.wait([
        widget.repository.listVolumes().catchError((_) => const <VolumeDto>[]),
        rescanAvailability
            ? widget.repository.refreshRootAvailability()
            : widget.repository.listRoots(),
      ]);
      if (!mounted) return;
      final nextRoots = results[1] as List<RootDto>;
      var reconnected = 0;
      var wentOffline = 0;
      if (rescanAvailability && prevAvailability.isNotEmpty) {
        for (final r in nextRoots) {
          final prev = prevAvailability[r.id];
          if (prev == null || prev == r.availability) continue;
          if (r.availability == Availability.online) {
            reconnected++;
          } else if (r.availability == Availability.offlineDrive ||
              r.availability == Availability.missing) {
            wentOffline++;
          }
        }
      }
      setState(() {
        _volumes = results[0] as List<VolumeDto>;
        _roots = nextRoots;
        _loading = false;
      });
      if (rescanAvailability) {
        final msg = reconnected > 0
            ? '$reconnected drive${reconnected == 1 ? '' : 's'} reconnected and back Online.'
            : wentOffline > 0
                ? '$wentOffline drive${wentOffline == 1 ? '' : 's'} marked Offline — cached catalog kept searchable.'
                : 'Drive availability refreshed (${nextRoots.length} root${nextRoots.length == 1 ? '' : 's'}).';
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(msg)),
        );
      }
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e is NexusError
            ? e
            : NexusError(
                code: NexusErrorCode.internal,
                message: e.toString(),
                retryable: true,
              );
        _loading = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.storage_outlined,
        title: 'Engine unlinked',
        description:
            'Connect the local engine to inspect online drives and offline cold-storage catalogs.',
        badgeLabel: 'No mock data shown',
      );
    }

    if (_loading && _roots.isEmpty && _volumes.isEmpty) {
      return const Center(child: CircularProgressIndicator());
    }

    if (_error != null) {
      return NexusEmptyState(
        kind: NexusStateKind.error,
        icon: Icons.storage_outlined,
        title: 'Could not load drives',
        description: _error!.message,
        badgeLabel: _error!.code.wireValue,
        actionLabel: 'Retry',
        onAction: _load,
      );
    }

    final surfaces = NexusSurfaceColors.of(context);
    final offlineCount = _roots
        .where((r) =>
            r.availability == Availability.offlineDrive ||
            r.availability == Availability.missing)
        .length;

    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Wrap(
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          spacing: 12,
          runSpacing: 8,
          children: [
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.storage_outlined, color: surfaces.accentPrimary),
                const SizedBox(width: 8),
                Text(
                  'Drives & Cold-Storage Catalog',
                  style: Theme.of(context).textTheme.titleLarge,
                ),
              ],
            ),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                FilledButton.tonalIcon(
                  key: const ValueKey('drives-refresh-btn'),
                  onPressed: _loading
                      ? null
                      : () => _load(rescanAvailability: true),
                  icon: const Icon(Icons.refresh, size: 18),
                  label: const Text('Refresh Drives'),
                ),
                FilledButton.tonalIcon(
                  onPressed: () async {
                    final changed = await showOnboardingWizardSheet(
                      context,
                      repository: widget.repository,
                    );
                    if (changed && mounted) {
                      _load();
                    }
                  },
                  icon: const Icon(Icons.create_new_folder_outlined, size: 18),
                  label: const Text('Add Drive / Folder'),
                ),
              ],
            ),
          ],
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        if (offlineCount > 0) ...[
          NexusStatusPill(
            icon: Icons.cloud_off_outlined,
            label:
                '$offlineCount offline drive${offlineCount == 1 ? '' : 's'} — metadata and search stay available locally',
            color: Colors.amber,
          ),
          const SizedBox(height: NexusTokens.spaceMd),
        ],
        Text(
          'Indexed Drives & Folders',
          style: Theme.of(context).textTheme.titleMedium,
        ),
        const SizedBox(height: NexusTokens.spaceSm),
        if (_roots.isEmpty)
          const NexusEmptyState(
            kind: NexusStateKind.empty,
            icon: Icons.folder_off_outlined,
            title: 'No folders indexed yet',
            description:
                'Add a local folder or removable drive to build your searchable catalog.',
          )
        else
          for (final root in _roots) ...[
            _buildRootCard(context, root),
            const SizedBox(height: 10),
          ],
        if (_volumes.isNotEmpty) ...[
          const SizedBox(height: NexusTokens.spaceLg),
          Text(
            'Detected System Volumes',
            style: Theme.of(context).textTheme.titleMedium,
          ),
          const SizedBox(height: NexusTokens.spaceSm),
          for (final vol in _volumes) ...[
            _buildVolumeCard(context, vol),
            const SizedBox(height: 10),
          ],
        ],
      ],
    );
  }

  Widget _buildRootCard(BuildContext context, RootDto root) {
    final surfaces = NexusSurfaceColors.of(context);
    final label = formatFriendlyRootLabel(root.id, _roots);
    final isOffline = root.availability == Availability.offlineDrive ||
        root.availability == Availability.missing;
    final isRevoked = root.availability == Availability.revoked;

    return NexusGlassCard(
      key: ValueKey('drive-root-${root.id}'),
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      enableHoverGlow: false,
      child: Opacity(
        opacity: isOffline ? 0.82 : 1.0,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Wrap(
              spacing: 10,
              runSpacing: 6,
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      isOffline
                          ? Icons.usb_off_outlined
                          : isRevoked
                              ? Icons.lock_outline
                              : Icons.folder_outlined,
                      color: isOffline
                          ? Colors.amber
                          : isRevoked
                              ? Theme.of(context).colorScheme.error
                              : surfaces.accentPrimary,
                    ),
                    const SizedBox(width: 8),
                    Text(
                      label,
                      style: Theme.of(context).textTheme.titleSmall?.copyWith(
                            fontWeight: FontWeight.w600,
                          ),
                    ),
                  ],
                ),
                NexusStatusPill(
                  icon: isOffline
                      ? Icons.cloud_off_outlined
                      : isRevoked
                          ? Icons.block_outlined
                          : Icons.check_circle_outline,
                  label: isOffline
                      ? 'Offline · Plug in $label'
                      : isRevoked
                          ? 'Permission revoked'
                          : 'Online',
                  color: isOffline
                      ? Colors.amber
                      : isRevoked
                          ? Theme.of(context).colorScheme.error
                          : surfaces.accentSecondary,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              root.canonicalUri,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: Theme.of(context).colorScheme.onSurfaceVariant,
                  ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildVolumeCard(BuildContext context, VolumeDto vol) {
    final surfaces = NexusSurfaceColors.of(context);
    final sizeText = (vol.freeBytes != null && vol.totalBytes != null)
        ? '${formatBytes(vol.freeBytes!)} free of ${formatBytes(vol.totalBytes!)}'
        : (vol.isRemovable ? 'Removable volume' : 'Local volume');

    return NexusGlassCard(
      key: ValueKey('drive-vol-${vol.id}'),
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      enableHoverGlow: false,
      child: Row(
        children: [
          Icon(
            vol.isRemovable ? Icons.usb_outlined : Icons.storage_outlined,
            color: surfaces.accentPrimary,
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  vol.label.isEmpty ? vol.mountPath : vol.label,
                  style: Theme.of(context).textTheme.titleSmall,
                  overflow: TextOverflow.ellipsis,
                ),
                Text(
                  '${vol.mountPath} · $sizeText',
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: Theme.of(context).colorScheme.onSurfaceVariant,
                      ),
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
          NexusStatusPill(
            icon: vol.available
                ? Icons.check_circle_outline
                : Icons.cloud_off_outlined,
            label: vol.available ? 'Mounted' : 'Offline',
            color: vol.available ? surfaces.accentSecondary : Colors.amber,
          ),
        ],
      ),
    );
  }
}
