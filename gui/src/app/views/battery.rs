use iced::widget::{checkbox, column, container, pick_list, progress_bar, row, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Theme};

use crate::battery::BatteryDetails;
use crate::components;

use super::super::theme;
use super::super::widgets::{panel, status_row};
use super::super::{ControlCenter, Message};

const CAPACITY_FIELDS: &[(&str, &str)] = &[
    ("Remaining capacity", "Remaining capacity"),
    ("Full charge capacity", "Full charge capacity"),
    ("Design capacity", "Design capacity"),
    ("Capacity vs. design", "Full capacity vs. design"),
];

const ELECTRICAL_FIELDS: &[(&str, &str)] = &[
    ("Voltage", "Voltage"),
    ("Current", "Current"),
    ("Power", "Power"),
    ("Estimated time", "Estimated time"),
    ("Temperature", "Temperature"),
    ("Charge cycles", "Charge cycles"),
];

const DEVICE_FIELDS: &[(&str, &str)] = &[
    ("Chemistry", "Chemistry"),
    ("Manufacturer", "Manufacturer"),
    ("Model", "Model"),
];

impl ControlCenter {
    pub(super) fn battery_view(&self) -> Element<'_, Message> {
        let mut content = column![].spacing(14).width(Fill);

        if self.battery_details.is_empty() {
            content = content.push(empty_battery_card(
                self.hardware_capabilities.flexicharger,
                self.hardware_capabilities.battery_health_mode,
            ));
        } else {
            for battery in &self.battery_details {
                content = content.push(battery_summary(battery));
            }
        }

        if self.hardware_capabilities.battery_health_mode {
            content = content.push(battery_health_mode_panel(self));
        }

        if self.hardware_capabilities.flexicharger {
            content = content.push(flexicharger_panel(self));
        }

        for battery in &self.battery_details {
            content = content.push(
                row![
                    detail_group("Capacity", battery, CAPACITY_FIELDS),
                    detail_group("Electrical and thermal", battery, ELECTRICAL_FIELDS),
                ]
                .spacing(12)
                .width(Fill),
            );

            if has_any_value(battery, DEVICE_FIELDS) {
                content = content.push(detail_group("Battery device", battery, DEVICE_FIELDS));
            }
        }

        content.into()
    }
}

