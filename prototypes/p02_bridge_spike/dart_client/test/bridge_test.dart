import 'dart:io';
import 'package:nexus_bridge_dart_client/nexus_bridge.dart';
import 'package:test/test.dart';

String resolveDllPath() {
  return Platform.environment['NEXUS_BRIDGE_DLL'] ??
      r'C:\nexus-bench\target\release\nexus_bridge_spike.dll';
}

void main() {
  late NexusBridge bridge;

  setUpAll(() {
    bridge = NexusBridge(resolveDllPath());
  });

  test('ABI version matches contract v1', () {
    expect(bridge.abiVersion(), equals(1));
  });

  test('typed batch round-trip preserves Unicode/RTL/CJK/emoji', () {
    final resp = bridge.queryBatch('café 年度报告 تقرير 🚀', limit: 10);
    expect(resp['query_echo'], equals('café 年度报告 تقرير 🚀'));
    final items = resp['items'] as List<dynamic>;
    expect(items.length, equals(10));
    expect(items.any((e) => (e['filename'] as String).contains('年度报告')), isTrue);
    expect(items.any((e) => (e['filename'] as String).contains('تقرير')), isTrue);
  });

  test('panic at Rust boundary returns structured statusPanic without crashing VM', () {
    expect(
      () => bridge.queryBatch('boom', limit: 1, shouldPanic: true),
      throwsA(isA<BridgeException>().having((e) => e.code, 'code', statusPanic)),
    );
  });

  test('64 KB binary buffer transfers with matching FNV-1a checksum', () {
    final bytes = bridge.fetchThumbnail(64 * 1024);
    expect(bytes.length, equals(64 * 1024));
    expect(bridge.fnv1aRust(bytes), equals(NexusBridge.fnv1aDart(bytes)));
  });

  test('cancellation token stops Rust loop cleanly', () {
    final (codeOk, doneOk) = bridge.runCancellable(500, cancelFirst: false);
    expect(codeOk, equals(statusOk));
    expect(doneOk, equals(500));

    final (codeCancel, doneCancel) = bridge.runCancellable(500, cancelFirst: true);
    expect(codeCancel, equals(statusCancelled));
    expect(doneCancel, equals(0));
  });

  test('streaming callback receives ordered chunks and honors early stop', () {
    final (codeAll, seenAll) = bridge.streamChunks(5);
    expect(codeAll, equals(statusOk));
    expect(seenAll, equals([0, 1, 2, 3, 4]));

    final (codeStop, seenStop) = bridge.streamChunks(10, stopAt: 2);
    expect(codeStop, equals(statusCancelled));
    expect(seenStop, equals([0, 1, 2]));
  });
}
