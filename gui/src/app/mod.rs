mod actions;
mod charts;
mod segmented;
mod color;
mod keyboard;
mod message;
mod state;
mod theme;
mod views;
mod widgets;

use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use iced::{Color, Subscription};

use crate::display_sync::DisplaySync;
use crate::{about, components, instance, keyboard_idle, libacercontrol, system_controls, telemetry};

use color::format_hex_color;
use state::{DashboardSample, GpuVendor};
use theme::DEFAULT_FAN_CURVE;

pub(crate) use message::{ChartMode, Message, Page, TimeoutChoice};

pub(crate) struct ControlCenter {
    page: Page,
    battery_status: Option<Result<(bool, u8, u8, Vec<u8>, Vec<u8>), String>>,
    battery_custom: bool,
    battery_start: u8,
    battery_stop: u8,
    battery_apply_status: String,
    performance_status: Option<Result<Option<u8>, String>>,
    system_control_status: system_controls::SystemControlState,
    persist_system_controls: bool,
    last_system_control_sync: Instant,
    brightness: u8,
    color: Color,
    hex_color: String,
    notice: Option<(bool, String, Instant)>,
    notice_dismissing: bool,
    notice_animation: f32,
    fan_mode: components::FanMode,
    fan_mode_confirmed: bool,
    fan_curve: [u8; 8],
    fan_curve_active: bool,
    animation_mode: components::AnimationMode,
    animation_mode_confirmed: bool,
    rainbow_started: Option<Instant>,
    display_sync: Option<DisplaySync>,
    idle_timeout_seconds: u32,
    minimize_to_tray: bool,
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
    update_notice: Option<about::LatestRelease>,
    update_notice_animation: f32,
    auto_update_pending: bool,
    installation_id: Option<String>,
    installation_copied_at: Option<Instant>,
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
    maintainers: Option<Result<Vec<crate::maintainers::Maintainer>, String>>,
    maintainers_loading: bool,
}

impl ControlCenter {
    pub(crate) fn new(background_ready: bool) -> Self {
        let bus = libacercontrol::dbus::AcerControlDBus::new().ok();
        let brightness = bus
            .as_ref()
            .and_then(|bus| bus.keyboard_brightness().ok())
            .unwrap_or(128);
        let color = bus
            .as_ref()
            .and_then(|bus| bus.keyboard_color().ok())
            .map(|(r, g, b)| Color::from_rgb8(r, g, b))
            .unwrap_or(Color::from_rgb8(245, 245, 245));
        let fan_curve_active = bus
            .as_ref()
            .and_then(|bus| bus.fan_curve_selected().ok())
            .unwrap_or(false);
        let fan_curve = bus
            .as_ref()
            .and_then(|bus| bus.fan_curve_points().ok())
            .unwrap_or(DEFAULT_FAN_CURVE);
        let (mut fan_mode, fan_mode_confirmed) = bus
            .as_ref()
            .and_then(|bus| bus.fan_max_selected().ok())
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
        if fan_curve_active {
            fan_mode = components::FanMode::Custom;
        }
        let (animation_mode, animation_mode_confirmed) = bus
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
            .unwrap_or((components::AnimationMode::Off, false));
        let idle_timeout_seconds = keyboard_idle::load_timeout();
        let minimize_to_tray = keyboard_idle::load_minimize_to_tray();
        let persist_system_controls = system_controls::persistent_enabled();
        let autostart_error = keyboard_idle::set_login_autostart(idle_timeout_seconds > 0 || minimize_to_tray || persist_system_controls).err();
        let (update_sender, update_receiver) = mpsc::channel();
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
        Self {
            page: Page::Dashboard, battery_status: None, battery_custom: false, battery_start: 0, battery_stop: 0, battery_apply_status: String::new(), performance_status: None, brightness, hex_color: format_hex_color(color), color,
            system_control_status: system_controls::SystemControlState::default(), last_system_control_sync: Instant::now(),
            persist_system_controls,
            notice: autostart_error.map(|error| (false, format!("Could not configure login startup for keyboard inactivity: {error}"), Instant::now()))
                .or_else(|| (!background_ready && minimize_to_tray).then(|| (false, "Minimize to tray remains enabled, but the tray service is unavailable.".to_owned(), Instant::now()))),
            notice_dismissing: false, notice_animation: 0.0,
            fan_mode, fan_mode_confirmed, fan_curve, fan_curve_active,
            animation_mode, animation_mode_confirmed, rainbow_started: None,
            display_sync: None,
            idle_timeout_seconds, minimize_to_tray, tray_ready: background_ready,
            idle_controller: (!background_ready && idle_timeout_seconds > 0).then(|| keyboard_idle::KeyboardIdleController::new(idle_timeout_seconds, brightness)),
            last_brightness_sync: Instant::now(), last_fan_curve_sync: Instant::now(), about_info: about::AboutInfo::collect(), update_sender, update_receiver,
            update_checking: false, update_status: "Updates are checked automatically when AcerCtl starts.".to_owned(), latest_release: None,
            update_notice: None, update_notice_animation: 0.0, auto_update_pending: true,
            installation_id, installation_copied_at: None, telemetry_status, telemetry_registered, telemetry_in_flight: false,
            last_telemetry_attempt: None, telemetry_sender, telemetry_receiver,
            dashboard_samples: VecDeque::from([DashboardSample::read()]), last_dashboard_sample: Instant::now(), chart_mode: ChartMode::Temperature,
            gpu_vendor: GpuVendor::detect(),
            sidebar_collapsed: false, sidebar_width: 232.0,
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
        let update_notice_animation = if self.update_notice.is_some()
            && self.update_notice_animation < 1.0
        {
            iced::time::every(Duration::from_millis(16))
                .map(|_| Message::UpdateNoticeAnimationTick)
        } else {
            Subscription::none()
        };
        Subscription::batch([
            iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick),
            sidebar_animation,
            notice_animation,
            update_notice_animation,
            iced::window::close_requests().map(Message::CloseRequested),
        ])
    }
}

impl Drop for ControlCenter {
    fn drop(&mut self) {
        if !self.minimize_to_tray && self.idle_timeout_seconds == 0 && !self.persist_system_controls {
            instance::request_background_quit();
        }
    }
}
