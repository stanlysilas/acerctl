use iced::widget::{checkbox, column, pick_list, row, text, text_input};
use iced::{Alignment, Element, Fill, Length};

use crate::{components, keyboard_remap};

use super::super::theme;
use super::super::widgets::panel;
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn key_remapping_view(&self) -> Element<'_, Message> {
        let source = pick_list(
            keyboard_remap::source_keys(),
            Some(keyboard_remap::source_key(
                self.key_remap_settings.source_key,
            )),
            Message::KeyRemapSourceChanged,
        )
        .style(components::compact_pick_list_style)
        .menu_style(components::compact_pick_list_menu_style)
        .width(Length::Fixed(180.0));

        let target: Element<'_, Message> = if self.key_remap_settings.disable_source {
            text("This key will be disabled")
                .size(12)
                .style(theme::muted_text_style)
                .into()
        } else {
            text_input("Ctrl+Shift+S", &self.key_remap_settings.target_chord)
                .on_input(Message::KeyRemapTargetChanged)
                .size(13)
                .padding([7, 9])
                .style(components::rounded_text_input_style)
                .width(Length::Fixed(240.0))
                .into()
        };

        let remaining = self
            .key_remap_test_started_at
            .map(|started| 10_u64.saturating_sub(started.elapsed().as_secs()));
        let test_prompt = remaining.map_or_else(
            || "Test the mapping before enabling it. A test automatically reverts after 10 seconds.".to_owned(),
            |seconds| format!("Test active. Press the source key and confirm within {seconds} seconds."),
        );
        let is_testing = self.key_remap_test_started_at.is_some();

        let mapping_card = panel(
            column![
                row![
                    components::section_title("Software key remapping (generic)"),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_icon_button(
                        "rotate",
                        "Refresh",
                        Some(Message::RefreshKeyRemap),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                components::section_hint("Create one key mapping on the built-in keyboard. AcerCtl does not use an Acer firmware FlexiKey interface for this feature."),
                row![
                    text("Source key").size(12).style(theme::text_style),
                    source,
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                checkbox(self.key_remap_settings.disable_source)
                    .label("Disable this key")
                    .style(components::primary_checkbox_style)
                    .on_toggle(Message::KeyRemapDisableChanged),
                row![
                    text("Send instead").size(12).style(theme::text_style),
                    target,
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                components::section_hint("Use a key such as A, F9, or Caps Lock. For a shortcut, put modifiers first, for example Ctrl+Shift+S. Escape, Enter, Tab, Backspace, and modifier keys are protected."),
                row![
                    components::compact_action_button("Test for 10 seconds", Some(Message::TestKeyRemap)),
                    components::compact_action_button("Confirm and enable", is_testing.then_some(Message::ConfirmKeyRemap)),
                    components::compact_action_button("Stop remapping", (self.key_remap_settings.enabled || is_testing).then_some(Message::StopKeyRemap)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                text(test_prompt).size(12).style(theme::text_style),
                text(&self.key_remap_status).size(12).style(theme::muted_text_style),
            ]
            .spacing(11),
        );

        let safety_card = panel(
            column![
                components::section_title("Device and safety"),
                text(&self.key_remap_device_status)
                    .size(12)
                    .style(theme::muted_text_style),
                components::section_hint("Only the built-in PS/2 keyboard is captured; USB and Bluetooth keyboards are left alone. Key events are handled in memory and are not logged or saved."),
                components::section_hint("The installed AcerCtl system service and membership in the acercontrol group are required."),
                components::section_hint("Press Ctrl+Alt+Backspace to stop remapping immediately. AcerCtl also releases the keyboard if its background service stops or loses its heartbeat."),
                components::section_hint("This generic Linux software feature is limited to one key-to-key or key-combination mapping. Text macros and application launching are not included."),
            ]
            .spacing(9),
        );

        column![mapping_card, safety_card]
            .spacing(14)
            .width(Fill)
            .into()
    }
}
