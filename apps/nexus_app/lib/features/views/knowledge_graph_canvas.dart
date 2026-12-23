import 'dart:math' as math;

import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_preview_dto.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import 'connected_views.dart' show formatBytes;
import 'focus_space_sheet.dart';

/// Color mapping for Knowledge Graph node modalities (`Subphase 5.2.1`).
Color graphNodeColor(String modality) {
  return switch (modality.toLowerCase()) {
    'document' => const Color(0xFF38BDF8), // Sky
    'image' => const Color(0xFF2DD4BF), // Teal
    'video' => const Color(0xFFA78BFA), // Violet
    'audio' => const Color(0xFFFBBF24), // Amber
    _ => const Color(0xFF94A3B8), // Slate
  };
}

/// Deterministic Fruchterman-Reingold force-directed 2D node layout.
///
/// Seeds nodes on a circle ordered by [GraphNodeDto.id] so layouts never flicker
/// or jump between rebuilds. All output coordinates remain inside [size] padding.
Map<String, Offset> computeFruchtermanReingoldLayout(
  List<GraphNodeDto> nodes,
  List<GraphEdgeDto> edges,
  Size size, {
  int iterations = 60,
}) {
  if (nodes.isEmpty) return const {};
  final w = math.max(size.width, 320.0);
  final h = math.max(size.height, 260.0);
  const pad = 52.0;
  final cx = w / 2;
  final cy = h / 2;

  if (nodes.length == 1) {
    return {nodes.first.id: Offset(cx, cy)};
  }

  final sorted = [...nodes]..sort((a, b) => a.id.compareTo(b.id));
  final n = sorted.length;
  final indexById = <String, int>{
    for (var i = 0; i < n; i++) sorted[i].id: i,
  };
  final radius = math.min(w - pad * 2, h - pad * 2) * 0.36;
  final pos = List<Offset>.generate(n, (i) {
    final angle = (2 * math.pi * i) / n;
    return Offset(cx + math.cos(angle) * radius, cy + math.sin(angle) * radius);
  });

  final area = (w - pad * 2) * (h - pad * 2);
  final k = math.sqrt(area / n).clamp(48.0, 220.0);
  final validEdges = <(int, int, double)>[
    for (final e in edges)
      if (indexById.containsKey(e.source) &&
          indexById.containsKey(e.target) &&
          e.source != e.target)
        (indexById[e.source]!, indexById[e.target]!, e.weight.clamp(0.1, 1.0)),
  ];

  var temp = math.min(w, h) * 0.12;
  final cooling = temp / math.max(iterations, 1);

  for (var iter = 0; iter < iterations; iter++) {
    final disp = List<Offset>.filled(n, Offset.zero);

    // Repulsive forces between every pair
    for (var i = 0; i < n; i++) {
      for (var j = i + 1; j < n; j++) {
        var delta = pos[i] - pos[j];
        var dist = delta.distance;
        if (dist < 0.01) {
          delta = Offset((i - j).toDouble() * 0.1 + 0.05, 0.05);
          dist = delta.distance;
        }
        final force = (k * k) / dist;
        final push = (delta / dist) * force;
        disp[i] = disp[i] + push;
        disp[j] = disp[j] - push;
      }
    }

    // Attractive forces along edges
    for (final (u, v, weight) in validEdges) {
      final delta = pos[v] - pos[u];
      final dist = math.max(delta.distance, 0.01);
      final force = ((dist * dist) / k) * (0.6 + weight * 0.6);
      final pull = (delta / dist) * force;
      disp[u] = disp[u] + pull;
      disp[v] = disp[v] - pull;
    }

    // Gentle centering gravity to keep disconnected components inside frame
    for (var i = 0; i < n; i++) {
      final toCenter = Offset(cx, cy) - pos[i];
      disp[i] = disp[i] + toCenter * 0.04;
    }

    for (var i = 0; i < n; i++) {
      final d = disp[i];
      final len = d.distance;
      if (len > 0.001) {
        final step = d / len * math.min(len, temp);
        final next = pos[i] + step;
        pos[i] = Offset(
          next.dx.clamp(pad, w - pad),
          next.dy.clamp(pad, h - pad),
        );
      }
    }
    temp = math.max(1.0, temp - cooling);
  }

  return {
    for (var i = 0; i < n; i++) sorted[i].id: pos[i],
  };
}

