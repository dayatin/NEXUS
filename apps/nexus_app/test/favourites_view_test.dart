import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/favourites_view.dart';
import 'package:nexus_app/features/views/gallery_hub_view.dart';

class _FavouritesFakeRepo extends UnlinkedEngineRepository {
  final List<FileRef> items = [
    const FileRef(
      id: 10,
      rootId: 'r-pics',
      relPath: 'Camera/sunset.jpg',
      displayName: 'sunset.jpg',
      ext: 'jpg',
      mime: 'image/jpeg',
      sizeBytes: 204800,
      mtimeMs: 1797897600000,
      availability: Availability.online,
      tags: ['favourite'],
    ),
  ];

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
  Future<List<FileRef>> listFavourites({
    List<String> rootIds = const [],
    int limit = 200,
    int offset = 0,
  }) async =>
      List<FileRef>.from(items);

  @override
  Future<bool> setFavourite(int fileId, bool favourite) async {
    if (!favourite) {
      items.removeWhere((f) => f.id == fileId);
    }
    return favourite;
  }

  @override
  Future<List<MediaTimelineBucketDto>> listMediaTimeline({
    List<String> rootIds = const [],
    String mediaType = 'images',
  }) async =>
      const [];

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async =>
      const [];
}

void main() {
  testWidgets('FavouritesView lists favourites and unstars zero-move',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FavouritesFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: FavouritesView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('sunset.jpg'), findsOneWidget);
    expect(find.text('1 item'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('favourite-unstar-10')));
    await tester.pumpAndSettle();

    expect(find.text('No favourites yet'), findsOneWidget);
    expect(repo.items, isEmpty);
    expect(tester.takeException(), isNull);
  });

  testWidgets('GalleryHubView opens FavouritesView via overflow menu and returns',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: GalleryHubView(repository: _FavouritesFakeRepo())),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('gallery-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Favourites'));
    await tester.pumpAndSettle();

    expect(find.text('sunset.jpg'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('favourites-back-button')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('favourites-back-button')), findsNothing);
    expect(tester.takeException(), isNull);
  });
}
