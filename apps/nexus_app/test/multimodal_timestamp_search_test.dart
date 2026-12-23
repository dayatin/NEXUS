import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/features/shell/command_palette.dart';

class _FakeTimestampSearchRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async =>
      const SearchPageDto(
        totalHits: 1,
        hits: [
          RichSearchHitDto(
            fileId: 99,
            displayName: 'architecture_sync.mp4',
            relPath: 'videos/architecture_sync.mp4',
            rootId: 'r1',
            ext: 'mp4',
            sizeBytes: 12000000,
            snippet: 'Deploy the quantum cache cluster tomorrow',
            matchedTimestampMs: 83000,
            score: 8.5,
          ),
        ],
      );
}

void main() {
  test('RichSearchHitDto decodes matched_timestamp_ms cleanly', () {
    final dto = RichSearchHitDto.fromJson(const {
      'file_id': 7,
      'display_name': 'clip.mp4',
      'rel_path': 'clip.mp4',
      'root_id': 'r1',
      'ext': 'mp4',
      'matched_timestamp_ms': 42500,
      'score': 4.2,
    });
    expect(dto.matchedTimestampMs, 42500);
  });

  testWidgets('Spotlight renders transcript jump timestamp badge on video hits',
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
                repository: _FakeTimestampSearchRepo(),
              ),
              child: const Text('Open Spotlight'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open Spotlight'));
    await tester.pumpAndSettle();

    await tester.enterText(
      find.byKey(const ValueKey('spotlight-input')),
      'quantum',
    );
    await tester.pump(const Duration(milliseconds: 120));
    await tester.pumpAndSettle();

    expect(find.text('architecture_sync.mp4'), findsWidgets);
    expect(find.text('01:23'), findsOneWidget);
    expect(find.text('Jump @ 01:23'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
