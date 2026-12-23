import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/folders_view.dart';

class _FoldersFakeRepo extends UnlinkedEngineRepository {
  String lastSort = 'recent';
  String? createdFolderName;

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
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async {
    lastSort = sort;
    return const [
      FolderSummaryDto(
        rootId: 'r-pics',
        relPath: 'Camera',
        name: 'Camera',
        itemCount: 65,
        totalBytes: 341 * 1024 * 1024,
        coverFileId: 1,
        previewFileIds: [1],
      ),
      FolderSummaryDto(
        rootId: 'r-pics',
        relPath: 'Screenshots',
        name: 'Screenshots',
        itemCount: 2890,
        totalBytes: 3 * 1024 * 1024 * 1024,
        coverFileId: 2,
        previewFileIds: [2, 3, 4, 5],
      ),
    ];
  }

  @override
  Future<FileOpDto> createFolder({
    required String rootId,
    required String relPath,
  }) async {
    createdFolderName = relPath;
    return FileOpDto(
      kind: 'create_folder',
      fromRel: relPath,
      toRel: relPath,
      sizeBytes: 0,
    );
  }
}

void main() {
  testWidgets(
      'FoldersView renders cover cards, quick pills, sort toggle, and New folder menu',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FoldersFakeRepo();
    FolderSummaryDto? openedFolder;
    var openedFavs = false;
    var openedBin = false;

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: FoldersView(
            repository: repo,
            onOpenFolder: (f) => openedFolder = f,
            onOpenFavourites: () => openedFavs = true,
            onOpenBin: () => openedBin = true,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Camera'), findsOneWidget);
    expect(find.text('65 items · 341 MiB'), findsOneWidget);
    expect(find.text('Screenshots'), findsOneWidget);
    expect(find.text('2890 items · 3.0 GiB'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('folders-pill-favourites')));
    expect(openedFavs, isTrue);
    await tester.tap(find.byKey(const ValueKey('folders-pill-bin')));
    expect(openedBin, isTrue);

    await tester.tap(find.byKey(const ValueKey('folders-sort-toggle')));
    await tester.pumpAndSettle();
    expect(repo.lastSort, 'largest');

    await tester.tap(find.byKey(const ValueKey('folder-card-r-pics-Camera')));
    expect(openedFolder?.name, 'Camera');

    await tester.tap(find.byKey(const ValueKey('folders-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('New folder'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('new-folder-name')),
      'Trips 2027',
    );
    await tester.tap(find.byKey(const ValueKey('new-folder-submit')));
    await tester.pumpAndSettle();

    expect(repo.createdFolderName, 'Trips 2027');
    expect(tester.takeException(), isNull);
  });
}
