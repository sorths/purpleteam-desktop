import { invoke } from "@tauri-apps/api/core";
import {
  Activity,
  CheckCircle2,
  FileText,
  FolderSearch,
  Play,
  Plus,
  RefreshCw,
  ShieldCheck,
  SlidersHorizontal
} from "lucide-react";
import { FormEvent, useEffect, useMemo, useState } from "react";

type ScopeEntry = {
  target: string;
  owner: string;
  reason: string;
  added_at: string;
};

type PortResult = {
  port: number;
  state: string;
  latency_ms: number | null;
  detail: string;
  resolved_addresses: string[];
};

type ScanSession = {
  tool: string;
  kind: string;
  target: string;
  created_at: string;
  concurrency: number;
  timeout_ms: number;
  timeout_state: string;
  state_summary: Record<string, number>;
  ports: PortResult[];
};

type ScanResponse = {
  session_path: string;
  session: ScanSession;
};

const stateOrder = [
  "open",
  "connection_refused",
  "closed",
  "filtered",
  "timeout",
  "host_unreachable",
  "dns_failed"
];

const stateLabels: Record<string, string> = {
  open: "Open",
  connection_refused: "Refused",
  closed: "Closed",
  filtered: "Filtered",
  timeout: "Timeout",
  host_unreachable: "Unreachable",
  dns_failed: "DNS failed"
};

function stateClass(state: string) {
  return `state state-${state.replace(/_/g, "-")}`;
}

