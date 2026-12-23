import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/navigation/nexus_destinations.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/main.dart';

void main() {
  Future<void> pumpAtSize(
    WidgetTester tester,
    Size size,
    ThemeController controller,
  ) async {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: controller,
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('Expanded desktop shell navigates across all 6 primary spaces and top tabs',
      (tester) async {
    final controller = ThemeController(ThemeMode.light);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    expect(NexusSpace.values.length, 6);
    expect(NexusDestination.values.length, 16);

    for (final space in NexusSpace.values) {
      final target = find.widgetWithText(ListTile, space.label);
      expect(target, findsOneWidget, reason: 'sidebar space ${space.label}');
      await tester.tap(target);
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: 'overflow on ${space.label}');

      for (final tab in space.tabs) {
        final chip = find.byKey(ValueKey('tab-${space.name}-${tab.id}'));
        await tester.ensureVisible(chip);
        await tester.tap(chip);
        await tester.pumpAndSettle();
        expect(
          tester.takeException(),
          isNull,
          reason: 'overflow on ${space.label} -> ${tab.label}',
        );
      }
    }
  });

  testWidgets('Medium tablet shell renders NavigationRail and 6-space drawer',
      (tester) async {
    final controller = ThemeController(ThemeMode.system);
    await pumpAtSize(tester, const Size(800, 900), controller);

    expect(find.byType(NavigationRail), findsOneWidget);
    expect(find.byIcon(Icons.menu), findsOneWidget);
    await tester.tap(find.byIcon(Icons.menu));
    await tester.pumpAndSettle();
    expect(find.byType(Drawer), findsOneWidget);
    expect(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.text('Storage Studio'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.text('Intelligence'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.text('Automation'),
      ),
      findsOneWidget,
    );
  });

  testWidgets('Compact mobile shell renders NavigationBar and 6-space More sheet',
      (tester) async {
    final controller = ThemeController(ThemeMode.dark);
    await pumpAtSize(tester, const Size(400, 800), controller);

    expect(find.byType(NavigationBar), findsOneWidget);
    await tester.tap(find.text('More'));
    await tester.pumpAndSettle();
    expect(
      find.descendant(
        of: find.byType(BottomSheet),
        matching: find.text('Intelligence'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: find.byType(BottomSheet),
        matching: find.text('Automation'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: find.byType(BottomSheet),
        matching: find.text('Settings'),
      ),
      findsOneWidget,
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets('Live ThemeMode switching works in Settings without restart',
      (tester) async {
    final controller = ThemeController(ThemeMode.system);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    await tester.tap(find.widgetWithText(ListTile, 'Settings'));
    await tester.pumpAndSettle();

    await tester.tap(find.text('Dark'));
    await tester.pumpAndSettle();
    expect(controller.value, ThemeMode.dark);

    await tester.tap(find.text('Light'));
    await tester.pumpAndSettle();
    expect(controller.value, ThemeMode.light);
  });
}
