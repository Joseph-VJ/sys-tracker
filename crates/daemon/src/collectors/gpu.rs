//! NVIDIA GPU monitoring using nvml-wrapper

#[cfg(feature = "nvidia")]
use nvml_wrapper::{error::NvmlError, Nvml};

/// GPU metrics from NVIDIA monitoring
#[derive(Debug, Clone, Default)]
pub struct GpuMetrics {
    pub usage_percent: Option<f32>,
    pub power_watts: Option<f32>,
    pub temperature_c: Option<f32>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
}

/// Collector for NVIDIA GPU metrics
pub struct GpuCollector {
    #[cfg(feature = "nvidia")]
    nvml: Option<Nvml>,
}

impl GpuCollector {
    pub fn new() -> Self {
        #[cfg(feature = "nvidia")]
        {
            let nvml = Nvml::init().ok();
            if nvml.is_some() {
                tracing::info!("NVIDIA GPU monitoring initialized");
            } else {
                tracing::warn!("NVIDIA GPU monitoring not available");
            }
            Self { nvml }
        }

        #[cfg(not(feature = "nvidia"))]
        {
            Self {}
        }
    }

    /// Check if GPU monitoring is available
    pub fn is_available(&self) -> bool {
        #[cfg(feature = "nvidia")]
        {
            self.nvml.is_some()
        }

        #[cfg(not(feature = "nvidia"))]
        {
            false
        }
    }

    /// Collect GPU metrics
    #[cfg(feature = "nvidia")]
    pub fn collect(&self) -> Option<GpuMetrics> {
        let nvml = self.nvml.as_ref()?;

        // Get first GPU device
        let device = nvml.device_by_index(0).ok()?;

        let usage_percent = device.utilization_rates().ok().map(|u| u.gpu as f32);

        let power_watts = device.power_usage().ok().map(|p| p as f32 / 1000.0);

        let temperature_c = device
            .temperature(nvml_wrapper::enum_wrappers::device::TemperatureSensor::Gpu)
            .ok()
            .map(|t| t as f32);

        let memory = device.memory_info().ok();
        let memory_used = memory.as_ref().map(|m| m.used);
        let memory_total = memory.as_ref().map(|m| m.total);

        Some(GpuMetrics {
            usage_percent,
            power_watts,
            temperature_c,
            memory_used,
            memory_total,
        })
    }

    #[cfg(not(feature = "nvidia"))]
    pub fn collect(&self) -> Option<GpuMetrics> {
        None
    }
}

impl Default for GpuCollector {
    fn default() -> Self {
        Self::new()
    }
}
