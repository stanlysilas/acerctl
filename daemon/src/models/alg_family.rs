use crate::animation::HardwareAnimationBackend;
use crate::backend::{HardwareBackend, HardwareCapabilities, PerformanceModeStatus};
use crate::ffi;
use crate::models::flexicharger;
use crate::models::performance;
use crate::models::platform_profile;
use crate::state::{DEFAULT_FAN_CURVE, StateStore, UserState};
use crate::sysfs::SysfsBackend;

use std::os::raw::c_int;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct AlgFamilyBackend {
    inner: SysfsBackend,
    context: *mut ffi::AcerContext,
    current_color: Arc<Mutex<(u8, u8, u8)>>,
    current_zone_colors: Arc<Mutex<[(u8, u8, u8); 3]>>,
    animation_running: Arc<AtomicBool>,
    saved_brightness: AtomicU8,
    fan_max: AtomicBool,
    fan_curve: AtomicBool,
    fan_modes_available: AtomicBool,
    fan_control_lock: Mutex<()>,
    fan_curve_points: Mutex<Option<[u8; 8]>>,
    animation_thread: Mutex<Option<JoinHandle<()>>>,
    state: StateStore,
    policy: BackendPolicy,
}

#[derive(Clone, Copy)]
struct BackendPolicy {
    fan_modes: bool,
    experimental_fan_modes: bool,
    software_fan_curves: bool,
    flexicharger: bool,
    system_switches: bool,
    performance_modes: bool,
    force_auto_on_startup: bool,
}

impl BackendPolicy {
    fn alg_family() -> Self {
        Self {
            fan_modes: true,
            experimental_fan_modes: false,
            software_fan_curves: true,
            flexicharger: true,
            system_switches: true,
            performance_modes: true,
            force_auto_on_startup: false,
        }
    }

    fn aspire7() -> Self {
        Self {
            fan_modes: true,
            experimental_fan_modes: true,
            software_fan_curves: false,
            flexicharger: false,
            system_switches: false,
            performance_modes: false,
            force_auto_on_startup: true,
        }
    }
}

impl AlgFamilyBackend {
    pub fn new() -> Result<Self, String> {
        Self::new_with_policy(BackendPolicy::alg_family())
    }

    pub fn new_aspire7() -> Result<Self, String> {
        Self::new_with_policy(BackendPolicy::aspire7())
    }

    fn new_with_policy(policy: BackendPolicy) -> Result<Self, String> {
        let context = unsafe { ffi::acer_open() };

        if context.is_null() {
            return Err("Failed to open Acer Ctl hardware context".into());
        }

        let inner = SysfsBackend::new();
        let state = StateStore::new()?;

        let color = inner.get_keyboard_color().unwrap_or((255, 255, 255));
        let mut detected_zone_colors = [(color.0, color.1, color.2); 3];
        if inner.keyboard_rgb_zone_count() == 3 {
            if let Ok(colors) = inner.get_keyboard_zone_colors() {
                if colors.len() == 3 {
                    detected_zone_colors.copy_from_slice(&colors);
                }
            }
        }

        let brightness = inner.get_keyboard_brightness().unwrap_or(100);

        let saved = match state.load() {
            Ok(saved) => saved,
            Err(error) => {
                eprintln!("Could not restore saved preferences: {error}");
                None
            }
        };
        let restored =
            saved.unwrap_or_else(|| UserState::defaults(color.0, color.1, color.2, brightness));

        if saved.is_some() {
            if inner.keyboard_rgb_zone_count() == 3 {
                let _ = inner.set_keyboard_zone_colors(&restored.zone_colors);
            } else {
                let _ = inner.set_keyboard_color(restored.r, restored.g, restored.b);
            }
            let _ = inner.set_keyboard_brightness(restored.brightness);
        }

        let zone_colors = if saved.is_some() {
            restored.zone_colors
        } else {
            detected_zone_colors
        };
        let primary_color = zone_colors[0];

        let backend = Self {
            inner,
            context,
            current_color: Arc::new(Mutex::new(primary_color)),
            current_zone_colors: Arc::new(Mutex::new(zone_colors)),
            animation_running: Arc::new(AtomicBool::new(false)),
            saved_brightness: AtomicU8::new(restored.brightness),
            fan_max: AtomicBool::new(!policy.force_auto_on_startup && restored.fan_max),
            fan_curve: AtomicBool::new(false),
            fan_modes_available: AtomicBool::new(policy.fan_modes),
            fan_control_lock: Mutex::new(()),
            fan_curve_points: Mutex::new(Some(restored.fan_curve_points)),
            animation_thread: Mutex::new(None),
            state,
            policy,
        };

        if policy.force_auto_on_startup {
            if let Err(error) = backend.set_fan_auto() {
                backend.fan_modes_available.store(false, Ordering::Relaxed);
                eprintln!(
                    "Could not set Aspire 7 firmware fans to Automatic at startup; experimental fan controls are disabled: {error}"
                );
            }
        } else if saved.is_some() {
            let fan_result = if restored.fan_curve {
                backend.set_fan_curve(restored.fan_curve_points)
            } else if restored.fan_max {
                backend.set_fan_max()
            } else {
                backend.set_fan_auto()
            };
            if let Err(error) = fan_result {
                eprintln!("Could not restore the saved fan mode: {error}");
                if restored.fan_curve {
                    let _ = backend.set_fan_auto();
                }
            }
        }
        if restored.breathing {
            if let Err(error) = backend.start_breathing() {
                eprintln!("Could not restore the saved breathing effect: {error}");
            }
        }

        Ok(backend)
    }

