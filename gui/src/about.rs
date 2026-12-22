use serde::Deserialize;
use std::os::unix::fs::PermissionsExt;

use crate::libacercontrol::{dbus::AcerControlDBus, driver, telemetry};

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/stanlysilas/acerctl/releases/latest";
const RELEASE_BY_TAG_URL: &str = "https://api.github.com/repos/stanlysilas/acerctl/releases/tags";
pub const REPOSITORY_URL: &str = "https://github.com/stanlysilas/acerctl";
pub const RELEASES_PAGE_URL: &str = "https://github.com/stanlysilas/acerctl/releases";
const DIAGNOSTIC_REPORT_FORMAT: u8 = 2;
const PLATFORM_PROFILE_ROOT: &str = "/sys/class/platform-profile";
const HWMON_ROOT: &str = "/sys/class/hwmon";
const POWER_SUPPLY_ROOT: &str = "/sys/class/power_supply";
const WMI_DEVICES_ROOT: &str = "/sys/bus/wmi/devices";
const ACER_BATTERY_HEALTH_MODE: &str = "/sys/bus/wmi/drivers/acer-wmi-battery/health_mode";

#[derive(Clone)]
pub struct AboutInfo {
    pub rows: Vec<(String, String)>,
}

impl AboutInfo {
    pub fn diagnostic_report(&self) -> String {
        let mut report = format!(
            "AcerCtl support report\nReport format: {DIAGNOSTIC_REPORT_FORMAT}\nPrivacy: Device serials, universally unique identifiers, account names, and personal paths are omitted. This report stays local unless you choose to share it.\n\n"
        );
        for (label, value) in &self.rows {
            report.push_str(&one_line(label));
            report.push_str(": ");
            report.push_str(&one_line(value));
            report.push('\n');
        }
        report
    }

    pub fn diagnostic_report_json(&self) -> String {
        let rows = self
            .rows
            .iter()
            .map(|(label, value)| {
                serde_json::json!({
                    "label": one_line(label),
                    "value": one_line(value),
                })
            })
            .collect::<Vec<_>>();
        serde_json::to_string_pretty(&serde_json::json!({
            "format_version": DIAGNOSTIC_REPORT_FORMAT,
            "privacy": "Device serials, universally unique identifiers, account names, and personal paths are omitted. This report stays local unless you choose to share it.",
            "rows": rows,
        }))
        .unwrap_or_else(|_| "{\"error\":\"Could not encode support report\"}".to_owned())
    }

