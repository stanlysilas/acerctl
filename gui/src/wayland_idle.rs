//! Wayland idle-notification fallback for compositors that do not expose an
//! idle-time counter over D-Bus (notably KWin on Plasma Wayland).

use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1, ext_idle_notifier_v1,
};
use wayland_protocols_plasma::idle::client::{org_kde_kwin_idle, org_kde_kwin_idle_timeout};

type IdleState = Arc<Mutex<Option<Instant>>>;

pub struct WaylandIdleMonitor {
    state: IdleState,
    error: Arc<Mutex<Option<String>>>,
    ready: Arc<AtomicBool>,
    stop: mpsc::Sender<()>,
}

impl WaylandIdleMonitor {
    pub fn new() -> Result<Self, String> {
        let state = Arc::new(Mutex::new(None));
        let worker_state = Arc::clone(&state);
        let error = Arc::new(Mutex::new(None));
        let worker_error = Arc::clone(&error);
        let ready = Arc::new(AtomicBool::new(false));
        let worker_ready = Arc::clone(&ready);
        let (stop, stop_rx) = mpsc::channel();
        thread::Builder::new()
            .name("acerctl-wayland-idle".into())
            .spawn(move || {
                if let Err(message) = run_wayland_monitor(worker_state, worker_ready, stop_rx) {
                    log::warn!("Wayland idle monitor stopped: {message}");
                    if let Ok(mut error) = worker_error.lock() {
                        *error = Some(message);
                    }
                }
            })
            .map_err(|error| format!("Could not start Wayland idle monitor: {error}"))?;
        Ok(Self {
            state,
            error,
            ready,
            stop,
        })
    }

    pub fn seconds_since_activity(&self) -> Result<u32, String> {
        if let Some(error) = self
            .error
            .lock()
            .map_err(|_| "Wayland idle monitor error state is unavailable".to_owned())?
            .clone()
        {
            return Err(error);
        }
        if !self.ready.load(Ordering::Relaxed) {
            return Err("Wayland idle monitor is initializing".into());
        }
        let idle_since = *self
            .state
            .lock()
            .map_err(|_| "Wayland idle monitor state is unavailable".to_owned())?;
        Ok(idle_since
            .map(|since| since.elapsed().as_secs().min(u32::MAX as u64) as u32)
            .unwrap_or(0))
    }
}

impl Drop for WaylandIdleMonitor {
    fn drop(&mut self) {
        let _ = self.stop.send(());
    }
}

enum Notification {
    Standard(ext_idle_notification_v1::ExtIdleNotificationV1),
    Plasma(org_kde_kwin_idle_timeout::OrgKdeKwinIdleTimeout),
}

struct State {
    _seat: wl_seat::WlSeat,
    notification: Option<Notification>,
    idle_since: IdleState,
}

impl Dispatch<wl_registry::WlRegistry, wayland_client::globals::GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &wayland_client::globals::GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

fn mark_idle(state: &mut State) {
    if let Ok(mut idle_since) = state.idle_since.lock() {
        let now = Instant::now();
        *idle_since = Some(now.checked_sub(Duration::from_secs(1)).unwrap_or(now));
    }
}

fn mark_active(state: &mut State) {
    if let Ok(mut idle_since) = state.idle_since.lock() {
        *idle_since = None;
    }
}

impl Dispatch<ext_idle_notification_v1::ExtIdleNotificationV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ext_idle_notification_v1::ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_idle_notification_v1::Event::Idled => mark_idle(state),
            ext_idle_notification_v1::Event::Resumed => mark_active(state),
            _ => {}
        }
    }
}

impl Dispatch<org_kde_kwin_idle_timeout::OrgKdeKwinIdleTimeout, ()> for State {
    fn event(
        state: &mut Self,
        _: &org_kde_kwin_idle_timeout::OrgKdeKwinIdleTimeout,
        event: org_kde_kwin_idle_timeout::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            org_kde_kwin_idle_timeout::Event::Idle => mark_idle(state),
            org_kde_kwin_idle_timeout::Event::Resumed => mark_active(state),
            _ => {}
        }
    }
}

delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: ext_idle_notifier_v1::ExtIdleNotifierV1);
delegate_noop!(State: org_kde_kwin_idle::OrgKdeKwinIdle);

fn run_wayland_monitor(
    idle_since: IdleState,
    ready: Arc<AtomicBool>,
    stop: mpsc::Receiver<()>,
) -> Result<(), String> {
    let connection = Connection::connect_to_env().map_err(|error| error.to_string())?;
    let (globals, mut queue) = registry_queue_init::<State>(&connection)
        .map_err(|error| format!("Could not read Wayland compositor globals: {error}"))?;
    let handle = queue.handle();
    let seat = globals
        .bind::<wl_seat::WlSeat, _, _>(&handle, 1..=9, ())
        .map_err(|error| format!("Wayland compositor has no usable input seat: {error}"))?;
    let mut state = State {
        _seat: seat.clone(),
        notification: None,
        idle_since,
    };

    if let Ok(notifier) =
        globals.bind::<ext_idle_notifier_v1::ExtIdleNotifierV1, _, _>(&handle, 1..=2, ())
    {
        let notification = if notifier.version() >= 2 {
            notifier.get_input_idle_notification(1_000, &seat, &handle, ())
        } else {
            notifier.get_idle_notification(1_000, &seat, &handle, ())
        };
        state.notification = Some(Notification::Standard(notification));
        log::info!("Using Wayland ext-idle-notify-v1 idle detection");
    } else if let Ok(idle) =
        globals.bind::<org_kde_kwin_idle::OrgKdeKwinIdle, _, _>(&handle, 1..=1, ())
    {
        let notification = idle.get_idle_timeout(&seat, 1_000, &handle, ());
        state.notification = Some(Notification::Plasma(notification));
        log::info!("Using KWin org_kde_kwin_idle detection");
    } else {
        return Err("compositor offers neither ext-idle-notify-v1 nor KWin idle protocol".into());
    }

    queue
        .roundtrip(&mut state)
        .map_err(|error| format!("Wayland idle monitor initialization failed: {error}"))?;
    ready.store(true, Ordering::Relaxed);

    loop {
        if stop.try_recv().is_ok() {
            break;
        }
        queue
            .dispatch_pending(&mut state)
            .map_err(|error| format!("Wayland idle event dispatch failed: {error}"))?;
        queue.flush().map_err(|error| error.to_string())?;
        let guard = loop {
            if let Some(guard) = queue.prepare_read() {
                break guard;
            }
            queue
                .dispatch_pending(&mut state)
                .map_err(|error| format!("Wayland idle event dispatch failed: {error}"))?;
        };
        let mut poll_fd = libc::pollfd {
            fd: guard.connection_fd().as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let result = unsafe { libc::poll(&mut poll_fd, 1, 250) };
        if result < 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        if poll_fd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
            return Err("Wayland compositor connection closed".into());
        }
        if result > 0 && poll_fd.revents & libc::POLLIN != 0 {
            guard.read().map_err(|error| error.to_string())?;
        }
    }

    if let Some(notification) = state.notification.take() {
        match notification {
            Notification::Standard(notification) => notification.destroy(),
            Notification::Plasma(notification) => notification.release(),
        }
    }
    Ok(())
}
