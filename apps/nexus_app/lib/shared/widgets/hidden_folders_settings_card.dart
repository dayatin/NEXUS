import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';

/// Settings card listing user-hidden folders (with 1-tap `Unhide`) and
/// `.nomedia`-excluded directories (`Subphase 11.2.1`).
class HiddenFoldersSettingsCard extends StatefulWidget {
  const HiddenFoldersSettingsCard({
    super.key,
    required this.repository,
  });

  final NexusEngineRepository repository;

  @override
  State<HiddenFoldersSettingsCard> createState() =>
      _HiddenFoldersSettingsCardState();
}

class _HiddenFoldersSettingsCardState extends State<HiddenFoldersSettingsCard> {
  List<HiddenFolderDto> _entries = const [];
  bool _loading = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final list = await widget.repository.listHiddenFolders();
      if (!mounted) return;
      setState(() {
        _entries = list;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e.toString();
        _loading = false;
      });
    }
  }

  Future<void> _unhide(HiddenFolderDto entry) async {
    try {
      await widget.repository.unhideFolder(entry.rootId, entry.relPath);
      if (!mounted) return;
      await _load();
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Unhid "${entry.displayName}"')),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Failed to unhide folder: $e')),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Card(
      key: const ValueKey('hidden-folders-settings-card'),
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                const Icon(Icons.visibility_off_outlined, size: 20),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'Hidden Folders & .nomedia',
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                ),
                if (widget.repository.isEngineLinked)
                  IconButton(
                    tooltip: 'Refresh hidden folders',
                    icon: const Icon(Icons.refresh_rounded, size: 18),
                    visualDensity: VisualDensity.compact,
                    onPressed: _load,
                  ),
              ],
            ),
            const SizedBox(height: 4),
            Text(
              'Hidden folders and directories containing a .nomedia marker stay out of Gallery and Folders without moving or deleting originals.',
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
            const SizedBox(height: 12),
            if (!widget.repository.isEngineLinked)
              Text(
                'Link the native engine to manage hidden folders.',
                style: Theme.of(context).textTheme.bodySmall,
              )
            else if (_loading)
              const LinearProgressIndicator(minHeight: 2)
            else if (_error != null)
              Text(
                'Could not load hidden folders: $_error',
                style: TextStyle(color: scheme.error, fontSize: 12),
              )
            else if (_entries.isEmpty)
              Text(
                'No hidden or .nomedia folders. Long-press any folder in Gallery → Folders to hide it.',
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: scheme.onSurfaceVariant,
                    ),
              )
            else
              Column(
                children: [
                  for (final e in _entries) ...[
                    ListTile(
                      key: ValueKey('hidden-folder-row-${e.rootId}-${e.relPath}'),
                      contentPadding: EdgeInsets.zero,
                      dense: true,
                      leading: Icon(
                        e.isNomedia
                            ? Icons.block_outlined
                            : Icons.folder_off_outlined,
                        size: 20,
                        color: scheme.onSurfaceVariant,
                      ),
                      title: Text(
                        e.displayName,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      subtitle: Text(
                        e.isNomedia
                            ? '${e.relPath.isEmpty ? e.rootId : e.relPath} · .nomedia marker'
                            : (e.relPath.isEmpty || e.relPath == e.displayName
                                ? 'Root: ${e.rootId}'
                                : e.relPath),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      trailing: e.isNomedia
                          ? Chip(
                              label: const Text('.nomedia'),
                              visualDensity: VisualDensity.compact,
                            )
                          : TextButton(
                              key: ValueKey(
                                'unhide-folder-btn-${e.rootId}-${e.relPath}',
                              ),
                              onPressed: () => _unhide(e),
                              child: const Text('Unhide'),
                            ),
                    ),
                  ],
                ],
              ),
          ],
        ),
      ),
    );
  }
}
