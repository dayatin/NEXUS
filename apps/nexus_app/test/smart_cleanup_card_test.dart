import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/smart_cleanup_card.dart';

class _SmartCleanupFakeRepo extends UnlinkedEngineRepository {
  _SmartCleanupFakeRepo(this.summary);

  SmartCleanupSummaryDto summary;
  List<int> lastRemovedIds = const [];
  CleanupMode? lastMode;
  String? lastToken;

  @override
  bool get isEngineLinked => true;

  @override
  Future<SmartCleanupSummaryDto> getSmartCleanupSummary() async => summary;

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) async {
    lastRemovedIds = List<int>.from(fileIds);
    lastMode = mode;
    lastToken = approvalToken;
    final removedVideos = summary.largeVideos
        .where((i) => fileIds.contains(i.fileId))
        .fold<int>(0, (acc, i) => acc + i.sizeBytes);
    final removedShots = summary.screenshots
        .where((i) => fileIds.contains(i.fileId))
        .fold<int>(0, (acc, i) => acc + i.sizeBytes);
    final remainingVideos = summary.largeVideos
        .where((i) => !fileIds.contains(i.fileId))
        .toList(growable: false);
    final remainingShots = summary.screenshots
        .where((i) => !fileIds.contains(i.fileId))
        .toList(growable: false);
    summary = SmartCleanupSummaryDto(
      duplicateReclaimableBytes: summary.duplicateReclaimableBytes,
      largeVideosBytes: summary.largeVideosBytes - removedVideos,
      screenshotsBytes: summary.screenshotsBytes - removedShots,
      totalReviewableBytes:
          summary.totalReviewableBytes - removedVideos - removedShots,
      largeVideos: remainingVideos,
      screenshots: remainingShots,
    );
    return CleanupResultDto(
      mode: mode.wireValue,
      removedFileIds: List<int>.from(fileIds),
      reclaimedBytes: removedVideos + removedShots,
      searchOutboxSynced: true,
    );
  }
}

Widget _wrap(Widget child) => MaterialApp(
      theme: NexusTheme.dark(),
      home: Scaffold(body: SingleChildScrollView(child: child)),
    );

void main() {
  testWidgets(
      'SmartCleanupCard supports approval-gated Recycle Bin cleanup, live refresh, and Open Bin',
      (tester) async {
    var duplicatesOpened = false;
    var binOpenedCount = 0;
    var cleanupCompleted = false;
    final repo = _SmartCleanupFakeRepo(
      const SmartCleanupSummaryDto(
        duplicateReclaimableBytes: 120 * 1024 * 1024,
        largeVideosBytes: 750 * 1024 * 1024,
        screenshotsBytes: 8 * 1024 * 1024,
        totalReviewableBytes: 878 * 1024 * 1024,
        largeVideos: [
          SmartCleanupItemDto(
            fileId: 10,
            rootId: 'r1',
            relPath: 'Videos/4k_trip.mp4',
            displayName: '4k_trip.mp4',
            ext: 'mp4',
            sizeBytes: 750 * 1024 * 1024,
            reason: 'Large video (>500 MB)',
          ),
        ],
        screenshots: [
          SmartCleanupItemDto(
            fileId: 11,
            rootId: 'r1',
            relPath: 'Screenshots/screen_1.png',
            displayName: 'screen_1.png',
            ext: 'png',
            sizeBytes: 8 * 1024 * 1024,
            reason: 'Screenshot',
          ),
        ],
      ),
    );

    await tester.pumpWidget(
      _wrap(
        SmartCleanupCard(
          repository: repo,
          onOpenDuplicates: () => duplicatesOpened = true,
          onOpenBin: () => binOpenedCount++,
          onCleanupCompleted: () => cleanupCompleted = true,
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Free Up Space'), findsOneWidget);
    expect(find.textContaining('nothing is deleted automatically'), findsOneWidget);
    expect(find.text('Exact Duplicates'), findsOneWidget);
    expect(find.text('Large Videos (>500 MB)'), findsOneWidget);
    expect(find.text('Screenshots'), findsOneWidget);
    expect(find.text('750.0 MiB'), findsOneWidget);

    await tester.tap(find.byKey(const Key('cleanup-bucket-duplicates')));
    await tester.pumpAndSettle();
    expect(duplicatesOpened, isTrue);

    await tester.tap(find.byKey(const Key('cleanup-open-bin')));
    await tester.pumpAndSettle();
    expect(binOpenedCount, 1);

    await tester.tap(find.byKey(const Key('cleanup-bucket-screenshots')));
    await tester.pumpAndSettle();
    expect(find.text('screen_1.png'), findsOneWidget);

    // Select screenshot and trigger approval dialog.
    await tester.tap(find.byKey(const Key('cleanup-item-11')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('cleanup-move-selected')));
    await tester.pumpAndSettle();

    // Button stays disabled until explicit approval checkbox is checked.
    final btnBefore = tester.widget<FilledButton>(
      find.byKey(const Key('cleanup-confirm-recycle')),
    );
    expect(btnBefore.onPressed, isNull);

    await tester.tap(find.byKey(const Key('cleanup-approve-checkbox')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('cleanup-confirm-recycle')));
    await tester.pumpAndSettle();

    expect(repo.lastRemovedIds, [11]);
    expect(repo.lastMode, CleanupMode.recycleBin);
    expect(repo.lastToken, startsWith('APPROVE-RECYCLE:'));
    expect(cleanupCompleted, isTrue);
    // Live reclaimable total refreshed (878 MiB - 8 MiB = 870 MiB).
    expect(find.textContaining('870.0 MiB reviewable'), findsOneWidget);
    expect(find.text('Open Bin'), findsWidgets);
  });

  testWidgets('SmartCleanupCard shows honest empty state', (tester) async {
    final repo = _SmartCleanupFakeRepo(const SmartCleanupSummaryDto());
    await tester.pumpWidget(_wrap(SmartCleanupCard(repository: repo)));
    await tester.pumpAndSettle();

    expect(
      find.text('No exact duplicates, >500 MB videos, or screenshots detected.'),
      findsOneWidget,
    );
  });
}