fn battery_health_mode_panel(app: &ControlCenter) -> Element<'_, Message> {
    let mut content = column![
        row![
            column![
                components::section_title("Battery health mode"),
                components::section_hint(
                    "Firmware-managed charging behavior exposed by this laptop's battery driver."
                ),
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
    .spacing(12);

    match &app.battery_health_mode_status {
        Some(Ok(enabled)) => {
            content = content.push(
                row![
                    metric_tile(
                        "Current mode",
                        if *enabled {
                            "Long Life".to_owned()
                        } else {
                            "Standard".to_owned()
                        },
                        "Reported by the kernel battery driver",
                        *enabled,
                    ),
                    surface_card(
                        checkbox(*enabled)
                            .label("Use Long Life mode")
                            .size(14)
                            .style(components::primary_checkbox_style)
                            .on_toggle(Message::SetBatteryHealthMode),
                        14,
                    )
                    .width(Fill),
                ]
                .spacing(10)
                .width(Fill),
            );
        }
        Some(Err(error)) => {
            content = content.push(
                text(format!("Could not read battery health mode: {error}"))
                    .size(12)
                    .style(theme::muted_text_style),
            );
        }
        None => {
            content = content.push(
                text("Battery health mode has not been read yet.")
                    .size(12)
                    .style(theme::muted_text_style),
            );
        }
    }

    if !app.battery_health_mode_apply_status.is_empty() {
        content = content.push(
            text(&app.battery_health_mode_apply_status)
                .size(11)
                .style(theme::muted_text_style),
        );
    }

    panel(content).into()
}

fn battery_summary(battery: &BatteryDetails) -> Element<'_, Message> {
    let charge = field_value(battery, "Charge level");
    let charge_percent = charge
        .and_then(|value| value.trim_end_matches('%').parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .map(|value| value.clamp(0.0, 100.0));
    let charge_label = charge
        .and_then(|value| value.strip_suffix('%'))
        .unwrap_or("—");
    let status = field_value(battery, "Status");

    let charge_meter: Element<'_, Message> = if let Some(value) = charge_percent {
        progress_bar(0.0..=100.0, value)
            .length(Fill)
            .girth(8)
            .style(|theme| iced::widget::progress_bar::Style {
                background: Background::Color(theme::secondary(theme)),
                bar: Background::Color(theme::accent(theme)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 5.into(),
                },
            })
            .into()
    } else {
        text("Charge level is not reported")
            .size(11)
            .style(theme::muted_text_style)
            .into()
    };

    let mut content = column![
        row![
            column![
                row![accent_dot(false), components::caption("Battery"),]
                    .spacing(8)
                    .align_y(Alignment::Center),
                text(&battery.device).size(15).style(theme::text_style),
            ]
            .spacing(5),
            iced::widget::Space::new().width(Fill),
            status_badge(status),
        ]
        .width(Fill)
        .align_y(Alignment::Center),
        row![
            column![
                row![
                    text(charge_label)
                        .size(42)
                        .font(iced::font::Font {
                            weight: iced::font::Weight::Semibold,
                            ..Default::default()
                        })
                        .style(theme::text_style),
                    text(if charge.is_some() { "%" } else { "" })
                        .size(16)
                        .style(theme::muted_text_style),
                ]
                .align_y(Alignment::End),
                components::caption("Charge level"),
            ]
            .spacing(2),
            column![
                row![
                    text("0%").size(10).style(theme::muted_text_style),
                    iced::widget::Space::new().width(Fill),
                    text("100%").size(10).style(theme::muted_text_style),
                ]
                .width(Fill),
                charge_meter,
            ]
            .spacing(8)
            .width(Fill),
        ]
        .spacing(24)
        .align_y(Alignment::Center)
        .width(Fill),
    ]
    .spacing(14);

    content = content.push(
        row![
            metric_tile(
                "Remaining capacity",
                value_or_not_reported(field_value(battery, "Remaining capacity")),
                "Current available energy",
                false,
            ),
            metric_tile(
                "Capacity vs. design",
                value_or_not_reported(field_value(battery, "Full capacity vs. design")),
                "Full capacity compared with design",
                true,
            ),
            metric_tile(
                "Time estimate",
                value_or_not_reported(field_value(battery, "Estimated time")),
                "Approximate, when available",
                false,
            ),
        ]
        .spacing(10)
        .width(Fill),
    );

    surface_card(content, 18).into()
}

fn flexicharger_panel(app: &ControlCenter) -> Element<'_, Message> {
    let mut content = column![
        row![
            column![
                components::section_title("FlexiCharger"),
                components::section_hint(
                    "Firmware charging window. Only percentages reported by this laptop are offered."
                ),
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
    .spacing(12);

    match &app.battery_status {
        Some(Ok((enabled, start, stop, starts, stops))) => {
            content = content.push(
                row![
                    metric_tile(
                        "Firmware mode",
                        format!(
                            "{} · {start}%–{stop}%",
                            if *enabled { "Custom" } else { "Full charge" }
                        ),
                        "Current setting reported by the laptop",
                        false,
                    ),
                    surface_card(
                        checkbox(app.battery_custom)
                            .label("Use custom charging limits")
                            .size(14)
                            .style(components::primary_checkbox_style)
                            .on_toggle(Message::BatteryCustomChanged),
                        14,
                    )
                    .width(Fill),
                ]
                .spacing(10)
                .width(Fill),
            );

            if app.battery_custom {
                content = content.push(
                    row![
                        threshold_card(
                            "Start charging below",
                            app.battery_start,
                            starts,
                            Message::BatteryStartChanged,
                        ),
                        threshold_card(
                            "Stop charging at",
                            app.battery_stop,
                            stops,
                            Message::BatteryStopChanged,
                        ),
                    ]
                    .spacing(10)
                    .width(Fill),
                );
            }

            let valid = !app.battery_custom
                || (starts.contains(&app.battery_start)
                    && stops.contains(&app.battery_stop)
                    && app.battery_start < app.battery_stop);
            let validation_message: Element<'_, Message> = if !valid {
                text("Choose a start percentage below the stop percentage.")
                    .size(11)
                    .style(|theme: &Theme| iced::widget::text::Style {
                        color: Some(theme.palette().warning),
                    })
                    .into()
            } else {
                iced::widget::Space::new().into()
            };

            content = content.push(
                row![
                    validation_message,
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_button(
                        "Apply charging limits",
                        valid.then_some(Message::ApplyBatteryLimits),
                    ),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Fill),
            );
        }
        Some(Err(error)) => {
            content = content.push(
                text(format!("Could not read FlexiCharger: {error}"))
                    .size(12)
                    .style(theme::muted_text_style),
            );
        }
        None => {
            content = content.push(
                text("FlexiCharger has not been read yet.")
                    .size(12)
                    .style(theme::muted_text_style),
            );
        }
    }

    if !app.battery_apply_status.is_empty() {
        content = content.push(
            text(&app.battery_apply_status)
                .size(11)
                .style(theme::muted_text_style),
        );
    }

    panel(content).into()
}

fn detail_group<'a>(
    title: &'static str,
    battery: &'a BatteryDetails,
    fields: &'static [(&'static str, &'static str)],
) -> Element<'a, Message> {
    let mut readings = column![].spacing(10);
    let mut count = 0;

    for &(label, field) in fields {
        if let Some(value) = field_value(battery, field) {
            readings = readings.push(status_row(label, value.to_owned()));
            count += 1;
        }
    }

    if count == 0 {
        readings = readings.push(components::section_hint("No readings reported."));
    }

    surface_card(
        column![components::section_title(title), readings].spacing(12),
        16,
    )
    .into()
}

