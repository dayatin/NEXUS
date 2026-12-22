import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/main.dart';

void main() {
  testWidgets('Bootstrap shell renders honest status in light and dark themes',
      (tester) async {
    for (final mode in [ThemeMode.light, ThemeMode.dark]) {
      await tester.pumpWidget(
        NexusApp(
          repository: const UnlinkedEngineRepository(),
          themeMode: mode,
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('NEXUS'), findsOneWidget);
      expect(find.text('v1'), findsOneWidget);
      expect(find.text('20'), findsOneWidget);
      expect(find.text('No (unlinked scaffold)'), findsOneWidget);
      expect(find.text('contract_handshake'), findsOneWidget);
    }
  });
}
