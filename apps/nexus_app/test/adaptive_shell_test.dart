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

  testWidgets('Expanded desktop shell navigates across all 16 views with zero overflow',
      (tester) async {
    final controller = ThemeController(ThemeMode.light);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    expect(NexusDestination.values.length, 16);
    final sidebarScrollable = find.byType(Scrollable).first;
    for (final dest in NexusDestination.values) {
      final target = find.widgetWithText(ListTile, dest.label);
      await tester.scrollUntilVisible(
        target,
        120,
        scrollable: sidebarScrollable,
      );
      await tester.tap(target.first);
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: 'overflow on ${dest.label}');
    }
  });

  testWidgets('Medium tablet shell renders NavigationRail and drawer', (tester) async {
    final controller = ThemeController(ThemeMode.system);
    await pumpAtSize(tester, const Size(800, 900), controller);

    expect(find.byType(NavigationRail), findsOneWidget);
    expect(find.byIcon(Icons.menu), findsOneWidget);
    await tester.tap(find.byIcon(Icons.menu));
    await tester.pumpAndSettle();
    expect(find.byType(Drawer), findsOneWidget);
  });

  testWidgets('Compact mobile shell renders NavigationBar and More sheet', (tester) async {
    final controller = ThemeController(ThemeMode.dark);
    await pumpAtSize(tester, const Size(400, 800), controller);

    expect(find.byType(NavigationBar), findsOneWidget);
    await tester.tap(find.text('More'));
    await tester.pumpAndSettle();
    final sheetScrollable = find.byType(Scrollable).last;
    await tester.scrollUntilVisible(
      find.text('Knowledge Graph'),
      120,
      scrollable: sheetScrollable,
    );
    expect(find.text('AI Workspace'), findsOneWidget);
    expect(find.text('Knowledge Graph'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('Live ThemeMode switching works in Settings without restart', (tester) async {
    final controller = ThemeController(ThemeMode.system);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    final sidebarScrollable = find.byType(Scrollable).first;
    final settingsTile = find.widgetWithText(ListTile, 'Settings');
    await tester.scrollUntilVisible(
      settingsTile,
      150,
      scrollable: sidebarScrollable,
    );
    await tester.tap(settingsTile.first);
    await tester.pumpAndSettle();

    await tester.tap(find.text('Dark'));
    await tester.pumpAndSettle();
    expect(controller.value, ThemeMode.dark);

    await tester.tap(find.text('Light'));
    await tester.pumpAndSettle();
    expect(controller.value, ThemeMode.light);
  });
}