    pub fn collect() -> Self {
        let daemon = AcerControlDBus::new().and_then(|bus| bus.version());
        let module_version = driver::version();
        let module_status = module_version
            .as_ref()
            .map(|version| format!("Loaded and responding (v{version})"))
            .unwrap_or_else(|_| "Not detected or not accessible".to_owned());
        let hardware = driver::hardware_supported()
            .map(|supported| {
                if supported {
                    "Supported"
                } else {
                    "Not supported"
                }
                .to_owned()
            })
            .unwrap_or_else(|_| "Could not query driver".to_owned());
        let interface = driver::interface().unwrap_or_else(|_| "Unavailable".to_owned());
        let module_rows = ["acer_keyboard", "acer_wmi", "acer_acpi", "acer_io"]
            .into_iter()
            .map(|name| {
                let path = format!("/sys/module/{name}");
                let version_path = format!("{path}/version");
                let value = if std::path::Path::new(&path).exists() {
                    read_trimmed(&version_path)
                        .map(|version| format!("Loaded (v{version})"))
                        .unwrap_or_else(|| "Loaded".to_owned())
                } else {
                    "Not loaded".to_owned()
                };
                (format!("Module: {name}"), value)
            });

        let bus = AcerControlDBus::new().ok();
        let matched_backend = bus
            .as_ref()
            .and_then(|bus| bus.hardware_backend().ok())
            .unwrap_or_else(|| "Daemon unavailable; no active backend reported".to_owned());
        let daemon_capabilities = bus
            .as_ref()
            .and_then(|bus| bus.hardware_capabilities().ok());
        let read = |from_daemon: fn(&AcerControlDBus) -> Result<i32, String>,
                    from_library: fn() -> Result<i32, String>| {
            bus.as_ref()
                .and_then(|bus| from_daemon(bus).ok())
                .or_else(|| from_library().ok())
        };
        let mut rows = vec![
            (
                "AcerCtl".to_owned(),
                format!("v{}", env!("CARGO_PKG_VERSION")),
            ),
            (
                "Control daemon".to_owned(),
                daemon
                    .map(|version| format!("Running (v{version})"))
                    .unwrap_or_else(|_| "Not running or unreachable".to_owned()),
            ),
            (
                "Control library".to_owned(),
                driver::library_version()
                    .map(|version| format!("v{version}"))
                    .unwrap_or_else(|_| "Unavailable".to_owned()),
            ),
            ("Operating system".to_owned(), operating_system()),
            ("Architecture".to_owned(), std::env::consts::ARCH.to_owned()),
            ("Kernel".to_owned(), kernel_version()),
            ("Laptop model".to_owned(), laptop_model()),
            ("AcerCtl matched backend".to_owned(), matched_backend),
            ("DMI system vendor".to_owned(), dmi_value("sys_vendor")),
            (
                "DMI product version".to_owned(),
                dmi_value("product_version"),
            ),
            ("DMI board name".to_owned(), dmi_value("board_name")),
            ("Firmware version".to_owned(), dmi_value("bios_version")),
            ("Firmware date".to_owned(), dmi_value("bios_date")),
            ("Kernel driver".to_owned(), module_status),
            (
                "Driver interface".to_owned(),
                format!("{}.{}", driver::abi_major(), driver::abi_minor()),
            ),
            ("Hardware support".to_owned(), hardware),
            ("Firmware interface".to_owned(), interface),
            (
                "Daemon-detected capabilities".to_owned(),
                daemon_capabilities
                    .map(capability_summary)
                    .unwrap_or_else(|| "Daemon unavailable".to_owned()),
            ),
            (
                "Platform-profile providers".to_owned(),
                platform_profile_summary(),
            ),
            ("Hwmon sensors".to_owned(), hwmon_summary()),
            (
                "Battery health interfaces".to_owned(),
                battery_health_summary(),
            ),
            ("WMI devices".to_owned(), wmi_devices_summary()),
            (
                "Keyboard lighting".to_owned(),
                if std::path::Path::new("/sys/class/leds/rgb:kbd_backlight").exists() {
                    "Available".to_owned()
                } else {
                    "Not detected".to_owned()
                },
            ),
            (
                "Processor fan".to_owned(),
                metric(
                    read(AcerControlDBus::cpu_fan_rpm, telemetry::cpu_fan_rpm),
                    " rpm",
                ),
            ),
            (
                "Graphics processor fan".to_owned(),
                metric(
                    read(AcerControlDBus::gpu_fan_rpm, telemetry::gpu_fan_rpm),
                    " rpm",
                ),
            ),
            (
                "Processor temperature".to_owned(),
                metric(
                    read(AcerControlDBus::cpu_temperature, telemetry::cpu_temperature),
                    " °C",
                ),
            ),
            (
                "Graphics processor temperature".to_owned(),
                metric(
                    read(AcerControlDBus::gpu_temperature, telemetry::gpu_temperature),
                    " °C",
                ),
            ),
        ];
        rows.extend(module_rows);
        Self { rows }
    }
}

fn capability_summary(capabilities: crate::libacercontrol::dbus::HardwareCapabilities) -> String {
    let enabled = [
        (capabilities.rgb_keyboard, "RGB keyboard"),
        (
            capabilities.experimental_rgb_keyboard,
            "experimental RGB keyboard",
        ),
        (capabilities.rgb_animations, "RGB animations"),
        (capabilities.breathing, "breathing effect"),
        (capabilities.fan_modes, "fan modes"),
        (
            capabilities.experimental_fan_modes,
            "experimental fan modes",
        ),
        (capabilities.software_fan_curves, "software fan curves"),
        (capabilities.flexicharger, "FlexiCharger"),
        (capabilities.battery_health_mode, "battery health mode"),
        (capabilities.system_switches, "system switches"),
        (capabilities.performance_modes, "performance profiles"),
    ]
    .into_iter()
    .filter_map(|(enabled, label)| enabled.then_some(label))
    .collect::<Vec<_>>();
    if enabled.is_empty() {
        "No controls reported".to_owned()
    } else {
        enabled.join(", ")
    }
}

