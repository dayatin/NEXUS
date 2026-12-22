//! Bounded, live OS filesystem watcher feeding `index_storage_root` (`S3-P3.2-01`, `BUG-010`).

use crate::{IndexOptions, IndexReport, index_storage_root};
use nexus_events::EventBus;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_storage::NexusStore;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Bounded event queue capacity preventing unbounded memory growth during bulk copies.
pub const DEFAULT_WATCH_QUEUE_CAP: usize = 1_024;

/// Coalesced filesystem change batch plus overflow/error health diagnostics (`BUG-010`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WatchBatch {
    /// Deduplicated filesystem paths reported during the coalescing window.
    pub paths: Vec<PathBuf>,
    /// True when the bounded queue filled or the OS backend requested a full rescan.
    pub overflowed: bool,
    /// Number of `notify::Error` notifications observed since the previous batch.
    pub error_count: usize,
    /// Most recent watcher error diagnostic string (never panics or swallows silently).
    pub last_error: Option<String>,
}

impl WatchBatch {
    /// True when a full incremental reconciliation is required even if `paths` is empty.
    pub fn needs_full_rescan(&self) -> bool {
        self.overflowed || self.error_count > 0
    }

    /// True when no paths, overflows, or errors occurred.
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty() && !self.needs_full_rescan()
    }
}

/// Shared lock-minimal health state updated by the `notify` background callback.
#[derive(Default)]
pub struct WatchHealth {
    overflowed: AtomicBool,
    error_count: AtomicU64,
    last_error: Mutex<Option<String>>,
}

impl WatchHealth {
    /// Record queue overflow or OS rescan flag.
    pub fn mark_overflow(&self) {
        self.overflowed.store(true, Ordering::Release);
    }

    /// Record a `notify` error diagnostic without swallowing it.
    pub fn record_error(&self, message: String) {
        self.error_count.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut guard) = self.last_error.lock() {
            *guard = Some(message);
        }
    }

    /// Atomically drain accumulated overflow/error counters.
    pub fn drain(&self) -> (bool, usize, Option<String>) {
        let overflowed = self.overflowed.swap(false, Ordering::AcqRel);
        let error_count = self.error_count.swap(0, Ordering::AcqRel) as usize;
        let last_error = self.last_error.lock().ok().and_then(|mut g| g.take());
        (overflowed, error_count, last_error)
    }

    /// Peek whether an overflow or error has already been recorded.
    pub fn needs_rescan(&self) -> bool {
        self.overflowed.load(Ordering::Acquire) || self.error_count.load(Ordering::Acquire) > 0
    }
}

/// Route a single `notify` callback result into the bounded channel + shared [`WatchHealth`].
///
/// Exposed publicly for deterministic overflow/error fault-injection tests.
pub fn process_notify_result(
    res: notify::Result<Event>,
    tx: &SyncSender<PathBuf>,
    health: &WatchHealth,
) {
    match res {
        Ok(event) => {
            if event.need_rescan() {
                health.mark_overflow();
            }
            for p in event.paths {
                match tx.try_send(p) {
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => {
                        health.mark_overflow();
                        break;
                    }
                    Err(TrySendError::Disconnected(_)) => break,
                }
            }
        }
        Err(err) => {
            health.record_error(err.to_string());
        }
    }
}

/// Live OS watcher monitoring a single storage root without modifying user files.
pub struct RootWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<PathBuf>,
    health: Arc<WatchHealth>,
    root_path: PathBuf,
}

