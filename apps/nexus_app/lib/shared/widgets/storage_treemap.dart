import 'dart:math' as math;

import 'package:flutter/material.dart';
import '../../core/theme/nexus_theme.dart';
import 'nexus_glass_card.dart';

/// Input datum for a squarified [StorageTreemap] tile.
class TreemapNode {
  const TreemapNode({
    required this.id,
    required this.label,
    required this.subtitle,
    required this.value,
    required this.color,
    this.rootId,
    this.ext,
  });

  final String id;
  final String label;
  final String subtitle;
  final double value;
  final Color color;
  final String? rootId;
  final String? ext;
}

/// Positioned rectangle returned by [computeSquarifiedTreemap].
class TreemapTile {
  const TreemapTile({required this.node, required this.rect});

  final TreemapNode node;
  final Rect rect;
}

/// Compute a deterministic squarified treemap layout (Bruls–Huizing–van Wijk).
///
/// Positive-value nodes are sorted descending and packed inside [bounds] with minimal
/// worst-case aspect ratio. Zero/negative/non-finite entries are ignored safely.
List<TreemapTile> computeSquarifiedTreemap(
  List<TreemapNode> nodes,
  Rect bounds,
) {
  if (bounds.width <= 0 || bounds.height <= 0 || nodes.isEmpty) {
    return const [];
  }
  final valid = nodes
      .where((n) => n.value.isFinite && n.value > 0)
      .toList(growable: true)
    ..sort((a, b) => b.value.compareTo(a.value));
  if (valid.isEmpty) return const [];

  final totalValue = valid.fold<double>(0, (acc, n) => acc + n.value);
  if (totalValue <= 0) return const [];

  final totalArea = bounds.width * bounds.height;
  final areas = valid
      .map((n) => MapEntry(n, n.value * totalArea / totalValue))
      .toList(growable: false);

  final out = <TreemapTile>[];
  var remaining = bounds;
  var index = 0;

  double worstRatio(List<MapEntry<TreemapNode, double>> row, double side) {
    if (row.isEmpty || side <= 0) return double.infinity;
    var sum = 0.0;
    var maxA = 0.0;
    var minA = double.infinity;
    for (final entry in row) {
      final a = entry.value;
      sum += a;
      if (a > maxA) maxA = a;
      if (a < minA) minA = a;
    }
    if (minA <= 0 || sum <= 0) return double.infinity;
    final s2 = side * side;
    final sum2 = sum * sum;
    return math.max((s2 * maxA) / sum2, sum2 / (s2 * minA));
  }

  void layoutRow(List<MapEntry<TreemapNode, double>> row) {
    final rowArea = row.fold<double>(0, (acc, e) => acc + e.value);
    if (rowArea <= 0) return;
    final horizontal = remaining.width >= remaining.height;
    if (horizontal) {
      final colWidth =
          (rowArea / remaining.height).clamp(0.0, remaining.width);
      var y = remaining.top;
      for (final entry in row) {
        final h = colWidth > 0 ? entry.value / colWidth : 0.0;
        out.add(
          TreemapTile(
            node: entry.key,
            rect: Rect.fromLTWH(remaining.left, y, colWidth, h),
          ),
        );
        y += h;
      }
      remaining = Rect.fromLTWH(
        remaining.left + colWidth,
        remaining.top,
        math.max(0, remaining.width - colWidth),
        remaining.height,
      );
    } else {
      final rowHeight =
          (rowArea / remaining.width).clamp(0.0, remaining.height);
      var x = remaining.left;
      for (final entry in row) {
        final w = rowHeight > 0 ? entry.value / rowHeight : 0.0;
        out.add(
          TreemapTile(
            node: entry.key,
            rect: Rect.fromLTWH(x, remaining.top, w, rowHeight),
          ),
        );
        x += w;
      }
      remaining = Rect.fromLTWH(
        remaining.left,
        remaining.top + rowHeight,
        remaining.width,
        math.max(0, remaining.height - rowHeight),
      );
    }
  }

  while (index < areas.length) {
    final side = math.min(remaining.width, remaining.height);
    if (side <= 0) break;
    final row = <MapEntry<TreemapNode, double>>[areas[index++]];
    var bestWorst = worstRatio(row, side);
    while (index < areas.length) {
      final candidate = areas[index];
      final nextRow = [...row, candidate];
      final nextWorst = worstRatio(nextRow, side);
      if (nextWorst <= bestWorst) {
        row.add(candidate);
        bestWorst = nextWorst;
        index++;
      } else {
        break;
      }
    }
    layoutRow(row);
  }

  return out;
}

