import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/duplicate_studio_view.dart';

class _FakeDuplicateRepo extends UnlinkedEngineRepository {
  _FakeDuplicateRepo(this.clusters, this.thumbs);

  List<DuplicateClusterDto> clusters;
  final Map<int, ThumbnailDto> thumbs;
  final List<bool> includeVisualCalls = <bool>[];
  CleanupMode? lastCleanupMode;
  List<int>? lastCleanupIds;
  String? lastApprovalToken;

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'r-photos',
          label: 'Photos',
          canonicalUri: 'C:/Photos',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 1000,
        ),
      ];

  @override
  Future<List<DuplicateClusterDto>> listDuplicateClusters({
    bool includeVisual = true,
    int hammingThreshold = 8,
  }) async {
    includeVisualCalls.add(includeVisual);
    return includeVisual
        ? clusters
        : clusters.where((c) => c.isExact).toList(growable: false);
  }

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(
    int fileId, {
    int maxPx = 320,
  }) async {
    return thumbs[fileId] ??
        ThumbnailDto(
          fileId: fileId,
          cacheKey: 'k$fileId',
          cachePath: '',
          sourcePath: '',
          kind: 'unavailable',
          ext: 'bmp',
          maxPx: maxPx,
        );
  }

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) async {
    lastCleanupIds = fileIds;
    lastCleanupMode = mode;
    lastApprovalToken = approvalToken;
    var reclaimed = 0;
    for (final c in clusters) {
      for (final f in c.files) {
        if (fileIds.contains(f.id)) reclaimed += f.sizeBytes;
      }
    }
    clusters = const [];
    return CleanupResultDto(
      mode: mode.wireValue,
      removedFileIds: fileIds,
      reclaimedBytes: reclaimed,
      searchOutboxSynced: true,
    );
  }
}

void main() {
  final sampleClusters = [
    const DuplicateClusterDto(
      clusterId: 'visual:1',
      matchType: 'visual',
      reclaimableBytes: 1024 * 1024,
      files: [
        FileRef(
          id: 1,
          rootId: 'r-photos',
          relPath: 'archive/very/long/path/old_lowres.bmp',
          displayName: 'old_lowres.bmp',
          ext: 'bmp',
          mime: 'image/bmp',
          sizeBytes: 1024 * 1024,
          mtimeMs: 1700000000000,
          availability: Availability.online,
          tags: [],
        ),
        FileRef(
          id: 2,
          rootId: 'r-photos',
          relPath: 'best.bmp',
          displayName: 'best.bmp',
          ext: 'bmp',
          mime: 'image/bmp',
          sizeBytes: 2 * 1024 * 1024,
          mtimeMs: 1710000000000,
          availability: Availability.online,
          tags: [],
        ),
        FileRef(
          id: 3,
          rootId: 'r-photos',
          relPath: 'incoming/newest_small.bmp',
          displayName: 'newest_small.bmp',
          ext: 'bmp',
          mime: 'image/bmp',
          sizeBytes: 512 * 1024,
          mtimeMs: 1720000000000,
          availability: Availability.online,
          tags: [],
        ),
      ],
    ),
  ];

  final sampleThumbs = <int, ThumbnailDto>{
    1: const ThumbnailDto(
      fileId: 1,
      cacheKey: 'k1',
      cachePath: '',
      sourcePath: '',
      kind: 'unavailable',
      ext: 'bmp',
      maxPx: 256,
      width: 640,
      height: 480,
    ),
    2: const ThumbnailDto(
      fileId: 2,
      cacheKey: 'k2',
      cachePath: '',
      sourcePath: '',
      kind: 'unavailable',
      ext: 'bmp',
      maxPx: 256,
      width: 1920,
      height: 1080,
    ),
    3: const ThumbnailDto(
      fileId: 3,
      cacheKey: 'k3',
      cachePath: '',
      sourcePath: '',
      kind: 'unavailable',
      ext: 'bmp',
      maxPx: 256,
      width: 800,
      height: 600,
    ),
  };

  testWidgets('DuplicateStudioView smart presets update selection & bottom bar',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeDuplicateRepo(sampleClusters, sampleThumbs);
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: DuplicateStudioView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Visual'), findsOneWidget);
    expect(find.text('3 copies'), findsOneWidget);
    expect(find.text('1920×1080'), findsOneWidget);
    expect(find.text('0 files selected · 0 B reclaimable'), findsOneWidget);

    // Keep Newest keeps #3 (512 KiB) and selects #1 (1 MiB) + #2 (2 MiB) = 3.0 MiB
    await tester.tap(find.byKey(const ValueKey('dup-keep-newest')));
    await tester.pumpAndSettle();
    expect(find.text('2 files selected · 3.0 MiB reclaimable'), findsOneWidget);

    // Keep Highest Resolution keeps #2 (1920x1080) and selects #1 (1 MiB) + #3 (512 KiB) = 1.5 MiB
    await tester.tap(find.byKey(const ValueKey('dup-keep-resolution')));
    await tester.pumpAndSettle();
    expect(find.text('2 files selected · 1.5 MiB reclaimable'), findsOneWidget);

    // Keep Shortest Path keeps #2 ('best.bmp') and selects #1 + #3 = 1.5 MiB
    await tester.tap(find.byKey(const ValueKey('dup-keep-shortest')));
    await tester.pumpAndSettle();
    expect(find.text('2 files selected · 1.5 MiB reclaimable'), findsOneWidget);

    // Review dialog gates Permanent Delete behind explicit checkbox and executes approved cleanup
    await tester.tap(find.byKey(const ValueKey('dup-review-cleanup')));
    await tester.pumpAndSettle();
    expect(find.text('Review & Approve Cleanup'), findsOneWidget);
    await tester.tap(find.text('Permanent Delete'));
    await tester.pumpAndSettle();
    final execBtn = tester.widget<FilledButton>(
      find.byKey(const ValueKey('dup-confirm-execute')),
    );
    expect(execBtn.onPressed, isNull);
    await tester.tap(find.byKey(const ValueKey('dup-confirm-permanent')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('dup-confirm-execute')));
    await tester.pumpAndSettle();
    expect(repo.lastCleanupMode, CleanupMode.permanentDelete);
    expect(repo.lastCleanupIds, [1, 3]);
    expect(repo.lastApprovalToken, startsWith('APPROVE-DELETE:'));
    expect(find.textContaining('Removed 2 files · 1.5 MiB reclaimed'), findsOneWidget);

    // Toggling off visual matches re-queries repository
    await tester.tap(find.byKey(const ValueKey('dup-toggle-visual')));
    await tester.pumpAndSettle();
    expect(repo.includeVisualCalls.last, isFalse);
    expect(find.text('No duplicate clusters found'), findsOneWidget);
  });

  testWidgets('DuplicateStudioView renders cleanly at compact 400px width',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeDuplicateRepo(sampleClusters, sampleThumbs);
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: DuplicateStudioView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
    expect(find.text('Duplicate Studio'), findsOneWidget);
    expect(find.byKey(const ValueKey('dup-bottom-bar')), findsOneWidget);
  });
}
