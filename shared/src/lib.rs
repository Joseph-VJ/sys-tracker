//! Shared types for the System Activity Tracker
//!
//! This crate contains common data structures used by both the daemon
//! and the Tauri frontend.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Metrics collected for a single process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessMetrics {
    pub id: Option<i64>,
    pub timestamp: DateTime<Utc>,
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub is_foreground: bool,
}

/// System-wide metrics snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub id: Option<i64>,
    pub timestamp: DateTime<Utc>,
    pub cpu_usage: f32,
    pub memory_used: u64,
    pub memory_total: u64,
    pub gpu_usage: Option<f32>,
    pub gpu_power_watts: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub cpu_temp_c: Option<f32>,
}

/// Summary of a process's resource usage over time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessSummary {
    pub name: String,
    pub total_cpu_seconds: f64,
    pub avg_memory_bytes: u64,
    pub peak_memory_bytes: u64,
    pub total_foreground_seconds: u64,
    pub last_seen: DateTime<Utc>,
}

/// A recorded session (from boot to shutdown)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: i64,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub is_active: bool,
}

/// Active window information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveWindow {
    pub timestamp: DateTime<Utc>,
    pub pid: u32,
    pub process_name: String,
    pub window_title: String,
}

/// Configuration for the daemon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfig {
    pub poll_interval_ms: u64,
    pub db_path: String,
    pub retention_days: u32,
    pub aggregate_after_hours: u32,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 1000,
            db_path: "system_tracker.db".to_string(),
            retention_days: 90,
            aggregate_after_hours: 24,
        }
    }
}

/// Application usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppUsageStats {
    pub name: String,
    pub icon_path: Option<String>,
    pub today_foreground_seconds: u64,
    pub today_cpu_percent_avg: f32,
    pub today_memory_avg_mb: f64,
    pub week_foreground_seconds: u64,
}

/// Power/energy statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerStats {
    pub timestamp: DateTime<Utc>,
    pub gpu_power_watts: Option<f32>,
    pub cpu_power_watts: Option<f32>,
    pub total_power_watts: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub cpu_temp_c: Option<f32>,
}

/// Time range for queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
