import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/platform/platform_profile.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/main.dart';
import 'package:nexus_app/shared/widgets/media_viewer_overlay.dart';

void main() {
  test('PlatformCapabilityProfile gates desktop-only CLI/loopback features honestly', () {
    final android = PlatformCapabilityProfile.forKind(NexusPlatformKind.android);
    expect(android.isMobile, isTrue);
    expect(android.isDesktopHost, isFalse);
    expect(android.supportsLocalOllama, isFalse);
    expect(android.supportsLocalMcp, isFalse);
    expect(android.supportsCliOcr, isFalse);

    final ios = PlatformCapabilityProfile.forKind(NexusPlatformKind.ios);
    expect(ios.isMobile, isTrue);
    expect(ios.supportsLocalOllama, isFalse);
    expect(ios.supportsLocalMcp, isFalse);
    expect(ios.supportsCliOcr, isFalse);

    for (final desktop in const [
      NexusPlatformKind.windows,
      NexusPlatformKind.linux,
      NexusPlatformKind.macos,
    ]) {
      final p = PlatformCapabilityProfile.forKind(desktop);
      expect(p.isDesktopHost, isTrue);
      expect(p.supportsLocalOllama, isTrue);
      expect(p.supportsLocalMcp, isTrue);
      expect(p.supportsCliOcr, isTrue);
    }
  });

  testWidgets('Android hides Ollama/MCP/Tesseract and groups Knowledge Graph & Workflows under Advanced',
      variant: TargetPlatformVariant.only(TargetPlatform.android),
      (tester) async {
    tester.view.physicalSize = const Size(412, 915);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    // Open Drawer from Gallery.
    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();

    // Ollama status button hidden in Drawer footer.
    expect(find.byKey(const ValueKey('local-ai-status-btn')), findsNothing);

    // Advanced section holds Knowledge Graph & Workflows (hidden until expanded).
    expect(find.byKey(const ValueKey('drawer-advanced-section')), findsOneWidget);
    expect(
      find.byKey(const ValueKey('drawer-advanced-knowledge-graph')),
      findsNothing,
    );
    await tester.tap(find.byKey(const ValueKey('drawer-advanced-section')));
    await tester.pumpAndSettle();
    expect(
      find.byKey(const ValueKey('drawer-advanced-knowledge-graph')),
      findsOneWidget,
    );
    expect(
      find.byKey(const ValueKey('drawer-advanced-workflows')),
      findsOneWidget,
    );

    // Navigate to Settings -> Ollama Model Packs & MCP card are hidden.
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Settings'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('local-ai-status-btn')), findsNothing);
    expect(find.text('Local AI Model Packs'), findsNothing);
    expect(find.text('Local MCP Server'), findsNothing);
    expect(tester.takeException(), isNull);
  });

  testWidgets('MediaViewerOverlay hides desktop CLI Scan Text button on Android',
      variant: TargetPlatformVariant.only(TargetPlatform.android),
      (tester) async {
    tester.view.physicalSize = const Size(412, 915);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: const MediaViewerOverlay(
          repository: UnlinkedEngineRepository(),
          items: [
            MediaViewerItem(
              fileId: 1,
              rootId: 'r1',
              relPath: 'Camera/test.jpg',
              displayName: 'test.jpg',
              ext: 'jpg',
            ),
          ],
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-scan-text-btn')), findsNothing);
  });

  testWidgets('Windows desktop retains Ollama button and CLI Scan Text button',
      variant: TargetPlatformVariant.only(TargetPlatform.windows),
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('local-ai-status-btn')), findsOneWidget);
    expect(find.byKey(const ValueKey('drawer-advanced-section')), findsNothing);

    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Home'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('local-ai-status-btn')), findsOneWidget);
  });

  testWidgets('Android consolidates Library into Files without duplicate Images/Videos tabs',
      variant: TargetPlatformVariant.only(TargetPlatform.android),
      (tester) async {
    tester.view.physicalSize = const Size(412, 915);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Files'),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('tab-library-all')), findsOneWidget);
    expect(find.byKey(const ValueKey('tab-library-documents')), findsOneWidget);
    expect(find.byKey(const ValueKey('tab-library-audio')), findsOneWidget);
    expect(find.byKey(const ValueKey('tab-library-collections')), findsOneWidget);
    expect(find.byKey(const ValueKey('tab-library-images')), findsNothing);
    expect(find.byKey(const ValueKey('tab-library-videos')), findsNothing);
    expect(tester.takeException(), isNull);
  });
}
