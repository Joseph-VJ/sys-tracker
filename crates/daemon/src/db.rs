//! Database operations for the system tracker daemon

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use shared::{ProcessMetrics, Session, SystemMetrics};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Database wrapper for thread-safe access
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Open or create the database at the specified path
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.initialize_schema()?;
        Ok(db)
    }

    /// Initialize database schema
    fn initialize_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute_batch(
            r#"
            -- Per-process snapshots (1 second granularity)
            CREATE TABLE IF NOT EXISTS process_metrics (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                pid INTEGER NOT NULL,
                name TEXT NOT NULL,
                cpu_percent REAL,
                memory_bytes INTEGER,
                disk_read_bytes INTEGER,
                disk_write_bytes INTEGER,
                is_foreground INTEGER DEFAULT 0
            );

            -- System-wide metrics
            CREATE TABLE IF NOT EXISTS system_metrics (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                cpu_usage REAL,
                memory_used INTEGER,
                memory_total INTEGER,
                gpu_usage REAL,
                gpu_power_watts REAL,
                gpu_temp_c REAL,
                cpu_temp_c REAL
            );

            -- Session tracking
            CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                start_time INTEGER NOT NULL,
                end_time INTEGER,
                is_active INTEGER DEFAULT 1
            );

            -- Active window history
            CREATE TABLE IF NOT EXISTS active_windows (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                pid INTEGER NOT NULL,
                process_name TEXT NOT NULL,
                window_title TEXT
            );

            -- Aggregated hourly data (for old data compression)
            CREATE TABLE IF NOT EXISTS hourly_process_stats (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                hour_timestamp INTEGER NOT NULL,
                name TEXT NOT NULL,
                avg_cpu_percent REAL,
                avg_memory_bytes INTEGER,
                total_foreground_seconds INTEGER,
                sample_count INTEGER
            );

            -- Indexes for fast queries
            CREATE INDEX IF NOT EXISTS idx_process_timestamp ON process_metrics(timestamp);
            CREATE INDEX IF NOT EXISTS idx_process_name ON process_metrics(name);
            CREATE INDEX IF NOT EXISTS idx_system_timestamp ON system_metrics(timestamp);
            CREATE INDEX IF NOT EXISTS idx_active_windows_timestamp ON active_windows(timestamp);
            CREATE INDEX IF NOT EXISTS idx_hourly_hour ON hourly_process_stats(hour_timestamp);
            "#,
        )?;

        Ok(())
    }

    /// Start a new session
    pub fn start_session(&self) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().timestamp();

        conn.execute(
            "INSERT INTO sessions (start_time, is_active) VALUES (?1, 1)",
            params![now],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// End the current active session
    pub fn end_session(&self, session_id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().timestamp();

        conn.execute(
            "UPDATE sessions SET end_time = ?1, is_active = 0 WHERE id = ?2",
            params![now, session_id],
        )?;

        Ok(())
    }

    /// Insert process metrics
    pub fn insert_process_metrics(&self, metrics: &[ProcessMetrics]) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare_cached(
            r#"INSERT INTO process_metrics 
               (timestamp, pid, name, cpu_percent, memory_bytes, disk_read_bytes, disk_write_bytes, is_foreground)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,
        )?;

        for m in metrics {
            stmt.execute(params![
                m.timestamp.timestamp(),
                m.pid,
                m.name,
                m.cpu_percent,
                m.memory_bytes,
                m.disk_read_bytes,
                m.disk_write_bytes,
                m.is_foreground as i32
            ])?;
        }

        Ok(())
    }

    /// Insert system metrics
    pub fn insert_system_metrics(&self, metrics: &SystemMetrics) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            r#"INSERT INTO system_metrics 
               (timestamp, cpu_usage, memory_used, memory_total, gpu_usage, gpu_power_watts, gpu_temp_c, cpu_temp_c)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,
            params![
                metrics.timestamp.timestamp(),
                metrics.cpu_usage,
                metrics.memory_used,
                metrics.memory_total,
                metrics.gpu_usage,
                metrics.gpu_power_watts,
                metrics.gpu_temp_c,
                metrics.cpu_temp_c
            ],
        )?;

        Ok(())
    }

    /// Insert active window info
    pub fn insert_active_window(
        &self,
        timestamp: DateTime<Utc>,
        pid: u32,
        process_name: &str,
        window_title: &str,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            r#"INSERT INTO active_windows (timestamp, pid, process_name, window_title)
               VALUES (?1, ?2, ?3, ?4)"#,
            params![timestamp.timestamp(), pid, process_name, window_title],
        )?;

        Ok(())
    }

    /// Get system metrics for a time range
    pub fn get_system_metrics(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<SystemMetrics>> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            r#"SELECT id, timestamp, cpu_usage, memory_used, memory_total, 
                      gpu_usage, gpu_power_watts, gpu_temp_c, cpu_temp_c
               FROM system_metrics 
               WHERE timestamp >= ?1 AND timestamp <= ?2
               ORDER BY timestamp ASC"#,
        )?;

        let metrics = stmt
            .query_map(params![start.timestamp(), end.timestamp()], |row| {
                Ok(SystemMetrics {
                    id: Some(row.get(0)?),
                    timestamp: DateTime::from_timestamp(row.get(1)?, 0)
                        .unwrap_or_else(Utc::now),
                    cpu_usage: row.get(2)?,
                    memory_used: row.get(3)?,
                    memory_total: row.get(4)?,
                    gpu_usage: row.get(5)?,
                    gpu_power_watts: row.get(6)?,
                    gpu_temp_c: row.get(7)?,
                    cpu_temp_c: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(metrics)
    }

    /// Get the latest system metrics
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
                        timestamp: DateTime::from_timestamp(row.get(1)?, 0)
                            .unwrap_or_else(Utc::now),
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
            .optional()?;

        Ok(result)
    }

    /// Get process metrics for a time range
    pub fn get_process_metrics(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        process_name: Option<&str>,
    ) -> Result<Vec<ProcessMetrics>> {
        let conn = self.conn.lock().unwrap();

        let query = if process_name.is_some() {
            r#"SELECT id, timestamp, pid, name, cpu_percent, memory_bytes, 
                      disk_read_bytes, disk_write_bytes, is_foreground
               FROM process_metrics 
               WHERE timestamp >= ?1 AND timestamp <= ?2 AND name = ?3
               ORDER BY timestamp ASC"#
        } else {
            r#"SELECT id, timestamp, pid, name, cpu_percent, memory_bytes, 
                      disk_read_bytes, disk_write_bytes, is_foreground
               FROM process_metrics 
               WHERE timestamp >= ?1 AND timestamp <= ?2
               ORDER BY timestamp ASC"#
        };

        let mut stmt = conn.prepare(query)?;

        let metrics = if let Some(name) = process_name {
            stmt.query_map(params![start.timestamp(), end.timestamp(), name], |row| {
                Self::row_to_process_metrics(row)
            })?
            .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map(params![start.timestamp(), end.timestamp()], |row| {
                Self::row_to_process_metrics(row)
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        Ok(metrics)
    }

    fn row_to_process_metrics(row: &rusqlite::Row) -> rusqlite::Result<ProcessMetrics> {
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
    }

    /// Delete data older than the specified number of days
    pub fn cleanup_old_data(&self, retention_days: u32) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let cutoff = Utc::now().timestamp() - (retention_days as i64 * 24 * 60 * 60);

        let mut total_deleted = 0;

        total_deleted +=
            conn.execute("DELETE FROM process_metrics WHERE timestamp < ?1", params![cutoff])?;

        total_deleted +=
            conn.execute("DELETE FROM system_metrics WHERE timestamp < ?1", params![cutoff])?;

        total_deleted +=
            conn.execute("DELETE FROM active_windows WHERE timestamp < ?1", params![cutoff])?;

        Ok(total_deleted)
    }

    /// Aggregate old data into hourly summaries
    pub fn aggregate_old_data(&self, hours_old: u32) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let cutoff = Utc::now().timestamp() - (hours_old as i64 * 60 * 60);

        // Aggregate process data by hour
        conn.execute(
            r#"INSERT INTO hourly_process_stats (hour_timestamp, name, avg_cpu_percent, avg_memory_bytes, total_foreground_seconds, sample_count)
               SELECT 
                   (timestamp / 3600) * 3600 as hour_ts,
                   name,
                   AVG(cpu_percent),
                   AVG(memory_bytes),
                   SUM(CASE WHEN is_foreground = 1 THEN 1 ELSE 0 END),
                   COUNT(*)
               FROM process_metrics
               WHERE timestamp < ?1
               GROUP BY hour_ts, name
               ON CONFLICT DO NOTHING"#,
            params![cutoff],
        )?;

        // Delete the detailed records that have been aggregated
        conn.execute(
            "DELETE FROM process_metrics WHERE timestamp < ?1",
            params![cutoff],
        )?;

        Ok(())
    }

    /// Get top processes by CPU usage
    pub fn get_top_processes_by_cpu(&self, limit: usize) -> Result<Vec<(String, f32, u64)>> {
        let conn = self.conn.lock().unwrap();
        let one_hour_ago = Utc::now().timestamp() - 3600;

        let mut stmt = conn.prepare(
            r#"SELECT name, AVG(cpu_percent) as avg_cpu, AVG(memory_bytes) as avg_mem
               FROM process_metrics
               WHERE timestamp >= ?1
               GROUP BY name
               ORDER BY avg_cpu DESC
               LIMIT ?2"#,
        )?;

        let results = stmt
            .query_map(params![one_hour_ago, limit as i64], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(results)
    }
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            conn: Arc::clone(&self.conn),
        }
    }
}
