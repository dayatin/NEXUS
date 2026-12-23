import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/features/views/automation_views.dart';
import 'package:nexus_app/features/views/collections_view.dart';
import 'package:nexus_app/features/views/connected_views.dart';
import 'package:nexus_app/features/views/modality_views.dart';
import 'package:nexus_app/main.dart';

void main() {
  testWidgets('Home onboarding card is visible, actionable, and dismissible',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: ThemeController(ThemeMode.light),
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

    expect(find.byKey(const ValueKey('onboarding-card')), findsOneWidget);
    expect(find.text('Quick Start — Privacy-First Workflow'), findsOneWidget);
    await tester.tap(find.text('Dismiss'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('onboarding-card')), findsNothing);
  });

  testWidgets(
      'Core unlinked views render with zero overflow under RTL and 200% text scaling',
      (tester) async {
    tester.view.physicalSize = const Size(800, 1024);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    const repo = UnlinkedEngineRepository();
    final views = <Widget>[
      const NexusBrowseView(repository: repo),
      const NexusSearchView(repository: repo),
      const NexusModalityView(
        kind: NexusModalityKind.documents,
        repository: repo,
      ),
      const NexusCollectionsView(repository: repo),
      const NexusAiWorkspaceView(repository: repo),
      const NexusKnowledgeGraphView(repository: repo),
      const NexusEditorsView(repository: repo),
      const NexusWorkflowsView(repository: repo),
      const NexusActivityView(repository: repo),
      const NexusStorageView(repository: repo),
      const NexusSyncView(repository: repo),
    ];

    for (final brightness in const [Brightness.light, Brightness.dark]) {
      final theme = brightness == Brightness.light
          ? NexusTheme.light()
          : NexusTheme.dark();
      for (final view in views) {
        await tester.pumpWidget(
          MaterialApp(
            theme: theme,
            builder: (context, child) => Directionality(
              textDirection: TextDirection.rtl,
              child: MediaQuery(
                data: MediaQuery.of(context).copyWith(
                  textScaler: const TextScaler.linear(2.0),
                ),
                child: child!,
              ),
            ),
            home: Scaffold(body: view),
          ),
        );
        await tester.pumpAndSettle();
        expect(find.byType(Scaffold), findsOneWidget);
      }
    }
  });
}
