use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

use crate::keyboard_effect;

const MAX_PROFILES: usize = 32;
const MAX_NAME_CHARS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Effect {
    Off,
    Breathing,
    Rainbow,
    Flash,
    Random,
    Thunder,
    PaletteSequence,
    DisplaySync,
}

impl Effect {
    pub(crate) fn from_mode(mode: keyboard_effect::Mode) -> Self {
        match mode {
            keyboard_effect::Mode::Off => Self::Off,
            keyboard_effect::Mode::Breathing => Self::Breathing,
            keyboard_effect::Mode::Rainbow => Self::Rainbow,
            keyboard_effect::Mode::Flash => Self::Flash,
            keyboard_effect::Mode::Random => Self::Random,
            keyboard_effect::Mode::Thunder => Self::Thunder,
            keyboard_effect::Mode::PaletteSequence => Self::PaletteSequence,
            keyboard_effect::Mode::DisplaySync => Self::DisplaySync,
        }
    }

    pub(crate) fn mode(self) -> keyboard_effect::Mode {
        match self {
            Self::Off => keyboard_effect::Mode::Off,
            Self::Breathing => keyboard_effect::Mode::Breathing,
            Self::Rainbow => keyboard_effect::Mode::Rainbow,
            Self::Flash => keyboard_effect::Mode::Flash,
            Self::Random => keyboard_effect::Mode::Random,
            Self::Thunder => keyboard_effect::Mode::Thunder,
            Self::PaletteSequence => keyboard_effect::Mode::PaletteSequence,
            Self::DisplaySync => keyboard_effect::Mode::DisplaySync,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LightingProfile {
    pub(crate) name: String,
    pub(crate) brightness: u8,
    pub(crate) color: [u8; 3],
    pub(crate) effect: Effect,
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

impl LightingProfile {
    pub(crate) fn normalize_name(name: &str) -> Result<String, String> {
        let name = name.trim();
        let count = name.chars().count();
        if count == 0 {
            return Err("Enter a name for this lighting profile".into());
        }
        if count > MAX_NAME_CHARS {
            return Err(format!(
                "Profile names are limited to {MAX_NAME_CHARS} characters"
            ));
        }
        if name.chars().any(char::is_control) {
            return Err("Profile names cannot contain control characters".into());
        }
        Ok(name.to_owned())
    }

    pub(crate) fn validate_all(profiles: &[Self]) -> Result<(), String> {
        if profiles.len() > MAX_PROFILES {
            return Err(format!(
                "A maximum of {MAX_PROFILES} lighting profiles is supported"
            ));
        }

        let mut names = HashSet::with_capacity(profiles.len());
        for profile in profiles {
            if Self::normalize_name(&profile.name)? != profile.name {
                return Err("Saved profile names must not have leading or trailing spaces".into());
            }
            if !names.insert(profile.name.to_lowercase()) {
                return Err(format!("Duplicate lighting profile name: {}", profile.name));
            }
            if !(-100..=100).contains(&profile.saturation_offset) {
                return Err(format!(
                    "Profile '{}' has an invalid saturation offset",
                    profile.name
                ));
            }
            if !(keyboard_effect::RAINBOW_SPEED_OFFSET_MIN
                ..=keyboard_effect::RAINBOW_SPEED_OFFSET_MAX)
                .contains(&profile.rainbow_speed_offset)
            {
                return Err(format!(
                    "Profile '{}' has an invalid Rainbow speed offset",
                    profile.name
                ));
            }
            if !(keyboard_effect::BREATHING_SPEED_OFFSET_MIN
                ..=keyboard_effect::BREATHING_SPEED_OFFSET_MAX)
                .contains(&profile.breathing_speed_offset)
            {
                return Err(format!(
                    "Profile '{}' has an invalid Breathing speed offset",
                    profile.name
                ));
            }
            if !(keyboard_effect::EFFECT_SPEED_OFFSET_MIN
                ..=keyboard_effect::EFFECT_SPEED_OFFSET_MAX)
                .contains(&profile.effect_speed_offset)
            {
                return Err(format!(
                    "Profile '{}' has an invalid effect speed offset",
                    profile.name
                ));
            }
            if !(keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MIN
                ..=keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MAX)
                .contains(&profile.thunder_peak_brightness)
            {
                return Err(format!(
                    "Profile '{}' has an invalid Thunder brightness",
                    profile.name
                ));
            }
            profile.palette.validate().map_err(|error| {
                format!(
                    "Profile '{}' has an invalid color sequence: {error}",
                    profile.name
                )
            })?;
        }
        Ok(())
    }
}

pub(crate) fn load_profiles() -> Result<Vec<LightingProfile>, String> {
    load_profiles_from(&profiles_path())
}

fn load_profiles_from(path: &Path) -> Result<Vec<LightingProfile>, String> {
    let contents = match std::fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("Could not read lighting profiles: {error}")),
    };
    let profiles: Vec<LightingProfile> = serde_json::from_str(&contents)
        .map_err(|error| format!("Could not parse lighting profiles: {error}"))?;
    LightingProfile::validate_all(&profiles)?;
    Ok(profiles)
}

fn profiles_path() -> std::path::PathBuf {
    crate::keyboard_idle::app_config_dir().join("keyboard-lighting-profiles.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_profile(name: &str) -> LightingProfile {
        LightingProfile {
            name: name.to_owned(),
            brightness: 128,
            color: [20, 40, 80],
            effect: Effect::Rainbow,
            saturation_offset: 0,
            rainbow_speed_offset: 25,
            breathing_speed_offset: 0,
            effect_speed_offset: 0,
            thunder_peak_brightness: 90,
            palette: keyboard_effect::PaletteSettings::default(),
        }
    }

    #[test]
    fn profile_round_trips_json_with_a_named_effect() {
        let profile = sample_profile("Evening");
        let encoded = serde_json::to_string(&profile).unwrap();
        assert!(encoded.contains("rainbow"));
        assert_eq!(
            serde_json::from_str::<LightingProfile>(&encoded).unwrap(),
            profile
        );
    }

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(
            LightingProfile::normalize_name("  Evening  ").unwrap(),
            "Evening"
        );
        assert!(LightingProfile::normalize_name(" ").is_err());
        assert!(LightingProfile::normalize_name(&"x".repeat(MAX_NAME_CHARS + 1)).is_err());
    }

    #[test]
    fn duplicate_names_ignore_case() {
        let profiles = [sample_profile("Evening"), sample_profile("evening")];
        assert!(LightingProfile::validate_all(&profiles).is_err());
    }
}
