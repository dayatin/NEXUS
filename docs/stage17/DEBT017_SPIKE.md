# Subphase 17.1.1 Spike — Live SQLite At-Rest Encryption (`DEBT-017`)

**Date:** 2026-12-23  
**Scope:** Evidence-based evaluation of `rusqlite 0.44.0` / `libsqlite3-sys 0.41.0` encryption backends, SPDX compliance (`NFR-LIC-01`), Windows/cross-OS build prerequisites, and migration/rollback design.  
**Status:** Read-only spike complete — **zero breaking edits made**.

---

## 1. Ground-Truth Findings from Cached Crates

Inspected locally:
- `rusqlite-0.44.0/Cargo.toml`
- `libsqlite3-sys-0.41.0/Cargo.toml` & `build.rs`
- `deny.toml` (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`, `CC0-1.0`, `ISC`, `Zlib`, `Unlicense`, `Unicode-3.0`)

| Feature / Option | Underlying Source | Build Prerequisites (Windows Host) | License Summary | Verdict |
|---|---|---|---|---|
| `rusqlite/bundled` *(current)* | Plain SQLite amalgamation | MSVC only (**OK**) | Public Domain | Unencrypted at rest (`sqlite_at_rest_encrypted = false`) |
| `rusqlite/bundled-sqlcipher` | `sqlcipher-src =421.0.0` + external OpenSSL | **`OPENSSL_DIR` required** — `build.rs:253` panics: `"Missing environment variable OPENSSL_DIR"` | SQLCipher BSD-style + OpenSSL 3.x (`Apache-2.0`) | **Blocked locally** without pre-installed OpenSSL |
| `rusqlite/bundled-sqlcipher-vendored-openssl` | `sqlcipher-src =421.0.0` + `openssl-sys/vendored` | **Perl + NASM required** (`perl=`, `nasm=`, `cmake=` all missing locally) | SQLCipher BSD-style + OpenSSL 3.x (`Apache-2.0`) | **Blocked locally & heavy in CI** until Strawberry Perl + NASM added |
| `sqlite3mc-src` (SQLite3 Multiple Ciphers) | Standalone amalgamation | C compiler only (zero Perl/NASM/OpenSSL) | Mixed MIT / Public Domain / CC0 per cipher | **Best future zero-OpenSSL option**, requires custom `-sys` crate (not built into `rusqlite 0.44`) |

---

## 2. Exact Toolchain Check (Windows Host)

- `perl`: **MISSING**
- `nasm`: **MISSING**
- `cmake`: **MISSING**
- `MSVC cl.exe / link.exe`: **PRESENT** (used successfully for `nexus_frb_glue.dll`)
- `OPENSSL_DIR`: **UNSET**

---

## 3. Existing Crypto Assets Ready to Reuse

`crates/nexus-crypto/` already provides zero-new-dep, `unsafe_code = "forbid"`, Apache-2.0 primitives:
- `Argon2id` (`derive_key_argon2id`, `generate_salt_16`)
- `XChaCha20-Poly1305` (`seal_aead`, `open_aead`, `generate_nonce_24`)
- `VaultEnvelope` (`vault.rs` — versioned, AAD-bound DEK wrapping, rotation, revocation)
- `NXBK` v1 encrypted metadata snapshot (`snapshot.rs` — `export_encrypted_metadata_snapshot`)
- `OsKeystore` trait (`vault.rs` — currently `UnavailableKeystore`; DPAPI/Keychain/SecretService/Android Keystore adapters not yet wired)

---

## 4. Safe Migration & Rollback Plan (When Backend Is Provisioned)

1. Detect plaintext DB magic header (`"SQLite format 3\0"`).
2. Create atomic sibling backup `<db>.plaintext.bak` (verified byte size before modifying anything).
3. Export all `21` tables into a fresh encrypted sibling DB (`<db>.enc.tmp`) keyed by a random 256-bit DEK wrapped in `VaultEnvelope` (stored in `OsKeystore` or user passphrase).
4. Open `<db>.enc.tmp` with the key and run `PRAGMA integrity_check;` + row-count parity across all `21` tables.
5. Verify raw disk bytes of `<db>.enc.tmp` and its `-wal` file do **not** start with `"SQLite format 3\0"` and do **not** contain known plaintext filenames.
6. Atomically replace `<db>` only after steps 4–5 pass; keep `<db>.plaintext.bak` until user confirms or securely wipes via `best_effort_wipe_file`.
7. **Honesty rule:** Flip `SecurityPostureDto.sqlite_at_rest_encrypted = true` **only** when live page encryption is compiled, enabled, and verified by integration tests.

---

## 5. Recommended Next Action

- **Do NOT** blindly enable `bundled-sqlcipher-vendored-openssl` until Perl + NASM are installed (it will immediately break local Windows builds and slow CI).
- Two honest choices for continuing Stage 17:
  1. **Install/provision** Strawberry Perl + NASM (or approve a custom `sqlite3mc` `-sys` crate) and then execute **17.1.2** (`PRAGMA key` live SQLite encryption).
  2. **Defer `17.1.2` as `[!] BLOCKED` (missing Perl/NASM/OPENSSL_DIR)** and immediately execute **17.2.1 — Windows Media Foundation Poster & 4-Keyframe Storyboard** (all prerequisites already present locally, zero new deps, zero GPL).
