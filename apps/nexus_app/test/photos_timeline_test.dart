import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/photos_timeline_view.dart';
import 'package:nexus_app/shared/widgets/media_info_panel.dart';
import 'package:nexus_app/shared/widgets/media_viewer_overlay.dart';

class _TimelineFakeRepo extends UnlinkedEngineRepository {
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
              displayName: 'sunset_wide.jpg',
              relPath: 'photos/sunset_wide.jpg',
              rootId: 'root-pictures-1797946139038',
              ext: 'jpg',
              sizeBytes: 300000,
              mtimeMs: 1797897600000,
              width: 3840,
              height: 2160,
              capturedAtMs: 1797897600000,
              cameraMake: 'Google',
              cameraModel: 'Pixel 9 Pro',
              lensModel: '24mm f/1.7',
              gpsLat: 12.97159,
              gpsLon: 77.59456,
              dateSource: 'exif',
            ),
            MediaTimelineItemDto(
              fileId: 2,
              displayName: 'portrait_selfie.jpg',
              relPath: 'photos/portrait_selfie.jpg',
              rootId: 'root-pictures-1797946139038',
              ext: 'jpg',
              sizeBytes: 150000,
              mtimeMs: 1797811200000,
              width: 1080,
              height: 1920,
            ),
          ],
        ),
        MediaTimelineBucketDto(
          monthKey: '2026-11',
          items: [
            MediaTimelineItemDto(
              fileId: 3,
              displayName: 'square_icon.png',
              relPath: 'photos/square_icon.png',
              rootId: 'root-pictures-1797946139038',
              ext: 'png',
              sizeBytes: 80000,
              mtimeMs: 1795000000000,
              width: 512,
              height: 512,
            ),
          ],
        ),
      ];
}

void main() {
  testWidgets('PhotosTimelineView groups by Month Year and filters by orientation & resolution',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: PhotosTimelineView(repository: _TimelineFakeRepo()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('December 2026'), findsOneWidget);
    expect(find.text('November 2026'), findsOneWidget);
    expect(find.text('sunset_wide.jpg'), findsOneWidget);
    expect(find.text('portrait_selfie.jpg'), findsOneWidget);
    expect(find.text('square_icon.png'), findsOneWidget);

    // Filter to Portrait -> only portrait_selfie.jpg remains.
    await tester.tap(find.widgetWithText(ChoiceChip, 'Portrait'));
    await tester.pumpAndSettle();
    expect(find.text('portrait_selfie.jpg'), findsOneWidget);
    expect(find.text('sunset_wide.jpg'), findsNothing);
    expect(find.text('square_icon.png'), findsNothing);

    // Reset orientation, filter to 4K+ -> only sunset_wide.jpg remains.
    await tester.tap(find.widgetWithText(ChoiceChip, 'All'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(ChoiceChip, '4K+'));
    await tester.pumpAndSettle();
    expect(find.text('sunset_wide.jpg'), findsOneWidget);
    expect(find.text('portrait_selfie.jpg'), findsNothing);

    // Placeholder filename-heuristic Smart Categories carousel is removed (11.1.2).
    await tester.tap(find.widgetWithText(ChoiceChip, 'Any Res'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('smart-category-carousel')), findsNothing);
    expect(find.text('portrait_selfie.jpg'), findsOneWidget);
    expect(find.text('sunset_wide.jpg'), findsOneWidget);

    // Dense mode default + fast-scroll scrub handle + toggle to Cards mode.
    expect(find.byKey(const ValueKey('timeline-scrub-handle')), findsOneWidget);
    expect(find.text('Dense'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('timeline-density-toggle')));
    await tester.pumpAndSettle();
    expect(find.text('Cards'), findsOneWidget);
    expect(find.text('sunset_wide.jpg'), findsOneWidget);

    // Real EXIF filters: Has GPS, Camera EXIF & dynamic Camera model chip.
    await tester.tap(find.byKey(const ValueKey('timeline-filter-gps')));
    await tester.pumpAndSettle();
    expect(find.text('sunset_wide.jpg'), findsOneWidget);
    expect(find.text('portrait_selfie.jpg'), findsNothing);
    await tester.tap(find.byKey(const ValueKey('timeline-filter-gps')));
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('timeline-filter-camera-Pixel 9 Pro')));
    await tester.pumpAndSettle();
    expect(find.text('sunset_wide.jpg'), findsOneWidget);
    expect(find.text('square_icon.png'), findsNothing);

    // RefreshIndicator is present for pull-to-refresh.
    expect(find.byType(RefreshIndicator), findsOneWidget);
  });

  testWidgets('MediaInfoPanel displays real EXIF camera, lens, and GPS metadata',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: MediaInfoPanel(
            repository: _TimelineFakeRepo(),
            roots: const [],
            item: const MediaViewerItem(
              fileId: 1,
              rootId: 'r1',
              relPath: 'Camera/IMG_1.jpg',
              displayName: 'IMG_1.jpg',
              ext: 'jpg',
              sizeBytes: 204800,
              mtimeMs: 1797897600000,
              capturedAtMs: 1780000000000,
              cameraMake: 'Google',
              cameraModel: 'Pixel 9 Pro',
              lensModel: '24mm f/1.7',
              gpsLat: 12.97159,
              gpsLon: 77.59456,
              dateSource: 'exif',
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Captured (EXIF)'), findsOneWidget);
    expect(find.text('Google Pixel 9 Pro'), findsOneWidget);
    expect(find.text('24mm f/1.7'), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-info-gps')), findsOneWidget);
    expect(find.text('12.97159, 77.59456'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
