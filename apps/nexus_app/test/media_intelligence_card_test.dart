import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/visual_file_card.dart';
import 'package:nexus_app/shared/widgets/waveform_preview_painter.dart';

class _IntelFakeRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: 'C:/none.png',
        sourcePath: 'C:/none.png',
        kind: 'video_metadata_poster',
        ext: 'mp4',
        maxPx: maxPx,
        durationMs: 125_000,
      );

  @override
  Future<MediaIntelligenceDto> getMediaIntelligence(int fileId) async {
    if (fileId == 1) {
      return const MediaIntelligenceDto(
        fileId: 1,
        ext: 'wav',
        mediaKind: 'audio',
        durationMs: 42_000,
        sampleRateHz: 44_100,
        channels: 2,
        waveformPeaks: [0.2, 0.7, 0.9, 0.4, 0.8, 0.3],
      );
    }
    return const MediaIntelligenceDto(
      fileId: 2,
      ext: 'mp4',
      mediaKind: 'video',
      durationMs: 125_000,
      sceneBoundaries: [
        SceneBoundaryDto(startMs: 0, endMs: 45_000),
        SceneBoundaryDto(startMs: 45_000, endMs: 125_000),
      ],
    );
  }
}

void main() {
  testWidgets('Audio card renders WaveformPreviewBar and inline play/pause toggle',
      (tester) async {
    var previewed = false;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: SizedBox(
            width: 260,
            height: 240,
            child: VisualFileCard(
              hit: const RichSearchHitDto(
                fileId: 1,
                displayName: 'podcast.wav',
                relPath: 'audio/podcast.wav',
                rootId: 'root-music-1797946139038',
                ext: 'wav',
                sizeBytes: 512000,
                score: 1.0,
              ),
              roots: const [],
              repository: _IntelFakeRepo(),
              icon: Icons.audio_file_outlined,
              onPreview: () => previewed = true,
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byType(WaveformPreviewBar), findsOneWidget);
    final playBtn = find.byKey(const ValueKey('audio-play-toggle-1'));
    expect(playBtn, findsOneWidget);
    await tester.tap(playBtn);
    await tester.pumpAndSettle();
    expect(previewed, isTrue);
  });

  testWidgets('Video card renders duration and scene-count badges', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: SizedBox(
            width: 260,
            height: 240,
            child: VisualFileCard(
              hit: const RichSearchHitDto(
                fileId: 2,
                displayName: 'demo_clip.mp4',
                relPath: 'video/demo_clip.mp4',
                rootId: 'root-videos-1797946139038',
                ext: 'mp4',
                sizeBytes: 2048000,
                score: 1.0,
              ),
              roots: const [],
              repository: _IntelFakeRepo(),
              icon: Icons.video_library_outlined,
              onPreview: () {},
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('02:05'), findsOneWidget);
    expect(find.text('2 scenes'), findsOneWidget);
  });
}
