use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{components, keyboard_effect, keyboard_profiles};

use super::app::theme::DEFAULT_FAN_CURVE;

const MAX_PRESETS: usize = 32;
const MAX_NAME_CHARS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum FanMode {
    Auto,
    Max,
    Custom,
}

impl From<components::FanMode> for FanMode {
    fn from(mode: components::FanMode) -> Self {
        match mode {
            components::FanMode::Auto => Self::Auto,
            components::FanMode::Max => Self::Max,
            // Persist AcerCtl as a curve so older preset files remain compatible.
            components::FanMode::AcerCtl => Self::Custom,
            components::FanMode::Custom => Self::Custom,
        }
    }
}

impl From<FanMode> for components::FanMode {
    fn from(mode: FanMode) -> Self {
        match mode {
            FanMode::Auto => Self::Auto,
            FanMode::Max => Self::Max,
            FanMode::Custom => Self::Custom,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FanSettings {
    pub(crate) mode: FanMode,
    pub(crate) curve: [u8; 8],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KeyboardSettings {
    pub(crate) brightness: u8,
    pub(crate) color: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) zone_colors: Option<[[u8; 3]; 3]>,
    pub(crate) effect: keyboard_profiles::Effect,
    pub(crate) saturation_offset: i16,
    pub(crate) rainbow_speed_offset: i16,
    #[serde(default)]
    pub(crate) breathing_speed_offset: i16,
    #[serde(default)]
    pub(crate) effect_speed_offset: i16,
    #[serde(default = "default_thunder_peak_brightness")]
    pub(crate) thunder_peak_brightness: u8,
    #[serde(default)]
    pub(crate) palette: keyboard_effect::PaletteSettings,
}

fn default_thunder_peak_brightness() -> u8 {
    90
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SystemSettings {
    pub(crate) camera: Option<bool>,
    pub(crate) touchpad: Option<bool>,
    pub(crate) airplane: Option<bool>,
    pub(crate) persist_at_login: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChargingSettings {
    pub(crate) enabled: bool,
    pub(crate) start: u8,
    pub(crate) stop: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PerformanceSettings {
    /// Store the firmware/kernel-reported label, not a device-specific ID.
    pub(crate) mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppSettings {
    pub(crate) appearance: super::app::theme::ThemePreference,
    pub(crate) color_theme: super::app::theme::ColorTheme,
    pub(crate) inactivity_timeout_seconds: u32,
    #[serde(default)]
    pub(crate) keep_off_after_timeout: bool,
    pub(crate) minimize_to_tray: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preset {
    pub(crate) name: String,
    pub(crate) fan: Option<FanSettings>,
    pub(crate) keyboard: Option<KeyboardSettings>,
    pub(crate) system: Option<SystemSettings>,
    pub(crate) charging: Option<ChargingSettings>,
    pub(crate) app: Option<AppSettings>,
    #[serde(default)]
    pub(crate) performance: Option<PerformanceSettings>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PresetSection {
    Cooling,
    Keyboard,
    System,
    Charging,
    App,
    Performance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PresetApplySelection {
    pub(crate) cooling: bool,
    pub(crate) keyboard: bool,
    pub(crate) system: bool,
    pub(crate) charging: bool,
    pub(crate) app: bool,
    pub(crate) performance: bool,
}

impl PresetApplySelection {
    pub(crate) const ALL: Self = Self {
        cooling: true,
        keyboard: true,
        system: true,
        charging: true,
        app: true,
        performance: true,
    };

    pub(crate) fn available_for(preset: &Preset) -> Self {
        Self {
            cooling: preset.fan.is_some(),
            keyboard: preset.keyboard.is_some(),
            system: preset.system.is_some(),
            charging: preset.charging.is_some(),
            app: preset.app.is_some(),
            performance: preset.performance.is_some(),
        }
    }

    pub(crate) fn set(&mut self, section: PresetSection, enabled: bool) {
        match section {
            PresetSection::Cooling => self.cooling = enabled,
            PresetSection::Keyboard => self.keyboard = enabled,
            PresetSection::System => self.system = enabled,
            PresetSection::Charging => self.charging = enabled,
            PresetSection::App => self.app = enabled,
            PresetSection::Performance => self.performance = enabled,
        }
    }

    pub(crate) fn any_enabled(self) -> bool {
        self.cooling
            || self.keyboard
            || self.system
            || self.charging
            || self.app
            || self.performance
    }

    pub(crate) fn filter(self, mut preset: Preset) -> Preset {
        if !self.cooling {
            preset.fan = None;
        }
        if !self.keyboard {
            preset.keyboard = None;
        }
        if !self.system {
            preset.system = None;
        }
        if !self.charging {
            preset.charging = None;
        }
        if !self.app {
            preset.app = None;
        }
        if !self.performance {
            preset.performance = None;
        }
        preset
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuiltInPreset {
    Everyday,
    Gaming,
    BatteryCare,
    CustomCooling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrayPresetSource {
    Saved,
    ReadyToUse,
}

impl TrayPresetSource {
    pub(crate) const ALL: [Self; 2] = [Self::Saved, Self::ReadyToUse];

    fn config_value(self) -> &'static str {
        match self {
            Self::Saved => "saved",
            Self::ReadyToUse => "ready-to-use",
        }
    }
}

impl std::fmt::Display for TrayPresetSource {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Saved => "Saved presets",
            Self::ReadyToUse => "Ready-to-use presets",
        })
    }
}

impl BuiltInPreset {
    pub(crate) const ALL: [Self; 4] = [
        Self::Everyday,
        Self::Gaming,
        Self::BatteryCare,
        Self::CustomCooling,
    ];

    pub(crate) const DEFAULT: Self = Self::Everyday;

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Everyday => "everyday",
            Self::Gaming => "gaming",
            Self::BatteryCare => "battery-care",
            Self::CustomCooling => "custom-cooling",
        }
    }

    pub(crate) fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "everyday" => Self::Everyday,
            "gaming" => Self::Gaming,
            "battery-care" => Self::BatteryCare,
            "custom-cooling" => Self::CustomCooling,
            _ => return None,
        })
    }

    pub(crate) fn description(self) -> &'static str {
        match self {
            Self::Everyday => "Firmware automatic fan · medium static white keyboard lighting",
            Self::Gaming => "Fan Max · bright cyan Rainbow keyboard effect",
            Self::BatteryCare => {
                "Firmware automatic fan · dim warm keyboard lighting · charge between 40% and 80%"
            }
            Self::CustomCooling => {
                "AcerCtl default custom curve for both fans (60°C/45% to 80°C/75%)"
            }
        }
    }

    pub(crate) fn preset(self) -> Preset {
        let (name, fan, keyboard, charging) = match self {
            Self::Everyday => (
                "Everyday",
                Some(FanMode::Auto),
                Some((128, [235, 240, 255], keyboard_profiles::Effect::Off)),
                None,
            ),
            Self::Gaming => (
                "Gaming",
                Some(FanMode::Max),
                Some((255, [0, 170, 255], keyboard_profiles::Effect::Rainbow)),
                None,
            ),
            Self::BatteryCare => (
                "Battery Care",
                Some(FanMode::Auto),
                Some((40, [255, 175, 80], keyboard_profiles::Effect::Off)),
                Some(ChargingSettings {
                    enabled: true,
                    start: 40,
                    stop: 80,
                }),
            ),
            Self::CustomCooling => ("Custom Cooling", Some(FanMode::Custom), None, None),
        };

        Preset {
            name: name.to_owned(),
            fan: fan.map(|mode| FanSettings {
                mode,
                curve: DEFAULT_FAN_CURVE,
            }),
            keyboard: keyboard.map(|(brightness, color, effect)| KeyboardSettings {
                brightness,
                color,
                zone_colors: None,
                effect,
                saturation_offset: 0,
                rainbow_speed_offset: 0,
                breathing_speed_offset: 0,
                effect_speed_offset: 0,
                thunder_peak_brightness: 90,
                palette: keyboard_effect::PaletteSettings::default(),
            }),
            system: None,
            charging,
            app: None,
            performance: None,
        }
    }

    pub(crate) fn preset_for_modes(self, modes: &[(u8, String)]) -> Preset {
        let mut preset = self.preset();
        let preferred_names: &[&str] = match self {
            Self::Everyday => &["Balanced", "Quiet"],
            Self::Gaming => &[
                "Performance",
                "Balanced performance",
                "Entertainment",
                "Max power",
            ],
            Self::BatteryCare => &["Power saving", "Low power", "Quiet"],
            Self::CustomCooling => &["Balanced", "Quiet"],
        };
        preset.performance = preferred_names.iter().find_map(|preferred| {
            modes
                .iter()
                .find(|(_, label)| label.trim().eq_ignore_ascii_case(preferred))
                .map(|(_, label)| PerformanceSettings {
                    mode: label.trim().to_owned(),
                })
        });
        preset
    }
}

impl std::fmt::Display for BuiltInPreset {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Everyday => "Everyday",
            Self::Gaming => "Gaming",
            Self::BatteryCare => "Battery Care",
            Self::CustomCooling => "Custom Cooling",
        })
    }
}

