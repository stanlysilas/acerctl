use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::display_sync::DisplaySync;
use crate::libacercontrol::dbus::AcerControlDBus;

pub type Rgb = (u8, u8, u8);

const RAINBOW_INTERVAL: Duration = Duration::from_millis(250);
const RAINBOW_PERIOD: f32 = 18.0;
pub(crate) const RAINBOW_SPEED_OFFSET_MIN: i16 = -50;
pub(crate) const RAINBOW_SPEED_OFFSET_MAX: i16 = 100;

pub(crate) fn rainbow_period(speed_offset: i16) -> f32 {
    let speed_multiplier =
        1.0 + speed_offset.clamp(RAINBOW_SPEED_OFFSET_MIN, RAINBOW_SPEED_OFFSET_MAX) as f32 / 100.0;
    RAINBOW_PERIOD / speed_multiplier
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    Breathing,
    Rainbow,
    DisplaySync,
}

impl Mode {
    pub fn is_active(self) -> bool {
        self != Self::Off
    }

    fn parse(value: &str) -> Self {
        match value.trim() {
            "breathing" => Self::Breathing,
            "rainbow" => Self::Rainbow,
            "display-sync" => Self::DisplaySync,
            _ => Self::Off,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Breathing => "breathing",
            Self::Rainbow => "rainbow",
            Self::DisplaySync => "display-sync",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    pub saturation_offset: i16,
    pub rainbow_speed_offset: i16,
    pub manual_color: Rgb,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            saturation_offset: 0,
            rainbow_speed_offset: 0,
            manual_color: (245, 245, 245),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub color: Option<Rgb>,
    pub error: Option<String>,
}

pub fn load_settings() -> Settings {
    let Ok(contents) = std::fs::read_to_string(settings_path()) else {
        return Settings::default();
    };
    let mut lines = contents.lines();
    let mode = lines.next().map(Mode::parse).unwrap_or(Mode::Off);
    let saturation_offset = lines
        .next()
        .and_then(|value| value.trim().parse::<i16>().ok())
        .unwrap_or(0)
        .clamp(-100, 100);
    let manual_color = lines.next().and_then(parse_rgb).unwrap_or((245, 245, 245));
    let rainbow_speed_offset = lines
        .next()
        .and_then(|value| value.trim().parse::<i16>().ok())
        .unwrap_or(0)
        .clamp(RAINBOW_SPEED_OFFSET_MIN, RAINBOW_SPEED_OFFSET_MAX);
    Settings {
        mode,
        saturation_offset,
        rainbow_speed_offset,
        manual_color,
    }
}

pub fn save_settings(settings: Settings) -> Result<(), String> {
    let path = settings_path();
    let rainbow_speed_offset = settings
        .rainbow_speed_offset
        .clamp(RAINBOW_SPEED_OFFSET_MIN, RAINBOW_SPEED_OFFSET_MAX);
    let contents = format!(
        "{}\n{}\n{},{},{}\n{}\n",
        settings.mode.as_str(),
        settings.saturation_offset.clamp(-100, 100),
        settings.manual_color.0,
        settings.manual_color.1,
        settings.manual_color.2,
        rainbow_speed_offset,
    );
    atomic_write(&path, &contents)
}

pub fn load_status() -> Status {
    let Ok(contents) = std::fs::read_to_string(status_path()) else {
        return Status::default();
    };
    let mut lines = contents.lines();
    let color = lines.next().and_then(parse_rgb);
    let error = lines
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    Status { color, error }
}

pub fn save_status(status: &Status) -> Result<(), String> {
    let path = status_path();
    let color = status
        .color
        .map(|(red, green, blue)| format!("{red},{green},{blue}"))
        .unwrap_or_default();
    let error = status
        .error
        .as_deref()
        .unwrap_or_default()
        .replace(['\n', '\r'], " ");
    atomic_write(&path, &format!("{color}\n{error}\n"))
}

fn parse_rgb(value: &str) -> Option<Rgb> {
    let mut channels = value.split(',').map(str::trim).map(str::parse::<u8>);
    Some((
        channels.next()?.ok()?,
        channels.next()?.ok()?,
        channels.next()?.ok()?,
    ))
    .filter(|_| channels.next().is_none())
}

fn atomic_write(path: &PathBuf, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

fn settings_path() -> PathBuf {
    crate::keyboard_idle::app_config_dir().join("keyboard-effect")
}

fn status_path() -> PathBuf {
    crate::keyboard_idle::app_config_dir().join("keyboard-effect-status")
}

pub struct BackgroundController {
    current: Option<Settings>,
    display_sync: Option<DisplaySync>,
    rainbow_started: Option<Instant>,
    last_rainbow_write: Instant,
    last_status: Status,
}

impl BackgroundController {
    pub fn new() -> Self {
        Self {
            current: None,
            display_sync: None,
            rainbow_started: None,
            last_rainbow_write: Instant::now(),
            last_status: load_status(),
        }
    }

    pub fn tick(&mut self, settings: Settings) -> Result<(), String> {
        if self.current != Some(settings) {
            let previous = self.current;
            let mode_changed = previous.is_none_or(|old| old.mode != settings.mode);
            let manual_color_changed_while_off = previous.is_some_and(|old| {
                old.mode == Mode::Off
                    && settings.mode == Mode::Off
                    && old.manual_color != settings.manual_color
            });
            let manual_color_changed_while_breathing = previous.is_some_and(|old| {
                old.mode == Mode::Breathing
                    && settings.mode == Mode::Breathing
                    && old.manual_color != settings.manual_color
            });
            if mode_changed
                || manual_color_changed_while_off
                || manual_color_changed_while_breathing
            {
                self.transition(settings, previous)?;
            } else {
                self.current = Some(settings);
            }
        }

        match settings.mode {
            Mode::DisplaySync => {
                let color = {
                    let sync = self
                        .display_sync
                        .as_mut()
                        .ok_or_else(|| "Display sync capture is not running".to_owned())?;
                    sync.update_keyboard(settings.saturation_offset)?;
                    sync.color()
                };
                self.publish_color(color);
            }
            Mode::Rainbow => {
                if self.last_rainbow_write.elapsed() >= RAINBOW_INTERVAL {
                    self.write_rainbow()?;
                }
            }
            Mode::Off | Mode::Breathing => {}
        }
        Ok(())
    }

    pub fn reapply_color(&mut self) -> Result<(), String> {
        match self.current.map(|settings| settings.mode) {
            Some(Mode::DisplaySync) => self
                .display_sync
                .as_mut()
                .map_or(Ok(()), DisplaySync::reapply_color),
            Some(Mode::Rainbow) => self.write_rainbow(),
            _ => Ok(()),
        }
    }

    pub fn fail(&mut self, mut settings: Settings, error: String) {
        self.display_sync = None;
        self.rainbow_started = None;
        if let Ok(bus) = AcerControlDBus::new() {
            if let Err(stop_error) = bus.stop_animation().and_then(|()| {
                bus.set_keyboard_color(
                    settings.manual_color.0,
                    settings.manual_color.1,
                    settings.manual_color.2,
                )
            }) {
                log::warn!(
                    "Could not restore the manual keyboard color after an effect failed: {stop_error}"
                );
            }
        }
        settings.mode = Mode::Off;
        self.current = Some(settings);
        self.set_status(Status {
            color: None,
            error: Some(error),
        });
        if let Err(save_error) = save_settings(settings) {
            log::warn!("Could not save the stopped keyboard effect: {save_error}");
        }
    }

    pub fn shutdown(&mut self) {
        let was_active = self
            .current
            .map(|current| current.mode.is_active())
            .unwrap_or_else(|| load_settings().mode.is_active());
        let mut settings = load_settings();
        if was_active {
            self.display_sync = None;
            self.rainbow_started = None;
            match AcerControlDBus::new().and_then(|bus| {
                bus.stop_animation()?;
                bus.set_keyboard_color(
                    settings.manual_color.0,
                    settings.manual_color.1,
                    settings.manual_color.2,
                )
            }) {
                Ok(()) => {}
                Err(error) => {
                    log::warn!("Could not restore the manual keyboard color on tray exit: {error}")
                }
            }
            settings.mode = Mode::Off;
            if let Err(error) = save_settings(settings) {
                log::warn!("Could not save the stopped keyboard effect on tray exit: {error}");
            }
            self.current = Some(settings);
        }
        self.set_status(Status::default());
        if let Err(error) = crate::keyboard_idle::set_login_autostart(
            crate::keyboard_idle::load_timeout() > 0
                || crate::keyboard_idle::load_minimize_to_tray()
                || crate::system_controls::persistent_enabled()
                || crate::notifications::load_preferences().any_enabled(),
        ) {
            log::warn!("Could not update login startup after the tray service exited: {error}");
        }
    }

    fn transition(&mut self, settings: Settings, previous: Option<Settings>) -> Result<(), String> {
        self.display_sync = None;
        self.rainbow_started = None;
        self.set_status(Status::default());

        let result = if previous.is_none() && settings.mode == Mode::Off {
            Ok(())
        } else {
            AcerControlDBus::new().and_then(|bus| match settings.mode {
                Mode::Off => {
                    bus.stop_animation()?;
                    bus.set_keyboard_color(
                        settings.manual_color.0,
                        settings.manual_color.1,
                        settings.manual_color.2,
                    )
                }
                Mode::Breathing => {
                    bus.stop_animation()?;
                    bus.set_keyboard_color(
                        settings.manual_color.0,
                        settings.manual_color.1,
                        settings.manual_color.2,
                    )?;
                    bus.start_breathing()
                }
                Mode::Rainbow => bus.stop_animation(),
                Mode::DisplaySync => bus.stop_animation(),
            })
        };
        if let Err(error) = result {
            self.current = Some(Settings {
                mode: Mode::Off,
                ..settings
            });
            return Err(error);
        }

        self.current = Some(settings);
        match settings.mode {
            Mode::DisplaySync => {
                self.display_sync =
                    Some(DisplaySync::start().map_err(|error| format!("{error:#}"))?);
            }
            Mode::Rainbow => {
                self.rainbow_started = Some(Instant::now());
                self.write_rainbow()?;
            }
            Mode::Off | Mode::Breathing => {}
        }
        Ok(())
    }

    fn write_rainbow(&mut self) -> Result<(), String> {
        let Some(started) = self.rainbow_started else {
            return Ok(());
        };
        let speed_offset = self
            .current
            .map_or(0, |settings| settings.rainbow_speed_offset);
        let hue = (started.elapsed().as_secs_f32() / rainbow_period(speed_offset)).fract();
        let (red, green, blue) = rainbow_rgb(hue);
        AcerControlDBus::new()?.set_keyboard_color_transient(red, green, blue)?;
        self.last_rainbow_write = Instant::now();
        Ok(())
    }

    fn publish_color(&mut self, color: Option<Rgb>) {
        if self.last_status.color != color || self.last_status.error.is_some() {
            self.set_status(Status { color, error: None });
        }
    }

    fn set_status(&mut self, status: Status) {
        if self.last_status != status {
            if let Err(error) = save_status(&status) {
                log::warn!("Could not save keyboard effect status: {error}");
            }
            self.last_status = status;
        }
    }
}

fn rainbow_rgb(hue: f32) -> Rgb {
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
