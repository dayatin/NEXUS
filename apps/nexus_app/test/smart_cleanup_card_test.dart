import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/smart_cleanup_card.dart';

class _SmartCleanupFakeRepo extends UnlinkedEngineRepository {
  _SmartCleanupFakeRepo(this.summary);

  final SmartCleanupSummaryDto summary;

  @override
  bool get isEngineLinked => true;

  @override
  Future<SmartCleanupSummaryDto> getSmartCleanupSummary() async => summary;
}

Widget _wrap(Widget child) => MaterialApp(
      theme: NexusTheme.dark(),
      home: Scaffold(body: SingleChildScrollView(child: child)),
    );

void main() {
  testWidgets('SmartCleanupCard shows buckets, previews items, and never auto-deletes',
      (tester) async {
    var duplicatesOpened = false;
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

    await tester.tap(find.byKey(const Key('cleanup-bucket-large-videos')));
    await tester.pumpAndSettle();
    expect(find.text('4k_trip.mp4'), findsOneWidget);

    await tester.tap(find.byKey(const Key('cleanup-bucket-screenshots')));
    await tester.pumpAndSettle();
    expect(find.text('screen_1.png'), findsOneWidget);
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
