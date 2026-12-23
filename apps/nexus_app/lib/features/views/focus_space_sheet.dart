import 'package:flutter/material.dart';
import '../../core/contracts/nexus_preview_dto.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import 'connected_views.dart' show formatBytes;

/// Launch a split-screen Focus Space bundling [anchorNode] + up to 5 [relatedNodes] (`Subphase 5.2.2`).
Future<void> showFocusSpaceSheet(
  BuildContext context, {
  required NexusEngineRepository repository,
  required GraphNodeDto anchorNode,
  required List<GraphNodeDto> relatedNodes,
}) {
  return showDialog<void>(
    context: context,
    useSafeArea: false,
    barrierColor: Colors.black87,
    builder: (ctx) => FocusSpaceWorkspace(
      repository: repository,
      anchorNode: anchorNode,
      relatedNodes: relatedNodes.take(5).toList(growable: false),
    ),
  );
}

/// Split-screen Focus Space reading workspace bundling an anchor file and up to 5 related files.
class FocusSpaceWorkspace extends StatefulWidget {
  const FocusSpaceWorkspace({
    super.key,
    required this.repository,
    required this.anchorNode,
    required this.relatedNodes,
  });

  final NexusEngineRepository repository;
  final GraphNodeDto anchorNode;
  final List<GraphNodeDto> relatedNodes;

  @override
  State<FocusSpaceWorkspace> createState() => _FocusSpaceWorkspaceState();
}

class _FocusSpaceWorkspaceState extends State<FocusSpaceWorkspace> {
  final Map<int, String> _previews = <int, String>{};
  final Set<int> _loadingIds = <int>{};
  GraphNodeDto? _secondaryNode;

  @override
  void initState() {
    super.initState();
    _secondaryNode =
        widget.relatedNodes.isNotEmpty ? widget.relatedNodes.first : null;
    _loadPreview(widget.anchorNode);
    if (_secondaryNode != null) {
      _loadPreview(_secondaryNode!);
    }
  }

  Future<void> _loadPreview(GraphNodeDto node) async {
    if (_previews.containsKey(node.fileId) ||
        _loadingIds.contains(node.fileId)) {
      return;
    }
    if (!widget.repository.isEngineLinked) {
      if (!mounted) return;
      setState(() {
        _previews[node.fileId] = 'Engine unlinked — preview unavailable.';
      });
      return;
    }
    setState(() => _loadingIds.add(node.fileId));
    try {
      final dto = await widget.repository.previewFile(
        node.fileId,
        maxBytes: 64 * 1024,
      );
      if (!mounted) return;
      setState(() {
        _previews[node.fileId] = _summarizePreview(dto);
        _loadingIds.remove(node.fileId);
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _previews[node.fileId] = 'Preview unavailable: $e';
        _loadingIds.remove(node.fileId);
      });
    }
  }

  String _summarizePreview(FilePreviewDto dto) {
    return switch (dto) {
      TextFilePreviewDto t => t.text.isEmpty ? '(Empty text file)' : t.text,
      ImageHeaderPreviewDto i =>
        'Image · ${i.format.toUpperCase()} · ${i.width}×${i.height} px',
      PdfHeaderPreviewDto p =>
        'PDF v${p.version} · ~${p.estimatedPages} pages\n${p.note}',
      AudioVideoHeaderPreviewDto av =>
        '${av.mediaKind.toUpperCase()} · ${av.format.toUpperCase()}${av.durationMs != null ? ' · ${(av.durationMs! / 1000).toStringAsFixed(1)}s' : ''}',
      ArchiveListingPreviewDto a =>
        'Archive (${a.format.toUpperCase()}) · ${a.totalEntries} entries',
    };
  }

