use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use zbus::blocking::Connection;

use crate::{about, keyboard_idle, libacercontrol};

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const UPDATE_RETRY_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const TEMPERATURE_CHECK_INTERVAL: Duration = Duration::from_secs(5);
const TEMPERATURE_REARM_DELTA: i32 = 5;
const NOTIFICATION_TIMEOUT_MS: i32 = 10_000;
const TEST_NOTIFICATION_TIMEOUT_MS: i32 = 15_000;

// Keep one session-bus connection for the process lifetime because notification
// daemons may associate notification state with the sending bus connection.
static NOTIFICATION_CONNECTION: Mutex<Option<Connection>> = Mutex::new(None);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub(crate) background_failures: bool,
    pub(crate) cpu_temperature: bool,
    pub(crate) cpu_threshold_c: u8,
    pub(crate) gpu_temperature: bool,
    pub(crate) gpu_threshold_c: u8,
    pub(crate) updates: bool,
    pub(crate) tray_switch_results: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            background_failures: true,
            cpu_temperature: true,
            cpu_threshold_c: 95,
            gpu_temperature: true,
            gpu_threshold_c: 90,
            updates: true,
            tray_switch_results: true,
        }
    }
}

impl Preferences {
    fn normalize(mut self) -> Self {
        self.cpu_threshold_c = self.cpu_threshold_c.clamp(70, 105);
        self.gpu_threshold_c = self.gpu_threshold_c.clamp(70, 105);
        self
    }

    pub(crate) fn any_enabled(&self) -> bool {
        self.background_failures
            || self.cpu_temperature
            || self.gpu_temperature
            || self.updates
            || self.tray_switch_results
    }

    pub(crate) fn is_enabled(&self, kind: Kind) -> bool {
        match kind {
            Kind::BackgroundFailures => self.background_failures,
            Kind::CpuTemperature => self.cpu_temperature,
            Kind::GpuTemperature => self.gpu_temperature,
            Kind::Updates => self.updates,
            Kind::TraySwitchResults => self.tray_switch_results,
        }
    }

    pub(crate) fn set_enabled(&mut self, kind: Kind, enabled: bool) {
        match kind {
            Kind::BackgroundFailures => self.background_failures = enabled,
            Kind::CpuTemperature => self.cpu_temperature = enabled,
            Kind::GpuTemperature => self.gpu_temperature = enabled,
            Kind::Updates => self.updates = enabled,
            Kind::TraySwitchResults => self.tray_switch_results = enabled,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    BackgroundFailures,
    CpuTemperature,
    GpuTemperature,
    Updates,
    TraySwitchResults,
}

impl Kind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::BackgroundFailures => "background failure",
            Self::CpuTemperature => "Processor temperature",
            Self::GpuTemperature => "Graphics processor temperature",
            Self::Updates => "software update",
            Self::TraySwitchResults => "tray switch result",
        }
    }
}

pub(crate) fn send_test(kind: Kind) -> Result<(), String> {
    let preferences = load_preferences();
    let (summary, body) = match kind {
        Kind::BackgroundFailures => (
            "AcerCtl background alert test".to_owned(),
            "This is a test of background failure notifications.".to_owned(),
        ),
        Kind::CpuTemperature => (
            "AcerCtl processor temperature alert test".to_owned(),
            format!(
                "Test alert. Your processor temperature limit is {}°C.",
                preferences.cpu_threshold_c
            ),
        ),
        Kind::GpuTemperature => (
            "AcerCtl graphics processor temperature alert test".to_owned(),
            format!(
                "Test alert. Your graphics processor temperature limit is {}°C.",
                preferences.gpu_threshold_c
            ),
        ),
        Kind::Updates => (
            "AcerCtl update alert test".to_owned(),
            "This is a test. Update alerts are sent when a new release is found.".to_owned(),
        ),
        Kind::TraySwitchResults => (
            "AcerCtl tray switch test".to_owned(),
            "This is a test of preset and performance mode switch notifications.".to_owned(),
        ),
    };
    notify_with_timeout(&summary, &body, TEST_NOTIFICATION_TIMEOUT_MS)
}