fn platform_profile_summary() -> String {
    let Ok(entries) = std::fs::read_dir(PLATFORM_PROFILE_ROOT) else {
        return "Not exposed or inaccessible".to_owned();
    };
    let mut providers = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    providers.sort();
    if providers.is_empty() {
        return "No providers detected".to_owned();
    }

    let usable_candidates = providers
        .iter()
        .filter(|path| usable_acer_profile(path))
        .cloned()
        .collect::<Vec<_>>();

    let providers = providers
        .into_iter()
        .map(|path| {
            let id = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "unknown provider".to_owned());
            let name = read_trimmed(path.join("name").as_path())
                .unwrap_or_else(|| "unreadable name".to_owned());
            let current = read_trimmed(path.join("profile").as_path())
                .unwrap_or_else(|| "unreadable".to_owned());
            let choices = read_trimmed(path.join("choices").as_path());
            let recognized = choices
                .as_deref()
                .unwrap_or_default()
                .split_whitespace()
                .filter(|choice| recognized_profile(choice))
                .collect::<Vec<_>>();
            let write_bits = std::fs::metadata(path.join("profile"))
                .map(|metadata| metadata.permissions().mode() & 0o222 != 0)
                .unwrap_or(false);
            let candidate = usable_acer_profile(&path);
            let candidate_status = if !candidate {
                "no"
            } else if usable_candidates.len() == 1 {
                "yes"
            } else {
                "ambiguous"
            };
            format!(
                "{id} (name: {}; current: {}; choices: {}; AcerCtl candidate: {}; recognized choices: {}; profile write bits: {})",
                one_line(&name),
                one_line(&current),
                choices
                    .as_deref()
                    .map(one_line)
                    .unwrap_or_else(|| "unreadable".to_owned()),
                candidate_status,
                if recognized.is_empty() {
                    "none".to_owned()
                } else {
                    recognized.join(", ")
                },
                if write_bits { "present" } else { "absent or unknown" },
            )
        })
        .collect::<Vec<_>>();
    providers.join(" | ")
}

fn usable_acer_profile(path: &std::path::Path) -> bool {
    let Some(name) = read_trimmed(path.join("name")) else {
        return false;
    };
    if !name.to_ascii_lowercase().contains("acer") {
        return false;
    }
    let (Some(current), Some(choices)) = (
        read_trimmed(path.join("profile")),
        read_trimmed(path.join("choices")),
    ) else {
        return false;
    };
    let metadata = std::fs::metadata(path.join("profile"));
    let writable_bits = metadata
        .map(|metadata| metadata.permissions().mode() & 0o222 != 0)
        .unwrap_or(false);
    writable_bits
        && recognized_profile(&current)
        && choices
            .split_whitespace()
            .any(|choice| choice == current && recognized_profile(choice))
}

fn recognized_profile(profile: &str) -> bool {
    matches!(
        profile,
        "low-power"
            | "cool"
            | "quiet"
            | "balanced"
            | "balanced-performance"
            | "performance"
            | "max-power"
    )
}

