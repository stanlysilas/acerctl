use iced::Color;
use std::time::Instant;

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
            Self::Unknown => Color::from_rgb(0.5, 0.5, 0.5),
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Nvidia => "Nvidia",
            Self::Amd => "Advanced Micro Devices",
            Self::Intel => "Intel",
            Self::Unknown => "Graphics processor",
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
        let daemon = libacercontrol::dbus::AcerControlDBus::new().ok();
        let read =
            |from_daemon: fn(&libacercontrol::dbus::AcerControlDBus) -> Result<i32, String>,
             from_library: fn() -> Result<i32, String>| {
                daemon
                    .as_ref()
                    .and_then(|bus| from_daemon(bus).ok())
                    .or_else(|| from_library().ok())
            };

        Self {
            sampled_at: Instant::now(),
            cpu_temp: read(
                libacercontrol::dbus::AcerControlDBus::cpu_temperature,
                libacercontrol::telemetry::cpu_temperature,
            ),
            gpu_temp: read(
                libacercontrol::dbus::AcerControlDBus::gpu_temperature,
                libacercontrol::telemetry::gpu_temperature,
            ),
            cpu_fan: read(
                libacercontrol::dbus::AcerControlDBus::cpu_fan_rpm,
                libacercontrol::telemetry::cpu_fan_rpm,
            ),
            gpu_fan: read(
                libacercontrol::dbus::AcerControlDBus::gpu_fan_rpm,
                libacercontrol::telemetry::gpu_fan_rpm,
            ),
        }
    }
}
