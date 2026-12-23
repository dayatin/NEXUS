import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/size_explorer_view.dart';

class _FakeSizeRepo extends UnlinkedEngineRepository {
  ScopedSearchQueryDto? lastQuery;
  final List<RichSearchHitDto> allHits;

  _FakeSizeRepo(this.allHits);

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'r-main',
          label: 'Main Drive',
          canonicalUri: 'C:/Data',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 1000,
        ),
      ];

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async {
    lastQuery = query;
    final filtered = allHits.where((h) {
      if (query.rootIds.isNotEmpty && !query.rootIds.contains(h.rootId)) {
        return false;
      }
      if (query.minBytes != null && h.sizeBytes < query.minBytes!) return false;
      if (query.maxBytes != null && h.sizeBytes > query.maxBytes!) return false;
      return true;
    }).toList(growable: false);
    return SearchPageDto(hits: filtered, totalHits: filtered.length);
  }
}

void main() {
  final now = DateTime.now().millisecondsSinceEpoch;
  final twoYearsAgo = now - (730 * 24 * 60 * 60 * 1000);
  final hits = [
    RichSearchHitDto(
      fileId: 1,
      displayName: 'movie.mkv',
      relPath: 'videos/movie.mkv',
      rootId: 'r-main',
      ext: 'mkv',
      sizeBytes: 2 * 1024 * 1024 * 1024,
      mtimeMs: now,
      score: 1.0,
    ),
    RichSearchHitDto(
      fileId: 2,
      displayName: 'archive.zip',
      relPath: 'backups/archive.zip',
      rootId: 'r-main',
      ext: 'zip',
      sizeBytes: 250 * 1024 * 1024,
      mtimeMs: twoYearsAgo,
      score: 1.0,
    ),
    RichSearchHitDto(
      fileId: 3,
      displayName: 'tiny.txt',
      relPath: 'notes/tiny.txt',
      rootId: 'r-main',
      ext: 'txt',
      sizeBytes: 512,
      mtimeMs: now,
      score: 1.0,
    ),
    RichSearchHitDto(
      fileId: 4,
      displayName: 'empty.log',
      relPath: 'logs/empty.log',
      rootId: 'r-main',
      ext: 'log',
      sizeBytes: 0,
      mtimeMs: twoYearsAgo,
      score: 1.0,
    ),
  ];

  testWidgets('SizeExplorerView presets send scoped queries and filter stale files',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeSizeRepo(hits);
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: SizeExplorerView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('movie.mkv'), findsOneWidget);
    expect(find.text('empty.log'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('size-preset-over_1gb')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.minBytes, 1024 * 1024 * 1024);
    expect(find.text('movie.mkv'), findsOneWidget);
    expect(find.text('archive.zip'), findsNothing);

    await tester.tap(find.byKey(const ValueKey('size-preset-100mb_1gb')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.minBytes, 100 * 1024 * 1024);
    expect(repo.lastQuery?.maxBytes, 1024 * 1024 * 1024);
    expect(find.text('archive.zip'), findsOneWidget);
    expect(find.text('movie.mkv'), findsNothing);

    await tester.tap(find.byKey(const ValueKey('size-preset-under_10kb')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.maxBytes, 10 * 1024);
    expect(find.text('tiny.txt'), findsOneWidget);
    expect(find.text('empty.log'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('size-preset-zero_byte')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.minBytes, 0);
    expect(repo.lastQuery?.maxBytes, 0);
    expect(find.text('empty.log'), findsOneWidget);
    expect(find.text('tiny.txt'), findsNothing);

    await tester.tap(find.byKey(const ValueKey('size-preset-stale_1y')));
    await tester.pumpAndSettle();
    expect(find.text('archive.zip'), findsOneWidget);
    expect(find.text('empty.log'), findsOneWidget);
    expect(find.text('movie.mkv'), findsNothing);

    // Root scope chip scopes query by root ID
    await tester.tap(find.byKey(const ValueKey('size-root-r-main')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.rootIds, ['r-main']);
  });

  testWidgets('SizeExplorerView renders cleanly at compact 400px width',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeSizeRepo(hits);
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: SizeExplorerView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
    expect(find.text('Size Explorer'), findsOneWidget);
  });
}
