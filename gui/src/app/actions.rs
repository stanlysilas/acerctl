use std::time::{Duration, Instant};

use iced::{Color, Task};

use crate::{
    about, components, display_sync::DisplaySync, instance, keyboard_idle, libacercontrol,
    telemetry,
};

use super::color::{format_hex_color, parse_hex_color, to_u8};
use super::state::DashboardSample;
use super::theme::DEFAULT_FAN_CURVE;
use super::{ControlCenter, Message, Page};

fn rainbow_rgb(hue: f32) -> (u8, u8, u8) {
    let position = hue.rem_euclid(1.0) * 6.0;
    let sector = position.floor() as u8;
    let fraction = position - f32::from(sector);
    let rising = (fraction * 255.0) as u8;
    let falling = ((1.0 - fraction) * 255.0) as u8;
    match sector % 6 {
        0 => (255, rising, 0),
        1 => (falling, 255, 0),
        2 => (0, 255, rising),
        3 => (0, falling, 255),
        4 => (rising, 0, 255),
        _ => (255, 0, falling),
    }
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

    fn apply_timeout(&mut self, seconds: u32) {
        if seconds == self.idle_timeout_seconds {
            return;
        }
        let previous = self.idle_timeout_seconds;
        let result = keyboard_idle::save_timeout(seconds).and_then(|()| {
            keyboard_idle::set_login_autostart(
                seconds > 0 || self.minimize_to_tray || self.persist_system_controls,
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
                                ));
                            self.notice(false, format!("Inactivity dimming is active only while this window stays open because the tray service could not start: {error}"));
                        }
                    }
                } else if seconds == 0 && !self.minimize_to_tray {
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

    fn apply_minimize_to_tray(&mut self, enabled: bool) {
        if enabled == self.minimize_to_tray {
            return;
        }
        let previous = self.minimize_to_tray;
        let result = keyboard_idle::save_minimize_to_tray(enabled).and_then(|()| {
            keyboard_idle::set_login_autostart(
                enabled || self.idle_timeout_seconds > 0 || self.persist_system_controls,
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
                } else if self.idle_timeout_seconds == 0 {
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
                    previous || self.idle_timeout_seconds > 0 || self.persist_system_controls,
                );
                self.notice(false, format!("Could not save tray setting: {error}"));
            }
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleSidebar => self.sidebar_collapsed = !self.sidebar_collapsed,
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
            Message::UpdateNoticeAnimationTick => {
                let difference = 1.0 - self.update_notice_animation;
                self.update_notice_animation = if difference.abs() < 0.025 {
                    1.0
                } else {
                    self.update_notice_animation + difference * 0.24
                };
            }
            Message::DismissNotice => {
                self.notice_dismissing = true;
            }
            Message::Navigate(page) => {
                self.page = page;
                if page == Page::Maintainers && self.maintainers.is_none() && !self.maintainers_loading {
                    self.maintainers_loading = true;
                    return iced::Task::perform(crate::maintainers::load(), Message::MaintainersLoaded);
                }
                if page == Page::Battery {
                    self.refresh_battery();
                }
                if page == Page::Performance {
                    self.performance_status = Some(
                        libacercontrol::dbus::AcerControlDBus::new()
                            .and_then(|bus| bus.performance_mode()),
                    );
                }
            }
            Message::MaintainersLoaded(result) => {
                self.maintainers_loading = false;
                self.maintainers = Some(result);
            }
            Message::SetFanMode(mode) => {
                if mode == components::FanMode::Custom {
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
                            components::FanMode::Custom => unreachable!(),
                        });
                    match result {
                        Ok(()) => {
                            self.fan_mode = mode;
                            self.fan_mode_confirmed = true;
                            self.fan_curve_active = false;
                            self.notice(
                                true,
                                format!(
                                    "{} fan applied",
                                    if mode == components::FanMode::Auto {
                                        "Auto"
                                    } else {
                                        "Maximum"
                                    }
                                ),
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
                let result = libacercontrol::dbus::AcerControlDBus::new()
                    .and_then(|bus| bus.set_fan_curve(self.fan_curve));
                match result {
                    Ok(()) => {
                        self.fan_curve_active = true;
                        self.fan_mode = components::FanMode::Custom;
                        self.fan_mode_confirmed = true;
                        self.notice(true, "Custom fan curve is active; duty is adjusted from CPU and GPU temperatures every 2 seconds");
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
                if self.display_sync.is_none() {
                    match DisplaySync::start() {
                        Ok(sync) => self.display_sync = Some(sync),
                        Err(error) => self.notice(false, format!("Display sync failed: {error:#}")),
                    }
                }
            }
            Message::SetAnimation(mode) => {
                let was_syncing = self
                    .display_sync
                    .take()
                    .is_some_and(|sync| sync.color().is_some());
                if was_syncing && mode == components::AnimationMode::Off {
                    return Task::none();
                }
                let result =
                    libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| match mode {
                        components::AnimationMode::Off => bus.stop_animation().and_then(|_| {
                            bus.set_keyboard_color(
                                to_u8(self.color.r),
                                to_u8(self.color.g),
                                to_u8(self.color.b),
                            )
                        }),
                        components::AnimationMode::Breathing => bus.start_breathing(),
                        components::AnimationMode::Rainbow => bus.stop_animation(),
                    });
                match result {
                    Ok(()) => {
                        self.rainbow_started =
                            (mode == components::AnimationMode::Rainbow).then(Instant::now);
                        self.animation_mode = mode;
                        self.animation_mode_confirmed = true;
                        self.notice(true, "Keyboard animation applied");
                    }
                    Err(error) => self.notice(false, format!("Keyboard animation failed: {error}")),
                }
            }
            Message::BrightnessChanged(value) => {
                self.brightness = value;
                if self
                    .display_sync
                    .as_ref()
                    .is_some_and(|sync| sync.color().is_some())
                {
                    let result = libacercontrol::dbus::AcerControlDBus::new()
                        .and_then(|bus| bus.set_keyboard_brightness(value));
                    match result {
                        Ok(()) => {
                            if let Some(controller) = &self.idle_controller {
                                controller.set_brightness(value);
                            }
                            self.reapply_display_color();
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
                self.apply_keyboard_settings();
            }
            Message::GreenChanged(value) => {
                self.color.g = value as f32 / 255.0;
                self.hex_color = format_hex_color(self.color);
                self.apply_keyboard_settings();
            }
            Message::BlueChanged(value) => {
                self.color.b = value as f32 / 255.0;
                self.hex_color = format_hex_color(self.color);
                self.apply_keyboard_settings();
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
                        self.apply_keyboard_settings();
                    }
                }
            }
            Message::TimeoutChanged(value) => self.apply_timeout(value.seconds()),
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
            Message::RefreshPerformance => {
                self.performance_status = Some(
                    libacercontrol::dbus::AcerControlDBus::new()
                        .and_then(|bus| bus.performance_mode()),
                );
            }
            Message::RefreshSystemControls => {
                self.system_control_status = crate::system_controls::SystemControlState::default();
                self.last_system_control_sync = Instant::now();
            }
            Message::ToggleSystemControl(id) => {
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
                        match crate::system_controls::save_persistent_state(&self.system_control_status) {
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
                match crate::system_controls::set_persistent(enabled, &self.system_control_status)
                    .and_then(|()| {
                        keyboard_idle::set_login_autostart(
                            enabled || self.minimize_to_tray || self.idle_timeout_seconds > 0,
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
                        );
                        let _ = keyboard_idle::set_login_autostart(
                            previous || self.minimize_to_tray || self.idle_timeout_seconds > 0,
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
            Message::CheckUpdates => self.start_update_check(),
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
                        if comparison == Some(std::cmp::Ordering::Less) {
                            self.update_notice = Some(release.clone());
                            self.update_notice_animation = 0.0;
                        }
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
                self.apply_keyboard_settings();
            }
            Message::Tick => {
                if let Some(sync) = &mut self.display_sync {
                    let starting = sync.color().is_none();
                    match sync.update_keyboard() {
                        Ok(()) if starting && sync.color().is_some() => {
                            self.rainbow_started = None;
                            self.animation_mode = components::AnimationMode::Off;
                            self.animation_mode_confirmed = true;
                        }
                        Ok(()) => {}
                        Err(error) => {
                            self.display_sync = None;
                            self.notice(false, format!("Display sync stopped: {error}"));
                        }
                    }
                }
                if self.auto_update_pending {
                    self.auto_update_pending = false;
                    self.start_update_check();
                }
                if let Some(started) = self.rainbow_started {
                    let hue = (started.elapsed().as_secs_f32() / 18.0).fract();
                    let (red, green, blue) = rainbow_rgb(hue);
                    if let Ok(bus) = libacercontrol::dbus::AcerControlDBus::new() {
                        if let Err(error) = bus.set_keyboard_color_transient(red, green, blue) {
                            self.rainbow_started = None;
                            self.animation_mode = components::AnimationMode::Off;
                            self.notice(false, format!("Rainbow animation stopped after a keyboard update failed: {error}"));
                        }
                    }
                }
                if self
                    .installation_copied_at
                    .is_some_and(|at| at.elapsed() >= Duration::from_secs(2))
                {
                    self.installation_copied_at = None;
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
                                self.fan_mode = components::FanMode::Custom;
                                self.fan_mode_confirmed = true;
                            }
                            self.fan_curve_active = active;
                        }
                    }
                    self.last_fan_curve_sync = Instant::now();
                }
                if self.last_brightness_sync.elapsed() >= Duration::from_millis(500) {
                    if let Ok(bus) = libacercontrol::dbus::AcerControlDBus::new() {
                        if let Ok(value) = bus.current_keyboard_brightness() {
                            if value != self.brightness
                                && !self
                                    .idle_controller
                                    .as_ref()
                                    .is_some_and(|c| c.is_transitioning() || c.is_dimmed())
                            {
                                if bus.set_keyboard_brightness(value).is_ok() {
                                    self.brightness = value;
                                    self.reapply_display_color();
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
                if instance::take_activation_request() {
                    return iced::window::oldest().then(|id| match id {
                        Some(id) => iced::window::set_mode(id, iced::window::Mode::Windowed)
                            .then(move |_: ()| iced::window::minimize(id, false))
                            .then(move |_: ()| iced::window::gain_focus(id)),
                        None => Task::none(),
                    });
                }
                if instance::take_window_quit_request() {
                    self.display_sync = None;
                    return iced::window::oldest().then(|id| match id {
                        Some(id) => iced::window::close(id),
                        None => Task::none(),
                    });
                }
            }
            Message::CloseRequested(id) => {
                self.display_sync = None;
                if self.minimize_to_tray && self.tray_ready {
                    log::info!(
                        "Window closed; background tray and inactivity service remain active."
                    );
                }
                return iced::window::close(id);
            }
        }
        Task::none()
    }

    fn refresh_battery(&mut self) {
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

    fn reapply_display_color(&mut self) {
        if let Some(sync) = &mut self.display_sync
            && let Err(error) = sync.reapply_color()
        {
            self.display_sync = None;
            self.notice(false, format!("Display sync stopped: {error}"));
        }
    }

    fn apply_keyboard_settings(&mut self) {
        self.display_sync = None;
        self.rainbow_started = None;
        self.animation_mode = components::AnimationMode::Off;
        self.animation_mode_confirmed = true;
        let (r, g, b) = (
            to_u8(self.color.r),
            to_u8(self.color.g),
            to_u8(self.color.b),
        );
        let result = libacercontrol::dbus::AcerControlDBus::new().and_then(|bus| {
            bus.set_keyboard_brightness(self.brightness)?;
            bus.set_keyboard_color(r, g, b)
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
