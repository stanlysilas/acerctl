use iced::font::{Font, Weight};
use iced::widget::text;
use iced::widget::{button, checkbox, container, pick_list, row};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme};
use iced_font_awesome::fa_icon_solid;

use crate::app::{Message, Page, animated_icons, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FanMode {
    Auto,
    Max,
    AcerCtl,
    Custom,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationMode {
    Off,
    Breathing,
    Rainbow,
    Flash,
    Random,
    Thunder,
    PaletteSequence,
}

/// Typography scale shared by every page. Keep new text inside these roles.
pub const TITLE_SIZE: f32 = 15.0;
pub const FIELD_SIZE: f32 = 13.0;
pub const BODY_SIZE: f32 = 12.0;
pub const CAPTION_SIZE: f32 = 11.0;

pub fn section_title<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label)
        .size(TITLE_SIZE)
        .font(Font {
            weight: Weight::Semibold,
            ..Font::default()
        })
        .style(theme::text_style)
}

pub fn field_label<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label).size(FIELD_SIZE).style(theme::text_style)
}

pub fn section_hint<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label).size(BODY_SIZE).style(theme::muted_text_style)
}

pub fn caption<'a>(label: &'a str) -> iced::widget::Text<'a, Theme> {
    text(label)
        .size(CAPTION_SIZE)
        .style(theme::muted_text_style)
}

pub fn sidebar_button(
    page: Page,
    label: &'static str,
    selected: bool,
    collapsed: bool,
    hovered_icon: Option<(Page, std::time::Instant)>,
    now: std::time::Instant,
    base_icon_color: Color,
    hover_icon_color: Color,
    message: Message,
) -> Element<'static, Message> {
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

    let started_at = hovered_icon
        .filter(|(hovered_page, _)| *hovered_page == page)
        .map(|(_, started_at)| started_at);
    let icon = animated_icons::view(
        animated_icons::sidebar_icon(page),
        started_at,
        now,
        base_icon_color,
        hover_icon_color,
    );

    let contents: Element<'static, Message> = if collapsed {
        container(icon)
            .width(Fill)
            .center_x(Fill)
            .padding([4, 0])
            .into()
    } else {
        container(
            row![
                icon,
                text(label)
                    .size(14)
                    .font(if selected { bold_font } else { regular_font })
                    .style(move |theme| iced::widget::text::Style {
                        color: Some(if selected {
                            theme::accent_foreground(theme)
                        } else {
                            theme::muted(theme)
                        }),
                    }),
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
        .style(move |theme, status| sidebar_button_style(theme, selected, collapsed, status))
        .on_press(message);
    let button: Element<'static, Message> = if collapsed {
        iced::widget::tooltip(
            button,
            tooltip_label(label),
            iced::widget::tooltip::Position::Right,
        )
        .into()
    } else {
        button.into()
    };

    iced::widget::mouse_area(button)
        .on_enter(Message::SidebarIconHover(page, true))
        .on_exit(Message::SidebarIconHover(page, false))
        .into()
}

pub fn choice_button<'a>(
    label: impl Into<String> + 'a,
    selected: bool,
    message: Message,
) -> Element<'a, Message> {
    button(
        container(text(label.into()).size(14))
            .width(Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(Length::Fixed(104.0))
    .padding([9, 0])
    .style(move |theme, status| button_style(theme, selected, false, status))
    .on_press(message)
    .into()
}

pub fn fitted_choice_button<'a>(
    label: impl Into<String> + 'a,
    selected: bool,
    message: Message,
) -> Element<'a, Message> {
    button(text(label.into()).size(13))
        .padding([8, 12])
        .style(move |theme, status| button_style(theme, selected, false, status))
        .on_press(message)
        .into()
}

