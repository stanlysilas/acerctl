use std::fs;

use crate::models::find_device_attribute;

/// Read the current performance mode.
///
/// The driver prefers a firmware read-only getter and falls back to the last
/// mode applied through AcerCtl when that getter is unavailable. It reports
/// `unknown` only when neither source is known.
pub fn read_status() -> Result<Option<u8>, String> {
    let path = find_device_attribute("performance_mode")?
        .ok_or_else(|| "Performance mode read-only interface is unavailable on this device".to_string())?;
    let response =
        fs::read_to_string(&path).map_err(|e| format!("Performance mode read failed: {e}"))?;
    decode(&response)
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
