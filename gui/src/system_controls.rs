use std::fs::OpenOptions;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::Command;

use zbus::blocking::Connection;
use zbus::zvariant::{OwnedValue, Value};

const IOCTL_MAGIC: libc::c_ulong = 0xEC;
const READ_CL: libc::c_ulong = IOCTL_MAGIC + 1;
const WRITE_CL: libc::c_ulong = IOCTL_MAGIC + 2;
const PTR_SIZE: usize = std::mem::size_of::<*const i32>();
const fn ior(kind: libc::c_ulong, nr: libc::c_ulong) -> libc::c_ulong {
    (2 << 30) | ((PTR_SIZE as libc::c_ulong) << 16) | (kind << 8) | nr
}
const fn iow(kind: libc::c_ulong, nr: libc::c_ulong) -> libc::c_ulong {
    (1 << 30) | ((PTR_SIZE as libc::c_ulong) << 16) | (kind << 8) | nr
}
const R_WEBCAM: libc::c_ulong = ior(READ_CL, 0x13);
const R_TOUCHPAD: libc::c_ulong = ior(READ_CL, 0x15);
const W_WEBCAM: libc::c_ulong = iow(WRITE_CL, 0x12);
const W_TOUCHPAD: libc::c_ulong = iow(WRITE_CL, 0x14);

#[derive(Debug, Clone)]
pub(crate) struct SystemControlState {
    pub camera: Result<bool, String>,
    pub touchpad: Result<bool, String>,
    pub airplane: Result<bool, String>,
}

impl Default for SystemControlState {
    fn default() -> Self {
        Self {
            camera: read_camera(),
            touchpad: read_touchpad(),
            airplane: read_airplane(),
        }
    }
}

pub(crate) fn toggle(id: &str, enabled: bool) -> Result<(), String> {
    log::info!("Changing system control {id} to {}", if enabled { "on" } else { "off" });
    let result = match id {
        "camera" => set_camera(enabled),
        "touchpad" => set_touchpad(enabled),
        "airplane" => set_airplane(enabled),
        _ => Err(format!("Unknown system control: {id}")),
    };
    match &result {
        Ok(()) => log::info!("System control {id} updated successfully"),
        Err(error) => log::warn!("Could not change system control {id}: {error}"),
    }
    result
}

pub(crate) fn persistent_enabled() -> bool {
    persistence_path().exists()
}

