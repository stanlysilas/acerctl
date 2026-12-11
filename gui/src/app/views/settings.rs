use iced::widget::{checkbox, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length};

use crate::{about, components};

use super::super::theme::{BORDER, MUTED, TEXT};
use super::super::widgets::panel;
use super::super::{ControlCenter, Message};

const STATUS_COLUMNS: usize = 2;
const TILE_BG: Color = Color::from_rgb(0.11, 0.11, 0.11);
const OK: Color = Color::from_rgb(0.32, 0.72, 0.45);
const PROBLEM: Color = Color::from_rgb(0.86, 0.32, 0.32);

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

        let status = column![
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
            .align_y(Alignment::Center),
            components::section_hint(
                "Live snapshot of the app, kernel driver, and sensors. Refresh after changing hardware or drivers."
            ),
        ]
        .spacing(9);
        let mut grid = column![].spacing(8).width(Fill);
        for chunk in self.about_info.rows.chunks(STATUS_COLUMNS) {
            let mut line = row![].spacing(8).width(Fill);
            for (label, value) in chunk {
                line = line.push(status_tile(label, value));
            }
            for _ in chunk.len()..STATUS_COLUMNS {
                line = line.push(iced::widget::Space::new().width(Fill));
            }
            grid = grid.push(line);
        }
        let status_card = panel(status.push(grid));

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

fn status_tile<'a>(label: &'a str, value: &'a str) -> Element<'a, Message> {
    let tone = status_tone(value);
    let dot = container(
        iced::widget::Space::new()
            .width(Length::Fixed(6.0))
            .height(Length::Fixed(6.0)),
    )
    .style(move |_| container::Style {
        background: Some(Background::Color(tone)),
        border: Border {
            radius: 3.0.into(),
            ..Default::default()
        },
        ..Default::default()
    });
    container(
        row![
            dot,
            column![
                text(label).size(10).color(MUTED),
                text(value.to_owned()).size(13).color(TEXT).width(Fill),
            ]
            .spacing(3)
            .width(Fill),
        ]
        .spacing(9)
        .width(Fill)
        .align_y(Alignment::Start),
    )
    .width(Fill)
    .padding([10, 12])
    .style(|_| container::Style {
        background: Some(Background::Color(TILE_BG)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn status_tone(value: &str) -> Color {
    let value = value.to_ascii_lowercase();
    if value.contains("unavailable")
        || value.contains("not ")
        || value.contains("could not")
        || value.contains("unreachable")
    {
        PROBLEM
    } else if value.contains("loaded")
        || value.contains("running")
        || value.contains("supported")
        || value.contains("available")
        || value.starts_with('v')
        || value.contains(" rpm")
        || value.contains("°c")
    {
        OK
    } else {
        MUTED
    }
}
