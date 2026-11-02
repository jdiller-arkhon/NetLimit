//! Real-time watching: debounced notify events feed the readiness tracker;
//! a tick loop emits paths once they are stable and unlocked.

use crate::readiness::Tracker;
use crossbeam_channel::{select, tick, unbounded, Receiver, Sender};
use notify::{EventKind, RecursiveMode};
use notify_debouncer_full::{new_debouncer, DebounceEventResult};
use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

pub struct WatchHandle {
    stop: Sender<()>,
    thread: Option<thread::JoinHandle<()>>,
}

impl WatchHandle {
    pub fn stop(mut self) {
        let _ = self.stop.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Watch `folders` (path, recursive). Ready file paths are sent on `ready`.
pub fn watch(
    folders: Vec<(PathBuf, bool)>,
    stable_for: Duration,
    max_backoff: Duration,
    ready: Sender<Vec<PathBuf>>,
) -> notify::Result<WatchHandle> {
    let (ev_tx, ev_rx) = unbounded::<PathBuf>();
    let (stop_tx, stop_rx) = unbounded::<()>();
    let mut debouncer = new_debouncer(Duration::from_millis(1500), None, move |res: DebounceEventResult| {
        if let Ok(events) = res {
            for ev in events {
                if matches!(ev.kind, EventKind::Create(_) | EventKind::Modify(_)) {
                    for p in &ev.paths {
                        let _ = ev_tx.send(p.clone());
                    }
                }
            }
        }
    })?;
    for (p, rec) in &folders {
        debouncer.watch(p, if *rec { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive })?;
    }
    let thread = thread::Builder::new()
        .name("librarian-watch".into())
        .spawn(move || run(debouncer, ev_rx, stop_rx, Tracker::new(stable_for, max_backoff), ready))
        .expect("spawn watcher");
    Ok(WatchHandle { stop: stop_tx, thread: Some(thread) })
}

fn run<D>(_debouncer: D, events: Receiver<PathBuf>, stop: Receiver<()>, mut tracker: Tracker, ready: Sender<Vec<PathBuf>>) {
    let ticker = tick(Duration::from_secs(1));
    loop {
        select! {
            recv(stop) -> _ => return,
            recv(events) -> p => match p {
                Ok(p) => tracker.observe(p, Instant::now()),
                Err(_) => return,
            },
            recv(ticker) -> _ => {
                let r = tracker.poll(Instant::now());
                if !r.is_empty() && ready.send(r).is_err() {
                    return;
                }
            }
        }
    }
}
