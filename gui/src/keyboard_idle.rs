use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use x11rb::connection::Connection as X11ConnectionTrait;
use x11rb::protocol::screensaver::ConnectionExt as ScreenSaverExt;

use crate::libacercontrol::dbus::AcerControlDBus;

const FADE_DURATION: Duration = Duration::from_millis(900);
const TICK: Duration = Duration::from_millis(50);

enum Command {
    SetTimeout(u32),
    SetBrightness(u8),
    SetKeepOffAfterTimeout(bool),
    Stop,
}

pub struct KeyboardIdleController {
    sender: mpsc::Sender<Command>,
    status: Arc<Mutex<String>>,
    transitioning: Arc<AtomicBool>,
    dimmed: Arc<AtomicBool>,
    kept_off_after_timeout: Arc<AtomicBool>,
}

impl KeyboardIdleController {
    pub fn new(timeout_seconds: u32, brightness: u8, keep_off_after_timeout: bool) -> Self {
        let (sender, receiver) = mpsc::channel();
        let status = Arc::new(Mutex::new("Idle dimming is off".to_owned()));
        let worker_status = Arc::clone(&status);
        let transitioning = Arc::new(AtomicBool::new(false));
        let worker_transitioning = Arc::clone(&transitioning);
        let dimmed = Arc::new(AtomicBool::new(false));
        let worker_dimmed = Arc::clone(&dimmed);
        let kept_off_after_timeout = Arc::new(AtomicBool::new(false));
        let worker_kept_off_after_timeout = Arc::clone(&kept_off_after_timeout);

        thread::spawn(move || {
            run_worker(
                receiver,
                worker_status,
                worker_transitioning,
                worker_dimmed,
                worker_kept_off_after_timeout,
                timeout_seconds,
                brightness,
                keep_off_after_timeout,
            );
        });

        Self {
            sender,
            status,
            transitioning,
            dimmed,
            kept_off_after_timeout,
        }
    }

    pub fn set_timeout(&self, seconds: u32) {
        let _ = self.sender.send(Command::SetTimeout(seconds));
    }

    pub fn set_brightness(&self, brightness: u8) {
        let _ = self.sender.send(Command::SetBrightness(brightness));
    }

