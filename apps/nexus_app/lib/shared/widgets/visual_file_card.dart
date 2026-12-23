import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../features/views/connected_views.dart' show formatBytes;
import 'scaled_thumb_image.dart';
import 'tag_album_sheet.dart';
import 'waveform_preview_painter.dart';

/// Visual 16:10 file card with thumbnail/poster cover, extension pill, file size,
/// friendly folder badge, and hover quick-actions (`Subphase 3.1.2`).
class VisualFileCard extends StatefulWidget {
  const VisualFileCard({
    super.key,
    required this.hit,
    required this.roots,
    required this.repository,
    required this.onPreview,
    this.onEdit,
    this.icon = Icons.description_outlined,
  });

  final RichSearchHitDto hit;
  final List<RootDto> roots;
  final NexusEngineRepository repository;
  final VoidCallback onPreview;
  final VoidCallback? onEdit;
  final IconData icon;

  @override
  State<VisualFileCard> createState() => _VisualFileCardState();
}

class _VisualFileCardState extends State<VisualFileCard> {
  bool _hovered = false;
  bool _inlinePlaying = false;
  ThumbnailDto? _thumb;
  MediaIntelligenceDto? _mediaIntel;
  bool _requested = false;

  static const Set<String> _thumbCandidateExts = {
    'png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'pdf', 'mp4', 'mov', 'mkv', 'webm',
  };
  static const Set<String> _audioExts = {
    'wav', 'mp3', 'flac', 'ogg', 'm4a', 'aac', 'opus',
  };
  static const Set<String> _videoExts = {
    'mp4', 'mov', 'mkv', 'webm', 'avi', 'm4v',
  };

  bool get _isAudio => _audioExts.contains(widget.hit.ext.toLowerCase());
  bool get _isVideo => _videoExts.contains(widget.hit.ext.toLowerCase());

  @override
  void initState() {
    super.initState();
    _maybeFetchThumb();
  }

