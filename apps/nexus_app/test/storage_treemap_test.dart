import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/storage_treemap.dart';

void main() {
  final sampleExts = [
    const TreemapNode(
      id: 'ext:mp4',
      label: '.mp4',
      subtitle: '600 MiB',
      value: 600,
      color: Color(0xFF0284C7),
      ext: 'mp4',
    ),
    const TreemapNode(
      id: 'ext:pdf',
      label: '.pdf',
      subtitle: '300 MiB',
      value: 300,
      color: Color(0xFF0D9488),
      ext: 'pdf',
    ),
    const TreemapNode(
      id: 'ext:zero',
      label: '.tmp',
      subtitle: '0 B',
      value: 0,
      color: Color(0xFF64748B),
      ext: 'tmp',
    ),
  ];

  final sampleRoots = [
    const TreemapNode(
      id: 'root:r1',
      label: 'Videos',
      subtitle: '700 MiB',
      value: 700,
      color: Color(0xFF2563EB),
      rootId: 'r1',
    ),
    const TreemapNode(
      id: 'root:r2',
      label: 'Docs',
      subtitle: '200 MiB',
      value: 200,
      color: Color(0xFF7C3AED),
      rootId: 'r2',
    ),
  ];

  test('computeSquarifiedTreemap conserves area and skips zero values', () {
    const bounds = Rect.fromLTWH(0, 0, 400, 200);
    final tiles = computeSquarifiedTreemap(sampleExts, bounds);
    expect(tiles.length, 2);
    final sumArea = tiles.fold<double>(
      0,
      (acc, t) => acc + t.rect.width * t.rect.height,
    );
    expect(sumArea, closeTo(400 * 200, 0.5));
    expect(tiles.any((t) => t.node.id == 'ext:zero'), isFalse);
  });

  testWidgets('StorageTreemap toggles modes and fires drill-down on click',
      (tester) async {
    tester.view.physicalSize = const Size(900, 700);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    TreemapNode? selected;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: StorageTreemap(
            rootNodes: sampleRoots,
            extensionNodes: sampleExts,
            onSelectNode: (node) => selected = node,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // Tap left side of canvas -> largest extension (.mp4)
    final canvasBox = tester.getRect(
      find.byKey(const ValueKey('storage-treemap-canvas')),
    );
    await tester.tapAt(Offset(canvasBox.left + 20, canvasBox.top + 20));
    await tester.pumpAndSettle();
    expect(selected?.ext, 'mp4');

    // Toggle to Drives / Folders and click legend chip for Docs
    await tester.tap(find.text('Drives / Folders'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('treemap-legend-root:r2')));
    await tester.pumpAndSettle();
    expect(selected?.rootId, 'r2');
  });

  testWidgets('StorageTreemap renders cleanly at compact 400px width',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: SingleChildScrollView(
            child: StorageTreemap(
              rootNodes: sampleRoots,
              extensionNodes: sampleExts,
              onSelectNode: (_) {},
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
    expect(find.text('Storage Treemap'), findsOneWidget);
  });
}
