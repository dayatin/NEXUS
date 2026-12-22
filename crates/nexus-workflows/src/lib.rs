//! NEXUS Layer 4 module `workflows` — foundation scaffold.
//!
//! Responsibility: Event triggers, conditions, dry-run previews, approval gates, and audit log.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "workflows";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "workflows");
        assert_eq!(MODULE_LAYER, 4);
    }
}
