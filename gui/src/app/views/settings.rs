use iced::widget::{checkbox, column, row, text};
use iced::{Alignment, Element, Fill};

use crate::{about, components};

use super::super::theme::{MUTED, TEXT};
use super::super::widgets::panel;
use super::super::{ControlCenter, Message};

impl ControlCenter {
    pub(super) fn settings_view(&self) -> Element<'_, Message> {
        let behavior = panel(column![components::section_title("Window behavior"),
            checkbox(self.minimize_to_tray)
                .label("Minimize to system tray when closing the window")
                .style(components::primary_checkbox_style)
                .on_toggle(Message::MinimizeToTrayChanged),
            components::section_hint("The background service starts at login when tray mode or keyboard inactivity dimming is enabled.")
        ].spacing(9));

        let installation_id = self.installation_id.as_deref().unwrap_or("Unavailable");
        let copied = self.installation_copied_at.is_some();
        let telemetry_card = panel(column![
            components::section_title("Anonymous installation count"),
            components::section_hint("AcerCtl creates a random installation ID and sends its SHA-256 hash once to count unique installations. No device details, hardware readings, settings, or activity history are sent. Cloudflare may process standard connection metadata when the request is made."),
            row![
                text("Your installation ID").size(11).color(MUTED),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    if copied { "check" } else { "copy" },
                    if copied { "Copied" } else { "Copy" },
                    self.installation_id
                        .as_ref()
                        .map(|_| Message::CopyInstallationId)
                )
            ]
            .width(Fill)
            .align_y(Alignment::Center),
            text(installation_id).size(12).color(TEXT),
            text(&self.telemetry_status).size(12).color(MUTED),
        ].spacing(8));

        let mut status = column![
            row![
                components::section_title("System status"),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshStatus)
                )
            ]
            .width(Fill)
            .align_y(Alignment::Center)
        ]
        .spacing(9);
        for (label, value) in &self.about_info.rows {
            status = status.push(
                row![
                    text(label).size(12).color(MUTED).width(190),
                    text(value).size(12).width(Fill)
                ]
                .spacing(14)
                .width(Fill)
                .align_y(Alignment::Center),
            );
        }
        let status_card = panel(status);

        let mut updates = column![
            components::section_title("Updates"),
            components::section_hint("AcerCtl checks once at startup. You can also check manually; download and installation remain manual."),
            components::compact_action_button(
                if self.update_checking {
                    "Checking…"
                } else {
                    "Check for updates"
                },
                (!self.update_checking).then_some(Message::CheckUpdates)
            ),
            text(&self.update_status).size(12).color(MUTED)
        ]
        .spacing(9);
        if let Some(release) = &self.latest_release {
            updates = updates.push(components::compact_action_button(
                "View release and downloads",
                Some(Message::OpenRelease(release.html_url.clone())),
            ));
        } else if !self.update_checking
            && self.update_status != "Updates are checked automatically when AcerCtl starts."
        {
            updates = updates.push(components::compact_action_button(
                "Open project releases",
                Some(Message::OpenRelease(about::RELEASES_PAGE_URL.to_owned())),
            ));
        }
        column![behavior, telemetry_card, status_card, panel(updates)]
            .spacing(14)
            .width(Fill)
            .into()
    }
}
