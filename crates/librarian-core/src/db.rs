//! SQLite storage: settings, watched folders, rules, batches and the action
//! journal. The journal row for an action is written *before* the action
//! runs (status `pending`), so a crash mid-move leaves a record to reconcile.

use crate::{
    error::Result,
    model::{Rule, Settings, WatchedFolder},
};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const SCHEMA_VERSION: i32 = 1;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS watched_folders (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT 1,
    recursive INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS rules (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    priority INTEGER NOT NULL DEFAULT 100,
    folder_id INTEGER REFERENCES watched_folders(id) ON DELETE CASCADE,
    dry_run INTEGER NOT NULL DEFAULT 1,
    conditions TEXT NOT NULL,
    action TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS batches (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,            -- organize | undo
    created_at TEXT NOT NULL,
    note TEXT
);
CREATE TABLE IF NOT EXISTS journal (
    id INTEGER PRIMARY KEY,
    batch_id TEXT NOT NULL REFERENCES batches(id),
    rule_id INTEGER,
    op TEXT NOT NULL,              -- move
    old_path TEXT NOT NULL,
    new_path TEXT NOT NULL,
    hash TEXT NOT NULL,
    size INTEGER NOT NULL,
    status TEXT NOT NULL,          -- pending | done | failed | undone | undo_failed
    error TEXT,
    created_at TEXT NOT NULL,
    completed_at TEXT,
    undone_at TEXT,
    undo_path TEXT,
    undo_batch_id TEXT
);
CREATE INDEX IF NOT EXISTS journal_batch ON journal(batch_id);
CREATE INDEX IF NOT EXISTS journal_created ON journal(created_at);
CREATE INDEX IF NOT EXISTS journal_status ON journal(status);
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Done,
    Failed,
    Undone,
    UndoFailed,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Pending => "pending",
            Status::Done => "done",
            Status::Failed => "failed",
            Status::Undone => "undone",
            Status::UndoFailed => "undo_failed",
        }
    }
    fn parse(s: &str) -> Self {
        match s {
            "done" => Status::Done,
            "failed" => Status::Failed,
            "undone" => Status::Undone,
            "undo_failed" => Status::UndoFailed,
            _ => Status::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: i64,
    pub batch_id: String,
    pub rule_id: Option<i64>,
    pub op: String,
    pub old_path: PathBuf,
    pub new_path: PathBuf,
    pub hash: String,
    pub size: u64,
    pub status: Status,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub undone_at: Option<DateTime<Utc>>,
    pub undo_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSummary {
    pub id: String,
    pub kind: String,
    pub created_at: DateTime<Utc>,
    pub note: Option<String>,
    pub done: u64,
    pub failed: u64,
    pub undone: u64,
}

/// Which journal entries an undo applies to.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UndoScope {
    Action { id: i64 },
    Batch { id: String },
    Range { from: DateTime<Utc>, to: DateTime<Utc> },
}

fn ts(s: Option<String>) -> Option<DateTime<Utc>> {
    s.and_then(|s| DateTime::parse_from_rfc3339(&s).ok()).map(|d| d.with_timezone(&Utc))
}

/// Fixed-width UTC timestamps so lexical order == time order in SQL.
pub fn fmt_ts(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Micros, true)
}
fn now_ts() -> String {
    fmt_ts(Utc::now())
}

