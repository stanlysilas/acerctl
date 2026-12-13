use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread;
use std::time::Duration;

pub const APP_ID: &str = "acerctl";
const BACKGROUND_SERVICE_PROTOCOL: &str = "keyboard-effects-v5";
const BACKGROUND_SERVICE_START_TIMEOUT: Duration = Duration::from_secs(2);
static ACTIVATE_REQUESTED: AtomicBool = AtomicBool::new(false);
static WINDOW_NAVIGATION_REQUESTED: AtomicU8 = AtomicU8::new(0);
static WINDOW_QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);
static RESTARTING_BACKGROUND_SERVICE: AtomicBool = AtomicBool::new(false);
static RESTART_QUIT_REQUEST_RECEIVED: AtomicBool = AtomicBool::new(false);
static BACKGROUND_ACTIVATE_REQUESTED: AtomicBool = AtomicBool::new(false);
static BACKGROUND_QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);

// Ensure one GUI process per logged-in user. A second launch asks the first
// instance to focus its window and exits immediately.
pub fn ensure_single_instance(background: bool) -> Result<bool, String> {
    let socket_path = socket_path(background)?;
    if let Some(parent) = socket_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create runtime directory: {error}"))?;
    }

    for attempt in 0..2 {
        match UnixListener::bind(&socket_path) {
            Ok(listener) => {
                #[cfg(unix)]
                std::fs::set_permissions(
                    &socket_path,
                    std::os::unix::fs::PermissionsExt::from_mode(0o600),
                )
                .map_err(|error| format!("Could not secure activation socket: {error}"))?;

                thread::Builder::new()
                    .name("app-activation-listener".into())
                    .spawn(move || {
                        for incoming in listener.incoming() {
                            match incoming {
                                Ok(mut stream) => {
                                    let mut command = String::new();
                                    let _ = std::io::Read::read_to_string(&mut stream, &mut command);
                                    match (background, command.trim()) {
                                        (true, "status") => {
                                            if let Err(error) = writeln!(
                                                stream,
                                                "{BACKGROUND_SERVICE_PROTOCOL}"
                                            ) {
                                                log::warn!("Could not answer background service status request: {error}");
                                            }
                                        }
                                        (true, "activate") => BACKGROUND_ACTIVATE_REQUESTED.store(true, Ordering::Release),
                                        (true, "quit") => BACKGROUND_QUIT_REQUESTED.store(true, Ordering::Release),
                                        (false, "activate") => ACTIVATE_REQUESTED.store(true, Ordering::Release),
                                        (false, command) if command.starts_with("navigate:") => {
                                            if let Some(page) = crate::app::Page::from_route_key(&command[9..]) {
                                                WINDOW_NAVIGATION_REQUESTED.store(page.route_code(), Ordering::Release);
                                                ACTIVATE_REQUESTED.store(true, Ordering::Release);
                                            }
                                        }
                                        (false, "quit") => {
                                            if RESTARTING_BACKGROUND_SERVICE.swap(false, Ordering::AcqRel) {
                                                RESTART_QUIT_REQUEST_RECEIVED.store(true, Ordering::Release);
                                            } else {
                                                WINDOW_QUIT_REQUESTED.store(true, Ordering::Release);
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                                Err(error) => log::warn!("Activation listener stopped: {error}"),
                            }
                        }
                    })
                    .map_err(|error| format!("Could not start activation listener: {error}"))?;

                return Ok(true);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
                match UnixStream::connect(&socket_path) {
                    Ok(mut stream) => {
                        if !background {
                            let command = requested_page()
                                .map(|page| format!("navigate:{}", page.route_key()))
                                .unwrap_or_else(|| "activate".to_owned());
                            stream
                                .write_all(format!("{command}\n").as_bytes())
                                .map_err(|error| {
                                    format!("Could not activate existing window: {error}")
                                })?;
                        }
                        return Ok(false);
                    }
                    Err(_) if attempt == 0 => {
                        // The previous process may have crashed and left its socket behind.
                        let _ = std::fs::remove_file(&socket_path);
                    }
                    Err(error) => {
                        return Err(format!("Another app instance may be starting: {error}"));
                    }
                }
            }
            Err(error) => return Err(format!("Could not create app activation socket: {error}")),
        }
    }

    Err("Could not establish the app activation socket.".into())
}

pub fn start_background_service() -> Result<(), String> {
    if background_service_protocol().as_deref() == Some(BACKGROUND_SERVICE_PROTOCOL) {
        return Ok(());
    }

    if background_socket_accepting() {
        // A service from an older AcerCtl build can own the shared socket while
        // silently ignoring keyboard-effect settings. Ask that per-user service
        // to exit before starting the version that understands them.
        RESTART_QUIT_REQUEST_RECEIVED.store(false, Ordering::Release);
        RESTARTING_BACKGROUND_SERVICE.store(true, Ordering::Release);
        if let Err(error) = connect_and_send(true, "quit") {
            RESTARTING_BACKGROUND_SERVICE.store(false, Ordering::Release);
            return Err(format!(
                "Could not restart the previous background service: {error}"
            ));
        }
        if !wait_for_background_service_to_stop(BACKGROUND_SERVICE_START_TIMEOUT)
            || !wait_for_restart_quit_request(BACKGROUND_SERVICE_START_TIMEOUT)
        {
            RESTARTING_BACKGROUND_SERVICE.store(false, Ordering::Release);
            RESTART_QUIT_REQUEST_RECEIVED.store(false, Ordering::Release);
            return Err(
                "An older AcerCtl background service is still running; quit it from the tray and try again."
                    .to_owned(),
            );
        }
        RESTART_QUIT_REQUEST_RECEIVED.store(false, Ordering::Release);
    }

    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut child = std::process::Command::new(executable)
        .arg("--background")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not start background service: {error}"))?;

    let deadline = std::time::Instant::now() + BACKGROUND_SERVICE_START_TIMEOUT;
    loop {
        if child
            .try_wait()
            .map_err(|error| error.to_string())?
            .is_some()
        {
            // Another process could have completed startup while this one exited.
            if background_service_protocol().as_deref() == Some(BACKGROUND_SERVICE_PROTOCOL) {
                return Ok(());
            }
            return Err("The tray and timeout background service could not start.".to_owned());
        }
        if background_service_protocol().as_deref() == Some(BACKGROUND_SERVICE_PROTOCOL) {
            return Ok(());
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err("The background service did not become ready in time.".to_owned())
}

pub fn activate_or_launch_window() -> Result<(), String> {
    if connect_and_send(false, "activate").is_ok() {
        return Ok(());
    }
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    std::process::Command::new(executable)
        .arg("--window")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not open AcerCtl: {error}"))
}

pub fn navigate_or_launch_page(page: crate::app::Page) -> Result<(), String> {
    if connect_and_send(false, &format!("navigate:{}", page.route_key())).is_ok() {
        return Ok(());
    }
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    std::process::Command::new(executable)
        .arg("--window")
        .arg(format!("--page={}", page.route_key()))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not open the AcerCtl {} page: {error}", page.title()))
}

pub(crate) fn requested_page() -> Option<crate::app::Page> {
    std::env::args().find_map(|argument| {
        argument
            .strip_prefix("--page=")
            .and_then(crate::app::Page::from_route_key)
    })
}

pub fn request_background_quit() {
    let _ = connect_and_send(true, "quit");
}

pub fn request_window_quit() {
    let _ = connect_and_send(false, "quit");
}

pub fn take_activation_request() -> bool {
    ACTIVATE_REQUESTED.swap(false, Ordering::AcqRel)
}

pub fn take_navigation_request() -> Option<crate::app::Page> {
    crate::app::Page::from_route_code(WINDOW_NAVIGATION_REQUESTED.swap(0, Ordering::AcqRel))
}

pub fn take_window_quit_request() -> bool {
    WINDOW_QUIT_REQUESTED.swap(false, Ordering::AcqRel)
}

pub fn take_background_activation_request() -> bool {
    BACKGROUND_ACTIVATE_REQUESTED.swap(false, Ordering::AcqRel)
}

pub fn take_background_quit_request() -> bool {
    BACKGROUND_QUIT_REQUESTED.swap(false, Ordering::AcqRel)
}

fn socket_path(background: bool) -> Result<PathBuf, String> {
    let suffix = if background { "background" } else { "window" };
    if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR") {
        return Ok(PathBuf::from(runtime_dir).join(format!("acer-control-center-{suffix}.sock")));
    }

    let uid = unsafe { libc::getuid() };
    let private_dir = std::env::temp_dir().join(format!("acer-control-center-{uid}"));
    std::fs::create_dir_all(&private_dir)
        .map_err(|error| format!("Could not create private runtime directory: {error}"))?;
    #[cfg(unix)]
    std::fs::set_permissions(
        &private_dir,
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .map_err(|error| format!("Could not secure private runtime directory: {error}"))?;
    Ok(private_dir.join(format!("acer-control-center-{suffix}.sock")))
}

fn connect_and_send(background: bool, command: &str) -> Result<(), String> {
    let path = socket_path(background)?;
    let mut stream = UnixStream::connect(path).map_err(|error| error.to_string())?;
    stream.write_all(format!("{command}\n").as_bytes()).map_err(|error| error.to_string())
}

fn background_service_protocol() -> Option<String> {
    let mut stream = UnixStream::connect(socket_path(true).ok()?).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(250)))
        .ok()?;
    stream.write_all(b"status\n").ok()?;
    stream.shutdown(Shutdown::Write).ok()?;

    let mut response = String::new();
    std::io::Read::read_to_string(&mut stream, &mut response).ok()?;
    response.lines().next().map(str::to_owned)
}

fn background_socket_accepting() -> bool {
    socket_path(true)
        .ok()
        .is_some_and(|path| UnixStream::connect(path).is_ok())
}

fn wait_for_background_service_to_stop(timeout: Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if !background_socket_accepting() {
            return true;
        }
        thread::sleep(Duration::from_millis(50));
    }
    !background_socket_accepting()
}

fn wait_for_restart_quit_request(timeout: Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if RESTART_QUIT_REQUEST_RECEIVED.load(Ordering::Acquire) {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    RESTART_QUIT_REQUEST_RECEIVED.load(Ordering::Acquire)
}
