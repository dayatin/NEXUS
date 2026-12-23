import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/connected_views.dart';

class _FakeRagRepo extends UnlinkedEngineRepository {
  String? lastPrompt;

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async =>
      const SearchPageDto(hits: [], totalHits: 0);

  @override
  Future<StorageSummaryDto> getStorageSummary() async =>
      const StorageSummaryDto(
        totalActiveFiles: 1,
        totalBytes: 1024,
        offlineOrMissingFiles: 0,
        reclaimableDuplicateBytes: 0,
      );

  @override
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  }) async =>
      const [];

  @override
  Future<RagAnswerDto> askLibraryRag({
    required String prompt,
    List<String> rootIds = const [],
    String? model,
  }) async {
    lastPrompt = prompt;
    return const RagAnswerDto(
      answer: 'Budget is 42k [S1].',
      modelId: 'llama3.2:latest',
      outboundNetworkUsed: false,
      retrievedSourceCount: 1,
      rejectedMarkers: ['S99'],
      citations: [
        RagCitationDto(
          marker: 'S1',
          fileId: 42,
          displayName: 'budget.txt',
          rootId: 'r1',
          relPath: 'budget.txt',
          ext: 'txt',
          spanSummary: 'L1-2',
          excerpt: 'Budget is 42k',
          verified: true,
        ),
      ],
    );
  }

  @override
  Future<FilePreviewDto> previewFile(
    int fileId, {
    int maxBytes = 4194304,
  }) async =>
      const TextFilePreviewDto(
        fileId: 42,
        mime: 'text/plain',
        text: 'Budget is 42k full text.',
        headings: [],
        hasWarnings: false,
        untrusted: true,
      );
}

void main() {
  testWidgets(
      'AI Workspace renders clickable citation pills and rejected marker badge',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeRagRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: NexusAiWorkspaceView(
            repository: repo,
            initialPrompt: 'What is the budget?',
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(repo.lastPrompt, 'What is the budget?');
    expect(find.text('Budget is 42k [S1].'), findsOneWidget);
    expect(find.text('Rejected unverified: S99'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('rag-citation-pill-42')));
    await tester.pumpAndSettle();
    expect(find.text('Budget is 42k full text.'), findsOneWidget);
  });

  testWidgets('Home Hero Intent Bar Ask AI toggle dispatches prompt cleanly',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    String? asked;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: NexusHomeView(
            repository: _FakeRagRepo(),
            onNavigate: (_) {},
            onOpenSpotlight: () {},
            onAskAi: (q) => asked = q,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('hero-ask-ai-toggle')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('hero-ask-input')),
      'Summarize Q4 reports',
    );
    await tester.tap(find.byKey(const ValueKey('hero-ask-send')));
    await tester.pumpAndSettle();
    expect(asked, 'Summarize Q4 reports');
    expect(tester.takeException(), isNull);
  });
}
