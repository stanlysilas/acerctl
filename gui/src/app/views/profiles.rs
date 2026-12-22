use iced::widget::{checkbox, column, pick_list, row, text, text_input};
use iced::{Alignment, Element, Fill};

use crate::{app_profiles, components};

use super::super::color::to_u8;
use super::super::theme;
use super::super::widgets::{compact_badge, panel, status_row};
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn profiles_view(&self) -> Element<'_, Message> {
        let preset_names = self
            .presets
            .iter()
            .map(|preset| preset.name.clone())
            .collect::<Vec<_>>();
        let selected = self
            .selected_preset
            .as_deref()
            .and_then(|name| self.presets.iter().find(|preset| preset.name == name));

        let charging_save_option: Element<'_, Message> = if self.hardware_capabilities.flexicharger
        {
            checkbox(self.preset_save_selection.charging)
                .label("Charging limits")
                .size(14)
                .style(components::primary_checkbox_style)
                .on_toggle(|enabled| {
                    Message::SetPresetSaveSection(app_profiles::PresetSection::Charging, enabled)
                })
                .into()
        } else {
            iced::widget::Space::new().width(0).into()
        };
        let cooling_save_option: Element<'_, Message> = if self.hardware_capabilities.fan_modes {
            checkbox(self.preset_save_selection.cooling)
                .label(if self.hardware_capabilities.experimental_fan_modes {
                    "Cooling (Experimental)"
                } else {
                    "Cooling"
                })
                .size(14)
                .style(components::primary_checkbox_style)
                .on_toggle(|enabled| {
                    Message::SetPresetSaveSection(app_profiles::PresetSection::Cooling, enabled)
                })
                .into()
        } else {
            iced::widget::Space::new().width(0).into()
        };
        let keyboard_save_option: Element<'_, Message> = if self.hardware_capabilities.rgb_keyboard
        {
            checkbox(self.preset_save_selection.keyboard)
                .label("Keyboard lighting")
                .size(14)
                .style(components::primary_checkbox_style)
                .on_toggle(|enabled| {
                    Message::SetPresetSaveSection(app_profiles::PresetSection::Keyboard, enabled)
                })
                .into()
        } else {
            iced::widget::Space::new().width(0).into()
        };
        let performance_save_option: Element<'_, Message> = if self
            .hardware_capabilities
            .performance_modes
        {
            checkbox(self.preset_save_selection.performance)
                .label("Performance mode")
                .size(14)
                .style(components::primary_checkbox_style)
                .on_toggle(|enabled| {
                    Message::SetPresetSaveSection(app_profiles::PresetSection::Performance, enabled)
                })
                .into()
        } else {
            iced::widget::Space::new().width(0).into()
        };
        let save_options = column![
            row![
                cooling_save_option,
                keyboard_save_option,
                checkbox(self.preset_save_selection.system)
                    .label("System controls")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetPresetSaveSection(app_profiles::PresetSection::System, enabled)
                    }),
            ]
            .spacing(10),
            row![
                charging_save_option,
                checkbox(self.preset_save_selection.app)
                    .label("App settings")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetPresetSaveSection(app_profiles::PresetSection::App, enabled)
                    }),
                performance_save_option,
            ]
            .spacing(10),
        ]
        .spacing(6);

        let mut manager = column![
            components::section_title("Saved presets"),
            components::section_hint(
                "Save a named snapshot of AcerCtl controls, then apply it across the app with one action."
            ),
            row![
                text("Tray preset menu")
                    .size(12)
                    .style(theme::muted_text_style),
                pick_list(
                    app_profiles::TrayPresetSource::ALL,
                    Some(self.tray_preset_source),
                    Message::SetTrayPresetSource
                )
                .padding([7, 12])
                .menu_window_padding(8)
                .text_size(12)
                .width(230)
                .style(components::compact_pick_list_style)
                .menu_style(components::compact_pick_list_menu_style),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            components::section_hint("Include the settings groups you want this preset to save."),
            save_options,
            row![
                text_input("Preset name", &self.preset_name)
                    .on_input(Message::PresetNameChanged)
                    .size(12)
                    .padding([8, 10])
                    .style(components::rounded_text_input_style)
                    .width(Fill),
                components::compact_action_button("Save current settings", Some(Message::SavePreset)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            row![
                pick_list(
                    preset_names,
                    self.selected_preset.clone(),
                    Message::SelectPreset
                )
                .padding([7, 12])
                .menu_window_padding(8)
                .text_size(12)
                .width(Fill)
                .style(components::compact_pick_list_style)
                .menu_style(components::compact_pick_list_menu_style),
                components::compact_action_button(
                    "Apply preset",
                    selected.map(|_| Message::ApplyPreset)
                ),
                components::compact_action_button(
                    "Delete",
                    selected.map(|_| Message::DeletePreset)
                ),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(11);

        if let Some(error) = &self.preset_load_error {
            manager = manager.push(
                text(format!("Saved presets could not be loaded: {error}"))
                    .size(12)
                    .style(theme::muted_text_style),
            );
        } else if let Some(preset) = selected {
            let sections = preset.sections().join(" · ");
            manager = manager.push(status_row(
                "Selected preset",
                format!(
                    "{} · {}",
                    preset.name,
                    if sections.is_empty() {
                        "No settings"
                    } else {
                        sections.as_str()
                    }
                ),
            ));
        } else {
            manager = manager.push(
                text("No presets saved yet. Name the current setup above to create one.")
                    .size(12)
                    .style(theme::muted_text_style),
            );
        }

        let manager = panel(manager);
        let built_in_preset = self
            .selected_builtin_preset
            .preset_for_modes(&self.performance_options);
        let built_in_preset_applied = self.built_in_preset_is_applied(&built_in_preset);
        let mut apply_options = column![].spacing(7);
        if let Some(fan) = &built_in_preset.fan
            && self.hardware_capabilities.fan_modes
            && (fan.mode != app_profiles::FanMode::Custom
                || self.hardware_capabilities.software_fan_curves)
        {
            let cooling_label = if self.hardware_capabilities.experimental_fan_modes {
                "Cooling: fan mode · Experimental"
            } else {
                match fan.mode {
                    app_profiles::FanMode::Custom => {
                        "Cooling: custom processor and graphics processor fan curve"
                    }
                    app_profiles::FanMode::Auto | app_profiles::FanMode::Max => "Cooling: fan mode",
                }
            };
            apply_options = apply_options.push(
                checkbox(self.builtin_apply_selection.cooling)
                    .label(cooling_label)
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetBuiltInPresetSection(
                            app_profiles::PresetSection::Cooling,
                            enabled,
                        )
                    }),
            );
        }
        if built_in_preset.keyboard.is_some() && self.hardware_capabilities.rgb_keyboard {
            apply_options = apply_options.push(
                checkbox(self.builtin_apply_selection.keyboard)
                    .label("Keyboard lighting: brightness, color, and effect")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetBuiltInPresetSection(
                            app_profiles::PresetSection::Keyboard,
                            enabled,
                        )
                    }),
            );
        }
        if built_in_preset.system.is_some() {
            apply_options = apply_options.push(
                checkbox(self.builtin_apply_selection.system)
                    .label("System controls")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetBuiltInPresetSection(
                            app_profiles::PresetSection::System,
                            enabled,
                        )
                    }),
            );
        }
        if built_in_preset.charging.is_some() && self.hardware_capabilities.flexicharger {
            apply_options = apply_options.push(
                checkbox(self.builtin_apply_selection.charging)
                    .label("Battery charging limits")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetBuiltInPresetSection(
                            app_profiles::PresetSection::Charging,
                            enabled,
                        )
                    }),
            );
        }
        if let Some(performance) = &built_in_preset.performance {
            apply_options = apply_options.push(
                checkbox(self.builtin_apply_selection.performance)
                    .label(format!("Performance mode: {}", performance.mode))
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetBuiltInPresetSection(
                            app_profiles::PresetSection::Performance,
                            enabled,
                        )
                    }),
            );
        }
        if built_in_preset.app.is_some() {
            apply_options = apply_options.push(
                checkbox(self.builtin_apply_selection.app)
                    .label("App preferences")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetBuiltInPresetSection(app_profiles::PresetSection::App, enabled)
                    }),
            );
        }
        let built_in = panel(
            column![
                row![
                    components::section_title("Ready-to-use presets"),
                    iced::widget::Space::new().width(Fill),
                    compact_badge(if built_in_preset_applied {
                        "✓ Applied"
                    } else {
                        "○ Not applied"
                    }),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                components::section_hint(
                    "Choose a starting point, then select the setting groups to apply."
                ),
                row![
                    pick_list(
                        app_profiles::BuiltInPreset::ALL,
                        Some(self.selected_builtin_preset),
                        Message::SelectBuiltInPreset
                    )
                    .padding([7, 12])
                    .menu_window_padding(8)
                    .text_size(12)
                    .width(Fill)
                    .style(components::compact_pick_list_style)
                    .menu_style(components::compact_pick_list_menu_style),
                    components::compact_action_button(
                        "Apply preset",
                        self.builtin_apply_selection
                            .any_enabled()
                            .then_some(Message::ApplyBuiltInPreset(self.selected_builtin_preset,)),
                    ),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                status_row("Preset", self.selected_builtin_preset.description()),
                apply_options,
            ]
            .spacing(11),
        );
        let coverage = panel(
            column![
                components::section_title("What a preset can include"),
                status_row(
                    "Cooling",
                    "AcerCtl, firmware Automatic, Max, Custom, and both fan curves"
                ),
                status_row(
                    "Keyboard",
                    "Lighting brightness, color, effect, and effect tuning"
                ),
                status_row(
                    "System",
                    "Camera, touchpad, wireless, and login persistence"
                ),
                status_row("Battery", "FlexiCharger enabled state and charge limits"),
                status_row(
                    "App settings",
                    "Appearance, color theme, inactivity, and tray behavior"
                ),
            ]
            .spacing(10),
        );

        column![manager, built_in, coverage]
            .spacing(14)
            .width(Fill)
            .into()
    }

    fn built_in_preset_is_applied(&self, preset: &app_profiles::Preset) -> bool {
        let selection = self.builtin_apply_selection;
        if !selection.any_enabled() || selection.system || selection.app {
            return false;
        }

        if selection.cooling {
            let Some(fan) = &preset.fan else {
                return false;
            };
            let current_mode: app_profiles::FanMode = self.fan_mode.into();
            if !self.fan_mode_confirmed || current_mode != fan.mode {
                return false;
            }
            if fan.mode == app_profiles::FanMode::Custom {
                if !self.fan_curve_active || self.fan_curve != fan.curve {
                    return false;
                }
            } else if self.fan_curve_active {
                return false;
            }
        }

        if selection.keyboard {
            let Some(keyboard) = &preset.keyboard else {
                return false;
            };
            let color = [
                to_u8(self.color.r),
                to_u8(self.color.g),
                to_u8(self.color.b),
            ];
            if self.brightness != keyboard.brightness
                || color != keyboard.color
                || self.effect_mode != keyboard.effect.mode()
                || self.display_sync_saturation != keyboard.saturation_offset
                || self.rainbow_speed_offset != keyboard.rainbow_speed_offset
                || self.breathing_speed_offset != keyboard.breathing_speed_offset
            {
                return false;
            }
        }

        if selection.charging {
            let Some(charging) = &preset.charging else {
                return false;
            };
            let Some(Ok((enabled, start, stop, _, _))) = &self.battery_status else {
                return false;
            };
            if (*enabled, *start, *stop) != (charging.enabled, charging.start, charging.stop) {
                return false;
            }
        }

        if selection.performance {
            let Some(performance) = &preset.performance else {
                return false;
            };
            let Some(current) = self
                .performance_status
                .as_ref()
                .and_then(|status| status.as_ref().ok())
                .and_then(Option::as_ref)
                .map(|(id, _)| *id)
            else {
                return false;
            };
            if !self
                .performance_options
                .iter()
                .any(|(id, label)| *id == current && label.eq_ignore_ascii_case(&performance.mode))
            {
                return false;
            }
        }

        true
    }
}
