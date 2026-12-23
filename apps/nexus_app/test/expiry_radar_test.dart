import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/connected_views.dart';

class _FakeExpiryRepo extends UnlinkedEngineRepository {
  bool scanned = false;

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto query) async =>
      const SearchPageDto(hits: [], totalHits: 0);

  @override
  Future<StorageSummaryDto> getStorageSummary() async =>
      const StorageSummaryDto(
        totalActiveFiles: 1,
        totalBytes: 1024,
        offlineOrMissingFiles: 0,
        reclaimableDuplicateBytes: 0,
        byRoot: [],
        byExtension: [],
      );

  @override
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int staleBeforeMs = 0,
    int minLargeBytes = 104857600,
    int limit = 50,
  }) async =>
      const [];

  @override
  Future<List<ExpiryFindingDto>> listExpiryFindings({int limit = 20}) async =>
      const [
        ExpiryFindingDto(
          fileId: 12,
          displayName: 'passport_renewal.txt',
          relPath: 'docs/passport_renewal.txt',
          rootId: 'r1',
          ext: 'txt',
          category: 'expiry',
          dateIso: '2027-08-14',
          excerpt: 'Passport expires on 2027-08-14',
        ),
      ];

  @override
  Future<List<ExpiryFindingDto>> scanExpiryRadar({
    int maxFiles = 200,
    int limit = 20,
  }) async {
    scanned = true;
    return const [
      ExpiryFindingDto(
        fileId: 12,
        displayName: 'passport_renewal.txt',
        relPath: 'docs/passport_renewal.txt',
        rootId: 'r1',
        ext: 'txt',
        category: 'expiry',
        dateIso: '2027-08-14',
        excerpt: 'Passport expires on 2027-08-14',
      ),
      ExpiryFindingDto(
        fileId: 15,
        displayName: 'invoice_q4.txt',
        relPath: 'finance/invoice_q4.txt',
        rootId: 'r1',
        ext: 'txt',
        category: 'due_date',
        dateIso: '2026-12-30',
        excerpt: 'Invoice payment due date: 2026-12-30',
      ),
    ];
  }
}

void main() {
  testWidgets('HomeView renders Upcoming & Actionable Bento card and scans',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeExpiryRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: NexusHomeView(
            repository: repo,
            onNavigate: (_) {},
            onOpenSpotlight: () {},
            showOnboarding: false,
            onDismissOnboarding: () {},
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('bento-upcoming-actionable')), findsOneWidget);
    expect(find.text('Upcoming & Actionable'), findsOneWidget);
    expect(find.text('passport_renewal.txt'), findsOneWidget);
    expect(find.text('2027-08-14'), findsOneWidget);

    await tester.ensureVisible(find.byKey(const ValueKey('expiry-radar-scan')));
    await tester.tap(find.byKey(const ValueKey('expiry-radar-scan')));
    await tester.pumpAndSettle();

    expect(repo.scanned, isTrue);
    expect(find.text('invoice_q4.txt'), findsOneWidget);
    expect(find.text('2026-12-30'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
