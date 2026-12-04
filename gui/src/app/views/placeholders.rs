use iced::widget::{column, row, text};
use iced::{Alignment, Element, Fill, Length};

use crate::components;

use super::super::theme::{MUTED, TEXT};
use super::super::widgets::panel;
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn performance_view(&self) -> Element<'_, Message> {
        let mut content = column![
            row![
                column![
                text("Performance mode").size(14).color(TEXT),
                text("Current firmware profile. If unavailable, AcerCtl shows the last profile it applied.")
                    .size(12)
                    .color(MUTED)].spacing(5),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshPerformance),
                ),
            ]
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

    pub(super) fn battery_view(&self) -> Element<'_, Message> {
        let mut content = column![
            row![
                column![
                    text("FlexiCharger status").size(14).color(TEXT),
                    text("Read-only status for the ALG AL15G-52 and AL15G-53. Change thresholds in BIOS, then refresh here.")
                        .size(12)
                        .color(MUTED),
                ]
                .spacing(5),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshBattery),
                ),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(9);
        match &self.battery_status {
            Some(Ok((enabled, start, stop, starts, stops))) => {
                content = content
                    .push(status_row(
                        "Charging limit",
                        if *enabled { "Enabled" } else { "Disabled" },
                    ))
                    .push(status_row("Start charging at", format!("{start}%")))
                    .push(status_row("Stop charging at", format!("{stop}%")));
                // .push(
                //     text(format!("Available start levels: {}", format_levels(starts)))
                //         .size(12)
                //         .color(MUTED),
                // )
                // .push(
                //     text(format!("Available stop levels: {}", format_levels(stops)))
                //         .size(12)
                //         .color(MUTED),
                // );
            }
            Some(Err(error)) => {
                content = content.push(
                    text(format!("Could not read FlexiCharger: {error}"))
                        .size(12)
                        .color(MUTED),
                );
            }
            None => {
                content = content.push(
                    text("FlexiCharger has not been read yet.")
                        .size(12)
                        .color(MUTED),
                );
            }
        }
        panel(content).into()
    }
}

fn status_row<'a>(label: &'a str, value: impl Into<String>) -> iced::Element<'a, Message> {
    row![
        text(label)
            .size(12)
            .color(MUTED)
            .width(Length::Fixed(160.0)),
        text(value.into()).size(13).color(TEXT),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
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

fn format_levels(levels: &[u8]) -> String {
    levels
        .iter()
        .map(|level| format!("{level}%"))
        .collect::<Vec<_>>()
        .join(", ")
}
