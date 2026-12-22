//! NEXUS Layer 3 module `documents` — foundation scaffold.
//!
//! Responsibility: Document extraction, PDF structure/tables, and OCR orchestration boundaries.
//!
//! Status: scaffolded boundary only; runtime implementations are delivered in Stage 2+.

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "documents";

/// Architectural DAG layer (0 = pure core .. 5 = bridge facade).
pub const MODULE_LAYER: u8 = 3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "documents");
        assert_eq!(MODULE_LAYER, 3);
    }
}
