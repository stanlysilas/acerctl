use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use crate::models::find_device_attribute;

/// Read the current performance mode.
///
/// Read the profile exposed by the kernel driver. The direct firmware mapping
/// is allow-listed to AL15G-52/-53 on the supported BIOS; other ALG models may
/// report a cached profile. It reports `unknown` only when neither is known.
pub fn read_status() -> Result<Option<u8>, String> {
    let path = find_device_attribute("performance_mode")?.ok_or_else(|| {
        "Performance mode status interface is unavailable on this device".to_string()
    })?;
    let response =
        fs::read_to_string(&path).map_err(|e| format!("Performance mode read failed: {e}"))?;
    decode(&response)
}

/// Return true only when the driver exposed its writable interface and the
/// current firmware profile is one of the four contributed IDs. The kernel
/// only exposes that write path on AL15G-52/-53 with the allow-listed BIOS.
pub fn can_set_mode() -> bool {
    let Ok(Some(path)) = performance_mode_path() else {
        return false;
    };
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if metadata.permissions().mode() & 0o222 == 0 {
        return false;
    }

    matches!(read_status(), Ok(Some(0..=3)))
}

/// Apply one of the verified ALG profiles through the driver's sysfs setter.
/// The driver serializes concurrent writes and checks firmware readback; this
/// userspace readback also ensures D-Bus reports success only after the new
/// profile is visible.
pub fn set_mode(mode: u8) -> Result<(), String> {
    if mode > 3 {
        return Err("Unsupported performance profile ID".into());
    }
    let path = performance_mode_path()?
        .ok_or_else(|| "Writable performance mode interface is unavailable".to_string())?;
    let metadata = fs::metadata(&path)
        .map_err(|error| format!("Could not inspect performance mode interface: {error}"))?;
    if metadata.permissions().mode() & 0o222 == 0 {
        return Err("Performance mode interface is read-only on this device".into());
    }

    let current = read_status()?
        .filter(|current| *current <= 3)
        .ok_or_else(|| "Firmware did not report a supported performance profile".to_string())?;
    if current == mode {
        return Ok(());
    }

    fs::write(&path, format!("{mode}\n"))
        .map_err(|error| format!("Performance mode change failed: {error}"))?;
    let confirmed = read_status()?
        .ok_or_else(|| "Firmware did not report the updated performance profile".to_string())?;
    if confirmed != mode {
        return Err(format!(
            "Firmware reported profile {confirmed} after requesting profile {mode}"
        ));
    }
    Ok(())
}

/// Refuse a higher-power mode when a readable CPU sensor is at the thermal
/// cutoff used by the existing custom-fan safety path. If the sensor is
/// unavailable, the laptop firmware remains responsible for protection.
pub fn check_thermal_headroom(cpu_temperature: Result<i32, String>) -> Result<(), String> {
    if let Ok(temperature) = cpu_temperature
        && temperature >= 90
    {
        return Err(format!(
            "CPU is {temperature}°C; high-performance profile changes are blocked at 90°C"
        ));
    }
    Ok(())
}

fn performance_mode_path() -> Result<Option<PathBuf>, String> {
    find_device_attribute("performance_mode")
}

fn decode(response: &str) -> Result<Option<u8>, String> {
    let response = response.trim();
    if response == "unknown" {
        return Ok(None);
    }
    let mode = response
        .parse::<u8>()
        .map_err(|_| "Invalid performance mode response".to_string())?;
    Ok(Some(mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_reported_modes() {
        assert_eq!(decode("2\n"), Ok(Some(2)));
        assert_eq!(decode("0\n"), Ok(Some(0)));
    }

    #[test]
    fn decodes_unknown_and_rejects_invalid_values() {
        assert_eq!(decode("unknown\n"), Ok(None));
        assert!(decode("").is_err());
        assert!(decode("not-a-mode\n").is_err());
    }

    #[test]
    fn accepts_ids_without_assuming_a_shared_model_range() {
        assert_eq!(decode("4\n"), Ok(Some(4)));
        assert_eq!(decode("255\n"), Ok(Some(255)));
        assert!(decode("256\n").is_err());
    }
}
