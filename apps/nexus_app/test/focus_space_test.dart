import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/knowledge_graph_canvas.dart';

class _FakeFocusRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<FilePreviewDto> previewFile(
    int fileId, {
    int maxBytes = 4194304,
  }) async =>
      TextFilePreviewDto(
        fileId: fileId,
        mime: 'text/plain',
        text: 'Preview text for node #$fileId',
        headings: const [],
        hasWarnings: false,
        untrusted: true,
      );
}

void main() {
  const nodes = [
    GraphNodeDto(
      id: '1',
      fileId: 1,
      label: 'anchor.md',
      modality: 'document',
      cluster: 'r1',
      rootId: 'r1',
      relPath: 'anchor.md',
      ext: 'md',
      sizeBytes: 2048,
    ),
    GraphNodeDto(
      id: '2',
      fileId: 2,
      label: 'related_a.md',
      modality: 'document',
      cluster: 'r1',
      rootId: 'r1',
      relPath: 'related_a.md',
      ext: 'md',
      sizeBytes: 1024,
    ),
    GraphNodeDto(
      id: '3',
      fileId: 3,
      label: 'related_b.png',
      modality: 'image',
      cluster: 'r1',
      rootId: 'r1',
      relPath: 'related_b.png',
      ext: 'png',
      sizeBytes: 4096,
    ),
  ];
  const edges = [
    GraphEdgeDto(source: '1', target: '2', weight: 0.9, reason: 'shared entity'),
    GraphEdgeDto(source: '1', target: '3', weight: 0.7, reason: 'shared tag'),
  ];

  testWidgets(
      'Tapping graph node opens floating drawer and launches Focus Space split view',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: KnowledgeGraphCanvas(
            repository: _FakeFocusRepo(),
            subgraphOverride: const KnowledgeGraphSubgraphDto(
              centerFileId: '1',
              nodes: nodes,
              edges: edges,
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    final pos = computeFruchtermanReingoldLayout(
      nodes,
      edges,
      const Size(900, 560),
    )['1']!;
    final origin = tester.getTopLeft(
      find.byKey(const ValueKey('kg-canvas-gesture')),
    );
    await tester.tapAt(origin + pos);
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('kg-node-drawer')), findsOneWidget);
    expect(find.text('Preview text for node #1'), findsOneWidget);
    expect(find.text('Top Related (2)'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('kg-launch-focus-space')));
    await tester.pumpAndSettle();

    expect(find.text('Focus Space'), findsOneWidget);
    expect(find.byKey(const ValueKey('focus-pane-1')), findsOneWidget);
    expect(find.byKey(const ValueKey('focus-pane-2')), findsOneWidget);
    expect(find.text('Preview text for node #2'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
