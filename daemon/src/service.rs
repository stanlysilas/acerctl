use std::sync::Arc;

use crate::animation::HardwareAnimationBackend;
use crate::backend::HardwareBackend;

pub struct AcerService {
    backend: Arc<dyn HardwareBackend>,
    animation_backend: Arc<dyn HardwareAnimationBackend>,
}

impl AcerService {
    pub fn new(
        backend: Arc<dyn HardwareBackend>,
        animation_backend: Arc<dyn HardwareAnimationBackend>,
    ) -> Self {
        Self {
            backend,
            animation_backend,
        }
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

    pub fn get_performance_mode(&self) -> Result<Option<u8>, String> {
        self.backend.get_performance_mode()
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
