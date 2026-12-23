import 'package:flutter/gestures.dart';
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
import 'package:nexus_app/shared/widgets/nexus_preview_sheet.dart';

class _SplitPreviewFakeRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'root-docs-1797946139038',
          label: 'Documents',
          canonicalUri: r'C:\Users\demo\Documents',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 0,
        ),
      ];

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async =>
      const SearchPageDto(
        hits: [
          RichSearchHitDto(
            fileId: 101,
            displayName: 'architecture.md',
            relPath: 'specs/architecture.md',
            rootId: 'root-docs-1797946139038',
            ext: 'md',
            sizeBytes: 4096,
            mtimeMs: 1734860000000,
            snippet: 'Acyclic 20-module Rust DAG overview.',
            score: 3.1,
          ),
          RichSearchHitDto(
            fileId: 102,
            displayName: 'budget_2026.csv',
            relPath: 'finance/budget_2026.csv',
            rootId: 'root-docs-1797946139038',
            ext: 'csv',
            sizeBytes: 2048,
            mtimeMs: 1734860500000,
            snippet: 'Q1-Q4 local infrastructure totals.',
            score: 2.0,
          ),
        ],
        totalHits: 2,
      );

  @override
  Future<String> resolveFilePath(int fileId) async =>
      fileId == 101
          ? r'C:\Users\demo\Documents\specs\architecture.md'
          : r'C:\Users\demo\Documents\finance\budget_2026.csv';

  @override
  Future<FilePreviewDto> previewFile(int fileId, {int maxBytes = 4194304}) async =>
      const TextFilePreviewDto(
        fileId: 101,
        mime: 'text/markdown',
        text: '# Architecture\nFull reader opened.',
        headings: ['Architecture'],
        hasWarnings: false,
        untrusted: true,
      );
}

