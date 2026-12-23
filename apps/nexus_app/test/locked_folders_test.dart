import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/bridge/biometric_auth_bridge.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/locked_folders_settings_card.dart';

class _LockedFoldersFakeRepo extends UnlinkedEngineRepository {
  _LockedFoldersFakeRepo({required this.items});

  final List<LockedFolderDto> items;
  final String validPin = '2580';

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<LockedFolderDto>> listLockedFolders() async =>
      List<LockedFolderDto>.from(items);

  @override
  Future<bool> unlockFolderSession(
    String rootId,
    String relPath,
    String pin,
  ) async {
    if (pin != validPin) return false;
    final idx =
        items.indexWhere((e) => e.rootId == rootId && e.relPath == relPath);
    if (idx >= 0) {
      items[idx] = LockedFolderDto(
        rootId: rootId,
        relPath: relPath,
        isUnlocked: true,
        createdAtMs: items[idx].createdAtMs,
      );
    }
    return true;
  }

  @override
  Future<bool> relockFolder(String rootId, String relPath) async {
    final idx =
        items.indexWhere((e) => e.rootId == rootId && e.relPath == relPath);
    if (idx >= 0) {
      items[idx] = LockedFolderDto(
        rootId: rootId,
        relPath: relPath,
        isUnlocked: false,
        createdAtMs: items[idx].createdAtMs,
      );
    }
    return true;
  }

  @override
  Future<bool> removeFolderLock(
    String rootId,
    String relPath,
    String pin,
  ) async {
    if (pin != validPin) return false;
    items.removeWhere((e) => e.rootId == rootId && e.relPath == relPath);
    return true;
  }
}

Widget _wrap(Widget child) => MaterialApp(
      theme: NexusTheme.dark(),
      home: Scaffold(body: SingleChildScrollView(child: child)),
    );

void main() {
  testWidgets('biometric bridge reports unavailable honestly off-Android',
      (tester) async {
    final res = await authenticateWithBiometrics();
    expect(res.available, isFalse);
    expect(res.authenticated, isFalse);
  }, variant: TargetPlatformVariant.only(TargetPlatform.windows));

  testWidgets('LockedFoldersSettingsCard handles wrong PIN, unlock, relock, and remove',
      (tester) async {
    final repo = _LockedFoldersFakeRepo(
      items: [
        const LockedFolderDto(
          rootId: 'r1',
          relPath: 'Private/Vault',
          isUnlocked: false,
        ),
      ],
    );

    await tester.pumpWidget(_wrap(LockedFoldersSettingsCard(repository: repo)));
    await tester.pumpAndSettle();

    expect(find.text('Locked Folders (Zero-Move Privacy)'), findsOneWidget);
    expect(find.textContaining('Original files are never moved'), findsOneWidget);
    expect(find.text('Private/Vault · Locked'), findsOneWidget);

    // Wrong PIN shows error snackbar and stays locked.
    await tester.tap(find.byKey(const ValueKey('folder-unlock-Private/Vault')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('folder-pin-input')),
      '0000',
    );
    await tester.tap(find.byKey(const ValueKey('folder-pin-submit')));
    await tester.pumpAndSettle();
    expect(find.text('Incorrect PIN. Folder stays locked.'), findsOneWidget);
    expect(find.text('Private/Vault · Locked'), findsOneWidget);

    // Valid PIN unlocks for this session.
    await tester.tap(find.byKey(const ValueKey('folder-unlock-Private/Vault')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('folder-pin-input')),
      '2580',
    );
    await tester.tap(find.byKey(const ValueKey('folder-pin-submit')));
    await tester.pumpAndSettle();
    expect(find.text('Private/Vault · Unlocked (this session)'), findsOneWidget);

    // Relock returns to Locked state.
    await tester.tap(find.byKey(const ValueKey('folder-relock-Private/Vault')));
    await tester.pumpAndSettle();
    expect(find.text('Private/Vault · Locked'), findsOneWidget);

    // Remove lock with valid PIN empties list.
    await tester
        .tap(find.byKey(const ValueKey('folder-remove-lock-Private/Vault')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('folder-pin-input')),
      '2580',
    );
    await tester.tap(find.byKey(const ValueKey('folder-pin-submit')));
    await tester.pumpAndSettle();
    expect(find.textContaining('No locked folders yet.'), findsOneWidget);
  });
}
