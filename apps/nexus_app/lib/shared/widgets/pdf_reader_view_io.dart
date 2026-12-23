import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:pdfrx/pdfrx.dart';

/// Pro visual PDF reader powered by PDFium (`pdfrx`, MIT + BSD/Apache-2.0 — zero AGPL).
/// Features: draggable scrollbar thumb, jump-to-page input, zoom controls + fit reset,
/// live in-PDF text search (`PdfTextSearcher`), and collapsible page outline sidebar.
class PdfReaderView extends StatefulWidget {
  const PdfReaderView({
    super.key,
    required this.absPath,
    this.initialPage,
  });

  final String absPath;
  final int? initialPage;

  @override
  State<PdfReaderView> createState() => _PdfReaderViewState();
}

class _PdfReaderViewState extends State<PdfReaderView> {
  final PdfViewerController _controller = PdfViewerController();
  PdfTextSearcher? _searcher;
  final TextEditingController _pageInput = TextEditingController(text: '1');
  final TextEditingController _searchInput = TextEditingController();
  final FocusNode _focusNode = FocusNode();

  int _pageNumber = 1;
  int _pageCount = 0;
  double _zoom = 1.0;
  bool _showSearch = false;
  bool _showOutline = false;
  List<PdfOutlineNode> _outline = const [];

