//! Adaptive CPU/RAM/thermal/battery/network/cache policy engine (`BENCHMARK_BUDGETS.md`).

/// Coarse OS thermal state reported by platform adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThermalState {
    /// Normal operating temperature.
    Nominal,
    /// Slightly warm.
    Fair,
    /// Elevated; reduce concurrency.
    Elevated,
    /// Serious; pause heavy background work.
    Serious,
    /// Critical; pause all background work immediately.
    Critical,
}

/// Point-in-time system resource signals passed into [`evaluate_policy`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResourceSnapshot {
    /// Whether connected to external AC power.
    pub on_ac_power: bool,
    /// Battery charge percentage in `[0, 100]` (when on battery).
    pub battery_pct: u8,
    /// Current thermal state.
    pub thermal: ThermalState,
    /// Free system RAM percentage in `[0, 100]`.
    pub ram_free_pct: u8,
    /// True when active network is metered.
    pub metered_network: bool,
    /// True when device has no network connectivity.
    pub offline: bool,
    /// Free bytes available on data/index volume.
    pub disk_free_bytes: u64,
    /// Current regenerable cache footprint in bytes.
    pub cache_used_bytes: u64,
    /// Configured cache cap in bytes.
    pub cache_cap_bytes: u64,
}

/// Adaptive scheduling decision computed from a [`ResourceSnapshot`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThrottleDecision {
    /// Run up to the configured baseline worker count.
    Normal {
        /// Maximum concurrent background workers.
        max_workers: usize,
    },
    /// Run with reduced concurrency and an explicit user-visible reason.
    Throttled {
        /// Reduced concurrent worker cap (always `>= 1`).
        max_workers: usize,
        /// Human-readable reason for Activity view.
        reason: &'static str,
        /// True when regenerable cache should be evicted toward cap.
        evict_cache: bool,
    },
    /// Pause background indexing/media/AI jobs until conditions recover.
    Paused {
        /// Human-readable reason for Activity view.
        reason: &'static str,
        /// True when regenerable cache should be evicted immediately.
        evict_cache: bool,
    },
}

/// One GiB minimum free-space guard protecting canonical SQLite (`EC-07`).
pub const MIN_DISK_FREE_BYTES: u64 = 1024 * 1024 * 1024;

/// Evaluate the adaptive resource policy deterministically against `snapshot`.
pub fn evaluate_policy(snapshot: &ResourceSnapshot, base_workers: usize) -> ThrottleDecision {
    let base = base_workers.max(1);
    let cache_pressure = snapshot.cache_cap_bytes > 0
        && snapshot.cache_used_bytes.saturating_mul(100)
            > snapshot.cache_cap_bytes.saturating_mul(85);

    if snapshot.disk_free_bytes < MIN_DISK_FREE_BYTES {
        return ThrottleDecision::Paused {
            reason: "disk_low",
            evict_cache: true,
        };
    }
    if matches!(
        snapshot.thermal,
        ThermalState::Serious | ThermalState::Critical
    ) {
        return ThrottleDecision::Paused {
            reason: "thermal_critical",
            evict_cache: cache_pressure,
        };
    }
    if snapshot.ram_free_pct < 10 {
        return ThrottleDecision::Paused {
            reason: "ram_critical",
            evict_cache: cache_pressure,
        };
    }
    if !snapshot.on_ac_power && snapshot.battery_pct < 20 {
        return ThrottleDecision::Paused {
            reason: "battery_low",
            evict_cache: cache_pressure,
        };
    }

    let half = (base / 2).max(1);
    if snapshot.ram_free_pct < 20 {
        return ThrottleDecision::Throttled {
            max_workers: half,
            reason: "ram_pressure",
            evict_cache: cache_pressure,
        };
    }
    if matches!(snapshot.thermal, ThermalState::Elevated) {
        return ThrottleDecision::Throttled {
            max_workers: half,
            reason: "thermal_elevated",
            evict_cache: cache_pressure,
        };
    }
    if !snapshot.on_ac_power && snapshot.battery_pct < 50 {
        return ThrottleDecision::Throttled {
            max_workers: half,
            reason: "battery_saving",
            evict_cache: cache_pressure,
        };
    }
    if cache_pressure {
        return ThrottleDecision::Throttled {
            max_workers: base,
            reason: "cache_cap_pressure",
            evict_cache: true,
        };
    }

    ThrottleDecision::Normal { max_workers: base }
}

/// Resource-bounded execution plan for a multimodal indexing batch (`Subphase 6.2.2`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaJobPlan {
    /// Whether jobs may execute immediately.
    pub allowed: bool,
    /// Maximum concurrent workers allowed (`0` when paused).
    pub max_workers: usize,
    /// Maximum items permitted in this batch tick.
    pub batch_limit: usize,
    /// Optional human-readable throttle/pause reason.
    pub reason: Option<&'static str>,
}

/// Plan a background visual/audio indexing batch strictly under [`evaluate_policy`].
pub fn plan_multimodal_batch(
    snapshot: &ResourceSnapshot,
    base_workers: usize,
    queued_items: usize,
) -> MediaJobPlan {
    match evaluate_policy(snapshot, base_workers) {
        ThrottleDecision::Normal { max_workers } => MediaJobPlan {
            allowed: true,
            max_workers,
            batch_limit: queued_items.min(max_workers.saturating_mul(8)),
            reason: None,
        },
        ThrottleDecision::Throttled {
            max_workers,
            reason,
            ..
        } => MediaJobPlan {
            allowed: true,
            max_workers,
            batch_limit: queued_items.min(max_workers.saturating_mul(2)),
            reason: Some(reason),
        },
        ThrottleDecision::Paused { reason, .. } => MediaJobPlan {
            allowed: false,
            max_workers: 0,
            batch_limit: 0,
            reason: Some(reason),
        },
    }
}
