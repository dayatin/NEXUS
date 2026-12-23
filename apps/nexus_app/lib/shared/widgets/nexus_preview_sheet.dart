import 'package:flutter/material.dart';
import '../../core/bridge/open_external.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_preview_dto.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../features/views/connected_views.dart' show formatBytes;
import 'local_image_view.dart';
import 'media_player_view.dart';
import 'nexus_status_pill.dart';
import 'pdf_reader_view.dart';
import 'thumbnail_cache.dart';

const Set<String> _imagePreviewExtensions = {
  'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp',
};

const Set<String> _videoPreviewExtensions = {
  'mp4', 'mov', 'm4v', 'mkv', 'webm', 'avi', 'wmv',
};

const Set<String> _audioPreviewExtensions = {
  'mp3', 'wav', 'm4a', 'aac', 'flac', 'ogg', 'wma',
};

const Set<String> _editableTextExtensions = {
  'txt', 'md', 'markdown', 'csv', 'tsv',
};

/// Show the full-window / expandable NEXUS Preview & Reader viewer (`GA-09b`).
Future<void> showNexusFilePreview(
  BuildContext context, {
  required NexusEngineRepository repository,
  required int fileId,
  required String displayName,
  required String relPath,
  required String rootId,
  required String ext,
  int? initialPositionMs,
  int? initialPageNumber,
  String? matchReason,
  void Function(String rootId, String relPath)? onOpenInEditor,
}) {
  return showDialog<void>(
    context: context,
    useSafeArea: false,
    barrierColor: Colors.black87,
    builder: (ctx) => _NexusPreviewDialog(
      repository: repository,
      fileId: fileId,
      displayName: displayName,
      relPath: relPath,
      rootId: rootId,
      ext: ext.toLowerCase(),
      initialPositionMs: initialPositionMs,
      initialPageNumber: initialPageNumber,
      matchReason: matchReason,
      onOpenInEditor: onOpenInEditor,
    ),
  );
}

class _NexusPreviewDialog extends StatefulWidget {
  const _NexusPreviewDialog({
    required this.repository,
    required this.fileId,
    required this.displayName,
    required this.relPath,
    required this.rootId,
    required this.ext,
    this.initialPositionMs,
    this.initialPageNumber,
    this.matchReason,
    this.onOpenInEditor,
  });

  final NexusEngineRepository repository;
  final int fileId;
  final String displayName;
  final String relPath;
  final String rootId;
  final String ext;
  final int? initialPositionMs;
  final int? initialPageNumber;
  final String? matchReason;
  final void Function(String rootId, String relPath)? onOpenInEditor;

  @override
  State<_NexusPreviewDialog> createState() => _NexusPreviewDialogState();
}

class _NexusPreviewDialogState extends State<_NexusPreviewDialog> {
  bool _maximized = true;
  bool _hideHeader = false;

  @override
  Widget build(BuildContext context) {
    final size = MediaQuery.sizeOf(context);
    return Dialog(
      insetPadding: _maximized
          ? EdgeInsets.zero
          : const EdgeInsets.symmetric(horizontal: 28, vertical: 20),
      shape: _maximized
          ? const RoundedRectangleBorder()
          : RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
      clipBehavior: Clip.antiAlias,
      child: SizedBox(
        width: _maximized ? size.width : size.width * 0.92,
        height: _maximized ? size.height : size.height * 0.90,
        child: _NexusPreviewBody(
          repository: widget.repository,
          fileId: widget.fileId,
          displayName: widget.displayName,
          relPath: widget.relPath,
          rootId: widget.rootId,
          ext: widget.ext,
          initialPositionMs: widget.initialPositionMs,
          initialPageNumber: widget.initialPageNumber,
          matchReason: widget.matchReason,
          onOpenInEditor: widget.onOpenInEditor,
          maximized: _maximized,
          hideHeader: _hideHeader,
          onToggleMaximize: () => setState(() => _maximized = !_maximized),
          onToggleHeader: () => setState(() => _hideHeader = !_hideHeader),
        ),
      ),
    );
  }
}

class _NexusPreviewBody extends StatefulWidget {
  const _NexusPreviewBody({
    required this.repository,
    required this.fileId,
    required this.displayName,
    required this.relPath,
    required this.rootId,
    required this.ext,
    required this.maximized,
    required this.hideHeader,
    required this.onToggleMaximize,
    required this.onToggleHeader,
    this.initialPositionMs,
    this.initialPageNumber,
    this.matchReason,
    this.onOpenInEditor,
  });

