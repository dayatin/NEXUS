import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/video_edit_recipe.dart';
import 'package:nexus_app/shared/widgets/video_editor_view.dart';

void main() {
  test('VideoEditProject trim, split, delete, speed, undo/redo and JSON round-trip', () {
    final initial = VideoEditProject.initial(
      sourcePath: '/media/train.mp4',
      displayName: 'train.mp4',
      durationMs: 76000,
    );
    expect(initial.totalDurationMs, 76000);

    final history = VideoEditHistory(initial);

    // Split at 20s -> two clips totaling 76s.
    final split = initial.splitAtTimelineMs(20000);
    expect(split.clips.length, 2);
    expect(split.totalDurationMs, 76000);
    history.apply(split);

    // Edge split at 0ms is a safe no-op.
    expect(split.splitAtTimelineMs(0).clips.length, 2);

    // Speed 2.0x on second clip (56s -> 28s).
    final sped = split.updateSelectedClip((c) => c.copyWith(speed: 2.0));
    expect(sped.totalDurationMs, 48000);
    history.apply(sped);

    // Trim enforces minimum 250ms span.
    final trimmed = sped.trimSelectedClip(startMs: 50000, endMs: 50010);
    expect(trimmed.selectedClip.sourceSpanMs, kMinVideoClipDurationMs);

    // Delete clip removes it when >1 exist; cannot delete the final clip.
    final deleted = sped.deleteSelectedClip();
    expect(deleted.clips.length, 1);
    expect(deleted.deleteSelectedClip().clips.length, 1);

    // Undo / Redo.
    expect(history.undo()?.totalDurationMs, 76000);
    expect(history.redo()?.totalDurationMs, 48000);

    // Combined matrix is 20 finite doubles.
    final withEffects = sped.copyWith(
      filterPreset: VideoFilterPreset.cinematic,
      adjust: const VideoAdjustSpec(brightness: 0.1, contrast: 1.2, saturation: 1.1, warmth: 0.1),
      beauty: const VideoBeautySpec(glow: 0.4, soften: 0.3, brighten: 0.2, tone: 0.2),
    );
    final matrix = withEffects.buildCombinedColorMatrix();
    expect(matrix.length, 20);
    expect(matrix.every((v) => v.isFinite), isTrue);

    // JSON round-trip preserves non-destructive flags.
    final decoded = jsonDecode(withEffects.toPrettyJson()) as Map<String, dynamic>;
    expect(decoded['schema'], 'nexus-video-edit/v1');
    expect(decoded['non_destructive'], isTrue);
    expect(decoded['original_preserved'], isTrue);
    final roundTripped = VideoEditProject.fromJson(decoded);
    expect(roundTripped.clips.length, 2);
    expect(roundTripped.filterPreset, VideoFilterPreset.cinematic);
    expect(roundTripped.beauty.glow, closeTo(0.4, 0.001));
  });

  testWidgets('VideoEditorView matches mobile layout and handles all tabs & actions',
      (tester) async {
    tester.view.physicalSize = const Size(390, 844);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    VideoEditProject? saved;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: VideoEditorView(
          sourcePath: '/media/train.mp4',
          displayName: 'train.mp4',
          initialDurationMs: 76000,
          onSaveRecipe: (p) async {
            saved = p;
            return '/media/train.mp4.nexus-video.json';
          },
        ),
      ),
    );
    await tester.pumpAndSettle();

    // Verify all 6 bottom tabs and all 6 Trim action tiles render cleanly.
    for (final tab in ['trim', 'audio', 'canvas', 'filters', 'adjust', 'beauty']) {
      expect(find.byKey(ValueKey('video-tab-$tab')), findsOneWidget);
    }
    for (final tool in ['trim', 'speed', 'split', 'delete', 'crop', 'volume']) {
      expect(find.byKey(ValueKey('trim-tool-$tool')), findsOneWidget);
    }
    expect(find.text('00:00/01:16'), findsOneWidget);

    // Toggle Original sound -> Muted -> Undo -> Original sound.
    await tester.tap(find.byKey(const ValueKey('video-editor-original-sound')));
    await tester.pumpAndSettle();
    expect(find.text('Muted'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('video-editor-undo')));
    await tester.pumpAndSettle();
    expect(find.text('Original sound'), findsOneWidget);

    // Add duplicate clip -> Delete -> Undo.
    await tester.tap(find.byKey(const ValueKey('video-editor-add-clip')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('video-editor-clip-1')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('trim-tool-delete')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('video-editor-clip-1')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('video-editor-undo')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('video-editor-clip-1')), findsOneWidget);

    // Switch Speed to 2.0x and check updated timeline badge.
    await tester.tap(find.byKey(const ValueKey('trim-tool-speed')));
    await tester.pumpAndSettle();
    final speedChip = find.byKey(const ValueKey('video-speed-2.0'));
    await tester.ensureVisible(speedChip);
    await tester.tap(speedChip);
    await tester.pumpAndSettle();
    expect(find.text('2.0×'), findsWidgets);
    expect(find.text('00:00/01:54'), findsOneWidget); // 76s (clip 1) + 38s (clip 2 @ 2.0x)

    // Visit Audio, Canvas, Filters, Adjust, Beauty tabs cleanly without overflow.
    await tester.tap(find.byKey(const ValueKey('video-tab-audio')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('video-audio-original-switch')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('video-tab-canvas')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('video-canvas-r9x16')));
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('video-tab-filters')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('video-filter-vivid')));
    await tester.pumpAndSettle();
    expect(find.text('Vivid'), findsWidgets);

    await tester.tap(find.byKey(const ValueKey('video-tab-adjust')));
    await tester.pumpAndSettle();
    expect(find.text('Vignette'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('video-tab-beauty')));
    await tester.pumpAndSettle();
    expect(find.text('Glow'), findsOneWidget);

    // Save exports non-destructive recipe.
    await tester.tap(find.byKey(const ValueKey('video-editor-save')));
    await tester.pumpAndSettle();
    expect(saved, isNotNull);
    expect(saved!.filterPreset, VideoFilterPreset.vivid);
    expect(saved!.canvas.aspect, VideoAspectPreset.r9x16);
    expect(tester.takeException(), isNull);
  });
}
