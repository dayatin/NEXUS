import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/bin_view.dart';
import 'package:nexus_app/features/views/gallery_hub_view.dart';

class _BinFakeRepo extends UnlinkedEngineRepository {
  final List<BinItemDto> items = [
    const BinItemDto(
      binId: '1797897600000_1_keep.jpg',
      fileId: 1,
      rootId: 'r-pics',
      relPath: 'Camera/keep.jpg',
      displayName: 'keep.jpg',
      ext: 'jpg',
      sizeBytes: 1024 * 1024,
      trashedAtMs: 1797897600000,
      trashPath: r'C:\trash\1797897600000_1_keep.jpg',
      existsOnDisk: true,
    ),
    const BinItemDto(
      binId: '1797897600000_2_drop.jpg',
      fileId: 2,
      rootId: 'r-pics',
      relPath: 'Camera/drop.jpg',
      displayName: 'drop.jpg',
      ext: 'jpg',
      sizeBytes: 2 * 1024 * 1024,
      trashedAtMs: 1797897600000,
      trashPath: r'C:\trash\1797897600000_2_drop.jpg',
      existsOnDisk: true,
    ),
  ];

  String? restoredBinId;
  String? emptyApprovalToken;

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
  Future<List<BinItemDto>> listBinItems() async => List<BinItemDto>.from(items);

  @override
  Future<FileOpDto> restoreBinItem(String binId) async {
    restoredBinId = binId;
    items.removeWhere((e) => e.binId == binId);
    return FileOpDto(
      kind: 'bin_restore',
      fromRel: binId,
      toRel: 'Camera/keep.jpg',
      sizeBytes: 1024 * 1024,
    );
  }

  @override
  Future<EmptyBinResultDto> emptyBin(String approvalToken) async {
    emptyApprovalToken = approvalToken;
    final count = items.length;
    final bytes = items.fold<int>(0, (acc, i) => acc + i.sizeBytes);
    items.clear();
    return EmptyBinResultDto(deletedCount: count, reclaimedBytes: bytes);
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
  testWidgets('BinView restores item and gates Empty Bin with confirmation',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _BinFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: BinView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('keep.jpg'), findsOneWidget);
    expect(find.text('drop.jpg'), findsOneWidget);
    expect(find.text('2 items · 3.0 MiB'), findsOneWidget);

    await tester.tap(
      find.byKey(const ValueKey('bin-restore-1797897600000_1_keep.jpg')),
    );
    await tester.pumpAndSettle();
    expect(repo.restoredBinId, '1797897600000_1_keep.jpg');
    expect(find.text('keep.jpg'), findsNothing);

    await tester.tap(find.byKey(const ValueKey('bin-empty-button')));
    await tester.pumpAndSettle();
    expect(find.text('Empty Recycle Bin?'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('bin-empty-confirm')));
    await tester.pumpAndSettle();

    expect(repo.emptyApprovalToken, startsWith('APPROVE-EMPTY-BIN:'));
    expect(find.text('Recycle Bin is empty'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('GalleryHubView opens BinView via overflow menu and returns',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: GalleryHubView(repository: _BinFakeRepo())),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('gallery-overflow-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Bin'));
    await tester.pumpAndSettle();

    expect(find.text('keep.jpg'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('bin-back-button')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('bin-back-button')), findsNothing);
    expect(tester.takeException(), isNull);
  });
}