pub(crate) fn load_preferences() -> Preferences {
    match std::fs::read_to_string(preferences_path()) {
        Ok(contents) => match serde_json::from_str::<Preferences>(&contents) {
            Ok(preferences) => preferences.normalize(),
            Err(error) => {
                log::warn!("Could not read desktop notification preferences: {error}");
                Preferences::default()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Preferences::default(),
        Err(error) => {
            log::warn!("Could not read desktop notification preferences: {error}");
            Preferences::default()
        }
    }
}

pub(crate) fn save_preferences(preferences: &Preferences) -> Result<(), String> {
    let path = preferences_path();
    write_json_atomically(&path, &preferences.clone().normalize())
}

pub(crate) fn notify(summary: &str, body: &str) -> Result<(), String> {
    notify_with_timeout(summary, body, NOTIFICATION_TIMEOUT_MS)
}

pub(crate) fn notify_tray_switch_result(category: &str, selection: &str, error: Option<&str>) {
    if !load_preferences().tray_switch_results {
        return;
    }

    let (summary, body) = match error {
        Some(error) => (
            format!("{category} switch failed"),
            format!("Could not apply ‘{selection}’: {error}"),
        ),
        None => (
            format!("{category} switched"),
            format!("‘{selection}’ was applied successfully."),
        ),
    };
    if let Err(error) = notify(&summary, &body) {
        log::warn!("Could not send the tray switch notification: {error}");
    }
}

fn notify_with_timeout(summary: &str, body: &str, timeout_ms: i32) -> Result<(), String> {
    let mut cached = NOTIFICATION_CONNECTION
        .lock()
        .map_err(|_| "The desktop notification connection is unavailable.".to_owned())?;
    if cached.is_none() {
        *cached =
            Some(Connection::session().map_err(|error| {
                format!("Could not connect to the desktop session bus: {error}")
            })?);
    }

    let actions: Vec<String> = Vec::new();
    let mut hints: std::collections::BTreeMap<String, zbus::zvariant::OwnedValue> =
        std::collections::BTreeMap::new();
    hints.insert(
        "desktop-entry".to_owned(),
        zbus::zvariant::Str::from(crate::instance::APP_ID).into(),
    );

    let result = (|| {
        let connection = cached
            .as_ref()
            .expect("notification connection initialized");
        let response = connection.call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "AcerCtl",
                0_u32,
                crate::app_icon::load().name(),
                summary,
                body,
                actions,
                hints,
                timeout_ms,
            ),
        )?;
        response.body().deserialize::<u32>()?;
        Ok(())
    })();

    if result.is_err() {
        // Drop the cached connection so the next attempt reconnects.
        *cached = None;
    }
    result.map_err(|error: zbus::Error| format!("Could not send a desktop notification: {error}"))
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct DeliveryState {
    last_update_check_unix: Option<u64>,
    last_notified_release: Option<String>,
    cpu_over_limit: bool,
    gpu_over_limit: bool,
    last_background_failure_summary: Option<String>,
    last_background_failure_unix: Option<u64>,
}

pub(crate) struct Monitor {
    state: DeliveryState,
    last_temperature_check: Instant,
    update_sender: mpsc::Sender<Result<about::LatestRelease, String>>,
    update_receiver: mpsc::Receiver<Result<about::LatestRelease, String>>,
    update_check_in_flight: bool,
    manual_update_check: bool,
}

impl Monitor {
    pub(crate) fn new() -> Self {
        let (update_sender, update_receiver) = mpsc::channel();
        Self {
            state: load_delivery_state(),
            last_temperature_check: Instant::now() - TEMPERATURE_CHECK_INTERVAL,
            update_sender,
            update_receiver,
            update_check_in_flight: false,
            manual_update_check: false,
        }
    }

    pub(crate) fn tick(&mut self) {
        let preferences = load_preferences();
        if self.last_temperature_check.elapsed() >= TEMPERATURE_CHECK_INTERVAL {
            self.check_temperatures(&preferences);
            self.last_temperature_check = Instant::now();
        }
        self.receive_update_result(&preferences);
        self.start_update_check(false, &preferences);
    }

    pub(crate) fn request_update_check(&mut self) {
        self.manual_update_check = true;
        self.start_update_check(true, &load_preferences());
    }

    fn check_temperatures(&mut self, preferences: &Preferences) {
        let daemon = libacercontrol::dbus::AcerControlDBus::new().ok();
        let read =
            |from_daemon: fn(&libacercontrol::dbus::AcerControlDBus) -> Result<i32, String>,
             from_library: fn() -> Result<i32, String>| {
                daemon
                    .as_ref()
                    .and_then(|bus| from_daemon(bus).ok())
                    .or_else(|| from_library().ok())
            };
        let cpu = read(
            libacercontrol::dbus::AcerControlDBus::cpu_temperature,
            libacercontrol::telemetry::cpu_temperature,
        );
        let gpu = read(
            libacercontrol::dbus::AcerControlDBus::gpu_temperature,
            libacercontrol::telemetry::gpu_temperature,
        );
        let mut changed = false;

        update_temperature_latch(
            &mut self.state.cpu_over_limit,
            preferences.cpu_temperature,
            cpu,
            i32::from(preferences.cpu_threshold_c),
            "Processor temperature is high",
            &mut changed,
        );
        update_temperature_latch(
            &mut self.state.gpu_over_limit,
            preferences.gpu_temperature,
            gpu,
            i32::from(preferences.gpu_threshold_c),
            "Graphics processor temperature is high",
            &mut changed,
        );

        if changed {
            if let Err(error) = save_delivery_state(&self.state) {
                log::warn!("Could not save desktop notification state: {error}");
            }
        }
    }

    fn start_update_check(&mut self, force: bool, preferences: &Preferences) {
        if self.update_check_in_flight || (!force && !preferences.updates) {
            return;
        }
        let now = unix_seconds();
        let interval = UPDATE_CHECK_INTERVAL.as_secs();
        if !force
            && self
                .state
                .last_update_check_unix
                .is_some_and(|last| now.saturating_sub(last) < interval)
        {
            return;
        }

        self.state.last_update_check_unix = Some(now);
        if let Err(error) = save_delivery_state(&self.state) {
            log::warn!("Could not save the desktop update check time: {error}");
        }

        let sender = self.update_sender.clone();
        self.update_check_in_flight = true;
        std::thread::spawn(move || {
            let _ = sender.send(about::check_latest_release());
        });
    }

    fn receive_update_result(&mut self, preferences: &Preferences) {
        let Ok(result) = self.update_receiver.try_recv() else {
            return;
        };
        self.update_check_in_flight = false;
        let manual = std::mem::take(&mut self.manual_update_check);

        let release = match result {
            Ok(release) => release,
            Err(error) => {
                log::debug!("Background update check failed: {error}");
                if manual {
                    notify_manual_update_result("AcerCtl update check failed", &error);
                }
                self.retry_update_soon();
                return;
            }
        };
        let current = env!("CARGO_PKG_VERSION");
        match about::compare_versions(current, &release.tag_name) {
            Some(std::cmp::Ordering::Less) => {
                let already_notified =
                    self.state.last_notified_release.as_deref() == Some(release.tag_name.as_str());
                if !manual && (!preferences.updates || already_notified) {
                    return;
                }

                let body = if manual {
                    format!(
                        "Version {} is available. Download and install it from the AcerCtl Releases page when convenient.",
                        release.tag_name
                    )
                } else {
                    format!(
                        "AcerCtl {} is available. Open Settings and choose Check for updates to view the release and downloads.",
                        release.tag_name
                    )
                };
                match notify("AcerCtl update available", &body) {
                    Ok(()) => {
                        self.state.last_notified_release = Some(release.tag_name);
                        if let Err(error) = save_delivery_state(&self.state) {
                            log::warn!("Could not save the notified AcerCtl release: {error}");
                        }
                    }
                    Err(error) => {
                        log::warn!("Could not notify about the AcerCtl update: {error}");
                        self.retry_update_soon();
                    }
                }
            }
            Some(std::cmp::Ordering::Equal) if manual => {
                notify_manual_update_result(
                    "AcerCtl is up to date",
                    &format!("You are running {current}, the latest published release."),
                );
            }
            Some(std::cmp::Ordering::Greater) if manual => {
                notify_manual_update_result(
                    "AcerCtl is up to date",
                    &format!(
                        "You are running {current}, newer than the latest published release ({}).",
                        release.tag_name
                    ),
                );
            }
            None if manual => {
                notify_manual_update_result(
                    "Latest AcerCtl release found",
                    &format!(
                        "Found release {} but could not compare it with installed version {current}.",
                        release.tag_name
                    ),
                );
            }
            Some(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater) | None => {}
        }
    }

    fn retry_update_soon(&mut self) {
        self.state.last_update_check_unix = Some(
            unix_seconds().saturating_sub(
                UPDATE_CHECK_INTERVAL
                    .as_secs()
                    .saturating_sub(UPDATE_RETRY_INTERVAL.as_secs()),
            ),
        );
        if let Err(error) = save_delivery_state(&self.state) {
            log::warn!("Could not schedule the next background update check: {error}");
        }
    }
}

fn notify_manual_update_result(summary: &str, body: &str) {
    if let Err(error) = notify(summary, body) {
        log::warn!("Could not show the manual AcerCtl update result: {error}");
    }
}

fn update_temperature_latch(
    active: &mut bool,
    enabled: bool,
    temperature: Option<i32>,
    threshold: i32,
    title: &str,
    changed: &mut bool,
) {
    if !enabled {
        if *active {
            *active = false;
            *changed = true;
        }
        return;
    }

    let Some(temperature) = temperature else {
        return;
    };
    if !*active && temperature >= threshold {
        let body = format!("Current reading: {temperature}°C; alert limit: {threshold}°C.");
        if let Err(error) = notify(title, &body) {
            log::warn!("Could not send a temperature alert: {error}");
        }
        *active = true;
        *changed = true;
    } else if *active && temperature <= threshold - TEMPERATURE_REARM_DELTA {
        *active = false;
        *changed = true;
    }
}

pub(crate) fn notify_background_failure(summary: &str, body: &str) {
    if !load_preferences().background_failures {
        return;
    }
    let mut state = load_delivery_state();
    if state.last_background_failure_summary.as_deref() == Some(summary)
        && state
            .last_background_failure_unix
            .is_some_and(|last| unix_seconds().saturating_sub(last) < 15 * 60)
    {
        return;
    }
    match notify(summary, body) {
        Ok(()) => {
            state.last_background_failure_summary = Some(summary.to_owned());
            state.last_background_failure_unix = Some(unix_seconds());
            if let Err(error) = save_delivery_state(&state) {
                log::warn!("Could not save background notification state: {error}");
            }
        }
        Err(error) => log::warn!("Could not send a background failure notification: {error}"),
    }
}

fn load_delivery_state() -> DeliveryState {
    match std::fs::read_to_string(state_path()) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_else(|error| {
            log::warn!("Could not read desktop notification delivery state: {error}");
            DeliveryState::default()
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => DeliveryState::default(),
        Err(error) => {
            log::warn!("Could not read desktop notification delivery state: {error}");
            DeliveryState::default()
        }
    }
}

fn save_delivery_state(state: &DeliveryState) -> Result<(), String> {
    write_json_atomically(&state_path(), state)
}

fn write_json_atomically<T: Serialize>(path: &PathBuf, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("json.tmp");
    let contents = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    std::fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

fn preferences_path() -> PathBuf {
    keyboard_idle::app_config_dir().join("notifications.json")
}

fn state_path() -> PathBuf {
    keyboard_idle::app_config_dir().join("notification-state.json")
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
