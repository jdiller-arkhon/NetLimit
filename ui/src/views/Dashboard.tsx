import { useEffect, useState } from "react";
import { api, basename, Dashboard as DashData, JournalEntry } from "../api";

export default function Dashboard({ dash, tick, onNavigate }: { dash: DashData | null; tick: number; onNavigate: () => void }) {
  const [recent, setRecent] = useState<JournalEntry[]>([]);
  useEffect(() => { api.journal(8).then(setRecent).catch(() => {}); }, [tick]);

  return (
    <div className="page">
      <header className="page-head">
        <div>
          <h1>Dashboard</h1>
          <p className="muted">Everything Librarian does is previewed, logged, and reversible.</p>
        </div>
      </header>
      <section className="stats">
        <Stat label="Organized today" value={dash?.organized_today ?? "—"} />
        <Stat label="Watched folders" value={dash?.watched_folders ?? "—"} />
        <Stat label="Rules in dry-run" value={dash?.rules_in_dry_run ?? "—"} hint={dash?.rules_in_dry_run ? "Preview, then promote" : undefined} />
        <Stat label="Review queue" value={0} hint="Arrives with local-model classification" />
      </section>
      {dash && dash.rules_in_dry_run > 0 && (
        <div className="callout">
          <div>
            <strong>{dash.rules_in_dry_run} rule{dash.rules_in_dry_run === 1 ? " is" : "s are"} in dry-run.</strong>{" "}
            They show what would happen but move nothing until you promote them.
          </div>
          <button className="btn" onClick={onNavigate}>Open preview</button>
        </div>
      )}
      <section className="card">
        <h2>Recent activity</h2>
        {recent.length === 0 ? (
          <p className="muted">Nothing yet. Files that land in a watched folder will appear here.</p>
        ) : (
          <ul className="activity">
            {recent.map((e) => (
              <li key={e.id}>
                <span className={`pill s-${e.status}`}>{e.status.replace("_", " ")}</span>
                <span className="file">{basename(e.old_path)}</span>
                <span className="arrow">→</span>
                <span className="muted path">{e.new_path}</span>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}

function Stat({ label, value, hint }: { label: string; value: number | string; hint?: string }) {
  return (
    <div className="stat">
      <div className="stat-value">{value}</div>
      <div className="stat-label">{label}</div>
      {hint && <div className="muted small">{hint}</div>}
    </div>
  );
}
