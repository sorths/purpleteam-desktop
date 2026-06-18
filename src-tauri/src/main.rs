#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io,
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const MAX_PORTS_PER_RUN: usize = 1024;
const MAX_CONCURRENCY: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScopeEntry {
    target: String,
    owner: String,
    reason: String,
    added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScopeFile {
    version: u8,
    authorized_targets: Vec<ScopeEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PortResult {
    port: u16,
    state: String,
    latency_ms: Option<f64>,
    detail: String,
    resolved_addresses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScanSession {
    tool: String,
    kind: String,
    target: String,
    created_at: String,
    concurrency: usize,
    timeout_ms: u64,
    timeout_state: String,
    state_summary: HashMap<String, usize>,
    ports: Vec<PortResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScanRequest {
    target: String,
    ports: String,
    timeout_ms: u64,
    timeout_state: String,
    concurrency: usize,
    confirm_scope: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScanResponse {
    session_path: String,
    session: ScanSession,
}

fn data_dir() -> Result<PathBuf, String> {
    let base = std::env::current_dir().map_err(|err| err.to_string())?;
    Ok(base.join("pt_desktop_data"))
}

fn scope_path() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("pt_config").join("scope.json"))
}

fn sessions_dir() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("pt_sessions"))
}

fn ensure_dirs() -> Result<(), String> {
    fs::create_dir_all(data_dir()?.join("pt_config")).map_err(|err| err.to_string())?;
    fs::create_dir_all(sessions_dir()?).map_err(|err| err.to_string())?;
    Ok(())
}

fn now_text() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn load_scope_file() -> Result<ScopeFile, String> {
    ensure_dirs()?;
    let path = scope_path()?;
    if !path.exists() {
        return Ok(ScopeFile {
            version: 1,
            authorized_targets: vec![],
        });
    }
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

fn save_scope_file(scope: &ScopeFile) -> Result<(), String> {
    ensure_dirs()?;
    let text = serde_json::to_string_pretty(scope).map_err(|err| err.to_string())?;
    fs::write(scope_path()?, text).map_err(|err| err.to_string())
}

fn is_target_in_scope(target: &str, scope: &ScopeFile) -> bool {
    scope
        .authorized_targets
        .iter()
        .any(|entry| entry.target.trim().eq_ignore_ascii_case(target.trim()))
}

fn parse_ports(value: &str) -> Result<Vec<u16>, String> {
    let mut ports = Vec::new();
    let mut seen = HashSet::new();

    for item in value.split(',').map(str::trim).filter(|item| !item.is_empty()) {
        if let Some((start, end)) = item.split_once('-') {
            let start_port = start.trim().parse::<u16>().map_err(|_| format!("Invalid port range: {item}"))?;
            let end_port = end.trim().parse::<u16>().map_err(|_| format!("Invalid port range: {item}"))?;
            if start_port > end_port {
                return Err(format!("Invalid port range: {item}"));
            }
            for port in start_port..=end_port {
                if seen.insert(port) {
                    ports.push(port);
                }
            }
        } else {
            let port = item.parse::<u16>().map_err(|_| format!("Invalid port: {item}"))?;
            if seen.insert(port) {
                ports.push(port);
            }
        }
    }

    if ports.is_empty() {
        return Err("At least one port is required".to_string());
    }
    if ports.len() > MAX_PORTS_PER_RUN {
        return Err(format!("Too many ports. Maximum allowed per run: {MAX_PORTS_PER_RUN}"));
    }
    Ok(ports)
}

fn resolve_target(target: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    (target, port)
        .to_socket_addrs()
        .map(|iter| iter.collect::<Vec<_>>())
        .map_err(|err| err.to_string())
}

fn classify_error(err: &io::Error, timeout_state: &str) -> (String, String) {
    match err.kind() {
        io::ErrorKind::ConnectionRefused => (
            "connection_refused".to_string(),
            "Remote host actively refused the TCP connection.".to_string(),
        ),
        io::ErrorKind::TimedOut => (
            timeout_state.to_string(),
            format!("Connection attempt reached timeout; recorded as {timeout_state}."),
        ),
        io::ErrorKind::AddrNotAvailable | io::ErrorKind::NetworkUnreachable | io::ErrorKind::HostUnreachable => (
            "host_unreachable".to_string(),
            "Network stack reported the host or network is unreachable.".to_string(),
        ),
        _ => (
            "closed".to_string(),
            format!("Connection failed without a more specific signal: {err}"),
        ),
    }
}

fn scan_port(target: String, port: u16, timeout: Duration, timeout_state: String) -> PortResult {
    let addresses = match resolve_target(&target, port) {
        Ok(addresses) if !addresses.is_empty() => addresses,
        Ok(_) => {
            return PortResult {
                port,
                state: "dns_failed".to_string(),
                latency_ms: None,
                detail: "DNS resolved no usable addresses.".to_string(),
                resolved_addresses: vec![],
            }
        }
        Err(err) => {
            return PortResult {
                port,
                state: "dns_failed".to_string(),
                latency_ms: None,
                detail: err,
                resolved_addresses: vec![],
            }
        }
    };

    let started = Instant::now();
    let mut last_error: Option<io::Error> = None;
    for address in &addresses {
        match TcpStream::connect_timeout(address, timeout) {
            Ok(_) => {
                return PortResult {
                    port,
                    state: "open".to_string(),
                    latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
                    detail: "TCP connection succeeded.".to_string(),
                    resolved_addresses: addresses.iter().map(ToString::to_string).collect(),
                };
            }
            Err(err) => last_error = Some(err),
        }
    }

    let (state, detail) = last_error
        .as_ref()
        .map(|err| classify_error(err, &timeout_state))
        .unwrap_or_else(|| ("closed".to_string(), "Connection failed.".to_string()));
    PortResult {
        port,
        state,
        latency_ms: None,
        detail,
        resolved_addresses: addresses.iter().map(ToString::to_string).collect(),
    }
}

fn write_session(session: &ScanSession) -> Result<PathBuf, String> {
    ensure_dirs()?;
    let name = Local::now().format("%Y%m%d_%H%M%S_recon.json").to_string();
    let path = sessions_dir()?.join(name);
    let text = serde_json::to_string_pretty(session).map_err(|err| err.to_string())?;
    fs::write(&path, text).map_err(|err| err.to_string())?;
    Ok(path)
}

#[tauri::command]
fn list_scope() -> Result<Vec<ScopeEntry>, String> {
    Ok(load_scope_file()?.authorized_targets)
}

#[tauri::command]
fn add_scope(target: String, owner: String, reason: String) -> Result<Vec<ScopeEntry>, String> {
    let mut scope = load_scope_file()?;
    if !is_target_in_scope(&target, &scope) {
        scope.authorized_targets.push(ScopeEntry {
            target,
            owner,
            reason,
            added_at: now_text(),
        });
        save_scope_file(&scope)?;
    }
    Ok(scope.authorized_targets)
}

#[tauri::command]
fn run_scan(request: ScanRequest) -> Result<ScanResponse, String> {
    if !request.confirm_scope {
        return Err("Scope confirmation is required.".to_string());
    }

    let scope = load_scope_file()?;
    if !is_target_in_scope(&request.target, &scope) {
        return Err("Target is not registered in authorized scope.".to_string());
    }

    let timeout_state = request.timeout_state.trim().to_lowercase();
    if timeout_state != "timeout" && timeout_state != "filtered" {
        return Err("timeout_state must be timeout or filtered.".to_string());
    }

    let ports = parse_ports(&request.ports)?;
    let concurrency = request.concurrency.clamp(1, MAX_CONCURRENCY).min(ports.len());
    let timeout = Duration::from_millis(request.timeout_ms.clamp(200, 5000));
    let (tx, rx) = mpsc::channel();

    for chunk in ports.chunks(concurrency) {
        let mut handles = Vec::new();
        for port in chunk.iter().copied() {
            let tx = tx.clone();
            let target = request.target.clone();
            let timeout_state = timeout_state.clone();
            handles.push(thread::spawn(move || {
                let _ = tx.send(scan_port(target, port, timeout, timeout_state));
            }));
        }
        for handle in handles {
            let _ = handle.join();
        }
    }
    drop(tx);

    let mut rows: Vec<PortResult> = rx.into_iter().collect();
    rows.sort_by_key(|row| row.port);

    let mut summary = HashMap::new();
    for row in &rows {
        *summary.entry(row.state.clone()).or_insert(0) += 1;
    }

    let session = ScanSession {
        tool: "purpleteam-desktop".to_string(),
        kind: "recon".to_string(),
        target: request.target,
        created_at: now_text(),
        concurrency,
        timeout_ms: timeout.as_millis() as u64,
        timeout_state,
        state_summary: summary,
        ports: rows,
    };
    let path = write_session(&session)?;
    Ok(ScanResponse {
        session_path: path.to_string_lossy().to_string(),
        session,
    })
}

#[tauri::command]
fn list_sessions() -> Result<Vec<String>, String> {
    ensure_dirs()?;
    let mut files = fs::read_dir(sessions_dir()?)
        .map_err(|err| err.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .collect::<Vec<_>>();
    files.sort_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok());
    files.reverse();
    Ok(files.into_iter().map(|path| path.to_string_lossy().to_string()).collect())
}

#[tauri::command]
fn read_session(path: String) -> Result<ScanSession, String> {
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_report(path: String) -> Result<String, String> {
    let session = read_session(path.clone())?;
    let source = Path::new(&path);
    let report_path = source.with_extension("md");
    let mut lines = vec![
        "# PurpleTeam Desktop Report".to_string(),
        String::new(),
        format!("- Target: `{}`", session.target),
        format!("- Created: `{}`", session.created_at),
        format!("- Concurrency: `{}`", session.concurrency),
        format!("- Timeout: `{} ms`", session.timeout_ms),
        String::new(),
        "## State Summary".to_string(),
        String::new(),
    ];

    let mut states = session.state_summary.iter().collect::<Vec<_>>();
    states.sort_by_key(|(state, _)| state.as_str());
    for (state, count) in states {
        lines.push(format!("- `{state}`: `{count}`"));
    }

    lines.push(String::new());
    lines.push("## Port Details".to_string());
    lines.push(String::new());
    for row in &session.ports {
        lines.push(format!("- TCP/{}: `{}` - {}", row.port, row.state, row.detail));
    }

    fs::write(&report_path, lines.join("\n")).map_err(|err| err.to_string())?;
    Ok(report_path.to_string_lossy().to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_scope,
            add_scope,
            run_scan,
            list_sessions,
            read_session,
            create_report
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
