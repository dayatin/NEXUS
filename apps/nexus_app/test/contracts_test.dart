import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';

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
      expect(file.contentHash, isNull);
      expect(file.toJson()['availability'], 'online');

      final withHash = FileRef.fromJson({
        ...file.toJson(),
        'content_hash': [1, 2, 3, 255],
      });
      expect(withHash.contentHash, [1, 2, 3, 255]);
      expect(withHash.toJson()['content_hash'], [1, 2, 3, 255]);
    });

    test('v1 service DTOs round-trip Rust serde JSON cleanly', () {
      final root = RootDto.fromJson({
        'id': 'r1',
        'label': 'Docs',
        'canonical_uri': '/docs',
        'volume_uuid': 'VOL-1',
        'availability': 'online',
        'sync_enabled': true,
        'created_at_ms': 42,
      });
      expect(root.volumeUuid, 'VOL-1');
      expect(root.toJson()['sync_enabled'], isTrue);

      final dirPage = DirPageDto.fromJson({
        'entries': [
          {
            'rel_path': 'sub',
            'name': 'sub',
            'is_dir': true,
            'size_bytes': 0,
            'mtime_ms': 10,
          }
        ],
        'total': 1,
        'skipped': 0,
      });
      expect(dirPage.entries.single.isDir, isTrue);

      final hit = SearchHitDto.fromJson({'file_id': 7, 'score': 1.25});
      expect(hit.fileId, 7);
      expect(hit.score, 1.25);

      final summary = StorageSummaryDto.fromJson({
        'total_active_files': 4,
        'total_bytes': 1024,
        'offline_or_missing_files': 0,
        'reclaimable_duplicate_bytes': 256,
      });
      expect(summary.reclaimableDuplicateBytes, 256);

      final rec = CleanupRecDto.fromJson({
        'kind': 'duplicate_copy',
        'file_ids': [1, 2],
        'estimated_reclaim_bytes': 256,
        'reason': 'Exact hash match',
        'requires_approval': true,
        'dry_run': true,
      });
      expect(rec.requiresApproval && rec.dryRun, isTrue);

      final sess = EditSessionDto.fromJson({
        'session_id': 's1',
        'rel_path': 'a.md',
        'is_dirty': true,
        'can_undo': true,
        'can_redo': false,
        'content': '# Hi',
      });
      expect(sess.content, '# Hi');
    });

    test('UnlinkedEngineRepository fails honestly without fake data', () async {
      const repo = UnlinkedEngineRepository();
      await expectLater(repo.listRoots(), throwsA(isA<NexusError>()));
      await expectLater(
        repo.searchFiles(const SearchRequestDto(text: 'x')),
        throwsA(isA<NexusError>()),
      );
      final sync = await repo.getSyncStatus();
      expect(sync.configured, isFalse);
      expect(sync.connected, isFalse);
    });
  });
}
