import { useEffect, useMemo, useState } from "react";
import { api, ApplyReport, basename, BatchSummary, emptyRule, fmtBytes, JournalEntry, Plan, Rule } from "../api";

type Sub = "preview" | "rules" | "journal";

export default function Librarian({ tick, onChanged }: { tick: number; onChanged: () => void }) {
  const [sub, setSub] = useState<Sub>("preview");
  return (
    <div className="page">
      <header className="page-head">
        <div>
          <h1>Librarian</h1>
          <p className="muted">Rules run cheapest-first; the first match wins. New rules start in dry-run.</p>
        </div>
        <div className="segmented" role="tablist">
          {(["preview", "rules", "journal"] as Sub[]).map((s) => (
            <button key={s} role="tab" aria-selected={sub === s} className={sub === s ? "on" : ""} onClick={() => setSub(s)}>
              {s[0].toUpperCase() + s.slice(1)}
            </button>
          ))}
        </div>
      </header>
      {sub === "preview" && <Preview onChanged={onChanged} />}
      {sub === "rules" && <Rules onChanged={onChanged} />}
      {sub === "journal" && <Journal tick={tick} onChanged={onChanged} />}
    </div>
  );
}

function rel(dest: string, source: string) {
  const dir = source.slice(0, Math.max(source.lastIndexOf("\\"), source.lastIndexOf("/")) + 1);
  return dest.startsWith(dir) ? dest.slice(dir.length) : dest;
}

