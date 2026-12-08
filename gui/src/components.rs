use iced::font::{Font, Weight};
use iced::widget::text;
use iced::widget::{button, checkbox, container, pick_list, row};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme};
use iced_font_awesome::fa_icon_solid;

use crate::app::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FanMode {
    Auto,
    Max,
    Custom,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationMode {
    Off,
    Breathing,
    Rainbow,
}

/// Typography scale shared by every page. Keep new text inside these roles.
pub const TITLE_SIZE: f32 = 14.0;
pub const FIELD_SIZE: f32 = 13.0;
pub const BODY_SIZE: f32 = 12.0;
pub const CAPTION_SIZE: f32 = 11.0;

pub fn section_title<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label).size(TITLE_SIZE).color(TEXT)
}

pub fn field_label<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label).size(FIELD_SIZE).color(TEXT)
}

pub fn section_hint<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label).size(BODY_SIZE).color(MUTED)
}

pub fn caption<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label).size(CAPTION_SIZE).color(MUTED)
}

pub const PRIMARY_WHITE: Color = Color::from_rgb(0.985, 0.985, 0.985);
pub const DARK_CHARCOAL: Color = Color::from_rgb(0.180, 0.180, 0.180);
pub const MUTED_GRAY: Color = Color::from_rgb(0.565, 0.565, 0.565);
pub const SILVER_GRAY: Color = Color::from_rgb(0.750, 0.750, 0.750);
pub const SOFT_WHITE: Color = Color::from_rgb(0.900, 0.900, 0.900);

const ACCENT: Color = PRIMARY_WHITE;
const ACCENT_FOREGROUND: Color = Color::from_rgb(0.059, 0.059, 0.059);
const SURFACE: Color = Color::from_rgb(0.086, 0.086, 0.086);
const SURFACE_HOVER: Color = Color::from_rgb(0.145, 0.145, 0.145);
const BORDER: Color = Color::from_rgb(0.180, 0.180, 0.180);
const TEXT: Color = Color::from_rgb(0.953, 0.953, 0.953);
const MUTED: Color = Color::from_rgb(0.565, 0.565, 0.565);
const TRANSPARENT: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.0);

pub fn sidebar_button(
    icon_name: &'static str,
    label: &'static str,
    selected: bool,
    collapsed: bool,
    message: Message,
) -> Element<'static, Message> {
    let label_color = if selected { ACCENT_FOREGROUND } else { MUTED };
    let regular_font = Font {
        family: iced::font::Family::Name("DM Sans"),
        weight: Weight::Normal,
        ..Font::default()
    };

    let bold_font = Font {
        family: iced::font::Family::Name("DM Sans"),
        weight: Weight::Semibold,
        ..Font::default()
    };

    let contents: Element<'static, Message> = if collapsed {
        container(
            fa_icon_solid::<Theme>(icon_name)
                .size(16.0_f32)
                .color(label_color),
        )
        .width(Fill)
        .center_x(Fill)
        .padding([4, 0])
        .into()
    } else {
        container(
            row![
                fa_icon_solid::<Theme>(icon_name)
                    .size(15.0_f32)
                    .color(label_color),
                text(label)
                    .size(14)
                    .font(if selected { bold_font } else { regular_font })
                    .color(label_color),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .padding([4, 0])
        .into()
    };
    let button = button(contents)
        .width(Fill)
        .padding([8, 10])
        .style(move |_, status| button_style(selected, collapsed, status))
        .on_press(message);
    if collapsed {
        iced::widget::tooltip(
            button,
            tooltip_label(label),
            iced::widget::tooltip::Position::Right,
        )
        .into()
    } else {
        button.into()
    }
}

pub fn choice_button(
    label: &'static str,
    selected: bool,
    message: Message,
) -> Element<'static, Message> {
    button(
        container(text(label).size(14))
            .width(Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(Length::Fixed(104.0))
    .padding([9, 0])
    .style(move |_, status| button_style(selected, false, status))
    .on_press(message)
    .into()
}

fn compact_action_style(_: &Theme, status: button::Status) -> button::Style {
    let disabled = status == button::Status::Disabled;
    let hovered = status == button::Status::Hovered;
    button::Style {
        text_color: if disabled {
            MUTED
        } else if hovered {
            ACCENT_FOREGROUND
        } else {
            TEXT
        },
        background: Some(Background::Color(if disabled {
            SURFACE
        } else if hovered {
            PRIMARY_WHITE
        } else {
            SURFACE_HOVER
        })),
        border: Border {
            color: if disabled { BORDER } else { DARK_CHARCOAL },
            width: 1.0,
            radius: 8.into(),
        },
        ..Default::default()
    }
}

pub fn compact_action_button<'a>(
    label: impl Into<String> + 'a,
    message: Option<Message>,
) -> Element<'a, Message> {
    button(text(label.into()).size(12))
        .padding([7, 12])
        .style(compact_action_style)
        .on_press_maybe(message)
        .into()
}

