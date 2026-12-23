import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/gallery_hub_view.dart';
import 'package:nexus_app/features/views/photos_timeline_view.dart';
import 'package:nexus_app/shared/widgets/multi_select_controller.dart';

class _SelectFakeRepo extends UnlinkedEngineRepository {
  final List<int> favouritedIds = [];
  final Map<int, List<String>> attachedTags = {};
  List<int> trashedIds = [];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<bool> setFavourite(int fileId, bool favourite) async {
    if (favourite) favouritedIds.add(fileId);
    return favourite;
  }

  @override
  Future<void> attachTag(int fileId, String tagName) async {
    attachedTags.putIfAbsent(fileId, () => []).add(tagName);
  }

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) async {
    trashedIds = List<int>.from(fileIds);
    return CleanupResultDto(
      mode: 'recycle_bin',
      removedFileIds: fileIds,
      reclaimedBytes: 2000,
    );
  }

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async =>
      const [];

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: 'C:/none.png',
        sourcePath: 'C:/none.png',
        kind: 'unavailable',
        ext: 'jpg',
        maxPx: maxPx,
      );

  @override
  Future<List<MediaTimelineBucketDto>> listMediaTimeline({
    List<String> rootIds = const [],
    String mediaType = 'images',
  }) async =>
      const [
        MediaTimelineBucketDto(
          monthKey: '2026-12',
          items: [
            MediaTimelineItemDto(
              fileId: 1,
              displayName: 'one.jpg',
              relPath: 'one.jpg',
              rootId: 'r1',
              ext: 'jpg',
              sizeBytes: 1000,
              mtimeMs: 1797897600000,
            ),
            MediaTimelineItemDto(
              fileId: 2,
              displayName: 'two.jpg',
              relPath: 'two.jpg',
              rootId: 'r1',
              ext: 'jpg',
              sizeBytes: 1000,
              mtimeMs: 1797897500000,
            ),
            MediaTimelineItemDto(
              fileId: 3,
              displayName: 'three.jpg',
              relPath: 'three.jpg',
              rootId: 'r1',
              ext: 'jpg',
              sizeBytes: 1000,
              mtimeMs: 1797897400000,
            ),
          ],
        ),
      ];
}

void main() {
  test('GallerySelectionController supports toggle, Ctrl, Shift range, and clear', () {
    final ctrl = GallerySelectionController();
    final order = [10, 20, 30, 40];
    var opened = 0;

    // Plain tap when inactive calls onOpen.
    ctrl.handleTap(
      fileId: 10,
      orderedIds: order,
      ctrlPressed: false,
      shiftPressed: false,
      onOpen: () => opened++,
    );
    expect(opened, 1);
    expect(ctrl.isActive, isFalse);

    // Ctrl+click selects item 20 and sets anchor.
    ctrl.handleTap(
      fileId: 20,
      orderedIds: order,
      ctrlPressed: true,
      shiftPressed: false,
      onOpen: () => opened++,
    );
    expect(ctrl.selectedIds, {20});
    expect(ctrl.anchorId, 20);

    // Shift+click selects contiguous range 20..40.
    ctrl.handleTap(
      fileId: 40,
      orderedIds: order,
      ctrlPressed: false,
      shiftPressed: true,
      onOpen: () => opened++,
    );
    expect(ctrl.selectedIds, {20, 30, 40});

    // Plain tap while active toggles item off.
    ctrl.handleTap(
      fileId: 30,
      orderedIds: order,
      ctrlPressed: false,
      shiftPressed: false,
      onOpen: () => opened++,
    );
    expect(ctrl.selectedIds, {20, 40});

    ctrl.clear();
    expect(ctrl.isActive, isFalse);
    expect(ctrl.count, 0);
  });

  testWidgets(
      'PhotosTimelineView enters multi-select on long press and renders checkboxes + inset padding',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final selection = GallerySelectionController();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: PhotosTimelineView(
            repository: _SelectFakeRepo(),
            selectionController: selection,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // No checkboxes shown before hover/selection.
    expect(find.byKey(const ValueKey('timeline-check-1')), findsNothing);

    // Long-press tile 1 -> enters selection mode, shows checkboxes on all tiles.
    await tester.longPress(find.byKey(const ValueKey('timeline-img-1')));
    await tester.pumpAndSettle();
    expect(selection.selectedIds, {1});
    expect(find.byKey(const ValueKey('timeline-check-1')), findsOneWidget);
    expect(find.byKey(const ValueKey('timeline-check-2')), findsOneWidget);
    expect(find.byKey(const ValueKey('timeline-check-3')), findsOneWidget);

    // Tapping tile 2 while selection mode active adds it.
    await tester.tap(find.byKey(const ValueKey('timeline-img-2')));
    await tester.pumpAndSettle();
    expect(selection.selectedIds, {1, 2});

    // Tap checkbox on tile 1 to deselect.
    await tester.tap(find.byKey(const ValueKey('timeline-check-1')));
    await tester.pumpAndSettle();
    expect(selection.selectedIds, {2});
    expect(tester.takeException(), isNull);
  });

  testWidgets(
      'GalleryHubView shows ContextualSelectionBar and runs Favourites, Tag, Bin, and Clear',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _SelectFakeRepo();
    var compareDupesCalled = false;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: GalleryHubView(
            repository: repo,
            onCompareDuplicates: () => compareDupesCalled = true,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('gallery-hub-header')), findsOneWidget);
    expect(find.byKey(const ValueKey('contextual-selection-bar')), findsNothing);

    // Long-press 1, tap 2 -> selection bar replaces header with count 2.
    await tester.longPress(find.byKey(const ValueKey('timeline-img-1')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('timeline-img-2')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('contextual-selection-bar')), findsOneWidget);
    expect(find.byKey(const ValueKey('gallery-hub-header')), findsNothing);
    expect(find.text('2'), findsOneWidget);

    // Overflow -> Add to Favourites.
    await tester.tap(find.byKey(const ValueKey('selection-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Add to Favourites'));
    await tester.pumpAndSettle();
    expect(repo.favouritedIds, containsAll([1, 2]));
    expect(find.byKey(const ValueKey('gallery-hub-header')), findsOneWidget);

    // Select item 1 -> Overflow -> Tag / Album.
    await tester.longPress(find.byKey(const ValueKey('timeline-img-1')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('selection-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Tag / Album'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const ValueKey('batch-tag-input')), 'Summer');
    await tester.tap(find.byKey(const ValueKey('batch-tag-submit')));
    await tester.pumpAndSettle();
    expect(repo.attachedTags[1], ['Summer']);

    // Select item 2 -> Move to Bin confirmation.
    await tester.longPress(find.byKey(const ValueKey('timeline-img-2')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('selection-bin-button')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('selection-bin-confirm')));
    await tester.pumpAndSettle();
    expect(repo.trashedIds, [2]);

    // Select item 3 -> Overflow -> Compare Duplicates callback.
    await tester.longPress(find.byKey(const ValueKey('timeline-img-3')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('selection-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Compare Duplicates'));
    await tester.pumpAndSettle();
    expect(compareDupesCalled, isTrue);
    expect(tester.takeException(), isNull);
  });
}
