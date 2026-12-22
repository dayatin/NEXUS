//! NEXUS Layer 4 module `plugins` — foundation scaffold.
//!
//! Responsibility: Capability-declared sandboxed plugin manifest and permission broker.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "plugins";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "plugins");
        assert_eq!(MODULE_LAYER, 4);
    }
}
