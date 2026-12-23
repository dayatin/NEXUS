//! Idempotent SQLite schema migration runner and integrity verification.

use crate::map_sqlite_err;
use nexus_kernel::NexusResult;
use rusqlite::{Connection, params};

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_initial_schema",
        sql: include_str!("../migrations/0001_initial_schema.sql"),
    },
    Migration {
        version: 2,
        name: "0002_hidden_folders",
        sql: include_str!("../migrations/0002_hidden_folders.sql"),
    },
    Migration {
        version: 3,
        name: "0003_media_metadata",
        sql: include_str!("../migrations/0003_media_metadata.sql"),
    },
    Migration {
        version: 4,
        name: "0004_locked_folders",
        sql: include_str!("../migrations/0004_locked_folders.sql"),
    },
];

/// Apply all pending migrations idempotently inside per-migration transactions.
pub fn run_migrations(conn: &mut Connection, now_ms: i64) -> NexusResult<i64> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at_ms INTEGER NOT NULL
        );",
    )
    .map_err(map_sqlite_err)?;

    let mut current: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )
        .map_err(map_sqlite_err)?;

    for m in MIGRATIONS {
        if m.version <= current {
            continue;
        }
        let tx = conn.transaction().map_err(map_sqlite_err)?;
        tx.execute_batch(m.sql).map_err(map_sqlite_err)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at_ms) VALUES (?1, ?2, ?3)",
            params![m.version, m.name, now_ms],
        )
        .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        current = m.version;
    }

    Ok(current)
}
