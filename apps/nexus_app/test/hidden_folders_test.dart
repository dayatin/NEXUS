import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/folders_view.dart';
import 'package:nexus_app/shared/widgets/hidden_folders_settings_card.dart';

class _HiddenFakeRepo extends UnlinkedEngineRepository {
  final List<HiddenFolderDto> hidden = [
    const HiddenFolderDto(
      rootId: 'r1',
      relPath: 'AppCache',
      reason: 'nomedia',
    ),
  ];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'r1',
          label: 'Media',
          canonicalUri: r'C:\Media',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 0,
        ),
      ];

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: 'C:/none.png',
        sourcePath: 'C:/none.png',
        kind: 'unavailable',
        ext: 'jpg',
        maxPx: maxPx,
      );

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async {
    final hiddenKeys = hidden.map((h) => '${h.rootId}:${h.relPath}').toSet();
    const all = [
      FolderSummaryDto(
        rootId: 'r1',
        relPath: 'Camera',
        name: 'Camera',
        itemCount: 4,
        totalBytes: 4096,
      ),
      FolderSummaryDto(
        rootId: 'r1',
        relPath: 'Statuses',
        name: 'Statuses',
        itemCount: 2,
        totalBytes: 2048,
      ),
    ];
    return all
        .where((f) => !hiddenKeys.contains('${f.rootId}:${f.relPath}'))
        .toList(growable: false);
  }

  @override
  Future<HiddenFolderDto> hideFolder(String rootId, String relPath) async {
    final dto = HiddenFolderDto(
      rootId: rootId,
      relPath: relPath,
      reason: 'user_hidden',
      createdAtMs: 1000,
    );
    hidden.add(dto);
    return dto;
  }

  @override
  Future<bool> unhideFolder(String rootId, String relPath) async {
    final before = hidden.length;
    hidden.removeWhere((h) => h.rootId == rootId && h.relPath == relPath);
    return hidden.length != before;
  }

  @override
  Future<List<HiddenFolderDto>> listHiddenFolders() async =>
      List<HiddenFolderDto>.from(hidden);
}

void main() {
  testWidgets('FoldersView long-press hides folder and Settings card restores it',
      (tester) async {
    final repo = _HiddenFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: FoldersView(repository: repo, mediaOnly: true)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Camera'), findsOneWidget);
    expect(find.text('Statuses'), findsOneWidget);

    await tester.longPress(find.byKey(const ValueKey('folder-card-r1-Statuses')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('folder-sheet-hide')));
    await tester.pumpAndSettle();

    expect(find.text('Statuses'), findsNothing);
    expect(find.text('Camera'), findsOneWidget);

    // Mount Settings card -> shows both .nomedia AppCache and user-hidden Statuses.
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: SingleChildScrollView(
            child: HiddenFoldersSettingsCard(repository: repo),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('AppCache'), findsOneWidget);
    expect(find.text('.nomedia'), findsOneWidget);
    expect(find.text('Statuses'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('unhide-folder-btn-r1-Statuses')));
    await tester.pumpAndSettle();
    expect(find.text('Statuses'), findsNothing);
    expect(tester.takeException(), isNull);
  });
}
