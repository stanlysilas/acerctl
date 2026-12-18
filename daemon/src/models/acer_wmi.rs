use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::animation::HardwareAnimationBackend;
use crate::backend::{FanModeStatus, HardwareBackend, HardwareCapabilities, PerformanceModeStatus};
use crate::hardware::{BatteryHealthControl, parse_charge_types};
use crate::models::performance;
use crate::models::platform_profile;

const FAN_SPEED: &str = "fan_speed";
const PER_ZONE_MODE: &str = "four_zoned_kb/per_zone_mode";
const FOUR_ZONE_MODE: &str = "four_zoned_kb/four_zone_mode";

#[derive(Clone, Copy)]
struct KeyboardState {
    colors: [[u8; 3]; 4],
    brightness_percent: u8,
}

pub struct AcerWmiBackend {
    fan_speed_path: Option<PathBuf>,
    acer_hwmon_path: Option<PathBuf>,
    per_zone_mode_path: PathBuf,
    four_zone_mode_path: PathBuf,
    battery_health_control: Option<BatteryHealthControl>,
    breathing_active: AtomicBool,
    breathing_restore: Mutex<Option<KeyboardState>>,
}

impl AcerWmiBackend {
    pub fn new(
        interface_path: Option<PathBuf>,
        acer_hwmon_path: Option<PathBuf>,
        battery_health_control: Option<BatteryHealthControl>,
    ) -> Result<Self, String> {
        let fan_speed_path = interface_path
            .as_ref()
            .map(|path| path.join(FAN_SPEED))
            .filter(|path| path.is_file());
        let interface_path = interface_path.unwrap_or_default();

        let backend = Self {
            per_zone_mode_path: interface_path.join(PER_ZONE_MODE),
            four_zone_mode_path: interface_path.join(FOUR_ZONE_MODE),
            fan_speed_path,
            acer_hwmon_path: acer_hwmon_path.filter(|path| path.is_dir()),
            battery_health_control,
            breathing_active: AtomicBool::new(false),
            breathing_restore: Mutex::new(None),
        };
        let capabilities = backend.capabilities();
        if !capabilities.fan_modes
            && !capabilities.rgb_keyboard
            && !capabilities.battery_health_mode
            && backend.acer_hwmon_path.is_none()
            && !capabilities.performance_modes
        {
            return Err("No supported Acer WMI interfaces are available".into());
        }
        Ok(backend)
    }

    fn read_fan_speeds(&self) -> Result<(u8, u8), String> {
        let path = self
            .fan_speed_path
            .as_ref()
            .ok_or_else(|| "Linuwu-Sense fan interface is unavailable".to_owned())?;
        let value = fs::read_to_string(path)
            .map_err(|error| format!("Could not read Linuwu-Sense fan state: {error}"))?;
        let mut values = value.trim().split(',');
        let cpu = values
            .next()
            .ok_or_else(|| "Linuwu-Sense returned an incomplete fan state".to_owned())?
            .trim()
            .parse::<u8>()
            .map_err(|_| "Linuwu-Sense returned an invalid CPU fan state".to_owned())?;
        let gpu = values
            .next()
            .ok_or_else(|| "Linuwu-Sense returned an incomplete fan state".to_owned())?
            .trim()
            .parse::<u8>()
            .map_err(|_| "Linuwu-Sense returned an invalid GPU fan state".to_owned())?;
        if values.next().is_some() || cpu > 100 || gpu > 100 {
            return Err("Linuwu-Sense returned an invalid fan state".into());
        }
        Ok((cpu, gpu))
    }

    fn write_fan_speeds(&self, cpu: u8, gpu: u8) -> Result<(), String> {
        if cpu > 100 || gpu > 100 {
            return Err("Fan percentages must be between 0 and 100".into());
        }
        let path = self
            .fan_speed_path
            .as_ref()
            .ok_or_else(|| "Linuwu-Sense fan interface is unavailable".to_owned())?;
        fs::write(path, format!("{cpu},{gpu}"))
            .map_err(|error| format!("Could not change fan mode through Linuwu-Sense: {error}"))?;
        let expected = if cpu == 0 && gpu == 0 {
            FanModeStatus::Automatic
        } else if cpu == 100 && gpu == 100 {
            FanModeStatus::Maximum
        } else {
            FanModeStatus::External
        };
        if self.fan_mode_status() != expected {
            return Err("Linuwu-Sense did not confirm the requested fan mode".into());
        }
        Ok(())
    }

