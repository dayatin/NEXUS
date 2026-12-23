import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/drives_view.dart';
import 'package:nexus_app/shared/widgets/nexus_preview_sheet.dart';

class _FakeColdStorageRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<VolumeDto>> listVolumes() async => const [
        VolumeDto(
          id: 'vol-c',
          label: 'OS',
          mountPath: 'C:/',
          kind: 'local',
          access: 'read_write',
          available: true,
          isRemovable: false,
        ),
      ];

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'usb-archive',
          label: 'USB Archive',
          canonicalUri: 'E:/Archive',
          availability: Availability.offlineDrive,
          syncEnabled: false,
          createdAtMs: 1000,
        ),
      ];

  @override
  Future<String> resolveFilePath(int fileId) async => 'E:/Archive/backup.txt';

  @override
  Future<FilePreviewDto> previewFile(
    int fileId, {
    int maxBytes = 4194304,
  }) async =>
      const TextFilePreviewDto(
        fileId: 10,
        mime: 'text/plain',
        text: 'Cached searchable metadata still visible offline.',
        headings: [],
        hasWarnings: false,
        untrusted: true,
      );
}

void main() {
  testWidgets('DrivesView renders Offline ghost badge and mounted volumes',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: DrivesView(repository: _FakeColdStorageRepo())),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Offline · Plug in USB Archive'), findsOneWidget);
    expect(find.text('Detected System Volumes'), findsOneWidget);
    expect(find.text('Mounted'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('NexusPreviewSheet shows offline badge and disables Open externally',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeColdStorageRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Builder(
            builder: (ctx) => ElevatedButton(
              onPressed: () => showNexusFilePreview(
                ctx,
                repository: repo,
                fileId: 10,
                displayName: 'backup.txt',
                relPath: 'backup.txt',
                rootId: 'usb-archive',
                ext: 'txt',
              ),
              child: const Text('Open'),
            ),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey('preview-offline-badge')), findsOneWidget);
    expect(find.text('Offline · Plug in USB Archive'), findsOneWidget);
    expect(
      find.text('Cached searchable metadata still visible offline.'),
      findsOneWidget,
    );
    final openBtn = tester.widget<OutlinedButton>(
      find.byKey(const ValueKey('preview-open-external')),
    );
    expect(openBtn.onPressed, isNull);
  });
}
