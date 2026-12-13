//! Listener for the model-specific AcerCtl application launch key.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use evdev::{Device, EventType, KeyCode};

const DEVICE_PHYS_PREFIX: &str = "acer_keyboard/";
const EVENT_POLL_INTERVAL: Duration = Duration::from_millis(40);
const DEVICE_RETRY_INTERVAL: Duration = Duration::from_secs(1);

/// This shortcut is enabled only for the laptop whose firmware event was
/// checked and is remapped by the kernel driver to KEY_PROG1.
pub fn enabled() -> bool {
    static SUPPORTED_DEVICE: OnceLock<bool> = OnceLock::new();
    *SUPPORTED_DEVICE.get_or_init(|| {
        let vendor = fs::read_to_string("/sys/class/dmi/id/sys_vendor").unwrap_or_default();
        let product = fs::read_to_string("/sys/class/dmi/id/product_name").unwrap_or_default();
        vendor.trim() == "Acer" && product.trim() == "Acer ALG AL15G-53"
    })
}

pub fn start_listener() -> Result<(), String> {
    if !enabled() {
        return Ok(());
    }

    thread::Builder::new()
        .name("acerctl-launch-hotkey".into())
        .spawn(run_listener)
        .map(|_| ())
        .map_err(|error| format!("Could not create the shortcut listener thread: {error}"))
}

fn run_listener() {
    let mut last_error = None;

    loop {
        match open_hotkey_device() {
            Ok(Some(mut device)) => {
                last_error = None;
                log::info!("Listening for the AcerCtl keyboard shortcut");

                loop {
                    match device.fetch_events() {
                        Ok(events) => {
                            for event in events {
                                if event.event_type() == EventType::KEY
                                    && event.code() == KeyCode::KEY_PROG1.code()
                                    && event.value() == 1
                                {
                                    if let Err(error) = crate::instance::activate_or_launch_window()
                                    {
                                        log::warn!(
                                            "Could not open AcerCtl from the keyboard shortcut: {error}"
                                        );
                                    }
                                }
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                        Err(error) => {
                            report_error_once(
                                &mut last_error,
                                format!("Could not read the AcerCtl keyboard shortcut: {error}"),
                            );
                            break;
                        }
                    }

                    thread::sleep(EVENT_POLL_INTERVAL);
                }
            }
            Ok(None) => report_error_once(
                &mut last_error,
                "The AcerCtl shortcut input device is not available yet".into(),
            ),
            Err(error) => report_error_once(&mut last_error, error),
        }

        thread::sleep(DEVICE_RETRY_INTERVAL);
    }
}

fn open_hotkey_device() -> Result<Option<Device>, String> {
    let entries = fs::read_dir("/sys/class/input")
        .map_err(|error| format!("Could not inspect input devices: {error}"))?;

    for entry in entries.flatten() {
        let event_name = entry.file_name().to_string_lossy().into_owned();
        if !event_name.starts_with("event") {
            continue;
        }

        let physical_path =
            fs::read_to_string(entry.path().join("device/phys")).unwrap_or_default();
        if !physical_path.trim().starts_with(DEVICE_PHYS_PREFIX) {
            continue;
        }

        let path = PathBuf::from("/dev/input").join(event_name);
        let device = Device::open(&path).map_err(|error| {
            format!("Could not open the AcerCtl shortcut input device: {error}")
        })?;
        if !device
            .supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::KEY_PROG1))
        {
            continue;
        }
        device.set_nonblocking(true).map_err(|error| {
            format!("Could not monitor the AcerCtl shortcut input device: {error}")
        })?;
        return Ok(Some(device));
    }

    Ok(None)
}

fn report_error_once(last_error: &mut Option<String>, message: String) {
    if last_error.as_deref() != Some(message.as_str()) {
        log::warn!("{message}");
        *last_error = Some(message);
    }
}