fn hwmon_summary() -> String {
    let Ok(entries) = std::fs::read_dir(HWMON_ROOT) else {
        return "Not exposed or inaccessible".to_owned();
    };
    let mut chips = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter_map(|path| {
            let name = read_trimmed(path.join("name").as_path())?;
            let Ok(files) = std::fs::read_dir(&path) else {
                return Some((one_line(&name), Vec::new(), false));
            };
            let mut channels = files
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| sensor_channel(name, "temp") || sensor_channel(name, "fan"))
                .collect::<Vec<_>>();
            channels.sort();
            let candidate = name.eq_ignore_ascii_case("acer")
                && ["temp1_input", "fan1_input", "fan2_input"]
                    .iter()
                    .any(|attribute| path.join(attribute).is_file());
            Some((one_line(&name), channels, candidate))
        })
        .collect::<Vec<_>>();
    chips.sort();
    if chips.is_empty() {
        "No readable hwmon chips detected".to_owned()
    } else {
        let candidate_count = chips.iter().filter(|(_, _, candidate)| *candidate).count();
        chips
            .into_iter()
            .map(|(name, channels, candidate)| {
                let classification = if !candidate {
                    "not selected by AcerCtl"
                } else if candidate_count == 1 {
                    "unique AcerCtl candidate"
                } else {
                    "ambiguous AcerCtl candidate"
                };
                format!(
                    "{name} ({classification}; channels: {})",
                    if channels.is_empty() {
                        "none detected".to_owned()
                    } else {
                        channels.join(", ")
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

fn sensor_channel(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix)
        .and_then(|name| name.strip_suffix("_input"))
        .is_some_and(|number| !number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit()))
}

fn battery_health_summary() -> String {
    let mut interfaces = Vec::new();
    let legacy = std::path::Path::new(ACER_BATTERY_HEALTH_MODE);
    if legacy.is_file() {
        let current = read_trimmed(ACER_BATTERY_HEALTH_MODE)
            .map(|value| match value.as_str() {
                "0" => "Standard".to_owned(),
                "1" => "Long Life".to_owned(),
                _ => "unrecognized value".to_owned(),
            })
            .unwrap_or_else(|| "unreadable".to_owned());
        let write_bits = std::fs::metadata(legacy)
            .map(|metadata| metadata.permissions().mode() & 0o222 != 0)
            .unwrap_or(false);
        interfaces.push(format!(
            "acer-wmi-battery health_mode (current: {current}; write bits: {})",
            if write_bits {
                "present"
            } else {
                "absent or unknown"
            }
        ));
    }

    if let Ok(entries) = std::fs::read_dir(POWER_SUPPLY_ROOT) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if !read_trimmed(path.join("type").as_path())
                .is_some_and(|kind| kind.eq_ignore_ascii_case("Battery"))
            {
                continue;
            }
            let Some(raw) = read_trimmed(path.join("charge_types").as_path()) else {
                continue;
            };
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "battery".to_owned());
            interfaces.push(format!("{name} charge_types ({})", one_line(&raw)));
        }
    }

    if interfaces.is_empty() {
        "No recognized battery health interface detected".to_owned()
    } else {
        interfaces.sort();
        interfaces.join(" | ")
    }
}

fn wmi_devices_summary() -> String {
    let Ok(entries) = std::fs::read_dir(WMI_DEVICES_ROOT) else {
        return "Not exposed or inaccessible".to_owned();
    };
    let mut devices = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .map(|path| {
            let id = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "unknown WMI device".to_owned());
            let driver = std::fs::read_link(path.join("driver"))
                .ok()
                .and_then(|link| {
                    link.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                })
                .unwrap_or_else(|| "unbound or unreadable".to_owned());
            format!("{} [{}]", one_line(&id), one_line(&driver))
        })
        .collect::<Vec<_>>();
    devices.sort();
    if devices.is_empty() {
        "No WMI devices detected".to_owned()
    } else {
        devices.join(" | ")
    }
}

fn metric(result: Option<i32>, unit: &str) -> String {
    result
        .map(|value| format!("{value}{unit}"))
        .unwrap_or_else(|| "Unavailable".to_owned())
}

fn kernel_version() -> String {
    read_trimmed("/proc/sys/kernel/osrelease").unwrap_or_else(|| "Unavailable".to_owned())
}

fn operating_system() -> String {
    let Ok(contents) = std::fs::read_to_string("/etc/os-release") else {
        return "Unavailable".to_owned();
    };
    contents
        .lines()
        .find_map(|line| {
            let value = line.strip_prefix("PRETTY_NAME=")?.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .or_else(|| {
                    value
                        .strip_prefix('\'')
                        .and_then(|value| value.strip_suffix('\''))
                })
                .unwrap_or(value);
            (!value.is_empty()).then(|| one_line(value))
        })
        .unwrap_or_else(|| "Unavailable".to_owned())
}

