//! Kernel hwmon fallbacks for sensor readings the firmware interface may not
//! expose on every model or BIOS revision.

use std::fs;
use std::path::Path;

const CPU_SENSORS: &[&str] = &["coretemp", "k10temp", "zenpower", "cpu_thermal"];
const GPU_SENSORS: &[&str] = &[
    "amdgpu",
    "radeon",
    "nouveau",
    "i915",
    "xe",
    "nvidia",
];

fn read_temperature(sensors: &[&str]) -> Result<i32, String> {
    let entries = fs::read_dir("/sys/class/hwmon")
        .map_err(|error| format!("Could not read /sys/class/hwmon: {error}"))?;

    for entry in entries.flatten() {
        let directory = entry.path();
        let name = fs::read_to_string(directory.join("name"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        if !sensors.contains(&name.as_str()) {
            continue;
        }
        if let Some(value) = read_first_temp(&directory) {
            return Ok(value);
        }
    }

    Err(format!(
        "No hwmon temperature sensor found for {}",
        sensors.join("/")
    ))
}

fn read_first_temp(directory: &Path) -> Option<i32> {
    let mut inputs: Vec<_> = fs::read_dir(directory)
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("temp")
        })
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .ends_with("_input")
        })
        .collect();
    inputs.sort_by_key(|entry| {
        entry
            .file_name()
            .to_string_lossy()
            .trim_start_matches("temp")
            .trim_end_matches("_input")
            .parse::<u32>()
            .unwrap_or(u32::MAX)
    });

    for entry in inputs {
        let raw = fs::read_to_string(entry.path()).ok()?;
        if let Ok(millidegrees) = raw.trim().parse::<i64>() {
            if millidegrees > 0 {
                return Some((millidegrees / 1000) as i32);
            }
        }
    }
    None
}

pub fn cpu_temperature() -> Result<i32, String> {
    read_temperature(CPU_SENSORS)
}

pub fn gpu_temperature() -> Result<i32, String> {
    read_temperature(GPU_SENSORS)
}
