// Typed bridge to the Rust commands in src-tauri/src/main.rs.
// Field names mirror the serde output of librarian-core (snake_case).

export interface Settings {
  stable_secs: number;
  max_backoff_secs: number;
  excluded_paths: string[];
  paused: boolean;
  worker_threads: number;
}
export interface WatchedFolder { id: number; path: string; enabled: boolean; recursive: boolean }
export interface Conditions {
  extensions: string[];
  name_regex: string | null;
  min_size: number | null;
  max_size: number | null;
  min_age_secs: number | null;
  source_contains: string | null;
}
export interface Rule {
  id: number;
  name: string;
  enabled: boolean;
  priority: number;
  folder_id: number | null;
  dry_run: boolean;
  conditions: Conditions;
  action: { dest_dir: string; rename: string | null };
}
export interface PlannedAction { source: string; dest: string; rule_id: number; rule_name: string; dry_run: boolean; size: number }
export interface Plan { actions: PlannedAction[]; unmatched: string[]; already_placed: number; errors: [string, string][] }
export interface ApplyReport { batch_id: string | null; moved: number; skipped_dry_run: number; skipped_missing: number; failed: [string, string][] }
export type Status = "pending" | "done" | "failed" | "undone" | "undo_failed";
export interface JournalEntry {
  id: number; batch_id: string; rule_id: number | null; op: string; old_path: string; new_path: string;
  hash: string; size: number; status: Status; error: string | null; created_at: string;
  completed_at: string | null; undone_at: string | null; undo_path: string | null;
}
export interface BatchSummary { id: string; kind: string; created_at: string; note: string | null; done: number; failed: number; undone: number }
export type UndoScope = { kind: "action"; id: number } | { kind: "batch"; id: string } | { kind: "range"; from: string; to: string };
export interface UndoReport { batch_id: string; restored: number; restored_renamed: number; failed: [number, string][] }
export interface Dashboard { organized_today: number; paused: boolean; watched_folders: number; rules_in_dry_run: number }

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(cmd, args);
  }
  const { mock } = await import("./mock");
  return mock<T>(cmd, args ?? {});
}

export async function onChange(cb: () => void): Promise<() => void> {
  if (!isTauri) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  const offs = await Promise.all([listen("librarian://applied", cb), listen("librarian://status", cb)]);
  return () => offs.forEach((f) => f());
}

export const api = {
  dashboard: () => call<Dashboard>("dashboard"),
  getSettings: () => call<Settings>("get_settings"),
  saveSettings: (settings: Settings) => call<void>("save_settings", { settings }),
  setPaused: (paused: boolean) => call<void>("set_paused", { paused }),
  folders: () => call<WatchedFolder[]>("list_folders"),
  addFolder: (path: string, recursive: boolean) => call<number>("add_folder", { path, recursive }),
  setFolderEnabled: (id: number, enabled: boolean) => call<void>("set_folder_enabled", { id, enabled }),
  removeFolder: (id: number) => call<void>("remove_folder", { id }),
  rules: () => call<Rule[]>("list_rules"),
  saveRule: (rule: Rule) => call<number>("save_rule", { rule }),
  deleteRule: (id: number) => call<void>("delete_rule", { id }),
  setRuleDryRun: (id: number, dryRun: boolean) => call<void>("set_rule_dry_run", { id, dryRun }),
  preview: () => call<Plan>("preview"),
  runNow: () => call<ApplyReport>("run_now"),
  journal: (limit: number, batch?: string) => call<JournalEntry[]>("journal", { limit, batch: batch ?? null }),
  batches: (limit: number) => call<BatchSummary[]>("batches", { limit }),
  undo: (scope: UndoScope) => call<UndoReport>("undo", { scope }),
};

export const emptyRule = (): Rule => ({
  id: 0, name: "New rule", enabled: true, priority: 100, folder_id: null, dry_run: true,
  conditions: { extensions: [], name_regex: null, min_size: null, max_size: null, min_age_secs: null, source_contains: null },
  action: { dest_dir: "Sorted/{mdate:yyyy}", rename: null },
});

export function basename(p: string) {
  return p.split(/[\\/]/).pop() ?? p;
}
export function fmtBytes(n: number) {
  const u = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1024 && i < u.length - 1) { n /= 1024; i++; }
  return `${n.toFixed(i ? 1 : 0)} ${u[i]}`;
}