    fn stop_animation_internal(&self) {
        self.animation_running.store(false, Ordering::SeqCst);

        if let Ok(mut handle) = self.animation_thread.lock() {
            if let Some(thread) = handle.take() {
                let _ = thread.join();
            }
        }
    }

    fn save_current_state(&self) -> Result<(), String> {
        let color = self
            .current_color
            .lock()
            .map_err(|_| "Failed to lock keyboard color state".to_string())?;

        self.state.save(UserState {
            r: color.0,
            g: color.1,
            b: color.2,
            zone_colors: *self
                .current_zone_colors
                .lock()
                .map_err(|_| "Failed to lock keyboard zone state".to_string())?,
            brightness: self.saved_brightness.load(Ordering::Relaxed),
            fan_max: self.fan_max.load(Ordering::Relaxed),
            fan_curve: self.fan_curve.load(Ordering::Relaxed),
            fan_curve_points: self
                .fan_curve_points
                .lock()
                .map(|points| points.unwrap_or(DEFAULT_FAN_CURVE))
                .unwrap_or(DEFAULT_FAN_CURVE),
            breathing: self.animation_running.load(Ordering::Relaxed),
        })
    }

    fn scale_color(color: (u8, u8, u8), intensity: u8) -> (u8, u8, u8) {
        let scale = intensity as u16;

        (
            ((color.0 as u16 * scale) / 100) as u8,
            ((color.1 as u16 * scale) / 100) as u8,
            ((color.2 as u16 * scale) / 100) as u8,
        )
    }

    fn stop_fan_curve(&self) {
        self.fan_curve.store(false, Ordering::Relaxed);
    }

    fn apply_curve_points(&self, points: [u8; 8]) -> Result<(), String> {
        validate_fan_curve(&points)?;
        let cpu_temp = self.get_cpu_temperature()?;
        let gpu_temp = self.get_gpu_temperature()?;
        if cpu_temp >= 90 {
            return Err(format!(
                "CPU is {cpu_temp}°C; custom fan control is disabled at 90°C"
            ));
        }
        let cpu_duty = curve_duty(&points[0..4], cpu_temp);
        let gpu_duty = curve_duty(&points[4..8], gpu_temp);
        let result =
            unsafe { ffi::acer_fan_set_manual(self.context, cpu_duty as c_int, gpu_duty as c_int) };
        if result < 0 {
            return Err(format!("Manual fan command failed ({result})"));
        }
        Ok(())
    }
}

impl Drop for AlgFamilyBackend {
    fn drop(&mut self) {
        self.animation_running.store(false, Ordering::SeqCst);

        if self.fan_curve.load(Ordering::Relaxed) && !self.context.is_null() {
            unsafe {
                ffi::acer_fan_manual_auto(self.context);
            }
        }

        if let Ok(mut handle) = self.animation_thread.lock() {
            if let Some(thread) = handle.take() {
                let _ = thread.join();
            }
        }

        if !self.context.is_null() {
            unsafe {
                ffi::acer_close(self.context);
            }
        }
    }
}

