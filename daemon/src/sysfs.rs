use std::fs;
use std::path::PathBuf;

use crate::backend::{HardwareBackend, HardwareCapabilities};

const LED_DIRECTORY: &str = "/sys/class/leds";
const LED_NAME: &str = "rgb:kbd_backlight";
const BRIGHTNESS: &str = "/sys/class/leds/rgb:kbd_backlight/brightness";
const MULTI_INTENSITY: &str = "/sys/class/leds/rgb:kbd_backlight/multi_intensity";

pub struct SysfsBackend;

impl SysfsBackend {
    pub fn new() -> Self {
        Self
    }

    fn keyboard_zone_paths(&self) -> Vec<PathBuf> {
        let root = PathBuf::from(LED_DIRECTORY);
        let base = root.join(LED_NAME);
        if !base.join("multi_intensity").is_file() {
            return Vec::new();
        }

        let zones = vec![
            base.clone(),
            root.join(format!("{LED_NAME}_1")),
            root.join(format!("{LED_NAME}_2")),
        ];
        if zones.iter().all(|path| path.join("multi_intensity").is_file()) {
            zones
        } else if zones[1..]
            .iter()
            .any(|path| path.join("multi_intensity").exists())
        {
            // Do not treat a partially registered three-zone keyboard as a
            // single-zone device. That would leave some physical zones stale.
            Vec::new()
        } else {
            vec![base]
        }
    }

    pub fn keyboard_rgb_zone_count(&self) -> u8 {
        match self.keyboard_zone_paths().len() {
            3 => 3,
            1 => 1,
            _ => 0,
        }
    }

    fn read_zone_color(path: &std::path::Path) -> Result<(u8, u8, u8), String> {
        let text = fs::read_to_string(path.join("multi_intensity")).map_err(|e| e.to_string())?;
        let values: Vec<u8> = text
            .split_whitespace()
            .map(|value| value.parse::<u8>().map_err(|error| error.to_string()))
            .collect::<Result<_, _>>()?;
        if values.len() != 3 {
            return Err("Invalid RGB value".into());
        }
        Ok((values[0], values[1], values[2]))
    }
}

impl HardwareBackend for SysfsBackend {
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
            battery_health_mode: false,
            system_switches: false,
            performance_modes: false,
        }
    }

    fn get_keyboard_brightness(&self) -> Result<u8, String> {
        let value = fs::read_to_string(BRIGHTNESS)
            .map_err(|e| e.to_string())?;

        value
            .trim()
            .parse::<u8>()
            .map_err(|e| e.to_string())
    }

    fn set_keyboard_brightness(&self, value: u8) -> Result<(), String> {
        fs::write(BRIGHTNESS, value.to_string())
            .map_err(|e| e.to_string())
    }

    fn get_keyboard_color(&self) -> Result<(u8, u8, u8), String> {
        let path = self
            .keyboard_zone_paths()
            .into_iter()
            .next()
            .ok_or_else(|| "RGB keyboard zones are unavailable".to_string())?;
        Self::read_zone_color(&path)
    }

    fn get_keyboard_zone_colors(&self) -> Result<Vec<(u8, u8, u8)>, String> {
        let paths = self.keyboard_zone_paths();
        if paths.is_empty() {
            return Err("RGB keyboard zones are unavailable".into());
        }
        paths.iter().map(|path| Self::read_zone_color(path)).collect()
    }

    fn set_keyboard_color(
        &self,
        r: u8,
        g: u8,
        b: u8,
    ) -> Result<(), String> {
        let colors = vec![(r, g, b); self.keyboard_zone_paths().len()];
        self.set_keyboard_zone_colors(&colors)
    }

    fn set_keyboard_zone_colors(&self, colors: &[(u8, u8, u8)]) -> Result<(), String> {
        let paths = self.keyboard_zone_paths();
        if paths.is_empty() || colors.len() != paths.len() {
            return Err("Keyboard RGB zone count does not match the detected hardware".into());
        }
        for (path, (r, g, b)) in paths.iter().zip(colors) {
            fs::write(path.join("multi_intensity"), format!("{r} {g} {b}"))
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    fn get_cpu_temperature(&self) -> Result<i32, String> {
        Err("CPU temperature is not supported by SysfsBackend".into())
    }

    fn get_gpu_temperature(&self) -> Result<i32, String> {
        Err("GPU temperature is not supported by SysfsBackend".into())
    }

    fn get_cpu_fan_rpm(&self) -> Result<i32, String> {
        Err("CPU fan speed is not supported by SysfsBackend".into())
    }

    fn get_gpu_fan_rpm(&self) -> Result<i32, String> {
        Err("GPU fan speed is not supported by SysfsBackend".into())
    }

    fn set_fan_max(&self) -> Result<(), String> {
        Err("Maximum fan mode is not supported by SysfsBackend".into())
    }

    fn set_fan_auto(&self) -> Result<(), String> {
        Err("Automatic fan mode is not supported by SysfsBackend".into())
    }

    fn set_fan_curve(&self, _points: [u8; 8]) -> Result<(), String> {
        Err("Custom fan curves are not supported by SysfsBackend".into())
    }
}
