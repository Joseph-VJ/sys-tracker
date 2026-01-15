//! Process metrics collector using sysinfo

use chrono::Utc;
use shared::ProcessMetrics;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use std::collections::HashMap;

/// Collects per-process resource usage
pub struct ProcessCollector {
    system: System,
    last_disk_read: HashMap<Pid, u64>,
    last_disk_write: HashMap<Pid, u64>,
}

impl ProcessCollector {
    pub fn new() -> Self {
        let mut system = System::new();
        // Initial refresh to populate process data
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::everything(),
        );
        
        Self {
            system,
            last_disk_read: HashMap::new(),
            last_disk_write: HashMap::new(),
        }
    }

    /// Collect metrics for all running processes
    pub fn collect(&mut self, foreground_pid: Option<u32>) -> Vec<ProcessMetrics> {
        // Refresh process data using nothing() as base then adding what we need
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage(),
        );

        let now = Utc::now();
        let mut metrics = Vec::new();

        for (pid, process) in self.system.processes() {
            let pid_u32 = pid.as_u32();
            let name = process.name().to_string_lossy().to_string();
            
            // Skip system processes with empty names
            if name.is_empty() {
                continue;
            }

            let disk_usage = process.disk_usage();
            let read_bytes = disk_usage.read_bytes;
            let write_bytes = disk_usage.written_bytes;

            // Calculate delta from last reading
            let last_read = self.last_disk_read.get(pid).copied().unwrap_or(0);
            let last_write = self.last_disk_write.get(pid).copied().unwrap_or(0);

            let disk_read_delta = read_bytes.saturating_sub(last_read);
            let disk_write_delta = write_bytes.saturating_sub(last_write);

            // Update last values
            self.last_disk_read.insert(*pid, read_bytes);
            self.last_disk_write.insert(*pid, write_bytes);

            let is_foreground = foreground_pid.map_or(false, |fg| fg == pid_u32);

            metrics.push(ProcessMetrics {
                id: None,
                timestamp: now,
                pid: pid_u32,
                name,
                cpu_percent: process.cpu_usage(),
                memory_bytes: process.memory(),
                disk_read_bytes: disk_read_delta,
                disk_write_bytes: disk_write_delta,
                is_foreground,
            });
        }

        // Clean up old PIDs that are no longer running
        let current_pids: std::collections::HashSet<_> = 
            self.system.processes().keys().copied().collect();
        self.last_disk_read.retain(|pid, _| current_pids.contains(pid));
        self.last_disk_write.retain(|pid, _| current_pids.contains(pid));

        metrics
    }

    /// Get the number of running processes
    pub fn process_count(&self) -> usize {
        self.system.processes().len()
    }
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}
