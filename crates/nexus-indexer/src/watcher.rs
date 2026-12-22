//! Bounded, live OS filesystem watcher feeding `index_storage_root` (`P3.1-follow-up`).

use crate::{IndexOptions, IndexReport, index_storage_root};
use nexus_events::EventBus;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_storage::NexusStore;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TrySendError};
use std::time::{Duration, Instant};

/// Bounded event queue capacity preventing unbounded memory growth during bulk copies.
pub const DEFAULT_WATCH_QUEUE_CAP: usize = 1_024;

/// Live OS watcher monitoring a single storage root without modifying user files.
pub struct RootWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<PathBuf>,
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
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                for p in event.paths {
                    // Drop excess bursts safely (reconcile_pending triggers full incremental scan).
                    if let Err(TrySendError::Full(_)) = tx.try_send(p) {
                        break;
                    }
                }
            }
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
            root_path,
        })
    }

    /// Root path currently being watched.
    pub fn root_path(&self) -> &Path {
        &self.root_path
    }

    /// Wait up to `timeout` for at least one filesystem change, coalescing bursts for `debounce`.
    pub fn wait_for_changes(&self, timeout: Duration, debounce: Duration) -> Vec<PathBuf> {
        let first = match self.rx.recv_timeout(timeout) {
            Ok(p) => p,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return Vec::new(),
        };
        let mut seen = HashSet::new();
        seen.insert(first);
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
        seen.into_iter().collect()
    }

    /// Wait for a debounced change burst and run an incremental [`index_storage_root`] pass.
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
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "watcher cancelled",
                false,
            ));
        }
        let changed = self.wait_for_changes(timeout, debounce);
        if changed.is_empty() {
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
        Ok(Some(report))
    }
}
