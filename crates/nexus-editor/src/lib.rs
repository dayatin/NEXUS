//! NEXUS Layer 4 module `editor` — safe edit sessions, undo/redo, autosave & crash recovery.

pub mod recovery;
pub mod session;

pub use recovery::{
    RECOVERY_MAGIC, RECOVERY_VERSION, RecoveryOutcome, RecoverySnapshot, discard_recovery,
    load_recovery, recover_session, write_autosave,
};
pub use session::{
    DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, EditSession, EditSessionState,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "editor";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "editor");
        assert_eq!(MODULE_LAYER, 4);
    }
}
