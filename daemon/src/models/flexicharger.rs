use std::fs;

use crate::models::find_device_attribute;

pub type Status = (bool, u8, u8, Vec<u8>, Vec<u8>);

/// Full-charge window used by the firmware when custom limits are disabled.
pub const FULL_CHARGE_WINDOW: (u8, u8) = (95, 100);

pub fn read_status() -> Result<Status, String> {
    let path = find_device_attribute("flexicharger_status")?
        .ok_or_else(|| "ALG FlexiCharger interface is unavailable".to_string())?;
    let response =
        fs::read_to_string(&path).map_err(|e| format!("FlexiCharger read failed: {e}"))?;
    decode(&response)
}

/// Apply a charging window accepted by the firmware, then read it back.
pub fn write_limits(enabled: bool, start: u8, stop: u8) -> Result<(), String> {
    let path = find_device_attribute("flexicharger_limits")?
        .ok_or_else(|| "ALG FlexiCharger charging limits interface is unavailable".to_string())?;
    let (_, _, _, starts, stops) = read_status()?;
    validate_window(enabled, start, stop, &starts, &stops)?;
    fs::write(&path, format!("{} {start} {stop}", u8::from(enabled)))
        .map_err(|e| format!("FlexiCharger write failed: {e}"))?;
    let (current_enabled, current_start, current_stop, _, _) = read_status()?;
    if (current_enabled, current_start, current_stop) != (enabled, start, stop) {
        return Err("Firmware reported a different charging window".into());
    }
    Ok(())
}

fn validate_window(
    enabled: bool,
    start: u8,
    stop: u8,
    starts: &[u8],
    stops: &[u8],
) -> Result<(), String> {
    if !enabled {
        if (start, stop) != FULL_CHARGE_WINDOW {
            return Err("Full charge must use 95% and 100%".into());
        }
        return Ok(());
    }
    if start >= stop {
        return Err("Start percentage must be below the stop percentage".into());
    }
    if !starts.contains(&start) || !stops.contains(&stop) {
        return Err("The firmware does not offer this charging window".into());
    }
    Ok(())
}

fn decode(response: &str) -> Result<Status, String> {
    let raw = response.trim().as_bytes();
    if raw.len() != 512 || !raw.iter().all(u8::is_ascii_hexdigit) {
        return Err("Invalid FlexiCharger response".into());
    }
    let mut bytes = [0u8; 256];
    for (byte, pair) in bytes.iter_mut().zip(raw.chunks_exact(2)) {
        let pair = std::str::from_utf8(pair).map_err(|e| e.to_string())?;
        *byte = u8::from_str_radix(pair, 16).map_err(|e| e.to_string())?;
    }
    let options = |range: &[u8], max| {
        let mut values: Vec<_> = range
            .iter()
            .copied()
            .filter(|value| (1..=max).contains(value))
            .collect();
        values.sort_unstable();
        values.dedup();
        values
    };
    let starts = options(&bytes[16..32], 99);
    let stops = options(&bytes[32..48], 100);
    if bytes[0] > 1
        || bytes[1] >= bytes[2]
        || bytes[2] > 100
        || starts.is_empty()
        || stops.is_empty()
    {
        return Err("Firmware did not report usable charging limits".into());
    }
    Ok((bytes[0] == 1, bytes[1], bytes[2], starts, stops))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(data: &[u8]) -> String {
        data.iter().map(|value| format!("{value:02x}")).collect()
    }

    #[test]
    fn decodes_firmware_charge_window_and_options() {
        let mut bytes = [0u8; 256];
        bytes[..3].copy_from_slice(&[1, 70, 80]);
        bytes[16..22].copy_from_slice(&[40, 50, 60, 70, 80, 95]);
        bytes[32..37].copy_from_slice(&[60, 70, 80, 90, 100]);
        assert_eq!(
            decode(&hex(&bytes)),
            Ok((true, 70, 80, vec![40, 50, 60, 70, 80, 95], vec![60, 70, 80, 90, 100]))
        );
    }

    #[test]
    fn accepts_only_firmware_windows() {
        let starts = [40, 50, 60, 70, 80, 95];
        let stops = [60, 70, 80, 90, 100];
        assert!(validate_window(true, 70, 80, &starts, &stops).is_ok());
        assert!(validate_window(true, 80, 70, &starts, &stops).is_err());
        assert!(validate_window(true, 65, 80, &starts, &stops).is_err());
        assert!(validate_window(true, 70, 85, &starts, &stops).is_err());
        assert!(validate_window(false, 95, 100, &starts, &stops).is_ok());
        assert!(validate_window(false, 70, 80, &starts, &stops).is_err());
    }

    #[test]
    fn rejects_invalid_or_unusable_responses() {
        assert!(decode("014650").is_err());
        let mut bytes = [0u8; 256];
        bytes[..3].copy_from_slice(&[1, 80, 70]);
        bytes[16] = 40;
        bytes[32] = 90;
        assert!(decode(&hex(&bytes)).is_err());
    }
}
