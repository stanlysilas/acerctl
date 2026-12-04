use iced::widget::{button, column, row, text};
use iced::{Alignment, Element};

use super::super::theme::{MUTED, TEXT};
use super::super::widgets::{panel, rounded_avatar};
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn maintainers_view(&self) -> Element<'_, Message> {
        let people = self
            .maintainers
            .as_ref()
            .and_then(|result| result.as_ref().ok());
        let mut entries = column![
            text("AcerCtl maintainers").size(14).color(TEXT),
            text(
                "Project maintainers and contributors."
            )
            .size(12)
            .color(MUTED)
        ]
        .spacing(5);
        if self.maintainers_loading {
            entries = entries.push(text("Loading maintainer profiles…").size(12).color(MUTED));
        } else if let Some(Err(error)) = &self.maintainers {
            entries = entries.push(
                text(format!("Could not load avatars: {error}"))
                    .size(12)
                    .color(MUTED),
            );
        }

        for person in people.into_iter().flatten() {
            let avatar = person
                .avatar_handle
                .as_ref()
                .map(|handle| rounded_avatar(handle, 56.0, 28.0));
            let profile = button(
                column![
                    text(person.name.clone()).size(14).color(TEXT),
                    text(format!("@{} · {}", person.github, person.role))
                        .size(12)
                        .color(MUTED)
                ]
                .spacing(5),
            )
            .padding(0)
            .style(|_, _| button::Style::default())
            .on_press(Message::OpenLink(format!(
                "https://github.com/{}",
                person.github
            )));
            let mut card = row![].spacing(14).align_y(Alignment::Center);
            if let Some(avatar) = avatar {
                card = card.push(avatar);
            }
            card = card.push(profile);
            entries = entries.push(panel(card));
        }

        panel(entries).into()
    }
}
