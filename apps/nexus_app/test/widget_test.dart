import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/main.dart';

void main() {
  testWidgets('NexusApp renders honest Home shell in light and dark themes',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    for (final mode in [ThemeMode.light, ThemeMode.dark]) {
      final controller = ThemeController(mode);
      await tester.pumpWidget(
        NexusApp(
          repository: const UnlinkedEngineRepository(),
          themeController: controller,
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('NEXUS — Universal File Intelligence'), findsOneWidget);
      expect(find.text('v1'), findsOneWidget);
      expect(find.text('20'), findsOneWidget);
      expect(find.text('Unlinked Scaffold'), findsOneWidget);
      expect(find.text('contract_handshake'), findsOneWidget);
    }
  });
}
