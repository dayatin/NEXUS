import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';

void main() {
  group('NEXUS Dart <-> Rust JSON contract parity', () {
    test('ContractInfo matches nexus-api serde shape', () {
      const rustFixture = '''
      {
        "api_version": 1,
        "min_ui_version": 1,
        "engine_version": "0.1.0",
        "module_count": 20,
        "capabilities": [
          "contract_handshake",
          "native_filesystem",
          "live_watcher",
          "tantivy_search"
        ]
      }
      ''';
      final decoded =
          ContractInfo.fromJson(jsonDecode(rustFixture) as Map<String, dynamic>);
      expect(decoded.apiVersion, 1);
      expect(decoded.minUiVersion, 1);
      expect(decoded.engineVersion, '0.1.0');
      expect(decoded.moduleCount, 20);
      expect(decoded.capabilities, [
        PlatformCap.contractHandshake,
        PlatformCap.nativeFilesystem,
        PlatformCap.liveWatcher,
        PlatformCap.tantivySearch,
      ]);
      expect(decoded.toJson()['capabilities'], [
        'contract_handshake',
        'native_filesystem',
        'live_watcher',
        'tantivy_search',
      ]);
    });

    test('NexusError round-trips unknown and known codes safely', () {
      final err = NexusError.fromJson({
        'code': 'model_unavailable',
        'message': 'model missing',
        'retryable': true,
        'request_id': 'req-1',
      });
      expect(err.code, NexusErrorCode.modelUnavailable);
      expect(err.retryable, isTrue);
      expect(err.toJson()['code'], 'model_unavailable');

      final fallback = NexusError.fromJson({
        'code': 'future_error_code',
        'message': 'unknown',
        'retryable': false,
        'request_id': null,
      });
      expect(fallback.code, NexusErrorCode.internal);
    });

    test('FileRef preserves Unicode, CJK, RTL, and emoji paths', () {
      const rustFixture = '''
      {
        "id": 42,
        "root_id": "root-main",
        "rel_path": "Docs/年度报告_café.pdf",
        "display_name": "تقرير_المشروع_café.pdf",
        "ext": "pdf",
        "mime": "application/pdf",
        "size_bytes": 2048,
        "mtime_ms": 1750000000000,
        "content_hash": null,
        "availability": "online",
        "tags": ["finance", "🚀"]
      }
      ''';
      final file =
          FileRef.fromJson(jsonDecode(rustFixture) as Map<String, dynamic>);
      expect(file.id, 42);
      expect(file.relPath, 'Docs/年度报告_café.pdf');
      expect(file.displayName, 'تقرير_المشروع_café.pdf');
      expect(file.tags, ['finance', '🚀']);
      expect(file.toJson()['availability'], 'online');
    });
  });
}
