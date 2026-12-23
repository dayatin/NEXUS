import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/local_ai_status_button.dart';

class _FakeHealthRepo extends UnlinkedEngineRepository {
  _FakeHealthRepo(this.health);
  final LocalAiHealthDto health;

  @override
  bool get isEngineLinked => true;

  @override
  Future<LocalAiHealthDto> checkLocalAiHealth() async => health;
}

void main() {
  testWidgets(
      'LocalAiStatusButton shows honest offline setup card when Ollama unavailable',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeHealthRepo(
      const LocalAiHealthDto(
        endpoint: 'http://127.0.0.1:11434',
        available: false,
        statusMessage: 'Ollama offline. Run: ollama pull llama3.2',
      ),
    );
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          appBar: AppBar(
            actions: [
              LocalAiStatusButton(
                repository: repo,
                selectedModel: null,
                onModelChanged: (_) {},
                compact: true,
              ),
            ],
          ),
          body: const SizedBox.shrink(),
        ),
      ),
    );

    await tester.tap(find.byKey(const ValueKey('local-ai-status-btn')));
    await tester.pumpAndSettle();

    expect(find.text('Ollama Offline'), findsOneWidget);
    expect(find.text('ollama pull llama3.2'), findsOneWidget);
    expect(find.byKey(const ValueKey('local-ai-offline-setup-card')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets(
      'LocalAiStatusButton displays installed models dropdown and notifies selection',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    String? selected;
    final repo = _FakeHealthRepo(
      const LocalAiHealthDto(
        endpoint: 'http://127.0.0.1:11434',
        available: true,
        models: ['llama3.2:latest', 'qwen2.5:3b'],
        defaultModel: 'llama3.2:latest',
        statusMessage: 'Connected locally to Ollama (2 models ready).',
      ),
    );
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          appBar: AppBar(
            actions: [
              LocalAiStatusButton(
                repository: repo,
                selectedModel: selected,
                onModelChanged: (m) => selected = m,
              ),
            ],
          ),
          body: const SizedBox.shrink(),
        ),
      ),
    );

    await tester.tap(find.byKey(const ValueKey('local-ai-status-btn')));
    await tester.pumpAndSettle();

    expect(find.text('Connected'), findsOneWidget);
    expect(selected, 'llama3.2:latest');

    await tester.tap(find.byKey(const ValueKey('local-ai-model-dropdown')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('qwen2.5:3b').last);
    await tester.pumpAndSettle();
    expect(selected, 'qwen2.5:3b');
  });
}
