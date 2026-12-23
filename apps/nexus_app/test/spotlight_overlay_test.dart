import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/features/shell/command_palette.dart';

class _SpotlightFakeRepo extends UnlinkedEngineRepository {
  final List<ScopedSearchQueryDto> queries = [];

  @override
  bool get isEngineLinked => true;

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
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async {
    queries.add(query);
    return const SearchPageDto(
      hits: [
        RichSearchHitDto(
          fileId: 42,
          displayName: 'nexus_spec.md',
          relPath: 'docs/nexus_spec.md',
          rootId: 'root-downloads-1797946139038',
          ext: 'md',
          score: 2.0,
        ),
      ],
      totalHits: 1,
    );
  }

  @override
  Future<FilePreviewDto> previewFile(int fileId, {int maxBytes = 4194304}) async =>
      const TextFilePreviewDto(
        fileId: 42,
        mime: 'text/markdown',
        text: '# NEXUS Spec\nSpotlight live preview.',
        headings: ['NEXUS Spec'],
        hasWarnings: false,
        untrusted: true,
      );

  @override
  Future<String> resolveFilePath(int fileId) async =>
      r'C:\Users\demo\Downloads\docs\nexus_spec.md';
}

void main() {
  testWidgets('Global Spotlight debounces 80ms, cycles modality via Tab, opens preview on Enter',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _SpotlightFakeRepo();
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
                repository: repo,
              ),
              child: const Text('Open'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('spotlight-dialog')), findsOneWidget);

    await tester.enterText(find.byKey(const ValueKey('spotlight-input')), 'nexus');
    // Before 80ms debounce expires, no query fires yet.
    await tester.pump(const Duration(milliseconds: 40));
    expect(repo.queries, isEmpty);

    // After debounce completes, live scopedSearch fires automatically.
    await tester.pump(const Duration(milliseconds: 80));
    await tester.pumpAndSettle();
    expect(repo.queries.length, 1);
    expect(repo.queries.last.query, 'nexus');
    expect(find.text('nexus_spec.md'), findsWidgets);
    expect(find.text('Downloads / docs / nexus_spec.md'), findsWidgets);

    // Tab cycles modality filter from All -> Docs and re-queries immediately.
    await tester.sendKeyEvent(LogicalKeyboardKey.tab);
    await tester.pumpAndSettle();
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('spotlight-modality-chip')),
        matching: find.text('Docs'),
      ),
      findsOneWidget,
    );
    expect(repo.queries.last.modalities, ['documents']);

    // Down + Up returns to index 0, Enter opens preview sheet.
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
    await tester.sendKeyEvent(LogicalKeyboardKey.enter);
    await tester.pumpAndSettle();
    expect(find.textContaining('NEXUS Spec'), findsOneWidget);
  });

  testWidgets('Global Spotlight dismisses cleanly on Esc', (tester) async {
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
              ),
              child: const Text('Open'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('spotlight-dialog')), findsOneWidget);

    await tester.sendKeyEvent(LogicalKeyboardKey.escape);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('spotlight-dialog')), findsNothing);
  });
}
