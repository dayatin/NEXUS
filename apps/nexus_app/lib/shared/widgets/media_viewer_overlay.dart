import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/bridge/open_external.dart';
import '../../core/bridge/platform_media_actions.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/platform/platform_profile.dart';
import '../../core/theme/nexus_theme.dart';
import '../../features/views/connected_views.dart' show formatBytes;
import 'image_edit_studio.dart';
import 'local_image_view.dart';
import 'media_info_panel.dart';
import 'scaled_thumb_image.dart';
import 'scan_text_sheet.dart';
import 'thumbnail_cache.dart';

/// Descriptor for a single item rendered inside [MediaViewerOverlay].
class MediaViewerItem {
  const MediaViewerItem({
    required this.fileId,
    required this.rootId,
    required this.relPath,
    required this.displayName,
    required this.ext,
    this.sizeBytes = 0,
    this.mtimeMs = 0,
    this.width,
    this.height,
    this.capturedAtMs,
    this.cameraMake,
    this.cameraModel,
    this.lensModel,
    this.gpsLat,
    this.gpsLon,
    this.orientation,
    this.dateSource = 'mtime',
    this.absPath,
  });

  final int fileId;
  final String rootId;
  final String relPath;
  final String displayName;
  final String ext;
  final int sizeBytes;
  final int mtimeMs;
  final int? width;
  final int? height;
  final int? capturedAtMs;
  final String? cameraMake;
  final String? cameraModel;
  final String? lensModel;
  final double? gpsLat;
  final double? gpsLon;
  final int? orientation;
  final String dateSource;
  final String? absPath;

  int get effectiveDateMs => capturedAtMs ?? mtimeMs;
  bool get hasGps => gpsLat != null && gpsLon != null;

  factory MediaViewerItem.fromTimelineItem(
    MediaTimelineItemDto dto, {
    String? absPath,
  }) =>
      MediaViewerItem(
        fileId: dto.fileId,
        rootId: dto.rootId,
        relPath: dto.relPath,
        displayName: dto.displayName,
        ext: dto.ext,
        sizeBytes: dto.sizeBytes,
        mtimeMs: dto.mtimeMs,
        width: dto.width,
        height: dto.height,
        capturedAtMs: dto.capturedAtMs,
        cameraMake: dto.cameraMake,
        cameraModel: dto.cameraModel,
        lensModel: dto.lensModel,
        gpsLat: dto.gpsLat,
        gpsLon: dto.gpsLon,
        orientation: dto.orientation,
        dateSource: dto.dateSource,
        absPath: absPath,
      );
}

/// Launches the cross-platform full-window [MediaViewerOverlay].
Future<void> showMediaViewerOverlay(
  BuildContext context, {
  required NexusEngineRepository repository,
  required List<MediaViewerItem> items,
  int initialIndex = 0,
  List<RootDto> roots = const [],
  ValueChanged<int>? onItemDeleted,
}) {
  return showGeneralDialog<void>(
    context: context,
    barrierDismissible: false,
    barrierLabel: 'Close media viewer',
    barrierColor: const Color(0xFF090C10),
    transitionDuration: const Duration(milliseconds: 160),
    pageBuilder: (ctx, _, _) => MediaViewerOverlay(
      repository: repository,
      items: items,
      initialIndex: initialIndex,
      roots: roots,
      onItemDeleted: onItemDeleted,
      onClose: () => Navigator.of(ctx).pop(),
    ),
  );
}

/// Cross-platform Windows 11 Photos–style Pro Image & Media Viewer shell
/// (`Subphase 9.1.1`).
///
/// Works cleanly across Windows, Linux, macOS, Android, iOS, and Web.
class MediaViewerOverlay extends StatefulWidget {
  const MediaViewerOverlay({
    super.key,
    required this.repository,
    required this.items,
    this.initialIndex = 0,
    this.roots = const [],
    this.onClose,
    this.onItemDeleted,
    this.onEdit,
    this.onPrint,
    this.onShare,
    this.onToggleInfo,
    this.onToggleFullscreen,
    this.onToggleSlideshow,
    this.onScanText,
    this.onVisualSearch,
    this.onZoomIn,
    this.onZoomOut,
    this.onZoomFit,
  });

  final NexusEngineRepository repository;
  final List<MediaViewerItem> items;
  final int initialIndex;
  final List<RootDto> roots;
  final VoidCallback? onClose;
  final ValueChanged<int>? onItemDeleted;
  final ValueChanged<MediaViewerItem>? onEdit;
  final ValueChanged<MediaViewerItem>? onPrint;
  final ValueChanged<MediaViewerItem>? onShare;
  final VoidCallback? onToggleInfo;
  final VoidCallback? onToggleFullscreen;
  final VoidCallback? onToggleSlideshow;
  final ValueChanged<MediaViewerItem>? onScanText;
  final ValueChanged<MediaViewerItem>? onVisualSearch;
  final VoidCallback? onZoomIn;
  final VoidCallback? onZoomOut;
  final VoidCallback? onZoomFit;

