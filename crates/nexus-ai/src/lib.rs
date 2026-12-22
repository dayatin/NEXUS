//! NEXUS Layer 4 module `ai` — foundation scaffold.
//!
//! Responsibility: Provider-neutral AI traits, model registry, RAG citations, and prompt-injection firewall.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "ai";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "ai");
        assert_eq!(MODULE_LAYER, 4);
    }
}
