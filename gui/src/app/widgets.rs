use iced::widget::{button, canvas, column, container, row, slider, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme};

use iced_font_awesome::{fa_icon_brands, fa_icon_solid};

use crate::components;

use super::Message;
use super::charts::Sparkline;
use super::theme;

pub(super) fn rounded_avatar<'a>(
    handle: &'a iced::widget::image::Handle,
    size: f32,
    radius: f32,
) -> Element<'a, Message> {
    iced::widget::image(handle.clone())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(iced::ContentFit::Cover)
        .border_radius(radius)
        .into()
}

pub(super) fn sidebar_social_link(
    icon: &'static str,
    label: &'static str,
    url: &'static str,
    expanded: bool,
) -> Element<'static, Message> {
    let icon_view = match label {
        "GitHub" => fa_icon_brands::<Theme>("github")
            .size(16.0_f32)
            .style(theme::text_style),
        "Discord" => fa_icon_brands::<Theme>("discord")
            .size(16.0_f32)
            .style(theme::text_style),
        _ => fa_icon_solid::<Theme>(icon)
            .size(14.0_f32)
            .style(theme::text_style),
    };
    let contents: Element<'static, Message> = if expanded {
        row![icon_view, text(label).size(11).style(theme::text_style)]
            .spacing(6)
            .align_y(Alignment::Center)
            .into()
    } else {
        icon_view.into()
    };
    let link_contents = if expanded {
        container(contents).width(Fill).padding([7, 10])
    } else {
        container(contents)
            .width(Fill)
            .center_x(Fill)
            .padding([7, 4])
    };
    let link = button(link_contents)
        .width(Fill)
        .style(|theme, status| button::Style {
            text_color: theme::text(theme),
            background: Some(Background::Color(if status == button::Status::Hovered {
                theme::surface_hover(theme)
            } else {
                theme::surface(theme)
            })),
            border: Border {
                color: theme::border(theme),
                width: 0.7,
                radius: 9.into(),
            },
            ..Default::default()
        })
        .on_press(Message::OpenLink(url.to_owned()));
    if expanded {
        link.into()
    } else {
        iced::widget::tooltip(
            link,
            components::tooltip_label(label),
            iced::widget::tooltip::Position::Right,
        )
        .into()
    }
}

pub(super) fn primary_slider_style(theme: &Theme, _: slider::Status) -> slider::Style {
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(theme::accent(theme)),
                Background::Color(theme::secondary(theme)),
            ),
            width: 4.0,
            border: Border::default(),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 6.0 },
            background: Background::Color(theme::accent(theme)),
            border_width: 1.0,
            border_color: theme::accent(theme),
        },
    }
}

pub(super) fn color_slider(
    label: &'static str,
    value: u8,
    message: fn(u8) -> Message,
) -> Element<'static, Message> {
    row![
        text(label).size(13),
        slider(0..=255, value, message)
            .width(Fill)
            .style(primary_slider_style),
        text(value).size(12).width(28)
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

pub(super) fn status_row<'a>(label: &'a str, value: impl Into<String>) -> Element<'a, Message> {
    row![
        text(label)
            .size(12)
            .font(iced::font::Font {
                weight: iced::font::Weight::Medium,
                ..Default::default()
            })
            .style(theme::text_style)
            .width(Length::Shrink),
        text(value.into())
            .size(12)
            .style(theme::muted_text_style)
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill)
    .align_y(Alignment::Center)
    .into()
}

pub(super) fn panel<'a>(
    content: impl Into<Element<'a, Message>>,
) -> iced::widget::Container<'a, Message> {
    container(content)
        .width(Fill)
        .padding(18)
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

pub(super) fn compact_panel<'a>(
    content: impl Into<Element<'a, Message>>,
) -> iced::widget::Container<'a, Message> {
    container(content)
        .width(Fill)
        .padding(12)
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

