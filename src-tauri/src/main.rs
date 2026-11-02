#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Librarian app shell: tray icon, Tauri commands, and the folder watcher.
//! Runs unelevated. All file logic lives in `librarian-core`.

use librarian_core::{
    db::{BatchSummary, Db, JournalEntry, UndoScope},
    engine::{default_rules, Engine},
    executor::ApplyReport,
    model::{Rule, Settings, WatchedFolder},
    planner::Plan,
    undo::UndoReport,
    watcher::{self, WatchHandle},
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State, WindowEvent,
};

struct AppState {
    engine: Arc<Mutex<Engine>>,
    watch: Mutex<Option<WatchHandle>>,
}

type CmdResult<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

macro_rules! with_engine {
    ($state:expr, |$e:ident| $body:expr) => {{
        let $e = $state.engine.lock().map_err(err)?;
        $body.map_err(err)
    }};
}

// ---------- commands ----------

#[tauri::command]
fn get_settings(state: State<AppState>) -> CmdResult<Settings> {
    with_engine!(state, |e| e.settings())
}

#[tauri::command]
fn save_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> CmdResult<()> {
    with_engine!(state, |e| e.db.save_settings(&settings))?;
    restart_watcher(&app, &state)
}

#[tauri::command]
fn set_paused(app: AppHandle, state: State<AppState>, paused: bool) -> CmdResult<()> {
    let mut s = with_engine!(state, |e| e.settings())?;
    s.paused = paused;
    with_engine!(state, |e| e.db.save_settings(&s))?;
    let _ = app.emit("librarian://status", ());
    Ok(())
}

#[tauri::command]
fn list_folders(state: State<AppState>) -> CmdResult<Vec<WatchedFolder>> {
    with_engine!(state, |e| e.db.folders())
}

#[tauri::command]
fn add_folder(app: AppHandle, state: State<AppState>, path: PathBuf, recursive: bool) -> CmdResult<i64> {
    if !path.is_dir() {
        return Err(format!("not a folder: {}", path.display()));
    }
    let id = with_engine!(state, |e| e.db.add_folder(&path, recursive))?;
    restart_watcher(&app, &state)?;
    Ok(id)
}

#[tauri::command]
fn set_folder_enabled(app: AppHandle, state: State<AppState>, id: i64, enabled: bool) -> CmdResult<()> {
    with_engine!(state, |e| e.db.set_folder_enabled(id, enabled))?;
    restart_watcher(&app, &state)
}

#[tauri::command]
fn remove_folder(app: AppHandle, state: State<AppState>, id: i64) -> CmdResult<()> {
    with_engine!(state, |e| e.db.remove_folder(id))?;
    restart_watcher(&app, &state)
}

#[tauri::command]
fn list_rules(state: State<AppState>) -> CmdResult<Vec<Rule>> {
    with_engine!(state, |e| e.db.rules())
}

#[tauri::command]
fn save_rule(state: State<AppState>, rule: Rule) -> CmdResult<i64> {
    with_engine!(state, |e| e.save_rule(rule))
}

#[tauri::command]
fn delete_rule(state: State<AppState>, id: i64) -> CmdResult<()> {
    with_engine!(state, |e| e.db.delete_rule(id))
}

#[tauri::command]
fn set_rule_dry_run(state: State<AppState>, id: i64, dry_run: bool) -> CmdResult<()> {
    with_engine!(state, |e| e.db.set_rule_dry_run(id, dry_run))
}

/// Preview everything enabled folders would do. Touches nothing.
#[tauri::command]
async fn preview(state: State<'_, AppState>) -> CmdResult<Plan> {
    let engine = state.engine.clone();
    tauri::async_runtime::spawn_blocking(move || engine.lock().map_err(err)?.preview().map_err(err))
        .await
        .map_err(err)?
}

/// Re-plan server-side and execute live (non-dry-run) actions. The UI never
/// sends paths to move, so the plan can't be tampered with.
#[tauri::command]
async fn run_now(app: AppHandle, state: State<'_, AppState>) -> CmdResult<ApplyReport> {
    let engine = state.engine.clone();
    let rep = tauri::async_runtime::spawn_blocking(move || engine.lock().map_err(err)?.run().map_err(err))
        .await
        .map_err(err)??;
    let _ = app.emit("librarian://applied", &rep);
    Ok(rep)
}

#[tauri::command]
fn journal(state: State<AppState>, limit: u32, batch: Option<String>) -> CmdResult<Vec<JournalEntry>> {
    with_engine!(state, |e| e.db.journal(limit, batch.as_deref()))
}

#[tauri::command]
fn batches(state: State<AppState>, limit: u32) -> CmdResult<Vec<BatchSummary>> {
    with_engine!(state, |e| e.db.batches(limit))
}