fn laptop_model() -> String {
    let vendor = read_trimmed("/sys/class/dmi/id/sys_vendor");
    let product = read_trimmed("/sys/class/dmi/id/product_name");
    let board = read_trimmed("/sys/class/dmi/id/board_name");

    if vendor
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("Acer"))
        && product
            .as_deref()
            .is_some_and(|value| value.eq_ignore_ascii_case("A715-79G"))
        && board
            .as_deref()
            .is_some_and(|value| value.eq_ignore_ascii_case("AlgAl15g53"))
    {
        return "Acer Aspire 7 A715-79G".to_owned();
    }

    match (vendor, product) {
        (Some(vendor), Some(product)) => format!("{vendor} {product}"),
        (Some(vendor), None) => vendor,
        (None, Some(product)) => product,
        (None, None) => "Unavailable".to_owned(),
    }
}

fn dmi_value(name: &str) -> String {
    let path = format!("/sys/class/dmi/id/{name}");
    read_trimmed(&path).unwrap_or_else(|| "Unavailable".to_owned())
}

fn one_line(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect()
}

fn read_trimmed(path: impl AsRef<std::path::Path>) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[derive(Debug, Clone, Deserialize)]
pub struct LatestRelease {
    #[serde(default)]
    pub name: Option<String>,
    pub tag_name: String,
    pub html_url: String,
    #[serde(default)]
    pub body: Option<String>,
}

pub fn check_latest_release() -> Result<LatestRelease, String> {
    let response = ureq::get(LATEST_RELEASE_URL)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "Acer-Ctl")
        .call()
        .map_err(|error| match error {
            ureq::Error::StatusCode(404) => "No published release is available yet.".to_owned(),
            error => format!("GitHub check failed: {error}"),
        })?;
    let release = response
        .into_body()
        .read_json::<LatestRelease>()
        .map_err(|error| format!("Could not read the release information: {error}"))?;
    if release.tag_name.trim().is_empty() || release.html_url.trim().is_empty() {
        return Err("GitHub returned an incomplete release record".to_owned());
    }
    Ok(release)
}

pub fn check_release_for_version(installed_version: &str) -> Result<LatestRelease, String> {
    let version = installed_version.trim().trim_start_matches(['v', 'V']);
    if version.is_empty() {
        return Err("The installed AcerCtl version is unavailable.".to_owned());
    }

    for tag in [format!("v{version}"), version.to_owned()] {
        let response = match ureq::get(&format!("{RELEASE_BY_TAG_URL}/{tag}"))
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", "Acer-Ctl")
            .call()
        {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(404)) => continue,
            Err(error) => return Err(format!("GitHub release lookup failed: {error}")),
        };
        let release = response
            .into_body()
            .read_json::<LatestRelease>()
            .map_err(|error| format!("Could not read the release notes: {error}"))?;
        if release.tag_name.trim().is_empty() || release.html_url.trim().is_empty() {
            return Err("GitHub returned an incomplete release record".to_owned());
        }
        let release_version = release.tag_name.trim().trim_start_matches(['v', 'V']);
        if release_version == version {
            return Ok(release);
        }
    }

    Err(format!(
        "No published GitHub release matches installed version {installed_version}."
    ))
}

pub fn compare_versions(current: &str, latest: &str) -> Option<std::cmp::Ordering> {
    fn parts(value: &str) -> Option<Vec<u64>> {
        let clean = value.trim().trim_start_matches(['v', 'V']);
        let core = clean.split(['-', '+']).next()?;
        let mut numbers = core
            .split('.')
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if numbers.is_empty() {
            return None;
        }
        while numbers.len() < 3 {
            numbers.push(0);
        }
        Some(numbers)
    }

    let current = parts(current)?;
    let latest = parts(latest)?;
    Some(current.cmp(&latest))
}
