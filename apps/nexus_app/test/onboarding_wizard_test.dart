import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/bridge/suggested_folders.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/onboarding/onboarding_wizard_sheet.dart';

class _OnboardingFakeRepo extends UnlinkedEngineRepository {
  final List<VolumeDto> volumes = const [
    VolumeDto(
      id: 'win:C',
      label: r'C:\',
      mountPath: r'C:\',
      kind: 'fixed',
      access: 'read_write',
      available: true,
      isRemovable: false,
      freeBytes: 100 * 1024 * 1024 * 1024,
      totalBytes: 500 * 1024 * 1024 * 1024,
    ),
    VolumeDto(
      id: 'win:E',
      label: 'USB Backup (E:)',
      mountPath: r'E:\',
      kind: 'removable',
      access: 'read_write',
      available: true,
      isRemovable: true,
    ),
  ];

  final List<String> addedPaths = [];
  final List<String> indexedRootIds = [];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<VolumeDto>> listVolumes() async => volumes;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<RootDto> addRoot(String rootId, String label, String path) async {
    addedPaths.add(path);
    return RootDto(
      id: rootId,
      label: label,
      canonicalUri: path,
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 0,
    );
  }

  @override
  Future<IndexSummaryDto> indexRoot(
    String rootId, {
    bool computeHashes = true,
    String? opId,
  }) async {
    indexedRootIds.add(rootId);
    return IndexSummaryDto(
      rootId: rootId,
      indexed: 12,
      unchanged: 0,
      removed: 0,
      skipped: 0,
      cancelled: false,
      truncated: false,
    );
  }
}

void main() {
  test('VolumeDto round-trips JSON including optional capacities', () {
    const vol = VolumeDto(
      id: 'win:D',
      label: 'Data (D:)',
      mountPath: r'D:\',
      kind: 'fixed',
      access: 'read_write',
      available: true,
      isRemovable: false,
      freeBytes: 1024,
      totalBytes: 4096,
    );
    final decoded = VolumeDto.fromJson(vol.toJson());
    expect(decoded.id, 'win:D');
    expect(decoded.freeBytes, 1024);
    expect(decoded.totalBytes, 4096);
  });

  testWidgets('OnboardingWizardSheet displays drives, folders, exclusions, and indexes selected',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _OnboardingFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: OnboardingWizardSheet(
            repository: repo,
            foldersOverride: const [
              SuggestedFolder(label: 'Documents', path: r'C:\Users\demo\Documents'),
              SuggestedFolder(label: 'Downloads', path: r'C:\Users\demo\Downloads'),
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Detected Drives'), findsOneWidget);
    expect(find.text('USB Backup (E:)'), findsOneWidget);
    expect(find.textContaining('100 GiB free of 500 GiB'), findsOneWidget);
    expect(find.text('Documents'), findsOneWidget);
    expect(find.text('Downloads'), findsOneWidget);
    expect(find.text('node_modules'), findsOneWidget);
    expect(find.text('.git'), findsOneWidget);

    // Toggle an exclusion chip cleanly (scroll down inside the dialog list).
    await tester.drag(find.byType(ListView), const Offset(0, -300));
    await tester.pumpAndSettle();
    final buildChip = find.widgetWithText(FilterChip, 'build');
    await tester.tap(buildChip);
    await tester.pumpAndSettle();

    // Index the pre-selected Documents + Downloads folders.
    await tester.tap(find.text('Index 2 Selected'));
    await tester.pumpAndSettle();

    expect(repo.addedPaths, [
      r'C:\Users\demo\Documents',
      r'C:\Users\demo\Downloads',
    ]);
    expect(repo.indexedRootIds.length, 2);
    expect(find.text('Finished: 2 folder(s) indexed locally.'), findsOneWidget);
    expect(find.text('Done'), findsOneWidget);
  });
}