unsafe impl Send for AlgFamilyBackend {}
unsafe impl Sync for AlgFamilyBackend {}

impl Default for AlgFamilyBackend {
    fn default() -> Self {
        Self::new().expect("Failed to initialize ALG family backend")
    }
}

impl HardwareBackend for AlgFamilyBackend {
    fn capabilities(&self) -> HardwareCapabilities {
        let fan_modes = self.fan_modes_available.load(Ordering::Relaxed);
        HardwareCapabilities {
            rgb_keyboard: true,
            keyboard_rgb_zones: self.inner.keyboard_rgb_zone_count(),
            experimental_rgb_keyboard: false,
            rgb_animations: true,
            breathing: true,
            wave: false,
            fan_modes,
            experimental_fan_modes: fan_modes && self.policy.experimental_fan_modes,
            software_fan_curves: fan_modes && self.policy.software_fan_curves,
            flexicharger: self.policy.flexicharger,
            battery_health_mode: false,
            system_switches: self.policy.system_switches,
            performance_modes: (self.policy.performance_modes && performance::can_set_mode())
                || platform_profile::can_set_mode(),
        }
    }

    fn get_keyboard_brightness(&self) -> Result<u8, String> {
        Ok(self.saved_brightness.load(Ordering::Relaxed))
    }

    fn get_current_keyboard_brightness(&self) -> Result<u8, String> {
        self.inner.get_keyboard_brightness()
    }

    fn set_keyboard_brightness(&self, value: u8) -> Result<(), String> {
        self.stop_animation_internal();

        let zone_colors = self
            .current_zone_colors
            .lock()
            .map_err(|_| "Failed to lock keyboard zone state".to_string())?;
        let zone_count = self.inner.keyboard_rgb_zone_count() as usize;
        if zone_count == 3 {
            self.inner.set_keyboard_zone_colors(&zone_colors[..zone_count])?;
        } else {
            self.inner
                .set_keyboard_color(zone_colors[0].0, zone_colors[0].1, zone_colors[0].2)?;
        }
        drop(zone_colors);

        self.inner.set_keyboard_brightness(value)?;

        self.saved_brightness.store(value, Ordering::Relaxed);

        self.save_current_state()
    }

    fn set_keyboard_brightness_transient(&self, value: u8) -> Result<(), String> {
        self.inner.set_keyboard_brightness(value)
    }

    fn get_keyboard_color(&self) -> Result<(u8, u8, u8), String> {
        self.current_color
            .lock()
            .map(|color| *color)
            .map_err(|_| "Failed to lock keyboard color state".to_string())
    }

    fn set_keyboard_color(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.stop_animation_internal();

        self.inner.set_keyboard_color(r, g, b)?;

        {
            let mut color = self
                .current_color
                .lock()
                .map_err(|_| "Failed to lock keyboard color state".to_string())?;

            *color = (r, g, b);
        }
        if let Ok(mut colors) = self.current_zone_colors.lock() {
            *colors = [(r, g, b); 3];
        }

        self.save_current_state()
    }

    fn get_keyboard_zone_colors(&self) -> Result<Vec<(u8, u8, u8)>, String> {
        let zone_count = self.inner.keyboard_rgb_zone_count() as usize;
        if zone_count == 0 {
            return Err("Keyboard RGB zones are unavailable".into());
        }
        self.current_zone_colors
            .lock()
            .map(|colors| colors[..zone_count].to_vec())
            .map_err(|_| "Failed to lock keyboard zone state".to_string())
    }

    fn set_keyboard_zone_colors(&self, colors: &[(u8, u8, u8)]) -> Result<(), String> {
        self.stop_animation_internal();
        let zone_count = self.inner.keyboard_rgb_zone_count() as usize;
        if zone_count == 0 || colors.len() != zone_count {
            return Err("Keyboard RGB zone count does not match the detected hardware".into());
        }
        self.inner.set_keyboard_zone_colors(colors)?;

        let mut saved_colors = [(colors[0]); 3];
        saved_colors[..zone_count].copy_from_slice(colors);
        if let Ok(mut state) = self.current_zone_colors.lock() {
            *state = saved_colors;
        }
        if let Ok(mut color) = self.current_color.lock() {
            *color = colors[0];
        }
        self.save_current_state()
    }

