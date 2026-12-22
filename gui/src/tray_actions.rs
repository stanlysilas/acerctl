use crate::{
    app::theme,
    app_profiles::{self, FanMode, Preset},
    instance::{BackgroundTrayAction, TrayPresetRequest},
    keyboard_effect, keyboard_idle,
    libacercontrol::dbus::{AcerControlDBus, HardwareCapabilities},
    system_controls,
};

pub(crate) fn apply(
    action: BackgroundTrayAction,
    effects: &mut keyboard_effect::BackgroundController,
    idle: Option<&keyboard_idle::KeyboardIdleController>,
) -> (String, String, Result<(), String>) {
    match action {
        BackgroundTrayAction::Preset(request) => {
            let category = "Preset".to_owned();
            let selection = match &request {
                TrayPresetRequest::Saved(name) => name.clone(),
                TrayPresetRequest::BuiltIn(preset) => preset.to_string(),
            };
            let result = resolve_preset(request.clone()).and_then(|preset| {
                let capabilities = AcerControlDBus::new()?.hardware_capabilities()?;
                let preset = if matches!(request, TrayPresetRequest::BuiltIn(_)) {
                    let mut selection = app_profiles::PresetApplySelection::available_for(&preset);
                    if !capabilities.fan_modes
                        || preset.fan.as_ref().is_some_and(|fan| {
                            fan.mode == FanMode::Custom && !capabilities.software_fan_curves
                        })
                    {
                        selection.cooling = false;
                    }
                    if !capabilities.flexicharger {
                        selection.charging = false;
                    }
                    if !capabilities.rgb_keyboard {
                        selection.keyboard = false;
                    }
                    if !capabilities.performance_modes {
                        selection.performance = false;
                    }
                    selection.filter(preset)
                } else {
                    preset
                };
                if preset.sections().is_empty() {
                    return Err(
                        "none of this preset’s settings are available on this device".to_owned(),
                    );
                }
                apply_preset(&preset, capabilities, effects, idle)
            });
            (category, selection, result)
        }
        BackgroundTrayAction::Performance(mode) => {
            let capabilities = AcerControlDBus::new().and_then(|bus| bus.hardware_capabilities());
            let options = AcerControlDBus::new().and_then(|bus| bus.performance_mode_options());
            let details = AcerControlDBus::new().and_then(|bus| bus.performance_mode_details());
            let label = options
                .as_ref()
                .ok()
                .and_then(|options| options.iter().find(|(id, _)| *id == mode))
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| format!("mode {mode}"));
            let result = apply_performance_mode(capabilities, options, details, mode);
            ("Performance mode".to_owned(), label, result)
        }
    }
}

pub(crate) fn available_performance_modes() -> Vec<(u8, String)> {
    let Ok(bus) = AcerControlDBus::new() else {
        return Vec::new();
    };
    if !bus
        .hardware_capabilities()
        .is_ok_and(|capabilities| capabilities.performance_modes)
    {
        return Vec::new();
    }
    let Ok(options) = bus.performance_mode_options() else {
        return Vec::new();
    };
    let Ok(Some((current_id, _))) = bus.performance_mode_details() else {
        return Vec::new();
    };
    if options.is_empty() || !options.iter().any(|(id, _)| *id == current_id) {
        Vec::new()
    } else {
        options
    }
}

fn resolve_preset(request: TrayPresetRequest) -> Result<Preset, String> {
    match request {
        TrayPresetRequest::Saved(name) => app_profiles::load_presets()?
            .into_iter()
            .find(|preset| preset.name == name)
            .ok_or_else(|| format!("Saved preset ‘{name}’ no longer exists.")),
        TrayPresetRequest::BuiltIn(preset) => {
            Ok(preset.preset_for_modes(&available_performance_modes()))
        }
    }
}

