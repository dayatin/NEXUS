//! NEXUS Layer 2 module `indexer` — foundation scaffold.
//!
//! Responsibility: Incremental scan, drive remount reconciliation, and search outbox producer.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "indexer";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "indexer");
        assert_eq!(MODULE_LAYER, 2);
    }
}