    fn set_keyboard_color_transient(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        if self.animation_running.load(Ordering::Relaxed) {
            return Err("Breathing is active".into());
        }
        self.inner.set_keyboard_color(r, g, b)
    }

    fn get_cpu_temperature(&self) -> Result<i32, String> {
        let mut temperature: c_int = 0;

        let result = unsafe { ffi::acer_cpu_temperature(self.context, &mut temperature) };

        if result >= 0 && temperature > 0 {
            return Ok(temperature);
        }

        crate::hwmon::cpu_temperature().map_err(|fallback| {
            format!("Failed to read CPU temperature from firmware and {fallback}")
        })
    }

    fn get_gpu_temperature(&self) -> Result<i32, String> {
        let mut temperature: c_int = 0;

        let result = unsafe { ffi::acer_gpu_temperature(self.context, &mut temperature) };

        if result >= 0 && temperature > 0 {
            return Ok(temperature);
        }

        crate::hwmon::gpu_temperature().map_err(|fallback| {
            format!("Failed to read GPU temperature from firmware and {fallback}")
        })
    }

    fn get_cpu_fan_rpm(&self) -> Result<i32, String> {
        let mut rpm: c_int = 0;

        let result = unsafe { ffi::acer_cpu_fan_rpm(self.context, &mut rpm) };

        if result < 0 {
            return Err("Failed to read CPU fan RPM".into());
        }

        Ok(rpm)
    }

    fn get_gpu_fan_rpm(&self) -> Result<i32, String> {
        let mut rpm: c_int = 0;

        let result = unsafe { ffi::acer_gpu_fan_rpm(self.context, &mut rpm) };

        if result < 0 {
            return Err("Failed to read GPU fan RPM".into());
        }

        Ok(rpm)
    }

    fn get_flexicharger_status(&self) -> Result<(bool, u8, u8, Vec<u8>, Vec<u8>), String> {
        if !self.policy.flexicharger {
            return Err("FlexiCharger is disabled for this hardware model".into());
        }
        flexicharger::read_status()
    }

    fn set_flexicharger_limits(&self, enabled: bool, start: u8, stop: u8) -> Result<(), String> {
        if !self.policy.flexicharger {
            return Err("FlexiCharger writes are disabled for this hardware model".into());
        }
        flexicharger::write_limits(enabled, start, stop)
    }

    fn get_performance_mode(&self) -> Result<Option<u8>, String> {
        self.get_performance_mode_status()
            .map(|mode| mode.map(|status| status.id))
    }

    fn get_performance_mode_status(&self) -> Result<Option<PerformanceModeStatus>, String> {
        if self.policy.performance_modes && performance::can_set_mode() {
            return performance::read_status().map(|mode| {
                mode.map(|id| PerformanceModeStatus {
                    id,
                    name: match id {
                        0 => Some("Quiet".to_string()),
                        1 => Some("Power saving".to_string()),
                        2 => Some("Performance".to_string()),
                        3 => Some("Entertainment".to_string()),
                        _ => None,
                    },
                })
            });
        }
        if platform_profile::can_set_mode() {
            return platform_profile::read_status();
        }
        if self.policy.performance_modes {
            return performance::read_status()
                .map(|mode| mode.map(|id| PerformanceModeStatus { id, name: None }));
        }
        Err("Performance status is disabled for this hardware model".into())
    }

    fn get_performance_mode_options(&self) -> Result<Vec<PerformanceModeStatus>, String> {
        if self.policy.performance_modes && performance::can_set_mode() {
            return Ok(vec![
                PerformanceModeStatus {
                    id: 0,
                    name: Some("Quiet".into()),
                },
                PerformanceModeStatus {
                    id: 1,
                    name: Some("Power saving".into()),
                },
                PerformanceModeStatus {
                    id: 2,
                    name: Some("Performance".into()),
                },
                PerformanceModeStatus {
                    id: 3,
                    name: Some("Entertainment".into()),
                },
            ]);
        }
        platform_profile::options()
    }

