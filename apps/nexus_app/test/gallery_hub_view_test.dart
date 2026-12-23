import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/gallery_hub_view.dart';

class _GalleryFakeRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'r-pics',
          label: 'Pictures',
          canonicalUri: r'C:\Pictures',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 0,
        ),
      ];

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
              displayName: 'nature_walk.jpg',
              relPath: 'Camera/nature_walk.jpg',
              rootId: 'r-pics',
              ext: 'jpg',
              sizeBytes: 512000,
              mtimeMs: 1797897600000,
              width: 1920,
              height: 1080,
            ),
          ],
        ),
      ];

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async =>
      const [
        FolderSummaryDto(
          rootId: 'r-pics',
          relPath: 'Camera',
          name: 'Camera',
          itemCount: 12,
          totalBytes: 42 * 1024 * 1024,
          coverFileId: 1,
          previewFileIds: [1],
        ),
      ];
}

void main() {
  testWidgets(
      'GalleryHubView desktop shows segmented switcher, single overflow menu, and folder filter chip',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    var settingsOpened = false;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: GalleryHubView(
            repository: _GalleryFakeRepo(),
            onOpenSettings: () => settingsOpened = true,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('gallery-hub-header')), findsOneWidget);
    expect(find.byKey(const ValueKey('gallery-desktop-switcher')), findsOneWidget);
    expect(find.byKey(const ValueKey('gallery-compact-bottom-bar')), findsNothing);
    expect(find.text('December 2026'), findsOneWidget);

    // Switch to Folders via desktop segmented switcher.
    await tester.tap(find.text('Folders'));
    await tester.pumpAndSettle();
    expect(find.text('Camera'), findsOneWidget);
    expect(find.text('12 items · 42.0 MiB'), findsOneWidget);
    // Only the single Gallery header overflow menu is visible (no duplicate).
    expect(find.byKey(const ValueKey('folders-overflow-menu')), findsNothing);
    expect(find.byKey(const ValueKey('gallery-overflow-menu')), findsOneWidget);

    // Tap Camera folder card -> returns to Photos with active folder filter chip.
    await tester.tap(find.byKey(const ValueKey('folder-card-r-pics-Camera')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('gallery-folder-filter-chip')), findsOneWidget);
    expect(find.text('December 2026'), findsOneWidget);

    // Open Gallery overflow menu -> Settings callback triggers.
    await tester.tap(find.byKey(const ValueKey('gallery-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    expect(settingsOpened, isTrue);
    expect(tester.takeException(), isNull);
  });

  testWidgets(
      'GalleryHubView compact (<600px) renders bottom Photos/Folders bar with zero overflow',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: GalleryHubView(repository: _GalleryFakeRepo()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('gallery-desktop-switcher')), findsNothing);
    expect(find.byKey(const ValueKey('gallery-compact-bottom-bar')), findsOneWidget);
    expect(find.text('December 2026'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('gallery-tab-folders')));
    await tester.pumpAndSettle();
    expect(find.text('Camera'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('gallery-tab-photos')));
    await tester.pumpAndSettle();
    expect(find.text('December 2026'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
