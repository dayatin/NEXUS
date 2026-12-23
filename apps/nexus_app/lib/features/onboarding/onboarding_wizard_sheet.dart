import 'package:flutter/material.dart';
import '../../core/bridge/suggested_folders.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../views/connected_views.dart' show formatBytes;

const List<String> _defaultExclusionPatterns = [
  'node_modules',
  '.git',
  'target',
  '.cache',
  'build',
];

class _OnboardingEntry {
  _OnboardingEntry({
    required this.keyId,
    required this.label,
    required this.path,
    required this.isDrive,
    this.subtitle,
    this.isRemovable = false,
    this.available = true,
    this.selected = false,
  });

  final String keyId;
  final String label;
  final String path;
  final bool isDrive;
  final String? subtitle;
  final bool isRemovable;
  final bool available;
  bool selected;
  double progress = 0;
  String? status;
  bool failed = false;
}

/// Interactive Drive & Folder Onboarding Wizard (`Subphase 1.2.1`).
///
/// Auto-discovers local/removable volumes (`listVolumes`) and standard user folders
/// (`Documents`, `Downloads`, `Desktop`, `Pictures`, `Videos`, `Music`) with checkboxes,
/// exclusion toggles, and live indexing progress bars. Originals stay untouched.
Future<bool> showOnboardingWizardSheet(
  BuildContext context, {
  required NexusEngineRepository repository,
  List<SuggestedFolder>? foldersOverride,
}) async {
  final result = await showDialog<bool>(
    context: context,
    barrierDismissible: true,
    builder: (ctx) => OnboardingWizardSheet(
      repository: repository,
      foldersOverride: foldersOverride,
    ),
  );
  return result ?? false;
}

class OnboardingWizardSheet extends StatefulWidget {
  const OnboardingWizardSheet({
    super.key,
    required this.repository,
    this.foldersOverride,
  });

  final NexusEngineRepository repository;
  final List<SuggestedFolder>? foldersOverride;

  @override
  State<OnboardingWizardSheet> createState() => _OnboardingWizardSheetState();
}

class _OnboardingWizardSheetState extends State<OnboardingWizardSheet> {
  final List<_OnboardingEntry> _drives = [];
  final List<_OnboardingEntry> _folders = [];
  final Set<String> _exclusions = {'node_modules', '.git', 'target'};
  final TextEditingController _customPathController = TextEditingController();
  bool _loading = true;
  bool _indexing = false;
  bool _completed = false;
  String? _loadError;
  String? _activeLabel;
  int _completedCount = 0;

  @override
  void initState() {
    super.initState();
    _loadSources();
  }

  @override
  void dispose() {
    _customPathController.dispose();
    super.dispose();
  }

  Future<void> _loadSources() async {
    setState(() {
      _loading = true;
      _loadError = null;
    });

    final folderItems = widget.foldersOverride ?? discoverSuggestedFolders();
    List<VolumeDto> volumes = const [];
    try {
      if (widget.repository.isEngineLinked) {
        volumes = await widget.repository.listVolumes();
      }
    } catch (e) {
      _loadError = e.toString();
    }

    if (!mounted) return;
    setState(() {
      _drives
        ..clear()
        ..addAll([
          for (final v in volumes)
            _OnboardingEntry(
              keyId: 'drive:${v.id}',
              label: v.label,
              path: v.mountPath,
              isDrive: true,
              isRemovable: v.isRemovable,
              available: v.available,
              subtitle: _volumeSubtitle(v),
            ),
        ]);
      _folders
        ..clear()
        ..addAll([
          for (final f in folderItems)
            _OnboardingEntry(
              keyId: 'folder:${f.path}',
              label: f.label,
              path: f.path,
              isDrive: false,
              selected: f.path.startsWith('/storage/emulated/0/') ||
                  f.label == 'Documents' ||
                  f.label == 'Downloads',
            ),
        ]);
      _loading = false;
    });
  }

  String _volumeSubtitle(VolumeDto v) {
    final kind = v.isRemovable ? 'Removable' : (v.kind == 'fixed' ? 'Local drive' : 'Drive');
    final cap = (v.freeBytes != null && v.totalBytes != null && v.totalBytes! > 0)
        ? '${formatBytes(v.freeBytes!)} free of ${formatBytes(v.totalBytes!)}'
        : (v.available ? 'Ready to index' : 'Unavailable');
    return '$kind · $cap';
  }

