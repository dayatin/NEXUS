import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/media_viewer_overlay.dart';
import 'package:nexus_app/shared/widgets/scan_text_sheet.dart';

class _OcrFakeRepo extends UnlinkedEngineRepository {
  _OcrFakeRepo({required this.tesseractReady});
  final bool tesseractReady;

  @override
  bool get isEngineLinked => true;

  @override
  Future<MultimodalIndexStatusDto> checkMultimodalTools({
    String? whisperModelPath,
  }) async =>
      MultimodalIndexStatusDto(
        tesseractAvailable: tesseractReady,
        whisperAvailable: false,
        policyDecision: 'normal',
        maxWorkers: 2,
      );

  @override
  Future<MultimodalIndexResultDto> indexFileMultimodal({
    required int fileId,
    String? language,
    String? whisperModelPath,
  }) async =>
      MultimodalIndexResultDto(
        fileId: fileId,
        modality: 'image_ocr',
        chunksIndexed: 1,
        engineUsed: 'tesseract',
        status: 'indexed',
      );

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async =>
      const SearchPageDto(
        hits: [
          RichSearchHitDto(
            fileId: 42,
            rootId: 'r1',
            relPath: 'receipt.jpg',
            displayName: 'receipt.jpg',
            ext: 'jpg',
            score: 1.0,
            snippet: 'TOTAL DUE: 42.50',
          ),
        ],
        totalHits: 1,
        facets: SearchFacetsDto(),
      );
}

void main() {
  const item = MediaViewerItem(
    fileId: 42,
    rootId: 'r1',
    relPath: 'receipt.jpg',
    displayName: 'receipt.jpg',
    ext: 'jpg',
  );

  testWidgets('ScanTextSheet shows honest setup card when Tesseract unavailable',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: ScanTextSheet(
            repository: _OcrFakeRepo(tesseractReady: false),
            item: item,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('ocr-unavailable-card')), findsOneWidget);
    expect(find.text('Local OCR engine not installed'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('ScanTextSheet indexes via Tesseract and displays extracted text',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: ScanTextSheet(
            repository: _OcrFakeRepo(tesseractReady: true),
            item: item,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('ocr-result-summary')), findsOneWidget);
    expect(find.byKey(const ValueKey('ocr-extracted-text')), findsOneWidget);
    expect(find.text('TOTAL DUE: 42.50'), findsOneWidget);
    expect(find.byKey(const ValueKey('ocr-copy-btn')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