/// Interactive pan/zoom 2D force-directed Knowledge Graph canvas (`Subphase 5.2.1`).
class KnowledgeGraphCanvas extends StatefulWidget {
  const KnowledgeGraphCanvas({
    super.key,
    required this.repository,
    this.centerFileId,
    this.maxNodes = 40,
    this.height = 420,
    this.selectedNodeId,
    this.onNodeSelected,
    this.subgraphOverride,
  });

  final NexusEngineRepository repository;
  final String? centerFileId;
  final int maxNodes;
  final double height;
  final String? selectedNodeId;
  final ValueChanged<GraphNodeDto>? onNodeSelected;
  final KnowledgeGraphSubgraphDto? subgraphOverride;

  @override
  State<KnowledgeGraphCanvas> createState() => _KnowledgeGraphCanvasState();
}

class _KnowledgeGraphCanvasState extends State<KnowledgeGraphCanvas> {
  final TransformationController _transform = TransformationController();
  KnowledgeGraphSubgraphDto? _subgraph;
  bool _loading = false;
  NexusError? _error;
  String? _localSelectedId;
  final Map<int, String> _nodePreviewCache = <int, String>{};

  String? get _activeSelectedId => widget.selectedNodeId ?? _localSelectedId;

  Future<void> _ensureNodePreview(GraphNodeDto node) async {
    if (_nodePreviewCache.containsKey(node.fileId)) return;
    if (!widget.repository.isEngineLinked) {
      if (!mounted) return;
      setState(() {
        _nodePreviewCache[node.fileId] = 'Connect engine to preview contents.';
      });
      return;
    }
    try {
      final dto = await widget.repository.previewFile(
        node.fileId,
        maxBytes: 16 * 1024,
      );
      final snippet = switch (dto) {
        TextFilePreviewDto t => t.text.length > 320
            ? '${t.text.substring(0, 320)}…'
            : t.text,
        ImageHeaderPreviewDto i =>
          '${i.format.toUpperCase()} · ${i.width}×${i.height} px',
        PdfHeaderPreviewDto p =>
          'PDF v${p.version} · ~${p.estimatedPages} pages',
        AudioVideoHeaderPreviewDto av =>
          '${av.mediaKind.toUpperCase()} · ${av.format.toUpperCase()}',
        ArchiveListingPreviewDto a =>
          'Archive · ${a.totalEntries} entries',
      };
      if (!mounted) return;
      setState(() => _nodePreviewCache[node.fileId] = snippet);
    } catch (_) {
      if (!mounted) return;
      setState(() {
        _nodePreviewCache[node.fileId] = 'Metadata-only node (no text preview).';
      });
    }
  }

  List<GraphNodeDto> _topRelatedNodes(
    KnowledgeGraphSubgraphDto sg,
    GraphNodeDto anchor,
  ) {
    final byId = <String, GraphNodeDto>{for (final n in sg.nodes) n.id: n};
    final scored = <(GraphNodeDto, double)>[];
    for (final e in sg.edges) {
      if (e.source == anchor.id && byId.containsKey(e.target)) {
        scored.add((byId[e.target]!, e.weight));
      } else if (e.target == anchor.id && byId.containsKey(e.source)) {
        scored.add((byId[e.source]!, e.weight));
      }
    }
    scored.sort((a, b) => b.$2.compareTo(a.$2));
    final seen = <String>{anchor.id};
    final out = <GraphNodeDto>[];
    for (final (node, _) in scored) {
      if (seen.add(node.id)) {
        out.add(node);
        if (out.length >= 5) break;
      }
    }
    return out;
  }

