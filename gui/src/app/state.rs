use iced::Color;
use std::time::Instant;

use crate::components::SILVER_GRAY;
use crate::libacercontrol;

#[derive(Debug, Clone, Copy)]
pub(super) enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

impl GpuVendor {
    pub(super) fn detect() -> Self {
        let Ok(devices) = std::fs::read_dir("/sys/bus/pci/devices") else {
            return Self::Unknown;
        };
        let mut amd = false;
        let mut intel = false;
        for device in devices.flatten() {
            let root = device.path();
            let class = std::fs::read_to_string(root.join("class")).unwrap_or_default();
            if !class.trim().starts_with("0x03") {
                continue;
            }
            match std::fs::read_to_string(root.join("vendor"))
                .unwrap_or_default()
                .trim()
            {
                "0x10de" => return Self::Nvidia,
                "0x1002" => amd = true,
                "0x8086" => intel = true,
                _ => {}
            }
        }
        if amd {
            Self::Amd
        } else if intel {
            Self::Intel
        } else {
            Self::Unknown
        }
    }

    pub(super) fn accent(self) -> Color {
        match self {
            Self::Nvidia => Color::from_rgb8(118, 185, 0),
            Self::Amd => Color::from_rgb8(237, 28, 36),
            Self::Intel => Color::from_rgb8(0, 166, 237),
            Self::Unknown => SILVER_GRAY,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Nvidia => "NVIDIA",
            Self::Amd => "AMD",
            Self::Intel => "Intel",
            Self::Unknown => "GPU",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct DashboardSample {
    pub(super) sampled_at: Instant,
    pub(super) cpu_temp: Option<i32>,
    pub(super) gpu_temp: Option<i32>,
    pub(super) cpu_fan: Option<i32>,
    pub(super) gpu_fan: Option<i32>,
}
impl Default for DashboardSample {
    fn default() -> Self {
        Self {
            sampled_at: Instant::now(),
            cpu_temp: None,
            gpu_temp: None,
            cpu_fan: None,
            gpu_fan: None,
        }
    }
}
impl DashboardSample {
    pub(super) fn read() -> Self {
        Self {
            sampled_at: Instant::now(),
            cpu_temp: libacercontrol::telemetry::cpu_temperature().ok(),
            gpu_temp: libacercontrol::telemetry::gpu_temperature().ok(),
            cpu_fan: libacercontrol::telemetry::cpu_fan_rpm().ok(),
            gpu_fan: libacercontrol::telemetry::gpu_fan_rpm().ok(),
        }
    }
}
