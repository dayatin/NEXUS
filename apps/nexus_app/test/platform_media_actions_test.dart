import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/bridge/platform_media_actions.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/photos_timeline_view.dart';

class _GalleryLaunchRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: '',
        sourcePath: '',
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
              displayName: 'first.jpg',
              relPath: 'first.jpg',
              rootId: 'r1',
              ext: 'jpg',
              sizeBytes: 10000,
              mtimeMs: 1797897600000,
              width: 800,
              height: 600,
            ),
            MediaTimelineItemDto(
              fileId: 2,
              displayName: 'second.jpg',
              relPath: 'second.jpg',
              rootId: 'r1',
              ext: 'jpg',
              sizeBytes: 12000,
              mtimeMs: 1797897500000,
              width: 800,
              height: 600,
            ),
          ],
        ),
      ];
}

void main() {
  test('printImageFile enforces image extension allowlist and existence', () async {
    expect(await printImageFile(''), contains('unavailable'));
    expect(await printImageFile(r'C:\evil.exe'), contains('Refused'));
    expect(await printImageFile(r'C:\no_such_file_nexus_12345.png'), contains('no longer exists'));
  });

  testWidgets('PhotosTimelineView opens MediaViewerOverlay with sibling filmstrip on tap',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: PhotosTimelineView(repository: _GalleryLaunchRepo()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('timeline-img-1')));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('mv-top-toolbar')), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-filmstrip-strip')), findsOneWidget);
    expect(find.text('1 / 2'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
