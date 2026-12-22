//! NEXUS Layer 1 module `storage` — foundation scaffold.
//!
//! Responsibility: Canonical SQLite repository, migrations, outbox, and storage analytics boundaries.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "storage";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "storage");
        assert_eq!(MODULE_LAYER, 1);
    }
}
