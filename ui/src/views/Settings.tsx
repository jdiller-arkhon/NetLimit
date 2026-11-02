import { useEffect, useState } from "react";
import { api, Settings, WatchedFolder } from "../api";

export default function SettingsView({ onChanged }: { onChanged: () => void }) {
  const [folders, setFolders] = useState<WatchedFolder[]>([]);
  const [s, setS] = useState<Settings | null>(null);
  const [excl, setExcl] = useState("");
  const [newPath, setNewPath] = useState("");
  const [recursive, setRecursive] = useState(false);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const load = () => {
    api.folders().then(setFolders);
    api.getSettings().then((x) => { setS(x); setExcl(x.excluded_paths.join("\n")); });
  };
  useEffect(load, []);
  const fail = (e: unknown) => setMsg({ ok: false, text: String(e) });

  if (!s) return <div className="page"><p className="muted">Loading…</p></div>;

  return (
    <div className="page">
      <header className="page-head"><div><h1>Settings</h1><p className="muted">Stored locally in SQLite. Nothing leaves this PC.</p></div></header>
      {msg && <div className={`callout ${msg.ok ? "ok" : "danger"}`}>{msg.text}</div>}

      <section className="card">
        <h2>Watched folders</h2>
        <ul className="list">
          {folders.map((f) => (
            <li key={f.id}>
              <label className="switch">
                <input type="checkbox" checked={f.enabled} onChange={(e) => api.setFolderEnabled(f.id, e.target.checked).then(() => { load(); onChanged(); }).catch(fail)} />
                <span />
              </label>
              <span className="path grow">{f.path}</span>
              {f.recursive && <span className="pill">recursive</span>}
              <button className="btn ghost danger" onClick={() => api.removeFolder(f.id).then(load).catch(fail)}>Remove</button>
            </li>
          ))}
        </ul>
        <div className="row">
          <input className="grow" placeholder="C:\Users\you\Pictures\Inbox" value={newPath} onChange={(e) => setNewPath(e.target.value)} />
          <label className="check"><input type="checkbox" checked={recursive} onChange={(e) => setRecursive(e.target.checked)} /> Include subfolders</label>
          <button className="btn" disabled={!newPath.trim()} onClick={() => api.addFolder(newPath.trim(), recursive).then(() => { setNewPath(""); load(); onChanged(); }).catch(fail)}>Add folder</button>
        </div>
        <p className="muted small">Always skipped: Windows and Program Files, game libraries (Steam, Battle.net, Ubisoft, Epic), folders inside git repos, and online-only OneDrive/Dropbox files.</p>
      </section>

      <section className="card">
        <h2>Safety & timing</h2>
        <div className="grid">
          <label>Wait for size to be stable (seconds)
            <input type="number" min={1} value={s.stable_secs} onChange={(e) => setS({ ...s, stable_secs: Math.max(1, Number(e.target.value)) })} /></label>
          <label>Max retry backoff for locked files (seconds)
            <input type="number" min={5} value={s.max_backoff_secs} onChange={(e) => setS({ ...s, max_backoff_secs: Math.max(5, Number(e.target.value)) })} /></label>
          <label className="span2">Excluded paths <span className="muted">(one per line)</span>
            <textarea rows={4} value={excl} onChange={(e) => setExcl(e.target.value)} /></label>
        </div>
        <div className="toolbar">
          <button className="btn primary" onClick={() =>
            api.saveSettings({ ...s, excluded_paths: excl.split("\n").map((x) => x.trim()).filter(Boolean) })
              .then(() => { setMsg({ ok: true, text: "Settings saved." }); onChanged(); }).catch(fail)}>Save settings</button>
        </div>
      </section>

      <section className="card">
        <h2>Local model</h2>
        <p className="muted">Optional Ollama classification (localhost:11434) arrives in Phase 3. Librarian works fully without it.</p>
      </section>
    </div>
  );
}