  List<_OnboardingEntry> get _selectedEntries {
    final entries = [
      ..._drives.where((e) => e.selected && e.available),
      ..._folders.where((e) => e.selected),
    ];
    final custom = _customPathController.text.trim();
    if (custom.isNotEmpty) {
      entries.add(
        _OnboardingEntry(
          keyId: 'custom:$custom',
          label: _basename(custom),
          path: custom,
          isDrive: false,
          selected: true,
        ),
      );
    }
    return entries;
  }

  String _basename(String rawPath) {
    final normalized = rawPath.replaceAll('\\', '/');
    final parts = normalized.split('/').where((p) => p.isNotEmpty).toList();
    return parts.isEmpty ? rawPath : parts.last;
  }

  String _makeRootId(String label) {
    final slug = label
        .toLowerCase()
        .replaceAll(RegExp(r'[^a-z0-9]+'), '-')
        .replaceAll(RegExp(r'^-+|-+$'), '');
    return 'root-${slug.isEmpty ? 'folder' : slug}-${DateTime.now().millisecondsSinceEpoch}';
  }

  Future<void> _startIndexing() async {
    final targets = _selectedEntries;
    if (targets.isEmpty || _indexing) return;

    setState(() {
      _indexing = true;
      _completed = false;
      _completedCount = 0;
    });

    for (final entry in targets) {
      if (!mounted) return;
      setState(() {
        _activeLabel = entry.label;
        entry.progress = 0.2;
        entry.status = 'Registering…';
        entry.failed = false;
      });
      try {
        final rootId = _makeRootId(entry.label);
        await widget.repository.addRoot(rootId, entry.label, entry.path);
        if (!mounted) return;
        setState(() {
          entry.progress = 0.55;
          entry.status = 'Indexing in place…';
        });
        final fastScan = entry.path.startsWith('/storage/emulated/0/');
        final summary = await widget.repository.indexRoot(
          rootId,
          computeHashes: !fastScan,
        );
        if (!mounted) return;
        setState(() {
          entry.progress = 1.0;
          entry.status =
              'Indexed ${summary.indexed} (${summary.unchanged} unchanged)';
          _completedCount++;
        });
      } catch (e) {
        if (!mounted) return;
        setState(() {
          entry.progress = 1.0;
          entry.failed = true;
          entry.status = e.toString();
        });
      }
    }

    if (!mounted) return;
    setState(() {
      _indexing = false;
      _completed = true;
      _activeLabel = null;
    });
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final selectedCount = _selectedEntries.length;

    return Dialog(
      insetPadding: const EdgeInsets.all(20),
      backgroundColor: Colors.transparent,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 680, maxHeight: 700),
        child: NexusGlassCard(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          borderRadius: NexusTokens.radiusXl,
          backgroundColor: surfaces.elevated.withValues(alpha: 0.94),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  Icon(
                    Icons.folder_special_outlined,
                    color: surfaces.accentPrimary,
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'Add Drives & Folders',
                          style: Theme.of(context).textTheme.titleLarge,
                        ),
                        Text(
                          'Files are indexed in place — originals are never moved or modified.',
                          style: Theme.of(context).textTheme.bodySmall,
                        ),
                      ],
                    ),
                  ),
                  IconButton(
                    tooltip: 'Close',
                    onPressed:
                        _indexing ? null : () => Navigator.of(context).pop(_completed),
                    icon: const Icon(Icons.close),
                  ),
                ],
              ),
              const SizedBox(height: 16),
              if (_loading)
                const Expanded(
                  child: Center(child: CircularProgressIndicator()),
                )
              else
                Expanded(
                  child: ListView(
                    children: [
                      if (_loadError != null) ...[
                        Padding(
                          padding: const EdgeInsets.only(bottom: 10),
                          child: Text(
                            'Drive scan note: $_loadError',
                            style: TextStyle(color: scheme.error, fontSize: 12),
                          ),
                        ),
                      ],
                      if (_drives.isNotEmpty) ...[
                        Text(
                          'Detected Drives',
                          style: Theme.of(context).textTheme.titleSmall,
                        ),
                        const SizedBox(height: 6),
                        for (final drive in _drives) _buildEntryTile(drive),
                        const SizedBox(height: 14),
                      ],
                      Text(
                        'Quick-Pick Folders',
                        style: Theme.of(context).textTheme.titleSmall,
                      ),
                      const SizedBox(height: 6),
                      if (_folders.isEmpty)
                        Padding(
                          padding: const EdgeInsets.symmetric(vertical: 8),
                          child: Text(
                            'No standard user folders detected on this platform. Enter a folder path below.',
                            style: Theme.of(context).textTheme.bodySmall,
                          ),
                        )
                      else
                        for (final folder in _folders) _buildEntryTile(folder),
                      const SizedBox(height: 14),
                      Text(
                        'Custom Folder Path',
                        style: Theme.of(context).textTheme.titleSmall,
                      ),
                      const SizedBox(height: 6),
                      TextField(
                        controller: _customPathController,
                        enabled: !_indexing,
                        onChanged: (_) => setState(() {}),
                        decoration: const InputDecoration(
                          prefixIcon: Icon(Icons.create_new_folder_outlined),
                          hintText: r'e.g. D:\Projects or /home/user/notes',
                          isDense: true,
                        ),
                      ),
                      const SizedBox(height: 16),
                      Text(
                        'Skip noisy folders',
                        style: Theme.of(context).textTheme.titleSmall,
                      ),
                      const SizedBox(height: 6),
                      Wrap(
                        spacing: 8,
                        runSpacing: 6,
                        children: [
                          for (final pat in _defaultExclusionPatterns)
                            FilterChip(
                              label: Text(pat),
                              selected: _exclusions.contains(pat),
                              onSelected: _indexing
                                  ? null
                                  : (sel) => setState(() {
                                        if (sel) {
                                          _exclusions.add(pat);
                                        } else {
                                          _exclusions.remove(pat);
                                        }
                                      }),
                            ),
                        ],
                      ),
                    ],
                  ),
                ),
              const SizedBox(height: 12),
              if (_indexing || _completed) ...[
                LinearProgressIndicator(
                  value: _completed && !_indexing
                      ? 1.0
                      : (selectedCount == 0
                          ? null
                          : _completedCount / selectedCount),
                  color: surfaces.accentPrimary,
                ),
                const SizedBox(height: 6),
                Text(
                  _indexing
                      ? 'Indexing ${_activeLabel ?? "selection"}…'
                      : 'Finished: $_completedCount folder(s) indexed locally.',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                const SizedBox(height: 10),
              ],
              Wrap(
                alignment: WrapAlignment.end,
                spacing: 8,
                runSpacing: 8,
                children: [
                  TextButton(
                    onPressed:
                        _indexing ? null : () => Navigator.of(context).pop(_completed),
                    child: Text(_completed ? 'Done' : 'Skip for now'),
                  ),
                  if (!_completed)
                    FilledButton.icon(
                      onPressed: _indexing || selectedCount == 0
                          ? null
                          : _startIndexing,
                      icon: const Icon(Icons.playlist_add_check, size: 18),
                      label: Text(
                        selectedCount == 0
                            ? 'Select Folders'
                            : 'Index $selectedCount Selected',
                      ),
                    ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildEntryTile(_OnboardingEntry entry) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: Container(
        decoration: BoxDecoration(
          color: surfaces.surface,
          borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
          border: Border.all(
            color: entry.selected
                ? surfaces.accentPrimary.withValues(alpha: 0.45)
                : surfaces.hairline,
          ),
        ),
        child: Column(
          children: [
            CheckboxListTile(
              dense: true,
              value: entry.selected,
              enabled: !_indexing && entry.available,
              secondary: Icon(
                entry.isDrive
                    ? (entry.isRemovable
                        ? Icons.usb_outlined
                        : Icons.storage_outlined)
                    : Icons.folder_outlined,
                color: entry.selected
                    ? surfaces.accentPrimary
                    : scheme.onSurfaceVariant,
              ),
              title: Text(entry.label, overflow: TextOverflow.ellipsis),
              subtitle: Text(
                entry.status ?? entry.subtitle ?? entry.path,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: entry.failed ? scheme.error : scheme.onSurfaceVariant,
                ),
              ),
              onChanged: (val) =>
                  setState(() => entry.selected = val ?? false),
            ),
            if (entry.progress > 0 && entry.progress < 1.0)
              Padding(
                padding: const EdgeInsets.fromLTRB(12, 0, 12, 8),
                child: LinearProgressIndicator(
                  value: entry.progress,
                  minHeight: 3,
                ),
              ),
          ],
        ),
      ),
    );
  }
}
