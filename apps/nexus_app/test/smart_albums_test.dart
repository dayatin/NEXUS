import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/collections_view.dart';
import 'package:nexus_app/shared/widgets/tag_album_sheet.dart';

class _AlbumFakeRepo extends UnlinkedEngineRepository {
  final List<CollectionDto> cols = const [
    CollectionDto(
      id: 'album-1',
      name: 'Design Specs',
      kind: 'smart',
      ruleJson: '{"ext":"pdf"}',
    ),
  ];
  final List<String> tags = ['initial'];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<CollectionDto>> listCollections() async => cols;

  @override
  Future<List<DuplicateGroupDto>> findDuplicates() async => const [];

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async => const [];

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async =>
      const SearchPageDto(
        hits: [
          RichSearchHitDto(
            fileId: 1,
            displayName: 'spec_a.pdf',
            relPath: 'docs/spec_a.pdf',
            rootId: 'r1',
            ext: 'pdf',
            score: 1.0,
          ),
        ],
        totalHits: 1,
      );

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: 'C:/none.png',
        sourcePath: 'C:/none.png',
        kind: 'pdf_client_render',
        ext: 'pdf',
        maxPx: maxPx,
      );

  @override
  Future<List<String>> listTagsForFile(int fileId) async => List.of(tags);

  @override
  Future<void> attachTag(int fileId, String tagName) async {
    if (!tags.contains(tagName)) tags.add(tagName);
  }

  @override
  Future<bool> detachTag(int fileId, String tagName) async =>
      tags.remove(tagName);
}

void main() {
  testWidgets('Smart Albums grid renders 4-tile cover collage card', (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: NexusCollectionsView(repository: _AlbumFakeRepo())),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('smart-albums-grid')), findsOneWidget);
    expect(find.byKey(const ValueKey('album-collage-album-1')), findsOneWidget);
    expect(find.text('Design Specs'), findsOneWidget);
  });

  testWidgets('TagAlbumSheet attaches/detaches tags and links zero-move album tag',
      (tester) async {
    final repo = _AlbumFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: TagAlbumSheet(
            repository: repo,
            fileId: 1,
            displayName: 'spec_a.pdf',
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('#initial'), findsOneWidget);
    expect(find.text('Design Specs'), findsOneWidget);

    await tester.enterText(find.byKey(const ValueKey('tag-sheet-input')), 'q4');
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('tag-sheet-add')));
    await tester.pumpAndSettle();
    expect(find.text('#q4'), findsOneWidget);

    await tester.tap(find.widgetWithText(FilterChip, 'Design Specs'));
    await tester.pumpAndSettle();
    expect(find.text('#album:Design Specs'), findsOneWidget);
  });
}
