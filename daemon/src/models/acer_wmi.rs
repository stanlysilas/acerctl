use std::fs;
use std::path::PathBuf;

use crate::animation::HardwareAnimationBackend;
use crate::backend::{FanModeStatus, HardwareBackend, HardwareCapabilities, PerformanceModeStatus};
use crate::hardware::{BatteryHealthControl, parse_charge_types};
use crate::models::performance;
use crate::models::platform_profile;

/// Backend for standard Acer kernel interfaces.
///
/// This backend deliberately does not depend on an optional third-party Acer
/// gaming module. It only exposes read-only hwmon data, a recognized battery
/// health interface, and a writable platform-profile provider when the kernel
/// reports one.
pub struct AcerWmiBackend {
    acer_hwmon_path: Option<PathBuf>,
    battery_health_control: Option<BatteryHealthControl>,
}

impl AcerWmiBackend {
    pub fn new(
        acer_hwmon_path: Option<PathBuf>,
        battery_health_control: Option<BatteryHealthControl>,
    ) -> Result<Self, String> {
        let backend = Self {
            acer_hwmon_path: acer_hwmon_path.filter(|path| path.is_dir()),
            battery_health_control,
        };
        if backend.acer_hwmon_path.is_none()
            && backend.battery_health_control.is_none()
            && !platform_profile::can_set_mode()
        {
            return Err("No supported Acer kernel interfaces are available".into());
        }
        Ok(backend)
    }

    fn read_battery_health_mode(&self) -> Result<bool, String> {
        let control = self
            .battery_health_control
            .as_ref()
            .ok_or_else(|| "Battery health mode is unavailable on this device".to_owned())?;
        match control {
            BatteryHealthControl::WmiHealthMode(path) => {
                let value = fs::read_to_string(path)
                    .map_err(|error| format!("Could not read Acer battery health mode: {error}"))?;
                match value.trim() {
                    "0" => Ok(false),
                    "1" => Ok(true),
                    _ => Err("Acer battery driver returned an invalid health mode".into()),
                }
            }
            BatteryHealthControl::PowerSupplyChargeTypes(path) => {
                let value = fs::read_to_string(path)
                    .map_err(|error| format!("Could not read battery charge mode: {error}"))?;
                parse_charge_types(&value)
                    .ok_or_else(|| "Battery driver returned an unsupported charge mode".into())
            }
        }
    }

    fn write_battery_health_mode(&self, enabled: bool) -> Result<(), String> {
        let control = self
            .battery_health_control
            .as_ref()
            .ok_or_else(|| "Battery health mode is unavailable on this device".to_owned())?;
        match control {
            BatteryHealthControl::WmiHealthMode(path) => {
                let value = if enabled { "1" } else { "0" };
                fs::write(path, value).map_err(|error| {
                    format!("Could not change Acer battery health mode: {error}")
                })?;
            }
            BatteryHealthControl::PowerSupplyChargeTypes(path) => {
                let value = if enabled { "Long_Life" } else { "Standard" };
                fs::write(path, value)
                    .map_err(|error| format!("Could not change battery charge mode: {error}"))?;
            }
        }
        if self.read_battery_health_mode()? != enabled {
            return Err("Battery driver did not confirm the requested health mode".into());
        }
        Ok(())
    }

    fn read_acer_hwmon(&self, attribute: &str) -> Result<i32, String> {
        let directory = self
            .acer_hwmon_path
            .as_ref()
            .ok_or_else(|| "Acer hwmon telemetry is unavailable".to_owned())?;
        let path = directory.join(attribute);
        let raw = fs::read_to_string(&path)
            .map_err(|error| format!("Could not read Acer hwmon {attribute}: {error}"))?;
        raw.trim()
            .parse::<i32>()
            .map_err(|_| format!("Acer hwmon returned an invalid {attribute} value"))
    }

    fn temperature(&self, attribute: &str) -> Result<i32, String> {
        let millidegrees = self.read_acer_hwmon(attribute)?;
        if millidegrees <= 0 {
            return Err(format!("Acer hwmon {attribute} is unavailable"));
        }
        Ok(millidegrees / 1000)
    }
}

