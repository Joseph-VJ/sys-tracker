//! System-wide metrics collector

use chrono::Utc;
use shared::SystemMetrics;
use sysinfo::{Components, System};

/// Collects system-wide resource metrics
pub struct SystemCollector {
    system: System,
    components: Components,
}

impl SystemCollector {
    pub fn new() -> Self {
        let system = System::new_all();
        let components = Components::new_with_refreshed_list();

        Self { system, components }
    }

    /// Collect current system metrics
    pub fn collect(&mut self) -> SystemMetrics {
        // Refresh CPU and memory
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.components.refresh(true);

        let cpu_usage = self.system.global_cpu_usage();
        let memory_used = self.system.used_memory();
        let memory_total = self.system.total_memory();

        // Try to find CPU temperature
        let cpu_temp = self.find_cpu_temp();

        SystemMetrics {
            id: None,
            timestamp: Utc::now(),
            cpu_usage,
            memory_used,
            memory_total,
            gpu_usage: None,       // Filled by GPU collector if available
            gpu_power_watts: None, // Filled by GPU collector if available
            gpu_temp_c: None,      // Filled by GPU collector if available
            cpu_temp_c: cpu_temp,
        }
    }

    /// Find CPU temperature from components
    fn find_cpu_temp(&self) -> Option<f32> {
        for component in self.components.iter() {
            let label = component.label().to_lowercase();
            if label.contains("cpu") || label.contains("core") || label.contains("package") {
                if let Some(temp) = component.temperature() {
                    if temp > 0.0 && temp < 150.0 {
                        return Some(temp);
                    }
                }
            }
        }
        None
    }

    /// Get total memory in bytes
    pub fn total_memory(&self) -> u64 {
        self.system.total_memory()
    }

    /// Get used memory in bytes
    pub fn used_memory(&self) -> u64 {
        self.system.used_memory()
    }

    /// Get number of CPUs
    pub fn cpu_count(&self) -> usize {
        self.system.cpus().len()
    }
}

impl Default for SystemCollector {
    fn default() -> Self {
        Self::new()
    }
}