fn apply_preset(
    preset: &Preset,
    capabilities: HardwareCapabilities,
    effects: &mut keyboard_effect::BackgroundController,
    idle: Option<&keyboard_idle::KeyboardIdleController>,
) -> Result<(), String> {
    let mut failures = Vec::new();

    if let Some(fan) = &preset.fan {
        let result = if capabilities.fan_modes
            && (fan.mode != FanMode::Custom || capabilities.software_fan_curves)
        {
            AcerControlDBus::new().and_then(|bus| match fan.mode {
                FanMode::Auto => bus.set_fan_auto(),
                FanMode::Max => bus.set_fan_max(),
                FanMode::Custom => bus.set_fan_curve(fan.curve),
            })
        } else {
            Err("this fan mode is not enabled for the detected model".to_owned())
        };
        if let Err(error) = result {
            failures.push(format!("fan settings ({error})"));
        }
    }

    if let Some(keyboard) = &preset.keyboard {
        if !capabilities.rgb_keyboard {
            failures.push("keyboard lighting is unavailable on this device".to_owned());
        } else {
            let result = AcerControlDBus::new().and_then(|bus| {
                let previous_brightness = bus.keyboard_brightness().ok();
                let previous_color = bus.keyboard_color().ok();
                bus.set_keyboard_brightness(keyboard.brightness)?;
                if let Err(error) =
                    bus.set_keyboard_color(keyboard.color[0], keyboard.color[1], keyboard.color[2])
                {
                    if let Some(brightness) = previous_brightness {
                        let _ = bus.set_keyboard_brightness(brightness);
                    }
                    if let Some((red, green, blue)) = previous_color {
                        let _ = bus.set_keyboard_color(red, green, blue);
                    }
                    return Err(error);
                }

                let previous_effect = keyboard_effect::load_settings();
                let next_effect = keyboard_effect::Settings {
                    mode: keyboard.effect.mode(),
                    saturation_offset: keyboard.saturation_offset,
                    rainbow_speed_offset: keyboard.rainbow_speed_offset,
                    manual_color: (keyboard.color[0], keyboard.color[1], keyboard.color[2]),
                    manual_zone_colors: keyboard.zone_colors.map_or_else(
                        || [(keyboard.color[0], keyboard.color[1], keyboard.color[2]); 3],
                        |colors| colors.map(|[red, green, blue]| (red, green, blue)),
                    ),
                    breathing_speed_offset: keyboard.breathing_speed_offset,
                    effect_speed_offset: keyboard.effect_speed_offset,
                    thunder_peak_brightness: keyboard.thunder_peak_brightness,
                    palette: keyboard.palette,
                };
                keyboard_effect::save_settings(next_effect)?;
                if let Err(error) = effects.tick(next_effect) {
                    effects.fail(next_effect, error.clone());
                    let _ = keyboard_effect::save_settings(previous_effect);
                    let _ = effects.tick(previous_effect);
                    if let Some(brightness) = previous_brightness {
                        let _ = bus.set_keyboard_brightness(brightness);
                    }
                    if let Some((red, green, blue)) = previous_color {
                        let _ = bus.set_keyboard_color(red, green, blue);
                    }
                    return Err(format!("keyboard effect ({error})"));
                }
                if let Some(idle) = idle {
                    idle.set_brightness(keyboard.brightness);
                }
                Ok(())
            });
            if let Err(error) = result {
                failures.push(format!("keyboard lighting ({error})"));
            }
        }
    }

    if let Some(system) = &preset.system {
        let mut changed = false;
        for (id, label, desired) in [
            ("camera", "camera", system.camera),
            ("touchpad", "touchpad", system.touchpad),
            ("airplane", "wireless", system.airplane),
        ] {
            let Some(desired) = desired else { continue };
            if !capabilities.system_switches && matches!(id, "camera" | "touchpad") {
                failures.push(format!("{label} (not enabled for this model)"));
                continue;
            }
            let current = system_controls::SystemControlState::default();
            let active = match id {
                "camera" => current.camera,
                "touchpad" => current.touchpad,
                _ => current.airplane,
            };
            if !active.is_ok_and(|active| active == desired) {
                match system_controls::toggle(id, desired) {
                    Ok(()) => changed = true,
                    Err(error) => failures.push(format!("{label} ({error})")),
                }
            }
        }
        if changed
            && let Err(error) = system_controls::save_persistent_state(
                &system_controls::SystemControlState::default(),
                capabilities.system_switches,
            )
        {
            failures.push(format!("system-control startup state ({error})"));
        }
        if let Some(enabled) = system.persist_at_login {
            let state = system_controls::SystemControlState::default();
            if let Err(error) =
                system_controls::set_persistent(enabled, &state, capabilities.system_switches)
            {
                failures.push(format!("system-control startup state ({error})"));
            }
        }
    }

    if let Some(charging) = &preset.charging {
        if !capabilities.flexicharger {
            failures.push("charging limits are not enabled for this model".to_owned());
        } else {
            let result = AcerControlDBus::new().and_then(|bus| {
                bus.set_flexicharger_limits(charging.enabled, charging.start, charging.stop)?;
                let (enabled, start, stop, _, _) = bus.flexicharger_status()?;
                if (enabled, start, stop) == (charging.enabled, charging.start, charging.stop) {
                    Ok(())
                } else {
                    Err("the requested limits were not confirmed".to_owned())
                }
            });
            if let Err(error) = result {
                failures.push(format!("charging limits ({error})"));
            }
        }
    }

    if let Some(performance) = &preset.performance {
        let result = AcerControlDBus::new().and_then(|bus| {
            if !bus.hardware_capabilities()?.performance_modes {
                return Err("performance modes are unavailable on this device".to_owned());
            }
            let options = bus.performance_mode_options()?;
            let (mode, _label) = options
                .iter()
                .find(|(_, label)| label.trim().eq_ignore_ascii_case(&performance.mode))
                .ok_or_else(|| format!("‘{}’ is not available on this device", performance.mode))?;
            bus.set_performance_mode(*mode)?;
            match bus.performance_mode_details()? {
                Some((actual, _)) if actual == *mode => Ok(()),
                Some((actual, label)) => Err(format!(
                    "firmware reported ‘{label}’ (profile {actual}) instead of ‘{}’",
                    performance.mode
                )),
                None => Err("firmware did not report a profile after applying the mode".to_owned()),
            }
        });
        if let Err(error) = result {
            failures.push(format!("performance mode ({error})"));
        }
    }

    if let Some(app) = &preset.app {
        if theme::load_preference() != app.appearance
            && let Err(error) = theme::save_preference(app.appearance)
        {
            failures.push(format!("appearance ({error})"));
        }
        if theme::load_color_theme() != app.color_theme
            && let Err(error) = theme::save_color_theme(app.color_theme)
        {
            failures.push(format!("color theme ({error})"));
        }

        let timeout_changed = keyboard_idle::load_timeout() != app.inactivity_timeout_seconds;
        let keep_off_changed =
            keyboard_idle::load_keep_off_after_timeout() != app.keep_off_after_timeout;
        if !capabilities.rgb_keyboard && (timeout_changed || keep_off_changed) {
            failures.push("keyboard inactivity settings are unavailable on this device".to_owned());
        } else {
            if timeout_changed
                && let Err(error) = keyboard_idle::save_timeout(app.inactivity_timeout_seconds)
            {
                failures.push(format!("keyboard inactivity timeout ({error})"));
            }
            if keep_off_changed
                && let Err(error) =
                    keyboard_idle::save_keep_off_after_timeout(app.keep_off_after_timeout)
            {
                failures.push(format!("keyboard keep-off setting ({error})"));
            }
        }
        if keyboard_idle::load_minimize_to_tray() != app.minimize_to_tray
            && let Err(error) = keyboard_idle::save_minimize_to_tray(app.minimize_to_tray)
        {
            failures.push(format!("tray behavior ({error})"));
        }
    }

    if preset.app.is_some()
        || preset
            .system
            .as_ref()
            .is_some_and(|system| system.persist_at_login.is_some())
    {
        let required = keyboard_idle::load_timeout() > 0
            || keyboard_idle::load_minimize_to_tray()
            || system_controls::persistent_enabled()
            || keyboard_effect::load_settings().mode.is_active()
            || crate::keyboard_remap::load_settings().enabled
            || crate::notifications::load_preferences().any_enabled();
        if let Err(error) = keyboard_idle::set_login_autostart(required) {
            failures.push(format!("background startup setting ({error})"));
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

fn apply_performance_mode(
    capabilities: Result<HardwareCapabilities, String>,
    options: Result<Vec<(u8, String)>, String>,
    details: Result<Option<(u8, String)>, String>,
    mode: u8,
) -> Result<(), String> {
    if !capabilities?.performance_modes {
        return Err("performance modes are unavailable on this device".to_owned());
    }
    let options = options?;
    let details = details?;
    let Some((_, label)) = options.iter().find(|(id, _)| *id == mode) else {
        return Err("that performance mode is no longer available".to_owned());
    };
    if !details.is_some_and(|(current, _)| options.iter().any(|(id, _)| *id == current)) {
        return Err("the current performance profile could not be confirmed".to_owned());
    }
    let requested_label = label.clone();
    let bus = AcerControlDBus::new()?;
    bus.set_performance_mode(mode)?;
    match bus.performance_mode_details()? {
        Some((actual, _)) if actual == mode => Ok(()),
        Some((actual, actual_label)) => Err(format!(
            "firmware reported ‘{actual_label}’ (profile {actual}) instead of ‘{requested_label}’"
        )),
        None => Err("firmware did not report a profile after applying the mode".to_owned()),
    }
}
