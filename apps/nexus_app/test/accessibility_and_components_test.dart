import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/main.dart';
import 'package:nexus_app/shared/widgets/nexus_empty_state.dart';

void main() {
  testWidgets('Ctrl+K command palette filters and jumps to Knowledge Graph',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final controller = ThemeController(ThemeMode.light);
    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: controller,
      ),
    );
    await tester.pumpAndSettle();

    await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyK);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
    await tester.pumpAndSettle();

    expect(find.byType(Dialog), findsOneWidget);
    await tester.enterText(find.byType(TextField), 'Knowledge Graph');
    await tester.pumpAndSettle();
    await tester.testTextInput.receiveAction(TextInputAction.go);
    await tester.pumpAndSettle();

    expect(find.byType(Dialog), findsNothing);
    expect(find.text('Engine unlinked'), findsOneWidget);
    expect(find.text('Knowledge Graph'), findsWidgets);
  });

  testWidgets('RTL layout renders cleanly on desktop and compact mobile',
      (tester) async {
    for (final size in [const Size(1280, 800), const Size(400, 800)]) {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.rtl,
          child: NexusApp(
            repository: const UnlinkedEngineRepository(),
            themeController: ThemeController(ThemeMode.dark),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: 'RTL overflow at $size');
    }
  });

  testWidgets('200% text scaling renders Home and Settings without overflow',
      (tester) async {
    for (final size in [const Size(400, 800), const Size(1280, 800)]) {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      await tester.pumpWidget(
        MediaQuery(
          data: MediaQueryData(
            size: size,
            textScaler: const TextScaler.linear(2.0),
          ),
          child: NexusApp(
            repository: const UnlinkedEngineRepository(),
            themeController: ThemeController(ThemeMode.light),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: '200% Home overflow at $size');

      // Open Settings via quick jump button to verify ChoiceChip wrapping at 200% scale.
      await tester.tap(find.byTooltip('Quick jump (Ctrl/Cmd+K)'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField), 'Settings');
      await tester.pumpAndSettle();
      await tester.testTextInput.receiveAction(TextInputAction.go);
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: '200% Settings overflow at $size');
    }
  });

  testWidgets('NexusEmptyState triggers optional action callback', (tester) async {
    var tapped = false;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: Scaffold(
          body: NexusEmptyState(
            kind: NexusStateKind.offline,
            icon: Icons.wifi_off,
            title: 'Offline',
            description: 'Cloud sync is paused.',
            badgeLabel: 'Offline core active',
            actionLabel: 'Retry',
            onAction: () => tapped = true,
          ),
        ),
      ),
    );
    await tester.tap(find.text('Retry'));
    expect(tapped, isTrue);
  });
}