    pub fn set_keep_off_after_timeout(&self, enabled: bool) {
        let _ = self.sender.send(Command::SetKeepOffAfterTimeout(enabled));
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

    pub fn is_kept_off_after_timeout(&self) -> bool {
        self.kept_off_after_timeout.load(Ordering::Relaxed)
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
    std::fs::write(&temporary, format!("{seconds}\n")).map_err(|error| error.to_string())?;
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

pub fn load_keep_off_after_timeout() -> bool {
    std::fs::read_to_string(keep_off_after_timeout_path())
        .ok()
        .is_some_and(|value| value.trim() == "true")
}

pub fn save_keep_off_after_timeout(enabled: bool) -> Result<(), String> {
    let path = keep_off_after_timeout_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, if enabled { "true\n" } else { "false\n" })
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
    // Keep the listener available so the hardware shortcut can open the app.
    let enabled = enabled || crate::hotkey::enabled();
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
        "[Desktop Entry]\nType=Application\nName=AcerCtl Background Service\nComment=Provide AcerCtl hotkeys, notifications, tray controls, keyboard effects, key remapping, and inactivity dimming\nExec=\"{escaped_executable}\" --background\nTerminal=false\nNoDisplay=true\n"
    );
    let temporary = entry.with_extension("desktop.tmp");
    std::fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    std::fs::rename(temporary, entry).map_err(|error| error.to_string())
}

fn settings_path() -> PathBuf {
    app_config_dir().join("keyboard-idle-timeout")
}

fn keep_off_after_timeout_path() -> PathBuf {
    app_config_dir().join("keyboard-idle-keep-off")
}

fn minimize_to_tray_path() -> PathBuf {
    app_config_dir().join("minimize-to-tray")
}

pub(crate) fn app_config_dir() -> PathBuf {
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
    kept_off_after_timeout: Arc<AtomicBool>,
    mut timeout_seconds: u32,
    mut base_brightness: u8,
    mut keep_off_after_timeout: bool,
) {
    let mut desktop_idle = DesktopIdleMonitor::default();
    let mut hardware: Option<AcerControlDBus> = None;
    let mut is_idle = false;
    let mut keep_off_latched = false;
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
        "Keyboard idle controller started (timeout={}s, session_type={})",
        timeout_seconds,
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into())
    );

    loop {
        match receiver.recv_timeout(TICK) {
            Ok(Command::SetTimeout(seconds)) => {
                timeout_seconds = seconds;
                if seconds == 0 {
                    is_idle = false;
                    keep_off_latched = false;
                    idle_confirmations = 0;
                    active_confirmations = 0;
                    set_status(&status, "Idle dimming is off");
                }
                log::info!("Keyboard inactivity timeout changed to {seconds}s");
                next_poll = Instant::now();
            }
            Ok(Command::SetBrightness(value)) => {
                base_brightness = value;
                keep_off_latched = false;
                last_sent = Some(value);
                current = value as f32;
                transition_from = current;
                transition_to = if is_idle { 0.0 } else { current };
                transition_started = Instant::now();
            }
            Ok(Command::SetKeepOffAfterTimeout(enabled)) => {
                keep_off_after_timeout = enabled;
                if !enabled {
                    keep_off_latched = false;
                } else if is_idle {
                    keep_off_latched = true;
                }
            }
            Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Some(bus) = hardware.as_ref() {
                    let brightness = if keep_off_latched { 0 } else { base_brightness };
                    let _ = bus.set_keyboard_brightness_transient(brightness);
                }
                break;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        let now = Instant::now();
        dimmed.store(timeout_seconds > 0 && is_idle, Ordering::Relaxed);
        kept_off_after_timeout.store(keep_off_latched, Ordering::Relaxed);
        if timeout_seconds > 0 && now >= next_poll {
            match desktop_idle.seconds_since_activity() {
                Ok(idle_seconds) => {
                    if is_idle {
                        if idle_seconds <= 1 {
                            active_confirmations = active_confirmations.saturating_add(1);
                            if active_confirmations >= 2 {
                                is_idle = false;
                                idle_confirmations = 0;
                                if keep_off_latched {
                                    log::info!(
                                        "User activity detected; keyboard lighting remains off"
                                    );
                                } else {
                                    log::info!(
                                        "User activity detected; restoring keyboard lighting"
                                    );
                                }
                            }
                        } else {
                            active_confirmations = 0;
                        }
                    } else if idle_seconds >= timeout_seconds {
                        idle_confirmations = idle_confirmations.saturating_add(1);
                        if idle_confirmations >= 2 {
                            is_idle = true;
                            keep_off_latched |= keep_off_after_timeout;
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
                        } else if keep_off_latched {
                            "Keyboard remains off after inactivity"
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

        let target = if (timeout_seconds > 0 && is_idle) || keep_off_latched {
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
                    set_status(
                        &status,
                        &format!("Could not fade keyboard lighting: {error}"),
                    );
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
    wayland: Option<Result<crate::wayland_idle::WaylandIdleMonitor, String>>,
    x11: Option<Result<X11IdleMonitor, String>>,
    active_source: Option<&'static str>,
}

impl DesktopIdleMonitor {
    fn seconds_since_activity(&mut self) -> Result<u32, String> {
        if is_wayland_session() {
            if self.wayland.is_none() {
                self.wayland = Some(crate::wayland_idle::WaylandIdleMonitor::new());
            }
            if self.wayland.as_ref().is_some_and(Result::is_ok) {
                self.log_source("Wayland ext-idle-notify-v1");
            }
            if let Some(Ok(monitor)) = &self.wayland {
                return monitor.seconds_since_activity();
            }
            if let Some(Err(error)) = &self.wayland {
                return Err(format!("Wayland idle detection failed: {error}"));
            }
        } else if std::env::var_os("DISPLAY").is_some() {
            if self.x11.is_none() {
                self.x11 = Some(X11IdleMonitor::new());
            }
            if self.x11.as_ref().is_some_and(Result::is_ok) {
                self.log_source("X11 ScreenSaver extension");
            }
            if let Some(Ok(monitor)) = &self.x11 {
                return monitor.seconds_since_activity();
            }
            if let Some(Err(error)) = &self.x11 {
                return Err(format!("X11 idle detection failed: {error}"));
            }
        }
        Err("no supported Wayland or X11 session was found".into())
    }

    fn log_source(&mut self, source: &'static str) {
        if self.active_source != Some(source) {
            log::info!("Keyboard inactivity detection using {source}");
            self.active_source = Some(source);
        }
    }
}

fn is_wayland_session() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var("XDG_SESSION_TYPE")
            .is_ok_and(|session_type| session_type.eq_ignore_ascii_case("wayland"))
}

struct X11IdleMonitor {
    connection: x11rb::rust_connection::RustConnection,
    root: u32,
}

impl X11IdleMonitor {
    fn new() -> Result<Self, String> {
        let (connection, screen_index) =
            x11rb::connect(None).map_err(|error| format!("Could not connect to X11: {error}"))?;
        let root = connection
            .setup()
            .roots
            .get(screen_index)
            .ok_or_else(|| "X11 server did not provide a screen".to_owned())?
            .root;
        Ok(Self { connection, root })
    }

    fn seconds_since_activity(&self) -> Result<u32, String> {
        let reply = self
            .connection
            .screensaver_query_info(self.root)
            .map_err(|error| format!("Could not query the X11 ScreenSaver extension: {error}"))?
            .reply()
            .map_err(|error| format!("Could not read the X11 ScreenSaver reply: {error}"))?;
        Ok(reply.ms_since_user_input / 1000)
    }
}
