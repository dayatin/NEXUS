import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/local_mcp_settings_card.dart';

class _FakeMcpRepo extends UnlinkedEngineRepository {
  bool enabled = false;
  List<String> lastAllowedRoots = const [];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [
        RootDto(
          id: 'r-docs',
          label: 'Documents',
          canonicalUri: r'C:\Docs',
          availability: Availability.online,
          syncEnabled: false,
          createdAtMs: 0,
        ),
      ];

  @override
  Future<McpStatusDto> getMcpStatus({
    List<String> allowedRoots = const [],
  }) async {
    lastAllowedRoots = allowedRoots;
    return McpStatusDto(
      enabled: enabled,
      bindAddr: '127.0.0.1:47470',
      allowedRoots: allowedRoots,
      configSnippetJson: '{"allowedRoots":${allowedRoots.map((e) => '"$e"').toList()}}',
      tools: const [
        'nexus_list_roots',
        'nexus_search',
        'nexus_read_preview',
        'nexus_graph_neighbors',
      ],
    );
  }

  @override
  Future<McpStatusDto> setMcpEnabled({
    required bool enabled,
    List<String> allowedRoots = const [],
  }) async {
    this.enabled = enabled;
    return getMcpStatus(allowedRoots: allowedRoots);
  }
}

void main() {
  testWidgets('LocalMcpSettingsCard defaults off, toggles consent & root allowlist, copies config',
      (tester) async {
    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async {
        if (call.method == 'Clipboard.setData') {
          copied = (call.arguments as Map<dynamic, dynamic>)['text'] as String?;
        }
        return null;
      },
    );
    addTearDown(() {
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        null,
      );
    });

    final repo = _FakeMcpRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: SingleChildScrollView(child: LocalMcpSettingsCard(repository: repo))),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Default Off'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('mcp-root-r-docs')));
    await tester.pumpAndSettle();
    expect(repo.lastAllowedRoots, ['r-docs']);

    await tester.tap(find.byKey(const ValueKey('mcp-enable-switch')));
    await tester.pumpAndSettle();
    expect(repo.enabled, isTrue);
    expect(find.text('Loopback Active'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('mcp-copy-config')));
    await tester.pumpAndSettle();
    expect(copied, contains('r-docs'));
    expect(tester.takeException(), isNull);
  });
}
