use iced::widget::{checkbox, column, container, row, slider, text};
// use iced::widget::button; // Retained for the temporarily hidden app icon card.
use iced::{Alignment, Background, Border, Color, Element, Fill, Length};

use crate::{about, components};

use super::super::theme::{self, ColorTheme, ThemePreference};
use super::super::widgets::panel;
use super::super::{ControlCenter, Message, SettingsTab};

const STATUS_COLUMNS: usize = 2;
const OK: Color = Color::from_rgb(0.32, 0.72, 0.45);
const PROBLEM: Color = Color::from_rgb(0.86, 0.32, 0.32);

#[derive(Clone, Copy)]
enum StatusTone {
    Ok,
    Problem,
    Neutral,
}

impl ControlCenter {
    pub(super) fn settings_view(&self) -> Element<'_, Message> {
        let tabs = row![
            components::choice_button(
                "General",
                self.settings_tab == SettingsTab::General,
                Message::SetSettingsTab(SettingsTab::General),
            ),
            components::choice_button(
                "Updates",
                self.settings_tab == SettingsTab::Updates,
                Message::SetSettingsTab(SettingsTab::Updates),
            ),
            components::choice_button(
                "Appearance",
                self.settings_tab == SettingsTab::Appearance,
                Message::SetSettingsTab(SettingsTab::Appearance),
            ),
            components::choice_button(
                "Notifications",
                self.settings_tab == SettingsTab::Notifications,
                Message::SetSettingsTab(SettingsTab::Notifications),
            ),
        ]
        .spacing(8);

        let content = match self.settings_tab {
            SettingsTab::General => self.general_settings_view(),
            SettingsTab::Updates => self.updates_view(),
            SettingsTab::Appearance => self.appearance_view(),
            SettingsTab::Notifications => self.notifications_view(),
        };

