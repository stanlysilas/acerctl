use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use zbus::blocking::{Connection, Proxy};

use crate::libacercontrol::dbus::AcerControlDBus;

const FADE_DURATION: Duration = Duration::from_millis(900);
const TICK: Duration = Duration::from_millis(50);

enum Command {
    SetTimeout(u32),
    SetBrightness(u8),
    Stop,
}

pub struct KeyboardIdleController {
    sender: mpsc::Sender<Command>,
    status: Arc<Mutex<String>>,
    transitioning: Arc<AtomicBool>,
    dimmed: Arc<AtomicBool>,
}

impl KeyboardIdleController {
    pub fn new(timeout_seconds: u32, brightness: u8) -> Self {
        let (sender, receiver) = mpsc::channel();
        let status = Arc::new(Mutex::new("Idle dimming is off".to_owned()));
        let worker_status = Arc::clone(&status);
        let transitioning = Arc::new(AtomicBool::new(false));
        let worker_transitioning = Arc::clone(&transitioning);
        let dimmed = Arc::new(AtomicBool::new(false));
        let worker_dimmed = Arc::clone(&dimmed);

        thread::spawn(move || {
            run_worker(
                receiver,
                worker_status,
                worker_transitioning,
                worker_dimmed,
                timeout_seconds,
                brightness,
            );
        });

        Self {
            sender,
            status,
            transitioning,
            dimmed,
        }
    }

    pub fn set_timeout(&self, seconds: u32) {
        let _ = self.sender.send(Command::SetTimeout(seconds));
    }

    pub fn set_brightness(&self, brightness: u8) {
        let _ = self.sender.send(Command::SetBrightness(brightness));
    }

    pub fn status(&self) -> String {
        self.status
            .lock()
            .map(|value| value.clone())
            .unwrap_or_else(|_| "Idle dimming status is unavailable".to_owned())
    }

    pub fn is_transitioning(&self) -> bool {
        self.transitioning.load(Ordering::Relaxed)
    }

    pub fn is_dimmed(&self) -> bool {
        self.dimmed.load(Ordering::Relaxed)
    }
}

impl Drop for KeyboardIdleController {
    fn drop(&mut self) {
        let _ = self.sender.send(Command::Stop);
    }
}

pub fn load_timeout() -> u32 {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|value| value.trim().parse::<u32>().ok())
        .filter(|value| *value == 0 || (5..=30).contains(value) && value % 5 == 0)
        .unwrap_or(0)
}

pub fn save_timeout(seconds: u32) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, format!("{seconds}\n"))
        .map_err(|error| error.to_string())?;
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

pub fn load_minimize_to_tray() -> bool {
    std::fs::read_to_string(minimize_to_tray_path())
        .ok()
        .is_some_and(|value| value.trim() == "true")
}

pub fn save_minimize_to_tray(enabled: bool) -> Result<(), String> {
    let path = minimize_to_tray_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, if enabled { "true\n" } else { "false\n" })
        .map_err(|error| error.to_string())?;
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

pub fn set_login_autostart(enabled: bool) -> Result<(), String> {
    let autostart_dir = config_home().join("autostart");
    let entry = autostart_dir.join("acerctl-background.desktop");
    let previous_entry = autostart_dir.join("acer-control-center-idle.desktop");
    if previous_entry.exists() {
        std::fs::remove_file(previous_entry).map_err(|error| error.to_string())?;
    }

    if !enabled {
        match std::fs::remove_file(entry) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
        return Ok(());
    }

    std::fs::create_dir_all(&autostart_dir).map_err(|error| error.to_string())?;
    let executable = if std::path::Path::new("/usr/bin/acerctl").exists() {
        "/usr/bin/acerctl".to_owned()
    } else {
        std::env::current_exe()
            .map_err(|error| error.to_string())?
            .to_string_lossy()
            .into_owned()
    };
    let escaped_executable = executable
        .replace('%', "%%")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let contents = format!(
        "[Desktop Entry]\nType=Application\nName=Acer Ctl Background Service\nComment=Provide system tray controls and keyboard inactivity dimming\nExec=\"{escaped_executable}\" --background\nTerminal=false\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n"
    );
    let temporary = entry.with_extension("desktop.tmp");
    std::fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    std::fs::rename(temporary, entry).map_err(|error| error.to_string())
}

fn settings_path() -> PathBuf {
    app_config_dir().join("keyboard-idle-timeout")
}

fn minimize_to_tray_path() -> PathBuf {
    app_config_dir().join("minimize-to-tray")
}

