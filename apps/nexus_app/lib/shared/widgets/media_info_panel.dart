import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../features/views/connected_views.dart' show formatBytes;
import 'color_histogram.dart';
import 'media_viewer_overlay.dart';

const List<String> _infoMonths = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
];

String _formatDateLine(int epochMs) {
  if (epochMs <= 0) return 'Unknown date';
  final dt = DateTime.fromMillisecondsSinceEpoch(epochMs);
  return '${_infoMonths[dt.month - 1]} ${dt.day}, ${dt.year}';
}

String _formatTimeLine(int epochMs) {
  if (epochMs <= 0) return '';
  final dt = DateTime.fromMillisecondsSinceEpoch(epochMs);
  final h = dt.hour % 12 == 0 ? 12 : dt.hour % 12;
  final m = dt.minute.toString().padLeft(2, '0');
  final suffix = dt.hour >= 12 ? 'PM' : 'AM';
  return '$h:$m $suffix';
}

/// Windows 11 Photos–style right-hand `Info` inspector drawer (`Subphase 9.2.2`).
///
/// Displays strictly real metadata (no fabricated DPI/bit-depth), 4 quick
/// actions, inline audited filename rename, and the live RGB [ColorHistogramView].
class MediaInfoPanel extends StatelessWidget {
  const MediaInfoPanel({
    super.key,
    required this.item,
    required this.roots,
    required this.repository,
    this.resolvedAbsPath,
    this.onClose,
    this.onResizeImage,
    this.onCopyPath,
    this.onVisualSearch,
    this.onOpenLocation,
    this.onRenamed,
  });

  final MediaViewerItem item;
  final List<RootDto> roots;
  final NexusEngineRepository repository;
  final String? resolvedAbsPath;
  final VoidCallback? onClose;
  final VoidCallback? onResizeImage;
  final VoidCallback? onCopyPath;
  final VoidCallback? onVisualSearch;
  final VoidCallback? onOpenLocation;
  final ValueChanged<String>? onRenamed;

  String _rootLabel() => formatFriendlyRootLabel(item.rootId, roots);