    fn set_fan_mode(&self, mode: FanModeStatus) -> Result<(), String> {
        if self
            .fan_speed_path
            .as_ref()
            .is_some_and(|path| path.is_file())
        {
            let speeds = match mode {
                FanModeStatus::Automatic => (0, 0),
                FanModeStatus::Maximum => (100, 100),
                _ => return Err("Only Automatic and Max fan modes are available".into()),
            };
            return self.write_fan_speeds(speeds.0, speeds.1);
        }
        Err("Fan mode writes require the supported Linuwu-Sense interface".into())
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
        let value = if enabled { "1" } else { "0" };
        match control {
            BatteryHealthControl::WmiHealthMode(path) => fs::write(path, value)
                .map_err(|error| format!("Could not change Acer battery health mode: {error}"))?,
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

    fn read_keyboard_state(&self) -> Result<KeyboardState, String> {
        if !self.per_zone_mode_path.is_file() {
            return Err("Four-zone RGB control is unavailable on this device".into());
        }
        let value = fs::read_to_string(&self.per_zone_mode_path)
            .map_err(|error| format!("Could not read keyboard lighting state: {error}"))?;
        let values = value.trim().split(',').collect::<Vec<_>>();
        if values.len() != 5 {
            return Err("Linuwu-Sense returned an invalid four-zone RGB state".into());
        }

        let mut colors = [[0; 3]; 4];
        for (zone, color) in colors.iter_mut().zip(values.iter().take(4)) {
            let parsed = u32::from_str_radix(color.trim(), 16)
                .map_err(|_| "Linuwu-Sense returned an invalid zone color".to_owned())?;
            if parsed > 0x00ff_ffff {
                return Err("Linuwu-Sense returned an invalid zone color".into());
            }
            *zone = [
                ((parsed >> 16) & 0xff) as u8,
                ((parsed >> 8) & 0xff) as u8,
                (parsed & 0xff) as u8,
            ];
        }
        let brightness_percent = values[4]
            .trim()
            .parse::<u8>()
            .map_err(|_| "Linuwu-Sense returned an invalid RGB brightness".to_owned())?;
        if brightness_percent > 100 {
            return Err("Linuwu-Sense returned an invalid RGB brightness".into());
        }
        Ok(KeyboardState {
            colors,
            brightness_percent,
        })
    }

    fn write_keyboard_state(&self, state: KeyboardState) -> Result<(), String> {
        if !self.per_zone_mode_path.is_file() {
            return Err("Four-zone RGB control is unavailable on this device".into());
        }
        if state.brightness_percent > 100 {
            return Err("RGB brightness must be between 0 and 100".into());
        }
        let zones = state
            .colors
            .iter()
            .map(|color| format!("{:02x}{:02x}{:02x}", color[0], color[1], color[2]))
            .collect::<Vec<_>>();
        fs::write(
            &self.per_zone_mode_path,
            format!(
                "{},{},{},{},{}",
                zones[0], zones[1], zones[2], zones[3], state.brightness_percent
            ),
        )
        .map_err(|error| format!("Could not set keyboard lighting through Linuwu-Sense: {error}"))
    }

    fn write_breathing_state(
        &self,
        state: KeyboardState,
        brightness_percent: u8,
    ) -> Result<(), String> {
        if !self.four_zone_mode_path.is_file() {
            return Err("Keyboard effects are unavailable on this device".into());
        }
        if brightness_percent > 100 {
            return Err("RGB brightness must be between 0 and 100".into());
        }
        let color = state.colors[0];
        fs::write(
            &self.four_zone_mode_path,
            format!(
                "1,5,{brightness_percent},1,{},{},{}",
                color[0], color[1], color[2]
            ),
        )
        .map_err(|error| {
            format!("Could not update keyboard breathing through Linuwu-Sense: {error}")
        })
    }

    fn set_all_zone_color(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        let mut state = self.read_keyboard_state()?;
        state.colors = [[r, g, b]; 4];
        self.write_keyboard_state(state)?;
        self.breathing_active.store(false, Ordering::Relaxed);
        if let Ok(mut restore) = self.breathing_restore.lock() {
            *restore = None;
        }
        Ok(())
    }

    fn set_rgb_brightness(&self, value: u8) -> Result<(), String> {
        let mut state = self.read_keyboard_state()?;
        state.brightness_percent = ((value as u16 * 100 + 127) / 255) as u8;
        self.write_keyboard_state(state)?;
        self.breathing_active.store(false, Ordering::Relaxed);
        if let Ok(mut restore) = self.breathing_restore.lock() {
            *restore = None;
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
        let fan_modes = self
            .fan_speed_path
            .as_ref()
            .is_some_and(|path| path.is_file());
        let rgb_keyboard = self.per_zone_mode_path.is_file() && self.four_zone_mode_path.is_file();
        HardwareCapabilities {
            rgb_keyboard,
            experimental_rgb_keyboard: rgb_keyboard,
            rgb_animations: rgb_keyboard,
            breathing: rgb_keyboard,
            wave: rgb_keyboard,
            fan_modes,
            experimental_fan_modes: fan_modes,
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
        let percent = self.read_keyboard_state()?.brightness_percent as u16;
        Ok(((percent * 255 + 50) / 100) as u8)
    }

    fn set_keyboard_brightness(&self, value: u8) -> Result<(), String> {
        self.set_rgb_brightness(value)
    }

    fn set_keyboard_brightness_transient(&self, value: u8) -> Result<(), String> {
        if self.breathing_active.load(Ordering::Relaxed) {
            let restore = self
                .breathing_restore
                .lock()
                .map_err(|_| "Could not read keyboard lighting state".to_owned())?
                .as_ref()
                .copied()
                .ok_or_else(|| "Keyboard breathing state is unavailable".to_owned())?;
            let brightness_percent = ((value as u16 * 100 + 127) / 255) as u8;
            return self.write_breathing_state(restore, brightness_percent);
        }
        self.set_rgb_brightness(value)
    }

    fn get_keyboard_color(&self) -> Result<(u8, u8, u8), String> {
        let state = self.read_keyboard_state()?;
        let color = state.colors[0];
        Ok((color[0], color[1], color[2]))
    }

    fn set_keyboard_color(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.set_all_zone_color(r, g, b)
    }

    fn set_keyboard_color_transient(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.set_all_zone_color(r, g, b)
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
        self.set_fan_mode(FanModeStatus::Maximum)
    }

    fn set_fan_auto(&self) -> Result<(), String> {
        self.set_fan_mode(FanModeStatus::Automatic)
    }

    fn set_fan_curve(&self, _points: [u8; 8]) -> Result<(), String> {
        Err("Software fan curves are disabled for this Acer WMI backend".into())
    }

    fn fan_max_selected(&self) -> bool {
        self.fan_mode_status() == FanModeStatus::Maximum
    }

    fn fan_mode_status(&self) -> FanModeStatus {
        match self.read_fan_speeds() {
            Ok((0, 0)) => FanModeStatus::Automatic,
            Ok((100, 100)) => FanModeStatus::Maximum,
            Ok(_) => FanModeStatus::External,
            Err(_) => FanModeStatus::Unknown,
        }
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
        if self.breathing_active.load(Ordering::Relaxed) {
            return Ok(());
        }
        let state = self.read_keyboard_state()?;
        let mut restore = self
            .breathing_restore
            .lock()
            .map_err(|_| "Could not save keyboard lighting state".to_owned())?;
        *restore = Some(state);
        if let Err(error) = self.write_breathing_state(state, state.brightness_percent) {
            restore.take();
            return Err(error);
        }
        self.breathing_active.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn stop_animation(&self) -> Result<(), String> {
        if !self.four_zone_mode_path.is_file() {
            return Err("Keyboard effects are unavailable on this device".into());
        }
        let mut restore = self
            .breathing_restore
            .lock()
            .map_err(|_| "Could not restore keyboard lighting state".to_owned())?;
        if let Some(state) = restore.as_ref().copied() {
            self.write_keyboard_state(state)?;
            restore.take();
        }
        self.breathing_active.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn breathing_selected(&self) -> bool {
        self.breathing_active.load(Ordering::Relaxed)
    }
}

impl Drop for AcerWmiBackend {
    fn drop(&mut self) {
        if self.breathing_active.load(Ordering::Relaxed) {
            if let Ok(restore) = self.breathing_restore.get_mut() {
                if let Some(state) = restore.take() {
                    let _ = self.write_keyboard_state(state);
                }
            }
        }
    }
}