fn app_config_dir() -> PathBuf {
    let root = config_home();
    let current = root.join("acerctl");
    let previous = root.join("acer-control-center");
    if !current.exists() && previous.exists() {
        let _ = std::fs::rename(&previous, &current);
    }
    current
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn run_worker(
    receiver: mpsc::Receiver<Command>,
    status: Arc<Mutex<String>>,
    transitioning: Arc<AtomicBool>,
    dimmed: Arc<AtomicBool>,
    mut timeout_seconds: u32,
    mut base_brightness: u8,
) {
    let mut desktop_idle = DesktopIdleMonitor::default();
    let mut hardware: Option<AcerControlDBus> = None;
    let mut is_idle = false;
    let mut idle_confirmations = 0_u8;
    let mut active_confirmations = 0_u8;
    let mut current = base_brightness as f32;
    let mut transition_from = current;
    let mut transition_to = current;
    let mut transition_started = Instant::now();
    let mut last_sent = Some(base_brightness);
    let mut last_monitor_error: Option<Instant> = None;
    let mut next_poll = Instant::now();

    log::info!(
        "Keyboard idle controller started (timeout={}s, desktop={}, session_type={})",
        timeout_seconds,
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into()),
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into())
    );

    loop {
        match receiver.recv_timeout(TICK) {
            Ok(Command::SetTimeout(seconds)) => {
                timeout_seconds = seconds;
                if seconds == 0 {
                    is_idle = false;
                    idle_confirmations = 0;
                    active_confirmations = 0;
                    set_status(&status, "Idle dimming is off");
                }
                log::info!("Keyboard inactivity timeout changed to {seconds}s");
                next_poll = Instant::now();
            }
            Ok(Command::SetBrightness(value)) => {
                base_brightness = value;
                last_sent = Some(value);
                current = value as f32;
                transition_from = current;
                transition_to = if is_idle { 0.0 } else { current };
                transition_started = Instant::now();
            }
            Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Some(bus) = hardware.as_ref() {
                    let _ = bus.set_keyboard_brightness_transient(base_brightness);
                }
                break;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        let now = Instant::now();
        dimmed.store(timeout_seconds > 0 && is_idle, Ordering::Relaxed);
        if timeout_seconds > 0 && now >= next_poll {
            match desktop_idle.seconds_since_activity() {
                Ok(idle_seconds) => {
                    if is_idle {
                        if idle_seconds <= 1 {
                            active_confirmations = active_confirmations.saturating_add(1);
                            if active_confirmations >= 2 {
                                is_idle = false;
                                idle_confirmations = 0;
                                log::info!("User activity detected; restoring keyboard lighting");
                            }
                        } else {
                            active_confirmations = 0;
                        }
                    } else if idle_seconds >= timeout_seconds {
                        idle_confirmations = idle_confirmations.saturating_add(1);
                        if idle_confirmations >= 2 {
                            is_idle = true;
                            active_confirmations = 0;
                            log::info!("Idle timeout reached; fading keyboard lighting");
                        }
                    } else {
                        idle_confirmations = 0;
                    }
                    set_status(
                        &status,
                        if is_idle {
                            "Dimming after inactivity"
                        } else {
                            "Idle dimming is ready"
                        },
                    );
                }
                Err(error) => {
                    let should_report = last_monitor_error
                        .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(8));
                    if should_report {
                        log::warn!("Could not read desktop idle time: {error}");
                        set_status(
                            &status,
                            &format!("Desktop idle detection unavailable: {error}"),
                        );
                        last_monitor_error = Some(now);
                    }
                }
            }
            next_poll = now + Duration::from_millis(500);
        }

        let target = if timeout_seconds > 0 && is_idle {
            0.0
        } else {
            base_brightness as f32
        };
        if target != transition_to {
            transition_from = current;
            transition_to = target;
            transition_started = now;
        }

        let progress = (now.duration_since(transition_started).as_secs_f32()
            / FADE_DURATION.as_secs_f32())
            .clamp(0.0, 1.0);
        current = transition_from + (transition_to - transition_from) * progress;
        transitioning.store(
            progress < 1.0 && (transition_to - transition_from).abs() > 0.5,
            Ordering::Relaxed,
        );
        let output = current.round().clamp(0.0, 255.0) as u8;
        if last_sent != Some(output) {
            if hardware.is_none() {
                match AcerControlDBus::new() {
                    Ok(bus) => hardware = Some(bus),
                    Err(error) => {
                        log::error!("Keyboard control D-Bus connection failed: {error}");
                        set_status(&status, &format!("Keyboard control unavailable: {error}"));
                        continue;
                    }
                }
            }
            let Some(bus) = hardware.as_ref() else {
                continue;
            };
            let result = bus.set_keyboard_brightness_transient(output);
            match result {
                Ok(()) => last_sent = Some(output),
                Err(error) => {
                    hardware = None;
                    log::error!("Keyboard brightness update failed: {error}");
                    set_status(&status, &format!("Could not fade keyboard lighting: {error}"));
                }
            }
        }
    }
}

fn set_status(status: &Mutex<String>, message: &str) {
    if let Ok(mut current) = status.lock() {
        if current.as_str() != message {
            *current = message.to_owned();
        }
    }
}

