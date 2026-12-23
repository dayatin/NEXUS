//! Zero-move PIN-locked folders with salted Argon2id verification (`Subphase 15.2.1`).
//!
//! Never moves, locks on disk, or modifies original files; never persists or logs
//! plaintext PINs. Verification uses constant-time byte comparison.

use crate::hidden_folders::normalize_folder_rel_path;
use crate::{NexusStore, map_sqlite_err};
use nexus_crypto::{Argon2Params, derive_key_argon2id, generate_salt_16};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

/// Minimum length required for a folder-lock PIN.
pub const MIN_FOLDER_PIN_LEN: usize = 4;

/// Persisted locked-folder summary (never includes salt or hash material).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockedFolderRecord {
    /// Owning storage root ID.
    pub root_id: String,
    /// Normalized forward-slash relative path inside the root (`""` = root itself).
    pub rel_path: String,
    /// Unix epoch milliseconds when locked.
    pub created_at_ms: i64,
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn decode_hex(hex: &str) -> NexusResult<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return Err(NexusError::new(
            NexusErrorCode::Internal,
            "corrupt hex encoding in locked_folders",
            false,
        ));
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    let bytes = hex.as_bytes();
    let (pairs, _) = bytes.as_chunks::<2>();
    for pair in pairs {
        let s = std::str::from_utf8(pair).map_err(|_| {
            NexusError::new(
                NexusErrorCode::Internal,
                "invalid UTF-8 hex in locked_folders",
                false,
            )
        })?;
        let val = u8::from_str_radix(s, 16).map_err(|_| {
            NexusError::new(
                NexusErrorCode::Internal,
                "invalid hex byte in locked_folders",
                false,
            )
        })?;
        out.push(val);
    }
    Ok(out)
}

/// Constant-time equality comparison to avoid timing side channels on PIN hashes.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn validate_pin(pin: &str) -> NexusResult<&str> {
    let trimmed = pin.trim();
    if trimmed.chars().count() < MIN_FOLDER_PIN_LEN {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("folder lock PIN must be at least {MIN_FOLDER_PIN_LEN} characters"),
            false,
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "folder lock PIN must not contain control characters",
            false,
        ));
    }
    Ok(trimmed)
}

impl NexusStore {
    /// Lock a root-relative folder using a salted Argon2id hash (interactive production params).
    pub fn lock_folder(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
        now_ms: i64,
    ) -> NexusResult<LockedFolderRecord> {
        self.lock_folder_with_params(root_id, rel_path, pin, Argon2Params::INTERACTIVE, now_ms)
    }

    /// Lock a root-relative folder with explicit Argon2id params (used for fast tests).
    pub fn lock_folder_with_params(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
        params_cfg: Argon2Params,
        now_ms: i64,
    ) -> NexusResult<LockedFolderRecord> {
        let rid = root_id.trim();
        if rid.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "root_id must not be empty",
                false,
            ));
        }
        let clean_rel = normalize_folder_rel_path(rel_path)?;
        let clean_pin = validate_pin(pin)?;
        let salt = generate_salt_16()?;
        let derived = derive_key_argon2id(clean_pin.as_bytes(), &salt, params_cfg)?;
        let salt_hex = encode_hex(&salt);
        let hash_hex = encode_hex(derived.as_bytes());
        self.conn
            .execute(
                "INSERT INTO locked_folders (root_id, rel_path, pin_salt_hex, pin_hash_hex, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(root_id, rel_path) DO UPDATE SET
                    pin_salt_hex = excluded.pin_salt_hex,
                    pin_hash_hex = excluded.pin_hash_hex,
                    created_at_ms = excluded.created_at_ms",
                params![rid, clean_rel, salt_hex, hash_hex, now_ms],
            )
            .map_err(map_sqlite_err)?;
        Ok(LockedFolderRecord {
            root_id: rid.to_owned(),
            rel_path: clean_rel,
            created_at_ms: now_ms,
        })
    }

    /// Verify a candidate PIN against a locked folder using interactive production params.
    pub fn verify_locked_folder_pin(
        &self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
    ) -> NexusResult<bool> {
        self.verify_locked_folder_pin_with_params(root_id, rel_path, pin, Argon2Params::INTERACTIVE)
    }

    /// Verify a candidate PIN against a locked folder with explicit Argon2id params.
    pub fn verify_locked_folder_pin_with_params(
        &self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
        params_cfg: Argon2Params,
    ) -> NexusResult<bool> {
        let clean_rel = normalize_folder_rel_path(rel_path)?;
        let row: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT pin_salt_hex, pin_hash_hex
                 FROM locked_folders
                 WHERE root_id = ?1 AND rel_path = ?2",
                params![root_id.trim(), clean_rel],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(map_sqlite_err)?;
        let Some((salt_hex, expected_hex)) = row else {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                "folder is not locked",
                false,
            ));
        };
        let clean_pin = match validate_pin(pin) {
            Ok(p) => p,
            Err(_) => return Ok(false),
        };
        let salt = decode_hex(&salt_hex)?;
        let expected = decode_hex(&expected_hex)?;
        let derived = derive_key_argon2id(clean_pin.as_bytes(), &salt, params_cfg)?;
        Ok(ct_eq(derived.as_bytes(), &expected))
    }

    /// Remove a folder lock permanently after verifying the current PIN.
    pub fn remove_folder_lock(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
    ) -> NexusResult<bool> {
        self.remove_folder_lock_with_params(root_id, rel_path, pin, Argon2Params::INTERACTIVE)
    }

    /// Remove a folder lock permanently after verifying the PIN with explicit params.
    pub fn remove_folder_lock_with_params(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
        params_cfg: Argon2Params,
    ) -> NexusResult<bool> {
        if !self.verify_locked_folder_pin_with_params(root_id, rel_path, pin, params_cfg)? {
            return Ok(false);
        }
        let clean_rel = normalize_folder_rel_path(rel_path)?;
        let affected = self
            .conn
            .execute(
                "DELETE FROM locked_folders WHERE root_id = ?1 AND rel_path = ?2",
                params![root_id.trim(), clean_rel],
            )
            .map_err(map_sqlite_err)?;
        Ok(affected > 0)
    }

    /// List all persisted locked folders (excluding salt and hash material).
    pub fn list_locked_folders(&self) -> NexusResult<Vec<LockedFolderRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT root_id, rel_path, created_at_ms
                 FROM locked_folders
                 ORDER BY created_at_ms DESC, root_id ASC, rel_path ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(LockedFolderRecord {
                    root_id: r.get(0)?,
                    rel_path: r.get(1)?,
                    created_at_ms: r.get(2)?,
                })
            })
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_sqlite_err)?);
        }
        Ok(out)
    }
}
