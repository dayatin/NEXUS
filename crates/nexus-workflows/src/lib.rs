//! NEXUS Layer 4 module `workflows` — safe triggers, dry-run, approval gates & audit log.

pub mod engine;
pub mod model;

pub use engine::{evaluate_rule, execute_workflow};
pub use model::{
    PlannedStep, StepOutcome, WorkflowAction, WorkflowCondition, WorkflowEventContext,
    WorkflowRule, WorkflowTrigger,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "workflows";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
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