/// Interactive squarified drill-down storage treemap (`Subphase 4.2.2`).
class StorageTreemap extends StatefulWidget {
  const StorageTreemap({
    super.key,
    required this.rootNodes,
    required this.extensionNodes,
    required this.onSelectNode,
    this.height = 220,
  });

  final List<TreemapNode> rootNodes;
  final List<TreemapNode> extensionNodes;
  final ValueChanged<TreemapNode> onSelectNode;
  final double height;

  @override
  State<StorageTreemap> createState() => _StorageTreemapState();
}

class _StorageTreemapState extends State<StorageTreemap> {
  bool _byExtension = true;
  String? _hoveredId;

  List<TreemapNode> get _activeNodes {
    if (_byExtension && widget.extensionNodes.isNotEmpty) {
      return widget.extensionNodes;
    }
    if (!_byExtension && widget.rootNodes.isNotEmpty) {
      return widget.rootNodes;
    }
    return widget.extensionNodes.isNotEmpty
        ? widget.extensionNodes
        : widget.rootNodes;
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final nodes = _activeNodes;
    if (nodes.isEmpty) {
      return const SizedBox.shrink();
    }
    TreemapNode? hoveredNode;
    if (_hoveredId != null) {
      for (final n in nodes) {
        if (n.id == _hoveredId) {
          hoveredNode = n;
          break;
        }
      }
    }

    return NexusGlassCard(
      key: const ValueKey('storage-treemap-card'),
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      enableHoverGlow: false,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Wrap(
            spacing: 10,
            runSpacing: 8,
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    Icons.dashboard_outlined,
                    size: 18,
                    color: surfaces.accentPrimary,
                  ),
                  const SizedBox(width: 8),
                  Text(
                    'Storage Treemap',
                    style: Theme.of(context).textTheme.titleMedium?.copyWith(
                          fontWeight: FontWeight.w600,
                        ),
                  ),
                ],
              ),
              if (widget.rootNodes.isNotEmpty &&
                  widget.extensionNodes.isNotEmpty)
                SegmentedButton<bool>(
                  key: const ValueKey('treemap-mode-toggle'),
                  segments: const [
                    ButtonSegment<bool>(
                      value: true,
                      label: Text('Extensions'),
                    ),
                    ButtonSegment<bool>(
                      value: false,
                      label: Text('Drives / Folders'),
                    ),
                  ],
                  selected: {_byExtension},
                  onSelectionChanged: (sel) => setState(() {
                    _byExtension = sel.first;
                    _hoveredId = null;
                  }),
                ),
            ],
          ),
          const SizedBox(height: 10),
          LayoutBuilder(
            builder: (ctx, constraints) {
              final size = Size(constraints.maxWidth, widget.height);
              final tiles = computeSquarifiedTreemap(
                nodes,
                Offset.zero & size,
              );
              return MouseRegion(
                cursor: SystemMouseCursors.click,
                onExit: (_) => setState(() => _hoveredId = null),
                onHover: (event) {
                  String? hitId;
                  for (final tile in tiles) {
                    if (tile.rect.contains(event.localPosition)) {
                      hitId = tile.node.id;
                      break;
                    }
                  }
                  if (hitId != _hoveredId) {
                    setState(() => _hoveredId = hitId);
                  }
                },
                child: GestureDetector(
                  key: const ValueKey('storage-treemap-canvas'),
                  behavior: HitTestBehavior.opaque,
                  onTapUp: (details) {
                    for (final tile in tiles) {
                      if (tile.rect.contains(details.localPosition)) {
                        widget.onSelectNode(tile.node);
                        break;
                      }
                    }
                  },
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                    child: SizedBox(
                      width: size.width,
                      height: size.height,
                      child: CustomPaint(
                        painter: _TreemapPainter(
                          tiles: tiles,
                          hoveredId: _hoveredId,
                          dividerColor: surfaces.canvas,
                          highlightColor: surfaces.accentPrimary,
                        ),
                      ),
                    ),
                  ),
                ),
              );
            },
          ),
          const SizedBox(height: 8),
          Text(
            hoveredNode != null
                ? '${hoveredNode.label} · ${hoveredNode.subtitle} — click to inspect in Size Explorer'
                : 'Click any block to drill down into Size Explorer.',
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: [
              for (final node in nodes.take(8))
                ActionChip(
                  key: ValueKey('treemap-legend-${node.id}'),
                  avatar: CircleAvatar(
                    backgroundColor: node.color,
                    radius: 6,
                  ),
                  label: Text('${node.label} (${node.subtitle})'),
                  onPressed: () => widget.onSelectNode(node),
                ),
            ],
          ),
        ],
      ),
    );
  }
}

