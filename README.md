# Librarian

A Windows 11 desktop app with two modules:

- **Librarian** watches messy folders and renames, sorts, and (soon) dedupes files.
- **Tuner** (phases 4–6) scans the PC and applies measured, reversible performance changes.

The core rule for both: **every action is previewed, logged, and reversible.** Nothing is ever
permanently deleted, and no file is ever overwritten.

## Status

| Phase | Scope | State |
|---|---|---|
| 1 | Skeleton, watcher, readiness checks, rules, rename templates, dry-run, journal, undo | **Built.** Core acceptance tests pass. |
| 2 | Staged dedupe, Zone.Identifier, PDF/EXIF/audio extraction | Zone.Identifier reader is in; the rest is next |
| 3 | Ollama classification and review queue | Planned |
| 4–6 | Tuner scan, elevated helper apply/revert, profiles, local API | Planned |

## Layout

```
crates/librarian-core/   Rust library: all file logic, no UI. Builds and tests on any OS.
  src/rules.rs            rule matching (extension, regex, size, age, download source); first match wins
  src/template.rs         {mdate:yyyy-MM-dd}_{source}_{name}.{ext} style templates
  src/sanitize.rs         Windows-safe names: reserved names, illegal chars, trailing dots, MAX_PATH
  src/readiness.rs        temp/partial filters, size-stable-for-N-seconds, exclusive-open probe, backoff
  src/exclusions.rs       system dirs, game libraries, git repos, cloud placeholders, user paths
  src/planner.rs          candidates + rules -> collision-free plan ("name (2).ext"); touches nothing
  src/fsops.rs            no-overwrite moves; cross-volume = copy, fsync, verify BLAKE3, then remove source
  src/executor.rs         journal row written *before* each move; crash reconciliation
  src/undo.rs             undo by action / batch / time range; verifies hash first
  src/watcher.rs          notify + debouncer feeding the readiness tracker
  src/db.rs               SQLite schema: settings, folders, rules, batches, journal
  tests/                  Phase 1 acceptance (1,000-file fixture) and real-watcher tests
src-tauri/               Tauri 2 shell: tray icon, typed commands, watcher wiring
ui/                      React + TypeScript + Vite front end (runs on mock data in a browser)
scripts/New-Fixtures.ps1 Windows fixture generator (Zone.Identifier streams, locks, duplicates)
scripts/make_icons.py    Placeholder icon generator
```

## Safety model (Phase 1)

- **New rules always start in dry-run.** The backend enforces this, not only the UI. Dry-run actions
  show up in the preview and are skipped on apply until you promote the rule.
- **Readiness.** `.crdownload`, `.part`, `.tmp`, `.partial`, `~$*` and similar files are never
  touched. A file must keep the same size and mtime for `stable_secs` (default 10) and open with
  exclusive access (`share_mode(0)`). Locked files are retried with exponential backoff.
- **Never overwrite.** Moves use `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`. Collisions
  get ` (2)`, ` (3)`, and so on. Cross-volume moves copy to a `.librarian-partial` file, fsync,
  verify the hash, publish without replace, and only then remove the source.
- **Journal first.** Each move is recorded (old path, new path, BLAKE3 hash, size, rule) as
  `pending` before it runs. At startup, any `pending` rows are reconciled against the disk.
- **Undo** works per action, per batch, or for a time range. It re-hashes the file and refuses to
  move it if its content changed. If the original name is taken, it restores alongside as ` (n)`.
- **Scope.** Watched folders are non-recursive by default, so sorted subfolders are never
  re-processed. Rule templates cannot escape the watched folder with `..`.
- **No IPC path injection.** The UI never sends file paths to move. `run_now` re-plans on the
  backend. The Tauri capability grants `core:default` only, with no fs or shell plugins.

## Develop

Prerequisites (Windows): Rust stable, Node 20+, WebView2 (included in Windows 11), and the
Tauri CLI (`cargo install tauri-cli --version "^2"`).

```bash
cargo test                      # core unit + acceptance tests (any OS)
```

```bash
npm --prefix ui install
```

```bash
npm --prefix ui run dev         # UI only, on mock data, at http://localhost:5173
```

```bash
cd src-tauri && cargo tauri dev # full desktop app
```

```bash
cd src-tauri && cargo tauri build   # NSIS + MSI installers
```

On first launch Librarian seeds Downloads (enabled), Desktop and Documents (disabled), plus eight
starter rules, all in dry-run. The database lives at `%APPDATA%\com.arkhon.librarian\librarian.db`.

Fixtures for manual testing in a VM:

```powershell
.\scripts\New-Fixtures.ps1 -Path C:\LibrarianFixtures -Count 1000 -HoldLock
```

## Non-goals

No cloud sync, accounts, or telemetry. No permanent deletion (the Recycle Bin is the floor). No
unverified registry "tweak packs". No driver updates or overclocking.
