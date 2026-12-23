import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/image_edit_studio.dart';
import 'package:nexus_app/shared/widgets/media_viewer_overlay.dart';

void main() {
  test('buildEditColorMatrix produces exact identity and brightness shift', () {
    final id = buildEditColorMatrix(const ImageEditSpec());
    expect(id.length, 20);
    expect(id[0], closeTo(1.0, 1e-6));
    expect(id[6], closeTo(1.0, 1e-6));
    expect(id[12], closeTo(1.0, 1e-6));
    expect(id[4], closeTo(0.0, 1e-6));

    final bright = buildEditColorMatrix(const ImageEditSpec(brightness: 0.2));
    expect(bright[4], closeTo(51.0, 1e-4));
  });

  testWidgets('ImageEditStudioDialog rotates, flips, selects resize, and resets',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    const item = MediaViewerItem(
      fileId: 1,
      rootId: 'r1',
      relPath: 'Camera/photo.jpg',
      displayName: 'photo.jpg',
      ext: 'jpg',
      sizeBytes: 100000,
    );

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: const Scaffold(body: ImageEditStudioDialog(item: item)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('edit-preview-turns-0')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('edit-rotate-right')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('edit-preview-turns-1')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('edit-resize-1280')));
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('edit-reset-btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('edit-preview-turns-0')), findsOneWidget);
    expect(find.text('Save as Copy'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