fn empty_battery_card(
    flexicharger_available: bool,
    battery_health_mode_available: bool,
) -> Element<'static, Message> {
    let hint = if flexicharger_available || battery_health_mode_available {
        "Firmware charging controls remain available below when this laptop exposes them."
    } else {
        "Battery telemetry is read-only on this model."
    };
    surface_card(
        column![
            row![
                accent_dot(false),
                components::section_title("Battery telemetry"),
            ]
            .spacing(9)
            .align_y(Alignment::Center),
            text("No battery readings are available from Linux right now.")
                .size(13)
                .style(theme::text_style),
            components::section_hint(hint),
        ]
        .spacing(9),
        18,
    )
    .into()
}

fn threshold_card(
    label: &'static str,
    selected: u8,
    options: &[u8],
    message: fn(u8) -> Message,
) -> Element<'static, Message> {
    surface_card(
        column![
            components::caption(label),
            pick_list(options.to_vec(), Some(selected), message)
                .padding([7, 12])
                .menu_window_padding(8)
                .text_size(12)
                .width(Fill)
                .style(components::compact_pick_list_style)
                .menu_style(components::compact_pick_list_menu_style),
        ]
        .spacing(8),
        12,
    )
    .width(Fill)
    .into()
}

fn metric_tile(
    label: &'static str,
    value: String,
    hint: &'static str,
    warm_accent: bool,
) -> Element<'static, Message> {
    container(
        column![
            row![
                accent_dot(warm_accent),
                text(label)
                    .size(9)
                    .style(move |theme| iced::widget::text::Style {
                        color: Some(metric_accent(theme, warm_accent)),
                    }),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
            text(value)
                .size(14)
                .font(iced::font::Font {
                    weight: iced::font::Weight::Semibold,
                    ..Default::default()
                })
                .style(theme::text_style),
            text(hint).size(10).style(theme::muted_text_style),
        ]
        .spacing(5),
    )
    .width(Fill)
    .padding(12)
    .style(|theme| container::Style {
        background: Some(Background::Color(theme::secondary(theme))),
        border: Border {
            color: theme::border(theme),
            width: 0.6,
            radius: 10.into(),
        },
        ..Default::default()
    })
    .into()
}

fn status_badge(status: Option<&str>) -> Element<'static, Message> {
    let reported = status.is_some();
    let not_charging = status.is_some_and(|value| value.eq_ignore_ascii_case("not charging"));
    let label = status.unwrap_or("Status not reported").to_owned();

    container(
        row![
            accent_dot(not_charging),
            text(label)
                .size(10)
                .style(move |theme| iced::widget::text::Style {
                    color: Some(if reported {
                        if not_charging {
                            theme::tertiary(theme)
                        } else {
                            theme::accent(theme)
                        }
                    } else {
                        theme::muted(theme)
                    }),
                }),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .padding([7, 10])
    .style(|theme| container::Style {
        background: Some(Background::Color(theme::secondary(theme))),
        border: Border {
            color: theme::border(theme),
            width: 0.6,
            radius: 12.into(),
        },
        ..Default::default()
    })
    .into()
}

fn accent_dot(warm_accent: bool) -> Element<'static, Message> {
    container(text(" ").size(1))
        .width(7)
        .height(7)
        .style(move |theme| container::Style {
            background: Some(Background::Color(metric_accent(theme, warm_accent))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.into(),
            },
            ..Default::default()
        })
        .into()
}

fn metric_accent(theme: &Theme, warm_accent: bool) -> Color {
    if warm_accent {
        theme::tertiary(theme)
    } else {
        theme::accent(theme)
    }
}

fn surface_card<'a>(
    content: impl Into<Element<'a, Message>>,
    padding: u16,
) -> iced::widget::Container<'a, Message> {
    container(content)
        .width(Fill)
        .padding(padding)
        .style(|theme| container::Style {
            background: Some(Background::Color(theme::surface(theme))),
            border: Border {
                color: theme::border(theme),
                width: 0.7,
                radius: 14.into(),
            },
            ..Default::default()
        })
}

fn field_value<'a>(battery: &'a BatteryDetails, field: &str) -> Option<&'a str> {
    battery
        .rows
        .iter()
        .find(|(label, _)| label == field)
        .map(|(_, value)| value.as_str())
}

fn has_any_value(battery: &BatteryDetails, fields: &[(&str, &str)]) -> bool {
    fields
        .iter()
        .any(|(_, field)| field_value(battery, field).is_some())
}

fn value_or_not_reported(value: Option<&str>) -> String {
    value.unwrap_or("Not reported").to_owned()
}
