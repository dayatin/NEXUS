import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/video_storyboard_bridge.dart';
import 'package:nexus_app/shared/widgets/video_storyboard_strip.dart';

void main() {
  test('computeStoryboardTimestampsMs computes 10%/35%/60%/85% safely', () {
    expect(computeStoryboardTimestampsMs(100000), [10000, 35000, 60000, 85000]);
    expect(computeStoryboardTimestampsMs(0), [1000, 2000, 3000, 4000]);
    expect(computeStoryboardTimestampsMs(-50), [1000, 2000, 3000, 4000]);
  });

  test('storyboardFramePath derives deterministic indexed PNG paths', () {
    expect(
      storyboardFramePath('/data/thumbs/abc123.png', 0),
      '/data/thumbs/abc123_f0.png',
    );
    expect(
      storyboardFramePath('/data/thumbs/abc123.png', 3),
      '/data/thumbs/abc123_f3.png',
    );
  });

  test('VideoStoryboardDescriptor decodes frames and degrades honestly off-Android', () async {
    final dto = VideoStoryboardDescriptor.fromMap({
      'available': true,
      'durationMs': 60000,
      'framePaths': ['/tmp/f0.png', '/tmp/f1.png'],
      'frameTimestampsMs': [6000, 21000],
    });
    expect(dto.hasFrames, isTrue);
    expect(dto.durationMs, 60000);
    expect(dto.framePaths.length, 2);
    expect(dto.frameTimestampsMs, [6000, 21000]);

    final fallback = await extractVideoStoryboard(
      sourcePath: '/tmp/movie.mp4',
      cachePath: '/tmp/cache.png',
    );
    expect(fallback.available, isFalse);
    expect(fallback.hasFrames, isFalse);
  });

  testWidgets('VideoStoryboardStrip renders 4 chapters and fires tap-to-seek',
      (tester) async {
    Duration? sought;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: VideoStoryboardStrip(
            storyboard: const VideoStoryboardDescriptor(
              available: true,
              durationMs: 120000,
              framePaths: ['/a.png', '/b.png', '/c.png', '/d.png'],
              frameTimestampsMs: [12000, 42000, 72000, 102000],
            ),
            onSeek: (pos) => sought = pos,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('video-storyboard-strip')), findsOneWidget);
    expect(find.text('0:12'), findsOneWidget);
    expect(find.text('0:42'), findsOneWidget);
    expect(find.text('1:12'), findsOneWidget);
    expect(find.text('1:42'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('storyboard-chapter-2')));
    await tester.pumpAndSettle();
    expect(sought, const Duration(milliseconds: 72000));
    expect(tester.takeException(), isNull);
  });
}