void main() {
  testWidgets('Desktop Spotlight (>900px) renders live split-pane preview synced to hover & keyboard',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    String? copiedText;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async {
        if (call.method == 'Clipboard.setData') {
          copiedText = (call.arguments as Map<dynamic, dynamic>)['text'] as String?;
        }
        return null;
      },
    );
    addTearDown(() {
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        null,
      );
    });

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
                repository: _SplitPreviewFakeRepo(),
              ),
              child: const Text('Launch'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Launch'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const ValueKey('spotlight-input')), 'a');
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pumpAndSettle();

    final pane = find.byKey(const ValueKey('spotlight-preview-pane'));
    expect(pane, findsOneWidget);
    expect(
      find.descendant(of: pane, matching: find.text('architecture.md')),
      findsOneWidget,
    );
    expect(
      find.descendant(of: pane, matching: find.text('4.0 KiB')),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: pane,
        matching: find.text('Acyclic 20-module Rust DAG overview.'),
      ),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('spotlight-open-reader')), findsOneWidget);
    expect(find.byKey(const ValueKey('spotlight-reveal')), findsOneWidget);
    expect(find.byKey(const ValueKey('spotlight-copy-path')), findsOneWidget);

    // Hover second row -> preview updates to budget_2026.csv.
    final gesture = await tester.createGesture(kind: PointerDeviceKind.mouse);
    await gesture.addPointer(location: Offset.zero);
    addTearDown(gesture.removePointer);
    await gesture.moveTo(tester.getCenter(find.text('budget_2026.csv')));
    await tester.pumpAndSettle();
    expect(
      find.descendant(of: pane, matching: find.text('budget_2026.csv')),
      findsOneWidget,
    );
    expect(
      find.descendant(of: pane, matching: find.text('2.0 KiB')),
      findsOneWidget,
    );

    // Copy Path copies resolved absolute path cleanly.
    await tester.tap(find.byKey(const ValueKey('spotlight-copy-path')));
    await tester.pumpAndSettle();
    expect(copiedText, r'C:\Users\demo\Documents\finance\budget_2026.csv');
    expect(find.text('Path copied'), findsOneWidget);

    // ArrowUp returns to first row, Open Reader opens NexusPreviewSheet.
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
    await tester.pumpAndSettle();
    expect(
      find.descendant(of: pane, matching: find.text('architecture.md')),
      findsOneWidget,
    );
    await tester.tap(find.byKey(const ValueKey('spotlight-open-reader')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Full reader opened'), findsOneWidget);
  });

  testWidgets('Narrow viewport (<=900px) hides split preview pane without overflow',
      (tester) async {
    tester.view.physicalSize = const Size(700, 800);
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
                repository: _SplitPreviewFakeRepo(),
              ),
              child: const Text('Launch'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Launch'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('spotlight-preview-pane')), findsNothing);
    expect(tester.takeException(), isNull);
  });

  test('normalizeSpotlightQuery strips leading conversational filler words safely', () {
    expect(normalizeSpotlightQuery('find red car'), 'red car');
    expect(normalizeSpotlightQuery('Show me all invoices'), 'invoices');
    expect(normalizeSpotlightQuery('search for puppy'), 'puppy');
    expect(normalizeSpotlightQuery('find'), 'find');
    expect(normalizeSpotlightQuery('  '), '');
  });

  testWidgets('Spotlight strips filler query and shows honest SigLIP hint on 0 file hits',
      (tester) async {
    String? sentQuery;
    final repo = _RecordingEmptySearchRepo((q) => sentQuery = q);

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
              child: const Text('Launch'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Launch'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('spotlight-input')),
      'find red car',
    );
    await tester.pump(const Duration(milliseconds: 120));
    await tester.pumpAndSettle();

    expect(sentQuery, 'red car');
    expect(find.byKey(const ValueKey('spotlight-visual-pack-hint')), findsOneWidget);
    expect(find.textContaining('SigLIP'), findsOneWidget);
  });

  testWidgets('Maximized preview wraps header in SafeArea(top: true)', (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Builder(
            builder: (context) => ElevatedButton(
              onPressed: () => showNexusFilePreview(
                context,
                repository: _SplitPreviewFakeRepo(),
                fileId: 101,
                displayName: 'architecture.md',
                relPath: 'specs/architecture.md',
                rootId: 'root-docs-1797946139038',
                ext: 'md',
              ),
              child: const Text('OpenPreview'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('OpenPreview'));
    await tester.pumpAndSettle();

    final safeArea = tester.widget<SafeArea>(
      find.byKey(const ValueKey('preview-header-safe-area')),
    );
    expect(safeArea.top, isTrue);
    expect(safeArea.bottom, isFalse);
    expect(tester.takeException(), isNull);
  });

  testWidgets('Spotlight quick presets scope Invoices, WhatsApp, and Offline Drives with Offline badge',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _UnifiedPresetsFakeRepo();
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
              child: const Text('Launch'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Launch'));
    await tester.pumpAndSettle();

    // Tap Invoices preset -> sends 'invoice' query cleanly.
    await tester.ensureVisible(find.byKey(const ValueKey('scope-preset-invoices')));
    await tester.tap(find.byKey(const ValueKey('scope-preset-invoices')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.query, 'invoice');
    expect(find.text('invoice_2026.pdf'), findsWidgets);
    expect(find.text('Offline'), findsWidgets);

    // Tap WhatsApp preset -> filters strictly to WhatsApp rel_path hits.
    await tester.ensureVisible(find.byKey(const ValueKey('scope-preset-whatsapp')));
    await tester.tap(find.byKey(const ValueKey('scope-preset-whatsapp')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('spotlight-file-1')), findsOneWidget);
    expect(find.byKey(const ValueKey('spotlight-file-2')), findsNothing);

    // Tap Offline Drives preset -> restricts rootIds to offline USB drive.
    await tester.ensureVisible(find.byKey(const ValueKey('scope-preset-offline')));
    await tester.tap(find.byKey(const ValueKey('scope-preset-offline')));
    await tester.pumpAndSettle();
    expect(repo.lastQuery?.rootIds, ['r-usb']);
    expect(tester.takeException(), isNull);
  });
}

class _RecordingEmptySearchRepo extends UnlinkedEngineRepository {
  _RecordingEmptySearchRepo(this.onQuery);
  final ValueChanged<String> onQuery;

  @override
  bool get isEngineLinked => true;

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async {
    onQuery(query.query);
    return const SearchPageDto(hits: [], totalHits: 0);
  }
}

class _UnifiedPresetsFakeRepo extends UnlinkedEngineRepository {
  ScopedSearchQueryDto? lastQuery;

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'r-local',
          label: 'Local',
          canonicalUri: '/local',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 0,
        ),
        RootDto(
          id: 'r-usb',
          label: 'Backup USB',
          canonicalUri: 'E:\\Backup',
          availability: Availability.offlineDrive,
          syncEnabled: false,
          createdAtMs: 0,
        ),
      ];

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async {
    lastQuery = query;
    return const SearchPageDto(
      hits: [
        RichSearchHitDto(
          fileId: 1,
          displayName: 'invoice_2026.pdf',
          relPath: 'WhatsApp/Documents/invoice_2026.pdf',
          rootId: 'r-usb',
          ext: 'pdf',
          sizeBytes: 4096,
          matchReason: 'OCR Text',
          matchedPageNumber: 2,
          score: 2.0,
        ),
        RichSearchHitDto(
          fileId: 2,
          displayName: 'notes.txt',
          relPath: 'Personal/notes.txt',
          rootId: 'r-local',
          ext: 'txt',
          sizeBytes: 1024,
          matchReason: 'Filename',
          score: 1.0,
        ),
      ],
      totalHits: 2,
    );
  }
}
