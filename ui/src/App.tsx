import { useCallback, useEffect, useState } from "react";
import { api, Dashboard as DashData, isTauri, onChange } from "./api";
import Dashboard from "./views/Dashboard";
import Librarian from "./views/Librarian";
import SettingsView from "./views/Settings";
import Tuner from "./views/Tuner";

type Tab = "dashboard" | "librarian" | "tuner" | "settings";
const TABS: { id: Tab; label: string; icon: string }[] = [
  { id: "dashboard", label: "Dashboard", icon: "◧" },
  { id: "librarian", label: "Librarian", icon: "▤" },
  { id: "tuner", label: "Tuner", icon: "◎" },
  { id: "settings", label: "Settings", icon: "⚙" },
];

export default function App() {
  const [tab, setTab] = useState<Tab>("dashboard");
  const [dash, setDash] = useState<DashData | null>(null);
  const [tick, setTick] = useState(0);
  const refresh = useCallback(() => setTick((t) => t + 1), []);

  useEffect(() => { api.dashboard().then(setDash).catch(() => {}); }, [tick]);
  useEffect(() => { let off = () => {}; onChange(refresh).then((f) => (off = f)); return () => off(); }, [refresh]);

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand"><span className="logo" aria-hidden>▥</span> Librarian</div>
        <nav>
          {TABS.map((t) => (
            <button key={t.id} className={`nav ${tab === t.id ? "active" : ""}`} onClick={() => setTab(t.id)}>
              <span aria-hidden className="nav-icon">{t.icon}</span>{t.label}
            </button>
          ))}
        </nav>
        <div className="sidebar-foot">
          {dash && (
            <button
              className={`status-pill ${dash.paused ? "paused" : "live"}`}
              onClick={() => api.setPaused(!dash.paused).then(refresh)}
              title="Pause or resume automatic organizing"
            >
              <span className="dot" />{dash.paused ? "Paused" : "Watching"}
            </button>
          )}
          {!isTauri && <div className="muted small">Browser preview · mock data</div>}
        </div>
      </aside>
      <main className="content">
        {tab === "dashboard" && <Dashboard dash={dash} tick={tick} onNavigate={() => setTab("librarian")} />}
        {tab === "librarian" && <Librarian tick={tick} onChanged={refresh} />}
        {tab === "tuner" && <Tuner />}
        {tab === "settings" && <SettingsView onChanged={refresh} />}
      </main>
    </div>
  );
}