function Preview({ onChanged }: { onChanged: () => void }) {
  const [plan, setPlan] = useState<Plan | null>(null);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<ApplyReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const scan = () => {
    setBusy(true); setError(null); setReport(null);
    api.preview().then(setPlan).catch((e) => setError(String(e))).finally(() => setBusy(false));
  };
  useEffect(scan, []);

  const live = plan?.actions.filter((a) => !a.dry_run).length ?? 0;
  const dry = (plan?.actions.length ?? 0) - live;

  const apply = () => {
    setBusy(true);
    api.runNow().then((r) => { setReport(r); onChanged(); return api.preview().then(setPlan); })
      .catch((e) => setError(String(e))).finally(() => setBusy(false));
  };

  return (
    <>
      <div className="toolbar">
        <button className="btn" onClick={scan} disabled={busy}>{busy ? "Scanning…" : "Rescan"}</button>
        <button className="btn primary" onClick={apply} disabled={busy || live === 0}
          title={live === 0 ? "Promote a rule from dry-run to enable moves" : undefined}>
          Apply {live} live move{live === 1 ? "" : "s"}
        </button>
        {plan && (
          <span className="muted small">
            {dry} dry-run · {plan.unmatched.length} unmatched · {plan.already_placed} already in place
          </span>
        )}
      </div>
      {error && <div className="callout danger">{error}</div>}
      {report && (
        <div className={`callout ${report.failed.length ? "danger" : "ok"}`}>
          Moved {report.moved} file{report.moved === 1 ? "" : "s"}.
          {report.skipped_dry_run > 0 && ` ${report.skipped_dry_run} dry-run action(s) were only previewed.`}
          {report.failed.length > 0 && ` ${report.failed.length} failed: ${report.failed.map(([p, e]) => `${basename(p)} (${e})`).join("; ")}`}
          {" "}Everything is in the Journal and can be undone.
        </div>
      )}
      <section className="card flush">
        {plan && plan.actions.length === 0 ? (
          <p className="empty muted">Nothing to organize right now.</p>
        ) : (
          <table className="table">
            <thead><tr><th>File</th><th>Destination</th><th>Rule</th><th className="num">Size</th><th>Mode</th></tr></thead>
            <tbody>
              {plan?.actions.map((a) => (
                <tr key={a.source}>
                  <td className="file" title={a.source}>{basename(a.source)}</td>
                  <td className="path" title={a.dest}>{rel(a.dest, a.source)}</td>
                  <td><span className="pill">{a.rule_name}</span></td>
                  <td className="num muted">{fmtBytes(a.size)}</td>
                  <td>{a.dry_run ? <span className="pill s-dry">Dry run</span> : <span className="pill s-done">Will move</span>}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
      {plan && plan.errors.length > 0 && (
        <div className="callout danger">{plan.errors.map(([p, e]) => `${basename(p)}: ${e}`).join(" · ")}</div>
      )}
    </>
  );
}

const TOKENS = "{name} {title} {ext} {category} {source} {mdate:yyyy-MM-dd} {cdate:yyyy} {now:HHmm}";

function Rules({ onChanged }: { onChanged: () => void }) {
  const [rules, setRules] = useState<Rule[]>([]);
  const [edit, setEdit] = useState<Rule | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = () => api.rules().then(setRules).catch((e) => setError(String(e)));
  useEffect(() => { load(); }, []);

  const save = (r: Rule) => api.saveRule(r).then(() => { setEdit(null); setError(null); load(); onChanged(); }).catch((e) => setError(String(e)));
  const toggleDry = (r: Rule) => api.setRuleDryRun(r.id, !r.dry_run).then(() => { load(); onChanged(); });

  return (
    <>
      <div className="toolbar">
        <button className="btn primary" onClick={() => setEdit(emptyRule())}>New rule</button>
        <span className="muted small">Lower priority runs first.</span>
      </div>
      {error && <div className="callout danger">{error}</div>}
      {edit && <RuleEditor rule={edit} onCancel={() => setEdit(null)} onSave={save} />}
      <section className="card flush">
        <table className="table">
          <thead><tr><th className="num">#</th><th>Rule</th><th>Matches</th><th>Destination</th><th>Mode</th><th /></tr></thead>
          <tbody>
            {rules.map((r) => (
              <tr key={r.id} className={r.enabled ? "" : "disabled"}>
                <td className="num muted">{r.priority}</td>
                <td><strong>{r.name}</strong></td>
                <td className="muted nowrap">{r.conditions.extensions.length ? r.conditions.extensions.map((e) => `.${e}`).join(" ") : "any file"}{r.conditions.name_regex ? ` · /${r.conditions.name_regex}/` : ""}</td>
                <td className="path">{r.action.dest_dir}{r.action.rename ? <span className="muted"> / {r.action.rename}</span> : null}</td>
                <td>
                  <button className={`pill btn-pill ${r.dry_run ? "s-dry" : "s-done"}`} onClick={() => toggleDry(r)}
                    title={r.dry_run ? "Promote to live: matching files will actually move" : "Return to dry-run"}>
                    {r.dry_run ? "Dry run · promote" : "Live"}
                  </button>
                </td>
                <td className="actions">
                  <button className="btn ghost" onClick={() => setEdit(r)}>Edit</button>
                  <button className="btn ghost" onClick={() => api.saveRule({ ...r, enabled: !r.enabled }).then(load)}>{r.enabled ? "Disable" : "Enable"}</button>
                  <button className="btn ghost danger" onClick={() => confirm(`Delete rule "${r.name}"? Journal history is kept.`) && api.deleteRule(r.id).then(load)}>Delete</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </>
  );
}

function RuleEditor({ rule, onSave, onCancel }: { rule: Rule; onSave: (r: Rule) => void; onCancel: () => void }) {
  const [r, setR] = useState<Rule>(rule);
  const [exts, setExts] = useState(rule.conditions.extensions.join(", "));
  const c = r.conditions;
  const setC = (patch: Partial<Rule["conditions"]>) => setR({ ...r, conditions: { ...c, ...patch } });
  const nul = (s: string) => (s.trim() === "" ? null : s);
  const num = (s: string) => (s.trim() === "" ? null : Math.max(0, Number(s)));
  const sample = useMemo(() => samplePreview(r), [r]);

  return (
    <section className="card editor">
      <h2>{rule.id ? `Edit "${rule.name}"` : "New rule"}</h2>
      <div className="grid">
        <label>Name<input value={r.name} onChange={(e) => setR({ ...r, name: e.target.value })} /></label>
        <label>Priority<input type="number" value={r.priority} onChange={(e) => setR({ ...r, priority: Number(e.target.value) })} /></label>
        <label className="span2">Extensions <span className="muted">(comma separated, blank = any)</span>
          <input value={exts} placeholder="pdf, docx" onChange={(e) => setExts(e.target.value)} /></label>
        <label className="span2">File name regex <span className="muted">(optional, e.g. <code>(?i)invoice</code>)</span>
          <input value={c.name_regex ?? ""} onChange={(e) => setC({ name_regex: nul(e.target.value) })} /></label>
        <label>Downloaded from <span className="muted">(host contains)</span>
          <input value={c.source_contains ?? ""} placeholder="github.com" onChange={(e) => setC({ source_contains: nul(e.target.value) })} /></label>
        <label>Minimum age (seconds)<input type="number" min={0} value={c.min_age_secs ?? ""} onChange={(e) => setC({ min_age_secs: num(e.target.value) })} /></label>
        <label>Min size (bytes)<input type="number" min={0} value={c.min_size ?? ""} onChange={(e) => setC({ min_size: num(e.target.value) })} /></label>
        <label>Max size (bytes)<input type="number" min={0} value={c.max_size ?? ""} onChange={(e) => setC({ max_size: num(e.target.value) })} /></label>
        <label className="span2">Destination folder <span className="muted">(relative to the watched folder, or absolute)</span>
          <input value={r.action.dest_dir} onChange={(e) => setR({ ...r, action: { ...r.action, dest_dir: e.target.value } })} /></label>
        <label className="span2">Rename template <span className="muted">(blank keeps the original name)</span>
          <input value={r.action.rename ?? ""} placeholder="{mdate:yyyy-MM-dd}_{name}.{ext}" onChange={(e) => setR({ ...r, action: { ...r.action, rename: nul(e.target.value) } })} /></label>
      </div>
      <p className="muted small">Tokens: <code>{TOKENS}</code></p>
      <p className="small">Example: <code>Q3 invoice.pdf</code> → <code>{sample}</code></p>
      <div className="toolbar">
        <button className="btn primary" onClick={() => onSave({ ...r, conditions: { ...c, extensions: exts.split(",").map((s) => s.trim().replace(/^\./, "").toLowerCase()).filter(Boolean) } })}>Save{rule.id ? "" : " (starts in dry-run)"}</button>
        <button className="btn" onClick={onCancel}>Cancel</button>
      </div>
    </section>
  );
}

/** Client-side approximation for instant feedback; the backend is authoritative. */
function samplePreview(r: Rule) {
  const d = new Date(2026, 9, 14, 9, 30, 0);
  const p = (n: number) => String(n).padStart(2, "0");
  const fmt = (f: string) => f.replace("yyyy", String(d.getFullYear())).replace("yy", String(d.getFullYear()).slice(2))
    .replace("MM", p(d.getMonth() + 1)).replace("dd", p(d.getDate())).replace("HH", p(d.getHours())).replace("mm", p(d.getMinutes())).replace("ss", "00");
  const render = (t: string) => t
    .replace(/\{(m|c)?date(?::([^}]*))?\}/g, (_, _k, f) => fmt(f ?? "yyyy-MM-dd"))
    .replace(/\{now(?::([^}]*))?\}/g, (_, f) => fmt(f ?? "yyyy-MM-dd"))
    .replace(/\{name\}|\{title\}/g, "Q3 invoice").replace(/\{ext\}/g, "pdf").replace(/\{category\}/g, r.name).replace(/\{source\}/g, "bank.example");
  const name = r.action.rename ? render(r.action.rename) : "Q3 invoice.pdf";
  return `${render(r.action.dest_dir)}/${name}`;
}

function Journal({ tick, onChanged }: { tick: number; onChanged: () => void }) {
  const [batches, setBatches] = useState<BatchSummary[]>([]);
  const [entries, setEntries] = useState<JournalEntry[]>([]);
  const [msg, setMsg] = useState<string | null>(null);
  const load = () => { api.batches(50).then(setBatches); api.journal(300).then(setEntries); };
  useEffect(load, [tick]);

  const run = (p: Promise<{ restored: number; restored_renamed: number; failed: [number, string][] }>) =>
    p.then((r) => {
      setMsg(`Restored ${r.restored + r.restored_renamed} file(s)` + (r.restored_renamed ? ` (${r.restored_renamed} renamed because the original name was taken)` : "") +
        (r.failed.length ? `. ${r.failed.length} left in place: ${r.failed.map(([, e]) => e).join("; ")}` : "."));
      load(); onChanged();
    }).catch((e) => setMsg(String(e)));

  const last24h = () => run(api.undo({ kind: "range", from: new Date(Date.now() - 864e5).toISOString(), to: new Date().toISOString() }));

  return (
    <>
      <div className="toolbar">
        <button className="btn" onClick={() => confirm("Undo every move from the last 24 hours?") && last24h()}>Undo last 24 hours</button>
        <span className="muted small">Undo verifies each file's BLAKE3 hash before moving it back. Changed files are left alone.</span>
      </div>
      {msg && <div className="callout">{msg}</div>}
      <section className="card flush">
        <table className="table">
          <thead><tr><th>Batch</th><th className="num">Moved</th><th className="num">Undone</th><th className="num">Failed</th><th /></tr></thead>
          <tbody>
            {batches.map((b) => (
              <tr key={b.id}>
                <td>{new Date(b.created_at).toLocaleString()}</td>
                <td className="num">{b.done}</td><td className="num">{b.undone}</td><td className="num">{b.failed}</td>
                <td className="actions"><button className="btn ghost" disabled={b.done === 0} onClick={() => run(api.undo({ kind: "batch", id: b.id }))}>Undo batch</button></td>
              </tr>
            ))}
            {batches.length === 0 && <tr><td colSpan={5} className="empty muted">No batches yet.</td></tr>}
          </tbody>
        </table>
      </section>
      <section className="card flush">
        <table className="table">
          <thead><tr><th>Status</th><th>From</th><th>To</th><th className="num">Size</th><th /></tr></thead>
          <tbody>
            {entries.map((e) => (
              <tr key={e.id}>
                <td><span className={`pill s-${e.status}`} title={e.error ?? undefined}>{e.status.replace("_", " ")}</span></td>
                <td className="path" title={e.old_path}>{e.old_path}</td>
                <td className="path" title={e.new_path}>{e.new_path}</td>
                <td className="num muted">{fmtBytes(e.size)}</td>
                <td className="actions">{(e.status === "done" || e.status === "undo_failed") &&
                  <button className="btn ghost" onClick={() => run(api.undo({ kind: "action", id: e.id }))}>Undo</button>}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </>
  );
}
