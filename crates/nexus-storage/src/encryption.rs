//! Live SQLCipher at-rest page encryption and safe plaintext-to-encrypted migration (`DEBT-017`).
//!
//! Security invariants:
//! - Uses raw 256-bit `KeyBytes` formatted as SQLCipher hex key (`x'<64-hex>'`) via
//!   zeroized buffers; never logs or persists plaintext key material.
//! - Fails closed on wrong key before returning a `NexusStore` handle.
//! - Migration preserves an atomic sibling `<db>.plaintext.bak` until `PRAGMA integrity_check`
//!   and raw-byte non-plaintext verification both succeed.

use crate::{NexusStore, configure_connection, map_sqlite_err, migrations};
use nexus_crypto::KeyBytes;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use rusqlite::Connection;
use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use zeroize::Zeroize;

/// Standard 16-byte plaintext SQLite file magic header.
pub const SQLITE_PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

fn key_to_hex_pragma(key: &KeyBytes) -> String {
    let mut hex = String::with_capacity(64);
    for b in key.as_bytes() {
        let _ = write!(&mut hex, "{b:02x}");
    }
    let pragma = format!("PRAGMA key = \"x'{hex}'\";");
    hex.zeroize();
    pragma
}

fn escape_sql_path(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

/// Return `true` when `path` exists and starts with the plaintext SQLite 3 magic header.
pub fn is_plaintext_sqlite_file(path: impl AsRef<Path>) -> NexusResult<bool> {
    let p = path.as_ref();
    if !p.exists() {
        return Ok(false);
    }
    let mut f = fs::File::open(p).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed to read sqlite header: {e}"),
            false,
        )
    })?;
    let mut buf = [0u8; 16];
    let n = f.read(&mut buf).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed to inspect sqlite header: {e}"),
            false,
        )
    })?;
    Ok(n == 16 && &buf == SQLITE_PLAINTEXT_MAGIC)
}

/// Verify an existing SQLite connection responds to `sqlite_master` (fails closed on wrong key).
fn verify_key_access(conn: &Connection) -> NexusResult<()> {
    conn.query_row("SELECT count(*) FROM sqlite_master;", [], |r| {
        r.get::<_, i64>(0)
    })
    .map_err(|e| match e {
        rusqlite::Error::SqliteFailure(ffi, _)
            if matches!(
                ffi.code,
                rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt
            ) =>
        {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                "invalid database encryption key or corrupt encrypted database",
                false,
            )
        }
        other => map_sqlite_err(other),
    })?;
    Ok(())
}

impl NexusStore {
    /// Open or create a SQLCipher-encrypted SQLite database keyed by a 256-bit `KeyBytes`.
    ///
    /// Fails closed if the file exists and `key` does not decrypt it.
    pub fn open_encrypted(
        path: impl AsRef<Path>,
        key: &KeyBytes,
        now_ms: i64,
    ) -> NexusResult<Self> {
        let mut conn = Connection::open(path).map_err(map_sqlite_err)?;
        let mut pragma = key_to_hex_pragma(key);
        let res = conn.execute_batch(&pragma);
        pragma.zeroize();
        res.map_err(map_sqlite_err)?;

        verify_key_access(&conn)?;
        configure_connection(&conn)?;
        migrations::run_migrations(&mut conn, now_ms)?;
        Ok(Self {
            conn,
            encrypted: true,
        })
    }

    /// Return `true` only when this live store was opened and verified with SQLCipher page encryption.
    pub fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    /// Safely migrate an existing plaintext SQLite database at `db_path` to SQLCipher encryption.
    ///
    /// Steps:
    /// 1. Refuses if `db_path` is missing or already encrypted.
    /// 2. Writes a verified sibling backup `<db>.plaintext.bak` without modifying the original.
    /// 3. Exports schema + all tables/rows atomically via `sqlcipher_export` into `<db>.enc.tmp`.
    /// 4. Reopens `<db>.enc.tmp` with `key`, asserts `PRAGMA integrity_check == "ok"`, and verifies
    ///    raw disk bytes do NOT start with `"SQLite format 3\0"`.
    /// 5. Atomically replaces `db_path`, returning the backup path for caller confirmation/wiping.
    pub fn migrate_plaintext_to_encrypted(
        db_path: impl AsRef<Path>,
        key: &KeyBytes,
        now_ms: i64,
    ) -> NexusResult<PathBuf> {
        let db = db_path.as_ref();
        if !db.exists() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                "cannot migrate missing database file",
                false,
            ));
        }
        if !is_plaintext_sqlite_file(db)? {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "database is not a plaintext SQLite file (already encrypted or invalid)",
                false,
            ));
        }

        let backup_path = PathBuf::from(format!("{}.plaintext.bak", db.display()));
        let tmp_enc = PathBuf::from(format!("{}.enc.tmp", db.display()));
        if tmp_enc.exists() {
            let _ = fs::remove_file(&tmp_enc);
        }

        // Preserve verified backup before touching the live database.
        fs::copy(db, &backup_path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("failed to create plaintext backup: {e}"),
                false,
            )
        })?;
        let orig_len = fs::metadata(db)
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("stat db failed: {e}"),
                    false,
                )
            })?
            .len();
        let bak_len = fs::metadata(&backup_path)
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("stat backup failed: {e}"),
                    false,
                )
            })?
            .len();
        if orig_len != bak_len {
            return Err(NexusError::new(
                NexusErrorCode::Internal,
                "plaintext backup size mismatch; aborting migration",
                false,
            ));
        }

        // Export plaintext DB into fresh encrypted sibling via SQLCipher's native exporter.
        {
            let plain = Connection::open(db).map_err(map_sqlite_err)?;
            let mut key_hex = String::with_capacity(64);
            for b in key.as_bytes() {
                let _ = write!(&mut key_hex, "{b:02x}");
            }
            let escaped_tmp = escape_sql_path(&tmp_enc);
            let mut sql = format!(
                "ATTACH DATABASE '{escaped_tmp}' AS encrypted KEY \"x'{key_hex}'\";\
                 SELECT sqlcipher_export('encrypted');\
                 DETACH DATABASE encrypted;"
            );
            key_hex.zeroize();
            let export_res = plain.execute_batch(&sql);
            sql.zeroize();
            export_res.map_err(map_sqlite_err)?;
        }

        // Verify encrypted candidate opens cleanly with `key`, passes integrity_check, and is ciphertext.
        if is_plaintext_sqlite_file(&tmp_enc)? {
            let _ = fs::remove_file(&tmp_enc);
            return Err(NexusError::new(
                NexusErrorCode::Internal,
                "encrypted export still carries plaintext SQLite header; aborting",
                false,
            ));
        }
        {
            let check = Self::open_encrypted(&tmp_enc, key, now_ms)?;
            if !check.integrity_check()? {
                drop(check);
                let _ = fs::remove_file(&tmp_enc);
                return Err(NexusError::new(
                    NexusErrorCode::CorruptData,
                    "encrypted database failed integrity_check; aborting",
                    false,
                ));
            }
        }

        // Remove stale plaintext WAL/SHM sidecars after closing, then swap atomically.
        for suffix in ["-wal", "-shm"] {
            let sidecar = PathBuf::from(format!("{}{suffix}", db.display()));
            if sidecar.exists() {
                let _ = fs::remove_file(&sidecar);
            }
        }
        fs::rename(&tmp_enc, db).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("atomic swap to encrypted DB failed: {e}"),
                false,
            )
        })?;
        Ok(backup_path)
    }
}