  @override
  void didUpdateWidget(covariant VisualFileCard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.hit.fileId != widget.hit.fileId) {
      _thumb = null;
      _mediaIntel = null;
      _inlinePlaying = false;
      _requested = false;
      _maybeFetchThumb();
    }
  }

  Future<void> _maybeFetchThumb() async {
    if (_requested || !widget.repository.isEngineLinked) return;
    final ext = widget.hit.ext.toLowerCase();
    final wantsThumb = _thumbCandidateExts.contains(ext);
    final wantsIntel = _audioExts.contains(ext) || _videoExts.contains(ext);
    if (!wantsThumb && !wantsIntel) return;
    _requested = true;
    if (wantsThumb) {
      try {
        final desc = await widget.repository.getOrGenerateThumbnail(
          widget.hit.fileId,
          maxPx: 320,
        );
        if (mounted) {
          setState(() => _thumb = desc);
        }
      } catch (_) {
        // Keep clean icon/poster cover fallback silently on thumbnail lookup error.
      }
    }
    if (wantsIntel) {
      try {
        final intel = await widget.repository.getMediaIntelligence(
          widget.hit.fileId,
        );
        if (mounted) {
          setState(() => _mediaIntel = intel);
        }
      } catch (_) {
        // Keep clean metadata poster silently when header cannot be inspected.
      }
    }
  }

  String _formatDuration(int ms) {
    final totalSec = (ms ~/ 1000).clamp(0, 99 * 3600);
    final hours = totalSec ~/ 3600;
    final mins = (totalSec % 3600) ~/ 60;
    final secs = totalSec % 60;
    if (hours > 0) {
      return '$hours:${mins.toString().padLeft(2, '0')}:${secs.toString().padLeft(2, '0')}';
    }
    return '${mins.toString().padLeft(2, '0')}:${secs.toString().padLeft(2, '0')}';
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final extUpper = widget.hit.ext.isEmpty
        ? 'FILE'
        : widget.hit.ext.toUpperCase();
    final folderLabel = formatFriendlyRootLabel(widget.hit.rootId, widget.roots);

    final fallbackCover = Container(
      decoration: BoxDecoration(
        gradient: LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [
            surfaces.elevated,
            Color.alphaBlend(
              surfaces.accentPrimary.withValues(alpha: 0.10),
              surfaces.surface,
            ),
          ],
        ),
      ),
      child: Center(
        child: Icon(
          widget.icon,
          size: 38,
          color: surfaces.accentPrimary.withValues(alpha: 0.85),
        ),
      ),
    );

    final thumb = _thumb;
    final intel = _mediaIntel;
    final durationMs = intel?.durationMs ?? thumb?.durationMs;
    final sceneCount = intel?.sceneBoundaries.length ?? 0;

    Widget cover = fallbackCover;
    if (_isAudio) {
      cover = Container(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: Alignment.topLeft,
            end: Alignment.bottomRight,
            colors: [
              surfaces.elevated,
              Color.alphaBlend(
                surfaces.accentSecondary.withValues(alpha: 0.12),
                surfaces.surface,
              ),
            ],
          ),
        ),
        padding: const EdgeInsets.symmetric(horizontal: 10),
        child: Center(
          child: Row(
            children: [
              IconButton.filledTonal(
                key: ValueKey('audio-play-toggle-${widget.hit.fileId}'),
                tooltip: _inlinePlaying ? 'Pause' : 'Play',
                iconSize: 20,
                visualDensity: VisualDensity.compact,
                icon: Icon(
                  _inlinePlaying
                      ? Icons.pause_rounded
                      : Icons.play_arrow_rounded,
                ),
                onPressed: () {
                  setState(() => _inlinePlaying = !_inlinePlaying);
                  widget.onPreview();
                },
              ),
              const SizedBox(width: 6),
              Expanded(
                child: WaveformPreviewBar(
                  peaks: intel?.waveformPeaks ?? const [],
                  height: 54,
                ),
              ),
            ],
          ),
        ),
      );
    } else if (thumb != null) {
      if (thumb.isCached) {
        cover = buildScaledThumbImage(
          path: thumb.cachePath,
          cacheWidth: 320,
          fallback: fallbackCover,
        );
      } else if (thumb.isImageSource) {
        cover = buildScaledThumbImage(
          path: thumb.sourcePath,
          cacheWidth: 320,
          fallback: fallbackCover,
        );
      }
    }

    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hovered = true),
      onExit: (_) => setState(() => _hovered = false),
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 140),
        curve: Curves.easeOutCubic,
        decoration: BoxDecoration(
          color: surfaces.surface,
          borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
          border: Border.all(
            color: _hovered
                ? surfaces.accentPrimary.withValues(alpha: 0.5)
                : surfaces.hairline,
          ),
          boxShadow: _hovered
              ? [
                  BoxShadow(
                    color: surfaces.accentPrimary.withValues(alpha: 0.14),
                    blurRadius: 14,
                    spreadRadius: -3,
                    offset: const Offset(0, 4),
                  ),
                ]
              : const [],
        ),
        clipBehavior: Clip.antiAlias,
        child: Material(
          type: MaterialType.transparency,
          child: InkWell(
            onTap: widget.onPreview,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                AspectRatio(
                  aspectRatio: 16 / 10,
                  child: Stack(
                    fit: StackFit.expand,
                    children: [
                      cover,
                      Positioned(
                        top: 8,
                        left: 8,
                        child: Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 7,
                            vertical: 2,
                          ),
                          decoration: BoxDecoration(
                            color: Colors.black.withValues(alpha: 0.64),
                            borderRadius: BorderRadius.circular(6),
                            border: Border.all(
                              color: Colors.white.withValues(alpha: 0.14),
                            ),
                          ),
                          child: Text(
                            extUpper,
                            style: const TextStyle(
                              color: Colors.white,
                              fontSize: 10,
                              fontWeight: FontWeight.w700,
                              letterSpacing: 0.5,
                            ),
                          ),
                        ),
                      ),
                      if (_isVideo && (durationMs != null || sceneCount > 0))
                        Positioned(
                          top: 8,
                          right: 8,
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              if (sceneCount > 0)
                                Padding(
                                  padding: const EdgeInsets.only(right: 4),
                                  child: Container(
                                    key: ValueKey('video-scenes-${widget.hit.fileId}'),
                                    padding: const EdgeInsets.symmetric(
                                      horizontal: 6,
                                      vertical: 2,
                                    ),
                                    decoration: BoxDecoration(
                                      color: Colors.black.withValues(alpha: 0.68),
                                      borderRadius: BorderRadius.circular(6),
                                    ),
                                    child: Text(
                                      '$sceneCount scenes',
                                      style: const TextStyle(
                                        color: Colors.white,
                                        fontSize: 10,
                                        fontWeight: FontWeight.w600,
                                      ),
                                    ),
                                  ),
                                ),
                              if (durationMs != null)
                                Container(
                                  key: ValueKey('video-duration-${widget.hit.fileId}'),
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 6,
                                    vertical: 2,
                                  ),
                                  decoration: BoxDecoration(
                                    color: Colors.black.withValues(alpha: 0.68),
                                    borderRadius: BorderRadius.circular(6),
                                  ),
                                  child: Text(
                                    _formatDuration(durationMs),
                                    style: const TextStyle(
                                      color: Colors.white,
                                      fontSize: 10,
                                      fontWeight: FontWeight.w600,
                                    ),
                                  ),
                                ),
                            ],
                          ),
                        ),
                      if (_hovered)
                        Positioned(
                          right: 6,
                          bottom: 6,
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              _hoverActionBtn(
                                tooltip: 'Preview',
                                icon: Icons.visibility_outlined,
                                onPressed: widget.onPreview,
                              ),
                              if (widget.repository.isEngineLinked) ...[
                                const SizedBox(width: 4),
                                _hoverActionBtn(
                                  tooltip: 'Tags & Albums',
                                  icon: Icons.label_outline,
                                  onPressed: () => showTagAlbumSheet(
                                    context,
                                    repository: widget.repository,
                                    fileId: widget.hit.fileId,
                                    displayName: widget.hit.displayName,
                                  ),
                                ),
                              ],
                              if (widget.onEdit != null) ...[
                                const SizedBox(width: 4),
                                _hoverActionBtn(
                                  tooltip: 'Edit',
                                  icon: Icons.edit_note_outlined,
                                  onPressed: widget.onEdit!,
                                ),
                              ],
                            ],
                          ),
                        ),
                    ],
                  ),
                ),
                Expanded(
                  child: Padding(
                    padding: const EdgeInsets.fromLTRB(10, 8, 10, 8),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          widget.hit.displayName,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(
                            fontSize: 13,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                        Row(
                          children: [
                            Expanded(
                              child: Text(
                                folderLabel,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: Theme.of(context)
                                    .textTheme
                                    .labelSmall
                                    ?.copyWith(color: scheme.onSurfaceVariant),
                              ),
                            ),
                            if (widget.hit.sizeBytes > 0) ...[
                              const SizedBox(width: 6),
                              Text(
                                formatBytes(widget.hit.sizeBytes),
                                style: Theme.of(context)
                                    .textTheme
                                    .labelSmall
                                    ?.copyWith(color: scheme.onSurfaceVariant),
                              ),
                            ],
                            if (widget.onEdit != null) ...[
                              const SizedBox(width: 4),
                              InkWell(
                                borderRadius: BorderRadius.circular(6),
                                onTap: widget.onEdit,
                                child: Padding(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 6,
                                    vertical: 2,
                                  ),
                                  child: Text(
                                    'Edit',
                                    style: Theme.of(context)
                                        .textTheme
                                        .labelSmall
                                        ?.copyWith(
                                          color: surfaces.accentPrimary,
                                          fontWeight: FontWeight.w600,
                                        ),
                                  ),
                                ),
                              ),
                            ],
                          ],
                        ),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _hoverActionBtn({
    required String tooltip,
    required IconData icon,
    required VoidCallback onPressed,
  }) {
    return Material(
      color: Colors.black.withValues(alpha: 0.72),
      borderRadius: BorderRadius.circular(8),
      child: InkWell(
        borderRadius: BorderRadius.circular(8),
        onTap: onPressed,
        child: Tooltip(
          message: tooltip,
          child: Padding(
            padding: const EdgeInsets.all(6),
            child: Icon(icon, size: 16, color: Colors.white),
          ),
        ),
      ),
    );
  }
}