export function App() {
  const [scope, setScope] = useState<ScopeEntry[]>([]);
  const [sessions, setSessions] = useState<string[]>([]);
  const [selectedTarget, setSelectedTarget] = useState("");
  const [target, setTarget] = useState("");
  const [owner, setOwner] = useState("");
  const [reason, setReason] = useState("authorized security validation");
  const [ports, setPorts] = useState("22,80,443,445,3389,8000-8100");
  const [timeoutMs, setTimeoutMs] = useState(1000);
  const [timeoutState, setTimeoutState] = useState("timeout");
  const [concurrency, setConcurrency] = useState(20);
  const [confirmScope, setConfirmScope] = useState(true);
  const [scan, setScan] = useState<ScanResponse | null>(null);
  const [selectedSession, setSelectedSession] = useState("");
  const [status, setStatus] = useState("Ready");
  const [busy, setBusy] = useState(false);

  async function refreshAll() {
    const [scopeItems, sessionItems] = await Promise.all([
      invoke<ScopeEntry[]>("list_scope"),
      invoke<string[]>("list_sessions")
    ]);
    setScope(scopeItems);
    setSessions(sessionItems);
    if (!selectedTarget && scopeItems.length > 0) {
      setSelectedTarget(scopeItems[0].target);
    }
  }

  useEffect(() => {
    refreshAll().catch((error) => setStatus(String(error)));
  }, []);

  const rows = scan?.session.ports ?? [];
  const summary = useMemo(() => {
    const source = scan?.session.state_summary ?? {};
    return stateOrder.map((state) => ({ state, count: source[state] ?? 0 })).filter((item) => item.count > 0);
  }, [scan]);

  async function addScopeItem(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setStatus("Adding authorized scope...");
    try {
      const nextScope = await invoke<ScopeEntry[]>("add_scope", { target, owner, reason });
      setScope(nextScope);
      setSelectedTarget(target);
      setTarget("");
      setOwner("");
      setStatus("Scope updated");
    } catch (error) {
      setStatus(String(error));
    } finally {
      setBusy(false);
    }
  }

  async function runScan() {
    setBusy(true);
    setStatus("Scanning authorized target...");
    try {
      const response = await invoke<ScanResponse>("run_scan", {
        request: {
          target: selectedTarget,
          ports,
          timeout_ms: timeoutMs,
          timeout_state: timeoutState,
          concurrency,
          confirm_scope: confirmScope
        }
      });
      setScan(response);
      setSelectedSession(response.session_path);
      setStatus(`Scan complete: ${response.session_path}`);
      await refreshAll();
    } catch (error) {
      setStatus(String(error));
    } finally {
      setBusy(false);
    }
  }

  async function loadSession(path: string) {
    setBusy(true);
    setStatus("Loading session...");
    try {
      const session = await invoke<ScanSession>("read_session", { path });
      setScan({ session_path: path, session });
      setSelectedSession(path);
      setStatus("Session loaded");
    } catch (error) {
      setStatus(String(error));
    } finally {
      setBusy(false);
    }
  }

  async function createReport() {
    if (!selectedSession) return;
    setBusy(true);
    setStatus("Creating report...");
    try {
      const path = await invoke<string>("create_report", { path: selectedSession });
      setStatus(`Report written: ${path}`);
    } catch (error) {
      setStatus(String(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <ShieldCheck size={26} />
          <div>
            <h1>PurpleTeam</h1>
            <p>Authorized desktop validation</p>
          </div>
        </div>

        <nav className="nav-list">
          <a href="#scope"><FolderSearch size={17} /> Scope</a>
          <a href="#scan"><Activity size={17} /> Scan</a>
          <a href="#results"><SlidersHorizontal size={17} /> Results</a>
          <a href="#reports"><FileText size={17} /> Reports</a>
        </nav>

        <div className="policy-box">
          <CheckCircle2 size={18} />
          <span>Scope confirmation is required before every scan.</span>
        </div>
      </aside>

      <section className="workspace">
        <header className="topbar">
          <div>
            <h2>Exposure Check Console</h2>
            <p>{status}</p>
          </div>
          <button className="icon-button" onClick={() => refreshAll()} disabled={busy} title="Refresh">
            <RefreshCw size={18} />
          </button>
        </header>

        <section className="grid two" id="scope">
          <div className="panel">
            <div className="panel-heading">
              <h3>Authorized Scope</h3>
              <span>{scope.length} targets</span>
            </div>
            <div className="scope-list">
              {scope.length === 0 && <div className="empty">Add an owned or explicitly approved target.</div>}
              {scope.map((item) => (
                <button
                  key={`${item.target}-${item.added_at}`}
                  className={selectedTarget === item.target ? "scope-row active" : "scope-row"}
                  onClick={() => setSelectedTarget(item.target)}
                >
                  <strong>{item.target}</strong>
                  <span>{item.owner}</span>
                </button>
              ))}
            </div>
          </div>

          <form className="panel" onSubmit={addScopeItem}>
            <div className="panel-heading">
              <h3>Add Scope</h3>
              <Plus size={18} />
            </div>
            <label>
              Target
              <input value={target} onChange={(event) => setTarget(event.target.value)} placeholder="192.168.56.10" required />
            </label>
            <label>
              Owner
              <input value={owner} onChange={(event) => setOwner(event.target.value)} placeholder="lab / security team" required />
            </label>
            <label>
              Reason
              <input value={reason} onChange={(event) => setReason(event.target.value)} required />
            </label>
            <button className="primary" disabled={busy || !target || !owner}>
              <Plus size={17} /> Add target
            </button>
          </form>
        </section>

        <section className="panel" id="scan">
          <div className="panel-heading">
            <h3>Scan Control</h3>
            <span>Parallel by default</span>
          </div>
          <div className="scan-grid">
            <label>
              Target
              <select value={selectedTarget} onChange={(event) => setSelectedTarget(event.target.value)}>
                <option value="">Select target</option>
                {scope.map((item) => <option key={item.target} value={item.target}>{item.target}</option>)}
              </select>
            </label>
            <label>
              Ports
              <input value={ports} onChange={(event) => setPorts(event.target.value)} />
            </label>
            <label>
              Timeout
              <input type="number" min={200} max={5000} step={100} value={timeoutMs} onChange={(event) => setTimeoutMs(Number(event.target.value))} />
            </label>
            <label>
              Concurrency
              <input type="number" min={1} max={128} value={concurrency} onChange={(event) => setConcurrency(Number(event.target.value))} />
            </label>
            <label>
              Timeout state
              <select value={timeoutState} onChange={(event) => setTimeoutState(event.target.value)}>
                <option value="timeout">timeout</option>
                <option value="filtered">filtered</option>
              </select>
            </label>
            <label className="check-row">
              <input type="checkbox" checked={confirmScope} onChange={(event) => setConfirmScope(event.target.checked)} />
              Authorized target confirmed
            </label>
          </div>
          <button className="primary run" onClick={runScan} disabled={busy || !selectedTarget}>
            <Play size={18} /> Run scan
          </button>
        </section>

        <section className="panel" id="results">
          <div className="panel-heading">
            <h3>Results</h3>
            <span>{scan ? scan.session.created_at : "No scan loaded"}</span>
          </div>
          <div className="summary-strip">
            {summary.length === 0 && <div className="empty">Run or load a scan to see state counts.</div>}
            {summary.map((item) => (
              <div className="metric" key={item.state}>
                <span className={stateClass(item.state)}>{stateLabels[item.state] ?? item.state}</span>
                <strong>{item.count}</strong>
              </div>
            ))}
          </div>
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Port</th>
                  <th>State</th>
                  <th>Latency</th>
                  <th>Detail</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((row) => (
                  <tr key={row.port}>
                    <td>{row.port}</td>
                    <td><span className={stateClass(row.state)}>{stateLabels[row.state] ?? row.state}</span></td>
                    <td>{row.latency_ms ? `${row.latency_ms.toFixed(1)} ms` : "-"}</td>
                    <td>{row.detail}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section className="panel" id="reports">
          <div className="panel-heading">
            <h3>Reports</h3>
            <button className="secondary" onClick={createReport} disabled={!selectedSession || busy}>
              <FileText size={16} /> Markdown
            </button>
          </div>
          <div className="session-list">
            {sessions.length === 0 && <div className="empty">No saved sessions yet.</div>}
            {sessions.map((path) => (
              <button
                key={path}
                className={selectedSession === path ? "session-row active" : "session-row"}
                onClick={() => loadSession(path)}
              >
                <span>{path.split(/[\\/]/).pop()}</span>
                <small>{path}</small>
              </button>
            ))}
          </div>
        </section>
      </section>
    </main>
  );
}
