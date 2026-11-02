export default function Tuner() {
  return (
    <div className="page">
      <header className="page-head">
        <div>
          <h1>Tuner</h1>
          <p className="muted">Measured, reversible performance changes. Arrives in phases 4–6.</p>
        </div>
      </header>
      <section className="card roadmap">
        {[
          ["Phase 4", "Read-only scan", "Startup impact, boot history, power plan, Game Mode, HAGS, disk and indexing health."],
          ["Phase 5", "Apply & revert", "Elevated helper, restore point, snapshot of every value before it changes, verified revert."],
          ["Phase 6", "Profiles", "Gaming / Balanced / Quiet with auto-switch when a listed game starts, plus before/after metrics."],
        ].map(([p, t, d]) => (
          <div key={p} className="roadmap-row">
            <span className="pill">{p}</span>
            <div><strong>{t}</strong><div className="muted">{d}</div></div>
          </div>
        ))}
      </section>
    </div>
  );
}
