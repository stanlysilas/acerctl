use std::sync::Arc;

use crate::animation::HardwareAnimationBackend;
use crate::backend::{FanModeStatus, HardwareBackend, HardwareCapabilities, PerformanceModeStatus};
use crate::keyboard_remap::{self, KeyboardRemapManager, Mapping};

pub struct AcerService {
    backend: Arc<dyn HardwareBackend>,
    animation_backend: Arc<dyn HardwareAnimationBackend>,
    backend_name: String,
    keyboard_remap: KeyboardRemapManager,
}

impl AcerService {
    pub fn new(
        backend: Arc<dyn HardwareBackend>,
        animation_backend: Arc<dyn HardwareAnimationBackend>,
        backend_name: String,
    ) -> Self {
        Self {
            backend,
            animation_backend,
            backend_name,
            keyboard_remap: KeyboardRemapManager::default(),
        }
    }

    pub fn get_hardware_backend(&self) -> &str {
        &self.backend_name
    }

    pub fn get_hardware_capabilities(&self) -> HardwareCapabilities {
        self.backend.capabilities()
    }

    pub fn get_keyboard_rgb_zone_count(&self) -> u8 {
        self.backend.capabilities().keyboard_rgb_zones
    }

    pub fn get_key_remap_device_status(&self) -> String {
        keyboard_remap::internal_keyboard_status()
    }

    pub fn get_key_remap_status(&self) -> String {
        self.keyboard_remap.status()
    }

    pub fn test_key_remap(&self, source: u16, targets: Vec<u16>) -> Result<(), String> {
        self.keyboard_remap.test(Mapping { source, targets })
    }

    pub fn activate_key_remap(&self, source: u16, targets: Vec<u16>) -> Result<(), String> {
        self.keyboard_remap.activate(Mapping { source, targets })
    }

    pub fn confirm_key_remap_test(&self) -> Result<(), String> {
        self.keyboard_remap.confirm()
    }

    pub fn keep_key_remap_alive(&self) {
        self.keyboard_remap.keep_alive();
    }

    pub fn stop_key_remap(&self) {
        self.keyboard_remap.stop();
    }

    pub fn get_keyboard_brightness(
        &self,
    ) -> Result<u8, String> {
        self.backend.get_keyboard_brightness()
    }

    pub fn get_current_keyboard_brightness(&self) -> Result<u8, String> {
        self.backend.get_current_keyboard_brightness()
    }

    pub fn set_keyboard_brightness(
        &self,
        value: u8,
    ) -> Result<(), String> {
        self.backend.set_keyboard_brightness(value)
    }

    pub fn set_keyboard_brightness_transient(
        &self,
        value: u8,
    ) -> Result<(), String> {
        self.backend.set_keyboard_brightness_transient(value)
    }

    pub fn get_keyboard_color(
        &self,
    ) -> Result<(u8, u8, u8), String> {
        self.backend.get_keyboard_color()
    }

    pub fn get_keyboard_zone_colors(&self) -> Result<Vec<(u8, u8, u8)>, String> {
        self.backend.get_keyboard_zone_colors()
    }

    pub fn set_keyboard_zone_colors(&self, colors: Vec<(u8, u8, u8)>) -> Result<(), String> {
        self.backend.set_keyboard_zone_colors(&colors)
    }

    pub fn get_flexicharger_status(&self) -> Result<(bool, u8, u8, Vec<u8>, Vec<u8>), String> {
        self.backend.get_flexicharger_status()
    }

    pub fn set_flexicharger_limits(
        &self,
        enabled: bool,
        start: u8,
        stop: u8,
    ) -> Result<(), String> {
        self.backend.set_flexicharger_limits(enabled, start, stop)
    }

    pub fn get_battery_health_mode(&self) -> Result<bool, String> {
        self.backend.get_battery_health_mode()
    }

    pub fn set_battery_health_mode(&self, enabled: bool) -> Result<(), String> {
        self.backend.set_battery_health_mode(enabled)
    }

    pub fn get_performance_mode(&self) -> Result<Option<u8>, String> {
        self.backend.get_performance_mode()
    }

    pub fn get_performance_mode_status(&self) -> Result<Option<PerformanceModeStatus>, String> {
        self.backend.get_performance_mode_status()
    }

    pub fn get_performance_mode_options(&self) -> Result<Vec<PerformanceModeStatus>, String> {
        self.backend.get_performance_mode_options()
    }

    pub fn set_performance_mode(&self, mode: u8) -> Result<(), String> {
        self.backend.set_performance_mode(mode)
    }

    pub fn get_cpu_temperature(&self) -> Result<i32, String> {
        self.backend.get_cpu_temperature()
    }

    pub fn get_gpu_temperature(&self) -> Result<i32, String> {
        self.backend.get_gpu_temperature()
    }

    pub fn get_cpu_fan_rpm(&self) -> Result<i32, String> {
        self.backend.get_cpu_fan_rpm()
    }

    pub fn get_gpu_fan_rpm(&self) -> Result<i32, String> {
        self.backend.get_gpu_fan_rpm()
    }

    pub fn set_keyboard_color(
        &self,
        r: u8,
        g: u8,
        b: u8,
    ) -> Result<(), String> {
        self.backend.set_keyboard_color(r, g, b)
    }

    pub fn set_keyboard_color_transient(&self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.backend.set_keyboard_color_transient(r, g, b)
    }

    pub fn set_fan_max(&self) -> Result<(), String> {
        self.backend.set_fan_max()
    }

    pub fn set_fan_auto(&self) -> Result<(), String> {
        self.backend.set_fan_auto()
    }

    pub fn set_fan_curve(&self, points: [u8; 8]) -> Result<(), String> {
        self.backend.set_fan_curve(points)
    }

    pub fn get_fan_curve_points(&self) -> [u8; 8] {
        self.backend.get_fan_curve_points()
    }

    pub fn fan_max_selected(&self) -> bool {
        self.backend.fan_max_selected()
    }

    pub fn fan_mode_status(&self) -> FanModeStatus {
        self.backend.fan_mode_status()
    }

    pub fn fan_curve_selected(&self) -> bool {
        self.backend.fan_curve_selected()
    }

    pub fn fan_curve_tick(&self) {
        self.backend.fan_curve_tick();
    }

    pub fn start_breathing(&self) -> Result<(), String> {
        self.animation_backend.start_breathing()
    }

    pub fn stop_animation(&self) -> Result<(), String> {
        self.animation_backend.stop_animation()
    }

    pub fn breathing_selected(&self) -> bool {
        self.animation_backend.breathing_selected()
    }
}
