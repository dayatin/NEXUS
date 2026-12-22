//! NEXUS Layer 0 pure kernel primitives (zero OS, IO, or FFI dependencies).

use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Current typed API contract version exposed by `nexus-api`.
pub const API_VERSION: u32 = 1;

/// Canonical identifier for an indexed file (local DB primary key).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FileId(pub u64);

/// Canonical identifier for a configured storage root.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RootId(pub String);

/// Unified cross-boundary error taxonomy matching `API_BRIDGE_CONTRACTS.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NexusErrorCode {
    /// Invalid input, malformed path, or limit exceeded.
    InvalidArgument,
    /// OS permission denied/revoked or missing consent grant.
    PermissionDenied,
    /// Requested file, root, model, or job not found.
    NotFound,
    /// External edit, sync conflict, or name collision.
    Conflict,
    /// Cancelled by user or adaptive policy.
    Cancelled,
    /// Disk full condition encountered safely.
    DiskFull,
    /// Memory, cache, thermal, or battery budget reached.
    ResourceLimit,
    /// Malformed file, archive bomb, or DB/index mismatch.
    CorruptData,
    /// Required local AI model missing or incompatible.
    ModelUnavailable,
    /// Offline while attempting an opt-in cloud or sync operation.
    NetworkUnavailable,
    /// Unexpected internal error or contained panic.
    Internal,
}

/// Structured error returned across module and bridge boundaries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NexusError {
    /// Machine-readable error category.
    pub code: NexusErrorCode,
    /// Safe human-readable message (no secrets).
    pub message: String,
    /// Whether retrying later may succeed.
    pub retryable: bool,
    /// Optional correlation ID for diagnostics.
    pub request_id: Option<String>,
}

impl NexusError {
    /// Construct a new structured error.
    pub fn new(code: NexusErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
            request_id: None,
        }
    }
}

impl fmt::Display for NexusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{:?}] {}", self.code, self.message)
    }
}

impl std::error::Error for NexusError {}

/// Convenience result alias using [`NexusError`].
pub type NexusResult<T> = Result<T, NexusError>;

/// Lock-free cooperative cancellation token safe to share across async jobs and FFI.
#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// Create a new uncancelled token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Signal cancellation.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Return `true` if cancellation was requested.
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Abstract clock trait so pure domain logic remains deterministically testable.
pub trait Clock: Send + Sync {
    /// Return current Unix timestamp in milliseconds.
    fn now_ms(&self) -> i64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_token_toggles_cleanly() {
        let tok = CancelToken::new();
        assert!(!tok.is_cancelled());
        let cloned = tok.clone();
        tok.cancel();
        assert!(cloned.is_cancelled());
    }

    #[test]
    fn error_display_and_serde_round_trip() {
        let err = NexusError::new(NexusErrorCode::ModelUnavailable, "model missing", true);
        let json = serde_json::to_string(&err).expect("serialize");
        let back: NexusError = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, err);
        assert!(err.to_string().contains("ModelUnavailable"));
    }
}