  void _selectSecondary(GraphNodeDto node) {
    setState(() => _secondaryNode = node);
    _loadPreview(node);
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final isWide = MediaQuery.sizeOf(context).width >= 860;
    return Dialog(
      backgroundColor: surfaces.canvas,
      insetPadding: isWide ? const EdgeInsets.all(20) : const EdgeInsets.all(8),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(NexusTokens.radiusLg),
        side: BorderSide(color: surfaces.hairline),
      ),
      child: Column(
        children: [
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
            decoration: BoxDecoration(
              color: surfaces.surface,
              borderRadius: const BorderRadius.vertical(
                top: Radius.circular(NexusTokens.radiusLg),
              ),
              border: Border(bottom: BorderSide(color: surfaces.hairline)),
            ),
            child: Row(
              children: [
                Icon(Icons.space_dashboard_outlined,
                    color: surfaces.accentSecondary),
                const SizedBox(width: 8),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Focus Space',
                        style: Theme.of(context).textTheme.titleMedium,
                      ),
                      Text(
                        '${widget.anchorNode.label} + ${widget.relatedNodes.length} related',
                        style: Theme.of(context).textTheme.bodySmall?.copyWith(
                              color: Theme.of(context)
                                  .colorScheme
                                  .onSurfaceVariant,
                            ),
                        overflow: TextOverflow.ellipsis,
                      ),
                    ],
                  ),
                ),
                IconButton(
                  tooltip: 'Close Focus Space',
                  onPressed: () => Navigator.of(context).pop(),
                  icon: const Icon(Icons.close),
                ),
              ],
            ),
          ),
          Expanded(
            child: isWide
                ? Row(
                    children: [
                      SizedBox(
                        width: 240,
                        child: _buildRelatedRail(context),
                      ),
                      VerticalDivider(width: 1, color: surfaces.hairline),
                      Expanded(
                        child: Padding(
                          padding: const EdgeInsets.all(12),
                          child: _buildPane(context, widget.anchorNode,
                              isAnchor: true),
                        ),
                      ),
                      if (_secondaryNode != null)
                        Expanded(
                          child: Padding(
                            padding: const EdgeInsets.fromLTRB(0, 12, 12, 12),
                            child: _buildPane(context, _secondaryNode!,
                                isAnchor: false),
                          ),
                        ),
                    ],
                  )
                : Column(
                    children: [
                      SizedBox(
                        height: 52,
                        child: ListView(
                          scrollDirection: Axis.horizontal,
                          padding: const EdgeInsets.symmetric(
                            horizontal: 10,
                            vertical: 8,
                          ),
                          children: [
                            for (final n in widget.relatedNodes) ...[
                              ChoiceChip(
                                label: Text(n.label),
                                selected: _secondaryNode?.id == n.id,
                                onSelected: (_) => _selectSecondary(n),
                              ),
                              const SizedBox(width: 6),
                            ],
                          ],
                        ),
                      ),
                      Expanded(
                        child: Padding(
                          padding: const EdgeInsets.all(10),
                          child: _buildPane(
                            context,
                            _secondaryNode ?? widget.anchorNode,
                            isAnchor: _secondaryNode == null,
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

  Widget _buildRelatedRail(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    return ListView(
      padding: const EdgeInsets.all(10),
      children: [
        Text(
          'Related Bundle (${widget.relatedNodes.length})',
          style: Theme.of(context).textTheme.labelLarge,
        ),
        const SizedBox(height: 8),
        if (widget.relatedNodes.isEmpty)
          Text(
            'No linked neighbors yet.',
            style: Theme.of(context).textTheme.bodySmall,
          )
        else
          for (final node in widget.relatedNodes)
            Padding(
              padding: const EdgeInsets.only(bottom: 6),
              child: NexusGlassCard(
                key: ValueKey('focus-related-${node.id}'),
                selected: _secondaryNode?.id == node.id,
                padding: const EdgeInsets.symmetric(
                  horizontal: 10,
                  vertical: 8,
                ),
                onTap: () => _selectSecondary(node),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      node.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(
                        fontWeight: FontWeight.w600,
                        fontSize: 12.5,
                      ),
                    ),
                    Text(
                      '${node.modality} · ${formatBytes(node.sizeBytes)}',
                      style: TextStyle(
                        fontSize: 11,
                        color: surfaces.accentPrimary,
                      ),
                    ),
                  ],
                ),
              ),
            ),
      ],
    );
  }

  Widget _buildPane(
    BuildContext context,
    GraphNodeDto node, {
    required bool isAnchor,
  }) {
    final surfaces = NexusSurfaceColors.of(context);
    final loading = _loadingIds.contains(node.fileId);
    final text = _previews[node.fileId];
    return NexusGlassCard(
      key: ValueKey('focus-pane-${node.id}'),
      padding: const EdgeInsets.all(14),
      enableHoverGlow: false,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  node.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleSmall?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                ),
              ),
              NexusStatusPill(
                icon: isAnchor ? Icons.push_pin_outlined : Icons.hub_outlined,
                label: isAnchor ? 'Primary' : 'Related',
                color: isAnchor
                    ? surfaces.accentPrimary
                    : surfaces.accentSecondary,
              ),
              IconButton(
                tooltip: 'Open full reader',
                visualDensity: VisualDensity.compact,
                icon: const Icon(Icons.open_in_new, size: 17),
                onPressed: () => showNexusFilePreview(
                  context,
                  repository: widget.repository,
                  fileId: node.fileId,
                  displayName: node.label,
                  relPath: node.relPath.isNotEmpty ? node.relPath : node.label,
                  rootId: node.rootId,
                  ext: node.ext,
                ),
              ),
            ],
          ),
          const SizedBox(height: 4),
          Text(
            node.relPath.isNotEmpty ? node.relPath : node.cluster,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
          ),
          Divider(height: 16, color: surfaces.hairline),
          Expanded(
            child: loading
                ? const Center(child: CircularProgressIndicator())
                : SingleChildScrollView(
                    child: SelectableText(
                      text ?? 'Loading preview...',
                      style: Theme.of(context).textTheme.bodyMedium,
                    ),
                  ),
          ),
        ],
      ),
    );
  }
}
