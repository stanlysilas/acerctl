use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::{Duration, Instant};

use crate::{
    app::Page,
    app_profiles, instance,
    keyboard_effect::{self, BackgroundController},
    keyboard_idle, keyboard_remap,
    libacercontrol::dbus::AcerControlDBus,
    system_controls,
};
use ksni::blocking::{Handle, TrayMethods};
use ksni::{Icon, MenuItem, OfflineReason, Tray};

static ACTIVATE_REQUESTED: AtomicBool = AtomicBool::new(false);
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);
static UPDATE_CHECK_REQUESTED: AtomicBool = AtomicBool::new(false);
static WATCHER_STATE: AtomicU8 = AtomicU8::new(0);

const WATCHER_UNKNOWN: u8 = 0;
const WATCHER_ONLINE: u8 = 1;
const WATCHER_OFFLINE: u8 = 2;
const TRAY_STARTUP_GRACE: Duration = Duration::from_secs(20);

#[derive(Debug)]
struct ControlCenterTray {
    performance_modes: Vec<(u8, String)>,
}

impl Tray for ControlCenterTray {
    fn id(&self) -> String {
        "acerctl".to_owned()
    }

    fn title(&self) -> String {
        "AcerCtl".to_owned()
    }

    fn icon_name(&self) -> String {
        // The default AcerCtl mark is black and white. Keep the tray distinct
        // from the selectable color icons used by the app window and launcher.
        "acerctl".to_owned()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let Ok(image) = image::load_from_memory(include_bytes!("../resources/icons/acerctl.png"))
        else {
            return Vec::new();
        };
        let rgba = image
            .resize_exact(64, 64, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let mut argb = Vec::with_capacity((64 * 64 * 4) as usize);
        for pixel in rgba.pixels() {
            let [red, green, blue, alpha] = pixel.0;
            argb.extend_from_slice(&[alpha, red, green, blue]);
        }
        vec![Icon {
            width: 64,
            height: 64,
            data: argb,
        }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        ACTIVATE_REQUESTED.store(true, Ordering::Release);
    }

    fn watcher_online(&self) {
        WATCHER_STATE.store(WATCHER_ONLINE, Ordering::Release);
    }

    fn watcher_offline(&self, _reason: OfflineReason) -> bool {
        WATCHER_STATE.store(WATCHER_OFFLINE, Ordering::Release);
        true
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        use ksni::menu::{StandardItem, SubMenu};

        let mut items = vec![
            StandardItem {
                label: "Open AcerCtl".to_owned(),
                icon_name: "acerctl".to_owned(),
                activate: Box::new(|_| {
                    ACTIVATE_REQUESTED.store(true, Ordering::Release);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
        ];

        items.push(page_menu_item(
            "Dashboard",
            Page::Dashboard,
            "view-app-grid-symbolic",
        ));
        let source = app_profiles::load_tray_preset_source();
        items.push(
            SubMenu {
                label: "Presets".to_owned(),
                icon_name: "document-properties-symbolic".to_owned(),
                submenu: preset_menu_items(source),
                ..Default::default()
            }
            .into(),
        );

        for (label, page, icon_name) in [
            ("Cooling", Page::Cooling, "weather-windy-symbolic"),
            (
                "Keyboard lighting",
                Page::Keyboard,
                "input-keyboard-symbolic",
            ),
            (
                "System controls",
                Page::System,
                "preferences-system-symbolic",
            ),
            ("Battery", Page::Battery, "battery-symbolic"),
            ("Settings", Page::Settings, "emblem-system-symbolic"),
        ] {
            items.push(page_menu_item(label, page, icon_name));
        }
        if !self.performance_modes.is_empty() {
            items.push(
                SubMenu {
                    label: "Performance".to_owned(),
                    icon_name: "chart-line-symbolic".to_owned(),
                    submenu: performance_menu_items(&self.performance_modes),
                    ..Default::default()
                }
                .into(),
            );
        }

        items.extend([
            MenuItem::Separator,
            StandardItem {
                label: "Check for updates".to_owned(),
                icon_name: "view-refresh-symbolic".to_owned(),
                activate: Box::new(|_| {
                    UPDATE_CHECK_REQUESTED.store(true, Ordering::Release);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".to_owned(),
                icon_name: "application-exit-symbolic".to_owned(),
                activate: Box::new(|_| {
                    QUIT_REQUESTED.store(true, Ordering::Release);
                }),
                ..Default::default()
            }
            .into(),
        ]);
        items
    }
}

fn page_menu_item(
    label: &'static str,
    page: Page,
    icon_name: &'static str,
) -> MenuItem<ControlCenterTray> {
    use ksni::menu::StandardItem;

    StandardItem {
        label: label.to_owned(),
        icon_name: icon_name.to_owned(),
        activate: Box::new(move |_| {
            if let Err(error) = instance::navigate_or_launch_page(page) {
                log::warn!("Could not open the AcerCtl {label} page from the tray: {error}");
            }
        }),
        ..Default::default()
    }
    .into()
}

fn preset_menu_items(source: app_profiles::TrayPresetSource) -> Vec<MenuItem<ControlCenterTray>> {
    use ksni::menu::StandardItem;

    let mut items = Vec::new();
    match source {
        app_profiles::TrayPresetSource::Saved => match app_profiles::load_presets() {
            Ok(presets) if !presets.is_empty() => {
                for preset in presets {
                    let name = preset.name;
                    items.push(tray_preset_menu_item(
                        name.clone(),
                        instance::TrayPresetRequest::Saved(name),
                    ));
                }
            }
            Ok(_) => items.push(
                StandardItem {
                    label: "No saved presets".to_owned(),
                    enabled: false,
                    ..Default::default()
                }
                .into(),
            ),
            Err(error) => {
                log::warn!("Could not load saved presets for the tray menu: {error}");
                items.push(
                    StandardItem {
                        label: "Saved presets unavailable".to_owned(),
                        enabled: false,
                        ..Default::default()
                    }
                    .into(),
                );
            }
        },
        app_profiles::TrayPresetSource::ReadyToUse => {
            for preset in app_profiles::BuiltInPreset::ALL {
                items.push(tray_preset_menu_item(
                    preset.to_string(),
                    instance::TrayPresetRequest::BuiltIn(preset),
                ));
            }
        }
    }
    items.push(MenuItem::Separator);
    items.push(page_menu_item(
        "Manage presets…",
        Page::Profiles,
        "document-properties-symbolic",
    ));
    items
}

fn tray_preset_menu_item(
    label: String,
    request: instance::TrayPresetRequest,
) -> MenuItem<ControlCenterTray> {
    use ksni::menu::StandardItem;

    StandardItem {
        label,
        icon_name: "document-properties-symbolic".to_owned(),
        activate: Box::new(move |_| {
            if let Err(error) = instance::apply_tray_preset(request.clone()) {
                log::warn!("Could not apply the selected preset from the tray: {error}");
                let label = match &request {
                    instance::TrayPresetRequest::Saved(name) => name.clone(),
                    instance::TrayPresetRequest::BuiltIn(preset) => preset.to_string(),
                };
                crate::notifications::notify_tray_switch_result("Preset", &label, Some(&error));
            }
        }),
        ..Default::default()
    }
    .into()
}

fn performance_menu_items(modes: &[(u8, String)]) -> Vec<MenuItem<ControlCenterTray>> {
    use ksni::menu::StandardItem;

    let mut items = modes
        .iter()
        .map(|(mode, label)| {
            let mode = *mode;
            let label = label.clone();
            StandardItem {
                label: label.clone(),
                icon_name: "preferences-system-performance-symbolic".to_owned(),
                activate: Box::new(move |_| {
                    if let Err(error) = instance::apply_tray_performance(mode) {
                        log::warn!(
                            "Could not queue performance mode ‘{label}’ from the tray: {error}"
                        );
                        crate::notifications::notify_tray_switch_result(
                            "Performance mode",
                            &label,
                            Some(&error),
                        );
                    }
                }),
                ..Default::default()
            }
            .into()
        })
        .collect::<Vec<_>>();
    items.push(MenuItem::Separator);
    items.push(page_menu_item(
        "Open Performance…",
        Page::Performance,
        "chart-line-symbolic",
    ));
    items
}

pub struct TrayController {
    _handle: Handle<ControlCenterTray>,
}

impl TrayController {
    pub fn start(performance_modes: Vec<(u8, String)>) -> Result<Self, String> {
        WATCHER_STATE.store(WATCHER_UNKNOWN, Ordering::Release);
        // The background service can start before the desktop publishes
        // its standard StatusNotifierWatcher. Let ksni register when the
        // watcher appears instead of reporting this startup race.
        let handle = ControlCenterTray { performance_modes }
            .assume_sni_available(true)
            .spawn()
            .map_err(|error| format!("Could not create system tray icon: {error}"))?;
        let _ = WATCHER_STATE.compare_exchange(
            WATCHER_UNKNOWN,
            WATCHER_ONLINE,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        Ok(Self { _handle: handle })
    }

    fn refresh(&self) {
        let performance_modes = crate::tray_actions::available_performance_modes();
        let _ = self
            ._handle
            .update(|tray| tray.performance_modes = performance_modes);
    }
}

pub fn watcher_available() -> bool {
    WATCHER_STATE.load(Ordering::Acquire) == WATCHER_ONLINE
}

pub fn run_background_service() -> Result<(), String> {
    // Claim the background-service socket before attempting optional tray setup.
    // Tray startup can be slow or unavailable in development sessions; delaying
    // readiness here makes the GUI abandon a service that could still monitor
    // and deliver notifications.
    if !instance::ensure_single_instance(true)? {
        return Ok(());
    }

    if let Err(error) = crate::hotkey::start_listener() {
        log::warn!("Could not start the AcerCtl keyboard shortcut listener: {error}");
        crate::notifications::notify_background_failure(
            "AcerCtl keyboard shortcut is unavailable",
            &error,
        );
    }

    let mut tray: Option<TrayController> = None;

    let hardware_capabilities = AcerControlDBus::new()
        .and_then(|bus| bus.hardware_capabilities())
        .unwrap_or_default();
    let has_rgb_keyboard = hardware_capabilities.rgb_keyboard;
    let allow_acer_switches = hardware_capabilities.system_switches;
    if system_controls::persistent_enabled() {
        if let Err(error) = system_controls::apply_persistent(allow_acer_switches) {
            log::warn!("Could not restore saved system controls: {error}");
            crate::notifications::notify_background_failure(
                "System controls could not be restored",
                &error,
            );
        }
    }

    let key_remap_settings = keyboard_remap::load_settings();
    if key_remap_settings.enabled {
        let targets = if key_remap_settings.disable_source {
            Ok(Vec::new())
        } else {
            keyboard_remap::parse_target_chord(&key_remap_settings.target_chord)
        };
        match targets.and_then(|targets| {
            AcerControlDBus::new()?.activate_key_remap(key_remap_settings.source_key, &targets)
        }) {
            Ok(()) => log::info!("Saved software key mapping was restored"),
            Err(error) => {
                log::warn!("Could not restore the saved software key mapping: {error}");
                crate::notifications::notify_background_failure(
                    "Software key remapping could not start",
                    &error,
                );
            }
        }
    }

    let initial_brightness = if has_rgb_keyboard {
        AcerControlDBus::new()
            .and_then(|bus| bus.keyboard_brightness())
            .unwrap_or(128)
    } else {
        128
    };
    let initial_timeout = keyboard_idle::load_timeout();
    let initial_keep_off_after_timeout = keyboard_idle::load_keep_off_after_timeout();
    let idle = has_rgb_keyboard.then(|| {
        keyboard_idle::KeyboardIdleController::new(
            initial_timeout,
            initial_brightness,
            initial_keep_off_after_timeout,
        )
    });
    let mut effects = BackgroundController::new();
    let mut last_timeout = initial_timeout;
    let mut last_keep_off_after_timeout = initial_keep_off_after_timeout;
    let mut last_brightness = initial_brightness;
    let mut next_brightness_poll = Instant::now();
    let mut last_effect_failure: Option<String> = None;
    let mut last_brightness_failure: Option<String> = None;
    let mut tray_failure_notified = false;
    let mut tray_unavailable_since: Option<Instant> = None;
    let mut notifications = crate::notifications::Monitor::new();
    let mut next_key_remap_keepalive = Instant::now();
    let mut last_key_remap_failure: Option<String> = None;
    let mut next_lifecycle_check = Instant::now();
    let mut no_background_requirements_since: Option<Instant> = None;

    loop {
        for action in instance::take_background_tray_actions() {
            let (category, selection, result) =
                crate::tray_actions::apply(action, &mut effects, idle.as_ref());
            match &result {
                Ok(()) => log::info!("Tray {category} ‘{selection}’ applied successfully"),
                Err(error) => log::warn!("Could not apply tray {category} ‘{selection}’: {error}"),
            }
            crate::notifications::notify_tray_switch_result(
                &category,
                &selection,
                result.as_ref().err().map(String::as_str),
            );
            if let Some(controller) = tray.as_ref() {
                controller.refresh();
            }
        }

        if instance::take_background_tray_menu_refresh_request()
            && let Some(controller) = tray.as_ref()
        {
            controller.refresh();
        }

        if instance::take_background_activation_request() || take_activation_request() {
            if let Err(error) = instance::activate_or_launch_window() {
                log::warn!("Could not activate the main window: {error}");
            }
        }
        if instance::take_background_quit_request() || take_quit_request() {
            instance::request_window_quit();
            if has_rgb_keyboard {
                effects.shutdown();
            }
            if let Ok(bus) = AcerControlDBus::new() {
                let _ = bus.stop_key_remap();
            }
            break;
        }

        if Instant::now() >= next_lifecycle_check {
            next_lifecycle_check = Instant::now() + Duration::from_secs(1);
            if background_service_required() {
                no_background_requirements_since = None;
            } else {
                let started = no_background_requirements_since.get_or_insert_with(Instant::now);
                if started.elapsed() >= Duration::from_secs(5) {
                    if background_service_required() {
                        no_background_requirements_since = None;
                    } else {
                        if has_rgb_keyboard {
                            effects.shutdown();
                        }
                        if let Ok(bus) = AcerControlDBus::new() {
                            let _ = bus.stop_key_remap();
                        }
                        break;
                    }
                }
            }
        }

        if Instant::now() >= next_key_remap_keepalive {
            next_key_remap_keepalive = Instant::now() + Duration::from_secs(1);
            match AcerControlDBus::new().and_then(|bus| bus.keep_key_remap_alive()) {
                Ok(()) => last_key_remap_failure = None,
                Err(error) => {
                    if last_key_remap_failure.as_deref() != Some(error.as_str()) {
                        log::warn!("Could not renew the key remapping session: {error}");
                    }
                    last_key_remap_failure = Some(error);
                }
            }
        }

        if should_show_tray() {
            if tray.is_none() {
                match TrayController::start(crate::tray_actions::available_performance_modes()) {
                    Ok(controller) => {
                        tray = Some(controller);
                        tray_failure_notified = false;
                        tray_unavailable_since = (!watcher_available()).then(Instant::now);
                    }
                    Err(error) => {
                        log::warn!("Could not create the system tray icon: {error}");
                        let unavailable_since =
                            *tray_unavailable_since.get_or_insert_with(Instant::now);
                        if !tray_failure_notified
                            && unavailable_since.elapsed() >= TRAY_STARTUP_GRACE
                        {
                            crate::notifications::notify_background_failure(
                                "AcerCtl tray icon could not start",
                                &error,
                            );
                            let _ = instance::activate_or_launch_window();
                            tray_failure_notified = true;
                        }
                    }
                }
            }
            if tray.is_some() {
                if watcher_available() {
                    tray_unavailable_since = None;
                    tray_failure_notified = false;
                } else {
                    let unavailable_since =
                        *tray_unavailable_since.get_or_insert_with(Instant::now);
                    if !tray_failure_notified && unavailable_since.elapsed() >= TRAY_STARTUP_GRACE {
                        let message = "The desktop has not provided a system tray host yet.";
                        log::warn!("{message}");
                        crate::notifications::notify_background_failure(
                            "AcerCtl tray icon is not available",
                            message,
                        );
                        let _ = instance::activate_or_launch_window();
                        tray_failure_notified = true;
                    }
                }
            }
        } else {
            tray = None;
            tray_failure_notified = false;
            tray_unavailable_since = None;
        }

        if has_rgb_keyboard {
            let effect_settings = keyboard_effect::load_settings();
            if let Err(error) = effects.tick(effect_settings) {
                log::warn!("Keyboard effect stopped: {error}");
                if last_effect_failure.as_deref() != Some(error.as_str()) {
                    crate::notifications::notify_background_failure(
                        "Keyboard effect stopped",
                        &error,
                    );
                }
                last_effect_failure = Some(error.clone());
                effects.fail(effect_settings, error.clone());
                if let Err(save_error) = keyboard_idle::set_login_autostart(
                    keyboard_idle::load_timeout() > 0
                        || keyboard_idle::load_minimize_to_tray()
                        || system_controls::persistent_enabled()
                        || keyboard_remap::load_settings().enabled
                        || crate::notifications::load_preferences().any_enabled(),
                ) {
                    log::warn!(
                        "Could not update login startup after the keyboard effect failed: {save_error}"
                    );
                }
            } else {
                last_effect_failure = None;
            }
        }

        let timeout = keyboard_idle::load_timeout();
        if timeout != last_timeout {
            if let Some(idle) = &idle {
                idle.set_timeout(timeout);
            }
            last_timeout = timeout;
        }
        let keep_off_after_timeout = keyboard_idle::load_keep_off_after_timeout();
        if keep_off_after_timeout != last_keep_off_after_timeout {
            if let Some(idle) = &idle {
                idle.set_keep_off_after_timeout(keep_off_after_timeout);
            }
            last_keep_off_after_timeout = keep_off_after_timeout;
        }
        if let Some(idle) = &idle
            && Instant::now() >= next_brightness_poll
            && !idle.is_transitioning()
            && !idle.is_dimmed()
        {
            next_brightness_poll = Instant::now() + Duration::from_millis(500);
            if let Ok(bus) = AcerControlDBus::new() {
                if let Ok(brightness) = bus.current_keyboard_brightness() {
                    let kept_off_after_timeout = idle.is_kept_off_after_timeout();
                    let manual_brightness_change =
                        brightness != last_brightness || (kept_off_after_timeout && brightness > 0);
                    let timeout_zero = kept_off_after_timeout
                        && brightness == 0
                        && bus.keyboard_brightness().is_ok_and(|saved| saved > 0);
                    if manual_brightness_change && !timeout_zero {
                        if let Err(error) = bus.set_keyboard_brightness(brightness) {
                            log::warn!(
                                "Could not save desktop keyboard brightness change: {error}"
                            );
                            if last_brightness_failure.as_deref() != Some(error.as_str()) {
                                crate::notifications::notify_background_failure(
                                    "Keyboard brightness could not be saved",
                                    &error,
                                );
                            }
                            last_brightness_failure = Some(error);
                        } else {
                            last_brightness_failure = None;
                            idle.set_brightness(brightness);
                            last_brightness = brightness;
                            if let Err(error) = effects.reapply_color() {
                                log::warn!(
                                    "Could not reapply the active keyboard effect after a brightness change: {error}"
                                );
                                crate::notifications::notify_background_failure(
                                    "Keyboard effect could not be restored",
                                    &error,
                                );
                            }
                        }
                    }
                }
            }
        }
        if take_update_check_request() {
            notifications.request_update_check();
        }
        notifications.tick();
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

fn should_show_tray() -> bool {
    keyboard_idle::load_timeout() > 0
        || keyboard_idle::load_minimize_to_tray()
        || system_controls::persistent_enabled()
        || keyboard_effect::load_settings().mode.is_active()
        || keyboard_remap::load_settings().enabled
        || keyboard_remap::test_session_active()
        || crate::hotkey::enabled()
}

fn background_service_required() -> bool {
    keyboard_idle::load_timeout() > 0
        || keyboard_idle::load_minimize_to_tray()
        || system_controls::persistent_enabled()
        || keyboard_effect::load_settings().mode.is_active()
        || keyboard_remap::load_settings().enabled
        || keyboard_remap::test_session_active()
        || crate::notifications::load_preferences().any_enabled()
        || crate::hotkey::enabled()
}

pub fn take_activation_request() -> bool {
    ACTIVATE_REQUESTED.swap(false, Ordering::AcqRel)
}

pub fn take_quit_request() -> bool {
    QUIT_REQUESTED.swap(false, Ordering::AcqRel)
}

pub fn take_update_check_request() -> bool {
    UPDATE_CHECK_REQUESTED.swap(false, Ordering::AcqRel)
}
