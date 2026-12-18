use std::ffi::CStr;
use std::fs;
use std::os::raw::c_char;
use std::path::PathBuf;

use crate::ffi;
use crate::models::platform_profile;

const VENDOR_SIZE: usize = 128;
const PRODUCT_SIZE: usize = 128;
const BOARD_SIZE: usize = 128;
const BOARD_VENDOR_SIZE: usize = 128;
const CHASSIS_VENDOR_SIZE: usize = 128;
const INTERFACE_SIZE: usize = 32;
const DMI_VENDOR: &str = "/sys/class/dmi/id/sys_vendor";
const DMI_PRODUCT: &str = "/sys/class/dmi/id/product_name";
const DMI_BOARD: &str = "/sys/class/dmi/id/board_name";
const HWMON_ROOT: &str = "/sys/class/hwmon";
const POWER_SUPPLY_ROOT: &str = "/sys/class/power_supply";
const ACER_BATTERY_HEALTH_MODE: &str =
    "/sys/bus/wmi/drivers/acer-wmi-battery/health_mode";
const LINUWU_DEVICE_ROOT: &str =
    "/sys/module/linuwu_sense/drivers/platform:acer-wmi/acer-wmi";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwarePlatform {
    Unknown,
    AlgFamily,
    Aspire7,
    AcerWmi,
}

#[derive(Debug, Clone)]
pub enum BatteryHealthControl {
    WmiHealthMode(PathBuf),
    PowerSupplyChargeTypes(PathBuf),
}

#[derive(Debug)]
pub struct HardwareInfo {
    pub supported: bool,
    pub platform: HardwarePlatform,
    pub vendor: String,
    pub product_name: String,
    pub board_name: String,
    pub board_vendor: String,
    pub chassis_vendor: String,
    pub interface_name: String,
    pub interface_path: Option<PathBuf>,
    pub acer_hwmon_path: Option<PathBuf>,
    pub battery_health_control: Option<BatteryHealthControl>,
}

fn c_string(buffer: &[c_char]) -> String {
    unsafe {
        CStr::from_ptr(buffer.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

impl HardwareInfo {
    fn from_ffi(info: &ffi::AcerHardwareInfo) -> Self {
        let platform = match info.platform {
            1 => HardwarePlatform::AlgFamily,
            2 => HardwarePlatform::Aspire7,
            _ => HardwarePlatform::Unknown,
        };

        Self {
            supported: info.supported != 0,
            platform,
            vendor: c_string(&info.vendor),
            product_name: c_string(&info.product_name),
            board_name: c_string(&info.board_name),
            board_vendor: c_string(&info.board_vendor),
            chassis_vendor: c_string(&info.chassis_vendor),
            interface_name: c_string(&info.interface_name),
            interface_path: None,
            acer_hwmon_path: None,
            battery_health_control: None,
        }
    }
}

fn detect_acer_hwmon() -> Option<PathBuf> {
    let entries = fs::read_dir(HWMON_ROOT).ok()?;
    let mut candidates = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            fs::read_to_string(path.join("name"))
                .is_ok_and(|name| name.trim().eq_ignore_ascii_case("acer"))
                && ["temp1_input", "fan1_input", "fan2_input"]
                    .iter()
                    .any(|attribute| path.join(attribute).is_file())
        })
        .collect::<Vec<_>>();
    (candidates.len() == 1).then(|| candidates.remove(0))
}

pub fn parse_charge_types(value: &str) -> Option<bool> {
    let mut has_standard = false;
    let mut has_long_life = false;
    let mut selected = None;

    for entry in value.split_whitespace() {
        let (mode, current) = if let Some(mode) = entry
            .strip_prefix('[')
            .and_then(|mode| mode.strip_suffix(']'))
        {
            (mode, true)
        } else if entry.contains(['[', ']']) {
            continue;
        } else {
            (entry, false)
        };
        match mode {
            "Standard" => has_standard = true,
            "Long_Life" | "LongLife" => has_long_life = true,
            _ => continue,
        }
        if current {
            let current_mode = mode != "Standard";
            if selected.replace(current_mode).is_some() {
                return None;
            }
        }
    }

    (has_standard && has_long_life).then_some(selected).flatten()
}

fn detect_battery_health_control() -> Option<BatteryHealthControl> {
    let wmi_path = PathBuf::from(ACER_BATTERY_HEALTH_MODE);
    if wmi_path.is_file() {
        return Some(BatteryHealthControl::WmiHealthMode(wmi_path));
    }

    let entries = fs::read_dir(POWER_SUPPLY_ROOT).ok()?;
    let mut candidates = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            fs::read_to_string(path.join("type"))
                .is_ok_and(|kind| kind.trim().eq_ignore_ascii_case("Battery"))
                && path.join("charge_types").is_file()
                && fs::read_to_string(path.join("charge_types"))
                    .ok()
                    .and_then(|contents| parse_charge_types(&contents))
                    .is_some()
        })
        .map(|path| path.join("charge_types"))
        .collect::<Vec<_>>();
    (candidates.len() == 1).then(|| {
        BatteryHealthControl::PowerSupplyChargeTypes(candidates.remove(0))
    })
}

