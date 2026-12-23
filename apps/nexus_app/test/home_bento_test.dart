import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/navigation/nexus_destinations.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/main.dart';

class _HomeFakeRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<VolumeDto>> listVolumes() async => const [];

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'root-downloads-1797946139038',
          label: 'Downloads',
          canonicalUri: r'C:\Users\demo\Downloads',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 0,
        ),
      ];

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async =>
      const SearchPageDto(
        hits: [
          RichSearchHitDto(
            fileId: 1,
            displayName: 'architecture.pdf',
            relPath: 'docs/architecture.pdf',
            rootId: 'root-downloads-1797946139038',
            ext: 'pdf',
            score: 1.0,
          ),
        ],
        totalHits: 1,
      );

  @override
  Future<StorageSummaryDto> getStorageSummary() async =>
      const StorageSummaryDto(
        totalActiveFiles: 42,
        totalBytes: 250 * 1024 * 1024,
        offlineOrMissingFiles: 0,
        reclaimableDuplicateBytes: 12 * 1024 * 1024,
      );

  @override
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  }) async =>
      const [
        CleanupRecDto(
          kind: 'large_file',
          fileIds: [9],
          estimatedReclaimBytes: 200 * 1024 * 1024,
          reason: 'Over 100 MiB',
          requiresApproval: true,
          dryRun: true,
        ),
      ];
}

void main() {
  testWidgets('Home displays Hero Intent Bar and all 4 live Bento glass cards',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: _HomeFakeRepo(),
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Home'),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('hero-intent-bar')), findsOneWidget);
    expect(
      find.text('Search files, media, or ask your library...'),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('bento-recent-files')), findsOneWidget);
    expect(find.byKey(const ValueKey('bento-indexed-drives')), findsOneWidget);
    expect(find.byKey(const ValueKey('bento-storage-health')), findsOneWidget);
    expect(find.byKey(const ValueKey('bento-quick-actions')), findsOneWidget);

    expect(find.text('architecture.pdf'), findsOneWidget);
    expect(find.text('Downloads / docs / architecture.pdf'), findsOneWidget);
    expect(find.text('Downloads'), findsOneWidget);
    expect(find.text('Reclaimable Duplicates: 12.0 MiB'), findsOneWidget);
    expect(find.text('Large Files: 1'), findsOneWidget);

    // Clicking Hero Intent Bar opens Spotlight/Command Palette dialog.
    await tester.tap(find.byKey(const ValueKey('hero-intent-bar')));
    await tester.pumpAndSettle();
    expect(find.byType(Dialog), findsOneWidget);
    await tester.tap(find.byTooltip('Close (Esc)'));
    await tester.pumpAndSettle();

    // Quick Actions button navigates to AI Workspace.
    await tester.ensureVisible(find.text('Open AI Workspace'));
    await tester.tap(find.text('Open AI Workspace'));
    await tester.pumpAndSettle();
    expect(find.text(NexusSpace.intelligence.label), findsWidgets);
  });

  testWidgets('Home Bento stacks cleanly on compact mobile width (400dp)',
      (tester) async {
    tester.view.physicalSize = const Size(400, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: _HomeFakeRepo(),
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Home'),
      ),
    );
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
    expect(find.byKey(const ValueKey('hero-intent-bar')), findsOneWidget);
  });
}
