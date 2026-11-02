// Browser-only stand-in for the Rust backend so the UI can be developed
// with `npm run dev` outside Tauri. Never bundled into the desktop flow.
import type { BatchSummary, JournalEntry, Plan, Rule, Settings, WatchedFolder } from "./api";

const root = "C:\\Users\\you\\Downloads";
let settings: Settings = { stable_secs: 10, max_backoff_secs: 300, excluded_paths: [], paused: false, worker_threads: 0 };
let folders: WatchedFolder[] = [
  { id: 1, path: root, enabled: true, recursive: false },
  { id: 2, path: "C:\\Users\\you\\Desktop", enabled: false, recursive: false },
  { id: 3, path: "C:\\Users\\you\\Documents", enabled: false, recursive: false },
];
const r = (id: number, name: string, exts: string[], dest: string, rename: string | null = null, dry = true): Rule => ({
  id, name, enabled: true, priority: id * 10, folder_id: null, dry_run: dry,
  conditions: { extensions: exts, name_regex: null, min_size: null, max_size: null, min_age_secs: null, source_contains: null },
  action: { dest_dir: dest, rename },
});
let rules: Rule[] = [
  r(1, "Installers", ["exe", "msi"], "Installers", null, false),
  r(2, "Documents", ["pdf", "docx", "txt"], "Documents/{mdate:yyyy}", "{mdate:yyyy-MM-dd}_{name}.{ext}"),
  r(3, "Images", ["jpg", "png", "webp"], "Images/{mdate:yyyy-MM}"),
  r(4, "Archives", ["zip", "7z"], "Archives"),
];
const now = new Date().toISOString();
const journal: JournalEntry[] = [
  ["Steam-Setup.exe", "Installers\\Steam-Setup.exe"],
  ["OBS-Studio-31.0-Windows.exe", "Installers\\OBS-Studio-31.0-Windows.exe"],
].map(([a, b], i) => ({
  id: i + 1, batch_id: "b-1", rule_id: 1, op: "move", old_path: `${root}\\${a}`, new_path: `${root}\\${b}`,
  hash: "af1349b9f5f9a1a6a0404dea36dcc949", size: 3_200_000 * (i + 1), status: "done", error: null,
  created_at: now, completed_at: now, undone_at: null, undo_path: null,
}));

export async function mock<T>(cmd: string, a: Record<string, unknown>): Promise<T> {
  await new Promise((res) => setTimeout(res, 80));
  const out: Record<string, () => unknown> = {
    dashboard: () => ({ organized_today: journal.filter((j) => j.status === "done").length, paused: settings.paused,
      watched_folders: folders.filter((f) => f.enabled).length, rules_in_dry_run: rules.filter((x) => x.dry_run).length }),
    get_settings: () => settings,
    save_settings: () => { settings = a.settings as Settings; },
    set_paused: () => { settings = { ...settings, paused: a.paused as boolean }; },
    list_folders: () => folders,
    add_folder: () => { const id = Math.max(0, ...folders.map((f) => f.id)) + 1; folders = [...folders, { id, path: a.path as string, enabled: true, recursive: a.recursive as boolean }]; return id; },
    set_folder_enabled: () => { folders = folders.map((f) => (f.id === a.id ? { ...f, enabled: a.enabled as boolean } : f)); },
    remove_folder: () => { folders = folders.filter((f) => f.id !== a.id); },
    list_rules: () => [...rules].sort((x, y) => x.priority - y.priority),
    save_rule: () => {
      const rule = a.rule as Rule;
      if (rule.id > 0) { rules = rules.map((x) => (x.id === rule.id ? rule : x)); return rule.id; }
      const id = Math.max(0, ...rules.map((x) => x.id)) + 1; rules = [...rules, { ...rule, id, dry_run: true }]; return id;
    },
    delete_rule: () => { rules = rules.filter((x) => x.id !== a.id); },
    set_rule_dry_run: () => { rules = rules.map((x) => (x.id === a.id ? { ...x, dry_run: a.dryRun as boolean } : x)); },
    preview: (): Plan => ({
      actions: [
        { source: `${root}\\Q3 invoice.pdf`, dest: `${root}\\Documents\\2026\\2026-10-14_Q3 invoice.pdf`, rule_id: 2, rule_name: "Documents", dry_run: true, size: 182_000 },
        { source: `${root}\\IMG_2041.jpg`, dest: `${root}\\Images\\2026-10\\IMG_2041.jpg`, rule_id: 3, rule_name: "Images", dry_run: true, size: 4_100_000 },
        { source: `${root}\\Discord-Setup.exe`, dest: `${root}\\Installers\\Discord-Setup (2).exe`, rule_id: 1, rule_name: "Installers", dry_run: false, size: 96_000_000 },
        { source: `${root}\\mods.zip`, dest: `${root}\\Archives\\mods.zip`, rule_id: 4, rule_name: "Archives", dry_run: true, size: 12_500_000 },
      ],
      unmatched: [`${root}\\notes.xyz`], already_placed: 3, errors: [],
    }),
    run_now: () => ({ batch_id: "b-2", moved: 1, skipped_dry_run: 3, skipped_missing: 0, failed: [] }),
    journal: () => journal,
    batches: (): BatchSummary[] => [{ id: "b-1", kind: "organize", created_at: now, note: null, done: 2, failed: 0, undone: 0 }],
    undo: () => { journal.forEach((j) => { j.status = "undone"; }); return { batch_id: "u-1", restored: 2, restored_renamed: 0, failed: [] }; },
  };
  const f = out[cmd];
  if (!f) throw new Error(`mock: unknown command ${cmd}`);
  return f() as T;
}