impl Preset {
    pub(crate) fn normalize_name(name: &str) -> Result<String, String> {
        let name = name.trim();
        let count = name.chars().count();
        if count == 0 {
            return Err("Enter a name for this preset".into());
        }
        if count > MAX_NAME_CHARS {
            return Err(format!(
                "Preset names are limited to {MAX_NAME_CHARS} characters"
            ));
        }
        if name.chars().any(char::is_control) {
            return Err("Preset names cannot contain control characters".into());
        }
        Ok(name.to_owned())
    }

    pub(crate) fn validate_all(presets: &[Self]) -> Result<(), String> {
        if presets.len() > MAX_PRESETS {
            return Err(format!("A maximum of {MAX_PRESETS} presets is supported"));
        }
        let mut names = HashSet::with_capacity(presets.len());
        for preset in presets {
            if Self::normalize_name(&preset.name)? != preset.name {
                return Err("Saved preset names must not have leading or trailing spaces".into());
            }
            if !names.insert(preset.name.to_lowercase()) {
                return Err(format!("Duplicate preset name: {}", preset.name));
            }
            if let Some(fan) = &preset.fan {
                validate_curve(&fan.curve).map_err(|error| {
                    format!("Preset '{}' has an invalid fan curve: {error}", preset.name)
                })?;
            }
            if let Some(keyboard) = &preset.keyboard {
                if !(-100..=100).contains(&keyboard.saturation_offset) {
                    return Err(format!(
                        "Preset '{}' has an invalid color saturation offset",
                        preset.name
                    ));
                }
                if !(keyboard_effect::RAINBOW_SPEED_OFFSET_MIN
                    ..=keyboard_effect::RAINBOW_SPEED_OFFSET_MAX)
                    .contains(&keyboard.rainbow_speed_offset)
                {
                    return Err(format!(
                        "Preset '{}' has an invalid Rainbow speed offset",
                        preset.name
                    ));
                }
                if !(keyboard_effect::BREATHING_SPEED_OFFSET_MIN
                    ..=keyboard_effect::BREATHING_SPEED_OFFSET_MAX)
                    .contains(&keyboard.breathing_speed_offset)
                {
                    return Err(format!(
                        "Preset '{}' has an invalid Breathing speed offset",
                        preset.name
                    ));
                }
                if !(keyboard_effect::EFFECT_SPEED_OFFSET_MIN
                    ..=keyboard_effect::EFFECT_SPEED_OFFSET_MAX)
                    .contains(&keyboard.effect_speed_offset)
                {
                    return Err(format!(
                        "Preset '{}' has an invalid effect speed offset",
                        preset.name
                    ));
                }
                if !(keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MIN
                    ..=keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MAX)
                    .contains(&keyboard.thunder_peak_brightness)
                {
                    return Err(format!(
                        "Preset '{}' has an invalid Thunder brightness",
                        preset.name
                    ));
                }
                keyboard.palette.validate().map_err(|error| {
                    format!(
                        "Preset '{}' has an invalid color sequence: {error}",
                        preset.name
                    )
                })?;
            }
            if let Some(charging) = &preset.charging {
                if charging.start > 100 || charging.stop > 100 {
                    return Err(format!(
                        "Preset '{}' has an invalid charging percentage",
                        preset.name
                    ));
                }
                if !charging.enabled && (charging.start, charging.stop) != (95, 100) {
                    return Err(format!(
                        "Preset '{}' must use 95% and 100% when custom charging limits are disabled",
                        preset.name
                    ));
                }
                if charging.enabled && charging.start >= charging.stop {
                    return Err(format!(
                        "Preset '{}' must start charging below its stop limit",
                        preset.name
                    ));
                }
            }
            if let Some(app) = &preset.app {
                let timeout = app.inactivity_timeout_seconds;
                if timeout != 0 && (!(5..=30).contains(&timeout) || timeout % 5 != 0) {
                    return Err(format!(
                        "Preset '{}' has an invalid inactivity timeout",
                        preset.name
                    ));
                }
            }
            if let Some(performance) = &preset.performance {
                let mode = performance.mode.trim();
                if mode.is_empty()
                    || mode.chars().count() > 80
                    || mode.chars().any(char::is_control)
                {
                    return Err(format!(
                        "Preset '{}' has an invalid performance mode name",
                        preset.name
                    ));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn sections(&self) -> Vec<&'static str> {
        let mut sections = Vec::new();
        if self.fan.is_some() {
            sections.push("Fan mode and curve");
        }
        if self.keyboard.is_some() {
            sections.push("Keyboard lighting");
        }
        if self.system.is_some() {
            sections.push("System controls");
        }
        if self.charging.is_some() {
            sections.push("Charging limits");
        }
        if self.app.is_some() {
            sections.push("Appearance and behavior");
        }
        if self.performance.is_some() {
            sections.push("Performance mode");
        }
        sections
    }

    fn from_legacy_lighting(profile: keyboard_profiles::LightingProfile) -> Self {
        Self {
            name: profile.name,
            fan: None,
            keyboard: Some(KeyboardSettings {
                brightness: profile.brightness,
                color: profile.color,
                zone_colors: None,
                effect: profile.effect,
                saturation_offset: profile.saturation_offset,
                rainbow_speed_offset: profile.rainbow_speed_offset,
                breathing_speed_offset: profile.breathing_speed_offset,
                effect_speed_offset: profile.effect_speed_offset,
                thunder_peak_brightness: profile.thunder_peak_brightness,
                palette: profile.palette,
            }),
            system: None,
            charging: None,
            app: None,
            performance: None,
        }
    }
}

fn validate_curve(curve: &[u8; 8]) -> Result<(), String> {
    for base in [0, 4] {
        let start_temperature = curve[base];
        let start_duty = curve[base + 1];
        let stop_temperature = curve[base + 2];
        let stop_duty = curve[base + 3];
        if !(30..=79).contains(&start_temperature)
            || !(20..=100).contains(&start_duty)
            || !(start_temperature.saturating_add(1)..=99).contains(&stop_temperature)
            || !(20..=100).contains(&stop_duty)
        {
            return Err("each fan needs valid temperature and duty points".into());
        }
    }
    Ok(())
}

pub(crate) fn load_presets() -> Result<Vec<Preset>, String> {
    let path = presets_path();
    match std::fs::read_to_string(&path) {
        Ok(contents) => {
            let presets: Vec<Preset> = serde_json::from_str(&contents)
                .map_err(|error| format!("Could not parse presets: {error}"))?;
            Preset::validate_all(&presets)?;
            Ok(presets)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            migrate_legacy_profiles(&path)
        }
        Err(error) => Err(format!("Could not read presets: {error}")),
    }
}

fn migrate_legacy_profiles(path: &Path) -> Result<Vec<Preset>, String> {
    let legacy = keyboard_profiles::load_profiles()
        .map_err(|error| format!("Could not load existing lighting profiles: {error}"))?;
    if legacy.is_empty() {
        return Ok(Vec::new());
    }
    let presets = legacy
        .into_iter()
        .map(Preset::from_legacy_lighting)
        .collect::<Vec<_>>();
    Preset::validate_all(&presets)?;
    save_presets_to(path, &presets)?;
    Ok(presets)
}

pub(crate) fn save_presets(presets: &[Preset]) -> Result<(), String> {
    save_presets_to(&presets_path(), presets)
}

fn save_presets_to(path: &Path, presets: &[Preset]) -> Result<(), String> {
    Preset::validate_all(presets)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create the preset directory: {error}"))?;
    }
    let contents = serde_json::to_vec_pretty(presets)
        .map_err(|error| format!("Could not encode presets: {error}"))?;
    let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temporary, contents)
        .map_err(|error| format!("Could not write presets: {error}"))?;
    std::fs::rename(temporary, path).map_err(|error| format!("Could not save presets: {error}"))
}

fn presets_path() -> std::path::PathBuf {
    crate::keyboard_idle::app_config_dir().join("presets.json")
}

pub(crate) fn load_tray_preset_source() -> TrayPresetSource {
    match std::fs::read_to_string(tray_preset_source_path()) {
        Ok(value) => match value.trim() {
            "ready-to-use" => TrayPresetSource::ReadyToUse,
            "saved" => TrayPresetSource::Saved,
            _ => {
                log::warn!("Unknown tray preset list preference; using saved presets");
                TrayPresetSource::Saved
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => TrayPresetSource::Saved,
        Err(error) => {
            log::warn!("Could not read tray preset list preference: {error}");
            TrayPresetSource::Saved
        }
    }
}

pub(crate) fn save_tray_preset_source(source: TrayPresetSource) -> Result<(), String> {
    let path = tray_preset_source_path();
    let parent = path
        .parent()
        .ok_or_else(|| "Could not locate the AcerCtl settings directory".to_owned())?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("Could not create the AcerCtl settings directory: {error}"))?;
    let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temporary, source.config_value())
        .map_err(|error| format!("Could not save the tray preset list: {error}"))?;
    std::fs::rename(temporary, path)
        .map_err(|error| format!("Could not save the tray preset list: {error}"))
}

fn tray_preset_source_path() -> std::path::PathBuf {
    crate::keyboard_idle::app_config_dir().join("tray-preset-source")
}
