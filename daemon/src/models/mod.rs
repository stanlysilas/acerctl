pub mod alg_family;
pub mod flexicharger;
pub mod performance;
pub mod acer_wmi;
pub mod platform_profile;

use std::path::PathBuf;

/// Locate an attribute created by the Acer driver for the ACPI device
/// `CLV0001`.
///
/// Kernels before 7.3 attach the attribute to the ACPI device, while newer
/// kernels expose the same device on the platform bus. Checking both keeps the
/// daemon independent of the kernel version and distribution.
pub(crate) fn find_device_attribute(name: &str) -> Result<Option<PathBuf>, String> {
    find_device_attribute_in(&["/sys/bus/acpi/devices", "/sys/bus/platform/devices"], name)
}

fn find_device_attribute_in(dirs: &[&str], name: &str) -> Result<Option<PathBuf>, String> {
    let mut found = None;
    for dir in dirs {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("Could not inspect {dir}: {error}")),
        };
        for entry in entries.flatten() {
            if !entry
                .file_name()
                .to_string_lossy()
                .starts_with("CLV0001:")
            {
                continue;
            }
            let path = entry.path().join(name);
            if !path.exists() {
                continue;
            }
            if found.is_some() {
                return Err(format!("Multiple {name} interfaces were found"));
            }
            found = Some(path);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_tree() -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "acerctl-models-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(root.join("acpi/CLV0001:00")).unwrap();
        std::fs::create_dir_all(root.join("platform/CLV0001:00")).unwrap();
        root
    }

    #[test]
    fn finds_attribute_on_either_bus() {
        let root = temp_tree();
        let acpi = root.join("acpi");
        let platform = root.join("platform");
        let dirs = [acpi.to_str().unwrap(), platform.to_str().unwrap()];

        std::fs::write(acpi.join("CLV0001:00/flexicharger_status"), "00").unwrap();
        assert_eq!(
            find_device_attribute_in(&dirs, "flexicharger_status").unwrap(),
            Some(acpi.join("CLV0001:00/flexicharger_status"))
        );

        std::fs::remove_file(acpi.join("CLV0001:00/flexicharger_status")).unwrap();
        std::fs::write(platform.join("CLV0001:00/performance_mode"), "0\n").unwrap();
        assert_eq!(
            find_device_attribute_in(&dirs, "performance_mode").unwrap(),
            Some(platform.join("CLV0001:00/performance_mode"))
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn missing_attribute_is_reported_as_none() {
        let root = temp_tree();
        let dirs = [
            root.join("acpi").to_str().unwrap().to_string(),
            root.join("platform").to_str().unwrap().to_string(),
        ];
        let dirs: Vec<&str> = dirs.iter().map(String::as_str).collect();
        assert_eq!(
            find_device_attribute_in(&dirs, "flexicharger_status").unwrap(),
            None
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
