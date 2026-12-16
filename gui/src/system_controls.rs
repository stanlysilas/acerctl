use std::fs::OpenOptions;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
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
    log::info!(
        "Changing system control {id} to {}",
        if enabled { "on" } else { "off" }
    );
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

pub(crate) fn set_persistent(
    enabled: bool,
    state: &SystemControlState,
    allow_acer_switches: bool,
) -> Result<(), String> {
    let path = persistence_path();
    if enabled {
        let mut values = String::new();
        if allow_acer_switches {
            if let Ok(value) = &state.camera {
                values.push_str(&format!("camera={value}\n"));
            }
            if let Ok(value) = &state.touchpad {
                values.push_str(&format!("touchpad={value}\n"));
            }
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

pub(crate) fn save_persistent_state(
    state: &SystemControlState,
    allow_acer_switches: bool,
) -> Result<(), String> {
    if persistent_enabled() {
        set_persistent(true, state, allow_acer_switches)?;
    }
    Ok(())
}

pub(crate) fn apply_persistent(allow_acer_switches: bool) -> Result<(), String> {
    let contents = std::fs::read_to_string(persistence_path()).map_err(|e| e.to_string())?;
    let mut failures = Vec::new();
    for line in contents.lines() {
        let Some((id, value)) = line.split_once('=') else {
            continue;
        };
        let enabled = match value {
            "true" => true,
            "false" => false,
            _ => continue,
        };
        if !allow_acer_switches && matches!(id, "camera" | "touchpad") {
            log::debug!("Skipping saved Acer EC switch {id}; it is not enabled for this model");
            continue;
        }
        if let Err(error) = toggle(id, enabled) {
            failures.push(format!("{id}: {error}"));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Some saved system controls could not be restored: {}",
            failures.join("; ")
        ))
    }
}

fn persistence_path() -> PathBuf {
    let home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("acerctl").join("system-controls")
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
    acer_switch(R_WEBCAM).map_err(|error| format!("Camera status unavailable: {error}"))
}

fn set_camera(enabled: bool) -> Result<(), String> {
    set_acer_switch(W_WEBCAM, enabled)
}

fn read_touchpad() -> Result<bool, String> {
    acer_switch(R_TOUCHPAD).map_err(|error| format!("Touchpad status unavailable: {error}"))
}

fn set_touchpad(enabled: bool) -> Result<(), String> {
    set_acer_switch(W_TOUCHPAD, enabled)
}

// Airplane mode uses the Linux rfkill interface independently of desktop APIs.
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

    write_rfkill_all(enabled).map_err(|error| {
        format!("Could not update wireless radio state through rfkill: {error}")
    })?;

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
