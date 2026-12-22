import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/bridge/bridge_bootstrap.dart';
import 'package:nexus_app/core/bridge/rust_bridge_json_codec.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';

void main() {
  group('RustBridge JSON codec & safe bootstrapper', () {
    test('decodeBridgeError extracts structured NexusError JSON from FRB wrapper', () {
      const wrapped =
          'AnyhowException({"code":"model_unavailable","message":"No LLM","retryable":false,"request_id":null})';
      final err = decodeBridgeError(wrapped);
      expect(err.code, NexusErrorCode.modelUnavailable);
      expect(err.message, 'No LLM');
      expect(err.retryable, isFalse);

      final fallback = decodeBridgeError('plain runtime error');
      expect(fallback.code, NexusErrorCode.internal);
      expect(fallback.message, 'plain runtime error');
    });

    test('decoders parse real nexus-api JSON envelopes cleanly', () {
      final info = decodeContractInfoJson(jsonEncode({
        'api_version': 1,
        'min_ui_version': 1,
        'engine_version': '0.1.0',
        'module_count': 20,
        'capabilities': ['contract_handshake', 'native_filesystem'],
      }));
      expect(info.moduleCount, 20);
      expect(info.capabilities, [
        PlatformCap.contractHandshake,
        PlatformCap.nativeFilesystem,
      ]);

      final roots = decodeRootsJson(jsonEncode([
        {
          'id': 'r1',
          'label': 'Docs',
          'canonical_uri': 'C:/docs',
          'volume_uuid': null,
          'availability': 'online',
          'sync_enabled': false,
          'created_at_ms': 100,
        }
      ]));
      expect(roots.single.label, 'Docs');

      final root = decodeRootJson(jsonEncode({
        'id': 'r2',
        'label': 'Photos',
        'canonical_uri': 'D:/photos',
        'volume_uuid': 'vol-1',
        'availability': 'online',
        'sync_enabled': true,
        'created_at_ms': 200,
      }));
      expect(root.id, 'r2');
      expect(root.syncEnabled, isTrue);

      final op = decodeFileOpJson(jsonEncode({
        'kind': 'rename',
        'from_rel': 'a.txt',
        'to_rel': 'b.txt',
        'size_bytes': 42,
      }));
      expect(op.kind, 'rename');
      expect(op.fromRel, 'a.txt');
      expect(op.toRel, 'b.txt');
      expect(op.sizeBytes, 42);

      final sync = decodeSyncStatusJson(jsonEncode({
        'configured': false,
        'connected': false,
        'status_message': 'Unconfigured',
      }));
      expect(sync.configured, isFalse);

      final summary = decodeStorageSummaryJson(jsonEncode({
        'total_active_files': 12,
        'total_bytes': 4096,
        'offline_or_missing_files': 1,
        'reclaimable_duplicate_bytes': 512,
        'by_root': [
          {'root_id': 'r1', 'file_count': 12, 'total_bytes': 4096},
        ],
        'by_extension': [
          {'ext': 'md', 'file_count': 7, 'total_bytes': 2048},
        ],
      }));
      expect(summary.byRoot.single.rootId, 'r1');
      expect(summary.byExtension.single.ext, 'md');
    });

    test('createNexusRepository falls back honestly when native DLL is absent', () async {
      final repo = await createNexusRepository();
      expect(repo.isEngineLinked, isFalse);
      final info = await repo.getContractInfo();
      expect(info.apiVersion, 1);
    });

    test('decodes GA-01 Stage 3-8 JSON payloads accurately', () {
      final page = decodeSearchPageJson(
        '{"hits":[{"file_id":7,"display_name":"budget.md","rel_path":"notes/budget.md",'
        '"root_id":"r1","ext":"md","snippet":"solar","score":1.5}],'
        '"total_hits":1,"facets":{"by_ext":[{"value":"md","count":1}],"by_root":[],"truncated":false},'
        '"cancelled":false}',
      );
      expect(page.totalHits, 1);
      expect(page.hits.single.fileId, 7);

      final dups = decodeDuplicateGroupsJson(
        '[{"digest_hex":"abcd","files":[{"id":1,"root_id":"r1","rel_path":"a.txt","display_name":"a.txt",'
        '"ext":"txt","mime":"text/plain","size_bytes":10,"mtime_ms":1,"availability":"online","tags":[]},'
        '{"id":2,"root_id":"r1","rel_path":"b.txt","display_name":"b.txt",'
        '"ext":"txt","mime":"text/plain","size_bytes":10,"mtime_ms":1,"availability":"online","tags":[]}],'
        '"reclaimable_bytes":10}]',
      );
      expect(dups.single.fileIds, [1, 2]);
      expect(dups.single.reclaimableBytes, 10);

      final audit = decodeAuditLogJson(
        '[{"id":1,"actor":"user","action":"rename","target":"a.txt","outcome":"ok","meta_json":null,"created_at_ms":42}]',
      );
      expect(audit.single.action, 'rename');

      final actions = decodeWorkflowActionsJson(
        '[{"id":"attach_rule_tag","description":"Attach tag","requires_approval":true}]',
      );
      expect(actions.single.requiresApproval, isTrue);

      final previews = decodeWorkflowPreviewsJson(
        '[{"rule_id":"r1","file_id":7,"action":"attach_rule_tag","outcome":"blocked_untrusted","detail":"EC-16"}]',
      );
      expect(previews.single.outcome, 'blocked_untrusted');

      final posture = decodeSecurityPostureJson(
        '{"sqlite_at_rest_encrypted":false,"os_keystore_available":false,"active_consent_grants":0,'
        '"offline_first_enforced":true,"untrusted_firewall_active":true,"e2e_sync_configured":false,'
        '"summary_note":"honest"}',
      );
      expect(posture.sqliteAtRestEncrypted, isFalse);
      expect(posture.offlineFirstEnforced, isTrue);

      final grants = decodeConsentGrantsJson(
        '[{"id":"g1","provider":"openai","scope":"cloud_inference","granted_at_ms":10,"revoked_at_ms":null}]',
      );
      expect(grants.single.isActive, isTrue);
    });
  });
}