  @override
  void initState() {
    super.initState();
    if (widget.subgraphOverride != null) {
      _subgraph = widget.subgraphOverride;
    } else if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  @override
  void didUpdateWidget(covariant KnowledgeGraphCanvas oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.subgraphOverride != oldWidget.subgraphOverride &&
        widget.subgraphOverride != null) {
      setState(() => _subgraph = widget.subgraphOverride);
      return;
    }
    if (oldWidget.centerFileId != widget.centerFileId ||
        oldWidget.maxNodes != widget.maxNodes) {
      if (widget.repository.isEngineLinked) {
        _load();
      }
    }
  }

  @override
  void dispose() {
    _transform.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final sg = await widget.repository.getKnowledgeGraphSubgraph(
        centerFileId: widget.centerFileId,
        maxNodes: widget.maxNodes,
      );
      if (!mounted) return;
      setState(() {
        _subgraph = sg;
        _loading = false;
      });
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

  void _resetZoom() {
    _transform.value = Matrix4.identity();
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    if (!widget.repository.isEngineLinked && widget.subgraphOverride == null) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.hub_outlined,
        title: 'Engine unlinked',
        description:
            'Connect the local engine to explore the 2D spatial knowledge graph.',
        badgeLabel: 'No mock data shown',
      );
    }
    if (_loading && _subgraph == null) {
      return SizedBox(
        height: widget.height,
        child: const Center(child: CircularProgressIndicator()),
      );
    }
    if (_error != null) {
      return NexusEmptyState(
        kind: NexusStateKind.error,
        icon: Icons.hub_outlined,
        title: 'Could not load graph',
        description: _error!.message,
        badgeLabel: _error!.code.wireValue,
        actionLabel: 'Retry',
        onAction: _load,
      );
    }

    final sg = _subgraph ?? const KnowledgeGraphSubgraphDto();
    if (sg.nodes.isEmpty) {
      return const NexusEmptyState(
        kind: NexusStateKind.empty,
        icon: Icons.hub_outlined,
        title: 'No graph nodes yet',
        description:
            'Index folders and add tags or entity projections to visualize connections.',
      );
    }

    const canvasSize = Size(900, 560);
    final positions = computeFruchtermanReingoldLayout(
      sg.nodes,
      sg.edges,
      canvasSize,
    );

    final activeNode = _activeSelectedId == null
        ? null
        : sg.nodes.where((n) => n.id == _activeSelectedId).firstOrNull;
    final relatedForActive = activeNode == null
        ? const <GraphNodeDto>[]
        : _topRelatedNodes(sg, activeNode);

