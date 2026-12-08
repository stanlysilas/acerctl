use iced::widget::{column, row, text};
use iced::{Alignment, Element, Fill};

use crate::components;

use super::super::theme::MUTED;
use super::super::widgets::{panel, status_row};
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn performance_view(&self) -> Element<'_, Message> {
        let mut content = column![
            row![
                column![
                components::section_title("Performance mode"),
                components::section_hint("Current firmware profile. If unavailable, AcerCtl shows the last profile it applied.")
                    ].spacing(5),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshPerformance),
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
        ]
        .spacing(8);
        match &self.performance_status {
            Some(Ok(Some(mode))) => {
                content = content.push(status_row(
                    "Current mode",
                    format!("{} · Profile {mode}", performance_mode_name(*mode)),
                ));
            }
            Some(Ok(None)) => {
                content = content.push(status_row("Current mode", "Unavailable"));
            }
            Some(Err(error)) => {
                content = content.push(
                    text(format!("Could not read the performance profile: {error}"))
                        .size(12)
                        .color(MUTED),
                );
            }
            None => {
                content = content.push(
                    text("Performance profile has not been read yet.")
                        .size(12)
                        .color(MUTED),
                );
            }
        }
        panel(content).into()
    }
}

fn performance_mode_name(mode: u8) -> &'static str {
    match mode {
        0 => "Quiet",
        1 => "Power saving",
        2 => "Performance",
        3 => "Entertainment",
        _ => "Unknown",
    }
}
