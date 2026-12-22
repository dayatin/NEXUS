//! NEXUS Layer 2 module `filesystem` — foundation scaffold.
//!
//! Responsibility: Storage root discovery, watchers, traversal guards, and safe atomic file operations.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "filesystem";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "filesystem");
        assert_eq!(MODULE_LAYER, 2);
    }
}
