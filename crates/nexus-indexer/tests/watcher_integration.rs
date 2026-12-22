//! Integration test for `nexus-indexer` live OS file watcher (`notify 9.0.1`).

use nexus_indexer::{DEFAULT_WATCH_QUEUE_CAP, IndexOptions, RootWatcher};
use nexus_kernel::{CancelToken, RootId};
use nexus_storage::NexusStore;
use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[test]
fn live_watcher_detects_new_file_and_indexes_incrementally() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("nexus_watch_{nanos}"));
    fs::create_dir_all(&root).expect("mkdir");

    let watcher = RootWatcher::start(&root, DEFAULT_WATCH_QUEUE_CAP).expect("start watcher");
    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let root_id = RootId("root-watch".into());

    // Write a new file after watcher starts.
    fs::write(root.join("live_note.md"), b"# Live watcher test\n").expect("write");

    let report = watcher
        .reconcile_next_change(
            &mut store,
            &root_id,
            "WatchRoot",
            &IndexOptions::default(),
            &CancelToken::new(),
            Duration::from_secs(5),
            Duration::from_millis(100),
            2_000,
            None,
        )
        .expect("reconcile ok")
        .expect("expected live filesystem event");

    assert_eq!(report.indexed, 1);
    let active = store.list_active_files_for_root(&root_id).expect("active");
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].1, "live_note.md");

    let _ = fs::remove_dir_all(&root);
}