pub fn effect_choice_button<'a>(
    label: impl Into<String> + 'a,
    selected: bool,
    message: Message,
) -> Element<'a, Message> {
    let label = label.into();
    let width = if label.chars().count() > 10 {
        Length::Fixed(132.0)
    } else {
        Length::Fixed(104.0)
    };

    button(
        container(text(label).size(13))
            .width(Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(width)
    .padding([8, 8])
    .style(move |theme, status| button_style(theme, selected, false, status))
    .on_press(message)
    .into()
}

pub fn rounded_text_input_style(
    theme: &Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    let (border_color, border_width) = match status {
        iced::widget::text_input::Status::Focused { .. } => (theme::accent(theme), 1.5),
        iced::widget::text_input::Status::Hovered => (theme::border(theme), 0.8),
        iced::widget::text_input::Status::Active | iced::widget::text_input::Status::Disabled => {
            (theme::border(theme), 0.8)
        }
    };

    iced::widget::text_input::Style {
        background: Background::Color(theme::surface(theme)),
        border: Border {
            color: border_color,
            width: border_width,
            radius: 10.into(),
        },
        icon: theme::muted(theme),
        placeholder: theme::muted(theme),
        value: theme::text(theme),
        selection: theme::accent(theme),
    }
}

fn compact_action_style(theme: &Theme, status: button::Status) -> button::Style {
    let disabled = status == button::Status::Disabled;
    let hovered = status == button::Status::Hovered;
    button::Style {
        text_color: if disabled {
            theme::muted(theme)
        } else if hovered {
            theme::accent_foreground(theme)
        } else {
            theme::text(theme)
        },
        background: Some(Background::Color(if disabled {
            theme::surface(theme)
        } else if hovered {
            theme::accent(theme)
        } else {
            theme::surface_hover(theme)
        })),
        border: Border {
            color: theme::border(theme),
            width: 0.7,
            radius: 10.into(),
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

pub fn compact_pick_list_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let (text_color, background, border_color, handle_color) = match status {
        pick_list::Status::Active => (
            theme::text(theme),
            theme::surface_hover(theme),
            theme::border(theme),
            theme::muted(theme),
        ),
        pick_list::Status::Hovered => (
            theme::accent_foreground(theme),
            theme::accent(theme),
            theme::accent(theme),
            theme::accent_foreground(theme),
        ),
        pick_list::Status::Opened { .. } => (
            theme::text(theme),
            theme::surface(theme),
            theme::border(theme),
            theme::muted(theme),
        ),
    };
    pick_list::Style {
        text_color,
        placeholder_color: theme::muted(theme),
        handle_color,
        background: Background::Color(background),
        border: Border {
            color: border_color,
            width: 0.7,
            radius: 10.into(),
        },
    }
}

pub fn compact_pick_list_menu_style(theme: &Theme) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: Background::Color(theme::surface(theme)),
        border: Border {
            color: theme::border(theme),
            width: 1.0,
            radius: 8.into(),
        },
        text_color: theme::text(theme),
        selected_text_color: theme::accent_foreground(theme),
        selected_background: Background::Color(theme::accent(theme)),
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

pub fn icon_only_action_button(
    icon: &'static str,
    label: &'static str,
    message: Message,
) -> Element<'static, Message> {
    let action = button(fa_icon_solid::<Theme>(icon).size(13.0_f32))
        .padding(8)
        .style(compact_action_style)
        .on_press(message);

    iced::widget::tooltip(
        action,
        tooltip_label(label),
        iced::widget::tooltip::Position::Left,
    )
    .into()
}

pub fn primary_checkbox_style(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let (checked, hovered, disabled) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, false, false),
        checkbox::Status::Hovered { is_checked } => (is_checked, true, false),
        checkbox::Status::Disabled { is_checked } => (is_checked, false, true),
    };
    let accent = if disabled {
        theme::muted(theme)
    } else {
        theme::accent(theme)
    };
    checkbox::Style {
        background: if checked {
            Background::Color(accent)
        } else if hovered {
            Background::Color(theme::surface_hover(theme))
        } else {
            Background::Color(Color::TRANSPARENT)
        },
        icon_color: theme::accent_foreground(theme),
        border: Border {
            color: if checked {
                accent
            } else if hovered || disabled {
                accent
            } else {
                theme::border(theme)
            },
            width: 1.0,
            radius: 4.into(),
        },
        text_color: Some(if disabled {
            theme::muted(theme)
        } else {
            theme::text(theme)
        }),
    }
}

pub(crate) fn tooltip_label(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(12).style(theme::text_style))
        .padding([7, 10])
        .style(|theme| container::Style {
            background: Some(Background::Color(theme::surface(theme))),
            border: Border {
                color: theme::border(theme),
                width: 0.7,
                radius: 9.into(),
            },
            ..Default::default()
        })
        .into()
}

fn button_style(
    theme: &Theme,
    selected: bool,
    collapsed: bool,
    status: button::Status,
) -> button::Style {
    let (background, border_color, border_width) = if collapsed {
        let fill = if selected {
            theme::accent(theme)
        } else if status == button::Status::Hovered {
            theme::surface_hover(theme)
        } else {
            Color::TRANSPARENT
        };
        (fill, Color::TRANSPARENT, 0.0)
    } else {
        match status {
            button::Status::Hovered if !selected => {
                (theme::surface_hover(theme), theme::border(theme), 0.0)
            }
            _ if selected => (theme::accent(theme), theme::accent(theme), 0.0),
            _ => (Color::TRANSPARENT, Color::TRANSPARENT, 0.0),
        }
    };
    let background = if selected && !collapsed {
        theme::selection_background(theme)
    } else {
        Background::Color(background)
    };
    button::Style {
        text_color: if selected {
            theme::selection_foreground(theme)
        } else {
            theme::text(theme)
        },
        background: Some(background),
        border: Border {
            color: border_color,
            width: border_width,
            radius: 9.into(),
        },
        ..Default::default()
    }
}

fn sidebar_button_style(
    theme: &Theme,
    selected: bool,
    collapsed: bool,
    status: button::Status,
) -> button::Style {
    let mut style = button_style(theme, selected, collapsed, status);
    if !selected && status == button::Status::Hovered {
        style.background = Some(Background::Color(theme::secondary(theme)));
        style.border = Border {
            color: theme::border(theme),
            width: 0.7,
            radius: 9.into(),
        };
    }
    style
}

pub fn notice(message: &str, succeeded: bool) -> Element<'static, Message> {
    container(
        row![
            text(message.to_owned())
                .size(12)
                .style(move |theme: &Theme| {
                    let dark = theme.extended_palette().is_dark;
                    let color = match (succeeded, dark) {
                        (true, true) => Color::from_rgb8(74, 222, 128),
                        (true, false) => Color::from_rgb8(21, 128, 61),
                        (false, true) => Color::from_rgb8(248, 113, 113),
                        (false, false) => Color::from_rgb8(220, 38, 38),
                    };
                    iced::widget::text::Style { color: Some(color) }
                })
                .width(Fill),
            button(
                fa_icon_solid::<Theme>("xmark")
                    .size(12.0_f32)
                    .style(theme::muted_text_style)
            )
            .padding(6)
            .style(|theme, status| button::Style {
                text_color: theme::text(theme),
                background: Some(Background::Color(if status == button::Status::Hovered {
                    theme::surface_hover(theme)
                } else {
                    Color::TRANSPARENT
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
    .style(|theme| container::Style {
        background: Some(Background::Color(theme::surface(theme))),
        border: Border {
            color: theme::border(theme),
            width: 1.0,
            radius: 9.into(),
        },
        ..Default::default()
    })
    .into()
}
