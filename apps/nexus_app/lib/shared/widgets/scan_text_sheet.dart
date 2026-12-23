import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import 'media_viewer_overlay.dart';

/// Launches the live offline [ScanTextSheet] OCR drawer (`Subphase 10.1.2`).
Future<void> showScanTextSheet(
  BuildContext context, {
  required NexusEngineRepository repository,
  required MediaViewerItem item,
}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    backgroundColor: const Color(0xFF141820),
    builder: (ctx) => Padding(
      padding: EdgeInsets.only(
        bottom: MediaQuery.of(ctx).viewInsets.bottom,
      ),
      child: SizedBox(
        height: 420,
        child: ScanTextSheet(
          repository: repository,
          item: item,
          onClose: () => Navigator.of(ctx).pop(),
        ),
      ),
    ),
  );
}

/// Live local OCR drawer wired to `checkMultimodalTools` and `indexFileMultimodal`
/// (`Subphase 10.1.2`). Shows honest platform setup guidance when offline OCR is
/// unavailable—never fabricating extracted text.
class ScanTextSheet extends StatefulWidget {
  const ScanTextSheet({
    super.key,
    required this.repository,
    required this.item,
    this.onClose,
  });

  final NexusEngineRepository repository;
  final MediaViewerItem item;
  final VoidCallback? onClose;

  @override
  State<ScanTextSheet> createState() => _ScanTextSheetState();
}

class _ScanTextSheetState extends State<ScanTextSheet> {
  bool _loading = false;
  MultimodalIndexStatusDto? _status;
  MultimodalIndexResultDto? _result;
  String? _error;
  String _extractedText = '';

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _runScan();
    }
  }

  Future<void> _runScan() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final status = await widget.repository.checkMultimodalTools();
      if (!mounted) return;
      if (!status.tesseractAvailable) {
        setState(() {
          _status = status;
          _loading = false;
        });
        return;
      }
      final res = await widget.repository.indexFileMultimodal(
        fileId: widget.item.fileId,
      );
      var snippetText = '';
      try {
        final search = await widget.repository.scopedSearch(
          ScopedSearchQueryDto(
            query: widget.item.displayName,
            limit: 5,
          ),
        );
        for (final h in search.hits) {
          if (h.fileId == widget.item.fileId &&
              h.snippet != null &&
              h.snippet!.trim().isNotEmpty) {
            snippetText = h.snippet!.trim();
            break;
          }
        }
      } catch (_) {}
      if (!mounted) return;
      setState(() {
        _status = status;
        _result = res;
        _extractedText = snippetText;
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

  Future<void> _copyText() async {
    if (_extractedText.isEmpty) return;
    await Clipboard.setData(ClipboardData(text: _extractedText));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('Copied extracted OCR text.')),
    );
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Container(
          padding: const EdgeInsets.fromLTRB(16, 12, 8, 12),
          decoration: BoxDecoration(
            border: Border(bottom: BorderSide(color: surfaces.hairline)),
          ),
          child: Row(
            children: [
              const Icon(Icons.document_scanner_outlined, size: 20),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Scan text — ${widget.item.displayName}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleSmall?.copyWith(
                        fontWeight: FontWeight.w600,
                      ),
                ),
              ),
              if (_extractedText.isNotEmpty)
                IconButton(
                  key: const ValueKey('ocr-copy-btn'),
                  tooltip: 'Copy text',
                  icon: const Icon(Icons.copy_rounded, size: 18),
                  onPressed: _copyText,
                ),
              IconButton(
                tooltip: 'Retry scan',
                icon: const Icon(Icons.refresh_rounded, size: 18),
                onPressed: _loading || !widget.repository.isEngineLinked
                    ? null
                    : _runScan,
              ),
              if (widget.onClose != null)
                IconButton(
                  icon: const Icon(Icons.close_rounded, size: 18),
                  onPressed: widget.onClose,
                ),
            ],
          ),
        ),
        if (_loading) const LinearProgressIndicator(minHeight: 2),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: _buildBody(context, surfaces, scheme),
          ),
        ),
      ],
    );
  }

  Widget _buildBody(
    BuildContext context,
    NexusSurfaceColors surfaces,
    ColorScheme scheme,
  ) {
    if (!widget.repository.isEngineLinked) {
      return Center(
        child: Text(
          'Local OCR requires a linked Rust engine.',
          style: TextStyle(color: scheme.onSurfaceVariant),
        ),
      );
    }
    if (_loading) {
      return const Center(child: Text('Scanning image locally with Tesseract…'));
    }
    if (_error != null) {
      return Center(
        child: Text(
          'OCR scan failed: $_error',
          style: TextStyle(color: scheme.error),
          textAlign: TextAlign.center,
        ),
      );
    }
    final status = _status;
    if (status != null && !status.tesseractAvailable) {
      return SingleChildScrollView(
        child: Container(
          key: const ValueKey('ocr-unavailable-card'),
          padding: const EdgeInsets.all(16),
          decoration: BoxDecoration(
            color: surfaces.surface,
            borderRadius: BorderRadius.circular(12),
            border: Border.all(color: surfaces.hairline),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'Local OCR engine not installed',
                style: Theme.of(context).textTheme.titleSmall?.copyWith(
                      fontWeight: FontWeight.w600,
                    ),
              ),
              const SizedBox(height: 8),
              Text(
                'NEXUS runs OCR strictly offline with zero cloud uploads. '
                'Install Tesseract OCR on desktop to scan text directly from images:',
                style: Theme.of(context)
                    .textTheme
                    .bodySmall
                    ?.copyWith(color: scheme.onSurfaceVariant),
              ),
              const SizedBox(height: 10),
              SelectableText(
                'Windows:  winget install UB-Mannheim.TesseractOCR\n'
                'macOS:    brew install tesseract\n'
                'Linux:    sudo apt install tesseract-ocr',
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      fontFamily: 'monospace',
                      color: const Color(0xFF38BDF8),
                    ),
              ),
              const SizedBox(height: 10),
              Text(
                'On Android & iOS, system Live Text / on-device OCR pack integration stays disabled until an opt-in local pack is installed.',
                style: Theme.of(context)
                    .textTheme
                    .bodySmall
                    ?.copyWith(color: scheme.onSurfaceVariant),
              ),
            ],
          ),
        ),
      );
    }
    final res = _result;
    return SingleChildScrollView(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (res != null) ...[
            Container(
              key: const ValueKey('ocr-result-summary'),
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: surfaces.surface,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: surfaces.hairline),
              ),
              child: Row(
                children: [
                  const Icon(
                    Icons.check_circle_outline_rounded,
                    size: 18,
                    color: Color(0xFF2DD4BF),
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      'Engine: ${res.engineUsed} · ${res.chunksIndexed} chunk(s) indexed (${res.status}). '
                      'Extracted text is now searchable in Spotlight (Ctrl+K).',
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 12),
          ],
          if (_extractedText.isNotEmpty)
            SelectableText(
              _extractedText,
              key: const ValueKey('ocr-extracted-text'),
              style: Theme.of(context).textTheme.bodyMedium,
            )
          else
            Text(
              res != null && res.chunksIndexed > 0
                  ? 'OCR completed and indexed into local search. Open Global Spotlight (Ctrl+K) to query matching terms.'
                  : 'No text detected in this image.',
              style: TextStyle(color: scheme.onSurfaceVariant),
            ),
        ],
      ),
    );
  }
}
