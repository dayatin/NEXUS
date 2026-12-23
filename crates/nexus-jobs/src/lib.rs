//! NEXUS Layer 1 module `jobs` — bounded priority scheduler and adaptive resource policy.

pub mod policy;
pub mod scheduler;

pub use policy::{
    MIN_DISK_FREE_BYTES, MediaJobPlan, ResourceSnapshot, ThermalState, ThrottleDecision,
    evaluate_policy, plan_multimodal_batch,
};
pub use scheduler::{DiagnosticsSnapshot, JobScheduler};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "jobs";

/// Architectural DAG layer (1 = infrastructure/jobs).
pub const MODULE_LAYER: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_events::{DomainEvent, EventBus};
    use nexus_kernel::{NexusError, NexusErrorCode};
    use std::sync::Mutex;

    struct RecordingBus(Mutex<Vec<DomainEvent>>);

    impl EventBus for RecordingBus {
        fn publish(&self, event: DomainEvent) {
            if let Ok(mut g) = self.0.lock() {
                g.push(event);
            }
        }
    }

    fn healthy_snapshot() -> ResourceSnapshot {
        ResourceSnapshot {
            on_ac_power: true,
            battery_pct: 100,
            thermal: ThermalState::Nominal,
            ram_free_pct: 60,
            metered_network: false,
            offline: false,
            disk_free_bytes: 20 * MIN_DISK_FREE_BYTES,
            cache_used_bytes: 100,
            cache_cap_bytes: 1000,
        }
    }

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "jobs");
        assert_eq!(MODULE_LAYER, 1);
    }

    #[test]
    fn adaptive_policy_covers_all_budget_thresholds() {
        assert_eq!(
            evaluate_policy(&healthy_snapshot(), 4),
            ThrottleDecision::Normal { max_workers: 4 }
        );

        let mut s = healthy_snapshot();
        s.disk_free_bytes = MIN_DISK_FREE_BYTES - 1;
        assert_eq!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Paused {
                reason: "disk_low",
                evict_cache: true
            }
        );

        let mut s = healthy_snapshot();
        s.thermal = ThermalState::Critical;
        assert!(matches!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Paused {
                reason: "thermal_critical",
                ..
            }
        ));

        let mut s = healthy_snapshot();
        s.ram_free_pct = 8;
        assert!(matches!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Paused {
                reason: "ram_critical",
                ..
            }
        ));

        let mut s = healthy_snapshot();
        s.on_ac_power = false;
        s.battery_pct = 15;
        assert!(matches!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Paused {
                reason: "battery_low",
                ..
            }
        ));

        let mut s = healthy_snapshot();
        s.on_ac_power = false;
        s.battery_pct = 40;
        assert!(matches!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Throttled {
                max_workers: 2,
                reason: "battery_saving",
                ..
            }
        ));

        let mut s = healthy_snapshot();
        s.ram_free_pct = 15;
        assert!(matches!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Throttled {
                max_workers: 2,
                reason: "ram_pressure",
                ..
            }
        ));

        let mut s = healthy_snapshot();
        s.cache_used_bytes = 900;
        assert!(matches!(
            evaluate_policy(&s, 4),
            ThrottleDecision::Throttled {
                max_workers: 4,
                reason: "cache_cap_pressure",
                evict_cache: true
            }
        ));
    }

    #[test]
    fn scheduler_enforces_backpressure_priority_pause_cancel_and_events() {
        let bus = RecordingBus(Mutex::new(Vec::new()));
        let mut sched = JobScheduler::new(2);

        let _t_low = sched
            .submit("j-low", "index", 1, Some(10), Some(&bus))
            .unwrap();
        let t_high = sched
            .submit("j-high", "search", 10, Some(5), Some(&bus))
            .unwrap();
        // Queue full -> ResourceLimit backpressure
        let err = sched
            .submit("j-overflow", "ocr", 5, None, Some(&bus))
            .unwrap_err();
        assert_eq!(err.code, NexusErrorCode::ResourceLimit);

        // Paused policy blocks dispatch
        let paused = ThrottleDecision::Paused {
            reason: "disk_low",
            evict_cache: true,
        };
        sched.apply_policy(&paused, Some(&bus));
        assert!(sched.next_runnable(&paused, Some(&bus)).is_none());

        // Throttled (1 worker) dispatches highest priority first
        let thr = ThrottleDecision::Throttled {
            max_workers: 1,
            reason: "battery_saving",
            evict_cache: false,
        };
        sched.apply_policy(&thr, Some(&bus));
        let (id, tok) = sched.next_runnable(&thr, Some(&bus)).unwrap();
        assert_eq!(id, "j-high");
        assert!(sched.next_runnable(&thr, Some(&bus)).is_none());

        sched
            .update_progress("j-high", 3, Some(5), Some(&bus))
            .unwrap();
        sched.cancel("j-high", Some(&bus)).unwrap();
        assert!(t_high.is_cancelled());
        assert!(tok.is_cancelled());

        // Low priority job pauses, resumes, runs, and completes
        sched.pause("j-low", Some(&bus)).unwrap();
        sched.resume("j-low", Some(&bus)).unwrap();
        let (id2, _) = sched.next_runnable(&thr, Some(&bus)).unwrap();
        assert_eq!(id2, "j-low");
        sched.complete("j-low", Some(&bus)).unwrap();

        // Fail path check
        sched
            .submit("j-fail", "media", 0, None, Some(&bus))
            .unwrap();
        sched
            .fail(
                "j-fail",
                NexusError::new(NexusErrorCode::CorruptData, "bad header", false),
                Some(&bus),
            )
            .unwrap();

        let diag = sched.diagnostics();
        assert_eq!(diag.completed, 1);
        assert_eq!(diag.cancelled, 1);
        assert_eq!(diag.failed, 1);
        assert_eq!(diag.queued, 0);
        assert_eq!(diag.running, 0);
        assert_eq!(
            diag.active_throttle_reason.as_deref(),
            Some("battery_saving")
        );
        assert!(!bus.0.lock().unwrap().is_empty());
    }
}
