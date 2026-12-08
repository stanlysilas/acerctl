use iced::widget::{checkbox, column, pick_list, row, text};
use iced::{Alignment, Element, Fill, Length};

use crate::components;

use super::super::theme::MUTED;
use super::super::widgets::{panel, status_row};
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn battery_view(&self) -> Element<'_, Message> {
        let mut content = column![
            row![
                column![
                    components::section_title("FlexiCharger"),
                    components::section_hint("Charging window applied by the firmware. Only the percentages reported by this laptop are offered."),
                ]
                .spacing(5),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshBattery),
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
        ]
        .spacing(9);
        match &self.battery_status {
            Some(Ok((enabled, start, stop, starts, stops))) => {
                content = content
                    .push(status_row(
                        "Firmware setting",
                        format!(
                            "{} ({}% to {}%)",
                            if *enabled { "Custom" } else { "Full charge" },
                            start,
                            stop
                        ),
                    ))
                    .push(
                        checkbox(self.battery_custom)
                            .label("Use custom charging limits")
                            .size(14)
                            .style(components::primary_checkbox_style)
                            .on_toggle(Message::BatteryCustomChanged),
                    );
                if self.battery_custom {
                    content = content
                        .push(threshold_row(
                            "Start charging below",
                            self.battery_start,
                            starts,
                            Message::BatteryStartChanged,
                        ))
                        .push(threshold_row(
                            "Stop charging at",
                            self.battery_stop,
                            stops,
                            Message::BatteryStopChanged,
                        ));
                }
                let valid = !self.battery_custom
                    || (starts.contains(&self.battery_start)
                        && stops.contains(&self.battery_stop)
                        && self.battery_start < self.battery_stop);
                if !valid {
                    content = content.push(
                        text("Choose a start percentage below the stop percentage.")
                            .size(12)
                            .color(MUTED),
                    );
                }
                content = content.push(
                    row![
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_button(
                            "Apply charging limits",
                            valid.then_some(Message::ApplyBatteryLimits),
                        ),
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                );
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
        if !self.battery_apply_status.is_empty() {
            content = content.push(text(&self.battery_apply_status).size(12).color(MUTED));
        }
        panel(content).into()
    }
}

fn threshold_row<'a>(
    label: &'a str,
    selected: u8,
    options: &[u8],
    message: fn(u8) -> Message,
) -> Element<'a, Message> {
    row![
        text(label)
            .size(12)
            .color(MUTED)
            .width(Length::Fixed(160.0)),
        pick_list(options.to_vec(), Some(selected), message)
            .padding([7, 12])
            .text_size(12)
            .width(Length::Fixed(110.0))
            .style(components::compact_pick_list_style)
            .menu_style(components::compact_pick_list_menu_style),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
}
