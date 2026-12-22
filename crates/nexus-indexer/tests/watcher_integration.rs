//! Integration & fault-injection tests for `nexus-indexer` live OS file watcher (`S3-P3.2-01`, `BUG-010`).

use nexus_indexer::{
    DEFAULT_WATCH_QUEUE_CAP, IndexOptions, RootWatcher, WatchHealth, process_notify_result,
};
use nexus_kernel::{CancelToken, RootId};
use nexus_storage::NexusStore;
use notify::event::{CreateKind, EventAttributes};
use notify::{Event, EventKind};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[test]
fn live_watcher_detects_create_rename_and_delete_reconciliation() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("nexus_watch_{nanos}"));
    fs::create_dir_all(&root).expect("mkdir");

    let watcher = RootWatcher::start(&root, DEFAULT_WATCH_QUEUE_CAP).expect("start watcher");
    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let root_id = RootId("root-watch".into());
    let opts = IndexOptions::default();
    let cancel = CancelToken::new();

    // 1. Live create
    let orig = root.join("live_note.md");
    fs::write(&orig, b"# Live watcher test\n").expect("write");

    let (batch1, report1) = watcher
        .reconcile_batch(
            &mut store,
            &root_id,
            "WatchRoot",
            &opts,
            &cancel,
            Duration::from_secs(5),
            Duration::from_millis(100),
            2_000,
            None,
        )
        .expect("reconcile ok")
        .expect("expected live create event");
    assert!(!batch1.is_empty());
    assert_eq!(report1.indexed, 1);
    assert_eq!(
        store.list_active_files_for_root(&root_id).expect("active")[0].1,
        "live_note.md"
    );

    // 2. Live rename
    let renamed = root.join("renamed_note.md");
    fs::rename(&orig, &renamed).expect("rename");
    let (_, report2) = watcher
        .reconcile_batch(
            &mut store,
            &root_id,
            "WatchRoot",
            &opts,
            &cancel,
            Duration::from_secs(5),
            Duration::from_millis(100),
            3_000,
            None,
        )
        .expect("reconcile rename")
        .expect("expected live rename event");
    assert_eq!(report2.indexed, 1);
    assert_eq!(report2.removed, 1);
    let active_after_rename = store.list_active_files_for_root(&root_id).expect("active");
    assert_eq!(active_after_rename.len(), 1);
    assert_eq!(active_after_rename[0].1, "renamed_note.md");

    // 3. Live delete
    fs::remove_file(&renamed).expect("remove");
    let (_, report3) = watcher
        .reconcile_batch(
            &mut store,
            &root_id,
            "WatchRoot",
            &opts,
            &cancel,
            Duration::from_secs(5),
            Duration::from_millis(100),
            4_000,
            None,
        )
        .expect("reconcile delete")
        .expect("expected live delete event");
    assert_eq!(report3.removed, 1);
    assert!(
        store
            .list_active_files_for_root(&root_id)
            .expect("active")
            .is_empty()
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn process_notify_result_propagates_errors_overflow_and_rescan_flag() {
    let (tx, rx) = mpsc::sync_channel::<PathBuf>(1);
    let health = WatchHealth::default();

    // First path fills the queue of cap=1.
    let ev1 = Event::new(EventKind::Create(CreateKind::File)).add_path(PathBuf::from("a.txt"));
    process_notify_result(Ok(ev1), &tx, &health);
    assert!(!health.needs_rescan());

    // Second path overflows → MUST set overflow flag (never drop silently!).
    let ev2 = Event::new(EventKind::Create(CreateKind::File)).add_path(PathBuf::from("b.txt"));
    process_notify_result(Ok(ev2), &tx, &health);
    assert!(health.needs_rescan());

    // Drain and clear queue.
    let (overflow, errs, last_err) = health.drain();
    assert!(overflow);
    assert_eq!(errs, 0);
    assert!(last_err.is_none());
    assert!(rx.try_recv().is_ok());

    // notify::Error MUST increment error count and retain diagnostic message.
    process_notify_result(
        Err(notify::Error::generic("watch limit reached")),
        &tx,
        &health,
    );
    assert!(health.needs_rescan());
    let (overflow2, errs2, last_err2) = health.drain();
    assert!(!overflow2);
    assert_eq!(errs2, 1);
    assert!(
        last_err2
            .as_deref()
            .unwrap_or("")
            .contains("watch limit reached"),
        "got {last_err2:?}"
    );

    // Event with RESCAN flag MUST set overflowed even with zero paths.
    let mut rescan_attrs = EventAttributes::new();
    rescan_attrs.set_flag(notify::event::Flag::Rescan);
    let rescan_ev = Event {
        kind: EventKind::Other,
        paths: Vec::new(),
        attrs: rescan_attrs,
    };
    process_notify_result(Ok(rescan_ev), &tx, &health);
    let (overflow3, _, _) = health.drain();
    assert!(overflow3);
}