impl RootWatcher {
    /// Start watching `root_path` recursively with a bounded event channel.
    pub fn start(root_path: impl AsRef<Path>, queue_cap: usize) -> NexusResult<Self> {
        let root_path = root_path.as_ref().to_path_buf();
        if !root_path.is_dir() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!(
                    "watch root directory does not exist: {}",
                    root_path.display()
                ),
                false,
            ));
        }

        let (tx, rx) = mpsc::sync_channel::<PathBuf>(queue_cap.max(1));
        let health = Arc::new(WatchHealth::default());
        let cb_health = Arc::clone(&health);
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            process_notify_result(res, &tx, &cb_health);
        })
        .map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot initialize OS file watcher: {e}"),
                false,
            )
        })?;

        watcher
            .watch(&root_path, RecursiveMode::Recursive)
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::PermissionDenied,
                    format!("cannot watch root '{}': {e}", root_path.display()),
                    false,
                )
            })?;

        Ok(Self {
            _watcher: watcher,
            rx,
            health,
            root_path,
        })
    }

    /// Root path currently being watched.
    pub fn root_path(&self) -> &Path {
        &self.root_path
    }

    /// Atomically drain pending overflow/error flags recorded by the OS watcher.
    pub fn drain_health(&self) -> (bool, usize, Option<String>) {
        self.health.drain()
    }

    /// Wait up to `timeout` for a change, overflow, or error, coalescing bursts for `debounce`.
    pub fn wait_for_batch(&self, timeout: Duration, debounce: Duration) -> WatchBatch {
        if self.health.needs_rescan() {
            let mut seen = HashSet::new();
            while let Ok(p) = self.rx.try_recv() {
                seen.insert(p);
            }
            let (overflowed, error_count, last_error) = self.health.drain();
            return WatchBatch {
                paths: seen.into_iter().collect(),
                overflowed,
                error_count,
                last_error,
            };
        }

        let first = self.rx.recv_timeout(timeout).ok();
        let mut seen = HashSet::new();
        if let Some(p) = first {
            seen.insert(p);
            let deadline = Instant::now() + debounce;
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    break;
                }
                match self.rx.recv_timeout(remaining) {
                    Ok(p) => {
                        seen.insert(p);
                    }
                    Err(_) => break,
                }
            }
        }
        let (overflowed, error_count, last_error) = self.health.drain();
        WatchBatch {
            paths: seen.into_iter().collect(),
            overflowed,
            error_count,
            last_error,
        }
    }

    /// Wait up to `timeout` for at least one filesystem change, coalescing bursts for `debounce`.
    pub fn wait_for_changes(&self, timeout: Duration, debounce: Duration) -> Vec<PathBuf> {
        self.wait_for_batch(timeout, debounce).paths
    }

    /// Wait for a debounced batch (or overflow/error flag) and run an incremental reconciliation.
    #[allow(clippy::too_many_arguments)]
    pub fn reconcile_batch(
        &self,
        store: &mut NexusStore,
        root_id: &RootId,
        label: &str,
        options: &IndexOptions,
        cancel: &CancelToken,
        timeout: Duration,
        debounce: Duration,
        now_ms: i64,
        bus: Option<&dyn EventBus>,
    ) -> NexusResult<Option<(WatchBatch, IndexReport)>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "watcher cancelled",
                false,
            ));
        }
        let batch = self.wait_for_batch(timeout, debounce);
        if batch.is_empty() {
            return Ok(None);
        }
        let report = index_storage_root(
            store,
            root_id,
            label,
            &self.root_path,
            options,
            cancel,
            now_ms,
            bus,
        )?;
        Ok(Some((batch, report)))
    }

    /// Wait for a debounced change burst (or overflow/error) and run an incremental index pass.
    #[allow(clippy::too_many_arguments)]
    pub fn reconcile_next_change(
        &self,
        store: &mut NexusStore,
        root_id: &RootId,
        label: &str,
        options: &IndexOptions,
        cancel: &CancelToken,
        timeout: Duration,
        debounce: Duration,
        now_ms: i64,
        bus: Option<&dyn EventBus>,
    ) -> NexusResult<Option<IndexReport>> {
        Ok(self
            .reconcile_batch(
                store, root_id, label, options, cancel, timeout, debounce, now_ms, bus,
            )?
            .map(|(_, report)| report))
    }
}
