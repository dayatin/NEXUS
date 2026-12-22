//! NEXUS Layer 2 module `metadata` — foundation scaffold.
//!
//! Responsibility: MIME sniffing, core metadata, hashing, and safe preview metadata boundaries.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "metadata";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "metadata");
        assert_eq!(MODULE_LAYER, 2);
    }
}
