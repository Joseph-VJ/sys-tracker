//! System Activity Tracker Daemon
//!
//! A background service that collects and stores system metrics including:
//! - Per-process CPU, memory, and disk I/O usage
//! - Active window tracking
//! - System-wide resource utilization
//! - GPU power and temperature (optional NVIDIA support)

mod collectors;
mod db;

use anyhow::{Context, Result};
use chrono::Utc;
use collectors::{process::ProcessCollector, system::SystemCollector, window::WindowTracker, gpu::GpuCollector};
use db::Database;
use shared::DaemonConfig;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use tracing::{error, info, warn};

/// Main daemon state
struct Daemon {
    db: Database,
    config: DaemonConfig,
    process_collector: ProcessCollector,
    system_collector: SystemCollector,
    window_tracker: WindowTracker,
    gpu_collector: GpuCollector,
    session_id: i64,
}

impl Daemon {
    fn new(config: DaemonConfig) -> Result<Self> {
        let db_path = get_db_path(&config.db_path)?;
        info!("Opening database at: {}", db_path.display());

        let db = Database::open(&db_path).context("Failed to open database")?;
        let session_id = db.start_session().context("Failed to start session")?;

        info!("Started new session: {}", session_id);

        Ok(Self {
            db,
            config,
            process_collector: ProcessCollector::new(),
            system_collector: SystemCollector::new(),
            window_tracker: WindowTracker::new(),
            gpu_collector: GpuCollector::new(),
            session_id,
        })
    }

    /// Run one collection cycle
    fn collect_metrics(&mut self) -> Result<()> {
        // Get foreground window PID
        let foreground_pid = self.window_tracker.get_foreground_pid();

        // Collect process metrics
        let process_metrics = self.process_collector.collect(foreground_pid);
        self.db
            .insert_process_metrics(&process_metrics)
            .context("Failed to insert process metrics")?;

        // Collect system metrics
        let mut system_metrics = self.system_collector.collect();

        // Add GPU metrics if available
        if let Some(gpu) = self.gpu_collector.collect() {
            system_metrics.gpu_usage = gpu.usage_percent;
            system_metrics.gpu_power_watts = gpu.power_watts;
            system_metrics.gpu_temp_c = gpu.temperature_c;
        }

        self.db
            .insert_system_metrics(&system_metrics)
            .context("Failed to insert system metrics")?;

        // Track active window changes
        if self.window_tracker.has_changed() {
            if let Some(window) = self.window_tracker.get_foreground_window() {
                self.db
                    .insert_active_window(
                        window.timestamp,
                        window.pid,
                        &window.process_name,
                        &window.window_title,
                    )
                    .context("Failed to insert active window")?;
            }
        }

        Ok(())
    }

    /// Run periodic maintenance tasks
    fn run_maintenance(&self) -> Result<()> {
        info!("Running maintenance tasks...");

        // Aggregate old data first (before cleanup)
        self.db
            .aggregate_old_data(self.config.aggregate_after_hours)
            .context("Failed to aggregate old data")?;

        // Clean up old data
        let deleted = self
            .db
            .cleanup_old_data(self.config.retention_days)
            .context("Failed to cleanup old data")?;

        if deleted > 0 {
            info!("Cleaned up {} old records", deleted);
        }

        Ok(())
    }

    /// End the current session
    fn end_session(&self) -> Result<()> {
        self.db
            .end_session(self.session_id)
            .context("Failed to end session")?;
        info!("Ended session: {}", self.session_id);
        Ok(())
    }
}

/// Get the database path (in user's app data directory)
fn get_db_path(filename: &str) -> Result<PathBuf> {
    let app_data = dirs::data_local_dir()
        .context("Failed to get local data directory")?
        .join("SystemTracker");

    std::fs::create_dir_all(&app_data).context("Failed to create app data directory")?;

    Ok(app_data.join(filename))
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("system_tracker_daemon=info".parse().unwrap()),
        )
        .init();

    info!("System Activity Tracker Daemon starting...");

    // Load or create config
    let config = DaemonConfig::default();
    info!("Poll interval: {}ms", config.poll_interval_ms);
    info!("Data retention: {} days", config.retention_days);

    // Create daemon
    let mut daemon = Daemon::new(config.clone())?;

    // Set up graceful shutdown
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        info!("Received shutdown signal");
        r.store(false, Ordering::SeqCst);
    })
    .context("Failed to set Ctrl+C handler")?;

    // Main collection loop
    let poll_duration = Duration::from_millis(config.poll_interval_ms);
    let mut poll_interval = interval(poll_duration);

    // Maintenance runs every hour
    let maintenance_duration = Duration::from_secs(3600);
    let mut maintenance_interval = interval(maintenance_duration);
    let mut last_maintenance = Utc::now();

    info!("Daemon running. Press Ctrl+C to stop.");

    while running.load(Ordering::SeqCst) {
        tokio::select! {
            _ = poll_interval.tick() => {
                if let Err(e) = daemon.collect_metrics() {
                    error!("Failed to collect metrics: {}", e);
                }
            }
            _ = maintenance_interval.tick() => {
                // Only run maintenance once per hour
                let now = Utc::now();
                if (now - last_maintenance).num_hours() >= 1 {
                    if let Err(e) = daemon.run_maintenance() {
                        error!("Maintenance failed: {}", e);
                    }
                    last_maintenance = now;
                }
            }
        }
    }

    // Clean shutdown
    info!("Shutting down...");
    daemon.end_session()?;
    info!("Daemon stopped.");

    Ok(())
}
