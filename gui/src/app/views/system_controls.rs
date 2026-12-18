use iced::widget::{checkbox, column, row, text};
use iced::{Alignment, Element, Fill};

use crate::components;

use super::super::theme;
use super::super::widgets::panel;
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn system_controls_view(&self) -> Element<'_, Message> {
        let mut controls = vec![(
            "airplane",
            "Airplane mode",
            &self.system_control_status.airplane,
        )];
        if self.hardware_capabilities.system_switches {
            controls.insert(
                0,
                ("touchpad", "Touchpad", &self.system_control_status.touchpad),
            );
            controls.insert(0, ("camera", "Camera", &self.system_control_status.camera));
        }
        let persistence_hint = if self.hardware_capabilities.system_switches {
            "Reapply the current camera, touchpad, and airplane mode states when you sign in."
        } else {
            "Only the Linux airplane-mode setting is saved here. Camera and touchpad switches are unavailable on this model."
        };
        let persistence = panel(
            column![
                text("Restore at login")
                    .size(14)
                    .style(theme::text_style),
                checkbox(self.persist_system_controls)
                    .label(if self.hardware_capabilities.system_switches {
                        "Keep these system controls across reboots"
                    } else {
                        "Keep Airplane mode across reboots"
                    })
                    .style(components::primary_checkbox_style)
                    .on_toggle(Message::PersistSystemControlsChanged),
                text(persistence_hint)
                .size(12)
                .style(theme::muted_text_style),
            ]
            .spacing(9),
        );
        let mut content = column![
            row![
                column![
                    components::section_title("System controls"),
                    components::section_hint(if self.hardware_capabilities.system_switches {
                        "Fn-key changes are reflected here when the desktop reports their state."
                    } else {
                        "Camera and touchpad EC switches are not enabled for this model. Airplane mode uses the Linux rfkill interface."
                    })
                ]
                .spacing(5),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshSystemControls),
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
        ]
        .spacing(14);

        for (id, label, state) in controls {
            let entry: Element<'_, Message> = match state {
                Ok(active) => row![
                    column![
                        text(label).size(13).style(theme::text_style),
                        text(if *active { "Enabled" } else { "Disabled" })
                            .size(11)
                            .style(theme::muted_text_style)
                    ]
                    .spacing(4),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        if *active { "Turn off" } else { "Turn on" },
                        Some(Message::ToggleSystemControl(id.to_owned()))
                    )
                ]
                .width(Fill)
                .align_y(Alignment::Center)
                .into(),
                Err(error) => row![
                    column![
                        text(label).size(13).style(theme::text_style),
                        text(error).size(11).style(theme::muted_text_style)
                    ]
                    .spacing(4),
                    iced::widget::Space::new().width(Fill),
                    text("Unavailable").size(11).style(theme::muted_text_style),
                ]
                .width(Fill)
                .align_y(Alignment::Center)
                .into(),
            };
            content = content.push(panel(entry));
        }

        column![persistence, content]
            .spacing(14)
            .width(Fill)
            .into()
    }
}
