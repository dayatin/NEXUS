import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/knowledge_graph_canvas.dart';

void main() {
  const nodes = [
    GraphNodeDto(
      id: '1',
      fileId: 1,
      label: 'spec.md',
      modality: 'document',
      cluster: 'r1',
    ),
    GraphNodeDto(
      id: '2',
      fileId: 2,
      label: 'diagram.png',
      modality: 'image',
      cluster: 'r1',
    ),
    GraphNodeDto(
      id: '3',
      fileId: 3,
      label: 'demo.mp4',
      modality: 'video',
      cluster: 'r1',
    ),
  ];
  const edges = [
    GraphEdgeDto(
      source: '1',
      target: '2',
      weight: 0.9,
      reason: '2 shared entities',
    ),
    GraphEdgeDto(
      source: '2',
      target: '3',
      weight: 0.5,
      reason: 'shared tag',
    ),
  ];

  test('computeFruchtermanReingoldLayout is deterministic and stays in bounds',
      () {
    const sz = Size(900, 560);
    final a = computeFruchtermanReingoldLayout(nodes, edges, sz);
    final b = computeFruchtermanReingoldLayout(nodes, edges, sz);
    expect(a.length, 3);
    for (final id in a.keys) {
      expect(a[id], b[id]);
      expect(a[id]!.dx, inInclusiveRange(0, sz.width));
      expect(a[id]!.dy, inInclusiveRange(0, sz.height));
    }
  });

  testWidgets('KnowledgeGraphCanvas renders nodes, legend, and fires tap selection',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    GraphNodeDto? picked;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: KnowledgeGraphCanvas(
            repository: const UnlinkedEngineRepository(),
            subgraphOverride: const KnowledgeGraphSubgraphDto(
              centerFileId: '1',
              nodes: nodes,
              edges: edges,
            ),
            onNodeSelected: (n) => picked = n,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('3 nodes · 2 edges'), findsOneWidget);
    expect(find.text('Documents'), findsOneWidget);
    expect(find.text('Images'), findsOneWidget);
    expect(find.byKey(const ValueKey('kg-interactive-viewer')), findsOneWidget);

    final pos = computeFruchtermanReingoldLayout(
      nodes,
      edges,
      const Size(900, 560),
    )['1']!;
    final canvasOrigin = tester.getTopLeft(
      find.byKey(const ValueKey('kg-canvas-gesture')),
    );
    await tester.tapAt(canvasOrigin + pos);
    await tester.pumpAndSettle();
    expect(picked?.id, '1');
  });

  testWidgets('KnowledgeGraphCanvas renders cleanly at compact 400px width',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: const Scaffold(
          body: SingleChildScrollView(
            child: KnowledgeGraphCanvas(
              repository: UnlinkedEngineRepository(),
              subgraphOverride: KnowledgeGraphSubgraphDto(
                nodes: nodes,
                edges: edges,
              ),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
    expect(find.text('3 nodes · 2 edges'), findsOneWidget);
  });
}
