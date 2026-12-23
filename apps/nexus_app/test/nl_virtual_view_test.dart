import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/smart_lenses_view.dart';

class _FakeNlViewRepo extends UnlinkedEngineRepository {
  String? lastParsedPrompt;
  String? lastSavedName;
  String? lastSavedPrompt;

  @override
  bool get isEngineLinked => true;

  @override
  Future<ParsedVirtualViewDto> parseNlVirtualView(String prompt) async {
    lastParsedPrompt = prompt;
    return ParsedVirtualViewDto(
      originalPrompt: prompt,
      query: 'docker',
      ext: 'pdf',
      minBytes: 5 * 1024 * 1024,
      summary: '.pdf · ≥ 5.0 MiB · "docker"',
    );
  }

  @override
  Future<CollectionDto> saveNlVirtualView({
    required String name,
    required String prompt,
  }) async {
    lastSavedName = name;
    lastSavedPrompt = prompt;
    return CollectionDto(
      id: 'col-42',
      name: name,
      kind: 'smart',
      ruleJson: '{"ext":"pdf","min_size_bytes":5242880,"name_contains":"docker"}',
    );
  }
}

void main() {
  testWidgets('showSaveVirtualViewDialog parses prompt and saves virtual view',
      (tester) async {
    final repo = _FakeNlViewRepo();
    CollectionDto? savedResult;

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Builder(
            builder: (context) => ElevatedButton(
              onPressed: () async {
                savedResult = await showSaveVirtualViewDialog(
                  context,
                  repository: repo,
                  initialPrompt: 'PDFs about Docker over 5 MB',
                );
              },
              child: const Text('Open Dialog'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open Dialog'));
    await tester.pumpAndSettle();

    expect(repo.lastParsedPrompt, 'PDFs about Docker over 5 MB');
    expect(find.text('.pdf · ≥ 5.0 MiB · "docker"'), findsOneWidget);

    await tester.enterText(
      find.byKey(const ValueKey('nl-view-name')),
      'Docker PDFs',
    );
    await tester.tap(find.byKey(const ValueKey('nl-view-save')));
    await tester.pumpAndSettle();

    expect(repo.lastSavedName, 'Docker PDFs');
    expect(repo.lastSavedPrompt, 'PDFs about Docker over 5 MB');
    expect(savedResult?.id, 'col-42');
    expect(savedResult?.kind, 'smart');
    expect(savedResult?.name, 'Docker PDFs');
    expect(tester.takeException(), isNull);
  });

  testWidgets('showSaveVirtualViewDialog validates empty fields before saving',
      (tester) async {
    final repo = _FakeNlViewRepo();

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Builder(
            builder: (context) => ElevatedButton(
              onPressed: () => showSaveVirtualViewDialog(
                context,
                repository: repo,
              ),
              child: const Text('Open Empty'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open Empty'));
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('nl-view-save')));
    await tester.pumpAndSettle();

    expect(
      find.text('Enter both a name and a plain-English query.'),
      findsOneWidget,
    );
    expect(repo.lastSavedName, isNull);
    expect(tester.takeException(), isNull);
  });
}
