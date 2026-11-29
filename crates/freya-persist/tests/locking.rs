#![cfg(all(feature = "fs", feature = "json"))]

use std::{
    fs,
    io,
    sync::mpsc,
    thread,
    time::Duration,
};

use freya_persist::prelude::*;

#[test]
fn migration_rechecks_data_after_waiting_for_the_lock() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    fs::write(&path, br#"{"step":3}"#).unwrap();
    let transport = PersistLocal::new(&path);
    let (started, ready) = mpsc::channel();
    let (checked, migrated) = mpsc::channel();

    let worker = transport
        .transaction(|locked| {
            let transport = transport.clone();
            let worker = thread::spawn(move || {
                started.send(()).unwrap();
                Persist::new(transport, PersistJson)
                    .load_migrated::<u32, io::Error>(|raw| {
                        checked.send(()).unwrap();
                        assert_eq!(raw, serde_json::Value::from(3));
                        Ok(Migration::Unchanged(raw))
                    })
                    .unwrap()
            });
            ready.recv_timeout(Duration::from_secs(3)).unwrap();
            assert!(matches!(
                migrated.recv_timeout(Duration::from_millis(50)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ));
            locked.save(b" 3\n").unwrap();
            worker
        })
        .unwrap();

    migrated.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(worker.join().unwrap(), Some(3));
    assert_eq!(fs::read(path).unwrap(), b" 3\n");
}
