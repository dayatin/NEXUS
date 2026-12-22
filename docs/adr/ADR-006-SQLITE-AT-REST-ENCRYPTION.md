# ADR-006: SQLite At-Rest Encryption Strategy (`DEBT-017`)

**Status:** Accepted (Phased: Option A implemented in `GA-03`; Option B deferred pending C/OpenSSL toolchain & license review)  
**Date:** 2026-12-22

---

## Context
NEXUS stores canonical file metadata, tags, collections, consent grants, knowledge graph projections, and audit logs in a local bundled SQLite database (`rusqlite` `0.44`, `features = ["bundled"]`). As recorded in `DEBT-017` and [S11_RELEASE_READINESS.md](../release/S11_RELEASE_READINESS.md), the live SQLite database is currently **unencrypted on disk** (reported honestly by `EngineSession::security_posture()` as `sqlite_at_rest_encrypted = false`).

## Options Considered

1. **Option A — Pure-Rust Encrypted Snapshot Backup (`NXBK` v1, `GA-03`):**
   - Reuses existing audited workspace primitives (`Argon2id` + `XChaCha20-Poly1305` + `ZeroizeOnDrop`).
   - Zero new crates, zero C/OpenSSL toolchain dependencies, Apache-2.0 clean, `unsafe_code = "forbid"`.
   - Protects exported database/index backups, portable archives, and offline cold storage **today**.
   - Does **not** encrypt the live working SQLite/WAL file on disk while NEXUS is running.

2. **Option B — Full Live SQLite Page Encryption (`SQLCipher` or `sqlite3mc`):**
   - Encrypts live database pages, WAL, and indexes transparently at rest.
   - Requires native C compilation (`ENV-02` MSVC / cross-OS toolchains), crypto provider selection (OpenSSL vs platform crypto), license verification under `NFR-LIC-01` (BSD/MIT compatibility vs OpenSSL/SSLeay caveats), and OS keystore integration (`OsKeystore` trait from `S8-P8.1-01`).

## Decision
- **Implement Option A immediately (`GA-03`)** in `crates/nexus-crypto/src/snapshot.rs` (`seal_snapshot` / `open_snapshot`, `NXBK` v1 header bound into AEAD AAD).
- **Defer Option B** until `ENV-02` (MSVC Build Tools) and a platform-native `OsKeystore` adapter (DPAPI / macOS Keychain / Linux Secret Service / Android & iOS Keystore) are approved and provisioned.
- **Honesty invariant:** Keep `SecurityPostureDto.sqlite_at_rest_encrypted = false` and keep `DEBT-017` **open** until Option B is actually linked, tested, and verified on disk.

## Consequences
- Users and tooling can immediately produce tamper-evident, passphrase-protected `NXBK` backups with zero new dependency risk.
- No false claim of live database encryption is made anywhere in the UI, API, or release docs.
