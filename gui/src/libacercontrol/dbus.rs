use zbus::blocking::{Connection, Proxy};

const SERVICE: &str = "io.github.stanlysilas.AcerControl";
const PATH: &str = "/io/github/stanlysilas/AcerControl";
const INTERFACE: &str = "io.github.stanlysilas.AcerControl";

pub struct AcerControlDBus {
    connection: Connection,
}

impl AcerControlDBus {
    pub fn new() -> Result<Self, String> {
        let connection = Connection::system()
            .map_err(|e| e.to_string())?;

        Ok(Self { connection })
    }

    fn proxy(&self) -> Result<Proxy<'_>, String> {
        Proxy::new(
            &self.connection,
            SERVICE,
            PATH,
            INTERFACE,
        )
        .map_err(|e| e.to_string())
    }

    pub fn version(&self) -> Result<String, String> {
        let proxy = self.proxy()?;

        proxy.call("GetVersion", &()).map_err(|e| e.to_string())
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

    // Temporarily hidden with the Performance Modes UI; keep for later restoration.
    // pub fn performance_mode_details(&self) -> Result<Option<(u8, String)>, String> {
    //     let (known, id, name): (bool, u8, String) = self
    //         .proxy()?
    //         .call("GetPerformanceModeDetails", &())
    //         .map_err(|e| e.to_string())?;
    //     Ok(known.then_some((id, name)))
    // }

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

    pub fn set_keyboard_color(
        &self,
        red: u8,
        green: u8,
        blue: u8,
    ) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>(
                "SetKeyboardColor",
                &(red, green, blue),
            )
            .map_err(|e| e.to_string())
    }

    pub fn set_keyboard_color_transient(
        &self,
        red: u8,
        green: u8,
        blue: u8,
    ) -> Result<(), String> {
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
        proxy.call::<_, _, ()>("SetFanCurve", &(points.to_vec())).map_err(|e| e.to_string())
    }

    pub fn fan_max_selected(&self) -> Result<bool, String> {
        let proxy = self.proxy()?;
        proxy
            .call("GetFanMaxSelected", &())
            .map_err(|e| e.to_string())
    }

    pub fn fan_curve_selected(&self) -> Result<bool, String> {
        let proxy = self.proxy()?;
        proxy.call("GetFanCurveSelected", &()).map_err(|e| e.to_string())
    }

    pub fn fan_curve_points(&self) -> Result<[u8; 8], String> {
        let proxy = self.proxy()?;
        let points: Vec<u8> = proxy.call("GetFanCurvePoints", &()).map_err(|e| e.to_string())?;
        points.try_into().map_err(|_| "Daemon returned an invalid fan curve".to_string())
    }

    pub fn start_breathing(&self) -> Result<(), String> {
        let proxy = self.proxy()?;

        proxy
            .call::<_, _, ()>("StartBreathing", &())
            .map_err(|e| e.to_string())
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
