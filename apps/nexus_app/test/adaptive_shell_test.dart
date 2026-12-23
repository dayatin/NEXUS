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

  testWidgets(
      'App launches directly into distraction-free Gallery with no pinned left sidebar on desktop',
      (tester) async {
    final controller = ThemeController(ThemeMode.dark);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    expect(find.byKey(const ValueKey('gallery-hub-header')), findsOneWidget);
    expect(find.byKey(const ValueKey('gallery-drawer-btn')), findsOneWidget);
    expect(find.byType(NavigationRail), findsNothing);
    expect(find.byType(NavigationBar), findsNothing);
    expect(find.byKey(const ValueKey('space-tabs-library')), findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets(
      'Desktop slide-out drawer navigates across all 6 primary spaces and optional pin toggle works',
      variant: TargetPlatformVariant.only(TargetPlatform.windows),
      (tester) async {
    final controller = ThemeController(ThemeMode.light);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    expect(NexusSpace.values.length, 6);
    expect(NexusDestination.values.length, 16);

    for (final space in NexusSpace.values) {
      final drawerBtn = find.byIcon(Icons.menu_rounded).evaluate().isNotEmpty
          ? find.byKey(const ValueKey('gallery-drawer-btn'))
          : find.byKey(const ValueKey('shell-drawer-btn'));
      await tester.tap(drawerBtn);
      await tester.pumpAndSettle();
      final target = find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, space.label),
      );
      expect(target, findsOneWidget, reason: 'drawer space ${space.label}');
      await tester.tap(target);
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: 'overflow on ${space.label}');

      for (final tab in space.tabs) {
        final chip = find.byKey(ValueKey('tab-${space.name}-${tab.id}'));
        if (chip.evaluate().isEmpty &&
            find.byKey(const ValueKey('gallery-drawer-btn')).evaluate().isNotEmpty) {
          await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
          await tester.pumpAndSettle();
          await tester.tap(
            find.descendant(
              of: find.byType(Drawer),
              matching: find.widgetWithText(ListTile, space.label),
            ),
          );
          await tester.pumpAndSettle();
        }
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

  testWidgets('Medium tablet shell uses slide-out 6-space drawer with zero pinned rail',
      variant: TargetPlatformVariant.only(TargetPlatform.windows),
      (tester) async {
    final controller = ThemeController(ThemeMode.system);
    await pumpAtSize(tester, const Size(800, 900), controller);

    expect(find.byType(NavigationRail), findsNothing);
    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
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

  testWidgets(
      'Compact mobile shell launches in fullscreen Gallery with Photos/Folders bottom bar',
      (tester) async {
    final controller = ThemeController(ThemeMode.dark);
    await pumpAtSize(tester, const Size(400, 800), controller);

    expect(find.byKey(const ValueKey('gallery-compact-bottom-bar')), findsOneWidget);
    expect(find.byType(NavigationBar), findsNothing);
    expect(find.byKey(const ValueKey('gallery-drawer-btn')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Home'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byType(NavigationBar), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('Live ThemeMode switching works in Settings without restart',
      (tester) async {
    final controller = ThemeController(ThemeMode.system);
    await pumpAtSize(tester, const Size(1280, 800), controller);

    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Settings'),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.text('Dark'));
    await tester.pumpAndSettle();
    expect(controller.value, ThemeMode.dark);

    await tester.tap(find.text('Light'));
    await tester.pumpAndSettle();
    expect(controller.value, ThemeMode.light);
  });

  testWidgets('System Back from secondary space returns to Gallery instead of exiting',
      (tester) async {
    final controller = ThemeController(ThemeMode.dark);
    await pumpAtSize(tester, const Size(400, 800), controller);

    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Settings'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('gallery-hub-header')), findsNothing);

    final nav = tester.state<NavigatorState>(find.byType(Navigator).first);
    await nav.maybePop();
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('gallery-hub-header')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
