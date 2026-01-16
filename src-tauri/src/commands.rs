//! Tauri commands for the System Activity Tracker
//!
//! These commands are called from the React frontend via IPC.

use crate::db::{AppDatabase, DatabaseStats};
use chrono::{DateTime, Utc};
use shared::{AppUsageStats, PowerStats, ProcessMetrics, ProcessSummary, Session, SystemMetrics};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use std::sync::Mutex;
use tauri::State;

/// Application state shared across commands
pub struct AppState {
    pub db: Option<AppDatabase>,
    pub system: Mutex<System>,
}

impl AppState {
    pub fn new() -> Self {
        let db = AppDatabase::open().ok();
        let system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );

        Self {
            db,
            system: Mutex::new(system),
        }
    }
}

#[tauri::command]
pub fn get_processes(state: State<AppState>) -> Result<Vec<ProcessMetrics>, String> {
    let mut system = state.system.lock().map_err(|e| e.to_string())?;
    system.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_disk_usage(),
    );

    let processes = system.processes()
        .iter()
        .map(|(pid, proc)| {
            let disk_usage = proc.disk_usage();
            ProcessMetrics {
                id: None,
                timestamp: Utc::now(),
                pid: pid.as_u32(),
                name: proc.name().to_string_lossy().into_owned(),
                cpu_percent: proc.cpu_usage(),
                memory_bytes: proc.memory(),
                disk_read_bytes: disk_usage.read_bytes,
                disk_write_bytes: disk_usage.written_bytes,
                is_foreground: false, // Cannot easily determine from simple list
            }
        })
        .collect();

    Ok(processes)
}

/// Get current system metrics (real-time from sysinfo, not database)
#[tauri::command]
pub fn get_current_metrics(state: State<AppState>) -> Result<CurrentMetrics, String> {
    let mut system = state.system.lock().map_err(|e| e.to_string())?;
    system.refresh_cpu_all();
    system.refresh_memory();

    Ok(CurrentMetrics {
        cpu_usage: system.global_cpu_usage(),
        memory_used: system.used_memory(),
        memory_total: system.total_memory(),
        cpu_count: system.cpus().len(),
    })
}

#[derive(serde::Serialize)]
pub struct CurrentMetrics {
    pub cpu_usage: f32,
    pub memory_used: u64,
    pub memory_total: u64,
    pub cpu_count: usize,
}

/// Get real-time metrics from database (last minute)
#[tauri::command]
pub fn get_realtime_metrics(state: State<AppState>) -> Result<Vec<SystemMetrics>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_realtime_metrics().map_err(|e| e.to_string())
}

/// Get latest system metrics from database
#[tauri::command]
pub fn get_latest_system_metrics(state: State<AppState>) -> Result<Option<SystemMetrics>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_latest_system_metrics().map_err(|e| e.to_string())
}

/// Get top processes by resource usage
#[tauri::command]
pub fn get_top_processes(state: State<AppState>, limit: usize) -> Result<Vec<ProcessSummary>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_top_processes(limit).map_err(|e| e.to_string())
}

/// Get app usage statistics for today
#[tauri::command]
pub fn get_app_usage(state: State<AppState>) -> Result<Vec<AppUsageStats>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_app_usage_today().map_err(|e| e.to_string())
}

/// Get power statistics
#[tauri::command]
pub fn get_power_stats(state: State<AppState>, hours: u32) -> Result<Vec<PowerStats>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_power_stats(hours).map_err(|e| e.to_string())
}

/// Get session history
#[tauri::command]
pub fn get_sessions(state: State<AppState>, limit: usize) -> Result<Vec<Session>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_sessions(limit).map_err(|e| e.to_string())
}

/// Get process history for a specific app
#[tauri::command]
pub fn get_process_history(
    state: State<AppState>,
    process_name: String,
    hours: u32,
) -> Result<Vec<ProcessMetrics>, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_process_history(&process_name, hours)
        .map_err(|e| e.to_string())
}

/// Export data to CSV
#[tauri::command]
pub fn export_to_csv(state: State<AppState>, path: String, hours: u32) -> Result<usize, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.export_to_csv(&path, hours).map_err(|e| e.to_string())
}

/// Get database statistics
#[tauri::command]
pub fn get_database_stats(state: State<AppState>) -> Result<DatabaseStats, String> {
    let db = state.db.as_ref().ok_or("Database not available")?;
    db.get_stats().map_err(|e| e.to_string())
}

/// Check if daemon is running (database has recent data)
#[tauri::command]
pub fn is_daemon_running(state: State<AppState>) -> bool {
    if let Some(db) = &state.db {
        if let Ok(Some(latest)) = db.get_latest_system_metrics() {
            let age = Utc::now() - latest.timestamp;
            return age.num_seconds() < 10;
        }
    }
    false
}

/// Get daemon status
#[tauri::command]
pub fn get_daemon_status(state: State<AppState>) -> DaemonStatus {
    let db_connected = state.db.is_some();
    let daemon_active = is_daemon_running(state.clone());
    
    let last_update = if let Some(db) = &state.db {
        db.get_latest_system_metrics()
            .ok()
            .flatten()
            .map(|m| m.timestamp)
    } else {
        None
    };

    DaemonStatus {
        db_connected,
        daemon_active,
        last_update,
    }
}

#[derive(serde::Serialize)]
pub struct DaemonStatus {
    pub db_connected: bool,
    pub daemon_active: bool,
    pub last_update: Option<DateTime<Utc>>,
}
