import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/model_packs_settings_card.dart';

class _FakeModelPacksRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<ModelPackDto>> listModelPacks() async => const [
        ModelPackDto(
          id: 'text_docs',
          displayName: 'Text & Docs Pack',
          description: 'Offline semantic search across docs.',
          models: ['bge-small-en-v1.5 (i8)'],
          licenseSpdx: 'MIT',
          estimatedBytes: 141557760,
          minRamBytes: 536870912,
          targetShards: ['text_semantic.nxv1'],
          installed: true,
          checksumPresent: true,
          status: 'installed',
          packDir: r'C:\NEXUS\models\text-docs',
        ),
        ModelPackDto(
          id: 'visual_search',
          displayName: 'Visual Search Pack',
          description: 'Offline photo & video keyframe search.',
          models: ['siglip-base-patch16-224 (i8)'],
          licenseSpdx: 'Apache-2.0',
          estimatedBytes: 440401920,
          minRamBytes: 1073741824,
          targetShards: ['visual_semantic.nxv1'],
          installed: false,
          checksumPresent: false,
          status: 'not_installed',
          packDir: r'C:\NEXUS\models\visual-search',
        ),
      ];

  @override
  Future<MultimodalIndexStatusSummaryDto> getMultimodalIndexStatus() async =>
      const MultimodalIndexStatusSummaryDto(
        vectorsDir: r'C:\NEXUS\vectors',
        textVectors: 120,
        visualVectors: 0,
        audioVectors: 0,
        textMinScore: 0.28,
        visualMinScore: 0.22,
        audioMinScore: 0.24,
        tesseractAvailable: false,
        whisperAvailable: false,
      );
}

void main() {
  testWidgets('ModelPacksSettingsCard displays shard counts, cutoffs, and honest pack status',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: SingleChildScrollView(
            child: ModelPacksSettingsCard(repository: _FakeModelPacksRepo()),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Local AI Model Packs'), findsOneWidget);
    expect(find.text('Text: 120 (min 0.28)'), findsOneWidget);
    expect(find.text('Visual: 0 (min 0.22)'), findsOneWidget);
    expect(find.text('Text & Docs Pack'), findsOneWidget);
    expect(find.text('Installed'), findsOneWidget);
    expect(find.text('Visual Search Pack'), findsOneWidget);
    expect(find.text('Not Installed'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