    fn set_performance_mode(&self, mode: u8) -> Result<(), String> {
        if self.policy.performance_modes && performance::can_set_mode() {
            if mode > 3 {
                return Err("Unsupported performance profile ID".into());
            }
            if mode >= 2 && performance::read_status()? != Some(mode) {
                performance::check_thermal_headroom(self.get_cpu_temperature())?;
            }
            return performance::set_mode(mode);
        }
        if platform_profile::requires_external_power(mode)
            && !platform_profile::read_status()?.is_some_and(|current| current.id == mode)
        {
            performance::check_thermal_headroom(self.get_cpu_temperature())?;
        }
        platform_profile::set_mode(mode)
    }

    fn set_fan_max(&self) -> Result<(), String> {
        if !self.fan_modes_available.load(Ordering::Relaxed) {
            return Err("Fan mode controls are unavailable on this hardware model".into());
        }
        let _control = self
            .fan_control_lock
            .lock()
            .map_err(|_| "Fan control lock failed".to_string())?;
        self.stop_fan_curve();
        let result = unsafe { ffi::acer_fan_max(self.context) };

        if result < 0 {
            return Err("Failed to set maximum fan mode".into());
        }

        self.fan_max.store(true, Ordering::Relaxed);
        self.fan_curve.store(false, Ordering::Relaxed);
        self.save_current_state()
    }

    fn set_fan_auto(&self) -> Result<(), String> {
        if !self.fan_modes_available.load(Ordering::Relaxed) {
            return Err("Fan mode controls are unavailable on this hardware model".into());
        }
        let _control = self
            .fan_control_lock
            .lock()
            .map_err(|_| "Fan control lock failed".to_string())?;
        let was_curve = self.fan_curve.load(Ordering::Relaxed);
        self.stop_fan_curve();
        let result = unsafe {
            if was_curve {
                ffi::acer_fan_manual_auto(self.context)
            } else {
                ffi::acer_fan_auto(self.context)
            }
        };

        if result < 0 {
            return Err("Failed to restore automatic fan mode".into());
        }

        self.fan_max.store(false, Ordering::Relaxed);
        self.fan_curve.store(false, Ordering::Relaxed);
        self.save_current_state()
    }

    fn set_fan_curve(&self, points: [u8; 8]) -> Result<(), String> {
        if !self.policy.software_fan_curves {
            return Err("Software fan curves are disabled for this hardware model".into());
        }
        if !self.fan_modes_available.load(Ordering::Relaxed) {
            return Err("Fan mode controls are unavailable on this hardware model".into());
        }
        let _control = self
            .fan_control_lock
            .lock()
            .map_err(|_| "Fan control lock failed".to_string())?;
        self.apply_curve_points(points)?;
        *self
            .fan_curve_points
            .lock()
            .map_err(|_| "Fan curve state lock failed".to_string())? = Some(points);
        self.fan_max.store(false, Ordering::Relaxed);
        self.fan_curve.store(true, Ordering::Relaxed);
        self.save_current_state()
    }

    fn get_fan_curve_points(&self) -> [u8; 8] {
        self.fan_curve_points
            .lock()
            .map(|points| points.unwrap_or(DEFAULT_FAN_CURVE))
            .unwrap_or(DEFAULT_FAN_CURVE)
    }

    fn fan_curve_tick(&self) {
        if !self.policy.software_fan_curves {
            return;
        }
        let Ok(_control) = self.fan_control_lock.lock() else {
            return;
        };
        if !self.fan_curve.load(Ordering::Relaxed) {
            return;
        }
        let points = self.fan_curve_points.lock().ok().and_then(|points| *points);
        let Some(points) = points else {
            self.stop_fan_curve();
            return;
        };
        if let Err(error) = self.apply_curve_points(points) {
            eprintln!("Fan curve stopped: {error}; restoring firmware fan control");
            let result = unsafe { ffi::acer_fan_manual_auto(self.context) };
            if result < 0 {
                eprintln!("Could not restore automatic fan control ({result})");
            }
            self.fan_curve.store(false, Ordering::Relaxed);
            self.fan_max.store(false, Ordering::Relaxed);
            let _ = self.save_current_state();
        }
    }

    fn fan_max_selected(&self) -> bool {
        self.fan_max.load(Ordering::Relaxed)
    }

    fn fan_curve_selected(&self) -> bool {
        self.fan_curve.load(Ordering::Relaxed)
    }
}