pub(crate) fn set_persistent(enabled: bool, state: &SystemControlState) -> Result<(), String> {
    let path = persistence_path();
    if enabled {
        let mut values = String::new();
        if let Ok(value) = &state.camera {
            values.push_str(&format!("camera={value}\n"));
        }
        if let Ok(value) = &state.touchpad {
            values.push_str(&format!("touchpad={value}\n"));
        }
        if let Ok(value) = &state.airplane {
            values.push_str(&format!("airplane={value}\n"));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temporary = path.with_extension("tmp");
        std::fs::write(&temporary, values).map_err(|e| e.to_string())?;
        std::fs::rename(temporary, path).map_err(|e| e.to_string())?;
    } else {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

pub(crate) fn save_persistent_state(state: &SystemControlState) -> Result<(), String> {
    if persistent_enabled() {
        set_persistent(true, state)?;
    }
    Ok(())
}

pub(crate) fn apply_persistent() -> Result<(), String> {
    let contents = std::fs::read_to_string(persistence_path()).map_err(|e| e.to_string())?;
    for line in contents.lines() {
        let Some((id, value)) = line.split_once('=') else {
            continue;
        };
        let enabled = match value {
            "true" => true,
            "false" => false,
            _ => continue,
        };
        toggle(id, enabled)?;
    }
    Ok(())
}

fn persistence_path() -> PathBuf {
    let home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("acerctl").join("system-controls")
}

fn gsettings_get(schema: &str, key: &str) -> Result<String, String> {
    let output = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .map_err(|e| format!("Could not run gsettings: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn gsettings_set(schema: &str, key: &str, value: &str) -> Result<(), String> {
    let output = Command::new("gsettings")
        .args(["set", schema, key, value])
        .output()
        .map_err(|e| format!("Could not run gsettings: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

fn read_gnome_bool(schema: &str, key: &str) -> Result<bool, String> {
    match gsettings_get(schema, key)?.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        raw => Err(format!("Unexpected setting value: {raw}")),
    }
}

fn acer_switch(request: libc::c_ulong) -> Result<bool, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/acer_io")
        .map_err(|e| format!("Acer hardware switch unavailable: {e}"))?;
    let mut value: i64 = 0;
    let rc = unsafe { libc::ioctl(file.as_raw_fd(), request as libc::Ioctl, &mut value) };
    if rc < 0 {
        return Err(format!(
            "Acer hardware switch read failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(value != 0)
}

fn set_acer_switch(request: libc::c_ulong, enabled: bool) -> Result<(), String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/acer_io")
        .map_err(|e| format!("Acer hardware switch unavailable: {e}"))?;
    let mut value: i64 = if enabled { 1 } else { 0 };
    let rc = unsafe { libc::ioctl(file.as_raw_fd(), request as libc::Ioctl, &mut value) };
    if rc < 0 {
        return Err(format!(
            "Acer hardware switch write failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

fn read_camera() -> Result<bool, String> {
    let hw = acer_switch(R_WEBCAM).ok();
    let privacy = read_gnome_bool("org.gnome.desktop.privacy", "disable-camera").map(|v| !v);
    match (hw, privacy) {
        (Some(on), Ok(allowed)) => Ok(on && allowed),
        (Some(on), Err(_)) => Ok(on),
        (None, Ok(allowed)) => Ok(allowed),
        (None, Err(e)) => Err(format!("Camera status unavailable: {e}")),
    }
}

fn set_camera(enabled: bool) -> Result<(), String> {
    let has_hw = acer_switch(R_WEBCAM).is_ok();
    if enabled {
        if read_gnome_bool("org.gnome.desktop.privacy", "disable-camera").unwrap_or(false) {
            gsettings_set("org.gnome.desktop.privacy", "disable-camera", "false")?;
        }
        if has_hw {
            set_acer_switch(W_WEBCAM, true)
        } else {
            gsettings_set("org.gnome.desktop.privacy", "disable-camera", "false")
        }
    } else if has_hw {
        set_acer_switch(W_WEBCAM, false)
    } else {
        gsettings_set("org.gnome.desktop.privacy", "disable-camera", "true")
    }
}

fn read_touchpad() -> Result<bool, String> {
    let desktop = gsettings_get("org.gnome.desktop.peripherals.touchpad", "send-events")
        .map(|mode| mode != "'disabled'");
    let hw = acer_switch(R_TOUCHPAD).ok();
    match (desktop, hw) {
        (Ok(on), Some(hw_on)) => Ok(on && hw_on),
        (Ok(on), None) => Ok(on),
        (Err(_), Some(hw_on)) => Ok(hw_on),
        (Err(e), None) => Err(format!("Touchpad status unavailable: {e}")),
    }
}

fn set_touchpad(enabled: bool) -> Result<(), String> {
    let has_hw = acer_switch(R_TOUCHPAD).is_ok();
    if has_hw {
        set_acer_switch(W_TOUCHPAD, enabled)?;
        // Keep a GNOME setting in sync when it exists, but do not fail the
        // hardware toggle on desktops that do not use it (for example KDE).
        let _ = gsettings_set(
            "org.gnome.desktop.peripherals.touchpad",
            "send-events",
            if enabled { "'enabled'" } else { "'disabled'" },
        );
        return Ok(());
    }
    gsettings_set(
        "org.gnome.desktop.peripherals.touchpad",
        "send-events",
        if enabled { "'enabled'" } else { "'disabled'" },
    )
    .map_err(|e| format!("Touchpad control is unavailable on this desktop: {e}"))
}

// Airplane mode uses the kernel rfkill interface directly so that it works on
// every distribution and desktop environment. Desktops such as GNOME only
// mirror this state; they are not required to change it.
const RFKILL_TYPE_ALL: u8 = 0;
const RFKILL_OP_CHANGE_ALL: u8 = 3;

#[derive(Debug, Clone, Copy)]
struct RadioState {
    soft_blocked: bool,
    hard_blocked: bool,
}

fn radio_states() -> Result<Vec<RadioState>, String> {
    let entries = std::fs::read_dir("/sys/class/rfkill")
        .map_err(|e| format!("Wireless radio state unavailable: {e}"))?;
    let mut states = Vec::new();
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(_) => continue,
        };
        let read_flag = |name: &str| {
            std::fs::read_to_string(path.join(name))
                .map(|value| value.trim() == "1")
                .map_err(|e| format!("Wireless radio state unavailable: {e}"))
        };
        let soft_blocked = read_flag("soft")?;
        let hard_blocked = read_flag("hard")?;
        states.push(RadioState {
            soft_blocked,
            hard_blocked,
        });
    }
    Ok(states)
}

fn write_rfkill_all(enabled: bool) -> std::io::Result<()> {
    // struct rfkill_event: u32 index, u8 type, u8 op, u8 soft, u8 hard.
    // The index is ignored for RFKILL_OP_CHANGE_ALL.
    let mut event = [0u8; 8];
    event[4] = RFKILL_TYPE_ALL;
    event[5] = RFKILL_OP_CHANGE_ALL;
    event[6] = u8::from(enabled);
    let mut file = OpenOptions::new().write(true).open("/dev/rfkill")?;
    file.write_all(&event)
}

fn read_airplane() -> Result<bool, String> {
    let states = radio_states()?;
    if states.is_empty() {
        return Err("No wireless radios were found on this system.".into());
    }
    Ok(states.iter().all(|state| state.soft_blocked))
}

fn set_airplane(enabled: bool) -> Result<(), String> {
    let states = radio_states()?;
    if states.is_empty() {
        return Err("No wireless radios were found on this system.".into());
    }
    if !enabled && states.iter().any(|state| state.hard_blocked) {
        return Err("The hardware wireless switch is active.".into());
    }

    if let Err(error) = write_rfkill_all(enabled) {
        log::debug!("Direct rfkill write unavailable ({error}); trying GNOME radio service fallback");
        return set_airplane_gnome(enabled).map_err(|_| {
            format!(
                "Airplane mode is unavailable: could not write to /dev/rfkill ({error}) and no supported desktop radio service was found."
            )
        });
    }

    let states = radio_states()?;
    let all_blocked = states.iter().all(|state| state.soft_blocked);
    if all_blocked == enabled {
        return Ok(());
    }
    if states.iter().any(|state| state.hard_blocked) {
        return Err("The hardware wireless switch is active.".into());
    }
    Err("The wireless radios did not change state.".into())
}

// Fallback for systems where the user cannot write to /dev/rfkill. Some
// desktops expose a session service that performs the same kernel change.
fn gnome_rfkill_get(conn: &Connection, property: &str) -> Result<bool, String> {
    let message = conn
        .call_method(
            Some("org.gnome.SettingsDaemon.Rfkill"),
            "/org/gnome/SettingsDaemon/Rfkill",
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &("org.gnome.SettingsDaemon.Rfkill", property),
        )
        .map_err(|e| e.to_string())?;
    let value: OwnedValue = message.body().deserialize().map_err(|e| e.to_string())?;
    bool::try_from(value).map_err(|e| e.to_string())
}

fn set_airplane_gnome(enabled: bool) -> Result<(), String> {
    let conn = Connection::session().map_err(|e| e.to_string())?;
    if !gnome_rfkill_get(&conn, "HasAirplaneMode")? {
        return Err("The desktop does not expose airplane mode.".into());
    }
    if !enabled && gnome_rfkill_get(&conn, "HardwareAirplaneMode").unwrap_or(false) {
        return Err("The hardware wireless switch is active.".into());
    }
    conn.call_method(
        Some("org.gnome.SettingsDaemon.Rfkill"),
        "/org/gnome/SettingsDaemon/Rfkill",
        Some("org.freedesktop.DBus.Properties"),
        "Set",
        &(
            "org.gnome.SettingsDaemon.Rfkill",
            "AirplaneMode",
            Value::from(enabled),
        ),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