pub(super) fn dashboard_metric(
    label: &'static str,
    value: String,
    detail: &str,
    icon: &'static str,
    accent: Color,
    values: Vec<Option<i32>>,
) -> Element<'static, Message> {
    let value_color = accent;
    compact_panel(
        column![
            row![
                container(text(" ").size(1))
                    .width(7)
                    .height(7)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(value_color)),
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: 4.into(),
                        },
                        ..Default::default()
                    }),
                text(label).size(11).color(value_color),
                iced::widget::Space::new().width(Fill),
                fa_icon_solid::<Theme>(icon).size(13.0_f32).color(accent)
            ]
            .spacing(7)
            .width(Fill)
            .align_y(Alignment::Center),
            row![
                text(value)
                    .size(23)
                    .font(iced::font::Font {
                        weight: iced::font::Weight::Semibold,
                        ..Default::default()
                    })
                    .style(theme::text_style),
                iced::widget::Space::new().width(Fill),
                canvas(Sparkline {
                    values,
                    color: accent,
                })
                .width(Length::Fixed(58.0))
                .height(Length::Fixed(27.0))
            ]
            .width(Fill)
            .align_y(Alignment::Center),
            text(detail.to_owned()).size(10).color(value_color),
        ]
        .spacing(7),
    )
    .width(Fill)
    .into()
}

pub(super) fn compact_badge(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(10).style(theme::text_style))
        .padding([6, 10])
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

pub(super) fn palette_swatches(color: Color) -> Element<'static, Message> {
    let current = (
        super::color::to_u8(color.r),
        super::color::to_u8(color.g),
        super::color::to_u8(color.b),
    );
    row(super::color::PALETTE
        .iter()
        .map(|&(red, green, blue)| {
            palette_button(red, green, blue, (red, green, blue) == current)
        })
        .collect::<Vec<_>>())
    .spacing(7)
    .width(Fill)
    .wrap()
    .vertical_spacing(7)
    .into()
}

pub(super) fn palette_button(
    red: u8,
    green: u8,
    blue: u8,
    selected: bool,
) -> Element<'static, Message> {
    let swatch = Color::from_rgb8(red, green, blue);
    let content: Element<'static, Message> = if selected {
        let luminance =
            (299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue)) / 1000;
        let check_color = if luminance > 140 {
            Color::from_rgb8(20, 20, 20)
        } else {
            Color::from_rgb8(245, 245, 245)
        };
        fa_icon_solid::<Theme>("check")
            .size(8.0_f32)
            .color(check_color)
            .into()
    } else {
        text(" ").size(12).into()
    };
    button(
        container(content)
            .width(15)
            .height(15)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |theme| container::Style {
                background: Some(Background::Color(swatch)),
                border: Border {
                    color: if selected {
                        theme::accent(theme)
                    } else {
                        theme::text(theme)
                    },
                    width: if selected { 2.0 } else { 1.0 },
                    radius: 4.into(),
                },
                ..Default::default()
            }),
    )
    .padding(3)
    .style(|_, _| button::Style {
        background: None,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 4.into(),
        },
        ..Default::default()
    })
    .on_press(Message::ApplyPalette(red, green, blue))
    .into()
}

pub(super) fn curve_slider(
    label: &'static str,
    range: std::ops::RangeInclusive<u8>,
    value: u8,
    index: usize,
    enabled: bool,
) -> Element<'static, Message> {
    let value_label = if index % 4 == 0 || index % 4 == 2 {
        format!("{value}°C")
    } else {
        format!("{value}%")
    };
    let slider = slider(range, value, move |value| {
        if enabled {
            Message::SetFanCurveValue(index, value)
        } else {
            Message::Noop
        }
    })
    .width(Fill)
    .style(move |theme, _| {
        let slider_color = if enabled {
            theme::accent(theme)
        } else {
            theme::muted(theme)
        };
        iced::widget::slider::Style {
            rail: iced::widget::slider::Rail {
                backgrounds: (
                    Background::Color(if enabled {
                        theme::accent(theme)
                    } else {
                        theme::muted(theme)
                    }),
                    Background::Color(theme::secondary(theme)),
                ),
                width: 4.0,
                border: Border::default(),
            },
            handle: iced::widget::slider::Handle {
                shape: iced::widget::slider::HandleShape::Circle { radius: 6.0 },
                background: Background::Color(slider_color),
                border_width: 1.0,
                border_color: if enabled {
                    slider_color
                } else {
                    theme::border(theme)
                },
            },
        }
    });
    let controls = row![
        text(label)
            .size(12)
            .style(theme::muted_text_style)
            .width(160),
        slider
    ];
    controls
        .push(
            text(value_label)
                .size(12)
                .style(move |theme| iced::widget::text::Style {
                    color: Some(if enabled {
                        theme::text(theme)
                    } else {
                        theme::muted(theme)
                    }),
                })
                .width(48),
        )
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
}

pub(super) fn panel_style(theme: &Theme, color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: theme::border(theme),
            width: 1.0,
            radius: 0.into(),
        },
        ..Default::default()
    }
}