fn validate_fan_curve(points: &[u8; 8]) -> Result<(), String> {
    for channel in points.chunks_exact(4) {
        if !(30..=99).contains(&channel[0])
            || !(31..=100).contains(&channel[2])
            || channel[2] <= channel[0]
        {
            return Err("Curve temperatures must increase from 30°C through 100°C".into());
        }
        if !(20..=100).contains(&channel[1])
            || !(20..=100).contains(&channel[3])
            || channel[3] < channel[1]
        {
            return Err("Curve duties must increase from 20% through 100%".into());
        }
    }
    Ok(())
}

fn curve_duty(points: &[u8], temperature: i32) -> u8 {
    let (t1, d1, t2, d2) = (
        points[0] as i32,
        points[1] as i32,
        points[2] as i32,
        points[3] as i32,
    );
    if temperature <= t1 {
        return d1 as u8;
    }
    if temperature >= t2 {
        return d2 as u8;
    }
    let numerator = (temperature - t1) * (d2 - d1);
    (d1 + (numerator + (t2 - t1) / 2) / (t2 - t1)).clamp(20, 100) as u8
}

#[cfg(test)]
mod fan_curve_tests {
    use super::{curve_duty, validate_fan_curve};

    #[test]
    fn curve_interpolates_and_holds_endpoints() {
        let curve = [40, 30, 80, 90];
        assert_eq!(curve_duty(&curve, 20), 30);
        assert_eq!(curve_duty(&curve, 60), 60);
        assert_eq!(curve_duty(&curve, 90), 90);
    }

    #[test]
    fn curve_rejects_decreasing_duty() {
        let curve = [40, 60, 80, 55, 40, 30, 80, 90];
        assert!(validate_fan_curve(&curve).is_err());
    }
}

impl HardwareAnimationBackend for AlgFamilyBackend {
    fn start_breathing(&self) -> Result<(), String> {
        self.stop_animation_internal();

        let mut animation_thread = self
            .animation_thread
            .lock()
            .map_err(|_| "Failed to lock animation state".to_string())?;
        self.animation_running.store(true, Ordering::SeqCst);
        if let Err(error) = self.save_current_state() {
            self.animation_running.store(false, Ordering::SeqCst);
            return Err(error);
        }

        let running = Arc::clone(&self.animation_running);

        let colors = Arc::clone(&self.current_zone_colors);

        let inner = SysfsBackend::new();

        running.store(true, Ordering::SeqCst);

        let handle = thread::spawn(move || {
            let mut intensity: i32 = 255;
            let mut decreasing = true;

            while running.load(Ordering::SeqCst) {
                let base_colors = match colors.lock() {
                    Ok(value) => *value,
                    Err(_) => break,
                };

                let animated_colors = base_colors.map(|color| {
                    Self::scale_color(color, ((intensity * 100) / 255) as u8)
                });
                let zone_count = inner.keyboard_rgb_zone_count() as usize;
                let result = if zone_count == 3 {
                    inner.set_keyboard_zone_colors(&animated_colors[..zone_count])
                } else {
                    inner.set_keyboard_color(
                        animated_colors[0].0,
                        animated_colors[0].1,
                        animated_colors[0].2,
                    )
                };

                if result.is_err() {
                    break;
                }

                if decreasing {
                    intensity -= 8;

                    if intensity <= 0 {
                        intensity = 0;
                        decreasing = false;
                    }
                } else {
                    intensity += 8;

                    if intensity >= 255 {
                        intensity = 255;
                        decreasing = true;
                    }
                }

                thread::sleep(Duration::from_millis(25));
            }
        });

        *animation_thread = Some(handle);

        Ok(())
    }

    fn stop_animation(&self) -> Result<(), String> {
        self.stop_animation_internal();

        let colors = self
            .current_zone_colors
            .lock()
            .map_err(|_| "Failed to lock keyboard zone state".to_string())?;
        let zone_count = self.inner.keyboard_rgb_zone_count() as usize;
        if zone_count == 3 {
            self.inner.set_keyboard_zone_colors(&colors[..zone_count])?;
        } else {
            self.inner.set_keyboard_color(colors[0].0, colors[0].1, colors[0].2)?;
        }
        drop(colors);

        self.save_current_state()
    }

    fn breathing_selected(&self) -> bool {
        self.animation_running.load(Ordering::Relaxed)
    }
}
