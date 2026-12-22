#[derive(Debug, Clone, Copy)]
pub struct HardwareCapabilities {
    pub rgb_keyboard: bool,
    /// Number of separately addressable RGB keyboard zones (1, 3, or 0).
    pub keyboard_rgb_zones: u8,
    pub experimental_rgb_keyboard: bool,
    pub rgb_animations: bool,
    pub breathing: bool,
    pub wave: bool,
    pub fan_modes: bool,
    pub experimental_fan_modes: bool,
    pub software_fan_curves: bool,
    pub flexicharger: bool,
    pub battery_health_mode: bool,
    pub system_switches: bool,
    pub performance_modes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FanModeStatus {
    Automatic,
    Maximum,
    SoftwareCurve,
    External,
    Unknown,
}

impl FanModeStatus {
    pub const fn dbus_code(self) -> u8 {
        match self {
            Self::Automatic => 0,
            Self::Maximum => 1,
            Self::SoftwareCurve => 2,
            Self::External => 3,
            Self::Unknown => 4,
        }
    }
}

/// A performance mode reported by a model backend.
///
/// Mode IDs and labels are device-specific; generic UI code must not infer
/// either from a shared numeric range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceModeStatus {
    pub id: u8,
    pub name: Option<String>,
}

pub trait HardwareBackend: Send + Sync {
    fn capabilities(&self) -> HardwareCapabilities;

    fn get_keyboard_brightness(&self) -> Result<u8, String>;
    /// Read the brightness currently exposed by the kernel LED device.
    /// This can differ from the saved target while the inactivity fade runs,
    /// or when a desktop environment changes brightness outside this app.
    fn get_current_keyboard_brightness(&self) -> Result<u8, String> {
        self.get_keyboard_brightness()
    }
    fn set_keyboard_brightness(&self, value: u8) -> Result<(), String>;
    fn set_keyboard_brightness_transient(&self, value: u8) -> Result<(), String> {
        self.set_keyboard_brightness(value)
    }

    fn get_keyboard_color(&self) -> Result<(u8, u8, u8), String>;
    /// Apply one uniform RGB color across the whole keyboard.
    fn set_keyboard_color(&self, r: u8, g: u8, b: u8) -> Result<(), String>;
    fn get_keyboard_zone_colors(&self) -> Result<Vec<(u8, u8, u8)>, String> {
        self.get_keyboard_color().map(|color| vec![color])
    }
    fn set_keyboard_zone_colors(&self, colors: &[(u8, u8, u8)]) -> Result<(), String> {
        if colors.len() != 1 {
            return Err("Independent keyboard zones are unavailable on this device".into());
        }
        let (r, g, b) = colors[0];
        self.set_keyboard_color(r, g, b)
    }
    /// Apply a frame for a temporary effect without changing persisted color state.
    fn set_keyboard_color_transient(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.set_keyboard_color(r, g, b)
    }

    fn get_cpu_temperature(&self) -> Result<i32, String>;
    fn get_gpu_temperature(&self) -> Result<i32, String>;
    fn get_cpu_fan_rpm(&self) -> Result<i32, String>;
    fn get_gpu_fan_rpm(&self) -> Result<i32, String>;

    /// Firmware charging thresholds, when the model exposes them.
    fn get_flexicharger_status(&self) -> Result<(bool, u8, u8, Vec<u8>, Vec<u8>), String> {
        Err("FlexiCharger status is unavailable on this device".into())
    }

    /// Apply a firmware charging window. Only values reported by the firmware
    /// are accepted; the driver verifies the change and reports the result.
    fn set_flexicharger_limits(&self, _enabled: bool, _start: u8, _stop: u8) -> Result<(), String> {
        Err("FlexiCharger limits are unavailable on this device".into())
    }

    /// Read the firmware-managed battery health charging mode when a kernel
    /// driver exposes a supported, writable interface for it.
    fn get_battery_health_mode(&self) -> Result<bool, String> {
        Err("Battery health mode is unavailable on this device".into())
    }

    /// Change battery health mode only after an explicit user action.
    fn set_battery_health_mode(&self, _enabled: bool) -> Result<(), String> {
        Err("Battery health mode is unavailable on this device".into())
    }

    /// Read the current performance mode ID when this backend supports it.
    fn get_performance_mode(&self) -> Result<Option<u8>, String> {
        Err("Performance mode status is unavailable on this device".into())
    }

    /// Read the current performance mode with an optional backend-provided
    /// label. Backends may keep their existing ID-only implementation; labels
    /// belong to the device backend that knows the model's mapping.
    fn get_performance_mode_status(&self) -> Result<Option<PerformanceModeStatus>, String> {
        self.get_performance_mode().map(|mode| {
            mode.map(|id| PerformanceModeStatus { id, name: None })
        })
    }

    /// Return the selectable profiles reported by this model backend.
    fn get_performance_mode_options(&self) -> Result<Vec<PerformanceModeStatus>, String> {
        Ok(Vec::new())
    }

    /// Apply a mode only through a model backend that exposes a verified
    /// firmware setter. A mode change is never inferred from selection alone.
    fn set_performance_mode(&self, _mode: u8) -> Result<(), String> {
        Err("Performance mode control is unavailable on this device".into())
    }

    fn set_fan_max(&self) -> Result<(), String>;
    fn set_fan_auto(&self) -> Result<(), String>;
    fn set_fan_curve(&self, points: [u8; 8]) -> Result<(), String>;
    fn get_fan_curve_points(&self) -> [u8; 8] {
        crate::state::DEFAULT_FAN_CURVE
    }
    fn fan_curve_tick(&self) {}
    fn fan_max_selected(&self) -> bool {
        false
    }
    fn fan_mode_status(&self) -> FanModeStatus {
        if self.fan_curve_selected() {
            FanModeStatus::SoftwareCurve
        } else if self.fan_max_selected() {
            FanModeStatus::Maximum
        } else {
            FanModeStatus::Automatic
        }
    }
    fn fan_curve_selected(&self) -> bool {
        false
    }
}