impl HardwareBackend for AcerWmiBackend {
    fn capabilities(&self) -> HardwareCapabilities {
        HardwareCapabilities {
            rgb_keyboard: false,
            keyboard_rgb_zones: 0,
            experimental_rgb_keyboard: false,
            rgb_animations: false,
            breathing: false,
            wave: false,
            fan_modes: false,
            experimental_fan_modes: false,
            software_fan_curves: false,
            flexicharger: false,
            battery_health_mode: self.battery_health_control.is_some(),
            system_switches: false,
            performance_modes: platform_profile::can_set_mode(),
        }
    }

    fn get_performance_mode(&self) -> Result<Option<u8>, String> {
        self.get_performance_mode_status()
            .map(|mode| mode.map(|status| status.id))
    }

    fn get_performance_mode_status(&self) -> Result<Option<PerformanceModeStatus>, String> {
        platform_profile::read_status()
    }

    fn get_performance_mode_options(&self) -> Result<Vec<PerformanceModeStatus>, String> {
        platform_profile::options()
    }

    fn set_performance_mode(&self, mode: u8) -> Result<(), String> {
        if platform_profile::requires_external_power(mode)
            && !platform_profile::read_status()?.is_some_and(|current| current.id == mode)
        {
            performance::check_thermal_headroom(self.get_cpu_temperature())?;
        }
        platform_profile::set_mode(mode)
    }

    fn get_keyboard_brightness(&self) -> Result<u8, String> {
        Err("Keyboard lighting is unavailable through the standard Acer kernel interfaces".into())
    }

    fn set_keyboard_brightness(&self, _value: u8) -> Result<(), String> {
        Err("Keyboard lighting is unavailable through the standard Acer kernel interfaces".into())
    }

    fn get_keyboard_color(&self) -> Result<(u8, u8, u8), String> {
        Err(
            "RGB keyboard lighting is unavailable through the standard Acer kernel interfaces"
                .into(),
        )
    }

    fn set_keyboard_color(&self, _r: u8, _g: u8, _b: u8) -> Result<(), String> {
        Err(
            "RGB keyboard lighting is unavailable through the standard Acer kernel interfaces"
                .into(),
        )
    }

    fn get_cpu_temperature(&self) -> Result<i32, String> {
        self.temperature("temp1_input")
    }

    fn get_gpu_temperature(&self) -> Result<i32, String> {
        self.temperature("temp2_input")
    }

    fn get_cpu_fan_rpm(&self) -> Result<i32, String> {
        self.read_acer_hwmon("fan1_input")
    }

    fn get_gpu_fan_rpm(&self) -> Result<i32, String> {
        self.read_acer_hwmon("fan2_input")
    }

    fn set_fan_max(&self) -> Result<(), String> {
        Err("Fan mode control is unavailable through the standard Acer kernel interfaces".into())
    }

    fn set_fan_auto(&self) -> Result<(), String> {
        Err("Fan mode control is unavailable through the standard Acer kernel interfaces".into())
    }

    fn set_fan_curve(&self, _points: [u8; 8]) -> Result<(), String> {
        Err("Software fan curves are unavailable on this Acer backend".into())
    }

    fn fan_mode_status(&self) -> FanModeStatus {
        FanModeStatus::Unknown
    }

    fn get_battery_health_mode(&self) -> Result<bool, String> {
        self.read_battery_health_mode()
    }

    fn set_battery_health_mode(&self, enabled: bool) -> Result<(), String> {
        self.write_battery_health_mode(enabled)
    }
}

impl HardwareAnimationBackend for AcerWmiBackend {
    fn start_breathing(&self) -> Result<(), String> {
        Err(
            "Keyboard animations are unavailable through the standard Acer kernel interfaces"
                .into(),
        )
    }

    fn stop_animation(&self) -> Result<(), String> {
        Ok(())
    }

    fn breathing_selected(&self) -> bool {
        false
    }
}
