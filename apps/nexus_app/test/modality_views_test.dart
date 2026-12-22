import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/modality_views.dart';

class _ModalityFakeRepo extends UnlinkedEngineRepository {
  bool failOnce = false;
  final List<SearchRequestDto> requests = [];

  @override
  bool get isEngineLinked => true;

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async {
    requests.add(request);
    if (failOnce) {
      failOnce = false;
      throw const NexusError(
        code: NexusErrorCode.internal,
        message: 'index busy',
        retryable: true,
      );
    }
    if (request.ext == 'md') {
      return const SearchPageDto(
        hits: [
          RichSearchHitDto(
            fileId: 10,
            displayName: 'roadmap.md',
            relPath: 'docs/roadmap.md',
            rootId: 'r1',
            ext: 'md',
            snippet: 'NEXUS roadmap overview',
            score: 1.5,
          ),
        ],
        totalHits: 1,
      );
    }
    if (request.ext == 'png') {
      return const SearchPageDto(
        hits: [
          RichSearchHitDto(
            fileId: 20,
            displayName: 'cover.png',
            relPath: 'media/cover.png',
            rootId: 'r1',
            ext: 'png',
            score: 1.0,
          ),
        ],
        totalHits: 1,
      );
    }
    return const SearchPageDto(hits: [], totalHits: 0);
  }
}

void main() {
  testWidgets('All 4 modality views show honest unlinked state', (tester) async {
    for (final kind in NexusModalityKind.values) {
      await tester.pumpWidget(
        MaterialApp(
          theme: NexusTheme.light(),
          home: Scaffold(
            body: NexusModalityView(
              kind: kind,
              repository: const UnlinkedEngineRepository(),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.text('Engine unlinked'), findsOneWidget);
      expect(find.text('No mock data shown'), findsOneWidget);
    }
  });

  testWidgets('Documents switches extension chip, retries errors, and hands off to editor',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _ModalityFakeRepo()..failOnce = true;
    String? openedRoot;
    String? openedRel;

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: Scaffold(
          body: NexusModalityView(
            kind: NexusModalityKind.documents,
            repository: repo,
            onOpenInEditor: (r, p) {
              openedRoot = r;
              openedRel = p;
            },
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.textContaining('index busy'), findsOneWidget);
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('No .pdf documents found'), findsOneWidget);

    await tester.tap(find.widgetWithText(ChoiceChip, '.md'));
    await tester.pumpAndSettle();
    expect(find.text('roadmap.md'), findsOneWidget);
    expect(find.text('Edit'), findsOneWidget);

    await tester.tap(find.text('Edit'));
    await tester.pumpAndSettle();
    expect(openedRoot, 'r1');
    expect(openedRel, 'docs/roadmap.md');
  });

  testWidgets('Images/Videos/Audio render cleanly on tablet (800dp) and mobile (400dp)',
      (tester) async {
    for (final size in const [Size(800, 1024), Size(400, 800)]) {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      for (final kind in const [
        NexusModalityKind.images,
        NexusModalityKind.videos,
        NexusModalityKind.audio,
      ]) {
        await tester.pumpWidget(
          MaterialApp(
            theme: NexusTheme.dark(),
            home: Scaffold(
              body: NexusModalityView(
                kind: kind,
                repository: _ModalityFakeRepo(),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        if (kind == NexusModalityKind.images) {
          expect(find.text('cover.png'), findsOneWidget);
        } else {
          expect(find.text('0 hits'), findsOneWidget);
        }
      }
    }
  });
}
