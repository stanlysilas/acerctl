use std::fs;
use std::path::PathBuf;

/// Read the current performance mode.
///
/// The driver prefers the ALG firmware's own read-only getter and falls back
/// to the last mode applied through AcerCtl's perf-profile ioctl when that
/// getter is unavailable. It reports `unknown` only when neither source is
/// known.
pub fn read_status() -> Result<Option<u8>, String> {
    let devices = fs::read_dir("/sys/bus/platform/devices").map_err(|e| e.to_string())?;
    let mut paths = Vec::<PathBuf>::new();
    for entry in devices {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_name().to_string_lossy().starts_with("CLV0001:") {
            let path = entry.path().join("performance_mode");
            if path.exists() {
                paths.push(path);
            }
        }
    }
    if paths.len() != 1 {
        return Err("ALG performance mode read-only interface is unavailable".into());
    }
    let response =
        fs::read_to_string(&paths[0]).map_err(|e| format!("Performance mode read failed: {e}"))?;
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
    if mode > 3 {
        return Err("Firmware reported an unsupported performance mode".into());
    }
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
        assert!(decode("4\n").is_err());
        assert!(decode("not-a-mode\n").is_err());
    }
}
