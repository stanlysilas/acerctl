use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::backend::PerformanceModeStatus;

const PLATFORM_PROFILE_ROOT: &str = "/sys/class/platform-profile";
const ACPI_POWER_SUPPLY_ROOT: &str = "/sys/class/power_supply";

static PROFILE_LOCK: Mutex<()> = Mutex::new(());

const MODES: [(&str, &str, u8); 7] = [
    ("low-power", "Low power", 0),
    ("cool", "Cool", 1),
    ("quiet", "Quiet", 2),
    ("balanced", "Balanced", 3),
    ("balanced-performance", "Balanced performance", 4),
    ("performance", "Performance", 5),
    ("max-power", "Max power", 6),
];

fn acer_profile_path() -> Result<PathBuf, String> {
    let entries = fs::read_dir(PLATFORM_PROFILE_ROOT)
        .map_err(|error| format!("Could not find Acer platform-profile handler: {error}"))?;
    let mut candidates = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = match fs::read_to_string(path.join("name")) {
            Ok(name) => name,
            Err(_) => continue,
        };
        if name.trim().to_ascii_lowercase().contains("acer")
            && path.join("profile").is_file()
            && path.join("choices").is_file()
        {
            candidates.push(path);
        }
    }
    match candidates.as_slice() {
        [path] => Ok(path.clone()),
        [] => Err("No Acer platform-profile handler is available".into()),
        _ => Err("More than one Acer platform-profile handler is available".into()),
    }
}

fn mode_for_name(name: &str) -> Option<(u8, &'static str)> {
    MODES
        .iter()
        .find(|(profile, _, _)| *profile == name)
        .map(|(_, label, id)| (*id, *label))
}

fn name_for_mode(id: u8) -> Option<&'static str> {
    MODES
        .iter()
        .find(|(_, _, mode_id)| *mode_id == id)
        .map(|(profile, _, _)| *profile)
}

pub fn requires_external_power(id: u8) -> bool {
    name_for_mode(id).is_some_and(|profile| {
        matches!(
            profile,
            "balanced-performance" | "performance" | "max-power"
        )
    })
}

fn choices(path: &Path) -> Result<Vec<PerformanceModeStatus>, String> {
    let raw = fs::read_to_string(path.join("choices"))
        .map_err(|error| format!("Could not read Acer platform-profile choices: {error}"))?;
    let mut options = Vec::new();
    for choice in raw.split_whitespace() {
        if let Some((id, label)) = mode_for_name(choice)
            && !options
                .iter()
                .any(|option: &PerformanceModeStatus| option.id == id)
        {
            options.push(PerformanceModeStatus {
                id,
                name: Some(label.to_owned()),
            });
        }
    }
    if options.is_empty() {
        return Err("Acer platform-profile handler exposes no recognized profiles".into());
    }
    Ok(options)
}

fn read_mode(path: &Path) -> Result<Option<PerformanceModeStatus>, String> {
    let value = fs::read_to_string(path.join("profile"))
        .map_err(|error| format!("Could not read Acer platform profile: {error}"))?;
    let profile = value.trim();
    let Some((id, label)) = mode_for_name(profile) else {
        return Ok(None);
    };
    Ok(Some(PerformanceModeStatus {
        id,
        name: Some(label.to_owned()),
    }))
}

pub fn options() -> Result<Vec<PerformanceModeStatus>, String> {
    choices(&acer_profile_path()?)
}

pub fn read_status() -> Result<Option<PerformanceModeStatus>, String> {
    let path = acer_profile_path()?;
    let current = read_mode(&path)?;
    if current.as_ref().is_some_and(|mode| {
        choices(&path).is_ok_and(|options| options.iter().any(|option| option.id == mode.id))
    }) {
        Ok(current)
    } else {
        Ok(None)
    }
}

pub fn can_set_mode() -> bool {
    let Ok(path) = acer_profile_path() else {
        return false;
    };
    let Ok(metadata) = fs::metadata(path.join("profile")) else {
        return false;
    };
    metadata.permissions().mode() & 0o222 != 0
        && choices(&path).is_ok()
        && read_status().is_ok_and(|mode| mode.is_some())
}

fn external_power_connected() -> bool {
    let Ok(entries) = fs::read_dir(ACPI_POWER_SUPPLY_ROOT) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        let kind = fs::read_to_string(path.join("type")).unwrap_or_default();
        let is_external = matches!(kind.trim(), "Mains" | "USB" | "USB_C");
        is_external
            && fs::read_to_string(path.join("online")).is_ok_and(|online| online.trim() == "1")
    })
}

pub fn set_mode(id: u8) -> Result<(), String> {
    let _guard = PROFILE_LOCK
        .lock()
        .map_err(|_| "Acer platform-profile lock failed".to_owned())?;
    let path = acer_profile_path()?;
    let choices = choices(&path)?;
    let mode = choices
        .iter()
        .find(|option| option.id == id)
        .ok_or_else(|| "Requested Acer platform profile is not available".to_owned())?;
    let profile = name_for_mode(id)
        .ok_or_else(|| "Requested Acer platform profile is not recognized".to_owned())?;
    let current = read_mode(&path)?;
    if current
        .as_ref()
        .is_some_and(|current| current.id == mode.id)
    {
        return Ok(());
    }
    if requires_external_power(id) && !external_power_connected() {
        return Err("Connect the AC adapter before selecting this performance profile".into());
    }
    let profile_path = path.join("profile");
    let metadata = fs::metadata(&profile_path)
        .map_err(|error| format!("Could not inspect Acer platform-profile control: {error}"))?;
    if metadata.permissions().mode() & 0o222 == 0 {
        return Err("Acer platform-profile control is read-only".into());
    }
    fs::write(&profile_path, profile)
        .map_err(|error| format!("Could not apply Acer platform profile: {error}"))?;
    let confirmed = read_mode(&path)?
        .ok_or_else(|| "Acer firmware did not report the selected profile".to_owned())?;
    if confirmed.id != id {
        return Err(format!(
            "Acer reported {} after {} was requested",
            confirmed
                .name
                .unwrap_or_else(|| format!("profile {}", confirmed.id)),
            mode.name.as_deref().unwrap_or("the selected profile")
        ));
    }
    Ok(())
}
