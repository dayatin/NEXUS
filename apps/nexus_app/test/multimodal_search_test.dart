import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/features/shell/command_palette.dart';

class _FakeMultimodalRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async {
    if (query.query == 'empty') {
      return const SearchPageDto(hits: [], totalHits: 0);
    }
    return const SearchPageDto(
      totalHits: 3,
      hits: [
        RichSearchHitDto(
          fileId: 1,
          displayName: 'sunset_car.png',
          relPath: 'photos/sunset_car.png',
          rootId: 'r1',
          ext: 'png',
          sizeBytes: 512000,
          matchReason: 'Visual Match',
          score: 0.91,
        ),
        RichSearchHitDto(
          fileId: 2,
          displayName: 'keynote.mp4',
          relPath: 'videos/keynote.mp4',
          rootId: 'r1',
          ext: 'mp4',
          sizeBytes: 24000000,
          matchReason: 'Spoken Word',
          matchedTimestampMs: 83000,
          snippet: 'Deploying offline vector shards',
          score: 0.85,
        ),
        RichSearchHitDto(
          fileId: 3,
          displayName: 'handbook.pdf',
          relPath: 'docs/handbook.pdf',
          rootId: 'r1',
          ext: 'pdf',
          sizeBytes: 3100000,
          matchReason: 'Semantic Doc',
          matchedPageNumber: 12,
          snippet: 'Privacy-first local architecture',
          score: 0.79,
        ),
      ],
    );
  }
}

void main() {
  test('RichSearchHitDto decodes match_reason and matched_page_number', () {
    final dto = RichSearchHitDto.fromJson(const {
      'file_id': 3,
      'display_name': 'handbook.pdf',
      'rel_path': 'docs/handbook.pdf',
      'root_id': 'r1',
      'ext': 'pdf',
      'match_reason': 'Semantic Doc',
      'matched_page_number': 12,
      'matched_timestamp_ms': null,
      'score': 0.82,
    });
    expect(dto.matchReason, 'Semantic Doc');
    expect(dto.matchedPageNumber, 12);
    expect(dto.matchedTimestampMs, isNull);
  });

  testWidgets('Spotlight renders Visual Match, Spoken Word timestamp, and Semantic Doc page badges',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Builder(
            builder: (context) => ElevatedButton(
              onPressed: () => showNexusCommandPalette(
                context: context,
                onNavigate: (_) {},
                themeController: ThemeController(ThemeMode.dark),
                repository: _FakeMultimodalRepo(),
              ),
              child: const Text('Open'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();

    await tester.enterText(
      find.byKey(const ValueKey('spotlight-input')),
      'architecture',
    );
    await tester.pump(const Duration(milliseconds: 120));
    await tester.pumpAndSettle();

    expect(find.text('Visual Match'), findsWidgets);
    expect(find.text('Spoken Word'), findsOneWidget);
    expect(find.text('01:23'), findsOneWidget);
    expect(find.text('Semantic Doc'), findsOneWidget);
    expect(find.text('p.12'), findsOneWidget);

    await tester.enterText(
      find.byKey(const ValueKey('spotlight-input')),
      'empty',
    );
    await tester.pump(const Duration(milliseconds: 120));
    await tester.pumpAndSettle();

    expect(
      find.textContaining('On-Device Visual AI'),
      findsOneWidget,
    );
    expect(
      find.textContaining('Full SigLIP neural search is not compiled into this build'),
      findsOneWidget,
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets('Desktop Spotlight empty hint honestly notes compiled ONNX/Candle requirement',
      variant: TargetPlatformVariant.only(TargetPlatform.windows),
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Builder(
            builder: (context) => ElevatedButton(
              onPressed: () => showNexusCommandPalette(
                context: context,
                onNavigate: (_) {},
                themeController: ThemeController(ThemeMode.dark),
                repository: _FakeMultimodalRepo(),
              ),
              child: const Text('Open'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('spotlight-input')),
      'empty',
    );
    await tester.pump(const Duration(milliseconds: 120));
    await tester.pumpAndSettle();

    expect(
      find.textContaining('Local AI Model Packs in Settings'),
      findsOneWidget,
    );
    expect(
      find.textContaining('requires a compiled ONNX/Candle inference runtime'),
      findsOneWidget,
    );
    expect(tester.takeException(), isNull);
  });
}
