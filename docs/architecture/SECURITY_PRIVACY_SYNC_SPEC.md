# NEXUS — Security, Privacy & E2E Encrypted Sync Specification

**Document ID**: `NEXUS-SEC-001`  
**Status**: `validated` (Stage 0 closed; approved by user)  
**Traces To**: `FR-AI-03/07`, `FR-SYNC-01..03`, `FR-PRIV-01`, `FR-WF-01`, `FR-PLG-01`, `NFR-SEC-01`, `EC-08/09/10/14/16/17/18/20`

## 1. Threat Model & Trust Boundaries
| Threat / Adversary | Untrusted Surface | Required Defense |
|---|---|---|
| **Malicious files / archives** | PDFs, OOXML, SVG, images, videos, ZIP/TAR/7Z | Memory/page/pixel/time caps; strict zip-slip/zip-bomb/symlink rejection (`EC-09`); never execute macros/JS/DDE |
| **Path traversal / symlink loop** | Filenames, relative paths, sync manifests, archive entries | Canonicalize & enforce root containment (`../`, UNC, null bytes, reserved Win names rejected); cycle detection (`EC-02/10`) |
| **Prompt injection** | Document text, OCR output, transcripts, filenames | Strict separation of system policy vs `untrusted` delimited data (`FR-AI-07`); NO tool/workflow/cloud side effect executed from untrusted text without deterministic policy + explicit approval (`EC-16/20`) |
| **Unauthorized cloud egress** | AI adapters, sync, telemetry | Offline default; every outbound cloud call requires an unrevoked `consent_grants` row (`FR-AI-03`); zero hidden telemetry |
| **Compromised sync server** | Self-hosted sync relay & storage | **Zero-knowledge server**: all file chunks, filenames, paths, tags, and metadata AEAD-encrypted client-side before upload |
| **Lost / stolen / revoked device** | Local DB, caches, sync keys | OS keystore/hardware-backed wrapping; per-device key revocation + key rotation; encrypted rest storage for sensitive metadata/caches |
| **Rogue plugin** | Future third-party plugins (P8.2) | Declared capability manifest; deny-by-default fs/network/AI access |

## 2. Local Encryption & Key Hierarchy (`FR-PRIV-01`, `FR-SYNC-01`)
1. **Root Master Key (`MK`)**: 256-bit random key generated on device setup; backed up via user-controlled **recovery key / passphrase** (Argon2id KDF). Never sent to any server in plaintext.
2. **Device Keypair (`DK`)**: Ed25519 signing + X25519 key agreement per device, stored in OS keystore (Win DPAPI/Cred Manager, Linux Secret Service, macOS/iOS Keychain/Secure Enclave, Android Keystore/StrongBox; WebCrypto non-extractable key on Web).
3. **Wrapped Root Keys (`RK`)**: Per synced storage root; wrapped to authorized devices' public keys so **revoking a device stops future updates** and prompts re-key rotation for sensitive roots (`EC-18`).
4. **Content Encryption**: Chunked AEAD (e.g., `XChaCha20-Poly1305` or `AES-256-GCM`) with unique nonces, authenticating `(root_id, chunk_id, chunk_hash, version)` as associated data (AAD).
5. **Purge & Export**: `purge_nexus_data` securely deletes NEXUS indexes, caches, keys, and DB while **never touching user original files**!

## 3. E2E Encrypted Sync Protocol (`FR-SYNC-02`, `FR-SYNC-03`)
- **Selective Sync**: Opt-in per `storage_roots` or `collections` (`sync_enabled = 1`).
- **Chunking & Resumable Transfers**: Large files split into content-defined/fixed encrypted chunks (e.g., 4 MB max), deduplicated by encrypted/keyed content hash, resumable per missing chunk, verified by hash before atomic local commit.
- **Encrypted Metadata Manifest**: Relative path, size, mtime, tags, and hashes are serialized and AEAD-encrypted inside manifest records — the server stores only opaque IDs, sizes (bucketed/padded option), ciphertext blobs, and device signatures.
- **Explicit Conflict Policy (`EC-17`)**:
  - **NEVER** assume binary files (PDF, DOCX, XLSX, images, video, audio) can be safely CRDT-merged.
  - When `local_hash != last_synced_hash && remote_hash != last_synced_hash`, preserve **both** versions by writing an explicit sibling conflict copy (`<stem> (conflict <device> <UTC-ts>).<ext>`), recording `sync_state.conflict_copy_of`, and surfacing a user resolution dialog.
- **Key Loss Honesty (`EC-18`)**: Clearly warn users during setup that NEXUS cannot reset or recover lost E2E root keys without their recovery backup.

## 4. Privacy & Approval Audit Controls
- Every outbound cloud AI call, destructive file operation, cleanup batch, workflow action, permission grant/revocation, and device pairing/revocation writes an append-only `audit_log` entry viewable in **Activity** & **Settings**.
- Destructive or outbound workflow steps always default to `dry_run` + explicit user approval (`FR-WF-01`).