class _TreemapPainter extends CustomPainter {
  _TreemapPainter({
    required this.tiles,
    required this.hoveredId,
    required this.dividerColor,
    required this.highlightColor,
  });

  final List<TreemapTile> tiles;
  final String? hoveredId;
  final Color dividerColor;
  final Color highlightColor;

  @override
  void paint(Canvas canvas, Size size) {
    final bgPaint = Paint()..color = dividerColor;
    canvas.drawRect(Offset.zero & size, bgPaint);

    for (final tile in tiles) {
      final inset = tile.rect.deflate(1.5);
      if (inset.width <= 0 || inset.height <= 0) continue;
      final isHovered = tile.node.id == hoveredId;
      final rrect = RRect.fromRectAndRadius(inset, const Radius.circular(6));

      final fill = Paint()
        ..color = tile.node.color.withValues(alpha: isHovered ? 0.92 : 0.72);
      canvas.drawRRect(rrect, fill);

      final border = Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = isHovered ? 2.0 : 1.0
        ..color = isHovered
            ? highlightColor
            : Colors.white.withValues(alpha: 0.14);
      canvas.drawRRect(rrect, border);

      if (inset.width >= 68 && inset.height >= 36) {
        final maxW = inset.width - 12;
        final titlePainter = TextPainter(
          text: TextSpan(
            text: tile.node.label,
            style: const TextStyle(
              color: Colors.white,
              fontSize: 12,
              fontWeight: FontWeight.w700,
              shadows: [Shadow(color: Colors.black54, blurRadius: 2)],
            ),
          ),
          maxLines: 1,
          ellipsis: '…',
          textDirection: TextDirection.ltr,
        )..layout(maxWidth: maxW);
        titlePainter.paint(canvas, Offset(inset.left + 6, inset.top + 6));

        if (inset.height >= 54) {
          final subPainter = TextPainter(
            text: TextSpan(
              text: tile.node.subtitle,
              style: TextStyle(
                color: Colors.white.withValues(alpha: 0.88),
                fontSize: 10.5,
                fontWeight: FontWeight.w500,
                shadows: const [Shadow(color: Colors.black54, blurRadius: 2)],
              ),
            ),
            maxLines: 1,
            ellipsis: '…',
            textDirection: TextDirection.ltr,
          )..layout(maxWidth: maxW);
          subPainter.paint(canvas, Offset(inset.left + 6, inset.top + 23));
        }
      }
    }
  }

  @override
  bool shouldRepaint(covariant _TreemapPainter oldDelegate) {
    return oldDelegate.tiles != tiles || oldDelegate.hoveredId != hoveredId;
  }
}