fn path_str(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

const JOURNAL_COLS: &str = "id, batch_id, rule_id, op, old_path, new_path, hash, size, status, error, created_at, completed_at, undone_at, undo_path";

fn journal_row(r: &Row) -> rusqlite::Result<JournalEntry> {
    Ok(JournalEntry {
        id: r.get(0)?,
        batch_id: r.get(1)?,
        rule_id: r.get(2)?,
        op: r.get(3)?,
        old_path: PathBuf::from(r.get::<_, String>(4)?),
        new_path: PathBuf::from(r.get::<_, String>(5)?),
        hash: r.get(6)?,
        size: r.get::<_, i64>(7)? as u64,
        status: Status::parse(&r.get::<_, String>(8)?),
        error: r.get(9)?,
        created_at: ts(r.get(10)?).unwrap_or_default(),
        completed_at: ts(r.get(11)?),
        undone_at: ts(r.get(12)?),
        undo_path: r.get::<_, Option<String>>(13)?.map(PathBuf::from),
    })
}

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
        conn.execute_batch(SCHEMA)?;
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(Self { conn })
    }

    // ---- settings ----
    pub fn settings(&self) -> Result<Settings> {
        let v: Option<String> =
            self.conn.query_row("SELECT value FROM settings WHERE key='settings'", [], |r| r.get(0)).optional()?;
        Ok(match v {
            Some(v) => serde_json::from_str(&v)?,
            None => Settings::default(),
        })
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES('settings', ?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [serde_json::to_string(s)?],
        )?;
        Ok(())
    }

    // ---- watched folders ----
    pub fn folders(&self) -> Result<Vec<WatchedFolder>> {
        let mut st = self.conn.prepare("SELECT id, path, enabled, recursive FROM watched_folders ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok(WatchedFolder {
                id: r.get(0)?,
                path: PathBuf::from(r.get::<_, String>(1)?),
                enabled: r.get(2)?,
                recursive: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_folder(&self, path: &Path, recursive: bool) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO watched_folders(path, enabled, recursive) VALUES(?1, 1, ?2)
             ON CONFLICT(path) DO UPDATE SET recursive=excluded.recursive",
            params![path_str(path), recursive],
        )?;
        Ok(self.conn.query_row("SELECT id FROM watched_folders WHERE path=?1", [path_str(path)], |r| r.get(0))?)
    }

    pub fn set_folder_enabled(&self, id: i64, enabled: bool) -> Result<()> {
        self.conn.execute("UPDATE watched_folders SET enabled=?2 WHERE id=?1", params![id, enabled])?;
        Ok(())
    }

    pub fn remove_folder(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM watched_folders WHERE id=?1", [id])?;
        Ok(())
    }

    // ---- rules ----
    pub fn rules(&self) -> Result<Vec<Rule>> {
        let mut st = self.conn.prepare(
            "SELECT id, name, enabled, priority, folder_id, dry_run, conditions, action FROM rules ORDER BY priority, id",
        )?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
                r.get::<_, i32>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, bool>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, name, enabled, priority, folder_id, dry_run, c, a) = row?;
            out.push(Rule {
                id,
                name,
                enabled,
                priority,
                folder_id,
                dry_run,
                conditions: serde_json::from_str(&c)?,
                action: serde_json::from_str(&a)?,
            });
        }
        Ok(out)
    }

    /// Insert (id <= 0) or update a rule; returns its id. Callers validate
    /// with `CompiledRule::compile` first.
    pub fn save_rule(&self, r: &Rule) -> Result<i64> {
        let (c, a) = (serde_json::to_string(&r.conditions)?, serde_json::to_string(&r.action)?);
        if r.id > 0 {
            self.conn.execute(
                "UPDATE rules SET name=?2, enabled=?3, priority=?4, folder_id=?5, dry_run=?6, conditions=?7, action=?8 WHERE id=?1",
                params![r.id, r.name, r.enabled, r.priority, r.folder_id, r.dry_run, c, a],
            )?;
            Ok(r.id)
        } else {
            self.conn.execute(
                "INSERT INTO rules(name, enabled, priority, folder_id, dry_run, conditions, action) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![r.name, r.enabled, r.priority, r.folder_id, r.dry_run, c, a],
            )?;
            Ok(self.conn.last_insert_rowid())
        }
    }

    pub fn delete_rule(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM rules WHERE id=?1", [id])?;
        Ok(())
    }

    pub fn set_rule_dry_run(&self, id: i64, dry_run: bool) -> Result<()> {
        self.conn.execute("UPDATE rules SET dry_run=?2 WHERE id=?1", params![id, dry_run])?;
        Ok(())
    }

    // ---- batches & journal ----
    pub fn create_batch(&self, kind: &str, note: Option<&str>) -> Result<String> {
        let id = uuid::Uuid::new_v4().to_string();
        self.conn.execute(
            "INSERT INTO batches(id, kind, created_at, note) VALUES(?1, ?2, ?3, ?4)",
            params![id, kind, now_ts(), note],
        )?;
        Ok(id)
    }

    pub fn journal_begin(&self, batch: &str, rule_id: Option<i64>, old: &Path, new: &Path, hash: &str, size: u64) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO journal(batch_id, rule_id, op, old_path, new_path, hash, size, status, created_at)
             VALUES(?1, ?2, 'move', ?3, ?4, ?5, ?6, 'pending', ?7)",
            params![batch, rule_id, path_str(old), path_str(new), hash, size as i64, now_ts()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn journal_finish(&self, id: i64, status: Status, error: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE journal SET status=?2, error=?3, completed_at=?4 WHERE id=?1",
            params![id, status.as_str(), error, now_ts()],
        )?;
        Ok(())
    }

    pub fn mark_undone(&self, id: i64, undo_path: &Path, undo_batch: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE journal SET status='undone', error=NULL, undone_at=?2, undo_path=?3, undo_batch_id=?4 WHERE id=?1",
            params![id, now_ts(), path_str(undo_path), undo_batch],
        )?;
        Ok(())
    }

    pub fn mark_undo_failed(&self, id: i64, error: &str, undo_batch: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE journal SET status='undo_failed', error=?2, undo_batch_id=?3 WHERE id=?1",
            params![id, error, undo_batch],
        )?;
        Ok(())
    }

    pub fn journal_entry(&self, id: i64) -> Result<Option<JournalEntry>> {
        Ok(self.conn.query_row(&format!("SELECT {JOURNAL_COLS} FROM journal WHERE id=?1"), [id], journal_row).optional()?)
    }

    pub fn journal(&self, limit: u32, batch: Option<&str>) -> Result<Vec<JournalEntry>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {JOURNAL_COLS} FROM journal WHERE (?1 IS NULL OR batch_id=?1) ORDER BY id DESC LIMIT ?2"
        ))?;
        let rows = st.query_map(params![batch, limit], journal_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Entries in scope that can be undone (done or previously failed undo),
    /// newest first so chained moves unwind in reverse order.
    pub fn undoable(&self, scope: &UndoScope) -> Result<Vec<JournalEntry>> {
        let base = format!("SELECT {JOURNAL_COLS} FROM journal WHERE status IN ('done','undo_failed') AND ");
        let mut out = Vec::new();
        match scope {
            UndoScope::Action { id } => {
                let mut st = self.conn.prepare(&format!("{base} id=?1"))?;
                for r in st.query_map([id], journal_row)? { out.push(r?); }
            }
            UndoScope::Batch { id } => {
                let mut st = self.conn.prepare(&format!("{base} batch_id=?1 ORDER BY id DESC"))?;
                for r in st.query_map([id], journal_row)? { out.push(r?); }
            }
            UndoScope::Range { from, to } => {
                let mut st = self.conn.prepare(&format!("{base} created_at >= ?1 AND created_at <= ?2 ORDER BY id DESC"))?;
                for r in st.query_map([fmt_ts(*from), fmt_ts(*to)], journal_row)? { out.push(r?); }
            }
        }
        Ok(out)
    }

    /// Rows left `pending` by a crash. Caller reconciles against the disk.
    pub fn pending(&self) -> Result<Vec<JournalEntry>> {
        let mut st = self.conn.prepare(&format!("SELECT {JOURNAL_COLS} FROM journal WHERE status='pending'"))?;
        let rows = st.query_map([], journal_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn batches(&self, limit: u32) -> Result<Vec<BatchSummary>> {
        let mut st = self.conn.prepare(
            "SELECT b.id, b.kind, b.created_at, b.note,
                    COALESCE(SUM(j.status='done'),0), COALESCE(SUM(j.status IN ('failed','undo_failed')),0),
                    COALESCE(SUM(j.status='undone'),0)
             FROM batches b LEFT JOIN journal j ON j.batch_id=b.id
             WHERE b.kind='organize'
             GROUP BY b.id ORDER BY b.created_at DESC LIMIT ?1",
        )?;
        let rows = st.query_map([limit], |r| {
            Ok(BatchSummary {
                id: r.get(0)?,
                kind: r.get(1)?,
                created_at: ts(r.get(2)?).unwrap_or_default(),
                note: r.get(3)?,
                done: r.get::<_, i64>(4)? as u64,
                failed: r.get::<_, i64>(5)? as u64,
                undone: r.get::<_, i64>(6)? as u64,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn files_organized_since(&self, since: DateTime<Utc>) -> Result<u64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM journal WHERE status='done' AND created_at >= ?1",
            [fmt_ts(since)],
            |r| r.get::<_, i64>(0),
        )? as u64)
    }
}
