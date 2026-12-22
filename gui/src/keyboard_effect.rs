use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::display_sync::DisplaySync;
use crate::libacercontrol::dbus::AcerControlDBus;

pub type Rgb = (u8, u8, u8);

const RAINBOW_INTERVAL: Duration = Duration::from_millis(250);
const BREATHING_INTERVAL: Duration = Duration::from_millis(100);
const RAINBOW_PERIOD: f32 = 18.0;
const BREATHING_PERIOD: f32 = 1.6;
const FLASH_INTERVAL: Duration = Duration::from_millis(100);
const FLASH_PERIOD: Duration = Duration::from_millis(1_200);
const RANDOM_INTERVAL: Duration = Duration::from_millis(1_000);
const MIN_EFFECT_WRITE_INTERVAL: Duration = Duration::from_millis(200);
pub(crate) const RAINBOW_SPEED_OFFSET_MIN: i16 = -50;
pub(crate) const RAINBOW_SPEED_OFFSET_MAX: i16 = 100;
pub(crate) const BREATHING_SPEED_OFFSET_MIN: i16 = RAINBOW_SPEED_OFFSET_MIN;
pub(crate) const BREATHING_SPEED_OFFSET_MAX: i16 = RAINBOW_SPEED_OFFSET_MAX;
pub(crate) const EFFECT_SPEED_OFFSET_MIN: i16 = -50;
pub(crate) const EFFECT_SPEED_OFFSET_MAX: i16 = 100;
pub(crate) const THUNDER_PEAK_BRIGHTNESS_MIN: u8 = 30;
pub(crate) const THUNDER_PEAK_BRIGHTNESS_MAX: u8 = 100;
pub(crate) const PALETTE_MAX_POINTS: usize = 7;
pub(crate) const PALETTE_DURATION_MIN_SECONDS: u8 = 1;
pub(crate) const PALETTE_DURATION_MAX_SECONDS: u8 = 30;

pub(crate) fn rainbow_period(speed_offset: i16) -> f32 {
    let speed_multiplier =
        1.0 + speed_offset.clamp(RAINBOW_SPEED_OFFSET_MIN, RAINBOW_SPEED_OFFSET_MAX) as f32 / 100.0;
    RAINBOW_PERIOD / speed_multiplier
}

pub(crate) fn breathing_period(speed_offset: i16) -> f32 {
    let speed_multiplier = 1.0
        + speed_offset.clamp(BREATHING_SPEED_OFFSET_MIN, BREATHING_SPEED_OFFSET_MAX) as f32 / 100.0;
    BREATHING_PERIOD / speed_multiplier
}