        column![tabs, content].spacing(14).width(Fill).into()
    }

    fn appearance_view(&self) -> Element<'_, Message> {
        let appearance_choices = row(ThemePreference::ALL
            .into_iter()
            .map(|preference| {
                components::choice_button(
                    preference.label(),
                    self.theme_preference == preference,
                    Message::SetThemePreference(preference),
                )
            })
            .collect::<Vec<_>>())
        .spacing(8);

        let appearance_card = panel(
            column![
                components::section_title("Theme"),
                components::section_hint(
                    "Choose whether AcerCtl uses its dark appearance, light appearance, or follows your desktop."
                ),
                appearance_choices,
                components::section_hint(
                    "System follows the desktop light/dark preference. If it cannot be read, AcerCtl uses Dark."
                ),
            ]
            .spacing(10),
        );

        let color_choice_row = |themes: &[ColorTheme]| {
            row(themes
                .iter()
                .copied()
                .map(|color_theme| {
                    components::choice_button(
                        color_theme.label(),
                        self.color_theme == color_theme,
                        Message::SetColorTheme(color_theme),
                    )
                })
                .collect::<Vec<_>>())
            .spacing(8)
        };
        let color_themes = ColorTheme::ALL;
        let color_choices = column![
            color_choice_row(&color_themes[..4]),
            color_choice_row(&color_themes[4..]),
        ]
        .spacing(8);

        let color_card = panel(
            column![
                components::section_title("Color theme"),
                components::section_hint("Choose the accent colors used across AcerCtl."),
                color_choices,
            ]
            .spacing(10),
        );

        /* Temporarily hidden while app icon changes are investigated. Keep this UI for restoration.
        let icon_choices = row(crate::app_icon::AppIcon::ALL
            .into_iter()
            .map(|icon| app_icon_choice(icon, self.app_icon == icon))
            .collect::<Vec<_>>())
        .spacing(10)
        .width(Fill);
        let icon_card = panel(
            column![
                components::section_title("App icon"),
                components::section_hint(
                    "Used by the app window, notifications, and app launcher. The tray keeps its monochrome icon. Existing desktop shortcuts or cached menus may need refreshing."
                ),
                icon_choices,
            ]
            .spacing(10),
        );
        */

        column![appearance_card, color_card]
            .spacing(14)
            .width(Fill)
            .into()
    }

    fn general_settings_view(&self) -> Element<'_, Message> {
        let behavior = panel(column![components::section_title("Window behavior"),
            checkbox(self.minimize_to_tray)
                .label("Minimize to system tray when closing the window")
                .style(components::primary_checkbox_style)
                .on_toggle(Message::MinimizeToTrayChanged),
            components::section_hint("The background service starts at login when tray mode, a keyboard effect, keyboard inactivity dimming, saved system controls, or desktop notifications are enabled.")
        ].spacing(9));

        let installation_id = self.installation_id.as_deref().unwrap_or("Unavailable");
        let copied = self.installation_copied_at.is_some();
        let telemetry_card = panel(column![
            components::section_title("Anonymous installation count"),
            components::section_hint("AcerCtl creates a random installation ID and sends a one-way hash once to count unique installations. No device details, hardware readings, settings, or activity history are sent. Cloudflare may process standard connection metadata when the request is made."),
            row![
                text("Your installation ID").size(11).style(theme::muted_text_style),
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
            text(installation_id).size(12).style(theme::text_style),
            text(&self.telemetry_status).size(12).style(theme::muted_text_style),
        ].spacing(8));

        let report_copied = self.diagnostic_copied_at.is_some();
        let status = column![
            row![
                components::section_title("System status"),
                iced::widget::Space::new().width(Fill),
                components::compact_action_icon_button(
                    if report_copied { "check" } else { "copy" },
                    if report_copied {
                        "Copied"
                    } else {
                        "Copy report"
                    },
                    Some(Message::CopyDiagnosticReport)
                ),
                components::compact_action_icon_button(
                    "rotate",
                    "Refresh",
                    Some(Message::RefreshStatus)
                )
            ]
            .spacing(8)
            .width(Fill)
            .align_y(Alignment::Center),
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

        column![behavior, telemetry_card, status_card]
            .spacing(14)
            .width(Fill)
            .into()
    }

    fn updates_view(&self) -> Element<'_, Message> {
        let mut updates = column![
            components::section_title("Updates"),
            components::section_hint("When update notifications are enabled, AcerCtl checks in the background once a day and notifies once for each new release. You can also check manually; download and installation remain manual."),
            components::compact_action_button(
                if self.update_checking {
                    "Checking…"
                } else {
                    "Check for updates"
                },
                (!self.update_checking).then_some(Message::CheckUpdates)
            ),
            text(&self.update_status).size(12).style(theme::muted_text_style)
        ]
        .spacing(9);
        if let Some(release) = &self.latest_release {
            updates = updates.push(components::compact_action_button(
                "View release and downloads",
                Some(Message::OpenRelease(release.html_url.clone())),
            ));
        } else if !self.update_checking
            && self.update_status
                != "Automatic checks run daily in the background when update notifications are enabled."
        {
            updates = updates.push(components::compact_action_button(
                "Open project releases",
                Some(Message::OpenRelease(about::RELEASES_PAGE_URL.to_owned())),
            ));
        }
        let updates_card = panel(updates);

        let notes_action = if self.release_notes_checking {
            "Loading…"
        } else if self.release_notes.is_some() {
            "Refresh notes"
        } else if self.release_notes_attempted {
            "Try again"
        } else {
            "Fetch release notes"
        };
        let mut notes = column![
            row![
                components::section_title("What's new?"),
                iced::widget::Space::new().width(Fill),
                components::compact_action_button(
                    notes_action,
                    (!self.release_notes_checking).then_some(Message::RefreshReleaseNotes),
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
            components::section_hint("Release notes are matched to the installed AcerCtl version and its GitHub release tag."),
        ]
        .spacing(9);
        if let Some(release) = &self.release_notes {
            let title = release
                .name
                .as_deref()
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(&release.tag_name);
            notes = notes.push(
                text(format!("{} · {title}", release.tag_name))
                    .size(13)
                    .style(theme::text_style),
            );
            if self.release_notes_items.is_empty() {
                notes = notes.push(components::section_hint(&self.release_notes_status));
            } else {
                notes = notes.push(
                    iced::widget::markdown::view(&self.release_notes_items, self.iced_theme())
                        .map(Message::OpenLink),
                );
            }
            notes = notes.push(components::compact_action_button(
                "View this release on GitHub",
                Some(Message::OpenRelease(release.html_url.clone())),
            ));
        } else {
            notes = notes.push(components::section_hint(&self.release_notes_status));
        }

        column![updates_card, panel(notes)]
            .spacing(14)
            .width(Fill)
            .into()
    }

    fn notifications_view(&self) -> Element<'_, Message> {
        use crate::notifications::Kind;

        let background = panel(
            column![
                row![
                    components::section_title("Background failures"),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        "Test",
                        Some(Message::TestNotification(Kind::BackgroundFailures)),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                checkbox(self.notification_preferences.background_failures)
                    .label("Notify when a background feature fails")
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetNotificationEnabled(Kind::BackgroundFailures, enabled)
                    }),
                components::section_hint(
                    "Covers failures while restoring saved system controls, running keyboard effects, or keeping the tray service active. Repeated copies of the same failure are suppressed."
                ),
            ]
            .spacing(9),
        );

        let cpu_temperature = panel(
            column![
                row![
                    components::section_title("Processor temperature"),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        "Test",
                        Some(Message::TestNotification(Kind::CpuTemperature)),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                row![
                    checkbox(self.notification_preferences.cpu_temperature)
                        .label("Enable processor temperature alerts")
                        .style(components::primary_checkbox_style)
                        .on_toggle(|enabled| {
                            Message::SetNotificationEnabled(Kind::CpuTemperature, enabled)
                        }),
                    iced::widget::Space::new().width(Fill),
                    text(format!(
                        "{}°C",
                        self.notification_preferences.cpu_threshold_c
                    ))
                    .size(12)
                    .style(theme::text_style),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                slider(
                    70..=105,
                    self.notification_preferences.cpu_threshold_c,
                    Message::SetCpuNotificationThreshold,
                )
                .step(1),
                components::section_hint(
                    "Alerts fire once at the limit and rearm after cooling by 5°C. Set the limit from 70°C to 105°C."
                ),
            ]
            .spacing(9),
        );
        let gpu_temperature = panel(
            column![
                row![
                    components::section_title("Graphics processor temperature"),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        "Test",
                        Some(Message::TestNotification(Kind::GpuTemperature)),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                row![
                    checkbox(self.notification_preferences.gpu_temperature)
                        .label("Enable graphics processor temperature alerts")
                        .style(components::primary_checkbox_style)
                        .on_toggle(|enabled| {
                            Message::SetNotificationEnabled(Kind::GpuTemperature, enabled)
                        }),
                    iced::widget::Space::new().width(Fill),
                    text(format!(
                        "{}°C",
                        self.notification_preferences.gpu_threshold_c
                    ))
                    .size(12)
                    .style(theme::text_style),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                slider(
                    70..=105,
                    self.notification_preferences.gpu_threshold_c,
                    Message::SetGpuNotificationThreshold,
                )
                .step(1),
                components::section_hint(
                    "Alerts fire once at the limit and rearm after cooling by 5°C. Set the limit from 70°C to 105°C."
                ),
            ]
            .spacing(9),
        );

        let updates = panel(
            column![
                row![
                    components::section_title("Software updates"),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        "Test",
                        Some(Message::TestNotification(Kind::Updates)),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                checkbox(self.notification_preferences.updates)
                    .label("Notify when a new AcerCtl release is available")
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| Message::SetNotificationEnabled(Kind::Updates, enabled)),
                components::section_hint(
                    "The background service checks once per day and sends one notification for each release. Downloads and installation stay manual."
                ),
            ]
            .spacing(9),
        );

        let tray_switches = panel(
            column![
                row![
                    components::section_title("Tray switches"),
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        "Test",
                        Some(Message::TestNotification(Kind::TraySwitchResults)),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
                checkbox(self.notification_preferences.tray_switch_results)
                    .label("Notify when a tray preset or performance mode is switched")
                    .style(components::primary_checkbox_style)
                    .on_toggle(|enabled| {
                        Message::SetNotificationEnabled(Kind::TraySwitchResults, enabled)
                    }),
                components::section_hint(
                    "Reports whether a preset or performance mode selected from the tray was applied successfully."
                ),
            ]
            .spacing(9),
        );

        column![
            background,
            cpu_temperature,
            gpu_temperature,
            tray_switches,
            updates,
        ]
        .spacing(14)
        .width(Fill)
        .into()
    }
}

/* Temporarily hidden with the app icon card; keep this helper for later restoration.
fn app_icon_choice(icon: crate::app_icon::AppIcon, selected: bool) -> Element<'static, Message> {
    let preview = iced::widget::image(iced::widget::image::Handle::from_bytes(
        icon.image_bytes().to_vec(),
    ))
    .width(Length::Fixed(54.0))
    .height(Length::Fixed(54.0));
    button(
        column![
            preview,
            text(icon.label()).size(11).style(theme::text_style),
        ]
        .spacing(8)
        .align_x(Alignment::Center),
    )
    .padding(10)
    .width(Fill)
    .style(move |palette, status| button::Style {
        text_color: theme::text(palette),
        background: Some(Background::Color(if selected {
            theme::secondary(palette)
        } else if status == button::Status::Hovered {
            theme::surface_hover(palette)
        } else {
            theme::surface(palette)
        })),
        border: Border {
            color: if selected {
                theme::accent(palette)
            } else {
                theme::border(palette)
            },
            width: if selected { 1.5 } else { 1.0 },
            radius: 9.into(),
        },
        ..Default::default()
    })
    .on_press(Message::SetAppIcon(icon))
    .into()
}
*/

fn status_tile<'a>(label: &'a str, value: &'a str) -> Element<'a, Message> {
    let tone = status_tone(value);
    let dot = container(
        iced::widget::Space::new()
            .width(Length::Fixed(6.0))
            .height(Length::Fixed(6.0)),
    )
    .style(move |theme| {
        let color = match tone {
            StatusTone::Ok => OK,
            StatusTone::Problem => PROBLEM,
            StatusTone::Neutral => super::super::theme::muted(theme),
        };
        container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: 3.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    });
    container(
        row![
            dot,
            column![
                text(label).size(10).style(theme::muted_text_style),
                text(value.to_owned())
                    .size(13)
                    .style(theme::text_style)
                    .width(Fill),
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
    .style(|theme| container::Style {
        background: Some(Background::Color(super::super::theme::surface_hover(theme))),
        border: Border {
            color: super::super::theme::border(theme),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn status_tone(value: &str) -> StatusTone {
    let value = value.to_ascii_lowercase();
    if value.contains("unavailable")
        || value.contains("not ")
        || value.contains("could not")
        || value.contains("unreachable")
    {
        StatusTone::Problem
    } else if value.contains("loaded")
        || value.contains("running")
        || value.contains("supported")
        || value.contains("available")
        || value.starts_with('v')
        || value.contains(" rpm")
        || value.contains("°c")
    {
        StatusTone::Ok
    } else {
        StatusTone::Neutral
    }
}