  void _onSearchChanged() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    _searcher?.removeListener(_onSearchChanged);
    _searcher?.dispose();
    _pageInput.dispose();
    _searchInput.dispose();
    _focusNode.dispose();
    super.dispose();
  }

  void _goToPage(int target) {
    if (!_controller.isReady || _pageCount <= 0) return;
    final clamped = target.clamp(1, _pageCount);
    _controller.goToPage(pageNumber: clamped);
  }

  void _handleKey(KeyEvent event) {
    if (event is! KeyDownEvent) return;
    if (event.logicalKey == LogicalKeyboardKey.arrowRight ||
        event.logicalKey == LogicalKeyboardKey.pageDown) {
      _goToPage(_pageNumber + 1);
    } else if (event.logicalKey == LogicalKeyboardKey.arrowLeft ||
        event.logicalKey == LogicalKeyboardKey.pageUp) {
      _goToPage(_pageNumber - 1);
    } else if (event.logicalKey == LogicalKeyboardKey.home) {
      _goToPage(1);
    } else if (event.logicalKey == LogicalKeyboardKey.end) {
      _goToPage(_pageCount);
    }
  }

  @override
  Widget build(BuildContext context) {
    final file = File(widget.absPath);
    if (!file.existsSync()) {
      return const Center(child: Text('PDF file not found on disk.'));
    }
    final scheme = Theme.of(context).colorScheme;
    final matchCount = _searcher?.matches.length ?? 0;
    final matchIdx = _searcher?.currentIndex;

    return KeyboardListener(
      focusNode: _focusNode,
      onKeyEvent: _handleKey,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
            color: scheme.surfaceContainerHighest.withValues(alpha: 0.55),
            child: Wrap(
              spacing: 6,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                IconButton(
                  tooltip: 'Toggle outline',
                  visualDensity: VisualDensity.compact,
                  isSelected: _showOutline,
                  icon: const Icon(Icons.toc_outlined),
                  onPressed: () => setState(() => _showOutline = !_showOutline),
                ),
                IconButton(
                  tooltip: 'First page',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.first_page),
                  onPressed: _pageNumber > 1 && _controller.isReady
                      ? () => _goToPage(1)
                      : null,
                ),
                IconButton(
                  tooltip: 'Previous page',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.chevron_left),
                  onPressed: _pageNumber > 1 && _controller.isReady
                      ? () => _goToPage(_pageNumber - 1)
                      : null,
                ),
                SizedBox(
                  width: 56,
                  child: TextField(
                    controller: _pageInput,
                    keyboardType: TextInputType.number,
                    textAlign: TextAlign.center,
                    style: Theme.of(context).textTheme.bodySmall,
                    decoration: const InputDecoration(
                      isDense: true,
                      contentPadding:
                          EdgeInsets.symmetric(horizontal: 6, vertical: 6),
                      border: OutlineInputBorder(),
                    ),
                    onSubmitted: (raw) {
                      final n = int.tryParse(raw.trim());
                      if (n != null) _goToPage(n);
                    },
                  ),
                ),
                Text(
                  _pageCount > 0 ? '/ $_pageCount' : '...',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                IconButton(
                  tooltip: 'Next page',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.chevron_right),
                  onPressed: _pageCount > 0 &&
                          _pageNumber < _pageCount &&
                          _controller.isReady
                      ? () => _goToPage(_pageNumber + 1)
                      : null,
                ),
                IconButton(
                  tooltip: 'Last page',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.last_page),
                  onPressed: _pageCount > 0 &&
                          _pageNumber < _pageCount &&
                          _controller.isReady
                      ? () => _goToPage(_pageCount)
                      : null,
                ),
                const SizedBox(width: 8),
                IconButton(
                  tooltip: 'Zoom out',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.zoom_out),
                  onPressed:
                      _controller.isReady ? () => _controller.zoomDown() : null,
                ),
                Text(
                  '${(_zoom * 100).round()}%',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
                IconButton(
                  tooltip: 'Zoom in',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.zoom_in),
                  onPressed:
                      _controller.isReady ? () => _controller.zoomUp() : null,
                ),
                IconButton(
                  tooltip: 'Reset / fit page',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.fit_screen_outlined),
                  onPressed: _controller.isReady
                      ? () => _controller.goToPage(
                            pageNumber: _pageNumber,
                            anchor: PdfPageAnchor.topCenter,
                          )
                      : null,
                ),
                const SizedBox(width: 8),
                IconButton(
                  tooltip: 'Search inside PDF',
                  visualDensity: VisualDensity.compact,
                  isSelected: _showSearch,
                  icon: const Icon(Icons.search),
                  onPressed: () => setState(() => _showSearch = !_showSearch),
                ),
              ],
            ),
          ),
          if (_showSearch)
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
              color: scheme.surfaceContainerLow,
              child: Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _searchInput,
                      autofocus: true,
                      decoration: const InputDecoration(
                        hintText: 'Find text in PDF...',
                        prefixIcon: Icon(Icons.search, size: 18),
                        isDense: true,
                        border: OutlineInputBorder(),
                      ),
                      onChanged: (q) => _searcher?.startTextSearch(
                        q,
                        caseInsensitive: true,
                        goToFirstMatch: true,
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Text(
                    matchCount > 0 && matchIdx != null
                        ? '${matchIdx + 1} / $matchCount'
                        : '0',
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                  IconButton(
                    tooltip: 'Previous match',
                    visualDensity: VisualDensity.compact,
                    icon: const Icon(Icons.keyboard_arrow_up),
                    onPressed: matchCount > 0
                        ? () => _searcher?.goToPrevMatch()
                        : null,
                  ),
                  IconButton(
                    tooltip: 'Next match',
                    visualDensity: VisualDensity.compact,
                    icon: const Icon(Icons.keyboard_arrow_down),
                    onPressed: matchCount > 0
                        ? () => _searcher?.goToNextMatch()
                        : null,
                  ),
                  IconButton(
                    tooltip: 'Clear search',
                    visualDensity: VisualDensity.compact,
                    icon: const Icon(Icons.close),
                    onPressed: () {
                      _searchInput.clear();
                      _searcher?.resetTextSearch();
                      setState(() => _showSearch = false);
                    },
                  ),
                ],
              ),
            ),
          const Divider(height: 1),
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                if (_showOutline) ...[
                  SizedBox(
                    width: 240,
                    child: _buildOutlinePane(context),
                  ),
                  const VerticalDivider(width: 1),
                ],
                Expanded(
                  child: PdfViewer.file(
                    widget.absPath,
                    controller: _controller,
                    params: PdfViewerParams(
                      pagePaintCallbacks: [
                        if (_searcher != null)
                          _searcher!.pageTextMatchPaintCallback,
                      ],
                      viewerOverlayBuilder: (context, size, handleLinkTap) => [
                        PdfViewerScrollThumb(
                          controller: _controller,
                          orientation: ScrollbarOrientation.right,
                          thumbSize: const Size(38, 28),
                          thumbBuilder:
                              (context, thumbSize, pageNumber, controller) =>
                                  Container(
                            decoration: BoxDecoration(
                              color: scheme.primary.withValues(alpha: 0.9),
                              borderRadius: const BorderRadius.horizontal(
                                left: Radius.circular(6),
                              ),
                            ),
                            child: Center(
                              child: Text(
                                '${pageNumber ?? 1}',
                                style: TextStyle(
                                  color: scheme.onPrimary,
                                  fontSize: 11,
                                  fontWeight: FontWeight.w600,
                                ),
                              ),
                            ),
                          ),
                        ),
                      ],
                      onViewerReady: (doc, _) async {
                        _searcher ??= PdfTextSearcher(_controller)
                          ..addListener(_onSearchChanged);
                        final outline = await doc.loadOutline();
                        if (!mounted) return;
                        setState(() {
                          _pageCount = doc.pages.length;
                          _pageNumber = _controller.pageNumber ?? 1;
                          _pageInput.text = '$_pageNumber';
                          _zoom = _controller.currentZoom;
                          _outline = outline;
                        });
                        final initPage = widget.initialPage;
                        if (initPage != null &&
                            initPage > 1 &&
                            initPage <= doc.pages.length) {
                          _controller.goToPage(pageNumber: initPage);
                        }
                      },
                      onPageChanged: (page) {
                        if (!mounted || page == null) return;
                        setState(() {
                          _pageNumber = page;
                          _pageInput.text = '$page';
                        });
                      },
                      onViewSizeChanged: (_, _, _) {
                        if (!mounted || !_controller.isReady) return;
                        setState(() => _zoom = _controller.currentZoom);
                      },
                      errorBannerBuilder: (_, error, _, _) => Center(
                        child: Padding(
                          padding: const EdgeInsets.all(20),
                          child: Text(
                            'Failed to render PDF: $error',
                            textAlign: TextAlign.center,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildOutlinePane(BuildContext context) {
    if (_outline.isEmpty) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Text(
            'This PDF has no embedded outline / bookmarks.',
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.bodySmall,
          ),
        ),
      );
    }
    return ListView(
      padding: const EdgeInsets.all(8),
      children: _flattenOutline(_outline, 0),
    );
  }

  List<Widget> _flattenOutline(List<PdfOutlineNode> nodes, int depth) {
    final out = <Widget>[];
    for (final node in nodes) {
      out.add(
        ListTile(
          dense: true,
          contentPadding: EdgeInsets.only(
            left: 8.0 + depth * 12.0,
            right: 8.0,
          ),
          title: Text(
            node.title,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.bodySmall,
          ),
          onTap: node.dest == null
              ? null
              : () => _controller.goToDest(node.dest),
        ),
      );
      if (node.children.isNotEmpty) {
        out.addAll(_flattenOutline(node.children, depth + 1));
      }
    }
    return out;
  }
}