    return NexusGlassCard(
      key: const ValueKey('kg-spatial-canvas-card'),
      padding: const EdgeInsets.all(NexusTokens.spaceSm),
      enableHoverGlow: false,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            spacing: 8,
            runSpacing: 6,
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Wrap(
                spacing: 8,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  _legendDot('Documents', graphNodeColor('document')),
                  _legendDot('Images', graphNodeColor('image')),
                  _legendDot('Videos', graphNodeColor('video')),
                  _legendDot('Audio', graphNodeColor('audio')),
                  _legendDot('Other', graphNodeColor('other')),
                ],
              ),
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    '${sg.nodes.length} nodes · ${sg.edges.length} edges',
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: Theme.of(context).colorScheme.onSurfaceVariant,
                        ),
                  ),
                  IconButton(
                    tooltip: 'Reset zoom',
                    visualDensity: VisualDensity.compact,
                    icon: const Icon(Icons.center_focus_strong_outlined, size: 18),
                    onPressed: _resetZoom,
                  ),
                  if (widget.subgraphOverride == null)
                    IconButton(
                      tooltip: 'Refresh graph',
                      visualDensity: VisualDensity.compact,
                      icon: const Icon(Icons.refresh, size: 18),
                      onPressed: _loading ? null : _load,
                    ),
                ],
              ),
            ],
          ),
          const SizedBox(height: 6),
          LayoutBuilder(
            builder: (ctx, constraints) {
              final showSideDrawer =
                  activeNode != null && constraints.maxWidth >= 720;
              final viewerWidget = ClipRRect(
                borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                child: Container(
                  height: widget.height,
                  color: surfaces.canvas,
                  child: InteractiveViewer(
                    key: const ValueKey('kg-interactive-viewer'),
                    transformationController: _transform,
                    minScale: 0.4,
                    maxScale: 3.5,
                    constrained: false,
                    boundaryMargin: const EdgeInsets.all(240),
                    child: GestureDetector(
                      key: const ValueKey('kg-canvas-gesture'),
                      behavior: HitTestBehavior.opaque,
                      onTapUp: (details) {
                        GraphNodeDto? hit;
                        var bestDist = 28.0;
                        for (final node in sg.nodes) {
                          final p = positions[node.id];
                          if (p == null) continue;
                          final d = (details.localPosition - p).distance;
                          if (d <= bestDist) {
                            bestDist = d;
                            hit = node;
                          }
                        }
                        if (hit != null) {
                          setState(() => _localSelectedId = hit!.id);
                          _ensureNodePreview(hit);
                          widget.onNodeSelected?.call(hit);
                        }
                      },
                      child: SizedBox(
                        width: canvasSize.width,
                        height: canvasSize.height,
                        child: CustomPaint(
                          painter: _KnowledgeGraphPainter(
                            nodes: sg.nodes,
                            edges: sg.edges,
                            positions: positions,
                            selectedId: _activeSelectedId,
                            centerId: sg.centerFileId,
                            labelColor: Theme.of(context).colorScheme.onSurface,
                            edgeColor: surfaces.hairline.withValues(alpha: 0.35),
                            highlightColor: surfaces.accentPrimary,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              );
              if (showSideDrawer) {
                return Stack(
                  children: [
                    viewerWidget,
                    Positioned(
                      top: 10,
                      right: 10,
                      bottom: 10,
                      width: 290,
                      child: _buildNodeDrawer(
                        context,
                        activeNode,
                        relatedForActive,
                      ),
                    ),
                  ],
                );
              }
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  viewerWidget,
                  if (activeNode != null) ...[
                    const SizedBox(height: 8),
                    _buildNodeDrawer(
                      context,
                      activeNode,
                      relatedForActive,
                    ),
                  ],
                ],
              );
            },
          ),
        ],
      ),
    );
  }

  Widget _buildNodeDrawer(
    BuildContext context,
    GraphNodeDto node,
    List<GraphNodeDto> related,
  ) {
    final surfaces = NexusSurfaceColors.of(context);
    final color = graphNodeColor(node.modality);
    final preview = _nodePreviewCache[node.fileId];

    return NexusGlassCard(
      key: const ValueKey('kg-node-drawer'),
      padding: const EdgeInsets.all(12),
      enableHoverGlow: false,
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Container(
                  width: 10,
                  height: 10,
                  decoration: BoxDecoration(color: color, shape: BoxShape.circle),
                ),
                const SizedBox(width: 8),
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
                IconButton(
                  tooltip: 'Close node preview',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.close, size: 17),
                  onPressed: () => setState(() => _localSelectedId = null),
                ),
              ],
            ),
            const SizedBox(height: 4),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: [
                NexusStatusPill(
                  icon: Icons.label_outline,
                  label: node.modality,
                  color: color,
                ),
                if (node.sizeBytes > 0)
                  NexusStatusPill(
                    icon: Icons.data_usage_outlined,
                    label: formatBytes(node.sizeBytes),
                    color: surfaces.accentPrimary,
                  ),
              ],
            ),
            const SizedBox(height: 8),
            Text(
              preview ?? 'Loading preview...',
              maxLines: 5,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.bodySmall,
            ),
            if (related.isNotEmpty) ...[
              const SizedBox(height: 10),
              Text(
                'Top Related (${related.length})',
                style: Theme.of(context).textTheme.labelMedium,
              ),
              const SizedBox(height: 4),
              for (final r in related)
                Padding(
                  padding: const EdgeInsets.only(bottom: 2),
                  child: Text(
                    '• ${r.label}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: Theme.of(context).colorScheme.onSurfaceVariant,
                        ),
                  ),
                ),
            ],
            const SizedBox(height: 10),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: [
                FilledButton.icon(
                  key: const ValueKey('kg-launch-focus-space'),
                  onPressed: () => showFocusSpaceSheet(
                    context,
                    repository: widget.repository,
                    anchorNode: node,
                    relatedNodes: related,
                  ),
                  icon: const Icon(Icons.space_dashboard_outlined, size: 16),
                  label: const Text('Launch Focus Space'),
                ),
                OutlinedButton.icon(
                  onPressed: () => showNexusFilePreview(
                    context,
                    repository: widget.repository,
                    fileId: node.fileId,
                    displayName: node.label,
                    relPath: node.relPath.isNotEmpty ? node.relPath : node.label,
                    rootId: node.rootId,
                    ext: node.ext,
                  ),
                  icon: const Icon(Icons.visibility_outlined, size: 16),
                  label: const Text('Open Reader'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _legendDot(String label, Color color) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Container(
          width: 9,
          height: 9,
          decoration: BoxDecoration(color: color, shape: BoxShape.circle),
        ),
        const SizedBox(width: 4),
        Text(label, style: const TextStyle(fontSize: 11)),
      ],
    );
  }
}

