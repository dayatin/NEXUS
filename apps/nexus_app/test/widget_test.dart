import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/main.dart';

void main() {
  testWidgets(
      'NexusApp launches cleanly into Gallery and exposes Home & Settings via drawer / Spotlight',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    for (final mode in [ThemeMode.light, ThemeMode.dark]) {
      final controller = ThemeController(mode);
      await tester.pumpWidget(
        NexusApp(
          key: ValueKey(mode),
          repository: const UnlinkedEngineRepository(),
          themeController: controller,
        ),
      );
      await tester.pumpAndSettle();

      // Launches into edge-to-edge Gallery (no pinned sidebar, no dev handshake leakage).
      expect(find.byKey(const ValueKey('gallery-hub-header')), findsOneWidget);
      expect(find.text('Engine Contract Handshake'), findsNothing);
      expect(find.text('contract_handshake'), findsNothing);

      // Navigate cleanly via Ctrl/Cmd+K Spotlight to Home -> verifies Home shell.
      await tester.tap(find.byTooltip('Quick jump (Ctrl/Cmd+K)'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField), 'Home');
      await tester.pumpAndSettle();
      await tester.testTextInput.receiveAction(TextInputAction.go);
      await tester.pumpAndSettle();
      expect(find.text('NEXUS — Universal File Intelligence'), findsOneWidget);

      // Navigate cleanly via Ctrl/Cmd+K Spotlight to Settings -> System & Licensing.
      await tester.tap(find.byTooltip('Quick jump (Ctrl/Cmd+K)'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField), 'Settings');
      await tester.pumpAndSettle();
      await tester.testTextInput.receiveAction(TextInputAction.go);
      await tester.pumpAndSettle();
      await tester.scrollUntilVisible(
        find.text('System & Licensing'),
        300,
        scrollable: find.byType(Scrollable).last,
      );
      await tester.pumpAndSettle();
      expect(find.text('System & Licensing'), findsOneWidget);
      expect(find.text('Engine Contract Handshake'), findsOneWidget);
      expect(find.text('v1'), findsOneWidget);
      expect(find.text('20'), findsOneWidget);
      expect(find.text('contract_handshake'), findsOneWidget);
    }
  });
}