fn detect_acer_kernel_controls() -> Option<HardwareInfo> {
    let vendor = fs::read_to_string(DMI_VENDOR).ok()?;
    if !vendor.trim().eq_ignore_ascii_case("Acer") {
        return None;
    }

    let product_name = fs::read_to_string(DMI_PRODUCT).ok()?.trim().to_owned();
    let normalized = product_name
        .strip_prefix("Acer ")
        .unwrap_or(&product_name);
    let group = if normalized.starts_with("Nitro ") {
        Some("nitro_sense")
    } else if normalized.starts_with("Predator ") {
        Some("predator_sense")
    } else {
        None
    };

    let interface_path = group
        .map(|group| PathBuf::from(LINUWU_DEVICE_ROOT).join(group))
        .filter(|path| {
            path.join("fan_speed").is_file()
                || (path.join("per_zone_mode").is_file()
                    && path.join("four_zone_mode").is_file())
        });
    let acer_hwmon_path = detect_acer_hwmon();
    let battery_health_control = detect_battery_health_control();
    let platform_profile_available = platform_profile::can_set_mode();
    if interface_path.is_none()
        && acer_hwmon_path.is_none()
        && battery_health_control.is_none()
        && !platform_profile_available
    {
        return None;
    }

    let mut interfaces = Vec::new();
    if interface_path.is_some() {
        interfaces.push("Linuwu-Sense");
    }
    if acer_hwmon_path.is_some() {
        interfaces.push("acer_wmi hwmon");
    }
    if battery_health_control.is_some() {
        interfaces.push("acer-wmi-battery");
    }
    if platform_profile_available {
        interfaces.push("acer platform profile");
    }

    Some(HardwareInfo {
        supported: true,
        platform: HardwarePlatform::AcerWmi,
        vendor: vendor.trim().to_owned(),
        product_name,
        board_name: fs::read_to_string(DMI_BOARD)
            .unwrap_or_default()
            .trim()
            .to_owned(),
        board_vendor: String::new(),
        chassis_vendor: String::new(),
        interface_name: interfaces.join(" + "),
        interface_path,
        acer_hwmon_path,
        battery_health_control,
    })
}

pub fn detect() -> Result<HardwareInfo, String> {
    let context = unsafe { ffi::acer_open() };

    if context.is_null() {
        return detect_acer_kernel_controls()
            .ok_or_else(|| "Failed to open Acer Ctl hardware context".to_string());
    }

    let mut info = ffi::AcerHardwareInfo {
        supported: 0,
        platform: 0,
        vendor: [0; VENDOR_SIZE],
        product_name: [0; PRODUCT_SIZE],
        board_name: [0; BOARD_SIZE],
        board_vendor: [0; BOARD_VENDOR_SIZE],
        chassis_vendor: [0; CHASSIS_VENDOR_SIZE],
        interface_name: [0; INTERFACE_SIZE],
    };

    let result = unsafe {
        ffi::acer_hardware_detect(context, &mut info)
    };

    unsafe {
        ffi::acer_close(context);
    }

    if result < 0 {
        if let Some(info) = detect_acer_kernel_controls() {
            return Ok(info);
        }
        return Err(format!("Hardware detection failed: {}", result));
    }

    let info = HardwareInfo::from_ffi(&info);
    if info.supported {
        return Ok(info);
    }
    Ok(detect_acer_kernel_controls().unwrap_or(info))
}

#[cfg(test)]
mod tests {
    use super::parse_charge_types;

    #[test]
    fn parses_standard_battery_mode() {
        assert_eq!(parse_charge_types("[Standard] Long_Life"), Some(false));
    }

    #[test]
    fn parses_long_life_battery_mode() {
        assert_eq!(parse_charge_types("Standard [Long_Life]"), Some(true));
    }

    #[test]
    fn rejects_incomplete_or_unselected_battery_modes() {
        assert_eq!(parse_charge_types("[Standard]"), None);
        assert_eq!(parse_charge_types("Standard Long_Life"), None);
        assert_eq!(parse_charge_types("[Standard] Full"), None);
        assert_eq!(parse_charge_types("[[Standard]] Long_Life"), None);
        assert_eq!(parse_charge_types("[Standard] [Long_Life]"), None);
    }
}