#[derive(Default)]
struct DesktopIdleMonitor {
    session: Option<Connection>,
    wayland: Option<Result<crate::wayland_idle::WaylandIdleMonitor, String>>,
    active_source: Option<&'static str>,
    kde_screensaver: Option<bool>,
    api_probe_logged: bool,
}

impl DesktopIdleMonitor {
    fn seconds_since_activity(&mut self) -> Result<u32, String> {
        if self.session.is_none() {
            self.session = Some(Connection::session().map_err(|error| error.to_string())?);
        }
        let Some(session) = self.session.clone() else {
            return Err("Desktop idle detection is unavailable".into());
        };

        let mut dbus_errors = Vec::new();
        for (service, path) in [
            (
                "org.freedesktop.ScreenSaver",
                "/org/freedesktop/ScreenSaver",
            ),
            ("org.freedesktop.ScreenSaver", "/ScreenSaver"),
            ("org.gnome.ScreenSaver", "/org/gnome/ScreenSaver"),
        ] {
            match Proxy::new(
                &session,
                service,
                path,
                "org.freedesktop.ScreenSaver",
            ) {
                Ok(proxy) => match proxy.call::<_, _, u32>("GetSessionIdleTime", &()) {
                    Ok(idle_seconds) => {
                        let is_kde = *self.kde_screensaver.get_or_insert_with(|| {
                            is_kde_screensaver(&session, path)
                        });
                        if is_kde {
                            self.log_source("KDE ScreenSaver.GetSessionIdleTime (milliseconds)");
                            self.log_dbus_probe_errors(&dbus_errors);
                            return Ok(idle_seconds / 1000);
                        }
                        self.log_source("org.freedesktop.ScreenSaver.GetSessionIdleTime");
                        self.log_dbus_probe_errors(&dbus_errors);
                        return Ok(idle_seconds);
                    }
                    Err(error) => dbus_errors.push(format!(
                        "{service} {path} GetSessionIdleTime: {error}"
                    )),
                },
                Err(error) => dbus_errors.push(format!("{service} {path}: {error}")),
            }
        }

        let mutter = Proxy::new(
            &session,
            "org.gnome.Mutter.IdleMonitor",
            "/org/gnome/Mutter/IdleMonitor/Core",
            "org.gnome.Mutter.IdleMonitor",
        );
        match mutter {
            Ok(mutter) => match mutter.call::<_, _, u64>("GetIdletime", &()) {
                Ok(idle_millis) => {
                    self.log_source("org.gnome.Mutter.IdleMonitor.GetIdletime");
                    self.log_dbus_probe_errors(&dbus_errors);
                    return Ok((idle_millis / 1000).min(u32::MAX as u64) as u32);
                }
                Err(error) => dbus_errors.push(format!(
                    "org.gnome.Mutter.IdleMonitor.GetIdletime: {error}"
                )),
            },
            Err(error) => dbus_errors.push(format!("Mutter idle monitor: {error}")),
        }

        self.log_dbus_probe_errors(&dbus_errors);

        let wayland_session = std::env::var("XDG_SESSION_TYPE")
            .is_ok_and(|session_type| session_type.eq_ignore_ascii_case("wayland"))
            || std::env::var_os("WAYLAND_DISPLAY").is_some();
        if wayland_session {
            if self.wayland.is_none() {
                log::info!("D-Bus idle counters unavailable; probing Wayland idle protocols");
                self.wayland = Some(crate::wayland_idle::WaylandIdleMonitor::new());
            }
            if self.wayland.as_ref().is_some_and(Result::is_ok) {
                self.log_source("Wayland idle notification");
            }
            if let Some(Ok(monitor)) = &self.wayland {
                return monitor.seconds_since_activity();
            }
            if let Some(Err(error)) = &self.wayland {
                return Err(format!(
                    "D-Bus idle APIs unavailable and Wayland idle detection failed: {error}"
                ));
            }
        }
        Err("no supported desktop idle-time API is available".into())
    }

    fn log_source(&mut self, source: &'static str) {
        if self.active_source != Some(source) {
            log::info!("Keyboard inactivity detection using {source}");
            self.active_source = Some(source);
        }
    }

    fn log_dbus_probe_errors(&mut self, errors: &[String]) {
        if !self.api_probe_logged {
            for error in errors {
                log::debug!("Idle API probe failed: {error}");
            }
            self.api_probe_logged = true;
        }
    }
}

fn is_kde_screensaver(session: &Connection, path: &str) -> bool {
    let desktop_is_kde = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .any(|desktop| {
            let desktop = desktop.to_ascii_lowercase();
            desktop.contains("kde") || desktop.contains("plasma")
        });
    if desktop_is_kde {
        return true;
    }
    Proxy::new(
        session,
        "org.freedesktop.ScreenSaver",
        path,
        "org.freedesktop.DBus.Introspectable",
    )
    .and_then(|proxy| proxy.call::<_, _, String>("Introspect", &()))
    .is_ok_and(|xml| xml.contains("<interface name=\"org.kde.screensaver\""))
}
