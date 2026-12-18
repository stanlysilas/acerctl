use iced::widget::{column, row, rule, text};
use iced::{Alignment, Element, Fill};

use crate::components;

use super::super::theme;
use super::super::widgets::panel;
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn performance_view(&self) -> Element<'_, Message> {
        let current_mode = match &self.performance_status {
            Some(Ok(Some((mode, name)))) if !name.is_empty() => {
                format!("{name} · Profile {mode}")
            }
            Some(Ok(Some((mode, _)))) => format!("Profile {mode}"),
            Some(Ok(None)) | Some(Err(_)) => "Unavailable".to_owned(),
            None => "Loading".to_owned(),
        };
        let mut mode_choices = row![].spacing(10);
        for (id, label) in &self.performance_options {
            mode_choices = mode_choices.push(components::choice_button(
                label.clone(),
                self.performance_selected == Some(*id),
                Message::SelectPerformanceMode(*id),
            ));
        }
        let mode_choices: Element<'_, Message> = if self.performance_options.is_empty() {
            components::section_hint("No performance modes are available.").into()
        } else {
            mode_choices.into()
        };
        let apply_status: Element<'_, Message> = if self.performance_apply_status.is_empty() {
            iced::widget::Space::new().width(Fill).into()
        } else {
            text(&self.performance_apply_status)
                .size(12)
                .style(theme::muted_text_style)
                .width(Fill)
                .into()
        };
        let content = column![
            row![
                components::section_title("Current mode"),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshPerformance),
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
            text(current_mode).size(16).style(theme::text_style),
            rule::horizontal(1),
            components::section_title("Available modes"),
            mode_choices,
            row![
                apply_status,
                components::compact_action_button(
                    "Apply mode",
                    self.performance_selected
                        .filter(|mode| self.performance_options.iter().any(|(id, _)| id == mode))
                        .map(|_| Message::ApplyPerformanceMode),
                ),
            ]
            .spacing(12)
            .width(Fill)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .width(Fill);

        panel(content).width(Fill).into()
    }
}