pub fn compact_pick_list_style(_: &Theme, status: pick_list::Status) -> pick_list::Style {
    let (text_color, background, border_color, handle_color) = match status {
        pick_list::Status::Active => (TEXT, SURFACE_HOVER, DARK_CHARCOAL, MUTED),
        pick_list::Status::Hovered => (
            ACCENT_FOREGROUND,
            PRIMARY_WHITE,
            PRIMARY_WHITE,
            ACCENT_FOREGROUND,
        ),
        pick_list::Status::Opened { .. } => (TEXT, SURFACE, BORDER, MUTED),
    };
    pick_list::Style {
        text_color,
        placeholder_color: MUTED,
        handle_color,
        background: Background::Color(background),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 8.into(),
        },
    }
}

pub fn compact_pick_list_menu_style(_: &Theme) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: Background::Color(SURFACE),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.into(),
        },
        text_color: TEXT,
        selected_text_color: ACCENT_FOREGROUND,
        selected_background: Background::Color(PRIMARY_WHITE),
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
    }
}

pub fn compact_action_icon_button(
    icon: &'static str,
    label: &'static str,
    message: Option<Message>,
) -> Element<'static, Message> {
    button(
        row![
            fa_icon_solid::<Theme>(icon).size(12.0_f32),
            text(label).size(12)
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([7, 12])
    .style(compact_action_style)
    .on_press_maybe(message)
    .into()
}

pub fn primary_checkbox_style(_: &Theme, status: checkbox::Status) -> checkbox::Style {
    let (checked, hovered, disabled) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, false, false),
        checkbox::Status::Hovered { is_checked } => (is_checked, true, false),
        checkbox::Status::Disabled { is_checked } => (is_checked, false, true),
    };
    let accent = if disabled { MUTED } else { PRIMARY_WHITE };
    checkbox::Style {
        background: if checked {
            Background::Color(accent)
        } else if hovered {
            Background::Color(SURFACE_HOVER)
        } else {
            Background::Color(Color::TRANSPARENT)
        },
        icon_color: ACCENT_FOREGROUND,
        border: Border {
            color: if checked {
                accent
            } else if hovered || disabled {
                accent
            } else {
                BORDER
            },
            width: 1.0,
            radius: 4.into(),
        },
        text_color: Some(if disabled { MUTED } else { TEXT }),
    }
}

pub(crate) fn tooltip_label(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(12).color(TEXT))
        .padding([7, 10])
        .style(|_| container::Style {
            background: Some(Background::Color(SURFACE)),
            border: Border {
                color: DARK_CHARCOAL,
                width: 1.0,
                radius: 7.into(),
            },
            ..Default::default()
        })
        .into()
}

fn button_style(selected: bool, collapsed: bool, status: button::Status) -> button::Style {
    let (background, border_color, border_width) = if collapsed {
        let fill = if selected {
            PRIMARY_WHITE
        } else if status == button::Status::Hovered {
            SURFACE_HOVER
        } else {
            TRANSPARENT
        };
        (fill, TRANSPARENT, 0.0)
    } else {
        match status {
            button::Status::Hovered if !selected => (SURFACE_HOVER, DARK_CHARCOAL, 0.0),
            _ if selected => (PRIMARY_WHITE, PRIMARY_WHITE, 0.0),
            _ => (TRANSPARENT, TRANSPARENT, 0.0),
        }
    };
    button::Style {
        text_color: if selected { ACCENT_FOREGROUND } else { TEXT },
        background: Some(Background::Color(background)),
        border: Border {
            color: border_color,
            width: border_width,
            radius: 7.into(),
        },
        ..Default::default()
    }
}

pub fn update_notice(version: &str, release_url: String) -> Element<'static, Message> {
    container(
        row![
            text(format!("AcerCtl {version} is available."))
                .size(12)
                .color(ACCENT)
                .width(Fill),
            button(
                fa_icon_solid::<Theme>("download")
                    .size(12.0_f32)
                    .color(MUTED)
            )
            .padding(6)
            .style(|_, status| button::Style {
                text_color: TEXT,
                background: Some(Background::Color(if status == button::Status::Hovered {
                    SURFACE_HOVER
                } else {
                    TRANSPARENT
                })),
                border: Border {
                    radius: 6.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .on_press(Message::OpenRelease(release_url))
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(340.0))
    .padding([10, 12])
    .style(|_| container::Style {
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 9.into(),
        },
        ..Default::default()
    })
    .into()
}

pub fn notice(message: &str, succeeded: bool) -> Element<'static, Message> {
    let color = if succeeded { ACCENT } else { MUTED };
    container(
        row![
            text(message.to_owned()).size(12).color(color).width(Fill),
            button(fa_icon_solid::<Theme>("xmark").size(12.0_f32).color(MUTED))
                .padding(6)
                .style(|_, status| button::Style {
                    text_color: TEXT,
                    background: Some(Background::Color(if status == button::Status::Hovered {
                        SURFACE_HOVER
                    } else {
                        TRANSPARENT
                    })),
                    border: Border {
                        radius: 6.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .on_press(Message::DismissNotice)
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(340.0))
    .padding([10, 12])
    .style(|_| container::Style {
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 9.into(),
        },
        ..Default::default()
    })
    .into()
}
