use serde::Deserialize;

use crate::libacercontrol::{dbus::AcerControlDBus, driver, telemetry};

const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/stanlysilas/acerctl/releases/latest";
const RELEASE_BY_TAG_URL: &str =
    "https://api.github.com/repos/stanlysilas/acerctl/releases/tags";
pub const REPOSITORY_URL: &str = "https://github.com/stanlysilas/acerctl";
pub const RELEASES_PAGE_URL: &str =
    "https://github.com/stanlysilas/acerctl/releases";
const DIAGNOSTIC_REPORT_FORMAT: u8 = 1;

#[derive(Clone)]
pub struct AboutInfo {
    pub rows: Vec<(String, String)>,
}

impl AboutInfo {
    pub fn diagnostic_report(&self) -> String {
        let mut report = format!(
            "AcerCtl diagnostic report\nReport format: {DIAGNOSTIC_REPORT_FORMAT}\nPrivacy: Device serials, universally unique identifiers, account names, and personal paths are omitted.\n\n"
        );
        for (label, value) in &self.rows {
            report.push_str(&one_line(label));
            report.push_str(": ");
            report.push_str(&one_line(value));
            report.push('\n');
        }
        report
    }

    pub fn collect() -> Self {
        let daemon = AcerControlDBus::new().and_then(|bus| bus.version());
        let module_version = driver::version();
        let module_status = module_version
            .as_ref()
            .map(|version| format!("Loaded and responding (v{version})"))
            .unwrap_or_else(|_| "Not detected or not accessible".to_owned());
        let hardware = driver::hardware_supported()
            .map(|supported| if supported { "Supported" } else { "Not supported" }.to_owned())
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
        let read = |from_daemon: fn(&AcerControlDBus) -> Result<i32, String>,
                    from_library: fn() -> Result<i32, String>| {
            bus.as_ref()
                .and_then(|bus| from_daemon(bus).ok())
                .or_else(|| from_library().ok())
        };
        let mut rows = vec![
            ("AcerCtl".to_owned(), format!("v{}", env!("CARGO_PKG_VERSION"))),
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
            ("Firmware vendor".to_owned(), dmi_value("bios_vendor")),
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
                    read(
                        AcerControlDBus::cpu_fan_rpm,
                        telemetry::cpu_fan_rpm,
                    ),
                    " rpm",
                ),
            ),
            (
                "Graphics processor fan".to_owned(),
                metric(
                    read(
                        AcerControlDBus::gpu_fan_rpm,
                        telemetry::gpu_fan_rpm,
                    ),
                    " rpm",
                ),
            ),
            (
                "Processor temperature".to_owned(),
                metric(
                    read(
                        AcerControlDBus::cpu_temperature,
                        telemetry::cpu_temperature,
                    ),
                    " °C",
                ),
            ),
            (
                "Graphics processor temperature".to_owned(),
                metric(
                    read(
                        AcerControlDBus::gpu_temperature,
                        telemetry::gpu_temperature,
                    ),
                    " °C",
                ),
            ),
        ];
        rows.extend(module_rows);
        Self { rows }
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

    if vendor.as_deref().is_some_and(|value| value.eq_ignore_ascii_case("Acer"))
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

fn read_trimmed(path: &str) -> Option<String> {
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
    let version = installed_version
        .trim()
        .trim_start_matches(['v', 'V']);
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
        let release_version = release
            .tag_name
            .trim()
            .trim_start_matches(['v', 'V']);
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
