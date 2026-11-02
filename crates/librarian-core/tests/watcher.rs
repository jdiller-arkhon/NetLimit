use librarian_core::watcher::watch;
use std::{fs, time::Duration};

#[test]
fn emits_stable_files_and_never_partials() {
    let d = tempfile::tempdir().unwrap();
    let (tx, rx) = crossbeam_channel::unbounded();
    let h = watch(vec![(d.path().to_path_buf(), false)], Duration::from_secs(1), Duration::from_secs(2), tx).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    fs::write(d.path().join("movie.mp4.crdownload"), "partial").unwrap();
    fs::write(d.path().join("done.pdf"), "ok").unwrap();
    let mut got = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        if let Ok(batch) = rx.recv_timeout(Duration::from_millis(500)) {
            got.extend(batch);
            if !got.is_empty() { break; }
        }
    }
    h.stop();
    let names: Vec<_> = got.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["done.pdf"]);
}
