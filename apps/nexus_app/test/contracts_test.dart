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

      final scoped = const ScopedSearchQueryDto(
        query: 'docker',
        rootIds: ['r1', 'r2'],
        modalities: ['documents'],
        minBytes: 1024,
        maxBytes: 1048576,
        modifiedAfterEpoch: 1700000000,
        limit: 25,
        offset: 5,
      ).toJson();
      expect(scoped['root_ids'], ['r1', 'r2']);
      expect(scoped['modalities'], ['documents']);
      expect(scoped['min_bytes'], 1024);
      expect(scoped['max_bytes'], 1048576);
      expect(scoped['modified_after_epoch'], 1700000000);

      final rich = RichSearchHitDto.fromJson({
        'file_id': 9,
        'display_name': 'plan.md',
        'rel_path': 'docs/plan.md',
        'root_id': 'r1',
        'ext': 'md',
        'size_bytes': 2048,
        'mtime_ms': 1700000000000,
        'score': 2.5,
      });
      expect(rich.sizeBytes, 2048);
      expect(rich.mtimeMs, 1700000000000);

      final cluster = DuplicateClusterDto.fromJson({
        'cluster_id': 'visual:7',
        'match_type': 'visual',
        'reclaimable_bytes': 4096,
        'files': [
          {
            'id': 7,
            'root_id': 'r1',
            'rel_path': 'a.bmp',
            'display_name': 'a.bmp',
            'ext': 'bmp',
            'mime': 'image/bmp',
            'size_bytes': 4096,
            'mtime_ms': 1700000000000,
            'content_hash': null,
            'availability': 'online',
            'tags': <String>[],
          },
          {
            'id': 8,
            'root_id': 'r1',
            'rel_path': 'b.bmp',
            'display_name': 'b.bmp',
            'ext': 'bmp',
            'mime': 'image/bmp',
            'size_bytes': 8192,
            'mtime_ms': 1700000001000,
            'content_hash': null,
            'availability': 'online',
            'tags': <String>['photo'],
          },
        ],
      });
      expect(cluster.clusterId, 'visual:7');
      expect(cluster.isVisual, isTrue);
      expect(cluster.isExact, isFalse);
      expect(cluster.reclaimableBytes, 4096);
      expect(cluster.files.length, 2);
      expect(cluster.files[1].displayName, 'b.bmp');

      final cleanup = CleanupResultDto.fromJson({
        'mode': 'recycle_bin',
        'removed_file_ids': [7],
        'reclaimed_bytes': 4096,
        'failed': [
          {'file_id': 'bad', 'reason': 'invalid file ID'},
        ],
        'search_outbox_synced': true,
      });
      expect(cleanup.mode, CleanupMode.recycleBin.wireValue);
      expect(cleanup.removedFileIds, [7]);
      expect(cleanup.reclaimedBytes, 4096);
      expect(cleanup.failed.single.fileId, 'bad');
      expect(cleanup.searchOutboxSynced, isTrue);

      final health = LocalAiHealthDto.fromJson({
        'endpoint': 'http://127.0.0.1:11434',
        'available': true,
        'models': ['llama3.2:latest'],
        'default_model': 'llama3.2:latest',
        'outbound_network_used': false,
        'status_message': 'Connected locally',
      });
      expect(health.available, isTrue);
      expect(health.defaultModel, 'llama3.2:latest');
      expect(health.outboundNetworkUsed, isFalse);

      final rag = RagAnswerDto.fromJson({
        'answer': 'Budget is 42k [S1].',
        'model_id': 'llama3.2:latest',
        'outbound_network_used': false,
        'citations': [
          {
            'marker': 'S1',
            'file_id': 11,
            'display_name': 'budget.pdf',
            'root_id': 'r1',
            'rel_path': 'finance/budget.pdf',
            'ext': 'pdf',
            'span_summary': 'p.12',
            'page': 12,
            'excerpt': 'Budget is 42k',
            'confidence': 0.85,
            'verified': true,
          },
        ],
        'rejected_markers': ['S99'],
        'injection_warnings': ['S1: instruction_override'],
        'has_ungrounded_claims': false,
        'retrieved_source_count': 1,
      });
      expect(rag.citations.single.page, 12);
      expect(rag.citations.single.verified, isTrue);
      expect(rag.rejectedMarkers, ['S99']);
      expect(rag.injectionWarnings.length, 1);

      final sg = KnowledgeGraphSubgraphDto.fromJson({
        'center_file_id': '1',
        'nodes': [
          {
            'id': '1',
            'file_id': 1,
            'label': 'alpha.md',
            'modality': 'document',
            'cluster': 'r1',
            'root_id': 'r1',
            'rel_path': 'alpha.md',
            'ext': 'md',
            'size_bytes': 128,
          },
        ],
        'edges': [
          {
            'source': '1',
            'target': '2',
            'weight': 0.8,
            'reason': '2 shared entities',
          },
        ],
      });
      expect(sg.centerFileId, '1');
      expect(sg.nodes.single.modality, 'document');
      expect(sg.edges.single.weight, 0.8);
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
