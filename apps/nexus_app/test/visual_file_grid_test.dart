import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/modality_views.dart';

class _GridFakeRepo extends UnlinkedEngineRepository {
  final List<int> requestedOffsets = [];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: 'C:/none.png',
        sourcePath: 'C:/none.png',
        kind: 'unavailable',
        ext: 'md',
        maxPx: maxPx,
      );

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async {
    requestedOffsets.add(request.offset);
    final start = request.offset;
    final count = (start + 24 <= 30) ? 24 : (30 - start).clamp(0, 24);
    final hits = List<RichSearchHitDto>.generate(
      count,
      (i) => RichSearchHitDto(
        fileId: start + i + 1,
        displayName: 'doc_${start + i + 1}.pdf',
        relPath: 'docs/doc_${start + i + 1}.pdf',
        rootId: 'root-downloads-1797946139038',
        ext: 'pdf',
        sizeBytes: 2048,
        score: 1.0,
      ),
    );
    return SearchPageDto(hits: hits, totalHits: 30);
  }
}

void main() {
  testWidgets('Modality view defaults to GridView.builder, toggles to List, and infinite-scrolls',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _GridFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: NexusModalityView(
            kind: NexusModalityKind.documents,
            repository: repo,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('modality-grid-view')), findsOneWidget);
    expect(find.byKey(const ValueKey('modality-list-view')), findsNothing);
    expect(find.text('Showing 24 of 30'), findsOneWidget);
    expect(find.text('Previous'), findsNothing);
    expect(find.text('Next'), findsNothing);

    // Hover reveals quick-action Preview tooltip button.
    final gesture = await tester.createGesture(kind: PointerDeviceKind.mouse);
    await gesture.addPointer(location: Offset.zero);
    addTearDown(gesture.removePointer);
    await gesture.moveTo(tester.getCenter(find.text('doc_1.pdf')));
    await tester.pumpAndSettle();
    expect(find.byTooltip('Preview'), findsOneWidget);

    // Infinite scroll loads remaining 6 items (total 30 of 30).
    await tester.drag(
      find.byKey(const ValueKey('modality-grid-view')),
      const Offset(0, -1600),
    );
    await tester.pumpAndSettle();
    expect(repo.requestedOffsets, contains(24));
    expect(find.text('Showing 30 of 30'), findsOneWidget);

    // Toggle to ListView cleanly.
    await tester.tap(find.byTooltip('List view'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('modality-list-view')), findsOneWidget);
    expect(find.byKey(const ValueKey('modality-grid-view')), findsNothing);
  });
}
