use zbus::blocking::{Connection, Proxy};

const SERVICE: &str = "io.github.stanlysilas.AcerControl";
const PATH: &str = "/io/github/stanlysilas/AcerControl";
const INTERFACE: &str = "io.github.stanlysilas.AcerControl";

#[derive(Debug, Clone, Copy, Default)]
pub struct HardwareCapabilities {
    pub rgb_keyboard: bool,
    pub keyboard_rgb_zones: u8,
    pub experimental_rgb_keyboard: bool,
    pub rgb_animations: bool,
    pub breathing: bool,
    pub fan_modes: bool,
    pub experimental_fan_modes: bool,
    pub software_fan_curves: bool,
    pub flexicharger: bool,
    pub battery_health_mode: bool,
    pub system_switches: bool,
    pub performance_modes: bool,
}

pub struct AcerControlDBus {
    connection: Connection,
}

impl AcerControlDBus {
    pub fn new() -> Result<Self, String> {
        let connection = Connection::system().map_err(|e| e.to_string())?;

        Ok(Self { connection })
    }

    fn proxy(&self) -> Result<Proxy<'_>, String> {
        Proxy::new(&self.connection, SERVICE, PATH, INTERFACE).map_err(|e| e.to_string())
    }

    pub fn version(&self) -> Result<String, String> {
        let proxy = self.proxy()?;

        proxy.call("GetVersion", &()).map_err(|e| e.to_string())
    }

    pub fn hardware_backend(&self) -> Result<String, String> {
        self.proxy()?
            .call("GetHardwareBackend", &())
            .map_err(|error| error.to_string())
    }

    pub fn hardware_capabilities(&self) -> Result<HardwareCapabilities, String> {
        let (
            rgb_keyboard,
            rgb_animations,
            breathing,
            _,
            fan_modes,
            experimental_fan_modes,
            software_fan_curves,
            flexicharger,
            system_switches,
            performance_modes,
        ): (bool, bool, bool, bool, bool, bool, bool, bool, bool, bool) = self
            .proxy()?
            .call("GetHardwareCapabilities", &())
            .map_err(|error| error.to_string())?;
        let experimental_rgb_keyboard = self
            .proxy()?
            .call("GetExperimentalRgbKeyboard", &())
            .unwrap_or(false);
        let battery_health_mode = self
            .proxy()?
            .call("GetBatteryHealthModeAvailable", &())
            .unwrap_or(false);
        // Older daemons only expose one global keyboard color. Keep that
        // behavior while allowing newer daemons to advertise three zones.
        let reported_rgb_zones: u8 = self
            .proxy()?
            .call("GetKeyboardRgbZoneCount", &())
            .unwrap_or(u8::from(rgb_keyboard));
        let keyboard_rgb_zones = match reported_rgb_zones {
            3 if rgb_keyboard => 3,
            _ if rgb_keyboard => 1,
            _ => 0,
        };
        Ok(HardwareCapabilities {
            rgb_keyboard,
            keyboard_rgb_zones,
            experimental_rgb_keyboard,
            rgb_animations,
            breathing,
            fan_modes,
            experimental_fan_modes,
            software_fan_curves,
            flexicharger,
            battery_health_mode,
            system_switches,
            performance_modes,
        })
    }

    pub fn key_remap_device_status(&self) -> Result<String, String> {
        self.proxy()?
            .call("GetKeyRemapDeviceStatus", &())
            .map_err(|error| error.to_string())
    }

    pub fn key_remap_status(&self) -> Result<String, String> {
        self.proxy()?
            .call("GetKeyRemapStatus", &())
            .map_err(|error| error.to_string())
    }

    pub fn start_key_remap_test(&self, source: u16, targets: &[u16]) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("StartKeyRemapTest", &(source, targets.to_vec()))
            .map_err(|error| error.to_string())
    }

    pub fn activate_key_remap(&self, source: u16, targets: &[u16]) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("ActivateKeyRemap", &(source, targets.to_vec()))
            .map_err(|error| error.to_string())
    }

    pub fn confirm_key_remap_test(&self) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("ConfirmKeyRemapTest", &())
            .map_err(|error| error.to_string())
    }

    pub fn keep_key_remap_alive(&self) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("KeepKeyRemapAlive", &())
            .map_err(|error| error.to_string())
    }

    pub fn stop_key_remap(&self) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("StopKeyRemap", &())
            .map_err(|error| error.to_string())
    }

    pub fn keyboard_brightness(&self) -> Result<u8, String> {
        let proxy = self.proxy()?;

        proxy
            .call("GetKeyboardBrightness", &())
            .map_err(|e| e.to_string())
    }

    pub fn current_keyboard_brightness(&self) -> Result<u8, String> {
        let proxy = self.proxy()?;
        proxy
            .call("GetCurrentKeyboardBrightness", &())
            .map_err(|e| e.to_string())
    }

    pub fn flexicharger_status(&self) -> Result<(bool, u8, u8, Vec<u8>, Vec<u8>), String> {
        self.proxy()?
            .call("GetFlexichargerStatus", &())
            .map_err(|e| e.to_string())
    }

    pub fn set_flexicharger_limits(
        &self,
        enabled: bool,
        start: u8,
        stop: u8,
    ) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("SetFlexichargerLimits", &(enabled, start, stop))
            .map_err(|e| e.to_string())
    }

    pub fn battery_health_mode(&self) -> Result<bool, String> {
        self.proxy()?
            .call("GetBatteryHealthMode", &())
            .map_err(|error| error.to_string())
    }

    pub fn set_battery_health_mode(&self, enabled: bool) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("SetBatteryHealthMode", &enabled)
            .map_err(|error| error.to_string())
    }

    pub fn performance_mode_details(&self) -> Result<Option<(u8, String)>, String> {
        let (known, id, name): (bool, u8, String) = self
            .proxy()?
            .call("GetPerformanceModeDetails", &())
            .map_err(|e| e.to_string())?;
        Ok(known.then_some((id, name)))
    }

    pub fn set_performance_mode(&self, mode: u8) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("SetPerformanceMode", &mode)
            .map_err(|error| error.to_string())
    }

    pub fn performance_mode_options(&self) -> Result<Vec<(u8, String)>, String> {
        self.proxy()?
            .call("GetPerformanceModeOptions", &())
            .map_err(|error| error.to_string())
    }

    pub fn cpu_temperature(&self) -> Result<i32, String> {
        self.proxy()?
            .call("GetCpuTemperature", &())
            .map_err(|e| e.to_string())
    }

    pub fn gpu_temperature(&self) -> Result<i32, String> {
        self.proxy()?
            .call("GetGpuTemperature", &())
            .map_err(|e| e.to_string())
    }

    pub fn cpu_fan_rpm(&self) -> Result<i32, String> {
        self.proxy()?
            .call("GetCpuFanRpm", &())
            .map_err(|e| e.to_string())
    }

    pub fn gpu_fan_rpm(&self) -> Result<i32, String> {
        self.proxy()?
            .call("GetGpuFanRpm", &())
            .map_err(|e| e.to_string())
    }

    pub fn set_keyboard_brightness(&self, brightness: u8) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("SetKeyboardBrightness", &(brightness))
            .map_err(|e| e.to_string())
    }

    pub fn set_keyboard_brightness_transient(&self, brightness: u8) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("SetKeyboardBrightnessTransient", &(brightness))
            .map_err(|e| e.to_string())
    }

    pub fn keyboard_color(&self) -> Result<(u8, u8, u8), String> {
        let proxy = self.proxy()?;

        proxy
            .call("GetKeyboardColor", &())
            .map_err(|e| e.to_string())
    }

    pub fn keyboard_zone_colors(&self) -> Result<Vec<(u8, u8, u8)>, String> {
        let values: Vec<u8> = self
            .proxy()?
            .call("GetKeyboardZoneColors", &())
            .map_err(|error| error.to_string())?;
        if values.is_empty() || values.len() % 3 != 0 {
            return Err("Daemon returned an invalid keyboard-zone color list".into());
        }
        Ok(values
            .chunks_exact(3)
            .map(|color| (color[0], color[1], color[2]))
            .collect())
    }

    pub fn set_keyboard_color(&self, red: u8, green: u8, blue: u8) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("SetKeyboardColor", &(red, green, blue))
            .map_err(|e| e.to_string())
    }

    pub fn set_keyboard_zone_colors(&self, colors: &[(u8, u8, u8)]) -> Result<(), String> {
        let values: Vec<u8> = colors
            .iter()
            .flat_map(|(red, green, blue)| [*red, *green, *blue])
            .collect();
        self.proxy()?
            .call::<_, _, ()>("SetKeyboardZoneColors", &(values))
            .map_err(|error| error.to_string())
    }

    pub fn set_keyboard_color_transient(&self, red: u8, green: u8, blue: u8) -> Result<(), String> {
        self.proxy()?
            .call::<_, _, ()>("SetKeyboardColorTransient", &(red, green, blue))
            .map_err(|e| e.to_string())
    }

    pub fn set_fan_max(&self) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("SetFanMax", &())
            .map_err(|e| e.to_string())
    }

    pub fn set_fan_auto(&self) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("SetFanAuto", &())
            .map_err(|e| e.to_string())
    }

    pub fn set_fan_curve(&self, points: [u8; 8]) -> Result<(), String> {
        let proxy = self.proxy()?;
        proxy
            .call::<_, _, ()>("SetFanCurve", &(points.to_vec()))
            .map_err(|e| e.to_string())
    }

    pub fn fan_max_selected(&self) -> Result<bool, String> {
        let proxy = self.proxy()?;
        proxy
            .call("GetFanMaxSelected", &())
            .map_err(|e| e.to_string())
    }

    pub fn fan_mode_status(&self) -> Result<u8, String> {
        self.proxy()?
            .call("GetFanModeStatus", &())
            .map_err(|error| error.to_string())
    }

    pub fn fan_curve_selected(&self) -> Result<bool, String> {
        let proxy = self.proxy()?;
        proxy
            .call("GetFanCurveSelected", &())
            .map_err(|e| e.to_string())
    }

    pub fn fan_curve_points(&self) -> Result<[u8; 8], String> {
        let proxy = self.proxy()?;
        let points: Vec<u8> = proxy
            .call("GetFanCurvePoints", &())
            .map_err(|e| e.to_string())?;
        points
            .try_into()
            .map_err(|_| "Daemon returned an invalid fan curve".to_string())
    }

    pub fn stop_animation(&self) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("StopAnimation", &())
            .map_err(|e| e.to_string())
    }

    pub fn breathing_selected(&self) -> Result<bool, String> {
        let proxy = self.proxy()?;
        proxy
            .call("GetBreathingSelected", &())
            .map_err(|e| e.to_string())
    }
}