  Future<void> _promptRename(BuildContext context) async {
    final newName = await showDialog<String>(
      context: context,
      builder: (_) => _RenameFileDialog(currentName: item.displayName),
    );
    if (newName == null || newName.isEmpty || newName == item.displayName) {
      return;
    }
    final lastSlash = item.relPath.lastIndexOf('/');
    final dirPrefix = lastSlash >= 0 ? item.relPath.substring(0, lastSlash + 1) : '';
    final toRel = '$dirPrefix$newName';
    try {
      await repository.renameFile(item.rootId, item.relPath, toRel);
      onRenamed?.call(newName);
    } catch (e) {
      if (!context.mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Rename failed: $e')),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final displayPath = (resolvedAbsPath != null && resolvedAbsPath!.isNotEmpty)
        ? resolvedAbsPath!
        : formatFriendlyPath('${item.rootId}/${item.relPath}', roots);
    final effectiveMs = item.effectiveDateMs;
    final timeStr = _formatTimeLine(effectiveMs);

    return Container(
      key: const ValueKey('mv-info-panel'),
      width: 310,
      decoration: BoxDecoration(
        color: const Color(0xFF141820),
        border: Border(left: BorderSide(color: surfaces.hairline)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 8, 8),
            child: Row(
              children: [
                Text(
                  'Info',
                  style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w600,
                      ),
                ),
                const Spacer(),
                IconButton(
                  key: const ValueKey('mv-info-close-btn'),
                  tooltip: 'Close Info (I)',
                  icon: const Icon(Icons.close_rounded, size: 18),
                  onPressed: onClose,
                ),
              ],
            ),
          ),
          Expanded(
            child: ListView(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
              children: [
                // 4 Quick Action Tiles matching reference screenshot.
                Row(
                  children: [
                    Expanded(
                      child: _QuickActionTile(
                        key: const ValueKey('mv-info-resize-btn'),
                        icon: Icons.photo_size_select_large_outlined,
                        label: 'Resize\nImage',
                        onTap: onResizeImage,
                      ),
                    ),
                    Expanded(
                      child: _QuickActionTile(
                        key: const ValueKey('mv-info-copy-path-btn'),
                        icon: Icons.terminal_outlined,
                        label: 'Copy as\npath',
                        onTap: onCopyPath,
                      ),
                    ),
                    Expanded(
                      child: _QuickActionTile(
                        key: const ValueKey('mv-info-visual-search-btn'),
                        icon: Icons.image_search_outlined,
                        label: 'Visual\nSearch',
                        onTap: onVisualSearch,
                      ),
                    ),
                    Expanded(
                      child: _QuickActionTile(
                        key: const ValueKey('mv-info-open-loc-btn'),
                        icon: Icons.folder_open_outlined,
                        label: 'Open\nLocation',
                        onTap: onOpenLocation,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 18),
                Divider(height: 1, color: surfaces.hairline),
                const SizedBox(height: 14),
                // File name + inline rename.
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'File name',
                            style: Theme.of(context)
                                .textTheme
                                .labelMedium
                                ?.copyWith(fontWeight: FontWeight.w600),
                          ),
                          const SizedBox(height: 3),
                          Text(
                            item.displayName,
                            key: const ValueKey('mv-info-filename'),
                            style: Theme.of(context)
                                .textTheme
                                .bodySmall
                                ?.copyWith(color: scheme.onSurfaceVariant),
                          ),
                        ],
                      ),
                    ),
                    IconButton(
                      key: const ValueKey('mv-info-rename-btn'),
                      tooltip: 'Rename file',
                      iconSize: 18,
                      icon: const Icon(Icons.edit_outlined),
                      onPressed: () => _promptRename(context),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                // Date and time (EXIF capture timestamp when available).
                Text(
                  item.dateSource == 'exif'
                      ? 'Captured (EXIF)'
                      : 'Date and time',
                  style: Theme.of(context)
                      .textTheme
                      .labelMedium
                      ?.copyWith(fontWeight: FontWeight.w600),
                ),
                const SizedBox(height: 3),
                Text(
                  _formatDateLine(effectiveMs),
                  style: Theme.of(context)
                      .textTheme
                      .bodySmall
                      ?.copyWith(color: scheme.onSurfaceVariant),
                ),
                if (timeStr.isNotEmpty)
                  Text(
                    timeStr,
                    style: Theme.of(context)
                        .textTheme
                        .bodySmall
                        ?.copyWith(color: scheme.onSurfaceVariant),
                  ),
                if (item.cameraModel != null ||
                    item.cameraMake != null ||
                    item.lensModel != null) ...[
                  const SizedBox(height: 14),
                  Text(
                    'Camera & Lens',
                    style: Theme.of(context)
                        .textTheme
                        .labelMedium
                        ?.copyWith(fontWeight: FontWeight.w600),
                  ),
                  const SizedBox(height: 3),
                  if (item.cameraMake != null || item.cameraModel != null)
                    Text(
                      [
                        if (item.cameraMake != null &&
                            item.cameraMake!.isNotEmpty)
                          item.cameraMake!,
                        if (item.cameraModel != null &&
                            item.cameraModel!.isNotEmpty)
                          item.cameraModel!,
                      ].join(' '),
                      style: Theme.of(context)
                          .textTheme
                          .bodySmall
                          ?.copyWith(color: scheme.onSurfaceVariant),
                    ),
                  if (item.lensModel != null && item.lensModel!.isNotEmpty)
                    Text(
                      item.lensModel!,
                      style: Theme.of(context)
                          .textTheme
                          .bodySmall
                          ?.copyWith(color: scheme.onSurfaceVariant),
                    ),
                ],
                if (item.hasGps) ...[
                  const SizedBox(height: 14),
                  Text(
                    'Location (GPS)',
                    style: Theme.of(context)
                        .textTheme
                        .labelMedium
                        ?.copyWith(fontWeight: FontWeight.w600),
                  ),
                  const SizedBox(height: 3),
                  Text(
                    '${item.gpsLat!.toStringAsFixed(5)}, ${item.gpsLon!.toStringAsFixed(5)}',
                    key: const ValueKey('mv-info-gps'),
                    style: Theme.of(context)
                        .textTheme
                        .bodySmall
                        ?.copyWith(color: scheme.onSurfaceVariant),
                  ),
                ],
                const SizedBox(height: 14),
                // Size info (strictly real metadata).
                Text(
                  'Size info',
                  style: Theme.of(context)
                      .textTheme
                      .labelMedium
                      ?.copyWith(fontWeight: FontWeight.w600),
                ),
                const SizedBox(height: 3),
                if (item.width != null && item.height != null)
                  Text(
                    '${item.width} × ${item.height}',
                    style: Theme.of(context)
                        .textTheme
                        .bodySmall
                        ?.copyWith(color: scheme.onSurfaceVariant),
                  ),
                Text(
                  '${formatBytes(item.sizeBytes)} · ${item.ext.toUpperCase()}',
                  style: Theme.of(context)
                      .textTheme
                      .bodySmall
                      ?.copyWith(color: scheme.onSurfaceVariant),
                ),
                const SizedBox(height: 14),
                // Source and folder location.
                Text(
                  'Source and folder location',
                  style: Theme.of(context)
                      .textTheme
                      .labelMedium
                      ?.copyWith(fontWeight: FontWeight.w600),
                ),
                const SizedBox(height: 3),
                Text(
                  _rootLabel(),
                  style: Theme.of(context)
                      .textTheme
                      .bodySmall
                      ?.copyWith(color: scheme.onSurfaceVariant),
                ),
                const SizedBox(height: 2),
                InkWell(
                  onTap: onOpenLocation,
                  child: Text(
                    displayPath,
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: const Color(0xFF38BDF8),
                          decoration: TextDecoration.underline,
                        ),
                  ),
                ),
                const SizedBox(height: 16),
                // Real RGB Color histogram.
                Text(
                  'Color histogram',
                  style: Theme.of(context)
                      .textTheme
                      .labelMedium
                      ?.copyWith(fontWeight: FontWeight.w600),
                ),
                const SizedBox(height: 8),
                ColorHistogramView(imagePath: resolvedAbsPath),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _QuickActionTile extends StatelessWidget {
  const _QuickActionTile({
    super.key,
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      borderRadius: BorderRadius.circular(10),
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 2, vertical: 6),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, size: 20),
            const SizedBox(height: 4),
            Text(
              label,
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    fontSize: 10.5,
                    height: 1.15,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}

class _RenameFileDialog extends StatefulWidget {
  const _RenameFileDialog({required this.currentName});

  final String currentName;

  @override
  State<_RenameFileDialog> createState() => _RenameFileDialogState();
}

class _RenameFileDialogState extends State<_RenameFileDialog> {
  late final TextEditingController _ctrl;

  @override
  void initState() {
    super.initState();
    _ctrl = TextEditingController(text: widget.currentName);
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('Rename file'),
      content: TextField(
        key: const ValueKey('mv-rename-input'),
        controller: _ctrl,
        autofocus: true,
        decoration: const InputDecoration(
          labelText: 'New filename',
          border: OutlineInputBorder(),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          key: const ValueKey('mv-rename-submit'),
          onPressed: () => Navigator.of(context).pop(_ctrl.text.trim()),
          child: const Text('Rename'),
        ),
      ],
    );
  }
}