  @override
  State<MediaViewerOverlay> createState() => _MediaViewerOverlayState();
}

class _MediaViewerOverlayState extends State<MediaViewerOverlay> {
  static const double _minZoom = 0.25;
  static const double _maxZoom = 4.0;
  static const List<double> _zoomPresets = [0.25, 0.5, 1.0, 2.0, 4.0];

  final FocusNode _focusNode = FocusNode();
  final TransformationController _transformCtrl = TransformationController();
  final ScrollController _filmstripCtrl = ScrollController();
  late List<MediaViewerItem> _items;
  late int _index;
  int _quarterTurns = 0;
  double _zoom = 1.0;
  bool _fullscreen = false;
  bool _showFilmstrip = true;
  bool _showInfo = false;
  bool _slideshowPlaying = false;
  int _slideshowSeconds = 3;
  Timer? _slideshowTimer;
  bool _busy = false;
  Future<ThumbnailDto>? _thumbFuture;
  String? _resolvedAbsPath;

  MediaViewerItem? get _current =>
      _items.isEmpty ? null : _items[_index.clamp(0, _items.length - 1)];

  @override
  void initState() {
    super.initState();
    _items = List<MediaViewerItem>.from(widget.items);
    _index = _items.isEmpty
        ? 0
        : widget.initialIndex.clamp(0, _items.length - 1);
    _showFilmstrip = _items.length > 1;
    _transformCtrl.addListener(_syncZoomFromMatrix);
    _refreshCurrentMedia();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _focusNode.requestFocus();
    });
  }

  @override
  void dispose() {
    _slideshowTimer?.cancel();
    _transformCtrl.removeListener(_syncZoomFromMatrix);
    _transformCtrl.dispose();
    _filmstripCtrl.dispose();
    _focusNode.dispose();
    super.dispose();
  }

  void _toggleSlideshow() {
    if (_items.length <= 1) return;
    if (_slideshowPlaying) {
      _slideshowTimer?.cancel();
      _slideshowTimer = null;
      setState(() => _slideshowPlaying = false);
    } else {
      _startSlideshowTimer();
      setState(() => _slideshowPlaying = true);
    }
    widget.onToggleSlideshow?.call();
  }

  void _startSlideshowTimer() {
    _slideshowTimer?.cancel();
    _slideshowTimer = Timer.periodic(
      Duration(seconds: _slideshowSeconds),
      (_) {
        if (!mounted || _items.length <= 1) return;
        _goNext();
      },
    );
  }

  void _setSlideshowInterval(int seconds) {
    setState(() => _slideshowSeconds = seconds);
    if (_slideshowPlaying) {
      _startSlideshowTimer();
    }
  }

  void _jumpToIndex(int nextIndex) {
    if (nextIndex < 0 || nextIndex >= _items.length || nextIndex == _index) {
      return;
    }
    setState(() {
      _index = nextIndex;
      _quarterTurns = 0;
      _transformCtrl.value = Matrix4.identity();
      _zoom = 1.0;
      _refreshCurrentMedia();
    });
    _scrollFilmstripToActive();
  }

  void _scrollFilmstripToActive() {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted || !_filmstripCtrl.hasClients) return;
      const itemExtent = 74.0;
      final target = (_index * itemExtent - 180).clamp(
        0.0,
        _filmstripCtrl.position.maxScrollExtent,
      );
      _filmstripCtrl.animateTo(
        target,
        duration: const Duration(milliseconds: 220),
        curve: Curves.easeOutCubic,
      );
    });
  }

  void _syncZoomFromMatrix() {
    final scale = _transformCtrl.value.getMaxScaleOnAxis().clamp(_minZoom, _maxZoom);
    if ((scale - _zoom).abs() > 0.01 && mounted) {
      setState(() => _zoom = scale);
    }
  }

  void _applyZoom(double target) {
    final clamped = target.clamp(_minZoom, _maxZoom);
    final matrix = Matrix4.identity()..scaleByDouble(clamped, clamped, 1.0, 1.0);
    _transformCtrl.value = matrix;
    setState(() => _zoom = clamped);
  }

  void _zoomFit() {
    _transformCtrl.value = Matrix4.identity();
    setState(() => _zoom = 1.0);
    widget.onZoomFit?.call();
  }

  void _zoomIn() {
    _applyZoom(_zoom + 0.25);
    widget.onZoomIn?.call();
  }

  void _zoomOut() {
    _applyZoom(_zoom - 0.25);
    widget.onZoomOut?.call();
  }

  void _toggleFullscreen() {
    setState(() => _fullscreen = !_fullscreen);
    widget.onToggleFullscreen?.call();
  }

  void _handleEscape() {
    if (_fullscreen) {
      setState(() => _fullscreen = false);
      widget.onToggleFullscreen?.call();
    } else {
      widget.onClose?.call();
    }
  }

  void _refreshCurrentMedia() {
    final item = _current;
    final targetId = item?.fileId;
    _resolvedAbsPath = item?.absPath;
    if (item != null && widget.repository.isEngineLinked) {
      final fut = ThumbnailLookupCache.getOrFetch(
        widget.repository,
        item.fileId,
        maxPx: 1200,
      );
      _thumbFuture = fut;
      fut.then((dto) {
        if (!mounted || _current?.fileId != targetId) return;
        if (_resolvedAbsPath == null && dto.sourcePath.isNotEmpty) {
          setState(() => _resolvedAbsPath = dto.sourcePath);
        }
      }).catchError((_) {});
    } else {
      _thumbFuture = null;
    }
  }

  void _goPrev() {
    if (_items.length <= 1) return;
    _jumpToIndex((_index - 1 + _items.length) % _items.length);
  }

  void _goNext() {
    if (_items.length <= 1) return;
    _jumpToIndex((_index + 1) % _items.length);
  }

  void _rotateRight() {
    setState(() => _quarterTurns = (_quarterTurns + 1) % 4);
  }

  String _copyablePath(MediaViewerItem item) {
    final abs = _resolvedAbsPath;
    if (abs != null && abs.isNotEmpty) return abs;
    return '${item.rootId}/${item.relPath}';
  }

  Future<void> _copyAsPath(MediaViewerItem item) async {
    await Clipboard.setData(ClipboardData(text: _copyablePath(item)));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('Copied path: ${item.displayName}')),
    );
  }

  Future<void> _handleShare(MediaViewerItem item) async {
    if (widget.onShare != null) {
      widget.onShare!(item);
      return;
    }
    await _copyAsPath(item);
  }

  Future<void> _handlePrint(MediaViewerItem item) async {
    if (widget.onPrint != null) {
      widget.onPrint!(item);
      return;
    }
    final abs = _resolvedAbsPath ?? '';
    final err = await printImageFile(abs);
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          err ?? 'Sent "${item.displayName}" to the system print dialog.',
        ),
      ),
    );
  }

  Future<void> _handleOpenWith(MediaViewerItem item) async {
    final abs = _resolvedAbsPath;
    if (abs == null || abs.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Local file path unavailable for external launch.'),
        ),
      );
      return;
    }
    final err = await openFileWithSystemApp(abs);
    if (!mounted || err == null) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(err)));
  }

  Future<void> _handleOpenLocation(MediaViewerItem item) async {
    final abs = _resolvedAbsPath;
    if (abs == null || abs.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Local file path unavailable for folder reveal.'),
        ),
      );
      return;
    }
    final err = await revealFileInExplorer(abs);
    if (!mounted || err == null) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(err)));
  }

  Future<void> _confirmDelete(MediaViewerItem item) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Move to Recycle Bin?'),
        content: Text(
          'Move "${item.displayName}" to the recoverable NEXUS Trash folder?',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            key: const ValueKey('mv-delete-confirm'),
            onPressed: () => Navigator.of(ctx).pop(true),
            child: const Text('Move to Bin'),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;
    setState(() => _busy = true);
    try {
      final token = 'APPROVE-CLEANUP:${DateTime.now().millisecondsSinceEpoch}';
      await widget.repository.executeApprovedCleanup(
        fileIds: [item.fileId],
        mode: CleanupMode.recycleBin,
        approvalToken: token,
      );
      if (!mounted) return;
      widget.onItemDeleted?.call(item.fileId);
      setState(() {
        _busy = false;
        _items.removeAt(_index);
        if (_items.isEmpty) {
          widget.onClose?.call();
          return;
        }
        if (_index >= _items.length) _index = _items.length - 1;
        _quarterTurns = 0;
        _refreshCurrentMedia();
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Delete failed: $e')),
      );
    }
  }

  Future<void> _openScanText(MediaViewerItem item) async {
    if (widget.onScanText != null) {
      widget.onScanText!(item);
      return;
    }
    await showScanTextSheet(
      context,
      repository: widget.repository,
      item: item,
    );
  }

  void _handleMoreAction(String action, MediaViewerItem item) {
    switch (action) {
      case 'copy_path':
        _copyAsPath(item);
      case 'open_location':
        _handleOpenLocation(item);
      case 'open_with':
        _handleOpenWith(item);
      case 'edit':
        widget.onEdit?.call(item);
      case 'print':
        _handlePrint(item);
      case 'share':
        _handleShare(item);
      case 'scan_text':
        _openScanText(item);
      case 'visual_search':
        widget.onVisualSearch?.call(item);
      case 'info':
        _toggleInfo();
      case 'fullscreen':
        _toggleFullscreen();
    }
  }

  Future<void> _openEditStudio(MediaViewerItem item) async {
    if (widget.onEdit != null) {
      widget.onEdit!(item);
      return;
    }
    final saved = await showImageEditStudio(
      context,
      item: item,
      resolvedAbsPath: _resolvedAbsPath,
    );
    if (!mounted || saved == null) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('Saved edited copy: $saved')),
    );
  }

  void _toggleInfo() {
    final item = _current;
    final width = MediaQuery.of(context).size.width;
    if (width < 800 && item != null) {
      showModalBottomSheet<void>(
        context: context,
        isScrollControlled: true,
        backgroundColor: const Color(0xFF141820),
        builder: (ctx) => SizedBox(
          height: MediaQuery.of(ctx).size.height * 0.72,
          child: MediaInfoPanel(
            item: item,
            roots: widget.roots,
            repository: widget.repository,
            resolvedAbsPath: _resolvedAbsPath,
            onClose: () => Navigator.of(ctx).pop(),
            onResizeImage: () => _openEditStudio(item),
            onCopyPath: () => _copyAsPath(item),
            onVisualSearch: widget.onVisualSearch != null
                ? () => widget.onVisualSearch!(item)
                : null,
            onOpenLocation: () => _handleOpenLocation(item),
            onRenamed: _handleRenamed,
          ),
        ),
      );
      widget.onToggleInfo?.call();
      return;
    }
    setState(() => _showInfo = !_showInfo);
    widget.onToggleInfo?.call();
  }

  void _handleRenamed(String newName) {
    final item = _current;
    if (item == null) return;
    final lastSlash = item.relPath.lastIndexOf('/');
    final dirPrefix =
        lastSlash >= 0 ? item.relPath.substring(0, lastSlash + 1) : '';
    final newRel = '$dirPrefix$newName';
    final dot = newName.lastIndexOf('.');
    final newExt = dot >= 0 ? newName.substring(dot + 1).toLowerCase() : item.ext;
    setState(() {
      _items[_index] = MediaViewerItem(
        fileId: item.fileId,
        rootId: item.rootId,
        relPath: newRel,
        displayName: newName,
        ext: newExt,
        sizeBytes: item.sizeBytes,
        mtimeMs: item.mtimeMs,
        width: item.width,
        height: item.height,
        absPath: item.absPath,
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    final item = _current;
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;

    if (item == null) {
      return Material(
        color: const Color(0xFF090C10),
        child: Center(
          child: TextButton(
            onPressed: widget.onClose,
            child: const Text('Close viewer'),
          ),
        ),
      );
    }

    return CallbackShortcuts(
      bindings: <ShortcutActivator, VoidCallback>{
        const SingleActivator(LogicalKeyboardKey.arrowLeft): _goPrev,
        const SingleActivator(LogicalKeyboardKey.arrowRight): _goNext,
        const SingleActivator(LogicalKeyboardKey.escape): _handleEscape,
        const SingleActivator(LogicalKeyboardKey.keyR): _rotateRight,
        const SingleActivator(LogicalKeyboardKey.keyI): _toggleInfo,
        const SingleActivator(LogicalKeyboardKey.keyF): _toggleFullscreen,
        const SingleActivator(LogicalKeyboardKey.space): _toggleSlideshow,
        const SingleActivator(LogicalKeyboardKey.equal): _zoomIn,
        const SingleActivator(LogicalKeyboardKey.minus): _zoomOut,
        const SingleActivator(LogicalKeyboardKey.digit0): _zoomFit,
      },
      child: Focus(
        focusNode: _focusNode,
        autofocus: true,
        child: Material(
          color: const Color(0xFF0B0E14),
          child: LayoutBuilder(
            builder: (context, constraints) {
              final isCompact = constraints.maxWidth < 640;
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  // Top Toolbar (hidden in Fullscreen mode).
                  if (!_fullscreen)
                  SafeArea(
                    bottom: false,
                    child: Container(
                      key: const ValueKey('mv-top-toolbar'),
                      height: 52,
                      padding: const EdgeInsets.symmetric(horizontal: 10),
                      decoration: BoxDecoration(
                        color: const Color(0xFF141820),
                        border: Border(
                          bottom: BorderSide(color: surfaces.hairline),
                        ),
                      ),
                      child: Row(
                        children: [
                          FilledButton.tonalIcon(
                            key: const ValueKey('mv-edit-btn'),
                            style: FilledButton.styleFrom(
                              visualDensity: VisualDensity.compact,
                              padding: const EdgeInsets.symmetric(
                                horizontal: 12,
                                vertical: 8,
                              ),
                            ),
                            onPressed: _busy ? null : () => _openEditStudio(item),
                            icon: const Icon(Icons.edit_outlined, size: 16),
                            label: Text(isCompact ? '' : 'Edit'),
                          ),
                          const SizedBox(width: 4),
                          IconButton(
                            key: const ValueKey('mv-rotate-btn'),
                            tooltip: 'Rotate (R)',
                            icon: const Icon(
                              Icons.rotate_right_rounded,
                              size: 20,
                            ),
                            onPressed: _rotateRight,
                          ),
                          IconButton(
                            key: const ValueKey('mv-delete-btn'),
                            tooltip: 'Move to Bin',
                            icon: const Icon(
                              Icons.delete_outline_rounded,
                              size: 20,
                            ),
                            onPressed: _busy ? null : () => _confirmDelete(item),
                          ),
                          if (!isCompact) ...[
                            IconButton(
                              key: const ValueKey('mv-print-btn'),
                              tooltip: 'Print',
                              icon: const Icon(Icons.print_outlined, size: 20),
                              onPressed: () => _handlePrint(item),
                            ),
                            IconButton(
                              key: const ValueKey('mv-share-btn'),
                              tooltip: 'Share / Copy path',
                              icon: const Icon(Icons.share_outlined, size: 20),
                              onPressed: () => _handleShare(item),
                            ),
                          ],
                          PopupMenuButton<String>(
                            key: const ValueKey('mv-more-menu'),
                            tooltip: 'More options',
                            icon: const Icon(Icons.more_horiz_rounded),
                            onSelected: (a) => _handleMoreAction(a, item),
                            itemBuilder: (_) => [
                              if (isCompact) ...const [
                                PopupMenuItem(
                                  value: 'print',
                                  child: Text('Print'),
                                ),
                                PopupMenuItem(
                                  value: 'share',
                                  child: Text('Share'),
                                ),
                                PopupMenuDivider(),
                              ],
                              const PopupMenuItem(
                                value: 'copy_path',
                                child: Text('Copy as path'),
                              ),
                              const PopupMenuItem(
                                value: 'open_location',
                                child: Text('Open location'),
                              ),
                              const PopupMenuItem(
                                value: 'open_with',
                                child: Text('Open with...'),
                              ),
                              const PopupMenuDivider(),
                              if (PlatformCapabilityProfile.current()
                                      .supportsCliOcr ||
                                  widget.onScanText != null)
                                const PopupMenuItem(
                                  value: 'scan_text',
                                  child: Text('Scan text (OCR)'),
                                ),
                              if (PlatformCapabilityProfile.current()
                                      .isDesktopHost ||
                                  widget.onVisualSearch != null)
                                const PopupMenuItem(
                                  value: 'visual_search',
                                  child: Text('Visual search'),
                                ),
                              const PopupMenuItem(
                                value: 'info',
                                child: Text('File info (I)'),
                              ),
                              const PopupMenuItem(
                                value: 'fullscreen',
                                child: Text('Fullscreen (F)'),
                              ),
                            ],
                          ),
                          Expanded(
                            child: Center(
                              child: Text(
                                item.displayName,
                                key: const ValueKey('mv-title'),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: Theme.of(context)
                                    .textTheme
                                    .bodyMedium
                                    ?.copyWith(fontWeight: FontWeight.w500),
                              ),
                            ),
                          ),
                          if (!isCompact)
                            TextButton.icon(
                              key: const ValueKey('mv-open-with-btn'),
                              onPressed: () => _handleOpenWith(item),
                              icon: const Icon(
                                Icons.open_in_new_rounded,
                                size: 16,
                              ),
                              label: const Text('Open with'),
                            ),
                          IconButton(
                            key: const ValueKey('mv-close-btn'),
                            tooltip: 'Close (Esc)',
                            icon: const Icon(Icons.close_rounded, size: 20),
                            onPressed: widget.onClose,
                          ),
                        ],
                      ),
                    ),
                  ),
                  if (_busy) const LinearProgressIndicator(minHeight: 2),
                  if (_slideshowPlaying)
                    const LinearProgressIndicator(
                      key: ValueKey('mv-slideshow-indicator'),
                      minHeight: 2,
                      color: Color(0xFF38BDF8),
                      backgroundColor: Colors.transparent,
                    ),
                  // Main interactive zoomable stage + optional docked right Info panel.
                  Expanded(
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Expanded(
                          child: Stack(
                            fit: StackFit.expand,
                            children: [
                              GestureDetector(
                                onDoubleTap: () =>
                                    _zoom > 1.05 ? _zoomFit() : _applyZoom(2.0),
                                child: InteractiveViewer(
                                  transformationController: _transformCtrl,
                                  minScale: _minZoom,
                                  maxScale: _maxZoom,
                                  boundaryMargin: const EdgeInsets.all(80),
                                  child: Center(
                                    child: RotatedBox(
                                      key: ValueKey(
                                        'mv-rotated-stage-${item.fileId}-$_quarterTurns',
                                      ),
                                      quarterTurns: _quarterTurns,
                                      child: _buildStageContent(item, scheme),
                                    ),
                                  ),
                                ),
                              ),
                              if (_fullscreen)
                                Positioned(
                                  top: 12,
                                  right: 12,
                                  child: SafeArea(
                                    child: Material(
                                      color: Colors.black.withValues(alpha: 0.55),
                                      shape: const CircleBorder(),
                                      child: IconButton(
                                        key: const ValueKey('mv-exit-fullscreen-btn'),
                                        tooltip: 'Exit fullscreen (Esc / F)',
                                        icon: const Icon(
                                          Icons.close_fullscreen_rounded,
                                          color: Colors.white,
                                        ),
                                        onPressed: _toggleFullscreen,
                                      ),
                                    ),
                                  ),
                                ),
                              if (_items.length > 1) ...[
                                Positioned(
                                  left: 12,
                                  top: 0,
                                  bottom: 0,
                                  child: Center(
                                    child: _StageNavButton(
                                      key: const ValueKey('mv-prev-btn'),
                                      icon: Icons.chevron_left_rounded,
                                      tooltip: 'Previous (←)',
                                      onPressed: _goPrev,
                                    ),
                                  ),
                                ),
                                Positioned(
                                  right: 12,
                                  top: 0,
                                  bottom: 0,
                                  child: Center(
                                    child: _StageNavButton(
                                      key: const ValueKey('mv-next-btn'),
                                      icon: Icons.chevron_right_rounded,
                                      tooltip: 'Next (→)',
                                      onPressed: _goNext,
                                    ),
                                  ),
                                ),
                              ],
                            ],
                          ),
                        ),
                        if (_showInfo &&
                            !_fullscreen &&
                            constraints.maxWidth >= 800)
                          MediaInfoPanel(
                            item: item,
                            roots: widget.roots,
                            repository: widget.repository,
                            resolvedAbsPath: _resolvedAbsPath,
                            onClose: () => setState(() => _showInfo = false),
                            onResizeImage: () => _openEditStudio(item),
                            onCopyPath: () => _copyAsPath(item),
                            onVisualSearch: widget.onVisualSearch != null
                                ? () => widget.onVisualSearch!(item)
                                : null,
                            onOpenLocation: () => _handleOpenLocation(item),
                            onRenamed: _handleRenamed,
                          ),
                      ],
                    ),
                  ),
                  // Collapsible horizontal Filmstrip ribbon (hidden in Fullscreen mode).
                  if (!_fullscreen && _showFilmstrip && _items.length > 1)
                    Container(
                      key: const ValueKey('mv-filmstrip-strip'),
                      height: 76,
                      padding: const EdgeInsets.symmetric(vertical: 8),
                      decoration: BoxDecoration(
                        color: const Color(0xFF10141B),
                        border: Border(
                          top: BorderSide(color: surfaces.hairline),
                        ),
                      ),
                      child: Scrollbar(
                        controller: _filmstripCtrl,
                        thumbVisibility: false,
                        child: ListView.separated(
                          controller: _filmstripCtrl,
                          scrollDirection: Axis.horizontal,
                          padding: const EdgeInsets.symmetric(horizontal: 12),
                          itemCount: _items.length,
                          separatorBuilder: (_, _) => const SizedBox(width: 8),
                          itemBuilder: (context, i) {
                            final thumbItem = _items[i];
                            final active = i == _index;
                            return _FilmstripThumb(
                              key: ValueKey('mv-filmstrip-item-$i'),
                              item: thumbItem,
                              active: active,
                              repository: widget.repository,
                              onTap: () => _jumpToIndex(i),
                            );
                          },
                        ),
                      ),
                    ),
                  // Bottom status + zoom controls bar (hidden in Fullscreen mode).
                  if (!_fullscreen)
                  SafeArea(
                    top: false,
                    child: Container(
                      key: const ValueKey('mv-bottom-bar'),
                      height: 46,
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: const Color(0xFF141820),
                        border: Border(
                          top: BorderSide(color: surfaces.hairline),
                        ),
                      ),
                      child: Row(
                        children: [
                          if (_items.length > 1) ...[
                            IconButton(
                              key: const ValueKey('mv-filmstrip-btn'),
                              tooltip: _showFilmstrip
                                  ? 'Hide filmstrip'
                                  : 'Show filmstrip',
                              iconSize: 18,
                              padding: EdgeInsets.zero,
                              constraints: const BoxConstraints(
                                minWidth: 34,
                                minHeight: 34,
                              ),
                              color: _showFilmstrip
                                  ? const Color(0xFF38BDF8)
                                  : scheme.onSurfaceVariant,
                              icon: const Icon(Icons.view_carousel_outlined),
                              onPressed: () => setState(
                                () => _showFilmstrip = !_showFilmstrip,
                              ),
                            ),
                            IconButton(
                              key: const ValueKey('mv-slideshow-btn'),
                              tooltip: _slideshowPlaying
                                  ? 'Pause slideshow (Space)'
                                  : 'Start slideshow (Space)',
                              iconSize: 18,
                              padding: EdgeInsets.zero,
                              constraints: const BoxConstraints(
                                minWidth: 34,
                                minHeight: 34,
                              ),
                              color: _slideshowPlaying
                                  ? const Color(0xFF38BDF8)
                                  : scheme.onSurfaceVariant,
                              icon: Icon(
                                _slideshowPlaying
                                    ? Icons.pause_circle_outline_rounded
                                    : Icons.slideshow_outlined,
                              ),
                              onPressed: _toggleSlideshow,
                            ),
                            if (!isCompact)
                              PopupMenuButton<int>(
                                key: const ValueKey('mv-slideshow-interval-btn'),
                                tooltip: 'Slideshow interval',
                                onSelected: _setSlideshowInterval,
                                itemBuilder: (_) => const [
                                  PopupMenuItem(value: 3, child: Text('3s')),
                                  PopupMenuItem(value: 5, child: Text('5s')),
                                  PopupMenuItem(value: 8, child: Text('8s')),
                                ],
                                child: Padding(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 4,
                                  ),
                                  child: Text(
                                    '${_slideshowSeconds}s',
                                    style: Theme.of(context)
                                        .textTheme
                                        .labelSmall
                                        ?.copyWith(
                                          color: scheme.onSurfaceVariant,
                                        ),
                                  ),
                                ),
                              ),
                            const SizedBox(width: 4),
                          ],
                          if (!isCompact) ...[
                            Text(
                              item.ext.toUpperCase(),
                              style: Theme.of(context)
                                  .textTheme
                                  .labelSmall
                                  ?.copyWith(fontWeight: FontWeight.w700),
                            ),
                            if (item.width != null && item.height != null) ...[
                              const SizedBox(width: 10),
                              Text(
                                '${item.width} × ${item.height}',
                                style: Theme.of(context)
                                    .textTheme
                                    .labelSmall
                                    ?.copyWith(color: scheme.onSurfaceVariant),
                              ),
                            ],
                            if (item.sizeBytes > 0) ...[
                              const SizedBox(width: 10),
                              Text(
                                formatBytes(item.sizeBytes),
                                style: Theme.of(context)
                                    .textTheme
                                    .labelSmall
                                    ?.copyWith(color: scheme.onSurfaceVariant),
                              ),
                            ],
                            const SizedBox(width: 10),
                            Text(
                              '${_index + 1} / ${_items.length}',
                              key: const ValueKey('mv-index-label'),
                              style: Theme.of(context)
                                  .textTheme
                                  .labelSmall
                                  ?.copyWith(color: scheme.onSurfaceVariant),
                            ),
                          ],
                          const Spacer(),
                          IconButton(
                            key: const ValueKey('mv-info-btn'),
                            tooltip: 'File info (I)',
                            iconSize: 18,
                            padding: EdgeInsets.zero,
                            constraints: const BoxConstraints(
                              minWidth: 34,
                              minHeight: 34,
                            ),
                            color: _showInfo
                                ? const Color(0xFF38BDF8)
                                : scheme.onSurfaceVariant,
                            icon: Icon(
                              _showInfo
                                  ? Icons.info_rounded
                                  : Icons.info_outline_rounded,
                            ),
                            onPressed: _toggleInfo,
                          ),
                          if (PlatformCapabilityProfile.current()
                                  .supportsCliOcr ||
                              widget.onScanText != null)
                            IconButton(
                              key: const ValueKey('mv-scan-text-btn'),
                              tooltip: 'Scan text (OCR)',
                              iconSize: 18,
                              padding: EdgeInsets.zero,
                              constraints: const BoxConstraints(
                                minWidth: 34,
                                minHeight: 34,
                              ),
                              color: scheme.onSurfaceVariant,
                              icon: const Icon(Icons.document_scanner_outlined),
                              onPressed: () => _openScanText(item),
                            ),
                          const Spacer(),
                          IconButton(
                            key: const ValueKey('mv-zoom-fit-btn'),
                            tooltip: 'Zoom to fit (0)',
                            iconSize: 18,
                            padding: EdgeInsets.zero,
                            constraints: const BoxConstraints(
                              minWidth: 34,
                              minHeight: 34,
                            ),
                            icon: const Icon(Icons.fit_screen_outlined),
                            onPressed: _zoomFit,
                          ),
                          PopupMenuButton<double>(
                            key: const ValueKey('mv-zoom-dropdown'),
                            tooltip: 'Zoom level',
                            onSelected: (v) => v < 0 ? _zoomFit() : _applyZoom(v),
                            itemBuilder: (_) => [
                              const PopupMenuItem<double>(
                                value: -1,
                                child: Text('Fit'),
                              ),
                              for (final p in _zoomPresets)
                                PopupMenuItem<double>(
                                  value: p,
                                  child: Text('${(p * 100).round()}%'),
                                ),
                            ],
                            child: Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 8,
                                vertical: 4,
                              ),
                              decoration: BoxDecoration(
                                borderRadius: BorderRadius.circular(6),
                                border: Border.all(color: surfaces.hairline),
                              ),
                              child: Row(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  Text(
                                    '${(_zoom * 100).round()}%',
                                    key: const ValueKey('mv-zoom-percent'),
                                    style:
                                        Theme.of(context).textTheme.labelSmall,
                                  ),
                                  const Icon(Icons.arrow_drop_down, size: 16),
                                ],
                              ),
                            ),
                          ),
                          if (!isCompact) ...[
                            IconButton(
                              key: const ValueKey('mv-zoom-out-btn'),
                              tooltip: 'Zoom out (−)',
                              iconSize: 18,
                              visualDensity: VisualDensity.compact,
                              icon: const Icon(Icons.zoom_out_rounded),
                              onPressed: _zoom <= _minZoom ? null : _zoomOut,
                            ),
                            SizedBox(
                              width: 110,
                              child: Slider(
                                key: const ValueKey('mv-zoom-slider'),
                                min: _minZoom,
                                max: _maxZoom,
                                value: _zoom.clamp(_minZoom, _maxZoom),
                                onChanged: _applyZoom,
                              ),
                            ),
                            IconButton(
                              key: const ValueKey('mv-zoom-in-btn'),
                              tooltip: 'Zoom in (+)',
                              iconSize: 18,
                              visualDensity: VisualDensity.compact,
                              icon: const Icon(Icons.zoom_in_rounded),
                              onPressed: _zoom >= _maxZoom ? null : _zoomIn,
                            ),
                          ],
                          IconButton(
                            key: const ValueKey('mv-fullscreen-btn'),
                            tooltip: 'Fullscreen (F)',
                            iconSize: 18,
                            visualDensity: VisualDensity.compact,
                            icon: const Icon(Icons.open_in_full_rounded),
                            onPressed: _toggleFullscreen,
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              );
            },
          ),
        ),
      ),
    );
  }

  Widget _buildStageContent(MediaViewerItem item, ColorScheme scheme) {
    final abs = _resolvedAbsPath;
    if (abs != null && abs.isNotEmpty) {
      return LocalImagePreview(absPath: abs);
    }
    final fallback = Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(Icons.image_outlined, size: 64, color: scheme.onSurfaceVariant),
        const SizedBox(height: 10),
        Text(
          item.displayName,
          style: TextStyle(color: scheme.onSurfaceVariant),
        ),
      ],
    );
    if (_thumbFuture == null) return fallback;
    return FutureBuilder<ThumbnailDto>(
      future: _thumbFuture,
      builder: (context, snap) {
        final dto = snap.data;
        final path = dto?.resolvedDisplayPath ?? dto?.sourcePath;
        if (dto == null ||
            dto.kind == 'unavailable' ||
            path == null ||
            path.isEmpty) {
          return fallback;
        }
        return LocalImagePreview(absPath: path);
      },
    );
  }
}

