import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/media_viewer_overlay.dart';

class _ViewerFakeRepo extends UnlinkedEngineRepository {
  List<int> deletedIds = [];
  String? renamedTo;

  @override
  bool get isEngineLinked => true;

  @override
  Future<FileOpDto> renameFile(String rootId, String fromRel, String toRel) async {
    renamedTo = toRel;
    return FileOpDto(
      kind: 'rename',
      fromRel: fromRel,
      toRel: toRel,
      sizeBytes: 85800,
    );
  }

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: '',
        sourcePath: '',
        kind: 'unavailable',
        ext: 'jpg',
        maxPx: maxPx,
      );

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) async {
    deletedIds = List<int>.from(fileIds);
    return CleanupResultDto(
      mode: 'recycle_bin',
      removedFileIds: fileIds,
      reclaimedBytes: 1024,
    );
  }
}

void main() {
  const sampleItems = [
    MediaViewerItem(
      fileId: 1,
      rootId: 'r1',
      relPath: 'Camera/alpha.jpg',
      displayName: 'alpha.jpg',
      ext: 'jpg',
      sizeBytes: 85800,
      width: 720,
      height: 1584,
    ),
    MediaViewerItem(
      fileId: 2,
      rootId: 'r1',
      relPath: 'Camera/beta.png',
      displayName: 'beta.png',
      ext: 'png',
      sizeBytes: 204800,
      width: 1920,
      height: 1080,
    ),
  ];

  testWidgets(
      'MediaViewerOverlay desktop toolbar, navigation, rotate, shortcuts, and delete-to-bin',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _ViewerFakeRepo();
    var closed = false;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: MediaViewerOverlay(
          repository: repo,
          items: sampleItems,
          onClose: () => closed = true,
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('mv-top-toolbar')), findsOneWidget);
    expect(find.text('alpha.jpg'), findsWidgets);
    expect(find.text('720 × 1584'), findsOneWidget);
    expect(find.text('1 / 2'), findsOneWidget);

    // Filmstrip is shown by default when >1 item, supports 1-click jump & collapse toggle.
    expect(find.byKey(const ValueKey('mv-filmstrip-strip')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('mv-filmstrip-item-1')));
    await tester.pumpAndSettle();
    expect(find.text('2 / 2'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('mv-filmstrip-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-filmstrip-strip')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('mv-filmstrip-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-filmstrip-strip')), findsOneWidget);

    // Slideshow play/pause shows indicator and toggles cleanly via button.
    await tester.tap(find.byKey(const ValueKey('mv-slideshow-btn')));
    await tester.pump();
    expect(find.byKey(const ValueKey('mv-slideshow-indicator')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('mv-slideshow-btn')));
    await tester.pump();
    expect(find.byKey(const ValueKey('mv-slideshow-indicator')), findsNothing);

    // Info panel toggles via button, shows quick actions & histogram, supports inline rename.
    expect(find.byKey(const ValueKey('mv-info-panel')), findsNothing);
    await tester.tap(find.byKey(const ValueKey('mv-info-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-info-panel')), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-info-resize-btn')), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-info-copy-path-btn')), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-info-visual-search-btn')), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-info-open-loc-btn')), findsOneWidget);
    expect(find.text('Color histogram'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('mv-info-rename-btn')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('mv-rename-input')),
      'alpha_renamed.jpg',
    );
    await tester.tap(find.byKey(const ValueKey('mv-rename-submit')));
    await tester.pumpAndSettle();
    expect(repo.renamedTo, 'Camera/alpha_renamed.jpg');
    expect(find.text('alpha_renamed.jpg'), findsWidgets);

    await tester.tap(find.byKey(const ValueKey('mv-info-close-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-info-panel')), findsNothing);

    // Rotate 90 degrees via button (reset to index 0 first).
    await tester.tap(find.byKey(const ValueKey('mv-filmstrip-item-0')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('mv-rotate-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-rotated-stage-1-1')), findsOneWidget);

    // Next via chevron -> beta.png (rotation resets to 0).
    await tester.tap(find.byKey(const ValueKey('mv-next-btn')));
    await tester.pumpAndSettle();
    expect(find.text('2 / 2'), findsOneWidget);
    expect(find.byKey(const ValueKey('mv-rotated-stage-2-0')), findsOneWidget);

    // Previous via keyboard ArrowLeft -> alpha.jpg.
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowLeft);
    await tester.pumpAndSettle();
    expect(find.text('1 / 2'), findsOneWidget);

    // Delete alpha.jpg -> confirmation dialog -> RecycleBin.
    await tester.tap(find.byKey(const ValueKey('mv-delete-btn')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('mv-delete-confirm')));
    await tester.pumpAndSettle();
    expect(repo.deletedIds, [1]);
    expect(find.text('1 / 1'), findsOneWidget);

    // Zoom controls: initial 100%, zoom in, dropdown 200%, fit reset.
    expect(find.text('100%'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('mv-zoom-in-btn')));
    await tester.pumpAndSettle();
    expect(find.text('125%'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('mv-zoom-dropdown')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('200%'));
    await tester.pumpAndSettle();
    expect(find.text('200%'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('mv-zoom-fit-btn')));
    await tester.pumpAndSettle();
    expect(find.text('100%'), findsOneWidget);

    // Fullscreen hides toolbar/bottom bar; Escape exits fullscreen before closing viewer.
    await tester.tap(find.byKey(const ValueKey('mv-fullscreen-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-top-toolbar')), findsNothing);
    expect(find.byKey(const ValueKey('mv-exit-fullscreen-btn')), findsOneWidget);
    await tester.sendKeyEvent(LogicalKeyboardKey.escape);
    await tester.pumpAndSettle();
    expect(closed, isFalse);
    expect(find.byKey(const ValueKey('mv-top-toolbar')), findsOneWidget);

    // Close via Escape shortcut.
    await tester.sendKeyEvent(LogicalKeyboardKey.escape);
    await tester.pumpAndSettle();
    expect(closed, isTrue);
    expect(tester.takeException(), isNull);
  });

  testWidgets('MediaViewerOverlay compact mobile (400×800) renders zero overflow',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: MediaViewerOverlay(
          repository: _ViewerFakeRepo(),
          items: sampleItems,
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('mv-print-btn')), findsNothing);
    expect(find.byKey(const ValueKey('mv-more-menu')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
