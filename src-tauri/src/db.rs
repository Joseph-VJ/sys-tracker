//! Database operations for the Tauri frontend
//!
//! Provides read-only access to the metrics database for displaying
//! historical data in the GUI.

use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, Connection};
use shared::{AppUsageStats, PowerStats, ProcessMetrics, ProcessSummary, Session, SystemMetrics};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Read-only database wrapper for the GUI
pub struct AppDatabase {
    conn: Arc<Mutex<Connection>>,
}

impl AppDatabase {
    /// Open the database (read-only mode)
    pub fn open() -> Result<Self> {
        let db_path = get_db_path()?;

        if !db_path.exists() {
            anyhow::bail!("Database not found. Please ensure the daemon is running.");
        }

        let conn = Connection::open_with_flags(
            &db_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Get real-time system metrics (last minute)
    pub fn get_realtime_metrics(&self) -> Result<Vec<SystemMetrics>> {
        let conn = self.conn.lock().unwrap();
        let one_min_ago = Utc::now().timestamp() - 60;

        let mut stmt = conn.prepare(
            r#"SELECT id, timestamp, cpu_usage, memory_used, memory_total,
                      gpu_usage, gpu_power_watts, gpu_temp_c, cpu_temp_c
               FROM system_metrics 
               WHERE timestamp >= ?1
               ORDER BY timestamp DESC
               LIMIT 60"#,
        )?;

        let metrics = stmt
            .query_map(params![one_min_ago], |row| {
                Ok(SystemMetrics {
                    id: Some(row.get(0)?),
                    timestamp: DateTime::from_timestamp(row.get(1)?, 0).unwrap_or_else(Utc::now),
                    cpu_usage: row.get(2)?,
                    memory_used: row.get(3)?,
                    memory_total: row.get(4)?,
                    gpu_usage: row.get(5)?,
                    gpu_power_watts: row.get(6)?,
                    gpu_temp_c: row.get(7)?,
                    cpu_temp_c: row.get(8)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(metrics)
    }

    /// Get latest system metrics
    pub fn get_latest_system_metrics(&self) -> Result<Option<SystemMetrics>> {
        let conn = self.conn.lock().unwrap();

        let result = conn
            .query_row(
                r#"SELECT id, timestamp, cpu_usage, memory_used, memory_total,
                          gpu_usage, gpu_power_watts, gpu_temp_c, cpu_temp_c
                   FROM system_metrics 
                   ORDER BY timestamp DESC LIMIT 1"#,
                [],
                |row| {
                    Ok(SystemMetrics {
                        id: Some(row.get(0)?),
                        timestamp: DateTime::from_timestamp(row.get(1)?, 0).unwrap_or_else(Utc::now),
                        cpu_usage: row.get(2)?,
                        memory_used: row.get(3)?,
                        memory_total: row.get(4)?,
                        gpu_usage: row.get(5)?,
                        gpu_power_watts: row.get(6)?,
                        gpu_temp_c: row.get(7)?,
                        cpu_temp_c: row.get(8)?,
                    })
                },
            )
            .ok();

        Ok(result)
    }

    /// Get top processes by resource usage
    pub fn get_top_processes(&self, limit: usize) -> Result<Vec<ProcessSummary>> {
        let conn = self.conn.lock().unwrap();
        let one_hour_ago = Utc::now().timestamp() - 3600;

        let mut stmt = conn.prepare(
            r#"SELECT 
                   name,
                   SUM(cpu_percent) / COUNT(*) as total_cpu,
                   AVG(memory_bytes) as avg_mem,
                   MAX(memory_bytes) as peak_mem,
                   SUM(CASE WHEN is_foreground = 1 THEN 1 ELSE 0 END) as fg_secs,
                   MAX(timestamp) as last_seen
               FROM process_metrics
               WHERE timestamp >= ?1
               GROUP BY name
               ORDER BY total_cpu DESC
               LIMIT ?2"#,
        )?;

        let summaries = stmt
            .query_map(params![one_hour_ago, limit as i64], |row| {
                Ok(ProcessSummary {
                    name: row.get(0)?,
                    total_cpu_seconds: row.get(1)?,
                    avg_memory_bytes: row.get(2)?,
                    peak_memory_bytes: row.get(3)?,
                    total_foreground_seconds: row.get(4)?,
                    last_seen: DateTime::from_timestamp(row.get(5)?, 0).unwrap_or_else(Utc::now),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(summaries)
    }

    /// Get app usage statistics for today
    pub fn get_app_usage_today(&self) -> Result<Vec<AppUsageStats>> {
        let conn = self.conn.lock().unwrap();
        let today_start = Utc::now()
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp();
        let week_start = (Utc::now() - Duration::days(7)).timestamp();

        let mut stmt = conn.prepare(
            r#"SELECT 
                   name,
                   SUM(CASE WHEN timestamp >= ?1 AND is_foreground = 1 THEN 1 ELSE 0 END) as today_fg,
                   AVG(CASE WHEN timestamp >= ?1 THEN cpu_percent ELSE NULL END) as today_cpu,
                   AVG(CASE WHEN timestamp >= ?1 THEN memory_bytes ELSE NULL END) as today_mem,
                   SUM(CASE WHEN timestamp >= ?2 AND is_foreground = 1 THEN 1 ELSE 0 END) as week_fg
               FROM process_metrics
               WHERE timestamp >= ?2
               GROUP BY name
               HAVING today_fg > 0 OR week_fg > 0
               ORDER BY today_fg DESC
               LIMIT 20"#,
        )?;

        let stats = stmt
            .query_map(params![today_start, week_start], |row| {
                let avg_mem: f64 = row.get::<_, Option<f64>>(3)?.unwrap_or(0.0);
                Ok(AppUsageStats {
                    name: row.get(0)?,
                    icon_path: None,
                    today_foreground_seconds: row.get(1)?,
                    today_cpu_percent_avg: row.get::<_, Option<f32>>(2)?.unwrap_or(0.0),
                    today_memory_avg_mb: avg_mem / 1024.0 / 1024.0,
                    week_foreground_seconds: row.get(4)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(stats)
    }

    /// Get power statistics for a time range
    pub fn get_power_stats(&self, hours: u32) -> Result<Vec<PowerStats>> {
        let conn = self.conn.lock().unwrap();
        let start_time = Utc::now().timestamp() - (hours as i64 * 3600);

        let mut stmt = conn.prepare(
            r#"SELECT timestamp, gpu_power_watts, cpu_temp_c, gpu_temp_c
               FROM system_metrics
               WHERE timestamp >= ?1
               ORDER BY timestamp ASC"#,
        )?;

        let stats = stmt
            .query_map(params![start_time], |row| {
                Ok(PowerStats {
                    timestamp: DateTime::from_timestamp(row.get(0)?, 0).unwrap_or_else(Utc::now),
                    gpu_power_watts: row.get(1)?,
                    cpu_power_watts: None, // Not directly available
                    total_power_watts: row.get::<_, Option<f32>>(1)?,
                    gpu_temp_c: row.get(3)?,
                    cpu_temp_c: row.get(2)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(stats)
    }

    /// Get all sessions
    pub fn get_sessions(&self, limit: usize) -> Result<Vec<Session>> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            r#"SELECT id, start_time, end_time, is_active
               FROM sessions
               ORDER BY start_time DESC
               LIMIT ?1"#,
        )?;

        let sessions = stmt
            .query_map(params![limit as i64], |row| {
                Ok(Session {
                    id: row.get(0)?,
                    start_time: DateTime::from_timestamp(row.get(1)?, 0).unwrap_or_else(Utc::now),
                    end_time: row
                        .get::<_, Option<i64>>(2)?
                        .and_then(|t| DateTime::from_timestamp(t, 0)),
                    is_active: row.get::<_, i32>(3)? != 0,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(sessions)
    }

    /// Get process metrics for a specific process
    pub fn get_process_history(
        &self,
        process_name: &str,
        hours: u32,
    ) -> Result<Vec<ProcessMetrics>> {
        let conn = self.conn.lock().unwrap();
        let start_time = Utc::now().timestamp() - (hours as i64 * 3600);

        let mut stmt = conn.prepare(
            r#"SELECT id, timestamp, pid, name, cpu_percent, memory_bytes,
                      disk_read_bytes, disk_write_bytes, is_foreground
               FROM process_metrics
               WHERE name = ?1 AND timestamp >= ?2
               ORDER BY timestamp ASC"#,
        )?;

        let metrics = stmt
            .query_map(params![process_name, start_time], |row| {
                Ok(ProcessMetrics {
                    id: Some(row.get(0)?),
                    timestamp: DateTime::from_timestamp(row.get(1)?, 0).unwrap_or_else(Utc::now),
                    pid: row.get(2)?,
                    name: row.get(3)?,
                    cpu_percent: row.get(4)?,
                    memory_bytes: row.get(5)?,
                    disk_read_bytes: row.get(6)?,
                    disk_write_bytes: row.get(7)?,
                    is_foreground: row.get::<_, i32>(8)? != 0,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(metrics)
    }

    /// Export data to CSV
    pub fn export_to_csv(&self, path: &str, hours: u32) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let start_time = Utc::now().timestamp() - (hours as i64 * 3600);

        let mut stmt = conn.prepare(
            r#"SELECT timestamp, name, cpu_percent, memory_bytes, is_foreground
               FROM process_metrics
               WHERE timestamp >= ?1
               ORDER BY timestamp ASC"#,
        )?;

        let mut file = std::fs::File::create(path)?;
        use std::io::Write;

        writeln!(file, "timestamp,name,cpu_percent,memory_bytes,is_foreground")?;

        let mut count = 0;
        let rows = stmt.query_map(params![start_time], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, f32>(2)?,
                row.get::<_, u64>(3)?,
                row.get::<_, i32>(4)?,
            ))
        })?;

        for row in rows.flatten() {
            writeln!(file, "{},{},{},{},{}", row.0, row.1, row.2, row.3, row.4)?;
            count += 1;
        }

        Ok(count)
    }

    /// Check database health
    pub fn get_stats(&self) -> Result<DatabaseStats> {
        let conn = self.conn.lock().unwrap();

        let process_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM process_metrics", [], |r| r.get(0))?;
        let system_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM system_metrics", [], |r| r.get(0))?;
        let session_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get(0))?;

        let oldest_timestamp: Option<i64> = conn
            .query_row(
                "SELECT MIN(timestamp) FROM process_metrics",
                [],
                |r| r.get(0),
            )
            .ok();

        Ok(DatabaseStats {
            process_records: process_count as u64,
            system_records: system_count as u64,
            session_count: session_count as u64,
            oldest_record: oldest_timestamp.and_then(|t| DateTime::from_timestamp(t, 0)),
        })
    }
}

impl Clone for AppDatabase {
    fn clone(&self) -> Self {
        Self {
            conn: Arc::clone(&self.conn),
        }
    }
}

/// Database statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct DatabaseStats {
    pub process_records: u64,
    pub system_records: u64,
    pub session_count: u64,
    pub oldest_record: Option<DateTime<Utc>>,
}

/// Get the database path
fn get_db_path() -> Result<PathBuf> {
    let app_data = dirs::data_local_dir()
        .context("Failed to get local data directory")?
        .join("SystemTracker");

    Ok(app_data.join("system_tracker.db"))
}
