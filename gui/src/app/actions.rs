use std::time::{Duration, Instant};

use iced::{Color, Task};

use crate::{
    about, app_profiles, components, instance, keyboard_effect, keyboard_idle, keyboard_profiles,
    keyboard_remap, libacercontrol, notifications, telemetry,
};

use super::color::{format_hex_color, parse_hex_color, to_u8};
use super::state::DashboardSample;
use super::theme::{self, ACERCTL_FAN_CURVE, DEFAULT_FAN_CURVE, ThemePreference};
use super::{ControlCenter, Message, Page};

fn parse_hex_rgb(value: &str) -> Option<keyboard_effect::Rgb> {
    let value = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if value.len() != 6 || !value.is_ascii() {
        return None;
    }
    let channel = |start| u8::from_str_radix(&value[start..start + 2], 16).ok();
    Some((channel(0)?, channel(2)?, channel(4)?))
}

impl ControlCenter {
    fn notice(&mut self, ok: bool, message: impl Into<String>) {
        self.notice = Some((ok, message.into(), Instant::now()));
        self.notice_dismissing = false;
        self.notice_animation = 0.0;
    }

    fn start_update_check(&mut self) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_status = "Checking GitHub Releases…".to_owned();
        self.latest_release = None;
        let sender = self.update_sender.clone();
        std::thread::spawn(move || {
            let _ = sender.send(about::check_latest_release());
        });
    }

    fn start_release_notes_check(&mut self) {
        if self.release_notes_checking {
            return;
        }
        self.release_notes_checking = true;
        self.release_notes_attempted = true;
        self.release_notes = None;
        self.release_notes_items.clear();
        self.release_notes_status = format!(
            "Loading release notes for AcerCtl {}…",
            env!("CARGO_PKG_VERSION")
        );
        let sender = self.release_notes_sender.clone();
        std::thread::spawn(move || {
            let _ = sender.send(about::check_release_for_version(env!("CARGO_PKG_VERSION")));
        });
    }

    fn background_service_required(&self) -> bool {
        self.idle_timeout_seconds > 0
            || self.minimize_to_tray
            || self.persist_system_controls
            || self.effect_mode.is_active()
            || self.key_remap_settings.enabled
            || keyboard_remap::test_session_active()
            || self.notification_preferences.any_enabled()
            || crate::hotkey::enabled()
    }

    fn save_notification_preferences(
        &mut self,
        preferences: notifications::Preferences,
        sync_background_service: bool,
    ) {
        if let Err(error) = notifications::save_preferences(&preferences) {
            self.notice(
                false,
                format!("Could not save notification preferences: {error}"),
            );
            return;
        }
        self.notification_preferences = preferences;
        if !sync_background_service {
            return;
        }

        let required = self.background_service_required();
        if let Err(error) = keyboard_idle::set_login_autostart(required) {
            self.notice(false, format!("Notification settings were saved, but login startup could not be updated: {error}"));
        }
        if required && !self.tray_ready {
            match instance::start_background_service() {
                Ok(()) => {
                    self.tray_ready = true;
                    self.idle_controller = None;
                }
                Err(error) => self.notice(
                    false,
                    format!("Notification settings were saved, but the background service could not start: {error}"),
                ),
            }
        } else if !required && self.tray_ready {
            instance::request_background_quit();
            self.tray_ready = false;
        }
    }

    fn apply_effect_mode(&mut self, mode: keyboard_effect::Mode) -> bool {
        if !self.hardware_capabilities.rgb_keyboard {
            self.notice(false, "Keyboard lighting is unavailable on this device");
            return false;
        }
        let previous = keyboard_effect::load_settings();
        let mode_changed = previous.mode != mode;
        let settings = keyboard_effect::Settings {
            mode,
            saturation_offset: self.display_sync_saturation.clamp(-100, 100),
            rainbow_speed_offset: self.rainbow_speed_offset.clamp(
                keyboard_effect::RAINBOW_SPEED_OFFSET_MIN,
                keyboard_effect::RAINBOW_SPEED_OFFSET_MAX,
            ),
            breathing_speed_offset: self.breathing_speed_offset.clamp(
                keyboard_effect::BREATHING_SPEED_OFFSET_MIN,
                keyboard_effect::BREATHING_SPEED_OFFSET_MAX,
            ),
            effect_speed_offset: self.effect_speed_offset.clamp(
                keyboard_effect::EFFECT_SPEED_OFFSET_MIN,
                keyboard_effect::EFFECT_SPEED_OFFSET_MAX,
            ),
            thunder_peak_brightness: self.thunder_peak_brightness.clamp(
                keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MIN,
                keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MAX,
            ),
            palette: self.palette_settings,
            manual_color: (
                to_u8(self.color.r),
                to_u8(self.color.g),
                to_u8(self.color.b),
            ),
            manual_zone_colors: self.keyboard_zone_colors,
        };
        if let Err(error) = keyboard_effect::save_settings(settings) {
            self.notice(
                false,
                format!("Could not save the keyboard effect: {error}"),
            );
            return false;
        }

        if mode.is_active() {
            if let Err(error) = instance::start_background_service() {
                let _ = keyboard_effect::save_settings(previous);
                self.notice(
                    false,
                    format!("Keyboard effect could not start in the tray service: {error}"),
                );
                return false;
            }
            self.tray_ready = true;
            self.idle_controller = None;
            self.selected_keyboard_zone = None;
        }

        if let Err(error) = keyboard_idle::set_login_autostart(
            self.idle_timeout_seconds > 0
                || self.minimize_to_tray
                || self.persist_system_controls
                || mode.is_active()
                || self.key_remap_settings.enabled
                || self.notification_preferences.any_enabled(),
        ) {
            self.notice(
                false,
                format!(
                    "Keyboard effect is active, but login startup could not be updated: {error}"
                ),
            );
        }

        self.effect_mode = mode;
        if mode_changed {
            self.display_sync_color = None;
            self.last_effect_error = None;
            let _ = keyboard_effect::save_status(&keyboard_effect::Status::default());
            self.rainbow_started = (mode == keyboard_effect::Mode::Rainbow).then(Instant::now);
        } else if mode == keyboard_effect::Mode::DisplaySync {
            self.display_sync_color = keyboard_effect::load_status().color;
        }
        self.animation_mode = match mode {
            keyboard_effect::Mode::Breathing => components::AnimationMode::Breathing,
            keyboard_effect::Mode::Rainbow => components::AnimationMode::Rainbow,
            keyboard_effect::Mode::Flash => components::AnimationMode::Flash,
            keyboard_effect::Mode::Random => components::AnimationMode::Random,
            keyboard_effect::Mode::Thunder => components::AnimationMode::Thunder,
            keyboard_effect::Mode::PaletteSequence => components::AnimationMode::PaletteSequence,
            keyboard_effect::Mode::Off | keyboard_effect::Mode::DisplaySync => {
                components::AnimationMode::Off
            }
        };
        self.animation_mode_confirmed = true;

        if mode == keyboard_effect::Mode::Off {
            let result = libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| {
                bus.stop_animation()?;
                if self.hardware_capabilities.keyboard_rgb_zones == 3 {
                    bus.set_keyboard_zone_colors(&settings.manual_zone_colors)
                } else {
                    bus.set_keyboard_color(
                        settings.manual_color.0,
                        settings.manual_color.1,
                        settings.manual_color.2,
                    )
                }
            });
            if let Err(error) = result {
                self.notice(
                    false,
                    format!("Could not restore the manual keyboard color: {error}"),
                );
            }
            if !self.minimize_to_tray
                && self.idle_timeout_seconds == 0
                && !self.persist_system_controls
                && !self.notification_preferences.any_enabled()
                && self.tray_ready
            {
                instance::request_background_quit();
                self.tray_ready = false;
            }
        } else if self.notice.as_ref().is_none_or(|(ok, _, _)| *ok) {
            self.notice(
                true,
                match mode {
                    keyboard_effect::Mode::DisplaySync => {
                        "Display sync is running in the background service."
                    }
                    keyboard_effect::Mode::Rainbow => {
                        "Rainbow is running in the background service."
                    }
                    keyboard_effect::Mode::Breathing => {
                        "Breathing is running in the background service."
                    }
                    keyboard_effect::Mode::Flash => "Flash is running in the background service.",
                    keyboard_effect::Mode::Random => {
                        "Random colors are running in the background service."
                    }
                    keyboard_effect::Mode::Thunder => {
                        "Thunder is running in the background service."
                    }
                    keyboard_effect::Mode::PaletteSequence => {
                        "Color sequence is running in the background service."
                    }
                    keyboard_effect::Mode::Off => unreachable!(),
                },
            );
        }
        true
    }

    fn apply_display_sync_saturation(&mut self, value: i16) {
        if self.effect_mode != keyboard_effect::Mode::DisplaySync {
            return;
        }
        let mut settings = keyboard_effect::load_settings();
        settings.saturation_offset = value.clamp(-100, 100);
        match keyboard_effect::save_settings(settings) {
            Ok(()) => self.display_sync_saturation = settings.saturation_offset,
            Err(error) => self.notice(
                false,
                format!("Could not save the display sync saturation offset: {error}"),
            ),
        }
    }

    fn apply_rainbow_speed_offset(&mut self, value: i16) {
        if self.effect_mode != keyboard_effect::Mode::Rainbow {
            return;
        }
        let mut settings = keyboard_effect::load_settings();
        settings.rainbow_speed_offset = value.clamp(
            keyboard_effect::RAINBOW_SPEED_OFFSET_MIN,
            keyboard_effect::RAINBOW_SPEED_OFFSET_MAX,
        );
        match keyboard_effect::save_settings(settings) {
            Ok(()) => self.rainbow_speed_offset = settings.rainbow_speed_offset,
            Err(error) => self.notice(
                false,
                format!("Could not save the Rainbow speed offset: {error}"),
            ),
        }
    }

    fn apply_breathing_speed_offset(&mut self, value: i16) {
        if self.effect_mode != keyboard_effect::Mode::Breathing {
            return;
        }
        let mut settings = keyboard_effect::load_settings();
        settings.breathing_speed_offset = value.clamp(
            keyboard_effect::BREATHING_SPEED_OFFSET_MIN,
            keyboard_effect::BREATHING_SPEED_OFFSET_MAX,
        );
        match keyboard_effect::save_settings(settings) {
            Ok(()) => self.breathing_speed_offset = settings.breathing_speed_offset,
            Err(error) => self.notice(
                false,
                format!("Could not save the Breathing speed offset: {error}"),
            ),
        }
    }

    fn apply_effect_speed_offset(&mut self, value: i16) {
        if !matches!(
            self.effect_mode,
            keyboard_effect::Mode::Flash
                | keyboard_effect::Mode::Random
                | keyboard_effect::Mode::Thunder
        ) {
            return;
        }
        let mut settings = keyboard_effect::load_settings();
        settings.effect_speed_offset = value.clamp(
            keyboard_effect::EFFECT_SPEED_OFFSET_MIN,
            keyboard_effect::EFFECT_SPEED_OFFSET_MAX,
        );
        match keyboard_effect::save_settings(settings) {
            Ok(()) => self.effect_speed_offset = settings.effect_speed_offset,
            Err(error) => self.notice(
                false,
                format!("Could not save the effect speed offset: {error}"),
            ),
        }
    }

    fn apply_thunder_peak_brightness(&mut self, value: u8) {
        if self.effect_mode != keyboard_effect::Mode::Thunder {
            return;
        }
        let mut settings = keyboard_effect::load_settings();
        settings.thunder_peak_brightness = value.clamp(
            keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MIN,
            keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MAX,
        );
        match keyboard_effect::save_settings(settings) {
            Ok(()) => self.thunder_peak_brightness = settings.thunder_peak_brightness,
            Err(error) => self.notice(false, format!("Could not save Thunder brightness: {error}")),
        }
    }

    fn apply_palette_sequence(&mut self) {
        let count = usize::from(self.palette_settings.count);
        if count == 0 || count > keyboard_effect::PALETTE_MAX_POINTS {
            self.notice(
                false,
                "Choose between one and seven colors for the sequence",
            );
            return;
        }
        for index in 0..count {
            let Some(color) = parse_hex_rgb(&self.palette_color_text[index]) else {
                self.notice(
                    false,
                    format!("Enter a valid hex color for point {}", index + 1),
                );
                return;
            };
            self.palette_settings.points[index].color = color;
        }
        if let Err(error) = self.palette_settings.validate() {
            self.notice(false, error);
            return;
        }
        if self.apply_effect_mode(keyboard_effect::Mode::PaletteSequence) {
            self.palette_editor_open = false;
        }
    }

    fn save_preset(&mut self) {
        if let Some(error) = &self.preset_load_error {
            self.notice(false, format!("Saved presets are unavailable: {error}"));
            return;
        }
        let name = match app_profiles::Preset::normalize_name(&self.preset_name) {
            Ok(name) => name,
            Err(error) => {
                self.notice(false, error);
                return;
            }
        };
        let system = crate::system_controls::SystemControlState::default();
        let charging = self
            .hardware_capabilities
            .flexicharger
            .then(|| {
                libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.flexicharger_status())
                    .ok()
            })
            .flatten()
            .map(
                |(enabled, start, stop, _, _)| app_profiles::ChargingSettings {
                    enabled,
                    start: if enabled { start } else { 95 },
                    stop: if enabled { stop } else { 100 },
                },
            );
        let performance = self
            .hardware_capabilities
            .performance_modes
            .then(|| {
                self.performance_status
                    .as_ref()
                    .and_then(|status| status.as_ref().ok())
                    .and_then(Option::as_ref)
                    .and_then(|(current, _)| {
                        self.performance_options
                            .iter()
                            .find(|(id, _)| id == current)
                    })
                    .map(|(_, mode)| app_profiles::PerformanceSettings {
                        mode: mode.trim().to_owned(),
                    })
            })
            .flatten();
        let captured = app_profiles::Preset {
            name: name.clone(),
            fan: (self.hardware_capabilities.fan_modes
                && self.fan_mode_confirmed
                && (self.fan_mode != components::FanMode::Custom
                    || self.hardware_capabilities.software_fan_curves))
                .then_some(app_profiles::FanSettings {
                    mode: self.fan_mode.into(),
                    curve: self.fan_curve,
                }),
            keyboard: self.hardware_capabilities.rgb_keyboard.then_some(
                app_profiles::KeyboardSettings {
                    brightness: self.brightness,
                    color: [
                        self.keyboard_zone_colors[0].0,
                        self.keyboard_zone_colors[0].1,
                        self.keyboard_zone_colors[0].2,
                    ],
                    zone_colors: (self.hardware_capabilities.keyboard_rgb_zones == 3).then(|| {
                        self.keyboard_zone_colors
                            .map(|(red, green, blue)| [red, green, blue])
                    }),
                    effect: keyboard_profiles::Effect::from_mode(
                        keyboard_effect::load_settings().mode,
                    ),
                    saturation_offset: self.display_sync_saturation.clamp(-100, 100),
                    rainbow_speed_offset: self.rainbow_speed_offset.clamp(
                        keyboard_effect::RAINBOW_SPEED_OFFSET_MIN,
                        keyboard_effect::RAINBOW_SPEED_OFFSET_MAX,
                    ),
                    breathing_speed_offset: self.breathing_speed_offset.clamp(
                        keyboard_effect::BREATHING_SPEED_OFFSET_MIN,
                        keyboard_effect::BREATHING_SPEED_OFFSET_MAX,
                    ),
                    effect_speed_offset: self.effect_speed_offset.clamp(
                        keyboard_effect::EFFECT_SPEED_OFFSET_MIN,
                        keyboard_effect::EFFECT_SPEED_OFFSET_MAX,
                    ),
                    thunder_peak_brightness: self.thunder_peak_brightness.clamp(
                        keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MIN,
                        keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MAX,
                    ),
                    palette: self.palette_settings,
                },
            ),
            system: Some(app_profiles::SystemSettings {
                camera: self
                    .hardware_capabilities
                    .system_switches
                    .then(|| system.camera.ok())
                    .flatten(),
                touchpad: self
                    .hardware_capabilities
                    .system_switches
                    .then(|| system.touchpad.ok())
                    .flatten(),
                airplane: system.airplane.ok(),
                persist_at_login: Some(self.persist_system_controls),
            }),
            charging,
            performance,
            app: Some(app_profiles::AppSettings {
                appearance: self.theme_preference,
                color_theme: self.color_theme,
                inactivity_timeout_seconds: self.idle_timeout_seconds,
                keep_off_after_timeout: self.keep_off_after_timeout,
                minimize_to_tray: self.minimize_to_tray,
            }),
        };
        let unavailable = (self.preset_save_selection.cooling && captured.fan.is_none())
            || (self.preset_save_selection.keyboard && captured.keyboard.is_none())
            || (self.preset_save_selection.charging && captured.charging.is_none())
            || (self.preset_save_selection.performance
                && self.hardware_capabilities.performance_modes
                && captured.performance.is_none())
            || (self.preset_save_selection.system
                && captured.system.as_ref().is_some_and(|system| {
                    system.camera.is_none()
                        || system.touchpad.is_none()
                        || system.airplane.is_none()
                }));
        let preset = self.preset_save_selection.filter(captured);
        if preset.sections().is_empty() {
            self.notice(false, "Select at least one setting group to save");
            return;
        }
        let mut presets = self.presets.clone();
        if let Some(existing) = presets
            .iter_mut()
            .find(|existing| existing.name.eq_ignore_ascii_case(&name))
        {
            *existing = preset;
        } else {
            presets.push(preset);
        }
        match app_profiles::save_presets(&presets) {
            Ok(()) => {
                self.presets = presets;
                self.selected_preset = Some(name.clone());
                self.preset_name = name.clone();
                self.preset_load_error = None;
                self.notice(
                    true,
                    if unavailable {
                        format!("Saved preset '{name}'. Some unavailable hardware settings were left out.")
                    } else {
                        format!("Saved preset '{name}'")
                    },
                );
            }
            Err(error) => self.notice(false, format!("Could not save preset: {error}")),
        }
    }

    fn apply_selected_preset(&mut self) {
        if let Some(error) = &self.preset_load_error {
            self.notice(false, format!("Saved presets are unavailable: {error}"));
            return;
        }
        let Some(selected) = self.selected_preset.clone() else {
            self.notice(false, "Choose a preset first");
            return;
        };
        let Some(preset) = self
            .presets
            .iter()
            .find(|preset| preset.name == selected)
            .cloned()
        else {
            self.notice(false, "The selected preset could not be found");
            return;
        };

        self.apply_preset(preset, "Saved");
    }

    fn apply_tray_preset(&mut self, request: instance::TrayPresetRequest) {
        self.page = Page::Profiles;
        match request {
            instance::TrayPresetRequest::Saved(name) => {
                if let Some(error) = &self.preset_load_error {
                    self.notice(false, format!("Saved presets are unavailable: {error}"));
                    return;
                }
                let Some(preset) = self
                    .presets
                    .iter()
                    .find(|preset| preset.name == name)
                    .cloned()
                else {
                    self.notice(false, format!("Saved preset '{name}' could not be found"));
                    return;
                };
                self.selected_preset = Some(name.clone());
                self.preset_name = name;
                self.apply_preset(preset, "Saved");
            }
            instance::TrayPresetRequest::BuiltIn(preset) => {
                self.selected_builtin_preset = preset;
                let source = preset.preset_for_modes(&self.performance_options);
                let mut selection = app_profiles::PresetApplySelection::available_for(&source);
                if !self.hardware_capabilities.fan_modes
                    || source.fan.as_ref().is_some_and(|fan| {
                        fan.mode == app_profiles::FanMode::Custom
                            && !self.hardware_capabilities.software_fan_curves
                    })
                {
                    selection.cooling = false;
                }
                if !self.hardware_capabilities.flexicharger {
                    selection.charging = false;
                }
                if !self.hardware_capabilities.rgb_keyboard {
                    selection.keyboard = false;
                }
                if !self.hardware_capabilities.performance_modes {
                    selection.performance = false;
                }
                self.builtin_apply_selection = selection;
                let preset = selection.filter(source);
                if preset.sections().is_empty() {
                    self.notice(
                        false,
                        "None of this starter preset's settings are available",
                    );
                } else {
                    self.apply_preset(preset, "Ready-to-use");
                }
            }
        }
    }

    fn apply_preset(&mut self, preset: app_profiles::Preset, source: &'static str) {
        let selected = preset.name.clone();

        let mut failures = Vec::new();

        if let Some(fan) = &preset.fan {
            let fan_mode_supported = self.hardware_capabilities.fan_modes
                && (fan.mode != app_profiles::FanMode::Custom
                    || self.hardware_capabilities.software_fan_curves);
            let result = if fan_mode_supported {
                libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| match fan.mode {
                    app_profiles::FanMode::Auto => bus.set_fan_auto(),
                    app_profiles::FanMode::Max => bus.set_fan_max(),
                    app_profiles::FanMode::Custom => bus.set_fan_curve(fan.curve),
                })
            } else {
                Err("this fan mode is not enabled for the detected model".into())
            };
            match result {
                Ok(()) => {
                    self.fan_mode = if fan.mode == app_profiles::FanMode::Custom
                        && fan.curve == ACERCTL_FAN_CURVE
                    {
                        components::FanMode::AcerCtl
                    } else {
                        fan.mode.into()
                    };
                    self.fan_mode_confirmed = true;
                    self.fan_mode_read_only = false;
                    self.fan_mode_status_unknown = false;
                    self.fan_curve = fan.curve;
                    self.fan_curve_active = fan.mode == app_profiles::FanMode::Custom;
                }
                Err(error) => failures.push(format!("fan settings ({error})")),
            }
        }

        if preset.keyboard.is_some() && !self.hardware_capabilities.rgb_keyboard {
            failures.push("keyboard lighting (unavailable on this device)".to_owned());
        } else if let Some(keyboard) = &preset.keyboard {
            let previous_brightness = self.brightness;
            let previous_color = (
                to_u8(self.color.r),
                to_u8(self.color.g),
                to_u8(self.color.b),
            );
            let previous_zone_colors = self.keyboard_zone_colors;
            let previous_selected_keyboard_zone = self.selected_keyboard_zone;
            let previous_saturation = self.display_sync_saturation;
            let previous_speed = self.rainbow_speed_offset;
            let previous_breathing_speed = self.breathing_speed_offset;
            let previous_effect_speed = self.effect_speed_offset;
            let previous_thunder_brightness = self.thunder_peak_brightness;
            let previous_palette = self.palette_settings;
            let previous_palette_text = self.palette_color_text.clone();
            let bus = match libacercontrol::dbus::AcerControlDBus::new() {
                Ok(bus) => Some(bus),
                Err(error) => {
                    failures.push(format!("keyboard lighting ({error})"));
                    None
                }
            };
            if let Some(bus) = bus {
                let desired_zone_colors = keyboard.zone_colors.map_or_else(
                    || [(keyboard.color[0], keyboard.color[1], keyboard.color[2]); 3],
                    |colors| colors.map(|[red, green, blue]| (red, green, blue)),
                );
                let result = bus
                    .set_keyboard_brightness(keyboard.brightness)
                    .and_then(|()| {
                        if self.hardware_capabilities.keyboard_rgb_zones == 3 {
                            bus.set_keyboard_zone_colors(&desired_zone_colors)
                        } else {
                            bus.set_keyboard_color(
                                keyboard.color[0],
                                keyboard.color[1],
                                keyboard.color[2],
                            )
                        }
                    });
                if let Err(error) = result {
                    let _ = bus.set_keyboard_brightness(previous_brightness);
                    if self.hardware_capabilities.keyboard_rgb_zones == 3 {
                        let _ = bus.set_keyboard_zone_colors(&previous_zone_colors);
                    } else {
                        let _ = bus.set_keyboard_color(
                            previous_color.0,
                            previous_color.1,
                            previous_color.2,
                        );
                    }
                    failures.push(format!("keyboard lighting ({error})"));
                } else {
                    self.brightness = keyboard.brightness;
                    self.keyboard_zone_colors = desired_zone_colors;
                    self.selected_keyboard_zone = None;
                    self.color = iced::Color::from_rgb8(
                        desired_zone_colors[0].0,
                        desired_zone_colors[0].1,
                        desired_zone_colors[0].2,
                    );
                    self.hex_color = format_hex_color(self.color);
                    self.display_sync_saturation = keyboard.saturation_offset;
                    self.rainbow_speed_offset = keyboard.rainbow_speed_offset;
                    self.breathing_speed_offset = keyboard.breathing_speed_offset;
                    self.effect_speed_offset = keyboard.effect_speed_offset;
                    self.thunder_peak_brightness = keyboard.thunder_peak_brightness;
                    self.palette_settings = keyboard.palette;
                    self.palette_color_text = keyboard.palette.points.map(|point| {
                        format!(
                            "#{:02x}{:02x}{:02x}",
                            point.color.0, point.color.1, point.color.2
                        )
                    });
                    if let Some(controller) = &self.idle_controller {
                        controller.set_brightness(keyboard.brightness);
                    }
                    if !self.apply_effect_mode(keyboard.effect.mode()) {
                        self.brightness = previous_brightness;
                        self.color = iced::Color::from_rgb8(
                            previous_color.0,
                            previous_color.1,
                            previous_color.2,
                        );
                        self.hex_color = format_hex_color(self.color);
                        self.display_sync_saturation = previous_saturation;
                        self.rainbow_speed_offset = previous_speed;
                        self.breathing_speed_offset = previous_breathing_speed;
                        self.effect_speed_offset = previous_effect_speed;
                        self.thunder_peak_brightness = previous_thunder_brightness;
                        self.palette_settings = previous_palette;
                        self.palette_color_text = previous_palette_text;
                        let _ = bus.set_keyboard_brightness(previous_brightness);
                        if self.hardware_capabilities.keyboard_rgb_zones == 3 {
                            let _ = bus.set_keyboard_zone_colors(&previous_zone_colors);
                            self.keyboard_zone_colors = previous_zone_colors;
                            self.selected_keyboard_zone = previous_selected_keyboard_zone;
                        } else {
                            let _ = bus.set_keyboard_color(
                                previous_color.0,
                                previous_color.1,
                                previous_color.2,
                            );
                        }
                        if let Some(controller) = &self.idle_controller {
                            controller.set_brightness(previous_brightness);
                        }
                        failures.push("keyboard effect could not be started".to_owned());
                    }
                }
            }
        }

        if let Some(system) = &preset.system {
            let current = crate::system_controls::SystemControlState::default();
            for (id, label, active, desired) in [
                ("camera", "camera", current.camera, system.camera),
                ("touchpad", "touchpad", current.touchpad, system.touchpad),
                ("airplane", "wireless", current.airplane, system.airplane),
            ] {
                if let Some(desired) = desired {
                    if !self.hardware_capabilities.system_switches
                        && matches!(id, "camera" | "touchpad")
                    {
                        failures.push(format!("{label} (not enabled for this model)"));
                        continue;
                    }
                    let already_set = active.as_ref().is_ok_and(|active| *active == desired);
                    if !already_set {
                        match crate::system_controls::toggle(id, desired) {
                            Ok(()) => {
                                self.system_control_status =
                                    crate::system_controls::SystemControlState::default();
                                if let Err(error) = crate::system_controls::save_persistent_state(
                                    &self.system_control_status,
                                    self.hardware_capabilities.system_switches,
                                ) {
                                    failures.push(format!("{label} startup state ({error})"));
                                }
                            }
                            Err(error) => failures.push(format!("{label} ({error})")),
                        }
                    }
                }
            }
            self.system_control_status = crate::system_controls::SystemControlState::default();
            if let Some(persist) = system.persist_at_login {
                self.apply_persistent_system_controls(persist, &mut failures);
            }
        }

        if let Some(charging) = &preset.charging {
            if self.hardware_capabilities.flexicharger {
                let result = libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| {
                    bus.set_flexicharger_limits(charging.enabled, charging.start, charging.stop)
                });
                self.refresh_battery();
                match result {
                    Ok(()) => {
                        if let Some(Ok((enabled, start, stop, _, _))) = &self.battery_status {
                            if (*enabled, *start, *stop)
                                != (charging.enabled, charging.start, charging.stop)
                            {
                                failures
                                    .push("charging limits were not confirmed by firmware".into());
                            }
                        }
                    }
                    Err(error) => failures.push(format!("charging limits ({error})")),
                }
            } else {
                failures.push("charging limits (not enabled for this model)".into());
            }
        }

        if let Some(performance) = &preset.performance {
            if !self.hardware_capabilities.performance_modes {
                failures.push("performance mode (unavailable on this device)".to_owned());
            } else if let Some((mode, requested_name)) = self
                .performance_options
                .iter()
                .find(|(_, label)| label.trim().eq_ignore_ascii_case(&performance.mode))
                .map(|(id, label)| (*id, label.clone()))
            {
                let result = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.set_performance_mode(mode));
                let confirmed = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.performance_mode_details());
                self.performance_status = Some(confirmed.clone());
                match (result, confirmed) {
                    (Err(error), _) => failures.push(format!("performance mode ({error})")),
                    (Ok(()), Ok(Some((actual, _)))) if actual == mode => {
                        self.performance_selected = Some(mode);
                    }
                    (Ok(()), Ok(Some((actual, _)))) => failures.push(format!(
                        "performance mode (firmware reported {} instead of {})",
                        self.performance_options
                            .iter()
                            .find(|(id, _)| *id == actual)
                            .map(|(_, label)| label.as_str())
                            .unwrap_or("another mode"),
                        requested_name
                    )),
                    (Ok(()), Ok(None)) => failures
                        .push("performance mode (firmware did not report a profile)".to_owned()),
                    (Ok(()), Err(error)) => {
                        failures.push(format!("performance mode readback ({error})"))
                    }
                }
            } else {
                failures.push(format!(
                    "performance mode '{}' is not available on this device",
                    performance.mode
                ));
            }
        }

        if let Some(app) = &preset.app {
            if app.appearance != self.theme_preference {
                match theme::save_preference(app.appearance) {
                    Ok(()) => {
                        self.theme_preference = app.appearance;
                        if app.appearance == ThemePreference::System {
                            self.system_theme_dark = theme::system_is_dark();
                            self.last_system_theme_check = Instant::now();
                        }
                    }
                    Err(error) => failures.push(format!("appearance ({error})")),
                }
            }
            if app.color_theme != self.color_theme {
                match theme::save_color_theme(app.color_theme) {
                    Ok(()) => self.color_theme = app.color_theme,
                    Err(error) => failures.push(format!("color theme ({error})")),
                }
            }
            if !self.hardware_capabilities.rgb_keyboard {
                if app.inactivity_timeout_seconds != self.idle_timeout_seconds
                    || app.keep_off_after_timeout != self.keep_off_after_timeout
                {
                    failures
                        .push("keyboard inactivity settings (not available on this device)".into());
                }
            } else {
                if app.inactivity_timeout_seconds != self.idle_timeout_seconds {
                    self.apply_timeout(app.inactivity_timeout_seconds);
                    if app.inactivity_timeout_seconds != self.idle_timeout_seconds {
                        failures.push("keyboard inactivity timeout could not be saved".into());
                    }
                }
                if app.keep_off_after_timeout != self.keep_off_after_timeout {
                    self.apply_keep_off_after_timeout(app.keep_off_after_timeout);
                    if app.keep_off_after_timeout != self.keep_off_after_timeout {
                        failures.push(
                            "keyboard keep-off-after-timeout setting could not be saved".into(),
                        );
                    }
                }
            }
            if app.minimize_to_tray != self.minimize_to_tray {
                self.apply_minimize_to_tray(app.minimize_to_tray);
                if app.minimize_to_tray != self.minimize_to_tray {
                    failures.push("tray behavior could not be saved".into());
                }
            }
        }

        let applied_fully = failures.is_empty();
        self.last_applied_preset = Some((selected.clone(), source, applied_fully));
        if applied_fully {
            self.notice(true, format!("Applied preset '{selected}'"));
        } else {
            self.notice(
                false,
                format!(
                    "Applied '{selected}' with some settings not changed: {}",
                    failures.join(", ")
                ),
            );
        }
    }

    fn apply_persistent_system_controls(&mut self, enabled: bool, failures: &mut Vec<String>) {
        if enabled == self.persist_system_controls {
            return;
        }
        let previous = self.persist_system_controls;
        let result = crate::system_controls::set_persistent(
            enabled,
            &self.system_control_status,
            self.hardware_capabilities.system_switches,
        )
        .and_then(|()| {
            keyboard_idle::set_login_autostart(
                enabled
                    || self.minimize_to_tray
                    || self.idle_timeout_seconds > 0
                    || self.effect_mode.is_active()
                    || self.key_remap_settings.enabled
                    || self.notification_preferences.any_enabled(),
            )
        });
        match result {
            Ok(()) => {
                self.persist_system_controls = enabled;
                if enabled && !self.tray_ready {
                    match instance::start_background_service() {
                        Ok(()) => {
                            self.tray_ready = true;
                            self.idle_controller = None;
                        }
                        Err(error) => {
                            failures.push(format!("system-control startup service ({error})"))
                        }
                    }
                } else if !enabled
                    && !self.minimize_to_tray
                    && self.idle_timeout_seconds == 0
                    && !self.effect_mode.is_active()
                    && !self.key_remap_settings.enabled
                    && !self.notification_preferences.any_enabled()
                {
                    instance::request_background_quit();
                    self.tray_ready = false;
                }
            }
            Err(error) => {
                let _ = crate::system_controls::set_persistent(
                    previous,
                    &self.system_control_status,
                    self.hardware_capabilities.system_switches,
                );
                let _ = keyboard_idle::set_login_autostart(
                    previous
                        || self.minimize_to_tray
                        || self.idle_timeout_seconds > 0
                        || self.effect_mode.is_active()
                        || self.key_remap_settings.enabled
                        || self.notification_preferences.any_enabled(),
                );
                failures.push(format!("system-control persistence ({error})"));
            }
        }
    }

    fn delete_selected_preset(&mut self) {
        if let Some(error) = &self.preset_load_error {
            self.notice(false, format!("Saved presets are unavailable: {error}"));
            return;
        }
        let Some(selected) = self.selected_preset.clone() else {
            self.notice(false, "Choose a preset first");
            return;
        };
        let mut presets = self.presets.clone();
        presets.retain(|preset| preset.name != selected);
        if presets.len() == self.presets.len() {
            self.notice(false, "The selected preset could not be found");
            return;
        }
        match app_profiles::save_presets(&presets) {
            Ok(()) => {
                self.presets = presets;
                self.selected_preset = self.presets.first().map(|preset| preset.name.clone());
                self.preset_name = self.selected_preset.clone().unwrap_or_default();
                self.notice(true, format!("Deleted preset '{selected}'"));
            }
            Err(error) => self.notice(false, format!("Could not delete preset: {error}")),
        }
    }

    fn apply_timeout(&mut self, seconds: u32) {
        if !self.hardware_capabilities.rgb_keyboard {
            self.notice(
                false,
                "Keyboard inactivity control is unavailable on this device",
            );
            return;
        }
        if seconds == self.idle_timeout_seconds {
            return;
        }
        let previous = self.idle_timeout_seconds;
        let result = keyboard_idle::save_timeout(seconds).and_then(|()| {
            keyboard_idle::set_login_autostart(
                seconds > 0
                    || self.minimize_to_tray
                    || self.persist_system_controls
                    || self.effect_mode.is_active()
                    || self.key_remap_settings.enabled
                    || self.notification_preferences.any_enabled(),
            )
        });
        match result {
            Ok(()) => {
                if seconds > 0 && !self.tray_ready {
                    match instance::start_background_service() {
                        Ok(()) => {
                            self.tray_ready = true;
                            self.idle_controller = None;
                        }
                        Err(error) => {
                            self.idle_controller =
                                Some(keyboard_idle::KeyboardIdleController::new(
                                    seconds,
                                    self.brightness,
                                    self.keep_off_after_timeout,
                                ));
                            self.notice(false, format!("Inactivity dimming is active only while this window stays open because the tray service could not start: {error}"));
                        }
                    }
                } else if seconds == 0
                    && !self.minimize_to_tray
                    && !self.persist_system_controls
                    && !self.effect_mode.is_active()
                    && !self.key_remap_settings.enabled
                    && !self.notification_preferences.any_enabled()
                {
                    instance::request_background_quit();
                    self.tray_ready = false;
                    self.idle_controller = None;
                } else if let Some(controller) = &self.idle_controller {
                    controller.set_timeout(seconds);
                }
                self.idle_timeout_seconds = seconds;
                if self.notice.as_ref().is_none_or(|(ok, _, _)| *ok) {
                    self.notice(true, if seconds > 0 { "Inactivity timeout saved. The tray service keeps it running after the window closes." } else { "Inactivity timeout disabled and login startup removed." });
                }
            }
            Err(error) => {
                let _ = keyboard_idle::save_timeout(previous);
                self.notice(
                    false,
                    format!("Could not save inactivity settings: {error}"),
                );
            }
        }
    }

    fn apply_keep_off_after_timeout(&mut self, enabled: bool) {
        if !self.hardware_capabilities.rgb_keyboard {
            self.notice(
                false,
                "Keyboard inactivity control is unavailable on this device",
            );
            return;
        }
        if enabled == self.keep_off_after_timeout {
            return;
        }
        match keyboard_idle::save_keep_off_after_timeout(enabled) {
            Ok(()) => {
                self.keep_off_after_timeout = enabled;
                if let Some(controller) = &self.idle_controller {
                    controller.set_keep_off_after_timeout(enabled);
                }
                self.notice(
                    true,
                    if enabled {
                        "The keyboard will stay off after activity resumes."
                    } else {
                        "Keyboard lighting will restore after activity."
                    },
                );
            }
            Err(error) => self.notice(
                false,
                format!("Could not save the keep-off-after-timeout setting: {error}"),
            ),
        }
    }

    fn apply_minimize_to_tray(&mut self, enabled: bool) {
        if enabled == self.minimize_to_tray {
            return;
        }
        let previous = self.minimize_to_tray;
        let result = keyboard_idle::save_minimize_to_tray(enabled).and_then(|()| {
            keyboard_idle::set_login_autostart(
                enabled
                    || self.idle_timeout_seconds > 0
                    || self.persist_system_controls
                    || self.effect_mode.is_active()
                    || self.key_remap_settings.enabled
                    || self.notification_preferences.any_enabled(),
            )
        });
        match result {
            Ok(()) => {
                self.minimize_to_tray = enabled;
                if enabled {
                    match instance::start_background_service() {
                        Ok(()) => { self.tray_ready = true; self.idle_controller = None; }
                        Err(error) => self.notice(false, format!("Minimize to tray is saved and will be retried at login, but the tray service could not start: {error}")),
                    }
                } else if self.idle_timeout_seconds == 0
                    && !self.persist_system_controls
                    && !self.effect_mode.is_active()
                    && !self.notification_preferences.any_enabled()
                {
                    instance::request_background_quit();
                    self.tray_ready = false;
                }
                if self.tray_ready || !enabled {
                    self.notice(true, if enabled { "Closing the window will leave the background service in the system tray." } else { "Closing the window will exit AcerCtl when no background timeout is active." });
                }
            }
            Err(error) => {
                let _ = keyboard_idle::save_minimize_to_tray(previous);
                let _ = keyboard_idle::set_login_autostart(
                    previous
                        || self.idle_timeout_seconds > 0
                        || self.persist_system_controls
                        || self.effect_mode.is_active()
                        || self.key_remap_settings.enabled
                        || self.notification_preferences.any_enabled(),
                );
                self.notice(false, format!("Could not save tray setting: {error}"));
            }
        }
    }

    fn test_key_remap(&mut self) {
        let targets = if self.key_remap_settings.disable_source {
            Vec::new()
        } else {
            match keyboard_remap::parse_target_chord(&self.key_remap_settings.target_chord) {
                Ok(targets) => targets,
                Err(error) => {
                    self.notice(false, error);
                    return;
                }
            }
        };

        let bus = match libacercontrol::dbus::AcerControlDBus::new() {
            Ok(bus) => bus,
            Err(error) => {
                self.notice(
                    false,
                    format!("Could not connect to the AcerCtl system service: {error}"),
                );
                return;
            }
        };
        match bus.key_remap_device_status() {
            Ok(status) => {
                self.key_remap_device_status = status.clone();
                if !status.starts_with("Built-in keyboard available:") {
                    self.notice(false, status);
                    return;
                }
            }
            Err(error) => {
                self.key_remap_device_status = error.clone();
                self.notice(
                    false,
                    format!("Could not check the built-in keyboard: {error}"),
                );
                return;
            }
        }

        if !self.tray_ready {
            if let Err(error) = keyboard_remap::begin_test_session() {
                self.notice(
                    false,
                    format!("Could not prepare the safe test session: {error}"),
                );
                return;
            }
            if let Err(error) = instance::start_background_service() {
                keyboard_remap::end_test_session();
                self.notice(
                    false,
                    format!(
                        "The background service could not start the safe test session: {error}"
                    ),
                );
                return;
            }
            self.tray_ready = true;
            self.idle_controller = None;
        } else if let Err(error) = keyboard_remap::begin_test_session() {
            self.notice(
                false,
                format!("Could not prepare the safe test session: {error}"),
            );
            return;
        }

        match bus.start_key_remap_test(self.key_remap_settings.source_key, &targets) {
            Ok(()) => {
                self.key_remap_test_started_at = Some(Instant::now());
                self.key_remap_status =
                    "Test active. Press the source key, then confirm within 10 seconds.".into();
                self.last_key_remap_poll = Instant::now();
            }
            Err(error) => {
                keyboard_remap::end_test_session();
                self.key_remap_test_started_at = None;
                self.key_remap_status = error.clone();
                self.notice(false, format!("Could not test the key mapping: {error}"));
            }
        }
    }

    fn confirm_key_remap(&mut self) {
        if self.key_remap_test_started_at.is_none() {
            self.notice(false, "Start a mapping test before confirming it");
            return;
        }
        let previous = keyboard_remap::load_settings();
        let mut settings = self.key_remap_settings.clone();
        settings.enabled = true;
        if let Err(error) = keyboard_remap::save_settings(&settings) {
            self.notice(false, format!("Could not save the key mapping: {error}"));
            return;
        }

        let result = libacercontrol::dbus::AcerControlDBus::new()
            .and_then(|bus| bus.confirm_key_remap_test());
        match result {
            Ok(()) => {
                self.key_remap_settings = settings;
                self.key_remap_test_started_at = None;
                keyboard_remap::end_test_session();
                self.key_remap_status = "Software remapping is active".into();
                let autostart =
                    keyboard_idle::set_login_autostart(self.background_service_required());
                if let Err(error) = autostart {
                    self.notice(
                        false,
                        format!(
                            "Mapping is active, but login startup could not be updated: {error}"
                        ),
                    );
                } else {
                    self.notice(true, "Key mapping confirmed and enabled");
                }
                self.refresh_key_remap();
            }
            Err(error) => {
                let _ = keyboard_remap::save_settings(&previous);
                self.key_remap_settings = previous;
                self.notice(false, format!("Could not confirm the key mapping: {error}"));
            }
        }
    }

    fn stop_key_remap(&mut self) {
        let previous = self.key_remap_settings.clone();
        self.key_remap_settings.enabled = false;
        if let Err(error) = keyboard_remap::save_settings(&self.key_remap_settings) {
            self.key_remap_settings = previous;
            self.notice(false, format!("Could not save the disabled state: {error}"));
            return;
        }
        match libacercontrol::dbus::AcerControlDBus::new()
            .and_then(|bus| bus.stop_key_remap())
        {
            Ok(()) => {
                self.key_remap_test_started_at = None;
                keyboard_remap::end_test_session();
                self.key_remap_status = "Key remapping is off".into();
                if let Err(error) = keyboard_idle::set_login_autostart(self.background_service_required()) {
                    self.notice(false, format!("Remapping stopped, but login startup could not be updated: {error}"));
                } else {
                    self.notice(true, "Key remapping stopped");
                }
                if !self.background_service_required() && self.tray_ready {
                    instance::request_background_quit();
                    self.tray_ready = false;
                }
            }
            Err(error) => self.notice(false, format!("The saved mapping is off, but the daemon could not be reached to stop remapping: {error}")),
        }
    }

    fn refresh_key_remap(&mut self) {
        if let Ok(bus) = libacercontrol::dbus::AcerControlDBus::new() {
            if let Ok(status) = bus.key_remap_status() {
                if self.key_remap_test_started_at.is_some() && !status.starts_with("Testing on ") {
                    self.key_remap_test_started_at = None;
                    keyboard_remap::end_test_session();
                    self.key_remap_settings = keyboard_remap::load_settings();
                }
                self.key_remap_status = status;
            }
            if let Ok(status) = bus.key_remap_device_status() {
                self.key_remap_device_status = status;
            }
        }
        self.last_key_remap_poll = Instant::now();
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetSettingsTab(tab) => {
                self.settings_tab = tab;
                if tab == super::SettingsTab::Updates && !self.release_notes_attempted {
                    self.start_release_notes_check();
                }
            }
            Message::SetThemePreference(preference) => {
                if preference != self.theme_preference {
                    match theme::save_preference(preference) {
                        Ok(()) => {
                            self.theme_preference = preference;
                            if preference == ThemePreference::System {
                                self.system_theme_dark = theme::system_is_dark();
                                self.last_system_theme_check = Instant::now();
                            }
                            self.notice(
                                true,
                                format!("{} appearance selected.", preference.label()),
                            );
                        }
                        Err(error) => self.notice(
                            false,
                            format!("Could not save the appearance setting: {error}"),
                        ),
                    }
                }
            }
            Message::SetColorTheme(color_theme) => {
                if color_theme != self.color_theme {
                    match theme::save_color_theme(color_theme) {
                        Ok(()) => {
                            self.color_theme = color_theme;
                            self.notice(
                                true,
                                format!("{} color theme selected.", color_theme.label()),
                            );
                        }
                        Err(error) => self.notice(
                            false,
                            format!("Could not save the color theme setting: {error}"),
                        ),
                    }
                }
            }
            Message::SetAppIcon(icon) => {
                if icon != self.app_icon {
                    match crate::app_icon::save(icon) {
                        Ok(()) => {
                            self.app_icon = icon;
                            let warnings = crate::app_icon::sync_os_selection(icon);
                            if warnings.is_empty() {
                                self.notice(true, format!("{} app icon selected.", icon.label()));
                            } else {
                                self.notice(
                                    false,
                                    format!(
                                        "{} app icon selected, but {}",
                                        icon.label(),
                                        warnings.join(" ")
                                    ),
                                );
                            }
                            if let Some(window_icon) = icon.window_icon() {
                                return iced::window::oldest().then(move |window_id| {
                                    window_id
                                        .map(|window_id| {
                                            iced::window::set_icon(window_id, window_icon.clone())
                                        })
                                        .unwrap_or_else(Task::none)
                                });
                            }
                        }
                        Err(error) => {
                            self.notice(false, format!("Could not save the app icon: {error}"))
                        }
                    }
                }
            }
            Message::SetNotificationEnabled(kind, enabled) => {
                if self.notification_preferences.is_enabled(kind) != enabled {
                    let mut preferences = self.notification_preferences.clone();
                    preferences.set_enabled(kind, enabled);
                    self.save_notification_preferences(preferences, true);
                }
            }
            Message::SetCpuNotificationThreshold(value) => {
                if value != self.notification_preferences.cpu_threshold_c {
                    let mut preferences = self.notification_preferences.clone();
                    preferences.cpu_threshold_c = value.clamp(70, 105);
                    self.save_notification_preferences(preferences, false);
                }
            }
            Message::TestNotification(kind) => {
                self.notice(true, format!("Sending {} test notification…", kind.label()));
                let sender = self.notification_test_sender.clone();
                std::thread::spawn(move || {
                    let _ = sender.send((kind, notifications::send_test(kind)));
                });
            }
            Message::SetGpuNotificationThreshold(value) => {
                if value != self.notification_preferences.gpu_threshold_c {
                    let mut preferences = self.notification_preferences.clone();
                    preferences.gpu_threshold_c = value.clamp(70, 105);
                    self.save_notification_preferences(preferences, false);
                }
            }
            Message::ToggleSidebar => self.sidebar_collapsed = !self.sidebar_collapsed,
            Message::SidebarIconHover(page, true) => {
                self.hovered_sidebar_icon = Some((page, Instant::now()));
            }
            Message::SidebarIconHover(page, false) => {
                if self
                    .hovered_sidebar_icon
                    .is_some_and(|(hovered_page, _)| hovered_page == page)
                {
                    self.hovered_sidebar_icon = None;
                }
            }
            Message::SidebarIconAnimationTick => {}
            Message::SidebarAnimationTick => {
                let target = if self.sidebar_collapsed { 70.0 } else { 232.0 };
                let difference = target - self.sidebar_width;
                if difference.abs() < 0.65 {
                    self.sidebar_width = target;
                } else {
                    self.sidebar_width += difference * 0.19;
                }
            }
            Message::NoticeAnimationTick => {
                let target = if self.notice_dismissing { 0.0 } else { 1.0 };
                let difference = target - self.notice_animation;
                if difference.abs() < 0.025 {
                    self.notice_animation = target;
                    if self.notice_dismissing {
                        self.notice = None;
                        self.notice_dismissing = false;
                    }
                } else {
                    self.notice_animation += difference * 0.24;
                }
            }
            Message::DismissNotice => {
                self.notice_dismissing = true;
            }
            Message::Navigate(page) => {
                if page == Page::Performance && !self.hardware_capabilities.performance_modes {
                    self.page = Page::Dashboard;
                    return Task::none();
                }
                if page != Page::Keyboard
                    && self.hardware_capabilities.keyboard_rgb_zones == 3
                    && !self.effect_mode.is_active()
                {
                    self.selected_keyboard_zone = None;
                    self.color = Color::from_rgb8(
                        self.keyboard_zone_colors[0].0,
                        self.keyboard_zone_colors[0].1,
                        self.keyboard_zone_colors[0].2,
                    );
                    self.hex_color = format_hex_color(self.color);
                }
                self.page = page;
                if page == Page::KeyRemapping {
                    self.refresh_key_remap();
                }
                if page == Page::Maintainers
                    && self.maintainers.is_none()
                    && !self.maintainers_loading
                {
                    self.maintainers_loading = true;
                    return iced::Task::perform(
                        crate::maintainers::load(),
                        Message::MaintainersLoaded,
                    );
                }
                if page == Page::Battery {
                    self.refresh_battery();
                }
                if page == Page::Profiles {
                    self.refresh_battery();
                    self.system_control_status =
                        crate::system_controls::SystemControlState::default();
                    self.last_system_control_sync = Instant::now();
                }
                if page == Page::Performance || page == Page::Dashboard {
                    match libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| {
                        Ok((
                            bus.performance_mode_options()?,
                            bus.performance_mode_details()?,
                        ))
                    }) {
                        Ok((options, status))
                            if !options.is_empty()
                                && status.as_ref().is_some_and(|(id, _)| {
                                    options.iter().any(|(option, _)| option == id)
                                }) =>
                        {
                            self.performance_options = options;
                            self.performance_selected = status.as_ref().map(|(id, _)| *id);
                            self.performance_status = Some(Ok(status));
                            self.performance_apply_status.clear();
                        }
                        Ok(_) => {
                            self.hardware_capabilities.performance_modes = false;
                            self.performance_options.clear();
                            self.performance_selected = None;
                            self.performance_status =
                                Some(Err("Performance modes are unavailable".to_owned()));
                            if page == Page::Performance {
                                self.page = Page::Dashboard;
                            }
                        }
                        Err(error) => {
                            self.performance_status = Some(Err(error));
                            self.performance_selected = None;
                        }
                    }
                }
            }
            Message::MaintainersLoaded(result) => {
                self.maintainers_loading = false;
                self.maintainers = Some(result);
            }
            Message::SetFanMode(mode) => {
                if !self.hardware_capabilities.fan_modes {
                    self.notice(false, "Fan mode controls are unavailable on this model");
                } else if matches!(
                    mode,
                    components::FanMode::AcerCtl | components::FanMode::Custom
                ) && !self.hardware_capabilities.software_fan_curves
                {
                    self.notice(false, "Software fan curves are unavailable on this model");
                } else if mode == components::FanMode::Custom {
                    self.fan_mode = mode;
                    self.notice(
                        true,
                        if self.fan_curve_active {
                            "Custom fan curve is active"
                        } else {
                            "Custom selected. Adjust the curve, then apply it."
                        },
                    );
                } else {
                    let result =
                        libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| match mode {
                            components::FanMode::Auto => bus.set_fan_auto(),
                            components::FanMode::Max => bus.set_fan_max(),
                            components::FanMode::AcerCtl => bus.set_fan_curve(ACERCTL_FAN_CURVE),
                            components::FanMode::Custom => unreachable!(),
                        });
                    match result {
                        Ok(()) => {
                            self.fan_mode = mode;
                            self.fan_mode_confirmed = true;
                            self.fan_mode_read_only = false;
                            self.fan_mode_status_unknown = false;
                            self.fan_curve_active = mode == components::FanMode::AcerCtl;
                            if mode == components::FanMode::AcerCtl {
                                self.fan_curve = ACERCTL_FAN_CURVE;
                            }
                            self.notice(
                                true,
                                match mode {
                                    components::FanMode::Auto => "Firmware automatic fan applied",
                                    components::FanMode::Max => "Maximum fan applied",
                                    components::FanMode::AcerCtl => "AcerCtl fan curve applied",
                                    components::FanMode::Custom => unreachable!(),
                                },
                            );
                        }
                        Err(error) => self.notice(false, format!("Fan mode failed: {error}")),
                    }
                }
            }
            Message::SetFanCurveValue(index, value) => {
                if index < self.fan_curve.len() {
                    let offset = index / 4 * 4;
                    match index % 4 {
                        0 => {
                            self.fan_curve[index] =
                                value.clamp(30, self.fan_curve[offset + 2].saturating_sub(1))
                        }
                        1 => self.fan_curve[index] = value.clamp(20, self.fan_curve[offset + 3]),
                        2 => {
                            self.fan_curve[index] =
                                value.clamp(self.fan_curve[offset].saturating_add(1), 99)
                        }
                        3 => {
                            self.fan_curve[index] =
                                value.clamp(self.fan_curve[offset + 1].max(20), 100)
                        }
                        _ => {}
                    }
                }
            }
            Message::ApplyFanCurve => {
                let result = if self.hardware_capabilities.software_fan_curves {
                    libacercontrol::dbus::AcerControlDBus::new()
                        .and_then(|bus| bus.set_fan_curve(self.fan_curve))
                } else {
                    Err("software fan curves are unavailable on this model".into())
                };
                match result {
                    Ok(()) => {
                        self.fan_curve_active = true;
                        self.fan_mode = components::FanMode::Custom;
                        self.fan_mode_confirmed = true;
                        self.notice(true, "Custom fan curve is active; duty is adjusted from processor and graphics processor temperatures every 2 seconds");
                    }
                    Err(error) => self.notice(false, format!("Fan curve was not applied: {error}")),
                }
            }
            Message::ResetFanCurve => {
                self.fan_curve = DEFAULT_FAN_CURVE;
                self.notice(
                    true,
                    "Fan curve values reset to defaults. Apply the curve to use them.",
                );
            }
            Message::Noop => {}
            Message::StartDisplaySync => {
                self.apply_effect_mode(keyboard_effect::Mode::DisplaySync);
            }
            Message::SetAnimation(mode) => {
                let effect_mode = match mode {
                    components::AnimationMode::Off => keyboard_effect::Mode::Off,
                    components::AnimationMode::Breathing => keyboard_effect::Mode::Breathing,
                    components::AnimationMode::Rainbow => keyboard_effect::Mode::Rainbow,
                    components::AnimationMode::Flash => keyboard_effect::Mode::Flash,
                    components::AnimationMode::Random => keyboard_effect::Mode::Random,
                    components::AnimationMode::Thunder => keyboard_effect::Mode::Thunder,
                    components::AnimationMode::PaletteSequence => {
                        keyboard_effect::Mode::PaletteSequence
                    }
                };
                self.apply_effect_mode(effect_mode);
            }
            Message::DisplaySyncSaturationChanged(value) => {
                self.apply_display_sync_saturation(value);
            }
            Message::ResetDisplaySyncSaturation => {
                self.apply_display_sync_saturation(0);
            }
            Message::RainbowSpeedOffsetChanged(value) => {
                self.apply_rainbow_speed_offset(value);
            }
            Message::ResetRainbowSpeedOffset => {
                self.apply_rainbow_speed_offset(0);
            }
            Message::BreathingSpeedOffsetChanged(value) => {
                self.apply_breathing_speed_offset(value);
            }
            Message::ResetBreathingSpeedOffset => {
                self.apply_breathing_speed_offset(0);
            }
            Message::EffectSpeedOffsetChanged(value) => {
                self.apply_effect_speed_offset(value);
            }
            Message::ResetEffectSpeedOffset => {
                self.apply_effect_speed_offset(0);
            }
            Message::ThunderPeakBrightnessChanged(value) => {
                self.apply_thunder_peak_brightness(value);
            }
            Message::PalettePatternChanged(pattern) => {
                self.palette_settings.pattern = pattern;
            }
            Message::PalettePointColorChanged(index, value) => {
                if index < keyboard_effect::PALETTE_MAX_POINTS {
                    self.palette_color_text[index] = value.clone();
                    if let Some(color) = parse_hex_rgb(&value) {
                        self.palette_settings.points[index].color = color;
                    }
                }
            }
            Message::PalettePointDurationChanged(index, value) => {
                if index < keyboard_effect::PALETTE_MAX_POINTS {
                    self.palette_settings.points[index].duration_seconds = value.clamp(
                        keyboard_effect::PALETTE_DURATION_MIN_SECONDS,
                        keyboard_effect::PALETTE_DURATION_MAX_SECONDS,
                    );
                }
            }
            Message::AddPalettePoint => {
                let count = usize::from(self.palette_settings.count);
                if (1..keyboard_effect::PALETTE_MAX_POINTS).contains(&count) {
                    let previous = self.palette_settings.points[count - 1];
                    self.palette_settings.points[count] = previous;
                    self.palette_color_text[count] = format!(
                        "#{:02x}{:02x}{:02x}",
                        previous.color.0, previous.color.1, previous.color.2
                    );
                    self.palette_settings.count += 1;
                }
            }
            Message::RemovePalettePoint => {
                if self.palette_settings.count > 1 {
                    self.palette_settings.count -= 1;
                }
            }
            Message::OpenPaletteEditor => {
                self.palette_color_text = self.palette_settings.points.map(|point| {
                    format!(
                        "#{:02x}{:02x}{:02x}",
                        point.color.0, point.color.1, point.color.2
                    )
                });
                self.palette_editor_open = true;
            }
            Message::ClosePaletteEditor => self.palette_editor_open = false,
            Message::ApplyPaletteSequence => self.apply_palette_sequence(),
            Message::PresetNameChanged(name) => self.preset_name = name,
            Message::SavePreset => self.save_preset(),
            Message::SelectPreset(name) => {
                self.preset_name = name.clone();
                self.selected_preset = Some(name);
            }
            Message::ApplyPreset => self.apply_selected_preset(),
            Message::SetPresetSaveSection(section, enabled) => {
                self.preset_save_selection.set(section, enabled);
            }
            Message::SetTrayPresetSource(source) => {
                match app_profiles::save_tray_preset_source(source) {
                    Ok(()) => {
                        self.tray_preset_source = source;
                        instance::request_background_tray_menu_refresh();
                        self.notice(true, format!("Tray Presets now shows {source}"));
                    }
                    Err(error) => self.notice(false, error),
                }
            }
            Message::SelectBuiltInPreset(preset) => {
                self.selected_builtin_preset = preset;
                let selected = preset.preset_for_modes(&self.performance_options);
                self.builtin_apply_selection =
                    app_profiles::PresetApplySelection::available_for(&selected);
                if !self.hardware_capabilities.fan_modes
                    || selected.fan.as_ref().is_some_and(|fan| {
                        fan.mode == app_profiles::FanMode::Custom
                            && !self.hardware_capabilities.software_fan_curves
                    })
                {
                    self.builtin_apply_selection.cooling = false;
                }
                if !self.hardware_capabilities.flexicharger {
                    self.builtin_apply_selection.charging = false;
                }
                if !self.hardware_capabilities.rgb_keyboard {
                    self.builtin_apply_selection.keyboard = false;
                }
            }
            Message::SetBuiltInPresetSection(section, enabled) => {
                if section == app_profiles::PresetSection::Keyboard
                    && !self.hardware_capabilities.rgb_keyboard
                {
                    self.notice(false, "Keyboard lighting is unavailable on this device");
                } else if section == app_profiles::PresetSection::Performance
                    && !self.hardware_capabilities.performance_modes
                {
                    self.notice(false, "Performance modes are unavailable on this device");
                } else {
                    self.builtin_apply_selection.set(section, enabled);
                }
            }
            Message::ApplyBuiltInPreset(preset) => {
                let preset = self
                    .builtin_apply_selection
                    .filter(preset.preset_for_modes(&self.performance_options));
                if preset.sections().is_empty() {
                    self.notice(false, "Select at least one setting to apply");
                } else {
                    self.apply_preset(preset, "Ready-to-use");
                }
            }
            Message::ApplyTrayPreset(request) => self.apply_tray_preset(request),
            Message::DeletePreset => self.delete_selected_preset(),
            Message::BrightnessChanged(value) => {
                self.brightness = value;
                if self.effect_mode == keyboard_effect::Mode::DisplaySync {
                    let result = libacercontrol::dbus::AcerControlDBus::new()
                        .and_then(|bus| bus.set_keyboard_brightness(value));
                    match result {
                        Ok(()) => {
                            if let Some(controller) = &self.idle_controller {
                                controller.set_brightness(value);
                            }
                        }
                        Err(error) => {
                            self.notice(false, format!("Keyboard brightness failed: {error}"))
                        }
                    }
                } else {
                    self.apply_keyboard_settings();
                }
            }
            Message::RedChanged(value) => {
                self.color.r = value as f32 / 255.0;
                self.hex_color = format_hex_color(self.color);
                self.apply_keyboard_color_change();
            }
            Message::GreenChanged(value) => {
                self.color.g = value as f32 / 255.0;
                self.hex_color = format_hex_color(self.color);
                self.apply_keyboard_color_change();
            }
            Message::BlueChanged(value) => {
                self.color.b = value as f32 / 255.0;
                self.hex_color = format_hex_color(self.color);
                self.apply_keyboard_color_change();
            }
            Message::HexColorChanged(value) => {
                self.hex_color = value;
                if let Some((red, green, blue)) = parse_hex_color(&self.hex_color) {
                    if (red, green, blue)
                        != (
                            to_u8(self.color.r),
                            to_u8(self.color.g),
                            to_u8(self.color.b),
                        )
                    {
                        self.color = Color::from_rgb8(red, green, blue);
                        self.apply_keyboard_color_change();
                    }
                }
            }
            Message::SelectKeyboardZone(zone) => {
                if self.hardware_capabilities.keyboard_rgb_zones == 3
                    && zone.is_none_or(|index| index < 3)
                    && !self.effect_mode.is_active()
                {
                    self.selected_keyboard_zone = zone;
                    let color = zone
                        .map(|index| self.keyboard_zone_colors[index])
                        .unwrap_or(self.keyboard_zone_colors[0]);
                    self.color = Color::from_rgb8(color.0, color.1, color.2);
                    self.hex_color = format_hex_color(self.color);
                }
            }
            Message::TimeoutChanged(value) => self.apply_timeout(value.seconds()),
            Message::KeepOffAfterTimeoutChanged(enabled) => {
                self.apply_keep_off_after_timeout(enabled)
            }
            Message::KeyRemapSourceChanged(choice) => {
                self.key_remap_settings.source_key = choice.code;
            }
            Message::KeyRemapTargetChanged(value) => {
                self.key_remap_settings.target_chord = value;
            }
            Message::KeyRemapDisableChanged(disabled) => {
                self.key_remap_settings.disable_source = disabled;
            }
            Message::TestKeyRemap => self.test_key_remap(),
            Message::ConfirmKeyRemap => self.confirm_key_remap(),
            Message::StopKeyRemap => self.stop_key_remap(),
            Message::RefreshKeyRemap => self.refresh_key_remap(),
            Message::MinimizeToTrayChanged(enabled) => self.apply_minimize_to_tray(enabled),
            Message::RefreshStatus => self.about_info = about::AboutInfo::collect(),
            Message::RefreshBattery => self.refresh_battery(),
            Message::BatteryCustomChanged(value) => self.battery_custom = value,
            Message::BatteryStartChanged(value) => self.battery_start = value,
            Message::BatteryStopChanged(value) => self.battery_stop = value,
            Message::ApplyBatteryLimits => {
                let (enabled, start, stop) = if self.battery_custom {
                    (true, self.battery_start, self.battery_stop)
                } else {
                    (false, 95, 100)
                };
                let result = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.set_flexicharger_limits(enabled, start, stop));
                self.refresh_battery();
                self.battery_apply_status = match result {
                    Err(error) => format!("Charging change failed: {error}."),
                    Ok(()) => match &self.battery_status {
                        Some(Ok((current_enabled, current_start, current_stop, _, _)))
                            if (*current_enabled, *current_start, *current_stop)
                                == (enabled, start, stop) =>
                        {
                            "Firmware confirmed the charging limits.".into()
                        }
                        Some(Ok(_)) => "Firmware reported a different charging window.".into(),
                        _ => String::new(),
                    },
                };
            }
            Message::SetBatteryHealthMode(enabled) => {
                let result = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.set_battery_health_mode(enabled));
                self.refresh_battery();
                self.battery_health_mode_apply_status = match result {
                    Err(error) => format!("Battery health mode change failed: {error}."),
                    Ok(()) => match &self.battery_health_mode_status {
                        Some(Ok(current)) if *current == enabled => {
                            "Firmware confirmed the battery health mode.".into()
                        }
                        Some(Ok(_)) => "Firmware reported a different battery health mode.".into(),
                        _ => String::new(),
                    },
                };
            }
            Message::SelectPerformanceMode(mode) => {
                if self.hardware_capabilities.performance_modes
                    && self.performance_options.iter().any(|(id, _)| *id == mode)
                {
                    self.performance_selected = Some(mode);
                    self.performance_apply_status.clear();
                }
            }
            Message::ApplyPerformanceMode => {
                if !self.hardware_capabilities.performance_modes {
                    self.performance_apply_status =
                        "Performance mode changes are unavailable on this device.".into();
                    return Task::none();
                }
                let Some(mode) = self
                    .performance_selected
                    .filter(|mode| self.performance_options.iter().any(|(id, _)| *id == *mode))
                else {
                    self.performance_apply_status =
                        "Select a supported performance mode first.".into();
                    return Task::none();
                };
                let result = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.set_performance_mode(mode));
                let confirmed = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.performance_mode_details());
                let requested_name = self
                    .performance_options
                    .iter()
                    .find(|(id, _)| *id == mode)
                    .map(|(_, name)| name.as_str())
                    .unwrap_or("selected mode");
                self.performance_status = Some(confirmed.clone());
                self.performance_apply_status = match (result, confirmed) {
                    (Err(error), _) => format!("Performance mode change failed: {error}."),
                    (Ok(()), Ok(Some((actual, _)))) if actual == mode => {
                        format!("Applied {requested_name}.")
                    }
                    (Ok(()), Ok(Some((actual, _)))) => format!(
                        "Firmware reported {} after {} was requested.",
                        self.performance_options
                            .iter()
                            .find(|(id, _)| *id == actual)
                            .map(|(_, name)| name.as_str())
                            .unwrap_or("another mode"),
                        requested_name
                    ),
                    (Ok(()), Ok(None)) => {
                        "The change was sent, but firmware did not report a profile.".into()
                    }
                    (Ok(()), Err(error)) => {
                        format!("The change was sent, but readback failed: {error}.")
                    }
                };
            }
            Message::RefreshPerformance => {
                let response = libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| {
                    Ok((
                        bus.performance_mode_options()?,
                        bus.performance_mode_details()?,
                    ))
                });
                match response {
                    Ok((options, status))
                        if !options.is_empty()
                            && status.as_ref().is_some_and(|(id, _)| {
                                options.iter().any(|(option, _)| option == id)
                            }) =>
                    {
                        self.performance_options = options;
                        self.performance_selected = status.as_ref().map(|(id, _)| *id);
                        self.performance_status = Some(Ok(status));
                    }
                    Ok(_) => {
                        self.hardware_capabilities.performance_modes = false;
                        self.performance_options.clear();
                        self.performance_selected = None;
                        self.performance_status =
                            Some(Err("Performance modes are unavailable".to_owned()));
                    }
                    Err(error) => {
                        self.performance_selected = None;
                        self.performance_status = Some(Err(error));
                    }
                }
                self.performance_apply_status.clear();
            }
            Message::RefreshSystemControls => {
                self.system_control_status = crate::system_controls::SystemControlState::default();
                self.last_system_control_sync = Instant::now();
            }
            Message::ToggleSystemControl(id) => {
                if !self.hardware_capabilities.system_switches
                    && matches!(id.as_str(), "camera" | "touchpad")
                {
                    self.notice(
                        false,
                        "Camera and touchpad switches are unavailable on this model",
                    );
                    return Task::none();
                }
                let current = match id.as_str() {
                    "camera" => self.system_control_status.camera.clone(),
                    "touchpad" => self.system_control_status.touchpad.clone(),
                    "airplane" => self.system_control_status.airplane.clone(),
                    _ => Err("Unknown system control".into()),
                };
                match current.and_then(|active| crate::system_controls::toggle(&id, !active)) {
                    Ok(()) => {
                        self.system_control_status =
                            crate::system_controls::SystemControlState::default();
                        match crate::system_controls::save_persistent_state(
                            &self.system_control_status,
                            self.hardware_capabilities.system_switches,
                        ) {
                            Ok(()) => {
                                let label = match id.as_str() {
                                    "camera" => "Camera",
                                    "touchpad" => "Touchpad",
                                    "airplane" => "Airplane mode",
                                    _ => "System control",
                                };
                                self.notice(true, format!("{} updated", label));
                            }
                            Err(error) => self.notice(false, format!("Control changed, but the saved startup state could not be updated: {error}")),
                        }
                    }
                    Err(error) => self.notice(false, format!("Could not update {id}: {error}")),
                }
            }
            Message::PersistSystemControlsChanged(enabled) => {
                let previous = self.persist_system_controls;
                match crate::system_controls::set_persistent(
                    enabled,
                    &self.system_control_status,
                    self.hardware_capabilities.system_switches,
                )
                .and_then(|()| {
                    keyboard_idle::set_login_autostart(
                        enabled
                            || self.minimize_to_tray
                            || self.idle_timeout_seconds > 0
                            || self.effect_mode.is_active()
                            || self.key_remap_settings.enabled
                            || self.notification_preferences.any_enabled(),
                    )
                }) {
                    Ok(()) => {
                        self.persist_system_controls = enabled;
                        if enabled && !self.tray_ready {
                            match instance::start_background_service() {
                                Ok(()) => { self.tray_ready = true; self.idle_controller = None; }
                                Err(error) => self.notice(false, format!("Persistence is saved for next login, but startup service could not start now: {error}")),
                            }
                        } else if !enabled
                            && !self.minimize_to_tray
                            && self.idle_timeout_seconds == 0
                            && !self.effect_mode.is_active()
                            && !self.key_remap_settings.enabled
                            && !self.notification_preferences.any_enabled()
                        {
                            instance::request_background_quit();
                            self.tray_ready = false;
                        }
                        if self.notice.as_ref().is_none_or(|(ok, _, _)| *ok) {
                            self.notice(
                                true,
                                if enabled {
                                    "System controls will be restored when you log in"
                                } else {
                                    "System controls will no longer be restored at login"
                                },
                            );
                        }
                    }
                    Err(error) => {
                        let _ = crate::system_controls::set_persistent(
                            previous,
                            &self.system_control_status,
                            self.hardware_capabilities.system_switches,
                        );
                        let _ = keyboard_idle::set_login_autostart(
                            previous
                                || self.minimize_to_tray
                                || self.idle_timeout_seconds > 0
                                || self.effect_mode.is_active()
                                || self.key_remap_settings.enabled
                                || self.notification_preferences.any_enabled(),
                        );
                        self.notice(
                            false,
                            format!("Could not save system control persistence: {error}"),
                        );
                    }
                }
            }
            Message::CopyInstallationId => {
                if let Some(id) = self.installation_id.clone() {
                    self.installation_copied_at = Some(Instant::now());
                    return iced::clipboard::write(id);
                }
            }
            Message::CopyDiagnosticReport => {
                self.about_info = about::AboutInfo::collect();
                self.diagnostic_copied_at = Some(Instant::now());
                return iced::clipboard::write(self.about_info.diagnostic_report());
            }
            Message::CheckUpdates => self.start_update_check(),
            Message::RefreshReleaseNotes => self.start_release_notes_check(),
            Message::InstalledRelease(result) => {
                self.release_notes_checking = false;
                match result {
                    Ok(release) => {
                        let body = release.body.clone().unwrap_or_default();
                        self.release_notes_items = iced::widget::markdown::parse(&body).collect();
                        let body_is_empty = body.trim().is_empty();
                        self.release_notes = Some(release);
                        self.release_notes_status = if body_is_empty {
                            "This GitHub release does not include release notes.".to_owned()
                        } else {
                            String::new()
                        };
                    }
                    Err(error) => self.release_notes_status = error,
                }
            }
            Message::LatestRelease(result) => {
                self.update_checking = false;
                match result {
                    Ok(release) => {
                        let current = env!("CARGO_PKG_VERSION");
                        let comparison = about::compare_versions(current, &release.tag_name);
                        self.update_status = match comparison {
                            Some(std::cmp::Ordering::Less) => {
                                format!("Update available: {}", release.tag_name)
                            }
                            Some(std::cmp::Ordering::Equal) => {
                                format!("You are up to date ({current}).")
                            }
                            Some(std::cmp::Ordering::Greater) => format!(
                                "This build ({current}) is newer than the latest published release ({}).",
                                release.tag_name
                            ),
                            None => format!("Latest published version: {}", release.tag_name),
                        };
                        self.latest_release = Some(release);
                    }
                    Err(error) => {
                        self.update_status = if error.starts_with("No published release") {
                            error
                        } else {
                            format!("Could not check for updates: {error}")
                        }
                    }
                }
            }
            Message::TelemetryResult(result) => {
                self.telemetry_in_flight = false;
                match result {
                    Ok(()) => {
                        self.telemetry_registered = true;
                        self.telemetry_status =
                            "Registered. The installation ID is stored on this device.".to_owned();
                    }
                    Err(_) => {
                        self.telemetry_status =
                            "Not registered yet. AcerCtl will retry automatically.".to_owned();
                    }
                }
            }
            Message::OpenRelease(url) | Message::OpenLink(url) => {
                let _ = std::process::Command::new("xdg-open").arg(url).spawn();
            }
            Message::SetChartMode(mode) => self.chart_mode = mode,
            Message::ApplyPalette(red, green, blue) => {
                self.color = Color::from_rgb8(red, green, blue);
                self.hex_color = format_hex_color(self.color);
                self.apply_keyboard_color_change();
            }
            Message::Tick => {
                if self.page == Page::KeyRemapping
                    && self.last_key_remap_poll.elapsed() >= Duration::from_secs(1)
                {
                    self.refresh_key_remap();
                }
                while let Ok((kind, result)) = self.notification_test_receiver.try_recv() {
                    match result {
                        Ok(()) => {
                            log::info!("Desktop notification test accepted for {}", kind.label());
                            self.notice(
                                true,
                                format!(
                                    "The desktop accepted the {} test request. AcerCtl cannot confirm a banner was shown; check Do Not Disturb and your notification center if it is not visible.",
                                    kind.label()
                                ),
                            );
                        }
                        Err(error) => {
                            log::error!(
                                "Could not send {} test notification: {error}",
                                kind.label()
                            );
                            self.notice(
                                false,
                                format!(
                                    "Could not send the {} test notification: {error}",
                                    kind.label()
                                ),
                            );
                        }
                    }
                }
                if self.theme_preference == ThemePreference::System
                    && self.last_system_theme_check.elapsed() >= Duration::from_secs(5)
                {
                    self.system_theme_dark = theme::system_is_dark();
                    self.last_system_theme_check = Instant::now();
                }
                let effect_settings = keyboard_effect::load_settings();
                if effect_settings.mode != self.effect_mode {
                    self.effect_mode = effect_settings.mode;
                    self.selected_keyboard_zone = None;
                    self.animation_mode = match effect_settings.mode {
                        keyboard_effect::Mode::Breathing => components::AnimationMode::Breathing,
                        keyboard_effect::Mode::Rainbow => components::AnimationMode::Rainbow,
                        keyboard_effect::Mode::Flash => components::AnimationMode::Flash,
                        keyboard_effect::Mode::Random => components::AnimationMode::Random,
                        keyboard_effect::Mode::Thunder => components::AnimationMode::Thunder,
                        keyboard_effect::Mode::PaletteSequence => {
                            components::AnimationMode::PaletteSequence
                        }
                        keyboard_effect::Mode::Off | keyboard_effect::Mode::DisplaySync => {
                            components::AnimationMode::Off
                        }
                    };
                    self.animation_mode_confirmed = true;
                    self.rainbow_started =
                        (effect_settings.mode == keyboard_effect::Mode::Rainbow).then(Instant::now);
                    self.display_sync_color = None;
                    let color = if effect_settings.mode.is_active() {
                        effect_settings.manual_color
                    } else {
                        self.keyboard_zone_colors[0]
                    };
                    self.color = Color::from_rgb8(color.0, color.1, color.2);
                    self.hex_color = format_hex_color(self.color);
                }
                self.display_sync_saturation = effect_settings.saturation_offset;
                self.rainbow_speed_offset = effect_settings.rainbow_speed_offset;
                self.breathing_speed_offset = effect_settings.breathing_speed_offset;
                self.effect_speed_offset = effect_settings.effect_speed_offset;
                self.thunder_peak_brightness = effect_settings.thunder_peak_brightness;
                if !self.palette_editor_open {
                    self.palette_settings = effect_settings.palette;
                    self.palette_color_text = effect_settings.palette.points.map(|point| {
                        format!(
                            "#{:02x}{:02x}{:02x}",
                            point.color.0, point.color.1, point.color.2
                        )
                    });
                }
                let effect_status = keyboard_effect::load_status();
                self.display_sync_color = if self.effect_mode == keyboard_effect::Mode::DisplaySync
                {
                    effect_status.color
                } else {
                    None
                };
                if effect_status.error != self.last_effect_error {
                    if let Some(error) = &effect_status.error {
                        self.notice(false, format!("Keyboard effect stopped: {error}"));
                    }
                    self.last_effect_error = effect_status.error;
                }
                if self
                    .installation_copied_at
                    .is_some_and(|at| at.elapsed() >= Duration::from_secs(2))
                {
                    self.installation_copied_at = None;
                }
                if self
                    .diagnostic_copied_at
                    .is_some_and(|at| at.elapsed() >= Duration::from_secs(2))
                {
                    self.diagnostic_copied_at = None;
                }
                if let Ok(result) = self.telemetry_receiver.try_recv() {
                    return self.update(Message::TelemetryResult(result));
                }
                if !self.telemetry_registered
                    && !self.telemetry_in_flight
                    && self.installation_id.is_some()
                    && self
                        .last_telemetry_attempt
                        .is_none_or(|last| last.elapsed() >= Duration::from_secs(300))
                {
                    self.telemetry_in_flight = true;
                    self.last_telemetry_attempt = Some(Instant::now());
                    let id_hash = self.installation_id.clone().unwrap_or_default();
                    let sender = self.telemetry_sender.clone();
                    std::thread::spawn(move || {
                        let _ = sender.send(telemetry::register(&id_hash));
                    });
                }
                if self.last_fan_curve_sync.elapsed() >= Duration::from_secs(1) {
                    if let Ok(bus) = libacercontrol::dbus::AcerControlDBus::new() {
                        if let Ok(active) = bus.fan_curve_selected() {
                            if self.fan_curve_active && !active {
                                self.fan_mode = components::FanMode::Auto;
                                self.fan_mode_confirmed = true;
                                self.notice(
                                    false,
                                    "Fan curve stopped; automatic firmware control was restored",
                                );
                            } else if active {
                                let points = bus.fan_curve_points().ok();
                                self.fan_curve = points.unwrap_or(self.fan_curve);
                                self.fan_mode = if points == Some(ACERCTL_FAN_CURVE) {
                                    components::FanMode::AcerCtl
                                } else {
                                    components::FanMode::Custom
                                };
                                self.fan_mode_confirmed = true;
                            }
                            self.fan_curve_active = active;
                        }
                        if !self.hardware_capabilities.software_fan_curves
                            && let Ok(status) = bus.fan_mode_status()
                        {
                            match status {
                                0 => {
                                    self.fan_mode = components::FanMode::Auto;
                                    self.fan_mode_confirmed = true;
                                    self.fan_mode_read_only = false;
                                    self.fan_mode_status_unknown = false;
                                }
                                1 => {
                                    self.fan_mode = components::FanMode::Max;
                                    self.fan_mode_confirmed = true;
                                    self.fan_mode_read_only = false;
                                    self.fan_mode_status_unknown = false;
                                }
                                2 | 3 => {
                                    self.fan_mode_confirmed = false;
                                    self.fan_mode_read_only = true;
                                    self.fan_mode_status_unknown = false;
                                }
                                _ => {
                                    self.fan_mode_confirmed = false;
                                    self.fan_mode_read_only = true;
                                    self.fan_mode_status_unknown = true;
                                }
                            }
                        }
                    }
                    self.last_fan_curve_sync = Instant::now();
                }
                if self.last_brightness_sync.elapsed() >= Duration::from_millis(500) {
                    if let Ok(bus) = libacercontrol::dbus::AcerControlDBus::new() {
                        if self.tray_ready {
                            // The tray owns idle fades and writes transient brightness values.
                            // Read the saved target here so the UI cannot persist a fade/off frame.
                            if let Ok(value) = bus.keyboard_brightness() {
                                self.brightness = value;
                            }
                        } else if let Ok(value) = bus.current_keyboard_brightness() {
                            if value != self.brightness
                                && !self.idle_controller.as_ref().is_some_and(|controller| {
                                    controller.is_transitioning()
                                        || controller.is_dimmed()
                                        || controller.is_kept_off_after_timeout()
                                })
                            {
                                if bus.set_keyboard_brightness(value).is_ok() {
                                    self.brightness = value;
                                    if let Some(controller) = &self.idle_controller {
                                        controller.set_brightness(value);
                                    }
                                }
                            }
                        }
                    }
                    self.last_brightness_sync = Instant::now();
                }
                if let Ok(result) = self.update_receiver.try_recv() {
                    return self.update(Message::LatestRelease(result));
                }
                if let Ok(result) = self.release_notes_receiver.try_recv() {
                    return self.update(Message::InstalledRelease(result));
                }
                if self
                    .notice
                    .as_ref()
                    .is_some_and(|(_, _, created)| created.elapsed() >= Duration::from_secs(5))
                {
                    self.notice_dismissing = true;
                }
                if self.last_dashboard_sample.elapsed() >= Duration::from_millis(1500) {
                    self.dashboard_samples.push_back(DashboardSample::read());
                    while self.dashboard_samples.len() > 30 {
                        self.dashboard_samples.pop_front();
                    }
                    self.last_dashboard_sample = Instant::now();
                }
                if self.last_system_control_sync.elapsed() >= Duration::from_secs(2) {
                    self.system_control_status =
                        crate::system_controls::SystemControlState::default();
                    self.last_system_control_sync = Instant::now();
                }
                if let Some(request) =
                    instance::take_tray_preset_request().or_else(|| self.pending_tray_preset.take())
                {
                    return self.update(Message::ApplyTrayPreset(request));
                }
                if let Some(page) = instance::take_navigation_request() {
                    return self.update(Message::Navigate(page));
                }
                if instance::take_activation_request() {
                    return iced::window::oldest().then(|id| match id {
                        Some(id) => iced::window::set_mode(id, iced::window::Mode::Windowed)
                            .then(move |_: ()| iced::window::minimize(id, false))
                            .then(move |_: ()| iced::window::gain_focus(id)),
                        None => Task::none(),
                    });
                }
                if instance::take_window_quit_request() {
                    return iced::window::oldest().then(|id| match id {
                        Some(id) => iced::window::close(id),
                        None => Task::none(),
                    });
                }
            }
            Message::CloseRequested(id) => {
                if self.tray_ready
                    && (self.minimize_to_tray
                        || self.effect_mode.is_active()
                        || self.key_remap_settings.enabled)
                {
                    log::info!(
                        "Window closed; the background tray service continues the keyboard effect and other enabled features."
                    );
                }
                return iced::window::close(id);
            }
        }
        Task::none()
    }

    fn refresh_battery(&mut self) {
        self.battery_details = crate::battery::read_details();
        self.battery_health_mode_status = if self.hardware_capabilities.battery_health_mode {
            Some(
                libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.battery_health_mode()),
            )
        } else {
            None
        };
        if !self.hardware_capabilities.flexicharger {
            self.battery_status = None;
            return;
        }
        let result =
            libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| bus.flexicharger_status());
        if let Ok((enabled, start, stop, starts, stops)) = &result {
            self.battery_custom = *enabled;
            self.battery_start = if starts.contains(start) {
                *start
            } else {
                starts.first().copied().unwrap_or(0)
            };
            self.battery_stop = if stops.contains(stop) {
                *stop
            } else {
                stops.last().copied().unwrap_or(0)
            };
            self.battery_apply_status.clear();
        }
        self.battery_status = Some(result);
    }

    fn apply_keyboard_color_change(&mut self) {
        if !self.hardware_capabilities.rgb_keyboard {
            return;
        }
        let color = (
            to_u8(self.color.r),
            to_u8(self.color.g),
            to_u8(self.color.b),
        );
        if self.effect_mode.is_active() {
            let mut settings = keyboard_effect::load_settings();
            settings.mode = self.effect_mode;
            settings.manual_color = color;
            settings.manual_zone_colors = self.keyboard_zone_colors;
            if let Err(error) = keyboard_effect::save_settings(settings) {
                self.notice(
                    false,
                    format!("Could not save the keyboard effect color: {error}"),
                );
            }
            return;
        }

        if self.hardware_capabilities.keyboard_rgb_zones == 3 {
            if let Some(index) = self.selected_keyboard_zone.filter(|index| *index < 3) {
                self.keyboard_zone_colors[index] = color;
            } else {
                self.keyboard_zone_colors = [color; 3];
            }
        } else {
            self.keyboard_zone_colors = [color; 3];
        }

        self.apply_keyboard_settings();
    }

    fn apply_keyboard_settings(&mut self) {
        if !self.hardware_capabilities.rgb_keyboard {
            return;
        }
        if !self.apply_effect_mode(keyboard_effect::Mode::Off) {
            return;
        }
        let result = libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| {
            bus.set_keyboard_brightness(self.brightness)?;
            bus.stop_animation()?;
            if self.hardware_capabilities.keyboard_rgb_zones == 3 {
                bus.set_keyboard_zone_colors(&self.keyboard_zone_colors)
            } else {
                bus.set_keyboard_color(
                    self.keyboard_zone_colors[0].0,
                    self.keyboard_zone_colors[0].1,
                    self.keyboard_zone_colors[0].2,
                )
            }
        });
        match result {
            Ok(()) => {
                if let Some(controller) = &self.idle_controller {
                    controller.set_brightness(self.brightness);
                }
                self.animation_mode = components::AnimationMode::Off;
                self.animation_mode_confirmed = true;
                self.notice(true, "Keyboard lighting applied");
            }
            Err(error) => self.notice(false, format!("Keyboard lighting failed: {error}")),
        }
    }
}
