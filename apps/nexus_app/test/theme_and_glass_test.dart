import 'dart:ui';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/nexus_glass_card.dart';

void main() {
  test('dark theme defines exact 4-tier atmospheric surface palette and hairlines', () {
    final theme = NexusTheme.dark();
    final surfaces = theme.extension<NexusSurfaceColors>();
    expect(surfaces, isNotNull);

    expect(surfaces!.canvas, const Color(0xFF090C10));
    expect(surfaces.surface, const Color(0xFF0F141B));
    expect(surfaces.elevated, const Color(0xFF161D27));

    // Glass surface uses #1A222E at 0.72 alpha.
    expect((surfaces.glass.r * 255).round(), 0x1A);
    expect((surfaces.glass.g * 255).round(), 0x22);
    expect((surfaces.glass.b * 255).round(), 0x2E);
    expect(surfaces.glass.a, closeTo(0.72, 0.01));

    // Hairline border is subtle 1px white at ~0.08 alpha.
    expect(surfaces.hairline.a, closeTo(0.08, 0.01));
    expect(surfaces.accentPrimary, const Color(0xFF38BDF8));
    expect(surfaces.accentSecondary, const Color(0xFF2DD4BF));
    expect(theme.scaffoldBackgroundColor, const Color(0xFF090C10));

    final cardShape = theme.cardTheme.shape! as RoundedRectangleBorder;
    expect(cardShape.side.width, 1);
    expect(cardShape.side.color.a, closeTo(0.08, 0.01));
    expect(theme.dividerTheme.color!.a, closeTo(0.08, 0.01));
  });

  test('light theme exposes NexusSurfaceColors and NexusSemanticColors', () {
    final theme = NexusTheme.light();
    final surfaces = theme.extension<NexusSurfaceColors>()!;
    final semantics = theme.extension<NexusSemanticColors>()!;
    expect(surfaces.hairline.a, closeTo(0.08, 0.01));
    expect(theme.scaffoldBackgroundColor, surfaces.canvas);
    expect(semantics.privacy, surfaces.accentPrimary);

    final copied = surfaces.copyWith(canvas: const Color(0xFF123456));
    expect(copied.canvas, const Color(0xFF123456));
    final lerped = surfaces.lerp(NexusSurfaceColors.dark, 0.5);
    expect(lerped.canvas, isNotNull);
  });

  testWidgets('NexusGlassCard applies 14px BackdropFilter and handles tap + hover glow',
      (tester) async {
    var tapped = false;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Center(
            child: NexusGlassCard(
              semanticLabel: 'Glass demo card',
              onTap: () => tapped = true,
              child: const Text('Atmospheric Surface'),
            ),
          ),
        ),
      ),
    );

    final backdropFinder = find.byType(BackdropFilter);
    expect(backdropFinder, findsOneWidget);
    final backdrop = tester.widget<BackdropFilter>(backdropFinder);
    expect(
      backdrop.filter,
      ImageFilter.blur(sigmaX: 14, sigmaY: 14),
    );

    // Before hover: no ambient glow shadow.
    final outerBefore = tester
        .widgetList<AnimatedContainer>(find.byType(AnimatedContainer))
        .first;
    expect((outerBefore.decoration! as BoxDecoration).boxShadow, isEmpty);

    // Hover activates accent border glow & ambient shadow.
    final gesture = await tester.createGesture(kind: PointerDeviceKind.mouse);
    await gesture.addPointer(location: Offset.zero);
    addTearDown(gesture.removePointer);
    await tester.pump();
    await gesture.moveTo(tester.getCenter(find.byType(NexusGlassCard)));
    await tester.pumpAndSettle();

    final outerAfter = tester
        .widgetList<AnimatedContainer>(find.byType(AnimatedContainer))
        .first;
    expect((outerAfter.decoration! as BoxDecoration).boxShadow, isNotEmpty);

    await tester.tap(find.text('Atmospheric Surface'));
    await tester.pumpAndSettle();
    expect(tapped, isTrue);
  });

  testWidgets('NexusGlassCard selected state glows cleanly in light mode',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: const Scaffold(
          body: Center(
            child: NexusGlassCard(
              selected: true,
              child: Text('Selected glass card'),
            ),
          ),
        ),
      ),
    );

    final outer = tester
        .widgetList<AnimatedContainer>(find.byType(AnimatedContainer))
        .first;
    expect((outer.decoration! as BoxDecoration).boxShadow, isNotEmpty);
    expect(find.text('Selected glass card'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
