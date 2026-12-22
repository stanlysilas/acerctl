mod app;
mod app_icon;
mod components;
mod about;
mod display_sync;
mod keyboard_effect;
mod keyboard_profiles;
mod keyboard_remap;
mod app_profiles;
mod instance;
mod keyboard_idle;
mod wayland_idle;
mod libacercontrol;
mod telemetry;
mod system_controls;
mod notifications;
mod maintainers;
mod tray;
mod tray_actions;
mod battery;
mod hotkey;

use iced::{Font, Size, Task};
use app::ControlCenter;

fn main() {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    if arguments
        .iter()
        .any(|argument| argument == "--support-report")
    {
        let report = about::AboutInfo::collect();
        if arguments.iter().any(|argument| argument == "--json") {
            println!("{}", report.diagnostic_report_json());
        } else {
            print!("{}", report.diagnostic_report());
        }
        return;
    }

    init_logging();
    let background_start = arguments.iter().any(|argument| argument == "--background");
    if background_start {
        let mut last_error = None;
        for attempt in 0..20 {
            match tray::run_background_service() {
                Ok(()) => return,
                Err(error) => {
                    last_error = Some(error);
                    if attempt < 19 {
                        std::thread::sleep(std::time::Duration::from_millis(500));
                    }
                }
            }
        }
        if let Some(error) = last_error {
            log::warn!("Could not start tray and idle service after retrying: {error}");
            notifications::notify_background_failure(
                "AcerCtl background service could not start",
                &error,
            );
            if keyboard_idle::load_timeout() > 0
                || keyboard_idle::load_minimize_to_tray()
                || system_controls::persistent_enabled()
                || keyboard_effect::load_settings().mode.is_active()
                || keyboard_remap::load_settings().enabled
                || keyboard_remap::test_session_active()
                || notifications::load_preferences().any_enabled()
                || hotkey::enabled()
            {
                let _ = instance::activate_or_launch_window();
            }
        }
        return;
    }

    match instance::ensure_single_instance(false) {
        Ok(true) => {}
        Ok(false) => return,
        Err(error) => {
            log::error!("Could not start single-instance handling: {error}");
            std::process::exit(1);
        }
    }

    let needs_background_service = keyboard_idle::load_timeout() > 0
        || keyboard_idle::load_minimize_to_tray()
        || system_controls::persistent_enabled()
        || keyboard_effect::load_settings().mode.is_active()
        || keyboard_remap::load_settings().enabled
        || keyboard_remap::test_session_active()
        || notifications::load_preferences().any_enabled()
        || hotkey::enabled();
    let background_ready = if needs_background_service {
        match instance::start_background_service() {
            Ok(()) => true,
            Err(error) => {
                log::warn!("Background tray service unavailable: {error}");
                false
            }
        }
    } else {
        false
    };

    let initial_page = instance::requested_page().unwrap_or(app::Page::Dashboard);

    let icon = app_icon::load().window_icon();
    let settings = iced::window::Settings {
        size: Size::new(1000.0, 720.0),
        min_size: Some(Size::new(640.0, 480.0)),
        icon,
        exit_on_close_request: false,
        platform_specific: iced::window::settings::PlatformSpecific {
            application_id: instance::APP_ID.to_owned(),
            ..Default::default()
        },
        ..Default::default()
    };
    let app = iced::application(
        move || {
            let startup_task = if initial_page == app::Page::Dashboard {
                Task::none()
            } else {
                Task::perform(async move { initial_page }, app::Message::Navigate)
            };
            (
                ControlCenter::new(background_ready, initial_page),
                startup_task,
            )
        },
        ControlCenter::update,
        ControlCenter::view,
    )
    .title("AcerCtl")
    .theme(ControlCenter::iced_theme)
    .subscription(ControlCenter::subscription)
    .font(include_bytes!("../resources/fonts/DM-Sans-Variable.ttf").as_slice())
    .font(include_bytes!("../resources/fonts/Inter-Variable.ttf").as_slice())
    .default_font(Font::with_name("DM Sans"))
    .window(settings);
    if let Err(error) = app.run() {
        log::error!("AcerCtl exited with an error: {error}");
        std::process::exit(1);
    }
}

fn init_logging() {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;

    const MAX_LOG_BYTES: u64 = 1_048_576;
    let state_dir = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|home| std::path::PathBuf::from(home).join(".local/state"))
        })
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let log_dir = state_dir.join("acerctl");
    let log_path = log_dir.join("acerctl.log");

    if std::fs::create_dir_all(&log_dir).is_ok() {
        let oversized = std::fs::metadata(&log_path)
            .map(|metadata| metadata.len() > MAX_LOG_BYTES)
            .unwrap_or(false);
        if oversized {
            let rotated = log_dir.join("acerctl.log.1");
            let _ = std::fs::remove_file(&rotated);
            if let Err(error) = std::fs::rename(&log_path, &rotated) {
                eprintln!("Could not rotate AcerCtl log: {error}");
            }
        }
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(&log_path)
        {
            Ok(file) => {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(
                    &log_path,
                    std::fs::Permissions::from_mode(0o600),
                );
                let mut builder = env_logger::Builder::from_env(
                    env_logger::Env::default().default_filter_or("acerctl=info"),
                );
                builder
                    .target(env_logger::Target::Pipe(Box::new(file)))
                    .format(|buffer, record| {
                        writeln!(
                            buffer,
                            "{} {:<5} [{}] {}",
                            buffer.timestamp_millis(),
                            record.level(),
                            record.target(),
                            record.args()
                        )
                    });
                if let Err(error) = builder.try_init() {
                    eprintln!("Could not initialize AcerCtl logging: {error}");
                } else {
                    log::info!("Writing AcerCtl diagnostics to {}", log_path.display());
                }
                return;
            }
            Err(error) => eprintln!("Could not open AcerCtl log {}: {error}", log_path.display()),
        }
    }

    let mut builder = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("acerctl=info"),
    );
    builder.init();
    log::warn!("Persistent logging unavailable; writing diagnostics to stderr");
}
