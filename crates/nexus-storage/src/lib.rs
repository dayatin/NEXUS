//! NEXUS Layer 1 module `storage` — canonical SQLite WAL storage and migrations.

pub mod analytics;
pub mod collections;
pub mod encryption;
pub mod hidden_folders;
pub mod knowledge;
pub mod locked_folders;
pub mod media_meta;
pub mod migrations;
pub mod repo;

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use rusqlite::{Connection, ErrorCode};
use std::path::Path;

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "storage";

/// Architectural DAG layer (1 = infrastructure/storage).
pub const MODULE_LAYER: u8 = 1;

/// Canonical SQLite WAL store backing NEXUS metadata, outbox, audit log, and graph projections.
pub struct NexusStore {
    pub(crate) conn: Connection,
    pub(crate) encrypted: bool,
}

impl NexusStore {
    /// Open or create an on-disk SQLite store in WAL mode and apply pending migrations.
    pub fn open(path: impl AsRef<Path>, now_ms: i64) -> NexusResult<Self> {
        let mut conn = Connection::open(path).map_err(map_sqlite_err)?;
        configure_connection(&conn)?;
        migrations::run_migrations(&mut conn, now_ms)?;
        Ok(Self {
            conn,
            encrypted: false,
        })
    }

    /// Open an isolated in-memory SQLite store and apply pending migrations.
    pub fn open_in_memory(now_ms: i64) -> NexusResult<Self> {
        let mut conn = Connection::open_in_memory().map_err(map_sqlite_err)?;
        configure_connection(&conn)?;
        migrations::run_migrations(&mut conn, now_ms)?;
        Ok(Self {
            conn,
            encrypted: false,
        })
    }

    /// Re-run pending migrations explicitly (used to test idempotency and upgrades).
    pub fn migrate(&mut self, now_ms: i64) -> NexusResult<i64> {
        migrations::run_migrations(&mut self.conn, now_ms)
    }

    /// Return current applied schema version.
    pub fn schema_version(&self) -> NexusResult<i64> {
        self.conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .map_err(map_sqlite_err)
    }

    /// Run SQLite `PRAGMA integrity_check;`, returning `Ok(true)` when healthy.
    pub fn integrity_check(&self) -> NexusResult<bool> {
        let res: String = self
            .conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .map_err(map_sqlite_err)?;
        Ok(res == "ok")
    }
}

pub(crate) fn configure_connection(conn: &Connection) -> NexusResult<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;",
    )
    .map_err(map_sqlite_err)
}

/// Map SQLite errors into structured [`NexusError`] categories.
pub(crate) fn map_sqlite_err(err: rusqlite::Error) -> NexusError {
    if let rusqlite::Error::SqliteFailure(ffi, msg) = &err {
        let detail = msg.clone().unwrap_or_else(|| err.to_string());
        return match ffi.code {
            ErrorCode::DiskFull => NexusError::new(NexusErrorCode::DiskFull, detail, false),
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => {
                NexusError::new(NexusErrorCode::CorruptData, detail, false)
            }
            ErrorCode::ConstraintViolation => {
                NexusError::new(NexusErrorCode::InvalidArgument, detail, false)
            }
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => {
                NexusError::new(NexusErrorCode::ResourceLimit, detail, true)
            }
            _ => NexusError::new(NexusErrorCode::Internal, detail, false),
        };
    }
    NexusError::new(NexusErrorCode::Internal, err.to_string(), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "storage");
        assert_eq!(MODULE_LAYER, 1);
    }
}
