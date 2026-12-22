mod actions;
pub(crate) mod animated_icons;
mod charts;
mod color;
mod keyboard;
mod message;
mod segmented;
mod state;
pub(crate) mod theme;
mod views;
mod widgets;

use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use iced::{Color, Subscription};

use crate::{
    about, app_profiles, components, instance, keyboard_effect, keyboard_idle, keyboard_remap,
    libacercontrol, notifications, system_controls, telemetry,
};

use color::format_hex_color;
use state::{DashboardSample, GpuVendor};
use theme::{ACERCTL_FAN_CURVE, DEFAULT_FAN_CURVE};

pub(crate) use message::{ChartMode, Message, Page, SettingsTab, TimeoutChoice};
use theme::{ColorTheme, ThemePreference};

pub(crate) struct ControlCenter {
    page: Page,
    settings_tab: SettingsTab,
    theme_preference: ThemePreference,
    color_theme: ColorTheme,
    app_icon: crate::app_icon::AppIcon,
    hardware_capabilities: libacercontrol::dbus::HardwareCapabilities,
    system_theme_dark: bool,
    last_system_theme_check: Instant,
    battery_status: Option<Result<(bool, u8, u8, Vec<u8>, Vec<u8>), String>>,
    battery_health_mode_status: Option<Result<bool, String>>,
    battery_health_mode_apply_status: String,
    battery_details: Vec<crate::battery::BatteryDetails>,
    battery_custom: bool,
    battery_start: u8,
    battery_stop: u8,
    battery_apply_status: String,
    performance_status: Option<Result<Option<(u8, String)>, String>>,
    performance_options: Vec<(u8, String)>,
    performance_selected: Option<u8>,
    performance_apply_status: String,
    system_control_status: system_controls::SystemControlState,
    persist_system_controls: bool,
    last_system_control_sync: Instant,
    brightness: u8,
    color: Color,
    hex_color: String,
    keyboard_zone_colors: [(u8, u8, u8); 3],
    selected_keyboard_zone: Option<usize>,
    preset_name: String,
    presets: Vec<app_profiles::Preset>,
    selected_preset: Option<String>,
    preset_save_selection: app_profiles::PresetApplySelection,
    selected_builtin_preset: app_profiles::BuiltInPreset,
    builtin_apply_selection: app_profiles::PresetApplySelection,
    tray_preset_source: app_profiles::TrayPresetSource,
    pending_tray_preset: Option<instance::TrayPresetRequest>,
    last_applied_preset: Option<(String, &'static str, bool)>,
    preset_load_error: Option<String>,
    notice: Option<(bool, String, Instant)>,
    notice_dismissing: bool,
    notice_animation: f32,
    fan_mode: components::FanMode,
    fan_mode_confirmed: bool,
    fan_mode_read_only: bool,
    fan_mode_status_unknown: bool,
    fan_curve: [u8; 8],
    fan_curve_active: bool,
    animation_mode: components::AnimationMode,
    animation_mode_confirmed: bool,
    rainbow_started: Option<Instant>,
    effect_mode: keyboard_effect::Mode,
    display_sync_color: Option<keyboard_effect::Rgb>,
    display_sync_saturation: i16,
    rainbow_speed_offset: i16,
    breathing_speed_offset: i16,
    effect_speed_offset: i16,
    thunder_peak_brightness: u8,
    palette_settings: keyboard_effect::PaletteSettings,
    palette_color_text: [String; keyboard_effect::PALETTE_MAX_POINTS],
    palette_editor_open: bool,
    last_effect_error: Option<String>,
    idle_timeout_seconds: u32,
    keep_off_after_timeout: bool,
    key_remap_settings: keyboard_remap::Settings,
    key_remap_status: String,
    key_remap_device_status: String,
    key_remap_test_started_at: Option<Instant>,
    last_key_remap_poll: Instant,
    minimize_to_tray: bool,
    notification_preferences: notifications::Preferences,
    notification_test_sender: mpsc::Sender<(notifications::Kind, Result<(), String>)>,
    notification_test_receiver: mpsc::Receiver<(notifications::Kind, Result<(), String>)>,
    tray_ready: bool,
    idle_controller: Option<keyboard_idle::KeyboardIdleController>,
    last_brightness_sync: Instant,
    last_fan_curve_sync: Instant,
    about_info: about::AboutInfo,
    update_sender: mpsc::Sender<Result<about::LatestRelease, String>>,
    update_receiver: mpsc::Receiver<Result<about::LatestRelease, String>>,
    update_checking: bool,
    update_status: String,
    latest_release: Option<about::LatestRelease>,
    release_notes_sender: mpsc::Sender<Result<about::LatestRelease, String>>,
    release_notes_receiver: mpsc::Receiver<Result<about::LatestRelease, String>>,
    release_notes_checking: bool,
    release_notes_attempted: bool,
    release_notes_status: String,
    release_notes: Option<about::LatestRelease>,
    release_notes_items: Vec<iced::widget::markdown::Item>,
    installation_id: Option<String>,
    installation_copied_at: Option<Instant>,
    diagnostic_copied_at: Option<Instant>,
    telemetry_status: String,
    telemetry_registered: bool,
    telemetry_in_flight: bool,
    last_telemetry_attempt: Option<Instant>,
    telemetry_sender: mpsc::Sender<Result<(), String>>,
    telemetry_receiver: mpsc::Receiver<Result<(), String>>,
    dashboard_samples: VecDeque<DashboardSample>,
    last_dashboard_sample: Instant,
    chart_mode: ChartMode,
    gpu_vendor: GpuVendor,
    sidebar_collapsed: bool,
    sidebar_width: f32,
    hovered_sidebar_icon: Option<(Page, Instant)>,
    maintainers: Option<Result<Vec<crate::maintainers::Maintainer>, String>>,
    maintainers_loading: bool,
}

impl ControlCenter {
    pub(crate) fn new(background_ready: bool, initial_page: Page) -> Self {
        let theme_preference = theme::load_preference();
        let color_theme = theme::load_color_theme();
        let app_icon = crate::app_icon::load();
        let system_theme_dark =
            theme_preference == ThemePreference::System && theme::system_is_dark();
        let bus = libacercontrol::dbus::AcerControlDBus::new().ok();
        let mut hardware_capabilities = bus
            .as_ref()
            .and_then(|bus| bus.hardware_capabilities().ok())
            .unwrap_or_default();
        let mut performance_options = Vec::new();
        let mut performance_status = None;
        if hardware_capabilities.performance_modes {
            if let Some(bus) = bus.as_ref() {
                performance_options = bus.performance_mode_options().unwrap_or_default();
                performance_status = Some(bus.performance_mode_details());
            }
            let current = performance_status
                .as_ref()
                .and_then(|status| status.as_ref().ok())
                .and_then(|mode| mode.as_ref().map(|(id, _)| *id));
            if performance_options.is_empty()
                || !current
                    .is_some_and(|id| performance_options.iter().any(|(option, _)| *option == id))
            {
                hardware_capabilities.performance_modes = false;
                performance_options.clear();
                performance_status = None;
            }
        }
        let performance_selected = performance_status
            .as_ref()
            .and_then(|status| status.as_ref().ok())
            .and_then(|mode| mode.as_ref().map(|(id, _)| *id));
        let initial_page =
            if initial_page == Page::Performance && !hardware_capabilities.performance_modes {
                Page::Dashboard
            } else {
                initial_page
            };
        let effect_settings = keyboard_effect::load_settings();
        let brightness = hardware_capabilities
            .rgb_keyboard
            .then(|| {
                bus.as_ref()
                    .and_then(|bus| bus.keyboard_brightness().ok())
                    .unwrap_or(128)
            })
            .unwrap_or(128);
        let mut keyboard_zone_colors = bus
            .as_ref()
            .and_then(|bus| bus.keyboard_zone_colors().ok())
            .filter(|colors| colors.len() == 3)
            .map(|colors| [colors[0], colors[1], colors[2]])
            .unwrap_or_else(|| {
                let color = bus
                    .as_ref()
                    .and_then(|bus| bus.keyboard_color().ok())
                    .unwrap_or((245, 245, 245));
                [color; 3]
            });
        if effect_settings.mode.is_active() && hardware_capabilities.keyboard_rgb_zones == 3 {
            keyboard_zone_colors = effect_settings.manual_zone_colors;
        }
        let color = if effect_settings.mode.is_active() {
            Color::from_rgb8(
                effect_settings.manual_color.0,
                effect_settings.manual_color.1,
                effect_settings.manual_color.2,
            )
        } else {
            Color::from_rgb8(
                keyboard_zone_colors[0].0,
                keyboard_zone_colors[0].1,
                keyboard_zone_colors[0].2,
            )
        };
        let fan_curve_active = hardware_capabilities.software_fan_curves
            && bus
                .as_ref()
                .and_then(|bus| bus.fan_curve_selected().ok())
                .unwrap_or(false);
        let fan_curve = hardware_capabilities
            .software_fan_curves
            .then(|| {
                bus.as_ref()
                    .and_then(|bus| bus.fan_curve_points().ok())
                    .unwrap_or(DEFAULT_FAN_CURVE)
            })
            .unwrap_or(DEFAULT_FAN_CURVE);
        let legacy_fan_mode = hardware_capabilities
            .fan_modes
            .then(|| bus.as_ref().and_then(|bus| bus.fan_max_selected().ok()))
            .flatten()
            .map(|max| {
                (
                    if max {
                        components::FanMode::Max
                    } else {
                        components::FanMode::Auto
                    },
                    true,
                )
            })
            .unwrap_or((components::FanMode::Auto, false));
        let fan_mode_status = hardware_capabilities
            .fan_modes
            .then(|| bus.as_ref().and_then(|bus| bus.fan_mode_status().ok()))
            .flatten();
        let (mut fan_mode, mut fan_mode_confirmed, mut fan_mode_read_only, fan_mode_status_unknown) =
            match fan_mode_status {
                Some(0) => (components::FanMode::Auto, true, false, false),
                Some(1) => (components::FanMode::Max, true, false, false),
                Some(2) if fan_curve_active => (
                    if fan_curve == ACERCTL_FAN_CURVE {
                        components::FanMode::AcerCtl
                    } else {
                        components::FanMode::Custom
                    },
                    true,
                    false,
                    false,
                ),
                Some(2) => (components::FanMode::Auto, false, true, false),
                Some(3) => (components::FanMode::Auto, false, true, false),
                Some(4) => (components::FanMode::Auto, false, true, true),
                _ => (legacy_fan_mode.0, legacy_fan_mode.1, false, false),
            };
        if fan_curve_active {
            fan_mode = if fan_curve == ACERCTL_FAN_CURVE {
                components::FanMode::AcerCtl
            } else {
                components::FanMode::Custom
            };
            fan_mode_confirmed = true;
            fan_mode_read_only = false;
        }
        let (animation_mode, animation_mode_confirmed) = if !hardware_capabilities.rgb_keyboard {
            (components::AnimationMode::Off, false)
        } else {
            match effect_settings.mode {
                keyboard_effect::Mode::Breathing => (components::AnimationMode::Breathing, true),
                keyboard_effect::Mode::Rainbow => (components::AnimationMode::Rainbow, true),
                keyboard_effect::Mode::Flash => (components::AnimationMode::Flash, true),
                keyboard_effect::Mode::Random => (components::AnimationMode::Random, true),
                keyboard_effect::Mode::Thunder => (components::AnimationMode::Thunder, true),
                keyboard_effect::Mode::PaletteSequence => {
                    (components::AnimationMode::PaletteSequence, true)
                }
                keyboard_effect::Mode::DisplaySync => (components::AnimationMode::Off, true),
                keyboard_effect::Mode::Off => bus
                    .as_ref()
                    .and_then(|bus| bus.breathing_selected().ok())
                    .map(|breathing| {
                        (
                            if breathing {
                                components::AnimationMode::Breathing
                            } else {
                                components::AnimationMode::Off
                            },
                            true,
                        )
                    })
                    .unwrap_or((components::AnimationMode::Off, false)),
            }
        };
        let idle_timeout_seconds = keyboard_idle::load_timeout();
        let keep_off_after_timeout = keyboard_idle::load_keep_off_after_timeout();
        let (presets, preset_load_error) = match app_profiles::load_presets() {
            Ok(profiles) => (profiles, None),
            Err(error) => {
                log::warn!("Could not load saved app presets: {error}");
                (Vec::new(), Some(error))
            }
        };
        let selected_preset = presets.first().map(|preset| preset.name.clone());
        let selected_builtin_preset = app_profiles::BuiltInPreset::DEFAULT;
        let selected_builtin = selected_builtin_preset.preset_for_modes(&performance_options);
        let mut builtin_apply_selection =
            app_profiles::PresetApplySelection::available_for(&selected_builtin);
        if !hardware_capabilities.fan_modes
            || selected_builtin.fan.as_ref().is_some_and(|fan| {
                fan.mode == app_profiles::FanMode::Custom
                    && !hardware_capabilities.software_fan_curves
            })
        {
            builtin_apply_selection.cooling = false;
        }
        if !hardware_capabilities.flexicharger {
            builtin_apply_selection.charging = false;
        }
        if !hardware_capabilities.rgb_keyboard {
            builtin_apply_selection.keyboard = false;
        }
        if !hardware_capabilities.performance_modes {
            builtin_apply_selection.performance = false;
        }
        let minimize_to_tray = keyboard_idle::load_minimize_to_tray();
        let persist_system_controls = system_controls::persistent_enabled();
        let notification_preferences = notifications::load_preferences();
        let key_remap_settings = keyboard_remap::load_settings();
        let key_remap_status = bus
            .as_ref()
            .and_then(|bus| bus.key_remap_status().ok())
            .unwrap_or_else(|| "The AcerCtl system service is unavailable".into());
        let key_remap_device_status = bus
            .as_ref()
            .and_then(|bus| bus.key_remap_device_status().ok())
            .unwrap_or_else(|| "The built-in keyboard status is unavailable".into());
        let autostart_error = keyboard_idle::set_login_autostart(
            idle_timeout_seconds > 0
                || minimize_to_tray
                || persist_system_controls
                || (hardware_capabilities.rgb_keyboard && effect_settings.mode.is_active())
                || key_remap_settings.enabled
                || notification_preferences.any_enabled(),
        )
        .err();
        let (update_sender, update_receiver) = mpsc::channel();
        let (release_notes_sender, release_notes_receiver) = mpsc::channel();
        let (notification_test_sender, notification_test_receiver) = mpsc::channel();
        let (telemetry_sender, telemetry_receiver) = mpsc::channel();
        let installation_id = telemetry::load_or_create_install_id().ok();
        let telemetry_registered = installation_id
            .as_deref()
            .is_some_and(telemetry::is_registered);
        let telemetry_status = if telemetry_registered {
            "Registered. The installation ID is stored on this device.".to_owned()
        } else if installation_id.is_some() {
            "Waiting to register. AcerCtl retries when an internet connection is available."
                .to_owned()
        } else {
            "Could not create a local installation ID.".to_owned()
        };
        let rgb_keyboard_supported = hardware_capabilities.rgb_keyboard;
        Self {
            page: initial_page, settings_tab: SettingsTab::General, theme_preference, color_theme, app_icon, hardware_capabilities, system_theme_dark, last_system_theme_check: Instant::now(), battery_status: None, battery_health_mode_status: None, battery_health_mode_apply_status: String::new(), battery_details: Vec::new(), battery_custom: false, battery_start: 0, battery_stop: 0, battery_apply_status: String::new(), performance_status, performance_options, performance_selected, performance_apply_status: String::new(), brightness, hex_color: format_hex_color(color), color, keyboard_zone_colors, selected_keyboard_zone: None,
            preset_name: String::new(),
            presets,
            selected_preset,
            preset_save_selection: app_profiles::PresetApplySelection::ALL,
            selected_builtin_preset,
            builtin_apply_selection,
            tray_preset_source: app_profiles::load_tray_preset_source(),
            pending_tray_preset: instance::requested_tray_preset(),
            last_applied_preset: None,
            preset_load_error,
            system_control_status: system_controls::SystemControlState::default(), last_system_control_sync: Instant::now(),
            persist_system_controls,
            notice: autostart_error.map(|error| (false, format!("Could not configure AcerCtl background startup: {error}"), Instant::now()))
                .or_else(|| (!background_ready && rgb_keyboard_supported && effect_settings.mode.is_active()).then(|| (false, "The keyboard effect is saved, but the background service could not start.".to_owned(), Instant::now())))
                .or_else(|| (!background_ready && minimize_to_tray).then(|| (false, "Minimize to tray remains enabled, but the tray service is unavailable.".to_owned(), Instant::now())))
                .or_else(|| (!background_ready && crate::hotkey::enabled()).then(|| (false, "The Fn + / application shortcut is saved, but the background service could not start.".to_owned(), Instant::now())))
                .or_else(|| (!background_ready && notification_preferences.any_enabled()).then(|| (false, "Desktop notifications are enabled, but the background service could not start.".to_owned(), Instant::now()))),
            notice_dismissing: false, notice_animation: 0.0,
            fan_mode, fan_mode_confirmed, fan_mode_read_only, fan_mode_status_unknown, fan_curve, fan_curve_active,
            animation_mode, animation_mode_confirmed,
            rainbow_started: (rgb_keyboard_supported && effect_settings.mode == keyboard_effect::Mode::Rainbow).then(Instant::now),
            effect_mode: if rgb_keyboard_supported { effect_settings.mode } else { keyboard_effect::Mode::Off },
            display_sync_color: (rgb_keyboard_supported && effect_settings.mode == keyboard_effect::Mode::DisplaySync)
                .then(|| keyboard_effect::load_status().color)
                .flatten(),
            display_sync_saturation: effect_settings.saturation_offset,
            rainbow_speed_offset: effect_settings.rainbow_speed_offset,
            breathing_speed_offset: effect_settings.breathing_speed_offset,
            effect_speed_offset: effect_settings.effect_speed_offset,
            thunder_peak_brightness: effect_settings.thunder_peak_brightness,
            palette_settings: effect_settings.palette,
            palette_color_text: effect_settings.palette.points.map(|point| {
                format!("#{:02x}{:02x}{:02x}", point.color.0, point.color.1, point.color.2)
            }),
            palette_editor_open: false,
            last_effect_error: keyboard_effect::load_status().error,
            idle_timeout_seconds, keep_off_after_timeout, minimize_to_tray, notification_preferences, notification_test_sender, notification_test_receiver, tray_ready: background_ready,
            idle_controller: (!background_ready && rgb_keyboard_supported && idle_timeout_seconds > 0).then(|| keyboard_idle::KeyboardIdleController::new(idle_timeout_seconds, brightness, keep_off_after_timeout)),
            key_remap_settings,
            key_remap_status,
            key_remap_device_status,
            key_remap_test_started_at: None,
            last_key_remap_poll: Instant::now(),
            last_brightness_sync: Instant::now(), last_fan_curve_sync: Instant::now(), about_info: about::AboutInfo::collect(), update_sender, update_receiver,
            update_checking: false, update_status: "Automatic checks run daily in the background when update notifications are enabled.".to_owned(), latest_release: None,
            release_notes_sender, release_notes_receiver, release_notes_checking: false, release_notes_attempted: false,
            release_notes_status: format!("Release notes for AcerCtl {} will load when you open this tab.", env!("CARGO_PKG_VERSION")),
            release_notes: None, release_notes_items: Vec::new(),
            installation_id, installation_copied_at: None, diagnostic_copied_at: None, telemetry_status, telemetry_registered, telemetry_in_flight: false,
            last_telemetry_attempt: None, telemetry_sender, telemetry_receiver,
            dashboard_samples: VecDeque::from([DashboardSample::read()]), last_dashboard_sample: Instant::now(), chart_mode: ChartMode::Temperature,
            gpu_vendor: GpuVendor::detect(),
            sidebar_collapsed: false, sidebar_width: 232.0, hovered_sidebar_icon: None,
            maintainers: None, maintainers_loading: false,
        }
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let sidebar_target = if self.sidebar_collapsed { 70.0 } else { 232.0 };
        let sidebar_animation = if (sidebar_target - self.sidebar_width).abs() > 0.65 {
            iced::time::every(Duration::from_millis(16)).map(|_| Message::SidebarAnimationTick)
        } else {
            Subscription::none()
        };
        let notice_animation = if self.notice.is_some() {
            iced::time::every(Duration::from_millis(16)).map(|_| Message::NoticeAnimationTick)
        } else {
            Subscription::none()
        };
        let icon_animation = if self.hovered_sidebar_icon.is_some() {
            iced::time::every(Duration::from_millis(16)).map(|_| Message::SidebarIconAnimationTick)
        } else {
            Subscription::none()
        };
        Subscription::batch([
            iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick),
            sidebar_animation,
            notice_animation,
            icon_animation,
            iced::window::close_requests().map(Message::CloseRequested),
        ])
    }

    pub(crate) fn iced_theme(&self) -> iced::Theme {
        let dark = match self.theme_preference {
            ThemePreference::Dark => true,
            ThemePreference::Light => false,
            ThemePreference::System => self.system_theme_dark,
        };
        theme::app_theme(dark, self.color_theme)
    }
}

impl Drop for ControlCenter {
    fn drop(&mut self) {
        if !self.minimize_to_tray
            && self.idle_timeout_seconds == 0
            && !self.persist_system_controls
            && !self.effect_mode.is_active()
            && !self.notification_preferences.any_enabled()
            && !crate::hotkey::enabled()
        {
            instance::request_background_quit();
        }
    }
}