class _StageNavButton extends StatelessWidget {
  const _StageNavButton({
    super.key,
    required this.icon,
    required this.tooltip,
    required this.onPressed,
  });

  final IconData icon;
  final String tooltip;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Material(
      color: Colors.black.withValues(alpha: 0.48),
      shape: const CircleBorder(),
      child: IconButton(
        tooltip: tooltip,
        icon: Icon(icon, size: 28, color: Colors.white),
        onPressed: onPressed,
      ),
    );
  }
}

class _FilmstripThumb extends StatefulWidget {
  const _FilmstripThumb({
    super.key,
    required this.item,
    required this.active,
    required this.repository,
    required this.onTap,
  });

  final MediaViewerItem item;
  final bool active;
  final NexusEngineRepository repository;
  final VoidCallback onTap;

  @override
  State<_FilmstripThumb> createState() => _FilmstripThumbState();
}

class _FilmstripThumbState extends State<_FilmstripThumb> {
  Future<ThumbnailDto>? _future;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(covariant _FilmstripThumb oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.item.fileId != widget.item.fileId) {
      _load();
    }
  }

  void _load() {
    if (widget.repository.isEngineLinked) {
      _future = ThumbnailLookupCache.getOrFetch(
        widget.repository,
        widget.item.fileId,
        maxPx: 140,
      );
    } else {
      _future = null;
    }
  }

  @override
  Widget build(BuildContext context) {
    final fallback = ColoredBox(
      color: const Color(0xFF1A222E),
      child: Center(
        child: Text(
          widget.item.ext.toUpperCase(),
          style: Theme.of(context).textTheme.labelSmall?.copyWith(fontSize: 10),
        ),
      ),
    );
    return GestureDetector(
      onTap: widget.onTap,
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 140),
        width: 66,
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(6),
          border: Border.all(
            color: widget.active
                ? const Color(0xFF38BDF8)
                : Colors.white.withValues(alpha: 0.14),
            width: widget.active ? 2.4 : 1,
          ),
        ),
        clipBehavior: Clip.antiAlias,
        child: _future == null
            ? fallback
            : FutureBuilder<ThumbnailDto>(
                future: _future,
                builder: (context, snap) {
                  final path = snap.data?.resolvedDisplayPath;
                  if (path == null) {
                    return fallback;
                  }
                  return buildScaledThumbImage(
                    path: path,
                    cacheWidth: 140,
                    fallback: fallback,
                  );
                },
              ),
      ),
    );
  }
}
