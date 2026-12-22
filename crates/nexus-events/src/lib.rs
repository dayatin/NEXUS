//! NEXUS Layer 0 typed domain event definitions and bus trait.

use nexus_domain::JobStatus;
use nexus_kernel::{FileId, RootId};
use serde::{Deserialize, Serialize};

/// Canonical domain events flowing through NEXUS subsystems.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DomainEvent {
    /// Storage root changed availability or was added/removed.
    RootAvailabilityChanged {
        /// Affected root identifier.
        root_id: RootId,
        /// Whether root is now accessible.
        online: bool,
    },
    /// Indexed file metadata created or updated.
    FileIndexed {
        /// Indexed file identifier.
        file_id: FileId,
        /// Monotonic generation counter.
        generation: u64,
    },
    /// Indexed file removed or marked missing.
    FileRemoved {
        /// Removed file identifier.
        file_id: FileId,
    },
    /// Background job status updated.
    JobUpdated {
        /// Updated job snapshot.
        status: JobStatus,
    },
    /// Adaptive resource throttle state changed.
    ThrottleChanged {
        /// Optional throttle reason (`None` = normal operation).
        reason: Option<String>,
    },
}

/// Abstract domain event publisher (implemented by platform/runtime layers).
pub trait EventBus: Send + Sync {
    /// Publish a domain event to subscribers.
    fn publish(&self, event: DomainEvent);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_event_serde_round_trip() {
        let ev = DomainEvent::FileIndexed {
            file_id: FileId(7),
            generation: 3,
        };
        let s = serde_json::to_string(&ev).expect("ser");
        let back: DomainEvent = serde_json::from_str(&s).expect("de");
        assert_eq!(back, ev);
    }
}
