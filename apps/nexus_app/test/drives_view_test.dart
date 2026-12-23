import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/drives_view.dart';
import 'package:nexus_app/shared/widgets/nexus_preview_sheet.dart';

class _DrivesFakeRepo extends UnlinkedEngineRepository {
  _DrivesFakeRepo({required this.roots});

  List<RootDto> roots;
  bool reconnectOnRefresh = true;
  int refreshCalls = 0;

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<VolumeDto>> listVolumes() async => const [];

  @override
  Future<List<RootDto>> listRoots() async => List<RootDto>.from(roots);

  @override
  Future<List<RootDto>> refreshRootAvailability() async {
    refreshCalls++;
    if (reconnectOnRefresh) {
      roots = roots
          .map(
            (r) => RootDto(
              id: r.id,
              label: r.label,
              canonicalUri: r.canonicalUri,
              volumeUuid: r.volumeUuid,
              availability: Availability.online,
              syncEnabled: r.syncEnabled,
              createdAtMs: r.createdAtMs,
            ),
          )
          .toList(growable: false);
    }
    return List<RootDto>.from(roots);
  }

  @override
  Future<FilePreviewDto> previewFile(int fileId, {int maxBytes = 65536}) async =>
      TextFilePreviewDto(
        fileId: fileId,
        mime: 'text/plain',
        text: 'cached cold-drive preview',
        headings: const [],
        hasWarnings: false,
        untrusted: true,
      );

  @override
  Future<String> resolveFilePath(int fileId) async => 'E:/Archive/notes.txt';
}

Widget _wrap(Widget child) => MaterialApp(
      theme: NexusTheme.dark(),
      home: Scaffold(body: child),
    );

void main() {
  testWidgets(
      'DrivesView shows Offline ghost badge and reconnects via Refresh Drives',
      (tester) async {
    final repo = _DrivesFakeRepo(
      roots: const [
        RootDto(
          id: 'usb1',
          label: 'USB Archive',
          canonicalUri: 'E:/Archive',
          availability: Availability.offlineDrive,
          syncEnabled: false,
          createdAtMs: 1000,
        ),
      ],
    );

    await tester.pumpWidget(_wrap(DrivesView(repository: repo)));
    await tester.pumpAndSettle();

    expect(find.text('Offline · Plug in USB Archive'), findsOneWidget);
    expect(
      find.textContaining('1 offline drive — metadata and search stay available'),
      findsOneWidget,
    );

    await tester.tap(find.byKey(const ValueKey('drives-refresh-btn')));
    await tester.pumpAndSettle();

    expect(repo.refreshCalls, 1);
    expect(find.text('Online'), findsOneWidget);
    expect(find.text('1 drive reconnected and back Online.'), findsOneWidget);
  });

  testWidgets('File preview disables Open External for offline drives',
      (tester) async {
    final repo = _DrivesFakeRepo(
      roots: const [
        RootDto(
          id: 'usb1',
          label: 'USB Archive',
          canonicalUri: 'E:/Archive',
          availability: Availability.offlineDrive,
          syncEnabled: false,
          createdAtMs: 1000,
        ),
      ],
    );

    await tester.pumpWidget(
      _wrap(
        Builder(
          builder: (ctx) => ElevatedButton(
            onPressed: () => showNexusFilePreview(
              ctx,
              repository: repo,
              fileId: 42,
              displayName: 'archive_notes.txt',
              rootId: 'usb1',
              relPath: 'archive_notes.txt',
              ext: 'txt',
            ),
            child: const Text('Open'),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();

    final btnFinder = find.byKey(const ValueKey('preview-open-external'));
    expect(btnFinder, findsOneWidget);
    final widget = tester.widget(btnFinder);
    if (widget is IconButton) {
      expect(widget.onPressed, isNull);
    } else if (widget is ButtonStyleButton) {
      expect(widget.onPressed, isNull);
    } else {
      fail('Unexpected button widget type: ${widget.runtimeType}');
    }
  });
}