#[tauri::command]
async fn undo(app: AppHandle, state: State<'_, AppState>, scope: UndoScope) -> CmdResult<UndoReport> {
    let engine = state.engine.clone();
    let rep = tauri::async_runtime::spawn_blocking(move || engine.lock().map_err(err)?.undo(&scope).map_err(err))
        .await
        .map_err(err)??;
    let _ = app.emit("librarian://applied", ());
    Ok(rep)
}

#[derive(Serialize)]
struct Dashboard {
    organized_today: u64,
    paused: bool,
    watched_folders: usize,
    rules_in_dry_run: usize,
}

#[tauri::command]
fn dashboard(state: State<AppState>) -> CmdResult<Dashboard> {
    let e = state.engine.lock().map_err(err)?;
    let midnight = chrono::Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|d| d.and_local_timezone(chrono::Local).single())
        .map(|d| d.with_timezone(&chrono::Utc))
        .unwrap_or_else(chrono::Utc::now);
    Ok(Dashboard {
        organized_today: e.db.files_organized_since(midnight).map_err(err)?,
        paused: e.settings().map_err(err)?.paused,
        watched_folders: e.db.folders().map_err(err)?.iter().filter(|f| f.enabled).count(),
        rules_in_dry_run: e.db.rules().map_err(err)?.iter().filter(|r| r.enabled && r.dry_run).count(),
    })
}

// ---------- watcher ----------

fn restart_watcher(app: &AppHandle, state: &AppState) -> CmdResult<()> {
    if let Some(h) = state.watch.lock().map_err(err)?.take() {
        h.stop();
    }
    let (folders, settings) = {
        let e = state.engine.lock().map_err(err)?;
        (e.db.folders().map_err(err)?, e.settings().map_err(err)?)
    };
    let dirs: Vec<_> = folders.into_iter().filter(|f| f.enabled && f.path.is_dir()).map(|f| (f.path, f.recursive)).collect();
    if dirs.is_empty() {
        return Ok(());
    }
    let (tx, rx) = crossbeam_channel::unbounded::<Vec<PathBuf>>();
    let handle = watcher::watch(
        dirs,
        Duration::from_secs(settings.stable_secs),
        Duration::from_secs(settings.max_backoff_secs),
        tx,
    )
    .map_err(err)?;
    *state.watch.lock().map_err(err)? = Some(handle);

    let engine = state.engine.clone();
    let app = app.clone();
    std::thread::Builder::new()
        .name("librarian-apply".into())
        .spawn(move || {
            // Ends when the watcher drops its sender.
            for paths in rx {
                let result = (|| -> librarian_core::Result<ApplyReport> {
                    let e = engine.lock().expect("engine lock");
                    let cands = e.candidates_for(&paths)?;
                    let plan = e.plan_for(&cands)?;
                    e.apply(&plan)
                })();
                match result {
                    Ok(rep) if rep.moved > 0 || !rep.failed.is_empty() => {
                        let _ = app.emit("librarian://applied", &rep);
                    }
                    Ok(_) => {}
                    Err(e) => tracing::warn!("watch apply failed: {e}"),
                }
            }
        })
        .map_err(err)?;
    Ok(())
}

// ---------- first run ----------

fn seed_defaults(engine: &Engine) -> librarian_core::Result<()> {
    if engine.db.folders()?.is_empty() {
        if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from) {
            // Downloads is on by default; Desktop and Documents are opt-in.
            for (name, enabled) in [("Downloads", true), ("Desktop", false), ("Documents", false)] {
                let p = home.join(name);
                if p.is_dir() {
                    let id = engine.db.add_folder(&p, false)?;
                    engine.db.set_folder_enabled(id, enabled)?;
                }
            }
        }
    }
    if engine.db.rules()?.is_empty() {
        for r in default_rules() {
            engine.save_rule(r)?;
        }
    }
    Ok(())
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn main() {
    tracing_subscriber::fmt::init();
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let engine = Engine::new(Db::open(&dir.join("librarian.db"))?)?;
            seed_defaults(&engine)?;
            app.manage(AppState { engine: Arc::new(Mutex::new(engine)), watch: Mutex::new(None) });

            let open = MenuItem::with_id(app, "open", "Open Librarian", true, None::<&str>)?;
            let pause = MenuItem::with_id(app, "pause", "Pause / Resume", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &pause, &quit])?;
            let mut tray = TrayIconBuilder::with_id("main").tooltip("Librarian").menu(&menu).on_menu_event(
                |app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "pause" => {
                        let state = app.state::<AppState>();
                        let paused = state.engine.lock().ok().and_then(|e| e.settings().ok()).map(|s| s.paused).unwrap_or(false);
                        let _ = set_paused(app.clone(), state, !paused);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                },
            );
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            let handle = app.handle().clone();
            restart_watcher(&handle, &app.state::<AppState>()).map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps Librarian running in the tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings, save_settings, set_paused, list_folders, add_folder, set_folder_enabled, remove_folder,
            list_rules, save_rule, delete_rule, set_rule_dry_run, preview, run_now, journal, batches, undo, dashboard
        ])
        .run(tauri::generate_context!())
        .expect("error while running Librarian");
}