  final NexusEngineRepository repository;
  final int fileId;
  final String displayName;
  final String relPath;
  final String rootId;
  final String ext;
  final bool maximized;
  final bool hideHeader;
  final VoidCallback onToggleMaximize;
  final VoidCallback onToggleHeader;
  final int? initialPositionMs;
  final int? initialPageNumber;
  final String? matchReason;
  final void Function(String rootId, String relPath)? onOpenInEditor;

  @override
  State<_NexusPreviewBody> createState() => _NexusPreviewBodyState();
}

class _NexusPreviewBodyState extends State<_NexusPreviewBody> {
  static const int _maxPreviewBytes = 4 * 1024 * 1024;

  bool _loading = true;
  Object? _error;
  FilePreviewDto? _preview;
  String? _absPath;
  String? _storyboardCachePath;
  String? _offlineDriveLabel;
  String? _actionMessage;
  bool _pdfTextMode = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
      _actionMessage = null;
    });
    String? offlineLabel;
    try {
      final roots = await widget.repository.listRoots();
      for (final r in roots) {
        if (r.id == widget.rootId &&
            (r.availability == Availability.offlineDrive ||
                r.availability == Availability.missing)) {
          offlineLabel = formatFriendlyRootLabel(r.id, roots);
          break;
        }
      }
    } catch (_) {
      offlineLabel = null;
    }
    String? absPath;
    try {
      absPath = await widget.repository.resolveFilePath(widget.fileId);
    } catch (_) {
      absPath = null;
    }
    String? storyboardCachePath;
    if (_videoPreviewExtensions.contains(widget.ext)) {
      try {
        final thumb = await ThumbnailLookupCache.getOrFetch(
          widget.repository,
          widget.fileId,
        );
        storyboardCachePath = thumb.cachePath;
      } catch (_) {
        storyboardCachePath = null;
      }
    }
    try {
      final preview = await widget.repository.previewFile(
        widget.fileId,
        maxBytes: _maxPreviewBytes,
      );
      if (!mounted) return;
      setState(() {
        _absPath = absPath;
        _storyboardCachePath = storyboardCachePath;
        _offlineDriveLabel = offlineLabel;
        _preview = preview;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _absPath = absPath;
        _storyboardCachePath = storyboardCachePath;
        _offlineDriveLabel = offlineLabel;
        _error = e;
        _loading = false;
      });
    }
  }

  Future<void> _openExternally() async {
    final path = _absPath;
    if (path == null) {
      setState(() => _actionMessage = 'Original file path is unavailable.');
      return;
    }
    final err = await openFileWithSystemApp(path);
    if (!mounted) return;
    setState(() {
      _actionMessage = err ?? 'Opened in default OS application.';
    });
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final canEdit = widget.onOpenInEditor != null &&
        _editableTextExtensions.contains(widget.ext);
    final isImage = _imagePreviewExtensions.contains(widget.ext);
    final isPdf = widget.ext == 'pdf';
    final isVideo = _videoPreviewExtensions.contains(widget.ext);
    final isAudio = _audioPreviewExtensions.contains(widget.ext);

    final isCompact = MediaQuery.sizeOf(context).width < 600;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (!widget.hideHeader) ...[
          SafeArea(
            key: const ValueKey('preview-header-safe-area'),
            top: widget.maximized,
            bottom: false,
            child: Padding(
              padding: EdgeInsets.fromLTRB(
                isCompact ? 12 : 18,
                10,
                isCompact ? 4 : 10,
                8,
              ),
              child: Row(
                children: [
                  Icon(
                    isImage
                        ? Icons.image_outlined
                        : isPdf
                            ? Icons.picture_as_pdf_outlined
                            : isVideo
                                ? Icons.movie_outlined
                                : isAudio
                                    ? Icons.audiotrack_outlined
                                    : Icons.preview_outlined,
                    color: scheme.primary,
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          widget.displayName,
                          style: Theme.of(context).textTheme.titleMedium,
                          overflow: TextOverflow.ellipsis,
                        ),
                        Text(
                          widget.relPath,
                          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                color: scheme.onSurfaceVariant,
                              ),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ],
                    ),
                  ),
                  if (isPdf && _absPath != null && _preview is TextFilePreviewDto)
                    Padding(
                      padding: const EdgeInsets.only(right: 6),
                      child: SegmentedButton<bool>(
                        segments: const [
                          ButtonSegment(value: false, label: Text('PDF')),
                          ButtonSegment(value: true, label: Text('Text')),
                        ],
                        selected: {_pdfTextMode},
                        onSelectionChanged: (s) =>
                            setState(() => _pdfTextMode = s.first),
                      ),
                    ),
                  if (canEdit)
                    Padding(
                      padding: const EdgeInsets.only(right: 6),
                      child: isCompact
                          ? IconButton(
                              tooltip: 'Edit',
                              icon: const Icon(Icons.edit_outlined, size: 20),
                              onPressed: () {
                                Navigator.of(context).pop();
                                widget.onOpenInEditor!(
                                  widget.rootId,
                                  widget.relPath,
                                );
                              },
                            )
                          : FilledButton.tonalIcon(
                              onPressed: () {
                                Navigator.of(context).pop();
                                widget.onOpenInEditor!(
                                  widget.rootId,
                                  widget.relPath,
                                );
                              },
                              icon: const Icon(Icons.edit_outlined, size: 18),
                              label: const Text('Edit'),
                            ),
                    ),
                  if (_absPath != null || _offlineDriveLabel != null)
                    Padding(
                      padding: EdgeInsets.only(right: isCompact ? 0 : 6),
                      child: isCompact
                          ? IconButton(
                              key: const ValueKey('preview-open-external'),
                              tooltip: 'Open externally',
                              onPressed: _offlineDriveLabel != null
                                  ? null
                                  : _openExternally,
                              icon: const Icon(Icons.open_in_new, size: 20),
                            )
                          : OutlinedButton.icon(
                              key: const ValueKey('preview-open-external'),
                              onPressed: _offlineDriveLabel != null
                                  ? null
                                  : _openExternally,
                              icon: const Icon(Icons.open_in_new, size: 18),
                              label: const Text('Open externally'),
                            ),
                    ),
                  IconButton(
                    tooltip: 'Focus mode (hide header)',
                    icon: const Icon(Icons.unfold_less),
                    onPressed: widget.onToggleHeader,
                  ),
                  if (!isCompact)
                    IconButton(
                      tooltip:
                          widget.maximized ? 'Windowed view' : 'Expand full view',
                      icon: Icon(
                        widget.maximized
                            ? Icons.close_fullscreen
                            : Icons.open_in_full,
                      ),
                      onPressed: widget.onToggleMaximize,
                    ),
                  IconButton(
                    tooltip: 'Close preview (Esc)',
                    icon: const Icon(Icons.close),
                    onPressed: () => Navigator.of(context).pop(),
                  ),
                ],
              ),
            ),
          ),
          if (_offlineDriveLabel != null)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 6),
              child: Align(
                alignment: Alignment.centerLeft,
                child: NexusStatusPill(
                  key: const ValueKey('preview-offline-badge'),
                  icon: Icons.cloud_off_outlined,
                  label: 'Offline · Plug in $_offlineDriveLabel',
                  color: Colors.amber,
                ),
              ),
            ),
          if (_actionMessage != null)
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 6),
              color: scheme.secondaryContainer,
              child: Text(
                _actionMessage!,
                style: TextStyle(color: scheme.onSecondaryContainer),
              ),
            ),
          const Divider(height: 1),
        ],
        Expanded(
          child: SafeArea(
            top: widget.hideHeader && widget.maximized,
            bottom: widget.maximized,
            child: Stack(
              children: [
                Positioned.fill(
                  child: _loading
                      ? const Center(child: CircularProgressIndicator())
                      : _buildBody(context, isImage),
                ),
                if (widget.hideHeader)
                  Positioned(
                    top: 8,
                    right: 12,
                    child: DecoratedBox(
                      decoration: BoxDecoration(
                        color: scheme.surface.withValues(alpha: 0.85),
                        borderRadius: BorderRadius.circular(24),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          IconButton(
                            tooltip: 'Show header',
                            icon: const Icon(Icons.unfold_more),
                            onPressed: widget.onToggleHeader,
                          ),
                          IconButton(
                            tooltip: 'Close preview',
                            icon: const Icon(Icons.close),
                            onPressed: () => Navigator.of(context).pop(),
                          ),
                        ],
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildBody(BuildContext context, bool isImage) {
    final scheme = Theme.of(context).colorScheme;
    final preview = _preview;

    // Full visual PDFium reader (default for PDFs; user can switch to extracted Text mode).
    if (widget.ext == 'pdf' && _absPath != null && !_pdfTextMode) {
      return PdfReaderView(
        absPath: _absPath!,
        initialPage: widget.initialPageNumber,
      );
    }

    // Native OS media playback (Windows Media Foundation / AVPlayer / ExoPlayer; zero GPL).
    final isVideo = _videoPreviewExtensions.contains(widget.ext);
    final isAudio = _audioPreviewExtensions.contains(widget.ext);
    if ((isVideo || isAudio) && _absPath != null) {
      return MediaPlayerView(
        absPath: _absPath!,
        isVideo: isVideo,
        displayName: widget.displayName,
        initialPosition: widget.initialPositionMs != null
            ? Duration(milliseconds: widget.initialPositionMs!)
            : null,
        storyboardCachePath: _storyboardCachePath,
      );
    }

    // Even if header preview failed for an image, try rendering Image.file directly when path exists.
    if (isImage && _absPath != null) {
      final header = preview is ImageHeaderPreviewDto ? preview : null;
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (header != null || (widget.matchReason != null && widget.matchReason!.isNotEmpty))
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              child: Wrap(
                spacing: 8,
                runSpacing: 6,
                children: [
                  if (widget.matchReason != null && widget.matchReason!.isNotEmpty)
                    NexusStatusPill(
                      icon: Icons.auto_awesome_outlined,
                      label: widget.matchReason!,
                      color: scheme.tertiary,
                    ),
                  if (header != null) ...[
                    NexusStatusPill(
                      icon: Icons.photo_size_select_actual_outlined,
                      label: '${header.format.toUpperCase()} · ${header.width}×${header.height}',
                      color: scheme.primary,
                    ),
                    NexusStatusPill(
                      icon: header.safeForDecode
                          ? Icons.verified_user_outlined
                          : Icons.warning_amber_outlined,
                      label: header.safeForDecode
                          ? 'EC-08 Safe dimensions'
                          : (header.warning ?? 'Large image'),
                      color: header.safeForDecode ? scheme.primary : scheme.error,
                    ),
                  ],
                ],
              ),
            ),
          Expanded(
            child: ColoredBox(
              color: scheme.surfaceContainerLowest,
              child: LocalImagePreview(absPath: _absPath!),
            ),
          ),
        ],
      );
    }

    if (_error != null) {
      final err = _error!;
      final msg = err is NexusError ? err.message : err.toString();
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.info_outline, size: 36, color: scheme.onSurfaceVariant),
              const SizedBox(height: 10),
              Text(
                'In-app preview unavailable',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 6),
              Text(msg, textAlign: TextAlign.center),
              if (_absPath != null) ...[
                const SizedBox(height: 16),
                FilledButton.icon(
                  onPressed: _openExternally,
                  icon: const Icon(Icons.open_in_new, size: 18),
                  label: const Text('Open with default OS app'),
                ),
              ],
            ],
          ),
        ),
      );
    }

    if (preview == null) {
      return const Center(child: Text('No preview content returned.'));
    }

    return switch (preview) {
      TextFilePreviewDto t => _buildTextReader(context, t),
      ImageHeaderPreviewDto img => Center(
          child: Text(
            '${img.format.toUpperCase()} · ${img.width}×${img.height}',
          ),
        ),
      PdfHeaderPreviewDto pdf => _buildPdfMeta(context, pdf),
      AudioVideoHeaderPreviewDto av => _buildAvMeta(context, av),
      ArchiveListingPreviewDto zip => _buildZipList(context, zip),
    };
  }

  Widget _buildTextReader(BuildContext context, TextFilePreviewDto t) {
    final scheme = Theme.of(context).colorScheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          child: Wrap(
            spacing: 8,
            runSpacing: 6,
            children: [
              NexusStatusPill(
                icon: Icons.text_snippet_outlined,
                label: t.mime,
                color: scheme.primary,
              ),
              if (t.untrusted)
                NexusStatusPill(
                  icon: Icons.shield_outlined,
                  label: 'Untrusted file data (FR-AI-07)',
                  color: scheme.onSurfaceVariant,
                ),
              if (t.rowCount != null)
                NexusStatusPill(
                  icon: Icons.table_rows_outlined,
                  label: '${t.rowCount} rows',
                  color: scheme.primary,
                ),
              if (t.headings.isNotEmpty)
                NexusStatusPill(
                  icon: Icons.format_list_bulleted,
                  label: '${t.headings.length} headings',
                  color: scheme.primary,
                ),
            ],
          ),
        ),
        const Divider(height: 1),
        Expanded(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(NexusTokens.spaceLg),
            child: SelectableText(
              t.text.isEmpty ? '(Empty file)' : t.text,
              style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                    fontFamily: 'monospace',
                    height: 1.45,
                  ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildPdfMeta(BuildContext context, PdfHeaderPreviewDto pdf) {
    final scheme = Theme.of(context).colorScheme;
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 6,
          children: [
            NexusStatusPill(
              icon: Icons.picture_as_pdf_outlined,
              label: 'PDF ${pdf.version}',
              color: scheme.primary,
            ),
            NexusStatusPill(
              icon: Icons.menu_book_outlined,
              label: pdf.isPageCountExact
                  ? '${pdf.estimatedPages} pages'
                  : '~${pdf.estimatedPages} pages (est.)',
              color: scheme.onSurfaceVariant,
            ),
            if (pdf.encryptedHint)
              NexusStatusPill(
                icon: Icons.lock_outline,
                label: 'Encrypted',
                color: scheme.error,
              ),
          ],
        ),
        const SizedBox(height: 16),
        Text(pdf.note),
        const SizedBox(height: 16),
        const Text(
          'Tip: Install Poppler (pdftotext) on PATH for in-app text reading, or click "Open externally" to view rendered pages.',
        ),
      ],
    );
  }

  Widget _buildAvMeta(BuildContext context, AudioVideoHeaderPreviewDto av) {
    final scheme = Theme.of(context).colorScheme;
    final durSec = av.durationMs == null
        ? null
        : (av.durationMs! / 1000).toStringAsFixed(1);
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 6,
          children: [
            NexusStatusPill(
              icon: av.mediaKind == 'video'
                  ? Icons.movie_outlined
                  : Icons.audiotrack_outlined,
              label: '${av.mediaKind.toUpperCase()} · ${av.format.toUpperCase()}',
              color: scheme.primary,
            ),
            if (durSec != null)
              NexusStatusPill(
                icon: Icons.timer_outlined,
                label: '${durSec}s',
                color: scheme.primary,
              ),
            if (av.sampleRateHz != null)
              NexusStatusPill(
                icon: Icons.graphic_eq,
                label: '${av.sampleRateHz} Hz',
                color: scheme.primary,
              ),
            if (av.channels != null)
              NexusStatusPill(
                icon: Icons.surround_sound_outlined,
                label: '${av.channels} ch',
                color: scheme.primary,
              ),
          ],
        ),
        if (av.note != null && av.note!.isNotEmpty) ...[
          const SizedBox(height: 14),
          Text(av.note!),
        ],
        const SizedBox(height: 16),
        Text(
          'Embedded audio/video playback is not bundled in this zero-GPL build. '
          'Click "Open externally" to play this file in your OS default media player.',
          style: TextStyle(color: scheme.onSurfaceVariant),
        ),
      ],
    );
  }

  Widget _buildZipList(BuildContext context, ArchiveListingPreviewDto zip) {
    final scheme = Theme.of(context).colorScheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          child: Wrap(
            spacing: 8,
            runSpacing: 6,
            children: [
              NexusStatusPill(
                icon: Icons.folder_zip_outlined,
                label:
                    '${zip.format.toUpperCase()} · ${zip.totalEntries} entries (${formatBytes(zip.totalUncompressedBytes)})',
                color: scheme.primary,
              ),
              NexusStatusPill(
                icon: Icons.shield_outlined,
                label: 'EC-09 Safe read-only listing',
                color: scheme.primary,
              ),
            ],
          ),
        ),
        const Divider(height: 1),
        Expanded(
          child: ListView.separated(
            itemCount: zip.entries.length,
            separatorBuilder: (_, _) => const Divider(height: 1),
            itemBuilder: (_, i) {
              final e = zip.entries[i];
              return ListTile(
                dense: true,
                leading: Icon(
                  e.isDir ? Icons.folder_outlined : Icons.insert_drive_file_outlined,
                  size: 18,
                ),
                title: Text(e.path, overflow: TextOverflow.ellipsis),
                trailing: Text(
                  e.isDir ? 'dir' : formatBytes(e.uncompressedBytes),
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              );
            },
          ),
        ),
      ],
    );
  }
}