fn effect_speed_multiplier(speed_offset: i16) -> f32 {
    1.0 + speed_offset.clamp(EFFECT_SPEED_OFFSET_MIN, EFFECT_SPEED_OFFSET_MAX) as f32 / 100.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PalettePattern {
    Fade,
    Breathing,
    Flash,
}

impl PalettePattern {
    pub(crate) const ALL: [Self; 3] = [Self::Fade, Self::Breathing, Self::Flash];
}

impl std::fmt::Display for PalettePattern {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Fade => "Fade",
            Self::Breathing => "Breathing",
            Self::Flash => "Flash",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PalettePoint {
    pub color: Rgb,
    pub duration_seconds: u8,
}

impl Default for PalettePoint {
    fn default() -> Self {
        Self {
            color: (245, 245, 245),
            duration_seconds: 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteSettings {
    pub pattern: PalettePattern,
    pub count: u8,
    pub points: [PalettePoint; PALETTE_MAX_POINTS],
}

impl Default for PaletteSettings {
    fn default() -> Self {
        Self {
            pattern: PalettePattern::Fade,
            count: 1,
            points: [PalettePoint::default(); PALETTE_MAX_POINTS],
        }
    }
}

impl PaletteSettings {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !(1..=PALETTE_MAX_POINTS as u8).contains(&self.count) {
            return Err(format!("Choose between 1 and {PALETTE_MAX_POINTS} colors"));
        }
        for (index, point) in self.points.iter().take(self.count as usize).enumerate() {
            if !(PALETTE_DURATION_MIN_SECONDS..=PALETTE_DURATION_MAX_SECONDS)
                .contains(&point.duration_seconds)
            {
                return Err(format!(
                    "Color {} duration must be between {} and {} seconds",
                    index + 1,
                    PALETTE_DURATION_MIN_SECONDS,
                    PALETTE_DURATION_MAX_SECONDS
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    Breathing,
    Rainbow,
    Flash,
    Random,
    Thunder,
    PaletteSequence,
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
            "flash" => Self::Flash,
            "random" => Self::Random,
            "thunder" => Self::Thunder,
            "palette-sequence" => Self::PaletteSequence,
            "display-sync" => Self::DisplaySync,
            _ => Self::Off,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Breathing => "breathing",
            Self::Rainbow => "rainbow",
            Self::Flash => "flash",
            Self::Random => "random",
            Self::Thunder => "thunder",
            Self::PaletteSequence => "palette-sequence",
            Self::DisplaySync => "display-sync",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    pub saturation_offset: i16,
    pub rainbow_speed_offset: i16,
    pub breathing_speed_offset: i16,
    pub effect_speed_offset: i16,
    pub thunder_peak_brightness: u8,
    pub palette: PaletteSettings,
    pub manual_color: Rgb,
    pub manual_zone_colors: [Rgb; 3],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            saturation_offset: 0,
            rainbow_speed_offset: 0,
            breathing_speed_offset: 0,
            effect_speed_offset: 0,
            thunder_peak_brightness: 90,
            palette: PaletteSettings::default(),
            manual_color: (245, 245, 245),
            manual_zone_colors: [(245, 245, 245); 3],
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
    let manual_zone_colors = lines
        .next()
        .and_then(parse_zone_colors)
        .unwrap_or([manual_color; 3]);
    let breathing_speed_offset = lines
        .next()
        .and_then(|value| value.trim().parse::<i16>().ok())
        .unwrap_or(0)
        .clamp(BREATHING_SPEED_OFFSET_MIN, BREATHING_SPEED_OFFSET_MAX);
    let effect_speed_offset = lines
        .next()
        .and_then(|value| value.trim().parse::<i16>().ok())
        .unwrap_or(0)
        .clamp(EFFECT_SPEED_OFFSET_MIN, EFFECT_SPEED_OFFSET_MAX);
    let thunder_peak_brightness = lines
        .next()
        .and_then(|value| value.trim().parse::<u8>().ok())
        .unwrap_or(90)
        .clamp(THUNDER_PEAK_BRIGHTNESS_MIN, THUNDER_PEAK_BRIGHTNESS_MAX);
    let palette = lines
        .next()
        .and_then(|value| serde_json::from_str::<PaletteSettings>(value).ok())
        .filter(|palette| palette.validate().is_ok())
        .unwrap_or_default();
    Settings {
        mode,
        saturation_offset,
        rainbow_speed_offset,
        breathing_speed_offset,
        effect_speed_offset,
        thunder_peak_brightness,
        palette,
        manual_color,
        manual_zone_colors,
    }
}

pub fn save_settings(settings: Settings) -> Result<(), String> {
    let path = settings_path();
    let rainbow_speed_offset = settings
        .rainbow_speed_offset
        .clamp(RAINBOW_SPEED_OFFSET_MIN, RAINBOW_SPEED_OFFSET_MAX);
    let breathing_speed_offset = settings
        .breathing_speed_offset
        .clamp(BREATHING_SPEED_OFFSET_MIN, BREATHING_SPEED_OFFSET_MAX);
    settings.palette.validate()?;
    let contents = format!(
        "{}\n{}\n{},{},{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
        settings.mode.as_str(),
        settings.saturation_offset.clamp(-100, 100),
        settings.manual_color.0,
        settings.manual_color.1,
        settings.manual_color.2,
        rainbow_speed_offset,
        settings
            .manual_zone_colors
            .map(|(red, green, blue)| format!("{red},{green},{blue}"))
            .join(";"),
        breathing_speed_offset,
        settings
            .effect_speed_offset
            .clamp(EFFECT_SPEED_OFFSET_MIN, EFFECT_SPEED_OFFSET_MAX),
        settings
            .thunder_peak_brightness
            .clamp(THUNDER_PEAK_BRIGHTNESS_MIN, THUNDER_PEAK_BRIGHTNESS_MAX),
        serde_json::to_string(&settings.palette).map_err(|error| error.to_string())?,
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

fn parse_zone_colors(value: &str) -> Option<[Rgb; 3]> {
    let mut zones = value.split(';').map(parse_rgb);
    let colors = [zones.next()??, zones.next()??, zones.next()??];
    zones.next().is_none().then_some(colors)
}

fn restore_manual_color(bus: &AcerControlDBus, settings: Settings) -> Result<(), String> {
    if bus.hardware_capabilities()?.keyboard_rgb_zones == 3 {
        bus.set_keyboard_zone_colors(&settings.manual_zone_colors)
    } else {
        bus.set_keyboard_color(
            settings.manual_color.0,
            settings.manual_color.1,
            settings.manual_color.2,
        )
    }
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
    effect_started: Option<Instant>,
    last_effect_write: Instant,
    last_written_color: Option<Rgb>,
    thunder_strike_started: Option<Instant>,
    thunder_fade_duration: Duration,
    thunder_peak: u8,
    thunder_next_strike: Option<Instant>,
    random_state: u64,
    last_status: Status,
}

impl BackgroundController {
    pub fn new() -> Self {
        Self {
            current: None,
            display_sync: None,
            effect_started: None,
            last_effect_write: Instant::now(),
            last_written_color: None,
            thunder_strike_started: None,
            thunder_fade_duration: Duration::from_millis(1_800),
            thunder_peak: 80,
            thunder_next_strike: None,
            random_state: random_seed(),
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
            let manual_color_changed_during_color_effect = previous.is_some_and(|old| {
                old.mode == settings.mode
                    && matches!(settings.mode, Mode::Breathing | Mode::Flash | Mode::Thunder)
                    && old.manual_color != settings.manual_color
            });
            let palette_changed_during_sequence = previous.is_some_and(|old| {
                old.mode == Mode::PaletteSequence
                    && settings.mode == Mode::PaletteSequence
                    && old.palette != settings.palette
            });
            let manual_zone_colors_changed_while_off = previous.is_some_and(|old| {
                old.mode == Mode::Off
                    && settings.mode == Mode::Off
                    && old.manual_zone_colors != settings.manual_zone_colors
            });
            if mode_changed
                || manual_color_changed_while_off
                || manual_color_changed_during_color_effect
                || palette_changed_during_sequence
                || manual_zone_colors_changed_while_off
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
                if self.last_effect_write.elapsed() >= RAINBOW_INTERVAL {
                    self.write_rainbow()?;
                }
            }
            Mode::Breathing => {
                if self.last_effect_write.elapsed() >= BREATHING_INTERVAL {
                    self.write_breathing()?;
                }
            }
            Mode::Flash => {
                if self.last_effect_write.elapsed()
                    >= scaled_interval(FLASH_INTERVAL, settings.effect_speed_offset)
                {
                    self.write_flash()?;
                }
            }
            Mode::Random => {
                let interval = scaled_interval(RANDOM_INTERVAL, settings.effect_speed_offset);
                if self.last_effect_write.elapsed() >= interval {
                    self.write_random()?;
                }
            }
            Mode::Thunder => self.write_thunder()?,
            Mode::PaletteSequence => self.write_palette_sequence()?,
            Mode::Off => {}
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
            Some(Mode::Breathing) => self.write_breathing(),
            Some(Mode::Flash) => self.write_flash(),
            Some(Mode::Random) => self.write_random(),
            Some(Mode::Thunder) => self.write_thunder(),
            Some(Mode::PaletteSequence) => self.write_palette_sequence(),
            _ => Ok(()),
        }
    }

    pub fn fail(&mut self, mut settings: Settings, error: String) {
        self.display_sync = None;
        self.effect_started = None;
        self.thunder_strike_started = None;
        self.thunder_next_strike = None;
        if let Ok(bus) = AcerControlDBus::new() {
            if let Err(stop_error) = bus
                .stop_animation()
                .and_then(|()| restore_manual_color(&bus, settings))
            {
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
            self.effect_started = None;
            match AcerControlDBus::new().and_then(|bus| {
                bus.stop_animation()?;
                restore_manual_color(&bus, settings)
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
        self.effect_started = None;
        self.thunder_strike_started = None;
        self.thunder_next_strike = None;
        self.last_written_color = None;
        self.set_status(Status::default());

        let result = if previous.is_none() && settings.mode == Mode::Off {
            Ok(())
        } else {
            AcerControlDBus::new().and_then(|bus| match settings.mode {
                Mode::Off => {
                    bus.stop_animation()?;
                    restore_manual_color(&bus, settings)
                }
                Mode::Breathing
                | Mode::Rainbow
                | Mode::Flash
                | Mode::Random
                | Mode::Thunder
                | Mode::PaletteSequence
                | Mode::DisplaySync => bus.stop_animation(),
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
                self.effect_started = Some(Instant::now());
                self.write_rainbow()?;
            }
            Mode::Breathing => {
                self.effect_started = Some(Instant::now());
                self.write_breathing()?;
            }
            Mode::Flash => {
                self.effect_started = Some(Instant::now());
                self.write_flash()?;
            }
            Mode::Random => {
                self.effect_started = Some(Instant::now());
                self.write_random()?;
            }
            Mode::Thunder => {
                let now = Instant::now();
                self.effect_started = Some(now);
                self.thunder_strike_started = None;
                self.thunder_next_strike = Some(now + self.random_thunder_interval(settings));
                self.write_thunder()?;
            }
            Mode::PaletteSequence => {
                settings.palette.validate()?;
                self.effect_started = Some(Instant::now());
                self.write_palette_sequence()?;
            }
            Mode::Off => {}
        }
        Ok(())
    }

    fn write_rainbow(&mut self) -> Result<(), String> {
        let Some(started) = self.effect_started else {
            return Ok(());
        };
        let speed_offset = self
            .current
            .map_or(0, |settings| settings.rainbow_speed_offset);
        let hue = (started.elapsed().as_secs_f32() / rainbow_period(speed_offset)).fract();
        let (red, green, blue) = rainbow_rgb(hue);
        self.write_transient_color((red, green, blue))
    }

    fn write_breathing(&mut self) -> Result<(), String> {
        let Some(started) = self.effect_started else {
            return Ok(());
        };
        let speed_offset = self
            .current
            .map_or(0, |settings| settings.breathing_speed_offset);
        let phase = std::f32::consts::TAU * started.elapsed().as_secs_f32()
            / breathing_period(speed_offset);
        let intensity = 0.05 + (1.0 - phase.cos()) * 0.475;
        let color = self
            .current
            .map_or((245, 245, 245), |settings| settings.manual_color);
        self.write_transient_color(scale_rgb(color, intensity))
    }

    fn write_flash(&mut self) -> Result<(), String> {
        let Some(started) = self.effect_started else {
            return Ok(());
        };
        let color = self
            .current
            .map_or((245, 245, 245), |settings| settings.manual_color);
        let current_period = scaled_interval(
            FLASH_PERIOD,
            self.current.map_or(0, |s| s.effect_speed_offset),
        );
        let visible = started.elapsed().as_millis() % current_period.as_millis()
            < current_period.as_millis() * 2 / 3;
        self.write_transient_color(if visible { color } else { (0, 0, 0) })
    }

    fn write_random(&mut self) -> Result<(), String> {
        let color = (
            next_random_byte(&mut self.random_state),
            next_random_byte(&mut self.random_state),
            next_random_byte(&mut self.random_state),
        );
        self.write_transient_color(color)
    }

    fn write_thunder(&mut self) -> Result<(), String> {
        let Some(settings) = self.current else {
            return Ok(());
        };
        let now = Instant::now();
        if self.thunder_next_strike.is_none_or(|next| now >= next) {
            self.thunder_strike_started = Some(now);
            self.thunder_peak = random_range(
                &mut self.random_state,
                30,
                settings
                    .thunder_peak_brightness
                    .clamp(THUNDER_PEAK_BRIGHTNESS_MIN, THUNDER_PEAK_BRIGHTNESS_MAX)
                    as u32,
            ) as u8;
            self.thunder_fade_duration =
                Duration::from_millis(random_range(&mut self.random_state, 1_200, 2_800) as u64);
            self.thunder_next_strike = Some(now + self.random_thunder_interval(settings));
        }

        let intensity = self.thunder_strike_started.map_or(0.0, |started| {
            let elapsed = now.saturating_duration_since(started);
            let quick_flash = Duration::from_millis(140);
            if elapsed <= quick_flash {
                f32::from(self.thunder_peak) / 100.0
            } else if elapsed < self.thunder_fade_duration {
                let fade_elapsed = elapsed - quick_flash;
                let fade_duration = self.thunder_fade_duration.saturating_sub(quick_flash);
                let progress = fade_elapsed.as_secs_f32() / fade_duration.as_secs_f32();
                let eased_fade = (1.0 - progress.clamp(0.0, 1.0)).powf(2.2);
                (f32::from(self.thunder_peak) / 100.0) * eased_fade
            } else {
                self.thunder_strike_started = None;
                0.0
            }
        });
        self.write_transient_color(scale_rgb(settings.manual_color, intensity))
    }

    fn random_thunder_interval(&mut self, settings: Settings) -> Duration {
        let base_ms = random_range(&mut self.random_state, 3_000, 9_000);
        Duration::from_millis(
            (base_ms as f32 / effect_speed_multiplier(settings.effect_speed_offset)) as u64,
        )
    }

    fn write_palette_sequence(&mut self) -> Result<(), String> {
        let Some(settings) = self.current else {
            return Ok(());
        };
        settings.palette.validate()?;
        let Some(started) = self.effect_started else {
            return Ok(());
        };
        let elapsed = started.elapsed();
        let count = settings.palette.count as usize;
        let points = &settings.palette.points[..count];
        let (color, intensity) = match settings.palette.pattern {
            PalettePattern::Fade => (palette_fade_color(points, elapsed), 1.0),
            PalettePattern::Breathing => {
                let (index, progress) = palette_step(points, elapsed);
                let intensity = 0.05 + (1.0 - (std::f32::consts::TAU * progress).cos()) * 0.475;
                (points[index].color, intensity)
            }
            PalettePattern::Flash => {
                let (index, progress) = palette_step(points, elapsed);
                (points[index].color, if progress < 0.67 { 1.0 } else { 0.0 })
            }
        };
        self.write_transient_color(scale_rgb(color, intensity))
    }

    fn write_transient_color(&mut self, color: Rgb) -> Result<(), String> {
        if self.last_effect_write.elapsed() < MIN_EFFECT_WRITE_INTERVAL
            || self.last_written_color == Some(color)
        {
            return Ok(());
        }
        // Count failed requests too, so a broken backend cannot be retried at
        // the 50 ms background-poll rate.
        self.last_effect_write = Instant::now();
        AcerControlDBus::new()?.set_keyboard_color_transient(color.0, color.1, color.2)?;
        self.last_written_color = Some(color);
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

fn scale_rgb((red, green, blue): Rgb, intensity: f32) -> Rgb {
    let scale = |channel: u8| (f32::from(channel) * intensity.clamp(0.0, 1.0)).round() as u8;
    (scale(red), scale(green), scale(blue))
}

fn scaled_interval(base: Duration, speed_offset: i16) -> Duration {
    Duration::from_secs_f32((base.as_secs_f32() / effect_speed_multiplier(speed_offset)).max(0.2))
}

fn random_range(state: &mut u64, min: u32, max: u32) -> u32 {
    let width = max.saturating_sub(min).saturating_add(1).max(1);
    next_random_u64(state);
    min + (*state % u64::from(width)) as u32
}

fn next_random_u64(state: &mut u64) {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
}

fn palette_step(points: &[PalettePoint], elapsed: Duration) -> (usize, f32) {
    let total_seconds: f64 = points
        .iter()
        .map(|point| f64::from(point.duration_seconds))
        .sum();
    if points.len() <= 1 || total_seconds <= 0.0 {
        return (0, 0.0);
    }

    let mut local = elapsed.as_secs_f64() % total_seconds;
    for (index, point) in points.iter().enumerate() {
        let duration = f64::from(point.duration_seconds);
        if local < duration {
            return (index, (local / duration) as f32);
        }
        local -= duration;
    }
    (0, 0.0)
}

fn palette_fade_color(points: &[PalettePoint], elapsed: Duration) -> Rgb {
    let (index, progress) = palette_step(points, elapsed);
    let current = points[index].color;
    if points.len() <= 1 {
        return current;
    }
    let next = points[(index + 1) % points.len()].color;
    let interpolate = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * progress)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    (
        interpolate(current.0, next.0),
        interpolate(current.1, next.1),
        interpolate(current.2, next.2),
    )
}

fn random_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |duration| duration.as_nanos() as u64)
        .max(1)
}

fn next_random_byte(state: &mut u64) -> u8 {
    next_random_u64(state);
    48 + (*state % 208) as u8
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