class _KnowledgeGraphPainter extends CustomPainter {
  _KnowledgeGraphPainter({
    required this.nodes,
    required this.edges,
    required this.positions,
    required this.selectedId,
    required this.centerId,
    required this.labelColor,
    required this.edgeColor,
    required this.highlightColor,
  });

  final List<GraphNodeDto> nodes;
  final List<GraphEdgeDto> edges;
  final Map<String, Offset> positions;
  final String? selectedId;
  final String? centerId;
  final Color labelColor;
  final Color edgeColor;
  final Color highlightColor;

  @override
  void paint(Canvas canvas, Size size) {
    // Draw edges first so nodes sit crisply above them
    for (final e in edges) {
      final p1 = positions[e.source];
      final p2 = positions[e.target];
      if (p1 == null || p2 == null) continue;
      final connected =
          selectedId != null && (e.source == selectedId || e.target == selectedId);
      final paint = Paint()
        ..color = connected
            ? highlightColor.withValues(alpha: 0.85)
            : edgeColor.withValues(alpha: (0.25 + e.weight * 0.45).clamp(0.2, 0.7))
        ..strokeWidth = connected ? 2.4 : (1.0 + e.weight * 1.4);
      canvas.drawLine(p1, p2, paint);
    }

    for (final node in nodes) {
      final pos = positions[node.id];
      if (pos == null) continue;
      final isSelected = node.id == selectedId;
      final isCenter = node.id == centerId;
      final color = graphNodeColor(node.modality);
      final radius = isSelected ? 17.0 : (isCenter ? 15.0 : 12.0);

      if (isSelected || isCenter) {
        final glow = Paint()
          ..color = color.withValues(alpha: isSelected ? 0.34 : 0.22)
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 10);
        canvas.drawCircle(pos, radius + 5, glow);
      }

      canvas.drawCircle(
        pos,
        radius,
        Paint()..color = color.withValues(alpha: 0.9),
      );
      canvas.drawCircle(
        pos,
        radius,
        Paint()
          ..style = PaintingStyle.stroke
          ..strokeWidth = isSelected ? 2.5 : 1.2
          ..color = isSelected ? Colors.white : Colors.white.withValues(alpha: 0.4),
      );

      final tp = TextPainter(
        text: TextSpan(
          text: node.label,
          style: TextStyle(
            color: labelColor.withValues(alpha: isSelected ? 1.0 : 0.86),
            fontSize: isSelected ? 11.5 : 10.5,
            fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
          ),
        ),
        maxLines: 1,
        ellipsis: '…',
        textDirection: TextDirection.ltr,
      )..layout(maxWidth: 112);
      tp.paint(canvas, Offset(pos.dx - tp.width / 2, pos.dy + radius + 4));
    }
  }

  @override
  bool shouldRepaint(covariant _KnowledgeGraphPainter oldDelegate) {
    return oldDelegate.nodes != nodes ||
        oldDelegate.edges != edges ||
        oldDelegate.selectedId != selectedId ||
        oldDelegate.centerId != centerId;
  }
}
